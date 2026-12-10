//! `slimmy docker`: analysis, selective cleanup, protections, build cache, volumes.

use super::reload_daemon;
use crate::args::{ContextArg, DockerCacheArgs, DockerCacheCommand, DockerCleanupArgs, DockerCommand, DockerProtectArgs, DockerVolumesArgs};
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::units::parse_bytes;
use slimmy_core::{Error, Result};
use slimmy_docker::execute::Outcome;
use slimmy_docker::model::{DockerReport, Protection, short_id};
use slimmy_docker::{CleanupOptions, CleanupPlan, Context, Executor, analyze, contexts, daemon_json, plan_cleanup};
use slimmy_engine::Engine;

fn pick(ctx: &Ctx, engine: &Engine, wanted: &ContextArg) -> Result<Context> {
    if !engine.config.docker.enabled {
        return Err(Error::Refused(ctx.t("docker-disabled")));
    }
    let all = contexts();
    match &wanted.context {
        Some(name) => all.into_iter().find(|c| &c.name == name).ok_or_else(|| Error::NotFound(format!("Docker context {name}"))),
        None => all.iter().find(|c| c.current).or(all.first()).cloned().ok_or_else(|| Error::NotFound(ctx.t("docker-not-found"))),
    }
}

fn read(ctx: &Ctx, engine: &Engine, wanted: &ContextArg) -> Result<DockerReport> {
    analyze(&pick(ctx, engine, wanted)?, &engine.config.docker)
}

fn protection(ctx: &Ctx, protection: &Option<Protection>) -> String {
    protection.as_ref().map(|p| ctx.i18n.id("protection", &p.reason)).unwrap_or_else(|| "—".into())
}

fn summary(ctx: &Ctx, report: &DockerReport) {
    let t = &report.totals;
    ctx.heading(ctx.f("docker-title", &[("context", (&report.context.name).into()), ("version", (&report.engine.version).into())]));
    let headers = ["column-kind", "column-count", "column-on-disk", "column-unused"].map(|k| ctx.t(k)).to_vec();
    let rows = vec![
        vec![ctx.t("docker-images"), report.images.len().to_string(), ctx.bytes(t.images_bytes), ctx.bytes(t.unused_images_exclusive_bytes)],
        vec![
            ctx.t("docker-containers"),
            report.containers.len().to_string(),
            ctx.bytes(t.containers_rw_bytes),
            ctx.bytes(t.stopped_containers_rw_bytes),
        ],
        vec![ctx.t("docker-volumes"), report.volumes.len().to_string(), ctx.bytes(t.volumes_bytes), ctx.bytes(t.unused_volumes_bytes)],
        vec![
            ctx.t("docker-build-cache"),
            report.build_cache.len().to_string(),
            ctx.bytes(t.build_cache_bytes),
            ctx.bytes(t.build_cache_bytes.saturating_sub(t.build_cache_in_use_bytes)),
        ],
    ];
    ctx.table(&headers, &rows, &[1, 2, 3]);
    ctx.say(ctx.paint(Style::Dim, &ctx.t("docker-volumes-note")));
    if report.coolify.detected {
        ctx.say("");
        ctx.say(ctx.t("docker-coolify"));
    }
    if !report.advice.is_empty() {
        ctx.say("");
        ctx.heading(ctx.t("docker-advice-title"));
        for advice in &report.advice {
            let mut line = ctx.i18n.id("advice", &advice.id);
            if let Some(subject) = &advice.subject {
                line.push_str(&format!(" [{subject}]"));
            }
            if let Some(bytes) = advice.bytes {
                line.push_str(&format!(" ({})", ctx.bytes(bytes)));
            }
            ctx.say(format!("  • {line}"));
        }
    }
}

