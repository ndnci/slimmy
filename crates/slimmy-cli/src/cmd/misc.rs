//! `history`, `config`, `doctor`, `benchmark`, `uninstall`, `completions` and `man`.

use super::{daemon as connect, show};
use crate::args::{BenchmarkArgs, CompletionsArgs, ConfigCommand, ExportFormat, HistoryArgs, ManArgs, UninstallArgs};
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::{Config, Error, Result};
use slimmy_ecosystems::Registry;
use slimmy_engine::{Engine, Layout};
use slimmy_i18n::I18n;
use slimmy_ipc::{Client, Request};
use slimmy_platform::service::{self, ServiceState};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn history(ctx: &Ctx, engine: &Engine, args: &HistoryArgs) -> Result<Exit> {
    if args.clear {
        if !ctx.confirm(&ctx.t("history-clear-confirm"))? {
            return Err(Error::Cancelled);
        }
        let removed = engine.clear_history()?;
        ctx.emit(&serde_json::json!({ "removed": removed }))?;
        ctx.say(ctx.f("history-cleared", &[("count", removed.into())]));
        return Ok(Exit::Ok);
    }
    if let Some(format) = args.export {
        // An export is the document itself, whatever the output mode.
        print!("{}", engine.export_history(format == ExportFormat::Csv)?);
        return Ok(Exit::Ok);
    }
    let entries = engine.history(args.limit, 0)?;
    let totals = engine.totals()?;
    ctx.emit(&serde_json::json!({ "totals": totals, "entries": entries }))?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    let i = &ctx.i18n;
    ctx.heading(ctx.t("history-title"));
    if entries.is_empty() {
        ctx.say(ctx.t("history-empty"));
        return Ok(Exit::Ok);
    }
    let headers = ["column-date", "column-action", "column-target", "column-outcome", "column-saved", "column-duration"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|e| {
            let mut outcome = i.id("outcome", &e.outcome);
            if !e.detail.is_empty() {
                let detail = if e.outcome == "failed" { i.id("error", e.code()) } else { i.id("reason", e.code()) };
                outcome.push_str(&format!(" ({detail})"));
                if let Some(message) = e.message() {
                    outcome.push_str(&format!(" {message}"));
                }
            }
            let saved = e.physical_before.saturating_sub(e.physical_after);
            vec![
                i.date_time(e.at),
                i.id("action", &e.kind),
                show(engine, Path::new(&e.path)),
                outcome,
                ctx.bytes(saved),
                i.duration(Duration::from_millis(e.duration_ms)),
            ]
        })
        .collect();
    ctx.table(&headers, &rows, &[4, 5]);
    ctx.say("");
    ctx.say(ctx.f("status-saved", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(totals.saved_compression + totals.saved_dedup))).into())]));
    ctx.say(format!(
        "  {}",
        ctx.f(
            "status-saved-detail",
            &[("compression", (&ctx.bytes(totals.saved_compression)).into()), ("dedup", (&ctx.bytes(totals.saved_dedup)).into())]
        )
    ));
    if totals.freed_cleanup > 0 {
        ctx.say(format!("  {}", ctx.f("status-freed-cleanup", &[("size", (&ctx.bytes(totals.freed_cleanup)).into())])));
    }
    Ok(Exit::Ok)
}

