//! `slimmy scan` and `slimmy status`.

use super::{daemon, mode_and_roots, show};
use crate::args::ScanArgs;
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::Result;
use slimmy_core::model::{ScanReport, Volume};
use slimmy_engine::{CurrentSavings, Engine, ManagedStatus, Totals};
use slimmy_ipc::{DaemonStatus, Request, Response};
use slimmy_platform::service::ServiceState;
use std::time::Duration;

pub fn render_scan(ctx: &Ctx, engine: &Engine, report: &ScanReport) {
    if ctx.json {
        return;
    }
    let i = &ctx.i18n;
    ctx.heading(ctx.t("scan-title"));
    ctx.say(ctx.f(
        "scan-summary",
        &[
            ("files", (&i.number(report.files_scanned)).into()),
            ("projects", report.projects.len().into()),
            ("time", (&i.duration(Duration::from_millis(report.duration_ms))).into()),
        ],
    ));
    if !report.completed {
        ctx.warn(ctx.t("scan-incomplete"));
    }
    ctx.say("");
    ctx.say(ctx.f("scan-on-disk", &[("size", (&ctx.bytes(report.totals.physical)).into())]));
    let estimate = &report.estimate;
    ctx.say(ctx.f("scan-savable", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(estimate.non_destructive()))).into())]));
    ctx.say(
        ctx.f("scan-savable-detail", &[("compression", (&ctx.bytes(estimate.compression)).into()), ("dedup", (&ctx.bytes(estimate.dedup)).into())]),
    );
    if estimate.cleanup > 0 {
        ctx.say(ctx.f("scan-regenerable", &[("size", (&ctx.bytes(estimate.cleanup)).into())]));
    }
    ctx.say(ctx.paint(Style::Dim, &ctx.t("scan-estimates-note")));

    if !report.by_ecosystem.is_empty() {
        ctx.say("");
        let headers = ["column-ecosystem", "column-projects", "column-on-disk", "column-savable"].map(|k| ctx.t(k)).to_vec();
        let rows: Vec<Vec<String>> = report
            .by_ecosystem
            .iter()
            .filter(|e| e.size.physical > 0 || e.projects > 0)
            .map(|e| vec![i.id("ecosystem", &e.ecosystem), i.number(e.projects), ctx.bytes(e.size.physical), ctx.bytes(e.estimate.non_destructive())])
            .collect();
        ctx.table(&headers, &rows, &[1, 2, 3]);
    }

    let mut targets: Vec<_> = report.targets().filter(|t| t.estimate.non_destructive() > 0 || t.managed).collect();
    targets.sort_by_key(|t| std::cmp::Reverse(t.estimate.non_destructive()));
    if !targets.is_empty() {
        ctx.say("");
        let headers = ["column-directory", "column-kind", "column-activity", "column-on-disk", "column-savable"].map(|k| ctx.t(k)).to_vec();
        let rows: Vec<Vec<String>> = targets
            .iter()
            .take(15)
            .map(|t| {
                let savable = if t.managed { ctx.t("state-managed") } else { ctx.bytes(t.estimate.non_destructive()) };
                vec![show(engine, &t.path), i.id("kind", t.kind.id()), i.id("tier", t.tier.id()), ctx.bytes(t.size.physical), savable]
            })
            .collect();
        ctx.table(&headers, &rows, &[3, 4]);
        if targets.len() > 15 {
            ctx.say(ctx.paint(Style::Dim, &ctx.f("list-more", &[("count", (targets.len() - 15).into())])));
        }
    }
    if !report.warnings.is_empty() {
        ctx.say("");
        ctx.say(ctx.f("count-warnings", &[("count", report.warnings.len().into())]));
        for warning in report.warnings.iter().take(5) {
            ctx.say(format!("  {} — {}", i.id("warning", &warning.code), warning.path.display()));
        }
    }
}

pub fn scan(ctx: &Ctx, engine: &Engine, args: &ScanArgs) -> Result<Exit> {
    let (mode, roots) = mode_and_roots(args.full, &args.paths)?;
    let _lock = engine.job_lock("slimmy scan")?;
    let report = {
        let meter = ctx.progress();
        engine.scan(mode, roots, &meter, &ctx.cancel)?
    };
    ctx.emit(&report)?;
    render_scan(ctx, engine, &report);
    if report.estimate.non_destructive() > 0 {
        ctx.say("");
        ctx.say(ctx.t("scan-next-step"));
    }
    Ok(Exit::Ok)
}

#[derive(Serialize)]
struct LastScan {
    at: i64,
    completed: bool,
    on_disk: u64,
    savable: u64,
    regenerable: u64,
}

#[derive(Serialize)]
struct Status {
    version: &'static str,
    service: ServiceState,
    daemon: Option<DaemonStatus>,
    automation: bool,
    managed: Vec<ManagedStatus>,
    /// What the stores bring now; `totals` adds up what each operation saved at the time.
    current: CurrentSavings,
    /// Folders that would be better off without a store.
    rewritten: Vec<slimmy_engine::Rewritten>,
    totals: Totals,
    last_scan: Option<LastScan>,
    volumes: Vec<Volume>,
}

