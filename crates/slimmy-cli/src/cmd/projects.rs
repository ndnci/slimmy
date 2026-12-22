//! `slimmy projects`, `compression status`, `dedup status`, `verify`, `compact` and `repair`.

use super::{directory, reload_daemon, show};
use crate::args::{CompactArgs, ProjectsCommand, RestoreArgs, VerifyArgs};
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::model::{Project, Volume};
use slimmy_core::paths::expand_tilde;
use slimmy_core::{Error, Result};
use slimmy_engine::{CurrentSavings, DetachedStore, Engine, ManagedStatus, MigrationReport, suggested_relocations};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn managed_table(ctx: &Ctx, engine: &Engine, managed: &[ManagedStatus]) {
    let i = &ctx.i18n;
    let headers =
        ["column-directory", "column-backend", "column-state", "column-content", "column-on-disk", "column-ratio"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = managed
        .iter()
        .map(|m| {
            // The current size; for a folder its filesystem compresses, the one it had then.
            let content = if m.state == "native" { Some(m.origin.logical_bytes) } else { m.content_bytes };
            let ratio = match content {
                Some(content) if content > 0 && m.disk_bytes > 0 && m.state != "native" => i.percent(100.0 * m.disk_bytes as f64 / content as f64),
                _ => "—".into(),
            };
            let on_disk = if m.state == "native" { "—".into() } else { ctx.bytes(m.disk_bytes) };
            vec![
                show(engine, &m.origin.path),
                i.id("backend", m.origin.backend.id()),
                i.id("state", &m.state),
                content.map_or_else(|| "?".into(), |content| ctx.bytes(content)),
                on_disk,
                ratio,
            ]
        })
        .collect();
    ctx.table(&headers, &rows, &[3, 4, 5]);
}

fn list(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Listing {
        projects: Vec<Project>,
        managed: Vec<ManagedStatus>,
        approved: Vec<PathBuf>,
        excluded: Vec<PathBuf>,
    }
    let listing = Listing {
        projects: engine.last_scan().map(|r| r.projects).unwrap_or_default(),
        managed: engine.managed(),
        approved: engine.config.automation.approved_paths.clone(),
        excluded: engine.config.scan.protected.clone(),
    };
    ctx.emit(&listing)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    let i = &ctx.i18n;
    ctx.heading(ctx.t("projects-title"));
    if listing.projects.is_empty() {
        ctx.say(ctx.t("status-no-scan"));
    } else {
        let headers = ["column-project", "column-ecosystem", "column-activity", "column-on-disk", "column-savable", "column-directory"]
            .map(|k| ctx.t(k))
            .to_vec();
        let mut projects: Vec<&Project> = listing.projects.iter().collect();
        projects.sort_by_key(|p| std::cmp::Reverse(p.size().physical));
        let rows: Vec<Vec<String>> = projects
            .iter()
            .map(|p| {
                let ecosystems: Vec<String> = p.ecosystems.iter().map(|e| i.id("ecosystem", e.id())).collect();
                let mut name = p.name.clone();
                if p.protected {
                    name.push_str(&format!(" ({})", ctx.t("state-excluded")));
                }
                vec![
                    name,
                    ecosystems.join(", "),
                    i.id("tier", p.tier.id()),
                    ctx.bytes(p.size().physical),
                    ctx.bytes(p.estimate().non_destructive()),
                    show(engine, &p.root),
                ]
            })
            .collect();
        ctx.table(&headers, &rows, &[3, 4]);
    }
    ctx.say("");
    ctx.heading(ctx.t("managed-title"));
    if listing.managed.is_empty() {
        ctx.say(ctx.t("managed-none"));
    } else {
        managed_table(ctx, engine, &listing.managed);
    }
    for (title, paths) in [("projects-approved", &listing.approved), ("projects-excluded", &listing.excluded)] {
        if !paths.is_empty() {
            ctx.say("");
            ctx.heading(ctx.t(title));
            for path in paths {
                ctx.say(format!("  {}", path.display()));
            }
        }
    }
    Ok(Exit::Ok)
}

fn save(engine: &Engine) -> Result<()> {
    engine.config.validate()?;
    engine.config.save_to(&engine.layout.config_file)
}

fn restore_line(ctx: &Ctx, engine: &Engine, report: &MigrationReport) {
    ctx.say(ctx.f(
        "restore-done",
        &[
            ("path", (&show(engine, &report.path)).into()),
            ("size", (&ctx.bytes(report.logical_bytes)).into()),
            ("time", (&ctx.i18n.duration(Duration::from_millis(report.duration_ms))).into()),
        ],
    ));
    for warning in &report.warnings {
        ctx.warn(warning);
    }
}

/// The real path of a directory, or the path as typed when nothing answers there.
fn as_given(path: &Path) -> PathBuf {
    let path = expand_tilde(path);
    slimmy_core::paths::canonical(&path).or_else(|_| std::path::absolute(&path)).unwrap_or(path)
}

fn find_detached(ctx: &Ctx, engine: &Engine, roots: &[PathBuf]) -> Result<Vec<DetachedStore>> {
    let meter = ctx.progress();
    engine.find_detached(roots, &meter, &ctx.cancel)
}

/// Say what an old copy is and what it takes, when the state alone does not.
fn explain_old_copy(ctx: &Ctx, engine: &Engine, entry: &DetachedStore) {
    let path = show(engine, &entry.path);
    let size = ctx.bytes(entry.disk_bytes);
    if entry.state == "occupied" {
        ctx.say(ctx.f("detached-recreated", &[("path", path.as_str().into()), ("size", size.as_str().into())]));
    }
    if entry.unfinished {
        ctx.say(ctx.t("detached-unfinished"));
    }
    if let Some(original) = &entry.original {
        ctx.say(ctx.f("detached-original", &[("path", show(engine, original).as_str().into())]));
    }
}

/// Delete an old copy once the user has read what goes and confirmed it.
fn discard(ctx: &Ctx, engine: &Engine, path: &Path) -> Result<()> {
    let shown = show(engine, path);
    engine.discard_detached_store(path, |m| {
        ctx.say(show(engine, &m.location));
        if std::fs::symlink_metadata(path).is_ok() {
            ctx.say(ctx.f("detached-discard-kept", &[("path", shown.as_str().into())]));
        }
        let original = m.location.join("original");
        if std::fs::symlink_metadata(&original).is_ok() {
            ctx.warn(ctx.f("detached-original", &[("path", show(engine, &original).as_str().into())]));
        }
        let size = ctx.bytes(engine.old_copy_bytes(m));
        ctx.ask_person(&ctx.f("detached-discard-confirm", &[("path", shown.as_str().into()), ("size", size.as_str().into())]))
    })
}

fn restore(ctx: &Ctx, engine: &Engine, args: &RestoreArgs) -> Result<Exit> {
    let _lock = engine.job_lock("slimmy projects restore")?;
    if let Some(path) = &args.path {
        // The directory may be unreachable (a dead mount): fall back to the path as given.
        let path = as_given(path);
        let rewritten = args.to.is_none() && engine.rewritten(slimmy_platform::now()).iter().any(|r| r.path == path);
        let report = {
            let meter = ctx.progress();
            match &args.to {
                Some(new) => engine.restore_elsewhere(&path, &as_given(new), &meter, &ctx.cancel)?,
                None => engine.restore(&path, args.assume_idle, &meter, &ctx.cancel)?,
            }
        };
        ctx.emit(&report)?;
        restore_line(ctx, engine, &report);
        if rewritten {
            // It was suggested for a reason: the next automatic run must not undo it.
            engine.leave_alone(&path)?;
            reload_daemon(ctx, engine);
            ctx.say(ctx.t("restore-left-alone"));
        }
        return Ok(Exit::Ok);
    }
    let results = {
        let meter = ctx.progress();
        engine.restore_all(args.assume_idle, &meter, &ctx.cancel)
    };
    #[derive(Serialize)]
    struct One {
        path: PathBuf,
        report: Option<MigrationReport>,
        error: Option<slimmy_core::error::ErrorInfo>,
    }
    let document: Vec<One> = results
        .iter()
        .map(|(path, result)| One { path: path.clone(), report: result.as_ref().ok().cloned(), error: result.as_ref().err().map(Into::into) })
        .collect();
    ctx.emit(&document)?;
    let mut failed = 0;
    for (path, result) in &results {
        match result {
            Ok(report) => restore_line(ctx, engine, report),
            Err(error) => {
                failed += 1;
                ctx.warn(format!("{} — {}: {error}", show(engine, path), ctx.i18n.id("error", error.code())));
            }
        }
    }
    if results.is_empty() {
        ctx.say(ctx.t("managed-none"));
    }
    let left = engine.managed_brief().len();
    if left > 0 {
        ctx.warn(ctx.f("restore-left", &[("count", left.into())]));
    }
    Ok(if failed > 0 || left > 0 { Exit::Partial } else { Exit::Ok })
}

pub fn projects(ctx: &Ctx, mut engine: Engine, command: ProjectsCommand) -> Result<Exit> {
    match command {
        ProjectsCommand::List => list(ctx, &engine),
        ProjectsCommand::Restore(args) => restore(ctx, &engine, &args),
        ProjectsCommand::Detached { roots } => {
            let roots = roots.iter().map(|root| directory(root)).collect::<Result<Vec<_>>>()?;
            let detached = find_detached(ctx, &engine, &roots)?;
            ctx.emit(&detached)?;
            if detached.is_empty() {
                ctx.say(ctx.t("detached-none"));
            }
            for entry in detached {
                let path = show(&engine, &entry.path);
                let store = entry.store.display().to_string();
                let state = ctx.i18n.id("detached", entry.state);
                let size = ctx.bytes(entry.disk_bytes);
                ctx.say(ctx.f(
                    "detached-entry",
                    &[
                        ("path", path.as_str().into()),
                        ("state", state.as_str().into()),
                        ("store", store.as_str().into()),
                        ("size", size.as_str().into()),
                    ],
                ));
                explain_old_copy(ctx, &engine, &entry);
                if let Some(member) = entry.member {
                    ctx.say(ctx.f("detached-member", &[("member", member.as_str().into())]));
                }
                for candidate in entry.candidates {
                    let key = if candidate.matched_identity { "detached-identity" } else { "detached-candidate" };
                    ctx.say(ctx.f(key, &[("path", candidate.path.display().to_string().as_str().into())]));
                }
                for item in entry.trash {
                    ctx.say(ctx.f("detached-trash-path", &[("path", item.display().to_string().as_str().into())]));
                }
                if entry.can_relocate && entry.state != "trashed" {
                    ctx.say(ctx.f("detached-restore-hint", &[("path", path.as_str().into())]));
                }
                if entry.can_discard {
                    ctx.say(ctx.f("detached-discard-hint", &[("path", path.as_str().into())]));
                }
                if entry.can_set_aside {
                    ctx.say(ctx.f("detached-aside-hint", &[("path", path.as_str().into())]));
                }
            }
            Ok(Exit::Ok)
        }
        ProjectsCommand::Relocate { old, new } => {
            let old = expand_tilde(&old);
            let new = expand_tilde(&new);
            let from = old.display().to_string();
            let to = new.display().to_string();
            if !ctx.confirm(&ctx.f("detached-relocate-confirm", &[("from", from.as_str().into()), ("to", to.as_str().into())]))? {
                return Err(Error::Cancelled);
            }
            engine.relocate_store(&old, &new)?;
            ctx.emit(&new)?;
            ctx.say(ctx.f("detached-relocated", &[("path", to.as_str().into())]));
            Ok(Exit::Ok)
        }
        ProjectsCommand::Discard { path } => {
            let path = as_given(&path);
            if !ctx.interactive {
                // Nothing is deleted here, but what else stands in the way is worth saying.
                return match engine.discard_detached_store(&path, |_| false) {
                    Err(Error::Refused(why)) => Err(Error::Refused(why)),
                    _ => Err(Error::Refused(ctx.t("detached-discard-terminal"))),
                };
            }
            let label = path.display().to_string();
            discard(ctx, &engine, &path)?;
            ctx.emit(&path)?;
            ctx.say(ctx.f("detached-discarded", &[("path", label.as_str().into())]));
            Ok(Exit::Ok)
        }
        ProjectsCommand::Add { path } => {
            let path = directory(&path)?;
            if engine.config.is_protected(&path) {
                return Err(Error::Refused(ctx.f("projects-add-excluded", &[("path", (&path.display().to_string()).into())])));
            }
            let skipped = engine.config.automation.skip.contains(&path);
            if !engine.config.is_approved(&path) || skipped {
                engine.config.automation.skip.retain(|p| *p != path);
                if !engine.config.is_approved(&path) {
                    engine.config.automation.approved_paths.push(path.clone());
                }
                save(&engine)?;
                reload_daemon(ctx, &engine);
            }
            ctx.emit(&engine.config.automation.approved_paths)?;
            ctx.say(ctx.f("projects-added", &[("path", (&path.display().to_string()).into())]));
            if !engine.config.automation.enabled {
                ctx.say(ctx.paint(Style::Dim, &ctx.t("status-automation-off")));
            }
            Ok(Exit::Ok)
        }
        ProjectsCommand::Exclude { path } => {
            let path = directory(&path)?;
            if !engine.config.is_protected(&path) {
                engine.config.scan.protected.push(path.clone());
                save(&engine)?;
                reload_daemon(ctx, &engine);
            }
            ctx.emit(&engine.config.scan.protected)?;
            ctx.say(ctx.f("projects-excluded-done", &[("path", (&path.display().to_string()).into())]));
            let inside = engine.managed_brief().into_iter().filter(|m| m.origin.path.starts_with(&path)).count();
            if inside > 0 {
                ctx.note(ctx.f("projects-excluded-managed", &[("count", inside.into())]));
            }
            Ok(Exit::Ok)
        }
    }
}

fn volume_rows(ctx: &Ctx, volumes: &[Volume], capability: impl Fn(&Volume) -> Vec<bool>) -> Vec<Vec<String>> {
    let mark = |yes: bool| if yes { ctx.t("word-yes") } else { ctx.t("word-no") };
    volumes
        .iter()
        .map(|v| {
            let mut row = vec![v.mount_point.display().to_string(), v.fs_type.clone(), ctx.bytes(v.available)];
            row.extend(capability(v).into_iter().map(mark));
            row
        })
        .collect()
}

/// What the stores bring right now, and what a compaction would give back.
pub fn current_savings(ctx: &Ctx, engine: &Engine, managed: &[ManagedStatus]) {
    let now = CurrentSavings::of(managed);
    if now.measured > 0 {
        let size = ctx.bytes(now.gain_bytes.unsigned_abs());
        let (key, style) = if now.gain_bytes < 0 { ("status-loss-now", Style::Red) } else { ("status-gain-now", Style::Green) };
        ctx.say(ctx.f(key, &[("size", (&ctx.paint(style, &size)).into())]));
        ctx.say(format!(
            "  {}",
            ctx.f("compression-now", &[("content", (&ctx.bytes(now.content_bytes)).into()), ("disk", (&ctx.bytes(now.disk_bytes)).into())])
        ));
    }
    if now.unknown > 0 {
        ctx.say(format!("  {}", ctx.f("status-unmeasured", &[("count", now.unknown.into())])));
    }
    for m in managed.iter().filter(|m| m.bigger_than_content()) {
        let content = ctx.bytes(m.content_bytes.unwrap_or(0));
        ctx.warn(ctx.f(
            "status-store-bigger",
            &[("path", (&show(engine, &m.origin.path)).into()), ("disk", (&ctx.bytes(m.disk_bytes)).into()), ("content", (&content).into())],
        ));
    }
    for r in engine.rewritten(slimmy_platform::now()) {
        let path = show(engine, &r.path);
        ctx.warn(ctx.f(
            "status-rewritten",
            &[("path", (&path).into()), ("written", (&ctx.bytes(r.bytes_a_day)).into()), ("content", (&ctx.bytes(r.content_bytes)).into())],
        ));
        ctx.say(format!("  {}", ctx.f("status-rewritten-hint", &[("path", (&path).into())])));
    }
    if now.waste_bytes > 0 {
        ctx.say(format!("  {}", ctx.f("status-waste", &[("size", (&ctx.bytes(now.waste_bytes)).into())])));
        if now.suggests_compaction() {
            ctx.say(format!("  {}", ctx.t("status-compact-hint")));
        }
    }
}

pub fn compression_status(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Document {
        codec: String,
        levels: [i32; 3],
        saved_measured: u64,
        #[serde(flatten)]
        current: CurrentSavings,
        managed: Vec<ManagedStatus>,
        volumes: Vec<Volume>,
    }
    let managed = engine.managed();
    let c = &engine.config.compression;
    let document = Document {
        codec: c.codec.clone(),
        levels: [c.level_hot, c.level_warm, c.level_cold],
        saved_measured: engine.totals()?.saved_compression,
        current: CurrentSavings::of(&managed),
        managed,
        volumes: engine.volumes(),
    };
    ctx.emit(&document)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    ctx.heading(ctx.t("compression-title"));
    ctx.say(ctx.f("compression-saved", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(document.saved_measured))).into())]));
    ctx.say(ctx.f(
        "compression-settings",
        &[
            ("codec", (&document.codec).into()),
            ("hot", (&document.levels[0].to_string()).into()),
            ("warm", (&document.levels[1].to_string()).into()),
            ("cold", (&document.levels[2].to_string()).into()),
        ],
    ));
    ctx.say("");
    if document.managed.is_empty() {
        ctx.say(ctx.t("managed-none"));
    } else {
        managed_table(ctx, engine, &document.managed);
        ctx.say("");
        current_savings(ctx, engine, &document.managed);
    }
    ctx.say("");
    let headers = ["column-volume", "column-filesystem", "column-free", "column-native-compression", "column-fuse"].map(|k| ctx.t(k)).to_vec();
    ctx.table(&headers, &volume_rows(ctx, &document.volumes, |v| vec![v.capabilities.native_compression, v.capabilities.fuse]), &[2]);
    Ok(Exit::Ok)
}

