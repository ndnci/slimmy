//! The `slimmy` command line.
//!
//! Exit codes: 0 success; 1 problems found or an unclassified error; 2 invalid usage or
//! configuration; 3 not found; 4 permission denied; 5 busy; 6 unsupported; 7 integrity;
//! 8 not enough space; 9 cancelled; 10 refused by a safety rule; 11 daemon not running;
//! 12 finished with failed actions.

pub mod args;
mod cmd;
pub mod out;

use args::{Cli, Color, Command};
use clap::{CommandFactory, FromArgMatches};
use out::{Ctx, Exit, Style};
use slimmy_core::progress::CancelToken;
use slimmy_core::{Config, Error, Result};
use slimmy_engine::{Engine, Layout};
use slimmy_i18n::I18n;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

/// The command tree with descriptions in `i18n`'s language (`help-scan`,
/// `help-docker-cleanup`...). Options keep their English help.
pub fn command(i18n: &I18n) -> clap::Command {
    fn localize(command: clap::Command, prefix: &str, i18n: &I18n) -> clap::Command {
        let names: Vec<String> = command.get_subcommands().map(|sub| sub.get_name().to_string()).collect();
        let mut command = command;
        for name in names {
            let key = if prefix.is_empty() { format!("help-{name}") } else { format!("{prefix}-{name}") };
            command = command.mut_subcommand(&name, |sub| {
                let sub = if i18n.has(&key) { sub.about(i18n.t(&key)) } else { sub };
                localize(sub, &key, i18n)
            });
        }
        command
    }
    localize(Cli::command().about(i18n.t("app-tagline")), "", i18n)
}

/// The language to speak before the arguments are parsed: `--lang`, then `SLIMMY_LANG`,
/// then the configuration, then the system.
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
    if let Some(value) = std::env::var("SLIMMY_LANG").ok().filter(|v| !v.is_empty()) {
        return value;
    }
    Config::load_from(&Layout::user().config_file).map(|config| config.general.language).unwrap_or_else(|_| "auto".into())
}

fn print_error(ctx: &Ctx, error: &Error) {
    if ctx.json {
        let document = serde_json::json!({ "error": { "code": error.code(), "message": error.to_string() } });
        eprintln!("{document}");
        return;
    }
    let label = ctx.paint(Style::Red, &ctx.t("label-error"));
    let summary = ctx.i18n.id("error", error.code());
    eprintln!("{label} {summary}");
    eprintln!("  {error}");
    let hint = format!("hint-{}", error.code());
    if ctx.i18n.has(&hint) {
        eprintln!("  {}", ctx.paint(Style::Dim, &ctx.t(&hint)));
    }
}

pub(crate) fn open(_ctx: &Ctx) -> Result<Engine> {
    Engine::open(Layout::user())
}

fn dispatch(ctx: &Ctx, command: Command, i18n_for_help: &I18n) -> Result<Exit> {
    match command {
        Command::Completions(args) => cmd::misc::completions(i18n_for_help, &args),
        Command::Man(args) => cmd::misc::man(ctx, i18n_for_help, &args),
        Command::Benchmark(args) => cmd::misc::benchmark(ctx, &args),
        Command::Scan(args) => cmd::scan::scan(ctx, &open(ctx)?, &args),
        Command::Status => cmd::scan::status(ctx, &open(ctx)?),
        Command::Optimize(args) => cmd::optimize::optimize(ctx, &open(ctx)?, &args),
        Command::Plan(args) => cmd::optimize::plan(ctx, &open(ctx)?, &args),
        Command::Apply(args) => cmd::optimize::apply(ctx, &open(ctx)?, &args),
        Command::Projects(command) => cmd::projects::projects(ctx, open(ctx)?, command),
        Command::Compression(_) => cmd::projects::compression_status(ctx, &open(ctx)?),
        Command::Dedup(_) => cmd::projects::dedup_status(ctx, &open(ctx)?),
        Command::Verify(args) => cmd::projects::verify(ctx, &open(ctx)?, &args),
        Command::Compact(args) => cmd::projects::compact(ctx, &open(ctx)?, &args),
        Command::Repair { folders } => cmd::projects::repair(ctx, &open(ctx)?, &folders),
        Command::Tune(command) => cmd::tune::tune(ctx, &open(ctx)?, command),
        Command::Daemon(command) => cmd::daemon::daemon(ctx, &open(ctx)?, command),
        Command::Pause(args) => cmd::daemon::pause(ctx, &open(ctx)?, &args),
        Command::Resume => cmd::daemon::resume(ctx, &open(ctx)?),
        Command::Docker(command) => cmd::docker::docker(ctx, open(ctx)?, command),
        Command::History(args) => cmd::misc::history(ctx, &open(ctx)?, &args),
        Command::Config(command) => cmd::misc::config(ctx, command),
        Command::Disk { command } => cmd::disk::disk(ctx, &open(ctx)?, command),
        Command::Doctor => cmd::misc::doctor(ctx),
        Command::Update(args) => cmd::update::update(ctx, &args),
        Command::Uninstall(args) => cmd::misc::uninstall(ctx, &open(ctx)?, &args),
    }
}

/// Run the command line and return the process exit code.
pub fn run(arguments: impl IntoIterator<Item = OsString>) -> i32 {
    let arguments: Vec<OsString> = arguments.into_iter().collect();
    let i18n = I18n::new(&early_language(&arguments));
    let matches = match command(&i18n).try_get_matches_from(&arguments) {
        Ok(matches) => matches,
        Err(error) => {
            let _ = error.print();
            return error.exit_code();
        }
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            return error.exit_code();
        }
    };
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let color = match cli.color {
        Color::Always => true,
        Color::Never => false,
        Color::Auto => !no_color && !cli.json && std::io::stdout().is_terminal() && std::env::var("TERM").map_or(true, |term| term != "dumb"),
    };
    let cancel = CancelToken::new();
    {
        // The first Ctrl-C stops the work at the next safe point; a second one leaves at
        // once (every operation is journaled, `slimmy repair` settles what was cut).
        let cancel = cancel.clone();
        let asked = AtomicBool::new(false);
        let _ = ctrlc::set_handler(move || {
            if asked.swap(true, Ordering::SeqCst) {
                std::process::exit(130);
            }
            cancel.cancel();
        });
    }
    let ctx = Ctx {
        i18n: I18n::new(&early_language(&arguments)),
        json: cli.json,
        yes: cli.yes,
        interactive: !cli.no_input && !cli.json && std::io::stdin().is_terminal() && std::io::stderr().is_terminal(),
        color,
        quiet: cli.quiet,
        cancel,
    };
    let frees_space =
        matches!(cli.command, Command::Optimize(_) | Command::Apply(_) | Command::Compact(_) | Command::Projects(_) | Command::Docker(_));
    let before = frees_space.then(cmd::disk::FreeSpace::now).flatten();
    match dispatch(&ctx, cli.command, &i18n) {
        Ok(exit) => {
            if let Some(before) = before {
                before.hint(&ctx);
            }
            exit.code()
        }
        Err(error) => {
            print_error(&ctx, &error);
            error.exit_code()
        }
    }
}
