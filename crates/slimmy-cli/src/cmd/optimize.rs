//! `slimmy optimize`, `slimmy plan` and `slimmy apply`.

use super::scan::render_scan;
use super::{mode_and_roots, show};
use crate::args::{ApplyArgs, OptimizeArgs, PlanArgs};
use crate::out::{Ctx, Exit, Style};
use slimmy_core::model::{ScanMode, ScanReport};
use slimmy_core::plan::{Action, ActionKind, ApplyReport, Outcome, Plan, Reversibility};
use slimmy_core::{Error, Result};
use slimmy_engine::{Engine, PlanOptions};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

fn plan_file(engine: &Engine) -> PathBuf {
    engine.layout.data_dir.join("last-plan.json")
}

fn target(ctx: &Ctx, engine: &Engine, action: &Action) -> String {
    match &action.kind {
        ActionKind::CompressNative { path, .. }
        | ActionKind::AdoptIntoStore { path }
        | ActionKind::CleanDirectory { path }
        | ActionKind::PruneCache { path }
        | ActionKind::CleanVariants { path }
        | ActionKind::FixAccess { path } => show(engine, path),
        ActionKind::DedupFiles { paths, .. } => {
            let first = paths.first().map(|p| show(engine, p)).unwrap_or_default();
            format!("{} — {first}", ctx.f("count-files", &[("count", paths.len().into())]))
        }
        ActionKind::DockerRemove { context, resources } => {
            format!("{} ({context})", ctx.f("docker-count-resources", &[("count", resources.len().into())]))
        }
        ActionKind::DockerBuildCachePrune { context, .. } => context.clone(),
    }
}

pub fn render_plan(ctx: &Ctx, engine: &Engine, plan: &Plan) {
    if ctx.json {
        return;
    }
    let i = &ctx.i18n;
    ctx.heading(ctx.t("plan-title"));
    if plan.actions.is_empty() {
        ctx.say(ctx.t("plan-empty"));
    } else {
        let headers =
            ["column-number", "column-selected", "column-action", "column-target", "column-estimate", "column-risk", "column-reversibility"]
                .map(|k| ctx.t(k))
                .to_vec();
        let rows: Vec<Vec<String>> = plan
            .actions
            .iter()
            .map(|a| {
                vec![
                    a.id.to_string(),
                    if a.selected { "✓".into() } else { "·".into() },
                    i.id("action", a.kind.id()),
                    target(ctx, engine, a),
                    if matches!(a.kind, ActionKind::PruneCache { .. }) { ctx.t("estimate-after-run") } else { ctx.bytes(a.estimated_savings) },
                    i.id("risk", a.risk.id()),
                    i.id("reversibility", a.reversibility.id()),
                ]
            })
            .collect();
        ctx.table(&headers, &rows, &[0, 4]);
        ctx.say("");
        ctx.say(ctx.f("plan-selected", &[("count", plan.selected().count().into()), ("size", (&ctx.bytes(plan.estimated_savings())).into())]));
        let unselected = plan.actions.iter().filter(|a| !a.selected).count();
        if unselected > 0 {
            ctx.say(ctx.paint(Style::Dim, &ctx.f("plan-unselected", &[("count", unselected.into())])));
        }
    }
    if !plan.skipped.is_empty() {
        let mut by_reason: BTreeMap<&str, usize> = BTreeMap::new();
        for skipped in &plan.skipped {
            *by_reason.entry(skipped.reason.as_str()).or_default() += 1;
        }
        ctx.say("");
        ctx.say(ctx.f("plan-skipped", &[("count", plan.skipped.len().into())]));
        for (reason, count) in by_reason {
            ctx.say(format!("  {count} × {}", i.id("reason", reason)));
        }
    }
}