pub fn dedup_status(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Document {
        enabled: bool,
        saved_measured: u64,
        duplicate_groups: usize,
        duplicate_files: usize,
        reclaimable_estimate: u64,
        last_scan_at: Option<i64>,
        volumes: Vec<Volume>,
    }
    let last = engine.last_scan();
    let document = Document {
        enabled: engine.config.dedup.enabled,
        saved_measured: engine.totals()?.saved_dedup,
        duplicate_groups: last.as_ref().map_or(0, |r| r.duplicates.len()),
        duplicate_files: last.as_ref().map_or(0, |r| r.duplicates.iter().map(|d| d.paths.len()).sum()),
        reclaimable_estimate: last.as_ref().map_or(0, |r| r.estimate.dedup),
        last_scan_at: last.as_ref().map(|r| r.started_at),
        volumes: engine.volumes(),
    };
    ctx.emit(&document)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    ctx.heading(ctx.t("dedup-title"));
    if !document.enabled {
        ctx.say(ctx.t("dedup-disabled"));
    }
    ctx.say(ctx.f("dedup-saved", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(document.saved_measured))).into())]));
    match document.last_scan_at {
        Some(at) => ctx.say(ctx.f(
            "dedup-found",
            &[
                ("groups", document.duplicate_groups.into()),
                ("files", document.duplicate_files.into()),
                ("size", (&ctx.bytes(document.reclaimable_estimate)).into()),
                ("time", (&ctx.i18n.date_time(at)).into()),
            ],
        )),
        None => ctx.say(ctx.t("status-no-scan")),
    }
    ctx.say(ctx.paint(Style::Dim, &ctx.t("dedup-explanation")));
    ctx.say("");
    let headers = ["column-volume", "column-filesystem", "column-free", "column-reflink"].map(|k| ctx.t(k)).to_vec();
    ctx.table(&headers, &volume_rows(ctx, &document.volumes, |v| vec![v.capabilities.reflink]), &[2]);
    Ok(Exit::Ok)
}

