//! `slimmy-rescue`: get files out of a Slimmy store when Slimmy itself cannot.
//!
//! It reads stores only (it never writes inside one), needs neither the daemon nor the
//! database, and writes what it extracts into a new, empty folder.

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use serde::Serialize;
use slimmy_core::{Error, Result};
use slimmy_i18n::{Arg, I18n};
use slimmy_rescue::{Located, Report, Snapshot};
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(name = "slimmy-rescue", version)]
struct Cli {
    /// Print one JSON document instead of text
    #[arg(long, global = true)]
    json: bool,
    /// Language of the messages (en, fr, de, es, it, pt, tr, ru, zh, ja)
    #[arg(long, global = true, env = "SLIMMY_LANG", value_name = "TAG")]
    lang: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the stores of this user
    Find {
        /// Folders to search instead of the usual places
        dirs: Vec<PathBuf>,
    },
    /// Describe a store and check that its structure is readable
    Info {
        /// The store, or the container around it
        store: PathBuf,
    },
    /// List the files of a store
    List { store: PathBuf },
    /// Read every block and check it against its checksum, without writing anything
    Verify {
        store: PathBuf,
        /// Read a store that another program has open
        #[arg(long)]
        allow_in_use: bool,
    },
    /// Copy the files of a store into a new, empty folder
    Extract {
        store: PathBuf,
        /// The folder to create; it must not exist or be empty
        dest: PathBuf,
        /// Only this file or folder (a path inside the store)
        #[arg(long, value_name = "PATH")]
        only: Option<PathBuf>,
        /// Read a store that another program has open
        #[arg(long)]
        allow_in_use: bool,
    },
}

struct Ctx {
    i18n: I18n,
    json: bool,
}

impl Ctx {
    fn t(&self, key: &str) -> String {
        self.i18n.t(key)
    }

    fn f(&self, key: &str, args: &[(&str, Arg<'_>)]) -> String {
        self.i18n.get(key, args)
    }

    fn say(&self, line: &str) {
        if !self.json {
            println!("{line}");
        }
    }

    fn warn(&self, line: &str) {
        if !self.json {
            eprintln!("{} {line}", self.t("label-warning"));
        }
    }

    fn emit<T: Serialize>(&self, value: &T) -> Result<()> {
        if self.json {
            println!("{}", serde_json::to_string_pretty(value)?);
        }
        Ok(())
    }

    fn count(&self, key: &str, n: u64) -> String {
        self.f(key, &[("count", n.into())])
    }
}

fn early_language(arguments: &[OsString]) -> String {
    let mut iter = arguments.iter().map(|a| a.to_string_lossy());
    while let Some(argument) = iter.next() {
        if let Some(value) = argument.strip_prefix("--lang=") {
            return value.to_string();
        }
        if argument == "--lang"
            && let Some(value) = iter.next()
        {
            return value.to_string();
        }
    }
    std::env::var("SLIMMY_LANG").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "auto".into())
}

fn command(i18n: &I18n) -> clap::Command {
    let mut command = Cli::command().about(i18n.t("rescue-about"));
    let names: Vec<String> = command.get_subcommands().map(|sub| sub.get_name().to_string()).collect();
    for name in names {
        let key = format!("rescue-help-{name}");
        command = command.mut_subcommand(&name, |sub| sub.about(i18n.t(&key)));
    }
    command
}

fn main() -> std::process::ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().collect();
    let i18n = I18n::new(slimmy_i18n::resolve(&early_language(&arguments)));
    let matches = match command(&i18n).try_get_matches_from(&arguments) {
        Ok(matches) => matches,
        Err(e) => {
            let _ = e.print();
            return std::process::ExitCode::from(if e.use_stderr() { 2 } else { 0 });
        }
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            return std::process::ExitCode::from(2);
        }
    };
    let ctx = Ctx { i18n: I18n::new(slimmy_i18n::resolve(cli.lang.as_deref().unwrap_or("auto"))), json: cli.json };
    let code = match run(&ctx, cli.command) {
        Ok(code) => code,
        Err(error) => {
            print_error(&ctx, &error);
            error.exit_code()
        }
    };
    std::process::ExitCode::from(code.clamp(0, 255) as u8)
}

fn print_error(ctx: &Ctx, error: &Error) {
    if ctx.json {
        eprintln!("{}", serde_json::json!({ "error": { "code": error.code(), "message": error.to_string() } }));
        return;
    }
    eprintln!("{} {}", ctx.t("label-error"), ctx.i18n.id("error", error.code()));
    eprintln!("  {error}");
    let hint = format!("hint-{}", error.code());
    if ctx.i18n.has(&hint) {
        eprintln!("  {}", ctx.t(&hint));
    }
}

