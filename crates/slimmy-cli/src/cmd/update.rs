//! `slimmy update`: look for a new version and install it where Slimmy can do it itself.

use crate::args::UpdateArgs;
use crate::out::{Ctx, Exit, Style};
use serde::Serialize;
use slimmy_core::{Config, Error, Result};
use slimmy_engine::Layout;
use slimmy_update::{Check, Installation};

#[derive(Serialize)]
struct Report {
    #[serde(flatten)]
    check: Check,
    installation: Installation,
    /// Whether `slimmy update` can install it by itself.
    updates_itself: bool,
    /// How to install it otherwise: a command or a page.
    how_to: Option<String>,
    installed: bool,
    daemon_restarted: bool,
}

pub fn update(ctx: &Ctx, args: &UpdateArgs) -> Result<Exit> {
    let layout = Layout::user();
    let channel = match &args.channel {
        Some(channel) => channel.clone(),
        None => Config::load_from(&layout.config_file)?.updates.channel,
    };
    if !["auto", "stable", "pre-release"].contains(&channel.as_str()) {
        return Err(Error::Invalid(format!("--channel must be auto, stable or pre-release, not {channel:?}")));
    }
    ctx.note(ctx.t("update-checking"));
    let check = slimmy_update::check(&channel)?;
    let installation = Installation::detect();
    let mut report = Report {
        updates_itself: installation.updates_itself(),
        how_to: check.latest.as_ref().map(|release| installation.how_to(release)),
        installation: installation.clone(),
        check: check.clone(),
        installed: false,
        daemon_restarted: false,
    };
    let Some(release) = check.latest.as_ref().filter(|_| check.update_available) else {
        match &check.latest {
            Some(_) => ctx.say(ctx.f("update-up-to-date", &[("version", check.current.as_str().into())])),
            None => ctx.say(ctx.t("update-none-published")),
        }
        ctx.emit(&report)?;
        return Ok(Exit::Ok);
    };

    ctx.say(
        ctx.paint(
            Style::Bold,
            &ctx.f("update-available", &[("version", release.version.as_str().into()), ("current", check.current.as_str().into())]),
        ),
    );
    ctx.say(ctx.f("update-notes", &[("url", release.url.as_str().into())]));
    if !installation.updates_itself() {
        let key = match installation {
            Installation::Debian { .. } | Installation::Rpm { .. } => "update-how-package",
            Installation::Other => "update-how-source",
            _ => "update-how-page",
        };
        ctx.say("");
        ctx.say(ctx.t(key));
        ctx.say(format!("  {}", installation.how_to(release)));
        ctx.emit(&report)?;
        return Ok(Exit::Ok);
    }
    if args.check {
        ctx.say(ctx.t("update-check-only"));
        ctx.emit(&report)?;
        return Ok(Exit::Ok);
    }
    if !ctx.confirm(&ctx.f("update-confirm", &[("version", release.version.as_str().into())]))? {
        return Err(Error::Cancelled);
    }

    let daemon_was_running = slimmy_ipc::Client::connect(&layout.runtime_dir.join("daemon.sock"), "cli").is_ok();
    ctx.note(ctx.f("update-installing", &[("version", release.version.as_str().into())]));
    slimmy_update::install(&installation, release, &mut |line| ctx.note(format!("  {line}")))?;
    report.installed = true;
    ctx.say(ctx.f("update-installed", &[("version", release.version.as_str().into())]));
    if daemon_was_running {
        match slimmy_update::restart_daemon(&installation) {
            Ok(()) => {
                report.daemon_restarted = true;
                ctx.say(ctx.t("update-daemon-restarted"));
            }
            Err(e) => ctx.warn(ctx.f("update-daemon-restart-failed", &[("reason", e.to_string().as_str().into())])),
        }
    }
    ctx.emit(&report)?;
    Ok(Exit::Ok)
}