/// Reclaim the blocks no file of a store refers to any more (deleted or rewritten files).
pub fn compact(ctx: &Ctx, engine: &Engine, args: &CompactArgs) -> Result<Exit> {
    #[derive(Serialize)]
    struct One {
        path: PathBuf,
        bytes_reclaimed: u64,
        error: Option<slimmy_core::error::ErrorInfo>,
    }
    let paths: Vec<PathBuf> = match &args.path {
        Some(path) => vec![directory(path).unwrap_or_else(|_| path.clone())],
        None => engine.managed_brief().into_iter().filter(|m| m.is_store()).map(|m| m.origin.path).collect(),
    };
    if paths.is_empty() {
        ctx.emit(&Vec::<One>::new())?;
        ctx.say(ctx.t("managed-none"));
        return Ok(Exit::Ok);
    }
    let _lock = engine.job_lock("slimmy compact")?;
    if paths.iter().any(|path| engine.compacts_offline(path)) {
        ctx.note(ctx.t("compact-offline-note"));
    }
    let mut document = Vec::new();
    let mut given_back = 0;
    let mut failed: Option<Error> = None;
    for path in paths {
        ctx.cancel.checkpoint()?;
        let result = {
            let meter = ctx.progress();
            engine.compact(&path, args.min_waste, &meter, &ctx.cancel)
        };
        match result {
            Ok(bytes) => {
                given_back += bytes;
                ctx.say(ctx.f("compact-done", &[("path", (&show(engine, &path)).into()), ("size", (&ctx.bytes(bytes)).into())]));
                document.push(One { path, bytes_reclaimed: bytes, error: None });
            }
            Err(error) => {
                if error.is_cancelled() {
                    return Err(error); // What was given back stays so; the next run goes on.
                }
                ctx.warn(format!("{} — {}: {error}", show(engine, &path), ctx.i18n.id("error", error.code())));
                document.push(One { path, bytes_reclaimed: 0, error: Some((&error).into()) });
                failed.get_or_insert(error);
            }
        }
    }
    ctx.emit(&document)?;
    if document.len() > 1 {
        ctx.say(ctx.f("compact-total", &[("size", (&ctx.bytes(given_back)).into())]));
    }
    match failed {
        Some(error) if document.len() == 1 => Err(error),
        Some(_) => Ok(Exit::Partial),
        None => Ok(Exit::Ok),
    }
}