pub fn config(ctx: &Ctx, command: ConfigCommand) -> Result<Exit> {
    let layout = Layout::user();
    match command {
        ConfigCommand::Path => {
            ctx.emit(&serde_json::json!({ "config": layout.config_file, "rules": layout.rules_dir, "data": layout.data_dir }))?;
            ctx.say(layout.config_file.display().to_string());
        }
        ConfigCommand::Show => {
            let config = Config::load_from(&layout.config_file)?;
            ctx.emit(&config)?;
            ctx.say(toml::to_string_pretty(&config).map_err(|e| Error::Config(e.to_string()))?.trim_end());
        }
        ConfigCommand::Get { key } => {
            let value = Config::load_from(&layout.config_file)?.get(&key)?;
            ctx.emit(&serde_json::json!({ "key": key, "value": value }))?;
            ctx.say(value);
        }
        ConfigCommand::Set { key, value } => {
            let mut config = Config::load_from(&layout.config_file)?;
            config.set(&key, &value)?;
            config.validate()?;
            config.save_to(&layout.config_file)?;
            let value = config.get(&key)?;
            if let Ok(mut client) = Client::connect(&layout.runtime_dir.join("daemon.sock"), "cli") {
                let _ = client.ask(&Request::Reload);
            }
            ctx.emit(&serde_json::json!({ "key": key, "value": value }))?;
            ctx.say(format!("{key} = {value}"));
        }
        ConfigCommand::Rules => {
            let (registry, warnings) = Registry::with_user_rules(&layout.rules_dir);
            let rules = registry.rules();
            ctx.emit(&rules)?;
            let headers = ["column-rule", "column-ecosystem", "column-kind", "column-location", "column-regenerable", "column-source"]
                .map(|k| ctx.t(k))
                .to_vec();
            let rows: Vec<Vec<String>> = rules
                .iter()
                .map(|r| {
                    vec![
                        if r.enabled { r.rule.clone() } else { format!("{} ({})", r.rule, ctx.t("state-disabled")) },
                        ctx.i18n.id("ecosystem", &r.ecosystem),
                        ctx.i18n.id("kind", r.kind.id()),
                        r.locations.join(", "),
                        if r.regenerable { ctx.t("word-yes") } else { ctx.t("word-no") },
                        ctx.t(if r.builtin { "rules-builtin" } else { "rules-user" }),
                    ]
                })
                .collect();
            ctx.table(&headers, &rows, &[]);
            for warning in &warnings {
                ctx.warn(format!("{}: {}", warning.file.display(), warning.message));
            }
        }
    }
    Ok(Exit::Ok)
}

#[derive(Serialize)]
struct Check {
    id: &'static str,
    /// `ok`, `warning` or `failed`.
    status: &'static str,
    detail: String,
}