fn run(ctx: &Ctx, command: Command) -> Result<i32> {
    match command {
        Command::Find { dirs } => find(ctx, dirs),
        Command::Info { store } => info(ctx, &store),
        Command::List { store } => list(ctx, &store),
        Command::Verify { store, allow_in_use } => verify(ctx, &store, allow_in_use),
        Command::Extract { store, dest, only, allow_in_use } => extract(ctx, &store, &dest, only.as_deref(), allow_in_use),
    }
}

/// Integrity problems: some content could not be recovered.
const EXIT_DAMAGED: i32 = 7;
/// Busy: another program has the store open.
const EXIT_BUSY: i32 = 5;

fn find(ctx: &Ctx, dirs: Vec<PathBuf>) -> Result<i32> {
    let roots = if dirs.is_empty() { slimmy_rescue::default_roots() } else { dirs };
    let found = slimmy_rescue::find(&roots);
    #[derive(Serialize)]
    struct Found<'a> {
        searched: &'a [PathBuf],
        stores: Vec<Entry<'a>>,
    }
    #[derive(Serialize)]
    struct Entry<'a> {
        #[serde(flatten)]
        located: &'a Located,
        in_use: bool,
    }
    let entries: Vec<Entry> = found.iter().map(|located| Entry { located, in_use: slimmy_rescue::in_use(&located.store) }).collect();
    ctx.emit(&Found { searched: &roots, stores: entries })?;
    if ctx.json {
        return Ok(0);
    }
    if found.is_empty() {
        ctx.say(&ctx.t("rescue-none"));
        for root in &roots {
            ctx.say(&format!("  {}", root.display()));
        }
        return Ok(3);
    }
    for located in &found {
        let id = located.origin.as_ref().map(|o| o.id.clone()).unwrap_or_else(|| "-".into());
        let origin = match &located.origin {
            Some(origin) => origin.path.display().to_string(),
            None if !located.members.is_empty() => ctx.f("rescue-shared", &[("count", (located.members.len() as u64).into())]),
            None => ctx.t("rescue-unknown-origin"),
        };
        let state = if located.interrupted.is_some() {
            ctx.t("rescue-state-interrupted")
        } else if slimmy_rescue::in_use(&located.store) {
            ctx.t("rescue-state-in-use")
        } else {
            ctx.t("rescue-state-ready")
        };
        ctx.say(&format!("{id}  {origin}  [{state}]"));
        ctx.say(&format!("    {}", located.store.display()));
        for member in &located.members {
            ctx.say(&format!("    {}  {}", member.id, member.path.display()));
        }
    }
    Ok(0)
}

/// The store, read; `None` when it is in use and the user did not allow that (already said).
fn open(ctx: &Ctx, path: &Path, allow_in_use: bool) -> Result<Option<(Located, Snapshot)>> {
    let located = slimmy_rescue::locate(path)?;
    if slimmy_rescue::in_use(&located.store) {
        if !allow_in_use {
            if ctx.json {
                return Err(Error::Busy(format!("{} is open in another program; pass --allow-in-use to read it anyway", located.store.display())));
            }
            eprintln!("{} {}", ctx.t("label-error"), ctx.t("rescue-in-use"));
            eprintln!("  {}", ctx.t("rescue-in-use-hint"));
            return Ok(None);
        }
        ctx.warn(&ctx.t("rescue-in-use"));
    }
    let snapshot = Snapshot::open(&located.store)?;
    Ok(Some((located, snapshot)))
}