pub fn verify(ctx: &Ctx, engine: &Engine, args: &VerifyArgs) -> Result<Exit> {
    #[derive(Serialize)]
    struct One {
        path: PathBuf,
        blocks_checked: u64,
        bytes_checked: u64,
        damaged_blocks: Vec<String>,
        damaged_files: Vec<String>,
        inconsistencies: Vec<String>,
        error: Option<slimmy_core::error::ErrorInfo>,
    }
    let paths: Vec<PathBuf> = match &args.path {
        Some(path) => vec![directory(path).unwrap_or_else(|_| path.clone())],
        None => engine.managed_brief().into_iter().filter(|m| m.is_store()).map(|m| m.origin.path).collect(),
    };
    if paths.is_empty() {
        ctx.emit(&Vec::<One>::new())?;
        ctx.say(ctx.t("managed-none"));
        return Ok(Exit::Ok);
    }
    let _lock = engine.job_lock("slimmy verify")?;
    ctx.note(ctx.t("verify-offline-note"));
    let mut document = Vec::new();
    let mut damaged = 0usize;
    let mut failed: Option<Error> = None;
    for path in paths {
        ctx.cancel.checkpoint()?;
        match engine.verify(&path, &ctx.cancel) {
            Ok(report) => {
                let problems = report.damaged_blocks.len() + report.inconsistencies.len();
                damaged += problems;
                if problems == 0 {
                    ctx.say(ctx.f(
                        "verify-ok",
                        &[
                            ("path", (&show(engine, &path)).into()),
                            ("blocks", (&ctx.i18n.number(report.blocks_checked)).into()),
                            ("size", (&ctx.bytes(report.bytes_checked)).into()),
                        ],
                    ));
                } else {
                    ctx.say(ctx.paint(Style::Red, &ctx.f("verify-damaged", &[("path", (&show(engine, &path)).into()), ("count", problems.into())])));
                    for file in report.damaged_files.iter().take(20) {
                        ctx.say(format!("  {file}"));
                    }
                    for problem in report.inconsistencies.iter().take(20) {
                        ctx.say(format!("  {problem}"));
                    }
                }
                document.push(One {
                    path,
                    blocks_checked: report.blocks_checked,
                    bytes_checked: report.bytes_checked,
                    damaged_blocks: report.damaged_blocks,
                    damaged_files: report.damaged_files,
                    inconsistencies: report.inconsistencies,
                    error: None,
                });
            }
            Err(error) => {
                ctx.warn(format!("{} — {}: {error}", show(engine, &path), ctx.i18n.id("error", error.code())));
                document.push(One {
                    path,
                    blocks_checked: 0,
                    bytes_checked: 0,
                    damaged_blocks: Vec::new(),
                    damaged_files: Vec::new(),
                    inconsistencies: Vec::new(),
                    error: Some((&error).into()),
                });
                failed.get_or_insert(error);
            }
        }
    }
    ctx.emit(&document)?;
    if damaged > 0 {
        return Err(Error::Integrity(ctx.f("verify-summary-damaged", &[("count", damaged.into())])));
    }
    match failed {
        Some(error) if document.len() == 1 => Err(error),
        Some(_) => Ok(Exit::Partial),
        None => Ok(Exit::Ok),
    }
}