pub fn daemon_lines(ctx: &Ctx, status: &DaemonStatus) {
    let i = &ctx.i18n;
    let state = match (&status.job, status.holding.as_deref()) {
        (Some(job), _) => ctx.f("daemon-working", &[("job", (&i.id("job", &job.kind)).into())]),
        (None, Some(reason)) => ctx.f("daemon-holding", &[("reason", (&i.id("holding", reason)).into())]),
        (None, None) if !status.automation => ctx.t("daemon-idle-manual"),
        (None, None) => ctx.t("daemon-idle"),
    };
    ctx.say(ctx.f("daemon-running", &[("pid", (&status.pid.to_string()).into()), ("since", (&i.date_time(status.started_at)).into())]));
    ctx.say(format!("  {state}"));
    if status.paused {
        match status.paused_until {
            Some(until) => ctx.say(format!("  {}", ctx.f("daemon-paused-until", &[("time", (&i.date_time(until)).into())]))),
            None => ctx.say(format!("  {}", ctx.t("daemon-paused"))),
        }
    }
    if let Some(next) = status.next_cycle_at.filter(|_| status.automation && !status.paused) {
        ctx.say(format!("  {}", ctx.f("daemon-next-cycle", &[("time", (&i.date_time(next)).into())])));
    }
    for volume in &status.disk_pressure {
        ctx.warn(ctx.f("daemon-disk-pressure", &[("path", (&volume.display().to_string()).into())]));
    }
}

pub fn status(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    let daemon_status = daemon(engine).and_then(|mut client| match client.ask(&Request::Status) {
        Ok(Response::Status(status)) => Some(*status),
        _ => None,
    });
    let last = engine.last_scan();
    let managed = engine.managed();
    let status = Status {
        version: env!("CARGO_PKG_VERSION"),
        service: slimmy_platform::service::state(),
        daemon: daemon_status,
        automation: engine.config.automation.enabled,
        current: CurrentSavings::of(&managed),
        rewritten: engine.rewritten(slimmy_platform::now()),
        managed,
        totals: engine.totals()?,
        last_scan: last.as_ref().map(|r| LastScan {
            at: r.started_at,
            completed: r.completed,
            on_disk: r.totals.physical,
            savable: r.estimate.non_destructive(),
            regenerable: r.estimate.cleanup,
        }),
        volumes: engine.volumes(),
    };
    ctx.emit(&status)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    let i = &ctx.i18n;
    ctx.heading(format!("Slimmy {}", status.version));
    super::projects::current_savings(ctx, engine, &status.managed);
    let saved = status.totals.saved_compression + status.totals.saved_dedup;
    ctx.say(ctx.f("status-saved", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(saved))).into())]));
    ctx.say(format!(
        "  {}",
        ctx.f(
            "status-saved-detail",
            &[("compression", (&ctx.bytes(status.totals.saved_compression)).into()), ("dedup", (&ctx.bytes(status.totals.saved_dedup)).into())]
        )
    ));
    if status.totals.freed_cleanup > 0 {
        ctx.say(format!("  {}", ctx.f("status-freed-cleanup", &[("size", (&ctx.bytes(status.totals.freed_cleanup)).into())])));
    }
    let served = status.managed.iter().filter(|m| matches!(m.state.as_str(), "mounted" | "native")).count();
    ctx.say(ctx.f("status-managed", &[("count", status.managed.len().into()), ("served", served.into())]));
    for m in status.managed.iter().filter(|m| !matches!(m.state.as_str(), "mounted" | "native")) {
        ctx.warn(format!("{} — {}", show(engine, &m.origin.path), i.id("state", &m.state)));
    }
    if served < status.managed.len() {
        ctx.say(format!("  {}", ctx.t("status-repair-hint")));
    }
    ctx.say("");
    match &status.daemon {
        Some(daemon) => daemon_lines(ctx, daemon),
        None => {
            ctx.say(ctx.t("daemon-not-running"));
            ctx.say(format!("  {}", i.id("service", service_id(status.service))));
        }
    }
    if !status.automation {
        ctx.say(format!("  {}", ctx.t("status-automation-off")));
    }
    ctx.say("");
    match &status.last_scan {
        Some(scan) => {
            ctx.say(ctx.f("status-last-scan", &[("time", (&i.date_time(scan.at)).into()), ("size", (&ctx.bytes(scan.savable)).into())]));
        }
        None => ctx.say(ctx.t("status-no-scan")),
    }
    Ok(Exit::Ok)
}

pub fn service_id(state: ServiceState) -> &'static str {
    match state {
        ServiceState::NotInstalled => "not-installed",
        ServiceState::Installed => "installed",
        ServiceState::Running => "running",
        ServiceState::Unavailable => "unavailable",
    }
}