fn info(ctx: &Ctx, path: &Path) -> Result<i32> {
    let located = slimmy_rescue::locate(path)?;
    let in_use = slimmy_rescue::in_use(&located.store);
    let snapshot = Snapshot::open(&located.store)?;
    let summary = snapshot.summary();
    #[derive(Serialize)]
    struct Info<'a> {
        #[serde(flatten)]
        located: &'a Located,
        in_use: bool,
        format: &'a str,
        version: u32,
        block_size: u32,
        created_at: i64,
        log_records: u64,
        log_files: usize,
        log_damaged_at: Option<(u64, u64)>,
        segments: &'a [slimmy_rescue::SegmentInfo],
        contents: &'a slimmy_rescue::Summary,
    }
    let params = &snapshot.params;
    ctx.emit(&Info {
        located: &located,
        in_use,
        format: &params.format,
        version: params.version,
        block_size: params.block_size,
        created_at: params.created_at,
        log_records: snapshot.log.records,
        log_files: snapshot.log_files,
        log_damaged_at: snapshot.log.damaged,
        segments: &snapshot.segments,
        contents: &summary,
    })?;
    let mut problems = false;
    ctx.say(&format!("{}: {}", ctx.t("rescue-label-store"), located.store.display()));
    if let Some(origin) = &located.origin {
        ctx.say(&format!("{}: {}", ctx.t("rescue-label-origin"), origin.path.display()));
    }
    for member in &located.members {
        ctx.say(&format!("{}: {} ({})", ctx.t("rescue-label-origin"), member.path.display(), member.id));
    }
    ctx.say(&format!("{}: {}", ctx.t("rescue-label-created"), ctx.i18n.date_time(params.created_at)));
    ctx.say(&ctx.f(
        "rescue-format",
        &[
            ("name", params.format.as_str().into()),
            ("version", params.version.into()),
            ("size", ctx.i18n.bytes(params.block_size as u64).as_str().into()),
        ],
    ));
    ctx.say(&ctx.f("rescue-log", &[("records", snapshot.log.records.into()), ("files", (snapshot.log_files as u64).into())]));
    if let Some((file, offset)) = snapshot.log.damaged {
        problems = true;
        ctx.warn(&ctx.f("rescue-log-damaged", &[("file", file.into()), ("offset", offset.into())]));
    }
    let blocks: u64 = snapshot.segments.iter().map(|s| s.blocks).sum();
    let bytes: u64 = snapshot.segments.iter().map(|s| s.bytes).sum();
    ctx.say(&ctx.f(
        "rescue-segments",
        &[("blocks", blocks.into()), ("segments", (snapshot.segments.len() as u64).into()), ("size", ctx.i18n.bytes(bytes).as_str().into())],
    ));
    let tail: u64 = snapshot.segments.iter().map(|s| s.unreadable_tail).sum();
    if tail > 0 {
        ctx.warn(&ctx.f("rescue-torn", &[("size", ctx.i18n.bytes(tail).as_str().into())]));
    }
    for segment in &snapshot.segments {
        if let Some(error) = &segment.error {
            problems = true;
            ctx.warn(&ctx.f("rescue-segment-error", &[("id", segment.id.into()), ("error", error.as_str().into())]));
        }
    }
    say_contents(ctx, &summary);
    if summary.blocks_missing > 0 {
        problems = true;
        ctx.warn(&ctx.count("rescue-missing", summary.blocks_missing));
    }
    if let Some(operation) = &located.interrupted {
        ctx.warn(&ctx.f("rescue-interrupted", &[("operation", operation.as_str().into())]));
    }
    if in_use {
        ctx.warn(&ctx.t("rescue-in-use"));
    }
    Ok(if problems { EXIT_DAMAGED } else { 0 })
}

fn say_contents(ctx: &Ctx, summary: &slimmy_rescue::Summary) {
    ctx.say(&ctx.f(
        "rescue-contents",
        &[
            ("files", ctx.count("count-files", summary.files).as_str().into()),
            ("dirs", ctx.count("count-directories", summary.dirs).as_str().into()),
            ("links", summary.symlinks.into()),
            ("size", ctx.i18n.bytes(summary.logical_bytes).as_str().into()),
        ],
    ));
}

fn kind_code(kind: slimmy_storage::format::Kind) -> &'static str {
    kind.code()
}

fn list(ctx: &Ctx, path: &Path) -> Result<i32> {
    let located = slimmy_rescue::locate(path)?;
    let snapshot = Snapshot::open(&located.store)?;
    #[derive(Serialize)]
    struct Item {
        path: String,
        kind: &'static str,
        size: u64,
        mode: u32,
        modified: i64,
    }
    let mut items = Vec::new();
    for (components, ino) in snapshot.entries() {
        if components.is_empty() {
            continue;
        }
        let Some(node) = snapshot.node(ino) else { continue };
        let path = slimmy_rescue::relative(&components).display().to_string();
        let item =
            Item { path, kind: kind_code(node.kind), size: node.size, mode: node.mode & 0o7777, modified: node.mtime.div_euclid(1_000_000_000) };
        if !ctx.json {
            println!("{} {:04o} {:>12} {}", item.kind, item.mode, item.size, item.path);
        }
        items.push(item);
    }
    ctx.emit(&items)?;
    Ok(0)
}

/// Progress on stderr, at most five times a second, only on a terminal.
struct Meter {
    enabled: bool,
    last: Instant,
}

impl Meter {
    fn new(ctx: &Ctx) -> Meter {
        Meter { enabled: !ctx.json && std::io::stderr().is_terminal(), last: Instant::now() }
    }

    fn update(&mut self, ctx: &Ctx, bytes: u64) {
        if self.enabled && self.last.elapsed() >= Duration::from_millis(200) {
            self.last = Instant::now();
            eprint!("\r\x1b[K{}", ctx.i18n.bytes(bytes));
            let _ = std::io::stderr().flush();
        }
    }

    fn done(&self) {
        if self.enabled {
            eprint!("\r\x1b[K");
        }
    }
}

fn say_damage(ctx: &Ctx, report: &Report) {
    if report.damaged.is_empty() {
        return;
    }
    ctx.warn(&ctx.count("rescue-damaged", report.damaged.len() as u64));
    for damaged in &report.damaged {
        ctx.say(&format!("  {}  ({})", damaged.path.display(), ctx.count("rescue-bad-blocks", damaged.bad_blocks)));
    }
}