/// Go through the stores that `rows` lists. `roots` is where they were looked for and `scope` the
/// directories the user asked about.
fn review_detached(ctx: &Ctx, engine: &Engine, mut rows: Vec<DetachedStore>, roots: &[PathBuf], scope: &[PathBuf]) -> HashSet<PathBuf> {
    let mut resolved = HashSet::new();
    if roots.is_empty()
        && rows.iter().any(|entry| entry.can_relocate && entry.candidates.is_empty() && entry.state != "occupied")
        && let Some(root) = ctx.read_answer(&ctx.t("guided-search"))
        && !root.is_empty()
    {
        match directory(&expand_tilde(Path::new(&root))) {
            Ok(root) => {
                rows = find_detached(ctx, engine, &[root]).unwrap_or_default();
                rows.retain(|entry| slimmy_engine::in_scope(&entry.path, scope));
            }
            Err(error) => ctx.warn(error.to_string()),
        }
    }
    let pairs = suggested_relocations(&rows);
    if !pairs.is_empty() {
        for (old, new) in &pairs {
            ctx.say(format!("{} → {}", show(engine, old), show(engine, new)));
        }
        if ctx.ask_person(&ctx.t("guided-relocate-bulk")) {
            for (old, new) in pairs {
                if relocate_from_repair(ctx, engine, &old, &new, true) {
                    resolved.insert(old);
                }
            }
        }
    }
    if !rows
        .iter()
        .any(|entry| !resolved.contains(&entry.path) && (entry.can_relocate || entry.can_discard || entry.can_export || entry.can_set_aside))
        || !ctx.ask_person(&ctx.t("guided-review"))
    {
        return resolved;
    }
    for entry in rows {
        if resolved.contains(&entry.path) {
            continue;
        }
        let Some(done) = review_one_store(ctx, engine, &entry) else { break };
        if done {
            resolved.insert(entry.path);
        }
    }
    resolved
}

