//! Activity: what runs now, what is scheduled, what was interrupted, what failed, and the
//! full history of measured results, with the daemon's diagnostics.

use super::{header, table};
use crate::app::View;
use crate::state::{Daemon, f, i18n, t};
use crate::ui::{self, button, theme};
use gpui::{AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, rems};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// A history kind (`adopt-into-store`, `restore`, `repair`...) in words.
pub fn kind_label(kind: &str, cx: &App) -> String {
    let i18n = i18n(cx);
    if i18n.has(&format!("action-{kind}")) {
        i18n.id("action", kind)
    } else if i18n.has(&format!("desk-job-{kind}")) {
        i18n.id("desk-job", kind)
    } else {
        kind.to_string()
    }
}

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(data) = view.data() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let busy = view.s.busy();
    let mut page = div().flex().flex_col().gap(rems(1.2));
    let export = view.act(|s, cx| s.export_history(cx));
    page = page.child(header(
        t(cx, "desk-nav-activity"),
        Some(t(cx, "desk-activity-subtitle")),
        vec![button("export", t(cx, "desk-export-csv")).icon("copy").disabled(data.history.is_empty()).on_click(export).into_any_element()],
        cx,
    ));

    // Now and next.
    let mut now = ui::card(cx).child(ui::heading(t(cx, "desk-now-title"), 2, cx));
    match &view.s.job {
        Some(job) => now = now.child(crate::app::job_progress(job, view, cx)),
        None => now = now.child(ui::muted(t(cx, "desk-no-job"), cx)),
    }
    match &data.daemon {
        Daemon::Running(status) => {
            if let Some(job) = &status.job {
                now = now.child(ui::field(
                    t(cx, "desk-daemon"),
                    f(
                        cx,
                        "desk-daemon-job",
                        &[
                            ("job", i18n.id("job", &job.kind).as_str().into()),
                            ("time", i18n.date_time(job.started_at).as_str().into()),
                            ("origin", i18n.id("desk-origin", &job.origin).as_str().into()),
                        ],
                    ),
                    cx,
                ));
            }
            let next: SharedString = if status.paused {
                match status.paused_until {
                    Some(until) => i18n.get("daemon-paused-until", &[("time", i18n.date_time(until).as_str().into())]).into(),
                    None => t(cx, "daemon-paused"),
                }
            } else if !status.automation {
                t(cx, "daemon-idle-manual")
            } else {
                status.next_cycle_at.map_or_else(
                    || t(cx, "daemon-idle"),
                    |at| {
                        i18n.get(
                            "daemon-next-cycle",
                            &[("time", format!("{} ({})", i18n.relative(at, slimmy_platform::now()), i18n.date_time(at)).as_str().into())],
                        )
                        .into()
                    },
                )
            };
            now = now.child(ui::field(t(cx, "desk-scheduled"), next, cx));
            if let Some(at) = status.last_cycle_at {
                now = now.child(ui::field(t(cx, "desk-last-cycle"), i18n.date_time(at), cx));
            }
            if let Some(holding) = &status.holding {
                now = now.child(ui::field(t(cx, "desk-daemon-holding"), ui::capitalized(i18n.id("holding", holding)), cx));
            }
            for path in &status.disk_pressure {
                now = now.child(ui::notice(
                    t_.warning,
                    "alert",
                    i18n.get("daemon-disk-pressure", &[("path", data.show(path).as_str().into())]),
                    None,
                    cx,
                ));
            }
        }
        Daemon::NotRunning => now = now.child(ui::field(t(cx, "desk-scheduled"), t(cx, "desk-daemon-off-detail"), cx)),
    }
    page = page.child(now);

    // Interrupted operations.
    let interrupted: Vec<_> = data.managed.iter().filter(|m| m.state == "migrating").collect();
    if !interrupted.is_empty() {
        let repair = view.act(|s, cx| s.review_repair(cx));
        let mut card =
            ui::card(cx).child(ui::notice(t_.danger, "alert", t(cx, "desk-interrupted-title"), Some(t(cx, "desk-interrupted-detail")), cx));
        for m in &interrupted {
            card = card.child(ui::small(data.show(&m.origin.path), cx));
        }
        page = page.child(
            card.child(div().child(button("repair-interrupted", t(cx, "desk-repair")).primary().icon("lifebuoy").disabled(busy).on_click(repair))),
        );
    }

    // History.
    let filter = view.ui.activity_filter;
    let options: Vec<(SharedString, SharedString, ui::Handler)> = ["all", "done", "failed", "cancelled"]
        .into_iter()
        .map(|k| {
            (SharedString::from(k), t(cx, &format!("desk-history-{k}")), Rc::from(view.local(move |r, _| r.ui.activity_filter = k)) as ui::Handler)
        })
        .collect();
    let entries: Vec<_> = data.history.iter().filter(|h| filter == "all" || h.outcome == filter).collect();
    let failures = data.history.iter().filter(|h| h.outcome == "failed").count();
    // Every folder the user may not empty, given back at once: one password at most.
    let blocked = view.s.blocked_paths();
    let fixing = view.s.job.as_ref().is_some_and(|j| j.kind == crate::state::JobKind::FixAccess);
    let w = [1.5, 1.6, 3.0, 1.0, 1.5, 1.0];
    let mut tbl =
        table(cx).id("history").role(Role::Table).aria_label(t(cx, "history-title")).aria_row_count(entries.len() + 1).child(ui::header_row(
            ["column-date", "column-action", "column-directory", "column-outcome", "desk-before-after", "column-duration"]
                .iter()
                .map(|k| t(cx, k))
                .collect(),
            &w,
            cx,
        ));
    // Only the latest entry for a directory offers its fix: an older failure may be fixed.
    let mut latest = std::collections::HashSet::new();
    for h in entries.iter().take(200) {
        let is_latest = latest.insert((h.kind.as_str(), h.path.as_str()));
        let (tone, glyph) = match h.outcome.as_str() {
            "done" => (t_.success, "check"),
            "failed" => (t_.danger, "alert"),
            "cancelled" => (t_.neutral, "close"),
            _ => (t_.neutral, "dot"),
        };
        let sizes = if h.physical_before == 0 && h.physical_after == 0 {
            "—".to_string()
        } else {
            format!("{} → {}", i18n.bytes(h.physical_before), i18n.bytes(h.physical_after))
        };
        let mut row = ui::row(
            vec![
                ui::cell_muted(i18n.date_time(h.at), cx),
                ui::cell(kind_label(&h.kind, cx), cx),
                ui::cell(data.show(Path::new(&h.path)), cx),
                ui::badge(tone, glyph, i18n.id("outcome", &h.outcome)).into_any_element(),
                ui::cell_muted(sizes, cx),
                ui::cell_muted(i18n.duration(std::time::Duration::from_millis(h.duration_ms)), cx),
            ],
            &w,
            cx,
        );
        if h.outcome == "failed" && !h.detail.is_empty() {
            let code = h.code();
            let mut detail = if i18n.has(&format!("error-{code}")) { i18n.id("error", code) } else { code.to_string() };
            if let Some(message) = h.message() {
                detail = format!("{detail} {message}");
            }
            row = row.flex_wrap().child(div().w_full().child(ui::small(detail, cx)));
            // A directory the user cannot empty: what made it so, and the fix.
            let movable = matches!(h.kind.as_str(), "adopt-into-store" | "clean-directory" | "compress-native");
            if code == "permission-denied" && movable && is_latest {
                let path = PathBuf::from(&h.path);
                let fix = view.act(move |s, cx| s.fix_access(vec![path.clone()], cx));
                row = row.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(rems(0.6))
                        .child(div().flex_1().min_w(rems(16.)).child(ui::small(t(cx, "desk-fix-access-hint"), cx)))
                        .child(
                            button(SharedString::from(format!("fix-{}", h.id)), t(cx, "action-fix-access"))
                                .icon("lock")
                                .disabled(busy)
                                .description(t(cx, "desk-fix-access-detail"))
                                .on_click(fix),
                        ),
                );
            }
        }
        tbl = tbl.child(row);
    }
    if entries.is_empty() {
        tbl = tbl.child(div().p(rems(0.9)).child(ui::muted(t(cx, "history-empty"), cx)));
    } else if entries.len() > 200 {
        tbl = tbl.child(div().p(rems(0.75)).child(ui::small(i18n.get("list-more", &[("count", ((entries.len() - 200) as u64).into())]), cx)));
    }
    page = page.child(
        div()
            .flex()
            .flex_col()
            .gap(rems(0.7))
            .child(
                div().flex().flex_wrap().items_center().justify_between().gap(rems(0.6)).child(ui::heading(t(cx, "history-title"), 2, cx)).child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(rems(0.6))
                        .when(!blocked.is_empty(), |el| {
                            let count = blocked.len() as u64;
                            let fix = view.act(move |s, cx| s.fix_access(blocked.clone(), cx));
                            el.child(
                                button("fix-all", f(cx, "desk-fix-all", &[("count", count.into())]))
                                    .icon("lock")
                                    .disabled(busy)
                                    .loading(fixing)
                                    .description(t(cx, "desk-fix-all-detail"))
                                    .on_click(fix),
                            )
                        })
                        .child(ui::segmented("history-filter", options, filter, t(cx, "desk-filter"), cx)),
                ),
            )
            .when(failures > 0, |el| {
                el.child(ui::small(f(cx, "desk-failures", &[("count", (failures as u64).into()), ("total", data.totals.operations.into())]), cx))
            })
            .child(tbl),
    );

    // Diagnostics.
    let log_dir = data.layout.log_dir();
    let data_dir = data.layout.data_dir.clone();
    let config_file = data.layout.config_file.clone();
    let mut diag = ui::card(cx)
        .child(ui::heading(t(cx, "desk-diagnostics"), 2, cx))
        .child(ui::field(t(cx, "desk-version"), env!("CARGO_PKG_VERSION"), cx))
        .child(ui::field(
            t(cx, "desk-daemon"),
            match &data.daemon {
                Daemon::Running(s) => i18n.get("daemon-running", &[("pid", s.pid.into()), ("since", i18n.date_time(s.started_at).as_str().into())]),
                Daemon::NotRunning => i18n.t("daemon-not-running"),
            },
            cx,
        ))
        .child(ui::field(t(cx, "desk-service"), t(cx, &format!("service-{}", data.service)), cx))
        .child(ui::field(t(cx, "desk-config-file"), data.show(&config_file), cx))
        .child(ui::field(t(cx, "desk-data-dir"), data.show(&data_dir), cx))
        .child(ui::field(t(cx, "desk-fuse"), ui::capitalized(t(cx, if data.fuse { "desk-available" } else { "desk-unavailable" })), cx))
        .child(ui::field(t(cx, "desk-rules"), f(cx, "desk-rule-warnings", &[("count", (data.rule_warnings as u64).into())]), cx))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(rems(0.5))
                .child(button("open-logs", t(cx, "desk-open-logs")).icon("external").on_click({
                    let dir = log_dir.clone();
                    move |_, _, cx| cx.reveal_path(&dir)
                }))
                .child(button("open-data", t(cx, "desk-open-data")).icon("folder-plus").ghost().on_click(move |_, _, cx| cx.reveal_path(&data_dir))),
        );
    if data.log_tail.is_empty() {
        diag = diag.child(ui::small(t(cx, "desk-logs-journal"), cx));
    } else {
        diag = diag.child(ui::section(t(cx, "desk-log-tail"), cx)).child(
            div()
                .id("log")
                .role(Role::Log)
                .aria_label(t(cx, "desk-log-tail"))
                .max_h(rems(18.))
                .overflow_y_scroll()
                .p(rems(0.6))
                .rounded(gpui::px(6.))
                .bg(t_.surface_alt)
                .font_family("monospace")
                .text_size(rems(ui::size::SMALL))
                .children(data.log_tail.iter().map(|l| div().child(l.clone()))),
        );
    }
    page.child(diag).into_any_element()
}