fn verify(ctx: &Ctx, path: &Path, allow_in_use: bool) -> Result<i32> {
    let Some((_, mut snapshot)) = open(ctx, path, allow_in_use)? else { return Ok(EXIT_BUSY) };
    let mut meter = Meter::new(ctx);
    let report = snapshot.verify(&mut |bytes, _| meter.update(ctx, bytes))?;
    meter.done();
    ctx.emit(&report)?;
    let damaged = !report.damaged.is_empty() || snapshot.log.damaged.is_some();
    if let Some((file, offset)) = snapshot.log.damaged {
        ctx.warn(&ctx.f("rescue-log-damaged", &[("file", file.into()), ("offset", offset.into())]));
    }
    if report.damaged.is_empty() {
        ctx.say(&ctx.f(
            "rescue-verify-ok",
            &[("files", ctx.count("count-files", report.files).as_str().into()), ("size", ctx.i18n.bytes(report.bytes).as_str().into())],
        ));
    }
    say_damage(ctx, &report);
    Ok(if damaged { EXIT_DAMAGED } else { 0 })
}

fn extract(ctx: &Ctx, path: &Path, dest: &Path, only: Option<&Path>, allow_in_use: bool) -> Result<i32> {
    let Some((located, mut snapshot)) = open(ctx, path, allow_in_use)? else { return Ok(EXIT_BUSY) };
    slimmy_rescue::check_destination(&located, dest)?;
    let only = only.map(slimmy_rescue::components);
    // Check the space first: running out halfway leaves a half-written copy for nothing.
    let needed = snapshot.needed_bytes(only.as_deref());
    let mut probe = dest.to_path_buf();
    while !probe.exists() {
        match probe.parent() {
            Some(parent) => probe = parent.to_path_buf(),
            None => break,
        }
    }
    if let Ok(free) = slimmy_platform::safefs::free_space(&probe)
        && needed > free
    {
        let message = ctx.f(
            "rescue-no-space",
            &[
                ("needed", ctx.i18n.bytes(needed).as_str().into()),
                ("free", ctx.i18n.bytes(free).as_str().into()),
                ("path", probe.display().to_string().as_str().into()),
            ],
        );
        if ctx.json {
            return Err(Error::NoSpace { needed, available: free });
        }
        eprintln!("{} {message}", ctx.t("label-error"));
        eprintln!("  {}", ctx.t("hint-no-space"));
        return Ok(Error::NoSpace { needed, available: free }.exit_code());
    }
    ctx.say(&ctx.f("rescue-extracting", &[("path", dest.display().to_string().as_str().into())]));
    let started = Instant::now();
    let mut meter = Meter::new(ctx);
    let report = snapshot.extract(dest, only.as_deref(), &mut |bytes, _| meter.update(ctx, bytes))?;
    meter.done();
    ctx.emit(&report)?;
    ctx.say(&ctx.f(
        "rescue-extracted",
        &[
            ("files", ctx.count("count-files", report.files + report.hardlinks).as_str().into()),
            ("dirs", ctx.count("count-directories", report.dirs).as_str().into()),
            ("links", report.symlinks.into()),
            ("size", ctx.i18n.bytes(report.bytes).as_str().into()),
            ("time", ctx.i18n.duration(started.elapsed()).as_str().into()),
        ],
    ));
    if let Some((file, offset)) = snapshot.log.damaged {
        ctx.warn(&ctx.f("rescue-log-damaged", &[("file", file.into()), ("offset", offset.into())]));
    }
    say_damage(ctx, &report);
    if !report.warnings.is_empty() {
        ctx.warn(&ctx.count("rescue-warnings", report.warnings.len() as u64));
        for warning in report.warnings.iter().take(20) {
            ctx.say(&format!("  {warning}"));
        }
        if report.warnings.len() > 20 {
            ctx.say(&format!("  {}", ctx.count("list-more", report.warnings.len() as u64 - 20)));
        }
    }
    ctx.say(&ctx.t("rescue-store-untouched"));
    if let Some(origin) = &located.origin
        && only.is_none()
    {
        ctx.say(&ctx.f("rescue-move-hint", &[("path", origin.path.display().to_string().as_str().into())]));
    }
    if only.is_none() {
        for member in &located.members {
            let folder = dest.join(&member.id).display().to_string();
            ctx.say(
                &ctx.f("rescue-move-member-hint", &[("folder", folder.as_str().into()), ("path", member.path.display().to_string().as_str().into())]),
            );
        }
    }
    Ok(if report.damaged.is_empty() && snapshot.log.damaged.is_none() { 0 } else { EXIT_DAMAGED })
}