enum RepairChoice<'a> {
    Suggestion(&'a Path),
    Choose,
    RestoreElsewhere,
    SetAside,
    Export,
    Discard,
}

fn review_one_store(ctx: &Ctx, engine: &Engine, entry: &DetachedStore) -> Option<bool> {
    let path = show(engine, &entry.path);
    let mut choices = Vec::new();
    explain_old_copy(ctx, engine, entry);
    if entry.can_set_aside {
        choices.push((ctx.t("guided-set-aside"), RepairChoice::SetAside));
    }
    if entry.can_relocate {
        choices.push((ctx.t("guided-restore-elsewhere"), RepairChoice::RestoreElsewhere));
        for candidate in &entry.candidates {
            let from = show(engine, &candidate.path);
            choices.push((format!("{} · {from}", ctx.t("guided-relocate")), RepairChoice::Suggestion(&candidate.path)));
        }
        choices.push((ctx.t("guided-choose"), RepairChoice::Choose));
    }
    if entry.can_export {
        choices.push((ctx.t("guided-export"), RepairChoice::Export));
    }
    if entry.can_discard {
        choices.push((ctx.t("guided-discard"), RepairChoice::Discard));
    }
    if choices.is_empty() {
        return Some(false);
    }
    let choice = loop {
        for (index, (label, _)) in choices.iter().enumerate() {
            ctx.say(format!("{}. {label}", index + 1));
        }
        let answer = ctx.read_answer(&ctx.f("guided-actions", &[("path", path.as_str().into())]))?;
        if answer.is_empty() {
            return Some(false);
        }
        if let Some((_, choice)) = answer.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|i| choices.get(i)) {
            break choice;
        }
    };
    match choice {
        RepairChoice::Suggestion(new) => Some(relocate_from_repair(ctx, engine, &entry.path, new, true)),
        RepairChoice::SetAside => match engine.set_aside(&entry.path) {
            Ok(aside) => {
                let aside = show(engine, &aside);
                ctx.say(ctx.f("guided-set-aside-done", &[("path", path.as_str().into()), ("aside", aside.as_str().into())]));
                Some(true)
            }
            Err(error) => {
                ctx.warn(format!("{path} — {error}"));
                Some(false)
            }
        },
        RepairChoice::RestoreElsewhere => {
            let answer = ctx.read_answer(&ctx.t("guided-new-path"))?;
            if answer.is_empty() {
                return Some(false);
            }
            let args = RestoreArgs { path: Some(entry.path.clone()), all: false, to: Some(PathBuf::from(answer)), assume_idle: false };
            match restore(ctx, engine, &args) {
                Ok(_) => Some(true),
                Err(error) => {
                    ctx.warn(format!("{path} — {error}"));
                    Some(false)
                }
            }
        }
        RepairChoice::Choose | RepairChoice::Export => {
            let answer = ctx.read_answer(&ctx.t("guided-new-path"))?;
            if answer.is_empty() {
                return Some(false);
            }
            let dest = expand_tilde(Path::new(&answer));
            if matches!(choice, RepairChoice::Choose) {
                return Some(relocate_from_repair(ctx, engine, &entry.path, &dest, false));
            }
            ctx.note(ctx.f("rescue-extracting", &[("path", show(engine, &dest).as_str().into())]));
            match engine.export_detached_copy(entry, &dest) {
                Ok(()) => ctx.say(ctx.f("guided-exported", &[("path", show(engine, &dest).as_str().into())])),
                Err(error) => ctx.warn(format!("{path} — {error}")),
            }
            Some(false)
        }
        RepairChoice::Discard => match discard(ctx, engine, &entry.path) {
            Ok(()) => {
                ctx.say(ctx.f("detached-discarded", &[("path", path.as_str().into())]));
                Some(true)
            }
            Err(Error::Cancelled) => Some(false),
            Err(error) => {
                ctx.warn(format!("{path} — {error}"));
                Some(false)
            }
        },
    }
}