pub fn doctor(ctx: &Ctx) -> Result<Exit> {
    let layout = Layout::user();
    let mut checks: Vec<Check> = Vec::new();
    let mut add = |id: &'static str, status: &'static str, detail: String| checks.push(Check { id, status, detail });

    match Config::load_from(&layout.config_file).and_then(|c| c.validate()) {
        Ok(()) => add("config", "ok", layout.config_file.display().to_string()),
        Err(error) => add("config", "failed", error.to_string()),
    }
    let (_, rule_warnings) = Registry::with_user_rules(&layout.rules_dir);
    match rule_warnings.first() {
        None => add("rules", "ok", String::new()),
        Some(first) => add("rules", "warning", format!("{}: {}", first.file.display(), first.message)),
    }

    let fuse = slimmy_platform::volumes::fuse_available();
    add("fuse", if fuse { "ok" } else { "warning" }, if fuse { String::new() } else { ctx.t("doctor-fuse-missing") });
    match slimmy_fuse::mount::helper_path() {
        Some(path) => add("mount-helper", "ok", path.display().to_string()),
        None => add("mount-helper", if fuse { "failed" } else { "warning" }, ctx.t("doctor-helper-missing")),
    }
    if cfg!(target_os = "linux") {
        match slimmy_platform::which("fusermount3").or_else(|| slimmy_platform::which("fusermount")) {
            Some(path) => add("fusermount", "ok", path.display().to_string()),
            None => add("fusermount", "warning", ctx.t("doctor-fusermount-missing")),
        }
    }

    let engine = match Engine::open(layout.clone()) {
        Ok(engine) => {
            add("state", "ok", engine.layout.state_db().display().to_string());
            Some(engine)
        }
        Err(error) => {
            add("state", "failed", error.to_string());
            None
        }
    };
    if let Some(engine) = &engine {
        let volumes = engine.volumes();
        for volume in volumes.iter().filter(|v| !v.read_only && !v.network) {
            let free_percent = if volume.total > 0 { 100.0 * volume.available as f64 / volume.total as f64 } else { 100.0 };
            let c = &volume.capabilities;
            let features: Vec<&str> = [("compression", c.native_compression), ("reflink", c.reflink), ("fuse", c.fuse)]
                .iter()
                .filter(|(_, on)| *on)
                .map(|(name, _)| *name)
                .collect();
            let detail = format!(
                "{} ({}) — {} {}, {}",
                volume.mount_point.display(),
                volume.fs_type,
                ctx.bytes(volume.available),
                ctx.t("word-free"),
                if features.is_empty() { "—".to_string() } else { features.join(" + ") }
            );
            add("volume", if free_percent < f64::from(engine.config.automation.disk_pressure_percent) { "warning" } else { "ok" }, detail);
        }
        for status in engine.disks().disks {
            let mut detail = if status.disk.model.is_empty() { status.disk.name.clone() } else { status.disk.model.clone() };
            if let Some(wear) = status.wear {
                detail += &format!(" — {}", ctx.f("disk-wear", &[("percent", (&ctx.i18n.percent(f64::from(wear.percent_used))).into())]));
            }
            if let Some(alert) = &status.alert {
                detail += &format!(" — {}", super::disk::alert_text(ctx, alert));
            }
            add("disk", if status.alert.is_some() { "warning" } else { "ok" }, detail);
        }
        let managed = engine.managed();
        let unhealthy: Vec<String> = managed
            .iter()
            .filter(|m| !matches!(m.state.as_str(), "mounted" | "native"))
            .map(|m| format!("{} ({})", m.origin.path.display(), ctx.i18n.id("state", &m.state)))
            .collect();
        if unhealthy.is_empty() {
            add("managed", "ok", ctx.f("count-directories", &[("count", managed.len().into())]));
        } else {
            add("managed", "failed", format!("{} — {}", unhealthy.join(", "), ctx.t("status-repair-hint")));
        }
        let running = connect(engine).is_some();
        let state = service::state();
        let needs_daemon = managed.iter().any(|m| m.state != "native") || engine.config.automation.enabled;
        add(
            "service",
            if state == ServiceState::NotInstalled && needs_daemon { "warning" } else { "ok" },
            ctx.i18n.id("service", super::scan::service_id(state)),
        );
        add(
            "daemon",
            if running || !needs_daemon { "ok" } else { "warning" },
            ctx.t(if running { "doctor-daemon-running" } else { "daemon-not-running" }),
        );

        if engine.config.docker.enabled {
            let contexts = slimmy_docker::contexts();
            match contexts.iter().find(|c| c.current).or(contexts.first()) {
                None => add("docker", "ok", ctx.t("docker-not-found")),
                Some(context) => match context.socket.as_deref().map(|socket| slimmy_docker::Api::unix(socket).get("/version")) {
                    Some(Ok(version)) => {
                        add("docker", "ok", format!("{} — Docker {}", context.name, version.get("Version").and_then(|v| v.as_str()).unwrap_or("?")))
                    }
                    Some(Err(error)) => add("docker", "warning", error.to_string()),
                    None => add("docker", "ok", format!("{} ({})", context.name, context.host)),
                },
            }
        }
    }

    ctx.emit(&checks)?;
    let mut worst = Exit::Ok;
    for check in &checks {
        let (mark, style) = match check.status {
            "ok" => ("✓", Style::Green),
            "warning" => ("!", Style::Yellow),
            _ => {
                worst = Exit::Problems;
                ("✗", Style::Red)
            }
        };
        let title = ctx.i18n.id("doctor", check.id);
        if check.detail.is_empty() {
            ctx.say(format!("{} {title}", ctx.paint(style, mark)));
        } else {
            ctx.say(format!("{} {title}: {}", ctx.paint(style, mark), check.detail));
        }
    }
    if !ctx.json {
        ctx.say("");
        ctx.say(ctx.t(if worst == Exit::Ok { "doctor-healthy" } else { "doctor-problems" }));
    }
    Ok(worst)
}

pub fn benchmark(ctx: &Ctx, args: &BenchmarkArgs) -> Result<Exit> {
    let name = if cfg!(windows) { "slimmy-bench.exe" } else { "slimmy-bench" };
    let sibling = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join(name))).filter(|path| path.is_file());
    let tool = sibling.or_else(|| slimmy_platform::which("slimmy-bench")).ok_or_else(|| Error::NotFound(ctx.t("benchmark-missing")))?;
    let status = std::process::Command::new(&tool).args(&args.arguments).status().map_err(|e| Error::io(tool.display().to_string(), e))?;
    Ok(Exit::Code(status.code().unwrap_or(1)))
}