fn details(ctx: &Ctx, report: &DockerReport) {
    let i = &ctx.i18n;
    ctx.say("");
    ctx.heading(ctx.t("docker-images"));
    let headers = ["column-name", "column-id", "column-created", "column-on-disk", "column-used-by", "column-protection"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = report
        .images
        .iter()
        .map(|im| {
            vec![im.display_name(), short_id(&im.id), i.date(im.created), ctx.bytes(im.size), im.used_by.join(", "), protection(ctx, &im.protection)]
        })
        .collect();
    ctx.table(&headers, &rows, &[3]);
    ctx.say("");
    ctx.heading(ctx.t("docker-containers"));
    let headers = ["column-name", "column-image", "column-state", "column-on-disk", "column-protection"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = report
        .containers
        .iter()
        .map(|c| {
            vec![c.name.clone(), c.image.clone(), c.state.clone(), c.size_rw.map_or("—".into(), |s| ctx.bytes(s)), protection(ctx, &c.protection)]
        })
        .collect();
    ctx.table(&headers, &rows, &[3]);
    ctx.say("");
    volumes_table(ctx, report);
    ctx.say("");
    ctx.heading(ctx.t("docker-networks"));
    let headers = ["column-name", "column-driver", "column-used-by", "column-protection"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> =
        report.networks.iter().map(|n| vec![n.name.clone(), n.driver.clone(), n.used_by.join(", "), protection(ctx, &n.protection)]).collect();
    ctx.table(&headers, &rows, &[]);
    if !report.builders.is_empty() {
        ctx.say("");
        builders_table(ctx, report);
    }
}

fn volumes_table(ctx: &Ctx, report: &DockerReport) {
    ctx.heading(ctx.t("docker-volumes"));
    let headers = ["column-name", "column-on-disk", "column-used-by", "column-protection"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = report
        .volumes
        .iter()
        .map(|v| {
            let name = if v.anonymous {
                format!("{}… ({})", v.name.chars().take(12).collect::<String>(), ctx.t("docker-anonymous"))
            } else {
                v.name.clone()
            };
            vec![name, v.size.map_or("—".into(), |s| ctx.bytes(s)), v.used_by.join(", "), protection(ctx, &v.protection)]
        })
        .collect();
    ctx.table(&headers, &rows, &[1]);
}

fn builders_table(ctx: &Ctx, report: &DockerReport) {
    ctx.heading(ctx.t("docker-builders"));
    let headers = ["column-name", "column-driver", "column-gc"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = report
        .builders
        .iter()
        .map(|b| {
            vec![
                format!("{}{}", b.name, if b.current { " *" } else { "" }),
                b.driver.clone(),
                if b.has_gc_policy { ctx.t("word-yes") } else { ctx.t("word-no") },
            ]
        })
        .collect();
    ctx.table(&headers, &rows, &[]);
}

fn render_cleanup(ctx: &Ctx, plan: &CleanupPlan) {
    let i = &ctx.i18n;
    ctx.heading(ctx.t("docker-cleanup-title"));
    if plan.is_empty() {
        ctx.say(ctx.t("docker-cleanup-empty"));
    }
    if !plan.remove.is_empty() {
        let headers = ["column-kind", "column-name", "column-id", "column-on-disk"].map(|k| ctx.t(k)).to_vec();
        let rows: Vec<Vec<String>> =
            plan.remove.iter().map(|r| vec![i.id("docker-kind", &r.kind), r.name.clone(), short_id(&r.id), ctx.bytes(r.size)]).collect();
        ctx.table(&headers, &rows, &[3]);
    }
    if let Some(cache) = &plan.build_cache {
        ctx.say(ctx.f("docker-cleanup-cache", &[("size", (&ctx.bytes(cache.estimated_bytes)).into())]));
    }
    if !plan.is_empty() {
        ctx.say(ctx.f("docker-cleanup-estimate", &[("size", (&ctx.bytes(plan.estimated_bytes)).into())]));
    }
    if !plan.kept.is_empty() {
        ctx.say("");
        ctx.say(ctx.f("docker-cleanup-kept", &[("count", plan.kept.len().into())]));
        for kept in plan.kept.iter().take(20) {
            ctx.say(format!(
                "  {} {} — {}",
                i.id("docker-kind", &kept.resource.kind),
                kept.resource.name,
                i.id("protection", &kept.protection.reason)
            ));
        }
    }
    ctx.say(ctx.paint(Style::Dim, &ctx.t("docker-volumes-never")));
}

fn outcomes(ctx: &Ctx, outcomes: &[Outcome]) -> usize {
    let i = &ctx.i18n;
    let mut failed = 0;
    for outcome in outcomes {
        let style = match outcome.status.as_str() {
            "removed" => Style::Green,
            "failed" => {
                failed += 1;
                Style::Red
            }
            _ => Style::Yellow,
        };
        let detail = if outcome.detail.is_empty() { String::new() } else { format!(" ({})", outcome.detail) };
        ctx.say(format!(
            "  {} {} — {}{detail}",
            i.id("docker-kind", &outcome.resource.kind),
            outcome.resource.name,
            ctx.paint(style, &i.id("docker-outcome", &outcome.status))
        ));
    }
    failed
}

fn cleanup(ctx: &Ctx, engine: &Engine, args: &DockerCleanupArgs) -> Result<Exit> {
    #[derive(Serialize)]
    struct Done {
        plan: CleanupPlan,
        outcomes: Vec<Outcome>,
        bytes_before: u64,
        bytes_after: u64,
        build_cache_reclaimed: u64,
    }
    let report = read(ctx, engine, &args.context)?;
    let config = &engine.config.docker;
    let options = CleanupOptions {
        images: !args.no_images,
        stopped_containers: args.containers || config.prune_stopped_containers,
        unused_networks: args.networks || config.prune_unused_networks,
        build_cache: !args.no_build_cache,
    };
    let plan = plan_cleanup(&report, config, options);
    if !ctx.json {
        render_cleanup(ctx, &plan);
    }
    if args.dry_run || plan.is_empty() {
        ctx.emit(&plan)?;
        if args.dry_run && !plan.is_empty() {
            ctx.say(ctx.paint(Style::Dim, &ctx.t("dry-run-note")));
        }
        return Ok(Exit::Ok);
    }
    ctx.say("");
    if !ctx.confirm(&ctx.f("docker-cleanup-confirm", &[("count", (plan.remove.len() + usize::from(plan.build_cache.is_some())).into())]))? {
        return Err(Error::Cancelled);
    }
    let _lock = engine.job_lock("slimmy docker cleanup")?;
    let executor = Executor::new(config.clone());
    let mut done = Done { plan: plan.clone(), outcomes: Vec::new(), bytes_before: 0, bytes_after: 0, build_cache_reclaimed: 0 };
    let mut failed = 0;
    if !plan.remove.is_empty() {
        let (results, before, after) = executor.remove(&plan.context, &plan.remove, &ctx.cancel)?;
        failed += outcomes(ctx, &results);
        done.outcomes = results;
        (done.bytes_before, done.bytes_after) = (before, after);
    }
    if let Some(cache) = &plan.build_cache {
        match executor.prune_build_cache(&plan.context, None, cache.keep_bytes, cache.older_than_hours) {
            Ok((before, after)) => done.build_cache_reclaimed = before.saturating_sub(after),
            Err(error) => {
                failed += 1;
                ctx.warn(format!("{}: {error}", ctx.t("docker-build-cache")));
            }
        }
    }
    ctx.emit(&done)?;
    let freed = done.bytes_before.saturating_sub(done.bytes_after) + done.build_cache_reclaimed;
    ctx.say(ctx.f("docker-cleanup-done", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(freed))).into())]));
    Ok(if failed > 0 { Exit::Partial } else { Exit::Ok })
}

fn protect(ctx: &Ctx, engine: &mut Engine, args: &DockerProtectArgs) -> Result<Exit> {
    let changes = !args.label.is_empty() || !args.image.is_empty() || !args.compose_project.is_empty();
    if args.remove && !changes {
        return Err(Error::Invalid(ctx.t("docker-protect-remove-what")));
    }
    {
        let docker = &mut engine.config.docker;
        for (list, values) in [
            (&mut docker.protect_labels, &args.label),
            (&mut docker.protect_images, &args.image),
            (&mut docker.protect_compose_projects, &args.compose_project),
        ] {
            for value in values {
                if args.remove {
                    list.retain(|existing| existing != value);
                } else if !list.contains(value) {
                    list.push(value.clone());
                }
            }
        }
    }
    if changes {
        engine.config.validate()?;
        engine.config.save_to(&engine.layout.config_file)?;
        reload_daemon(ctx, engine);
    }
    let docker = &engine.config.docker;
    ctx.emit(
        &serde_json::json!({ "labels": docker.protect_labels, "images": docker.protect_images, "compose_projects": docker.protect_compose_projects }),
    )?;
    ctx.heading(ctx.t("docker-protect-title"));
    let dash = |list: &[String]| if list.is_empty() { "—".to_string() } else { list.join(", ") };
    ctx.say(format!("{}: {}", ctx.t("docker-protect-labels"), dash(&docker.protect_labels)));
    ctx.say(format!("{}: {}", ctx.t("docker-protect-images"), dash(&docker.protect_images)));
    ctx.say(format!("{}: {}", ctx.t("docker-protect-compose"), dash(&docker.protect_compose_projects)));
    ctx.say(ctx.paint(Style::Dim, &ctx.t("docker-protect-always")));
    Ok(Exit::Ok)
}

fn cache(ctx: &Ctx, engine: &Engine, args: &DockerCacheArgs) -> Result<Exit> {
    match &args.command {
        None | Some(DockerCacheCommand::Status) => {
            let report = read(ctx, engine, &args.context)?;
            ctx.emit(&serde_json::json!({ "totals": report.totals, "records": report.build_cache, "builders": report.builders }))?;
            if ctx.json {
                return Ok(Exit::Ok);
            }
            ctx.heading(ctx.t("docker-build-cache"));
            ctx.say(ctx.f(
                "docker-cache-summary",
                &[
                    ("size", (&ctx.bytes(report.totals.build_cache_bytes)).into()),
                    ("count", report.build_cache.len().into()),
                    ("in_use", (&ctx.bytes(report.totals.build_cache_in_use_bytes)).into()),
                ],
            ));
            let mut records: Vec<_> = report.build_cache.iter().filter(|r| !r.shared).collect();
            records.sort_by_key(|r| std::cmp::Reverse(r.size));
            let headers = ["column-id", "column-kind", "column-on-disk", "column-last-used", "column-description"].map(|k| ctx.t(k)).to_vec();
            let rows: Vec<Vec<String>> = records
                .iter()
                .take(15)
                .map(|r| {
                    let used =
                        r.last_used_at.as_deref().and_then(slimmy_docker::policy::parse_timestamp).map_or("—".into(), |at| ctx.i18n.date(at));
                    vec![short_id(&r.id), r.kind.clone(), ctx.bytes(r.size), used, r.description.chars().take(48).collect()]
                })
                .collect();
            if !rows.is_empty() {
                ctx.table(&headers, &rows, &[2]);
            }
            if !report.builders.is_empty() {
                ctx.say("");
                builders_table(ctx, &report);
            }
            ctx.say("");
            ctx.say(ctx.paint(Style::Dim, &ctx.t("docker-cache-gc-hint")));
            Ok(Exit::Ok)
        }
        Some(DockerCacheCommand::Prune { keep, older_than }) => {
            let context = pick(ctx, engine, &args.context)?;
            let config = &engine.config.docker;
            let keep = match keep {
                Some(text) => Some(parse_bytes(text)?),
                None => (config.build_cache_budget_bytes > 0).then_some(config.build_cache_budget_bytes),
            };
            let older = older_than.or(Some(config.build_cache_min_age_hours)).filter(|h| *h > 0);
            if !ctx.confirm(&ctx.t("docker-cache-prune-confirm"))? {
                return Err(Error::Cancelled);
            }
            let _lock = engine.job_lock("slimmy docker cache prune")?;
            let (before, after) = Executor::new(config.clone()).prune_build_cache(&context.name, None, keep, older)?;
            ctx.emit(&serde_json::json!({ "bytes_before": before, "bytes_after": after }))?;
            ctx.say(ctx.f("docker-cleanup-done", &[("size", (&ctx.paint(Style::Green, &ctx.bytes(before.saturating_sub(after)))).into())]));
            Ok(Exit::Ok)
        }
        Some(DockerCacheCommand::Gc { budget, write, file }) => {
            let report = read(ctx, engine, &args.context)?;
            let budget = match budget {
                Some(text) => parse_bytes(text)?,
                None if engine.config.docker.build_cache_budget_bytes > 0 => engine.config.docker.build_cache_budget_bytes,
                None => return Err(Error::Invalid(ctx.t("docker-gc-needs-budget"))),
            };
            if report.engine.desktop {
                return Err(Error::Unsupported(ctx.t("docker-gc-desktop")));
            }
            let path = file.clone().unwrap_or_else(|| daemon_json::default_path(report.engine.rootless, &engine.env.home));
            let current = match std::fs::read_to_string(&path) {
                Ok(text) => Some(text),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(Error::io(path.display().to_string(), e)),
            };
            let proposal = daemon_json::propose(current.as_deref(), budget, &report.engine.version)?;
            let checked = daemon_json::validate(&proposal.after);
            if let Some(Err(error)) = checked {
                return Err(error);
            }
            let mut written = false;
            let mut backup = None;
            if !ctx.json {
                ctx.heading(path.display().to_string());
                if !proposal.changed {
                    ctx.say(ctx.t("docker-gc-unchanged"));
                } else {
                    ctx.say(proposal.after.trim_end());
                    ctx.say("");
                    ctx.say(ctx.paint(Style::Dim, &ctx.t(if checked.is_some() { "docker-gc-validated" } else { "docker-gc-not-validated" })));
                }
            }
            if *write && proposal.changed {
                if !ctx.confirm(&ctx.f("docker-gc-confirm", &[("path", (&path.display().to_string()).into())]))? {
                    return Err(Error::Cancelled);
                }
                backup = daemon_json::apply(&path, &proposal, slimmy_platform::now())?;
                written = true;
                ctx.say(ctx.t("docker-gc-written"));
                if let Some(backup) = &backup {
                    ctx.say(ctx.f("docker-gc-backup", &[("path", (&backup.display().to_string()).into())]));
                }
                // Restarting Docker stops containers: that moment is the user's to choose.
                ctx.say(ctx.t("docker-gc-restart"));
            } else if proposal.changed {
                ctx.say(ctx.t("docker-gc-how-to-write"));
            }
            ctx.emit(&serde_json::json!({ "path": path, "changed": proposal.changed, "written": written, "backup": backup, "validated": checked.is_some(), "content": proposal.after }))?;
            Ok(Exit::Ok)
        }
    }
}

fn volumes(ctx: &Ctx, engine: &Engine, args: &DockerVolumesArgs) -> Result<Exit> {
    if args.remove.is_empty() {
        let report = read(ctx, engine, &args.context)?;
        ctx.emit(&report.volumes)?;
        if !ctx.json {
            volumes_table(ctx, &report);
            ctx.say("");
            ctx.say(ctx.paint(Style::Dim, &ctx.t("docker-volumes-never")));
        }
        return Ok(Exit::Ok);
    }
    let context = pick(ctx, engine, &args.context)?;
    ctx.note(ctx.t("docker-volumes-remove-warning"));
    for name in &args.remove {
        ctx.note(format!("  {name}"));
    }
    if !ctx.confirm(&ctx.f("docker-volumes-remove-confirm", &[("count", args.remove.len().into())]))? {
        return Err(Error::Cancelled);
    }
    let _lock = engine.job_lock("slimmy docker volumes")?;
    let results = Executor::new(engine.config.docker.clone()).remove_volumes(&context.name, &args.remove)?;
    ctx.emit(&results)?;
    let failed = outcomes(ctx, &results);
    Ok(if failed > 0 || results.iter().any(|o| o.status != "removed") { Exit::Partial } else { Exit::Ok })
}

pub fn docker(ctx: &Ctx, mut engine: Engine, command: DockerCommand) -> Result<Exit> {
    match command {
        DockerCommand::Status(context) => {
            let report = read(ctx, &engine, &context)?;
            ctx.emit(&serde_json::json!({ "context": report.context, "engine": report.engine, "totals": report.totals, "coolify": report.coolify, "advice": report.advice }))?;
            if !ctx.json {
                summary(ctx, &report);
            }
            Ok(Exit::Ok)
        }
        DockerCommand::Scan(context) => {
            let report = read(ctx, &engine, &context)?;
            ctx.emit(&report)?;
            if !ctx.json {
                summary(ctx, &report);
                details(ctx, &report);
            }
            Ok(Exit::Ok)
        }
        DockerCommand::Cleanup(args) => cleanup(ctx, &engine, &args),
        DockerCommand::Protect(args) => protect(ctx, &mut engine, &args),
        DockerCommand::Cache(args) => cache(ctx, &engine, &args),
        DockerCommand::Volumes(args) => volumes(ctx, &engine, &args),
    }
}
