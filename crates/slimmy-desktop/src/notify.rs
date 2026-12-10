//! System notifications when a job ends, as the configuration allows.

use crate::state::{Finished, JobKind, f, t};
use gpui::{App, SystemNotification};
use slimmy_core::Config;

pub fn finished(kind: &JobKind, finished: &Finished, config: Option<&Config>, cx: &mut App) {
    let Some(config) = config else { return };
    let n = &config.notifications;
    if !n.enabled {
        return;
    }
    let i18n = crate::state::i18n(cx);
    let (title, body) = match finished {
        Finished::Optimize(report) if n.on_completion && report.failed() == 0 => {
            let saved = report.saved_compression + report.saved_dedup + report.freed_cleanup;
            (t(cx, "app-name"), f(cx, "notice-optimized", &[("size", i18n.bytes(saved).as_str().into())]))
        }
        Finished::Optimize(report) if n.on_error && report.failed() > 0 => (t(cx, "app-name"), t(cx, "notice-action-failed")),
        Finished::Failed(_) if n.on_error && *kind != JobKind::Docker => (t(cx, "app-name"), t(cx, "notice-action-failed")),
        Finished::Scan(report, _) if n.on_completion => {
            let savable = report.estimate.compression + report.estimate.dedup;
            (t(cx, "app-name"), f(cx, "desk-notice-scanned", &[("size", i18n.bytes(savable).as_str().into())]))
        }
        _ => return,
    };
    cx.show_system_notification(SystemNotification { tag: "slimmy-job".into(), title, body, actions: Vec::new() });
}