pub fn uninstall(ctx: &Ctx, engine: &Engine, args: &UninstallArgs) -> Result<Exit> {
    #[derive(Serialize, Default)]
    struct Done {
        restored: Vec<PathBuf>,
        still_managed: Vec<PathBuf>,
        history_exported: Option<PathBuf>,
        service_removed: bool,
        daemon_stopped: bool,
        config_removed: bool,
        /// Never deleted by Slimmy.
        data_dir: PathBuf,
    }
    let mut done = Done { data_dir: engine.layout.data_dir.clone(), ..Done::default() };
    let managed = engine.managed_brief();
    if !managed.is_empty() && !args.restore_all && !args.leave_managed {
        ctx.note(ctx.f("uninstall-managed", &[("count", managed.len().into())]));
        for m in managed.iter().take(20) {
            ctx.note(format!("  {}", show(engine, &m.origin.path)));
        }
        return Err(Error::Refused(ctx.t("uninstall-choose")));
    }
    if !ctx.confirm(&ctx.t("uninstall-confirm"))? {
        return Err(Error::Cancelled);
    }
    if let Some(file) = &args.export_history {
        let csv = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("csv"));
        std::fs::write(file, engine.export_history(csv)?).map_err(|e| Error::io(file.display().to_string(), e))?;
        done.history_exported = Some(file.clone());
        ctx.say(ctx.f("uninstall-history-exported", &[("path", (&file.display().to_string()).into())]));
    }
    if args.restore_all && !managed.is_empty() {
        let _lock = engine.job_lock("slimmy uninstall")?;
        let results = {
            let meter = ctx.progress();
            engine.restore_all(args.assume_idle, &meter, &ctx.cancel)
        };
        for (path, result) in results {
            match result {
                Ok(_) => {
                    ctx.say(ctx.f("uninstall-restored", &[("path", (&show(engine, &path)).into())]));
                    done.restored.push(path);
                }
                Err(error) => ctx.warn(format!("{} — {}: {error}", show(engine, &path), ctx.i18n.id("error", error.code()))),
            }
        }
        done.still_managed = engine.managed_brief().into_iter().map(|m| m.origin.path).collect();
        if !done.still_managed.is_empty() {
            // Stopping here keeps everything reachable: the daemon and its service stay.
            ctx.emit(&done)?;
            ctx.warn(ctx.f("restore-left", &[("count", done.still_managed.len().into())]));
            ctx.say(ctx.t("uninstall-stopped"));
            return Ok(Exit::Partial);
        }
    } else {
        done.still_managed = managed.iter().map(|m| m.origin.path.clone()).collect();
    }

    let state = service::state();
    if matches!(state, ServiceState::Installed | ServiceState::Running) {
        service::uninstall()?;
        done.service_removed = true;
    }
    if let Some(mut client) = connect(engine) {
        let _ = client.ask(&Request::Shutdown);
        done.daemon_stopped = true;
    }
    if args.purge_config {
        let path = &engine.layout.config_file;
        match std::fs::remove_file(path) {
            Ok(()) => done.config_removed = true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(Error::io(path.display().to_string(), e)),
        }
        let _ = std::fs::remove_dir_all(&engine.layout.rules_dir);
        if let Some(dir) = engine.layout.config_file.parent() {
            let _ = std::fs::remove_dir(dir);
        }
    }
    ctx.emit(&done)?;
    ctx.say(ctx.t("uninstall-done"));
    if !done.still_managed.is_empty() {
        ctx.warn(ctx.f("uninstall-left-managed", &[("count", done.still_managed.len().into())]));
        ctx.say(ctx.t("uninstall-recovery"));
    }
    ctx.say(ctx.f("uninstall-data-kept", &[("path", (&done.data_dir.display().to_string()).into())]));
    ctx.say(ctx.t("uninstall-packages"));
    Ok(Exit::Ok)
}

pub fn completions(i18n: &I18n, args: &CompletionsArgs) -> Result<Exit> {
    let mut command = crate::command(i18n);
    clap_complete::generate(args.shell, &mut command, "slimmy", &mut std::io::stdout());
    Ok(Exit::Ok)
}

pub fn man(ctx: &Ctx, i18n: &I18n, args: &ManArgs) -> Result<Exit> {
    std::fs::create_dir_all(&args.out).map_err(|e| Error::io(args.out.display().to_string(), e))?;
    clap_mangen::generate_to(crate::command(i18n), &args.out).map_err(|e| Error::io(args.out.display().to_string(), e))?;
    let mut pages: Vec<PathBuf> = std::fs::read_dir(&args.out)
        .map_err(|e| Error::io(args.out.display().to_string(), e))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "1") && path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("slimmy")))
        .collect();
    pages.sort();
    ctx.emit(&pages)?;
    ctx.say(ctx.f("man-written", &[("count", pages.len().into()), ("path", (&args.out.display().to_string()).into())]));
    Ok(Exit::Ok)
}