fn render_applied(ctx: &Ctx, engine: &Engine, plan: &Plan, applied: &ApplyReport) {
    if ctx.json {
        return;
    }
    let i = &ctx.i18n;
    ctx.heading(ctx.t("apply-title"));
    let headers = ["column-number", "column-action", "column-target", "column-outcome", "column-saved"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = applied
        .results
        .iter()
        .map(|r| {
            let action = plan.actions.iter().find(|a| a.id == r.action);
            let (outcome, style) = match &r.outcome {
                Outcome::Done => (ctx.t("outcome-done"), Style::Green),
                Outcome::Skipped { reason } => (format!("{} ({})", ctx.t("outcome-skipped"), i.id("reason", reason)), Style::Yellow),
                Outcome::Failed { error } => (format!("{} ({})", ctx.t("outcome-failed"), i.id("error", &error.code)), Style::Red),
                Outcome::Cancelled => (ctx.t("outcome-cancelled"), Style::Yellow),
            };
            vec![
                r.action.to_string(),
                i.id("action", &r.kind),
                action.map(|a| target(ctx, engine, a)).unwrap_or_default(),
                ctx.paint(style, &outcome),
                ctx.bytes(r.saved()),
            ]
        })
        .collect();
    ctx.table(&headers, &rows, &[0, 4]);
    for result in &applied.results {
        if let Outcome::Failed { error } = &result.outcome {
            ctx.say(format!("  #{}: {}", result.action, error.message));
        }
    }
    ctx.say("");
    let saved = applied.saved_compression + applied.saved_dedup;
    ctx.say(ctx.f(
        "apply-saved",
        &[("size", (&ctx.paint(Style::Green, &ctx.bytes(saved))).into()), ("time", (&i.duration(Duration::from_millis(applied.duration_ms))).into())],
    ));
    ctx.say(format!(
        "  {}",
        ctx.f(
            "status-saved-detail",
            &[("compression", (&ctx.bytes(applied.saved_compression)).into()), ("dedup", (&ctx.bytes(applied.saved_dedup)).into())]
        )
    ));
    if applied.freed_cleanup > 0 {
        ctx.say(format!("  {}", ctx.f("status-freed-cleanup", &[("size", (&ctx.bytes(applied.freed_cleanup)).into())])));
    }
    ctx.say(ctx.paint(Style::Dim, &ctx.t("apply-measured-note")));
    if applied.failed() > 0 {
        ctx.warn(ctx.f("apply-failures", &[("count", applied.failed().into())]));
    }
}

/// Confirm and carry out what is selected in `plan`.
fn execute(ctx: &Ctx, engine: &Engine, plan: &Plan, report: Option<&ScanReport>) -> Result<Exit> {
    let selected = plan.selected().count();
    if selected == 0 {
        ctx.emit(&ApplyReport { plan: plan.id.clone(), ..ApplyReport::default() })?;
        ctx.say(ctx.t("apply-nothing"));
        return Ok(Exit::Ok);
    }
    if plan.selected().any(|a| a.reversibility == Reversibility::RequiresDowntime) && !ctx.json {
        ctx.note(ctx.t("apply-downtime-note"));
    }
    if !ctx.confirm(&ctx.f("apply-confirm", &[("count", selected.into()), ("size", (&ctx.bytes(plan.estimated_savings())).into())]))? {
        return Err(Error::Cancelled);
    }
    let docker = slimmy_docker::Executor::new(engine.config.docker.clone());
    let applied = {
        let meter = ctx.progress();
        engine.apply(plan, report, Some(&docker), &meter, &ctx.cancel)
    };
    ctx.emit(&applied)?;
    render_applied(ctx, engine, plan, &applied);
    Ok(if applied.failed() > 0 { Exit::Partial } else { Exit::Ok })
}

/// Ask, separately and explicitly, whether the deletions offered by the plan are wanted.
/// `--yes` does not answer this question: with nobody to ask, nothing is deleted.
fn offer_cleanup(ctx: &Ctx, plan: &mut Plan) -> Result<()> {
    let offered: Vec<u32> = plan
        .actions
        .iter()
        .filter(|a| {
            !a.selected && matches!(a.kind, ActionKind::CleanDirectory { .. } | ActionKind::PruneCache { .. } | ActionKind::CleanVariants { .. })
        })
        .map(|a| a.id)
        .collect();
    if offered.is_empty() {
        return Ok(());
    }
    let size: u64 = plan.actions.iter().filter(|a| offered.contains(&a.id)).map(|a| a.estimated_savings).sum();
    if !ctx.interactive {
        ctx.note(ctx.t("cleanup-not-asked"));
        return Ok(());
    }
    ctx.note(ctx.t("cleanup-explanation"));
    if ctx.ask_person(&ctx.f("cleanup-confirm", &[("count", offered.len().into()), ("size", (&ctx.bytes(size)).into())])) {
        for action in plan.actions.iter_mut().filter(|a| offered.contains(&a.id)) {
            action.selected = true;
        }
    }
    Ok(())
}

pub fn optimize(ctx: &Ctx, engine: &Engine, args: &OptimizeArgs) -> Result<Exit> {
    let (mode, roots) = mode_and_roots(args.full, &args.paths)?;
    let _lock = engine.job_lock("slimmy optimize")?;
    let report = {
        let meter = ctx.progress();
        engine.scan(mode, roots, &meter, &ctx.cancel)?
    };
    let mut plan = engine.plan(&report, &PlanOptions { include_cleanup: args.cleanup, ..PlanOptions::default() });
    if args.dry_run {
        ctx.emit(&plan)?;
        render_scan(ctx, engine, &report);
        ctx.say("");
        render_plan(ctx, engine, &plan);
        ctx.say("");
        ctx.say(ctx.paint(Style::Dim, &ctx.t("dry-run-note")));
        return Ok(Exit::Ok);
    }
    render_plan(ctx, engine, &plan);
    if !ctx.json {
        ctx.say("");
    }
    if args.cleanup {
        offer_cleanup(ctx, &mut plan)?;
    }
    execute(ctx, engine, &plan, Some(&report))
}

pub fn plan(ctx: &Ctx, engine: &Engine, args: &PlanArgs) -> Result<Exit> {
    let _lock = engine.job_lock("slimmy plan")?;
    let report = match engine.last_scan().filter(|_| !args.rescan) {
        Some(report) => report,
        None => {
            let meter = ctx.progress();
            engine.scan(ScanMode::Quick, Vec::new(), &meter, &ctx.cancel)?
        }
    };
    let plan = engine.plan(&report, &PlanOptions { include_cleanup: args.cleanup, ..PlanOptions::default() });
    let file = plan_file(engine);
    let text = serde_json::to_vec_pretty(&plan).map_err(|e| Error::Invalid(e.to_string()))?;
    std::fs::write(&file, text).map_err(|e| Error::io(file.display().to_string(), e))?;
    ctx.emit(&plan)?;
    render_plan(ctx, engine, &plan);
    if !plan.actions.is_empty() {
        ctx.say("");
        ctx.say(ctx.t("plan-next-step"));
    }
    Ok(Exit::Ok)
}

pub fn apply(ctx: &Ctx, engine: &Engine, args: &ApplyArgs) -> Result<Exit> {
    let file = plan_file(engine);
    let text = match std::fs::read(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(Error::NotFound(ctx.t("apply-no-plan"))),
        Err(e) => return Err(Error::io(file.display().to_string(), e)),
    };
    let mut plan: Plan = serde_json::from_slice(&text).map_err(|e| Error::Invalid(format!("{}: {e}", file.display())))?;
    for id in args.only.iter().chain(&args.except) {
        if !plan.actions.iter().any(|a| a.id == *id) {
            return Err(Error::Invalid(ctx.f("apply-unknown-action", &[("number", (&id.to_string()).into())])));
        }
    }
    for action in &mut plan.actions {
        if !args.only.is_empty() {
            // Naming an action is the explicit choice the plan was waiting for.
            action.selected = args.only.contains(&action.id);
        }
        if args.except.contains(&action.id) {
            action.selected = false;
        }
    }
    let _lock = engine.job_lock("slimmy apply")?;
    render_plan(ctx, engine, &plan);
    if !ctx.json {
        ctx.say("");
    }
    if plan.has_irreversible() && !ctx.json {
        ctx.note(ctx.t("cleanup-explanation"));
    }
    let report = engine.last_scan();
    let exit = execute(ctx, engine, &plan, report.as_ref())?;
    // A plan describes the disk as it was; it is not meant to be replayed.
    let _ = std::fs::remove_file(&file);
    Ok(exit)
}
