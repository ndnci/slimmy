//! `slimmy disk`: how the disks wear, and telling them about the space that was freed.

use crate::args::DiskCommand;
use crate::out::{Ctx, Exit, Style};
use slimmy_core::Result;
use slimmy_engine::{DiskAlert, Engine};
use slimmy_platform::disk::{self, Trim};
use std::path::PathBuf;

/// Freeing this much at once is worth telling an SSD about before the weekly TRIM.
const WORTH_A_TRIM: u64 = 10 << 30;

/// What looks wrong with a disk, in a sentence.
pub fn alert_text(ctx: &Ctx, alert: &DiskAlert) -> String {
    let key = format!("disk-alert-{}", alert.id());
    match *alert {
        DiskAlert::Worn { percent } => ctx.f(&key, &[("percent", (&ctx.i18n.percent(f64::from(percent))).into())]),
        DiskAlert::WearingFast { months_left } => ctx.f(&key, &[("months", (&ctx.i18n.number(u64::from(months_left))).into())]),
        DiskAlert::UnusualWrites { per_day, usual } => ctx.f(&key, &[("size", (&ctx.bytes(per_day)).into()), ("usual", (&ctx.bytes(usual)).into())]),
    }
}

pub fn disk(ctx: &Ctx, engine: &Engine, command: Option<DiskCommand>) -> Result<Exit> {
    match command {
        None => show(ctx, engine),
        Some(DiskCommand::Trim) => {
            if ctx.interactive {
                ctx.note(ctx.t("disk-trim-password"));
            }
            let announced = engine.trim_disks(ctx.interactive)?;
            ctx.emit(&serde_json::json!({ "announced_bytes": announced }))?;
            ctx.say(ctx.f("disk-trim-done", &[("size", (&ctx.bytes(announced)).into())]));
            Ok(Exit::Ok)
        }
    }
}

fn show(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    let state = engine.disks();
    ctx.emit(&state)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    if state.disks.is_empty() {
        ctx.say(ctx.t("disk-none"));
        return Ok(Exit::Ok);
    }
    for status in &state.disks {
        let d = &status.disk;
        let size = ctx.bytes(d.size);
        ctx.heading(if d.model.is_empty() { format!("{} ({size})", d.name) } else { format!("{} ({}, {size})", d.model, d.name) });
        let volumes = status.volumes.iter().map(|v| v.display().to_string()).collect::<Vec<_>>().join(", ");
        ctx.say(format!("  {}", ctx.f("disk-volumes", &[("paths", (&volumes).into())])));
        ctx.say(format!(
            "  {}",
            ctx.t(match d.trim {
                Trim::Supported => "disk-trim-supported",
                Trim::Blocked => "disk-trim-blocked",
                Trim::Unsupported => "disk-trim-unsupported",
            })
        ));
        match status.wear {
            Some(wear) => {
                ctx.say(format!("  {}", ctx.f("disk-wear", &[("percent", (&ctx.i18n.percent(f64::from(wear.percent_used))).into())])));
                if let Some(written) = wear.written {
                    ctx.say(format!("  {}", ctx.f("disk-lifetime-written", &[("size", (&ctx.bytes(written)).into())])));
                }
            }
            None if d.rotational => {}
            None => ctx.say(format!("  {}", ctx.t("disk-wear-unknown"))),
        }
        ctx.say(format!(
            "  {}",
            match status.written_per_day {
                Some(bytes) => ctx.f("disk-written-per-day", &[("size", (&ctx.bytes(bytes)).into())]),
                None => ctx.t("disk-written-unknown"),
            }
        ));
        if let Some(alert) = &status.alert {
            ctx.say(format!("  {} {}", ctx.paint(Style::Yellow, "!"), alert_text(ctx, alert)));
        }
        ctx.say("");
    }
    if let Some(bytes) = state.slimmy_per_day {
        ctx.say(ctx.f("disk-slimmy-per-day", &[("size", (&ctx.bytes(bytes)).into())]));
    }
    if let Some(on) = state.trim.scheduled {
        ctx.say(ctx.t(if on { "disk-schedule-on" } else { "disk-schedule-off" }));
    }
    if let Some(last) = state.trim.last {
        ctx.say(ctx.f("disk-schedule-last", &[("when", (&ctx.i18n.date_time(last)).into())]));
    }
    Ok(Exit::Ok)
}

/// Free space of the user's volume, when it lies on an SSD that TRIM reaches.
pub struct FreeSpace {
    home: PathBuf,
    available: u64,
}

impl FreeSpace {
    pub fn now() -> Option<FreeSpace> {
        let home = std::env::home_dir()?;
        let volumes = slimmy_platform::list_volumes();
        let volume = slimmy_platform::volume_for(&volumes, &home)?;
        let reached = disk::behind(volume.device.as_ref()).iter().any(|d| !d.rotational && d.trim == Trim::Supported);
        reached.then_some(FreeSpace { available: volume.available, home })
    }

    /// After a command that may have freed a lot, say how to announce it to the disk now.
    pub fn hint(self, ctx: &Ctx) {
        let volumes = slimmy_platform::list_volumes();
        let Some(volume) = slimmy_platform::volume_for(&volumes, &self.home) else { return };
        let freed = volume.available.saturating_sub(self.available);
        if freed >= WORTH_A_TRIM {
            ctx.note(ctx.f("disk-trim-hint", &[("size", (&ctx.bytes(freed)).into())]));
        }
    }
}