fn relocate_from_repair(ctx: &Ctx, engine: &Engine, old: &Path, new: &Path, suggested: bool) -> bool {
    let path = show(engine, new);
    let result = if suggested { engine.relocate_suggestion(old, new) } else { engine.relocate_store(old, new) };
    match result {
        Ok(()) => ctx.say(ctx.f("detached-relocated", &[("path", path.as_str().into())])),
        Err(error) => {
            ctx.warn(format!("{path} — {error}"));
            return false;
        }
    }
    true
}

/// Repair the managed directories that `folders` name, or all of them without any. A folder that
/// names none is a place to look for moved mount points.
pub fn repair(ctx: &Ctx, engine: &Engine, folders: &[PathBuf]) -> Result<Exit> {
    #[derive(Serialize)]
    struct Step {
        path: PathBuf,
        /// `rolled-back`, `completed`, `mounted`, `not-mounted`, `stale` or `failed`.
        outcome: String,
        error: Option<slimmy_core::error::ErrorInfo>,
    }
    // A managed directory may be missing or not answer: keep the path as given then.
    let resolve = |folder: &PathBuf| {
        let folder = expand_tilde(folder);
        slimmy_core::paths::canonical(&folder).or_else(|_| std::path::absolute(&folder)).unwrap_or(folder)
    };
    let scope: Vec<PathBuf> = folders.iter().map(resolve).collect();
    let mut known: Vec<PathBuf> = engine.managed_brief().into_iter().map(|m| m.origin.path).collect();
    let lock = engine.job_lock("slimmy repair")?;
    let mut steps = Vec::new();
    let mut failures = HashSet::new();
    let mut recovery_failures = HashSet::new();
    let mut push = |path: &Path, outcome: &str, error: Option<&Error>| {
        match error {
            Some(error) => ctx.warn(format!("{} — {}: {error}", show(engine, path), ctx.i18n.id("error", error.code()))),
            None => ctx.say(format!("{} — {}", show(engine, path), ctx.i18n.id("repair", outcome))),
        }
        steps.push(Step { path: path.to_path_buf(), outcome: outcome.to_string(), error: error.map(Into::into) });
    };
    for (path, result) in engine.recover_within(&scope) {
        match result {
            Ok(recovered) => push(&path, recovered.outcome, None),
            Err(error) => {
                failures.insert(path.clone());
                push(&path, "failed", Some(&error));
                recovery_failures.insert(path);
            }
        }
    }
    for (path, result) in engine.mount_within(&scope) {
        match result {
            Ok(slimmy_fuse::mount::MountState::Mounted) => push(&path, "mounted", None),
            Ok(slimmy_fuse::mount::MountState::NotMounted) if recovery_failures.contains(&path) => {}
            Ok(state) => {
                failures.insert(path.clone());
                let outcome = if state == slimmy_fuse::mount::MountState::Stale { "stale" } else { "not-mounted" };
                push(&path, outcome, None);
            }
            Err(error) => {
                failures.insert(path.clone());
                push(&path, "failed", Some(&error));
            }
        }
    }
    drop(lock);
    known.extend(steps.iter().map(|step| step.path.clone()));
    let elsewhere: Vec<PathBuf> =
        scope.iter().filter(|folder| !known.iter().any(|path| slimmy_engine::in_scope(path, std::slice::from_ref(folder)))).cloned().collect();
    for folder in &elsewhere {
        directory(folder)?;
        ctx.note(ctx.f("repair-elsewhere", &[("path", show(engine, folder).as_str().into())]));
    }
    ctx.emit(&steps)?;
    if steps.is_empty() && elsewhere.is_empty() {
        ctx.say(ctx.t("repair-nothing"));
    } else if (!failures.is_empty() || !elsewhere.is_empty()) && ctx.interactive && !ctx.json && !ctx.yes {
        let mut rows = find_detached(ctx, engine, &elsewhere)?;
        if elsewhere.is_empty() {
            rows.retain(|entry| slimmy_engine::in_scope(&entry.path, &scope));
        }
        if rows.is_empty() {
            ctx.say(ctx.t("detached-none"));
        }
        for path in review_detached(ctx, engine, rows, &elsewhere, &scope) {
            failures.remove(&path);
        }
    }
    if !failures.is_empty() {
        ctx.note(ctx.t("detached-repair-hint"));
    }
    Ok(if failures.is_empty() { Exit::Ok } else { Exit::Partial })
}
