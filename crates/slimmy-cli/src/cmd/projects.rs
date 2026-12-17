//! `slimmy projects`, `compression status`, `dedup status`, `verify`, `compact` and `repair`.

use super::{directory, reload_daemon, show};
use crate::args::{CompactArgs, ProjectsCommand, RestoreArgs, VerifyArgs};
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::model::{Project, Volume};
use slimmy_core::paths::expand_tilde;
use slimmy_core::{Error, Result};
use slimmy_engine::{Engine, ManagedStatus, MigrationReport};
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
            let ratio = if m.disk_bytes > 0 && m.state != "native" {
                i.percent(100.0 * m.disk_bytes as f64 / m.origin.logical_bytes.max(1) as f64)
            } else {
                "—".into()
            };
            let on_disk = if m.state == "native" { "—".into() } else { ctx.bytes(m.disk_bytes) };
            vec![
                show(engine, &m.origin.path),
                i.id("backend", m.origin.backend.id()),
                i.id("state", &m.state),
                ctx.bytes(m.origin.logical_bytes),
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

fn restore(ctx: &Ctx, engine: &Engine, args: &RestoreArgs) -> Result<Exit> {
    let _lock = engine.job_lock("slimmy projects restore")?;
    if let Some(path) = &args.path {
        // The directory may be unreachable (a dead mount): fall back to the path as given.
        let path = directory(path)
            .unwrap_or_else(|_| if path.is_absolute() { path.clone() } else { std::env::current_dir().unwrap_or_default().join(path) });
        let report = {
            let meter = ctx.progress();
            engine.restore(&path, args.assume_idle, &meter, &ctx.cancel)?
        };
        ctx.emit(&report)?;
        restore_line(ctx, engine, &report);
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
            let detached = engine.detached_stores(&roots);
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
                if entry.can_discard {
                    ctx.say(ctx.t("detached-discard-hint"));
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
            if !ctx.interactive {
                return Err(Error::Refused(ctx.t("detached-discard-terminal")));
            }
            let path = expand_tilde(&path);
            let label = path.display().to_string();
            engine.discard_detached_store(&path, || ctx.ask_person(&ctx.f("detached-discard-confirm", &[("path", label.as_str().into())])))?;
            ctx.emit(&path)?;
            ctx.say(ctx.f("detached-discarded", &[("path", label.as_str().into())]));
            Ok(Exit::Ok)
        }
        ProjectsCommand::Add { path } => {
            let path = directory(&path)?;
            if engine.config.is_protected(&path) {
                return Err(Error::Refused(ctx.f("projects-add-excluded", &[("path", (&path.display().to_string()).into())])));
            }
            if !engine.config.is_approved(&path) {
                engine.config.automation.approved_paths.push(path.clone());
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

pub fn compression_status(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Document {
        codec: String,
        levels: [i32; 3],
        saved_measured: u64,
        content_bytes: u64,
        disk_bytes: u64,
        managed: Vec<ManagedStatus>,
        volumes: Vec<Volume>,
    }
    let managed = engine.managed();
    let stores: Vec<&ManagedStatus> = managed.iter().filter(|m| m.state != "native").collect();
    let c = &engine.config.compression;
    let document = Document {
        codec: c.codec.clone(),
        levels: [c.level_hot, c.level_warm, c.level_cold],
        saved_measured: engine.totals()?.saved_compression,
        content_bytes: stores.iter().map(|m| m.origin.logical_bytes).sum(),
        disk_bytes: stores.iter().map(|m| m.disk_bytes).sum(),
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
        ctx.say(
            ctx.f("compression-now", &[("content", (&ctx.bytes(document.content_bytes)).into()), ("disk", (&ctx.bytes(document.disk_bytes)).into())]),
        );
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
    ctx.note(ctx.t("compact-offline-note"));
    let mut document = Vec::new();
    let mut failed: Option<Error> = None;
    for path in paths {
        ctx.cancel.checkpoint()?;
        match engine.compact(&path) {
            Ok(bytes) => {
                ctx.say(ctx.f("compact-done", &[("path", (&show(engine, &path)).into()), ("size", (&ctx.bytes(bytes)).into())]));
                document.push(One { path, bytes_reclaimed: bytes, error: None });
            }
            Err(error) => {
                ctx.warn(format!("{} — {}: {error}", show(engine, &path), ctx.i18n.id("error", error.code())));
                document.push(One { path, bytes_reclaimed: 0, error: Some((&error).into()) });
                failed.get_or_insert(error);
            }
        }
    }
    ctx.emit(&document)?;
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

pub fn repair(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Step {
        path: PathBuf,
        /// `rolled-back`, `completed`, `mounted`, `not-mounted`, `stale` or `failed`.
        outcome: String,
        error: Option<slimmy_core::error::ErrorInfo>,
    }
    let _lock = engine.job_lock("slimmy repair")?;
    let mut steps = Vec::new();
    let mut failures = 0;
    let mut recovery_failures = HashSet::new();
    let mut push = |path: &Path, outcome: &str, error: Option<&Error>| {
        match error {
            Some(error) => ctx.warn(format!("{} — {}: {error}", show(engine, path), ctx.i18n.id("error", error.code()))),
            None => ctx.say(format!("{} — {}", show(engine, path), ctx.i18n.id("repair", outcome))),
        }
        steps.push(Step { path: path.to_path_buf(), outcome: outcome.to_string(), error: error.map(Into::into) });
    };
    for (path, result) in engine.recover() {
        match result {
            Ok(recovered) => push(&path, recovered.outcome, None),
            Err(error) => {
                failures += 1;
                push(&path, "failed", Some(&error));
                recovery_failures.insert(path);
            }
        }
    }
    for (path, result) in engine.mount_all() {
        match result {
            Ok(slimmy_fuse::mount::MountState::Mounted) => push(&path, "mounted", None),
            Ok(slimmy_fuse::mount::MountState::NotMounted) if recovery_failures.contains(&path) => {}
            Ok(state) => {
                failures += 1;
                let outcome = if state == slimmy_fuse::mount::MountState::Stale { "stale" } else { "not-mounted" };
                push(&path, outcome, None);
            }
            Err(error) => {
                failures += 1;
                push(&path, "failed", Some(&error));
            }
        }
    }
    ctx.emit(&steps)?;
    if steps.is_empty() {
        ctx.say(ctx.t("repair-nothing"));
    } else if failures > 0 {
        ctx.note(ctx.t("detached-repair-hint"));
    }
    Ok(if failures > 0 { Exit::Partial } else { Exit::Ok })
}
