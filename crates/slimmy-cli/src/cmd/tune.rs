//! `slimmy tune`: tool settings that keep space from being used in the first place.

use super::show;
use crate::args::TuneCommand;
use crate::out::{Ctx, Exit};
use slimmy_core::Result;
use slimmy_engine::{Engine, Tuning};

/// The message key of a setting's description: `tuning-rust-dev-line-tables-only`.
pub fn key(id: &str) -> String {
    format!("tuning-{}", id.replace('.', "-"))
}

pub fn tune(ctx: &Ctx, engine: &Engine, command: TuneCommand) -> Result<Exit> {
    match command {
        TuneCommand::List => list(ctx, engine),
        TuneCommand::Apply { id } => {
            let tuning = engine.apply_tuning(&id)?;
            ctx.emit(&tuning)?;
            let file = show(engine, &tuning.file);
            ctx.say(ctx.f("tune-applied", &[("id", id.as_str().into()), ("file", file.as_str().into())]));
            Ok(Exit::Ok)
        }
        TuneCommand::Undo { id } => {
            let tuning = engine.undo_tuning(&id)?;
            ctx.emit(&tuning)?;
            let file = show(engine, &tuning.file);
            ctx.say(ctx.f("tune-undone", &[("id", id.as_str().into()), ("file", file.as_str().into())]));
            Ok(Exit::Ok)
        }
    }
}

fn list(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    let tunings: Vec<Tuning> = engine.tunings();
    ctx.emit(&tunings)?;
    if ctx.json {
        return Ok(Exit::Ok);
    }
    ctx.heading(ctx.t("tune-title"));
    if tunings.is_empty() {
        ctx.say(ctx.t("tune-empty"));
        return Ok(Exit::Ok);
    }
    let headers = ["tune-column-id", "tune-column-setting", "tune-column-state"].map(|k| ctx.t(k)).to_vec();
    let rows: Vec<Vec<String>> = tunings
        .iter()
        .map(|t| {
            vec![
                t.id.clone(),
                format!("{}\n{}: {} = {}", ctx.t(&key(&t.id)), show(engine, &t.file), t.key, t.value),
                ctx.i18n.id("tune-state", &t.state),
            ]
        })
        .collect();
    ctx.table(&headers, &rows, &[]);
    ctx.note(ctx.t("tune-note"));
    Ok(Exit::Ok)
}
