//! The dashboard: where space goes, what Slimmy saved (measured), what it could still save
//! (estimated, and labelled so), and the main actions.

use super::{cell, grid, header};
use crate::app::View;
use crate::state::{Screen, f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, rems};
use slimmy_core::model::ScanMode;
use std::collections::BTreeMap;

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(data) = view.data() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let scan = data.last_scan.as_deref();
    let busy = view.s.busy();

    let subtitle = match scan {
        Some(s) => f(cx, "desk-last-scan", &[("time", i18n.date_time(s.started_at).as_str().into())]),
        None => t(cx, "desk-no-scan-yet"),
    };
    let scan_now = view.act(|s, cx| s.scan(ScanMode::Quick, Vec::new(), cx));
    // Two actions: look again, and review what the plan proposes before carrying it out.
    // Pausing the automatic work lives with its status, at the bottom of the sidebar.
    let selected = view.s.plan.as_ref().map_or(0, |p| p.selected().count());
    let savings = view.s.plan.as_ref().map_or(0, |p| p.estimated_savings());
    let review = view.act(|s, cx| s.open_review(cx));
    let actions = vec![
        button("scan", t(cx, "desk-scan")).icon("search").disabled(busy).description(t(cx, "desk-scan-detail")).on_click(scan_now).into_any_element(),
        button(
            "optimize",
            if selected > 0 {
                f(cx, "desk-optimize-amount", &[("size", i18n.bytes(savings).as_str().into())])
            } else {
                t(cx, "desk-review-and-optimize")
            },
        )
        .primary()
        .icon("bolt")
        .disabled(scan.is_none())
        .description(t(cx, "desk-review-detail"))
        .on_click(review)
        .into_any_element(),
    ];

    // Volumes: each device once.
    let mut seen = std::collections::HashSet::new();
    let volumes: Vec<_> = data.volumes.iter().filter(|v| !v.network && !v.removable && seen.insert(v.device.clone())).collect();
    let total: u64 = volumes.iter().map(|v| v.total).sum();
    let free: u64 = volumes.iter().map(|v| v.available).sum();
    let managed_disk: u64 = data.managed.iter().map(|m| m.disk_bytes).sum();
    let now = slimmy_engine::CurrentSavings::of(&data.managed);
    let remaining = scan.map(|s| s.estimate.compression + s.estimate.dedup);
    let optimized_projects =
        scan.map_or(0, |s| s.projects.iter().filter(|p| data.managed.iter().any(|m| m.origin.path.starts_with(&p.root))).count());
    let dash = SharedString::from("—");

    let stats = grid()
        .child(
            cell(13., cx)
                .child(ui::stat(
                    t(cx, "desk-stat-storage"),
                    i18n.bytes(total),
                    Some(f(cx, "desk-stat-free", &[("size", i18n.bytes(free).as_str().into())])),
                    cx,
                ))
                .child(ui::meter(if total > 0 { (total - free) as f64 / total as f64 } else { 0.0 }, t_.data, cx)),
        )
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-managed"),
            i18n.bytes(managed_disk),
            Some(f(
                cx,
                "desk-stat-managed-detail",
                &[("count", (data.managed.len() as u64).into()), ("size", i18n.bytes(now.content_bytes).as_str().into())],
            )),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, if now.gain_bytes < 0 { "desk-stat-loss" } else { "desk-stat-gain" }),
            if now.measured > 0 { i18n.bytes(now.gain_bytes.unsigned_abs()).into() } else { dash.clone() },
            Some(if now.unknown > 0 {
                f(cx, "status-unmeasured", &[("count", (now.unknown as u64).into())])
            } else {
                f(cx, "desk-stat-gain-detail", &[("size", i18n.bytes(now.waste_bytes).as_str().into())])
            }),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-saved"),
            i18n.bytes(data.saved()),
            Some(f(
                cx,
                "desk-stat-saved-detail",
                &[
                    ("compression", i18n.bytes(data.totals.saved_compression).as_str().into()),
                    ("dedup", i18n.bytes(data.totals.saved_dedup).as_str().into()),
                ],
            )),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-freed"),
            i18n.bytes(data.totals.freed_cleanup),
            Some(t(cx, "desk-stat-freed-detail")),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-remaining"),
            remaining.map_or(dash.clone(), |r| format!("≈ {}", i18n.bytes(r)).into()),
            Some(t(cx, "desk-stat-remaining-detail")),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-sizes"),
            scan.map_or(dash.clone(), |s| i18n.bytes(s.totals.physical).into()),
            scan.map(|s| f(cx, "desk-stat-sizes-detail", &[("logical", i18n.bytes(s.totals.logical).as_str().into())])),
            cx,
        )))
        .child(cell(13., cx).child(ui::stat(
            t(cx, "desk-stat-projects"),
            scan.map_or(dash.clone(), |s| i18n.number(s.projects.len() as u64).into()),
            scan.map(|_| f(cx, "desk-stat-projects-detail", &[("count", (optimized_projects as u64).into())])),
            cx,
        )));

    // What the plan proposes, in one line; the list itself opens in the review window.
    let ready_card = view.s.plan.as_ref().filter(|p| !p.actions.is_empty()).map(|plan| {
        let folders = plan.actions.iter().filter_map(|a| crate::state::action_path(&a.kind)).collect::<std::collections::HashSet<_>>().len();
        let open = view.act(|s, cx| s.open_review(cx));
        ui::card(cx).child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(rems(1.))
                .child(ui::icon("bolt", 1.5, t_.accent_text))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(rems(16.))
                        .gap(rems(0.2))
                        .child(div().text_size(rems(size::LEAD)).font_weight(FontWeight::SEMIBOLD).child(f(
                            cx,
                            "desk-ready-title",
                            &[("size", i18n.bytes(plan.estimated_savings()).as_str().into()), ("count", (folders as u64).into())],
                        )))
                        .child(ui::small(t(cx, "desk-review-detail"), cx)),
                )
                .child(button("review-open", t(cx, "desk-review-and-optimize")).primary().icon("chevron-right").on_click(open)),
        )
    });

    div()
        .flex()
        .flex_col()
        .gap(rems(1.2))
        .child(header(t(cx, "desk-nav-dashboard"), Some(subtitle), actions, cx))
        .when(data.rule_warnings > 0, |el| {
            el.child(ui::notice(t_.warning, "alert", f(cx, "desk-rule-warnings", &[("count", (data.rule_warnings as u64).into())]), None, cx))
        })
        .when(scan.is_none() && !busy, |el| {
            el.child(
                ui::card(cx).child(ui::state_view(
                    "search",
                    t(cx, "desk-first-scan"),
                    t(cx, "desk-first-scan-detail"),
                    Some(
                        button("scan-empty", t(cx, "desk-scan"))
                            .primary()
                            .icon("search")
                            .on_click(view.act(|s, cx| s.scan(ScanMode::Quick, Vec::new(), cx)))
                            .into_any_element(),
                    ),
                    cx,
                )),
            )
        })
        .child(stats)
        .when_some(waste_notice(view, cx), |el, c| el.child(c))
        .children(rewritten_notices(view, cx))
        .when_some(ready_card, |el, c| el.child(c))
        .when_some(tunings(view, cx), |el, c| el.child(c))
        .child(grid().child(cell(24., cx).child(chart(view, cx))).child(cell(18., cx).child(ecosystems(view, cx))))
        .child(grid().child(cell(18., cx).child(health(view, cx))).child(cell(24., cx).child(recent(view, cx))))
        .into_any_element()
}

/// The stores hold more waste than usual: say so, and offer to give it back.
pub fn waste_notice(view: &View, cx: &App) -> Option<Div> {
    let data = view.data()?;
    let i18n = i18n(cx);
    let now = slimmy_engine::CurrentSavings::of(&data.managed);
    if !now.suggests_compaction() {
        return None;
    }
    let title = if now.gain_bytes < 0 {
        f(cx, "status-loss-now", &[("size", i18n.bytes(now.gain_bytes.unsigned_abs()).as_str().into())])
    } else {
        f(cx, "status-waste", &[("size", i18n.bytes(now.waste_bytes).as_str().into())])
    };
    let compact = view.act(|s, cx| s.compact(cx));
    let action = button("compact-now", t(cx, "desk-compact")).primary().icon("bolt").disabled(view.s.busy()).on_click(compact);
    Some(ui::notice(theme(cx).warning, "alert", title, Some(t(cx, "desk-compact-detail")), cx).items_center().child(div().flex_none().child(action)))
}

/// Folders rewritten so much that a store does not suit them, each with the button that makes it
/// an ordinary folder again.
fn rewritten_notices(view: &View, cx: &App) -> Vec<Div> {
    let Some(data) = view.data() else { return Vec::new() };
    let i18n = i18n(cx);
    let notice = |r: &slimmy_engine::Rewritten| {
        let shown = data.show(&r.path);
        let title = f(
            cx,
            "status-rewritten",
            &[
                ("path", shown.as_str().into()),
                ("written", i18n.bytes(r.bytes_a_day).as_str().into()),
                ("content", i18n.bytes(r.content_bytes).as_str().into()),
            ],
        );
        let restore = view.confirm(
            f(cx, "desk-restore-confirm-title", &[("path", shown.as_str().into())]),
            t(cx, "desk-restore-confirm-body"),
            t(cx, "action-restore"),
            false,
            {
                let (state, path) = (view.state.clone(), r.path.clone());
                move |cx| state.update(cx, |s, cx| s.restore(path.clone(), cx))
            },
        );
        let id = SharedString::from(format!("rewritten-{}", r.path.display()));
        let action = button(id, t(cx, "action-restore")).icon("undo").disabled(view.s.busy()).on_click(restore);
        ui::notice(theme(cx).warning, "alert", title, Some(t(cx, "desk-rewritten-detail")), cx).items_center().child(div().flex_none().child(action))
    };
    data.rewritten.iter().take(3).map(notice).collect()
}

/// Cumulative measured savings over time, from the history.
fn chart(view: &View, cx: &App) -> impl IntoElement {
    let data = view.data().expect("data");
    let i18n = i18n(cx);
    // Net space over time: what each operation saved or freed, minus what restorations gave back.
    // A compaction is neither: it undoes growth that this chart never showed.
    let counts = |kind: &str| kind != "compact";
    let mut entries: Vec<_> =
        data.history.iter().filter(|h| h.outcome == "done" && h.physical_before != h.physical_after && counts(&h.kind)).collect();
    entries.sort_by_key(|h| h.at);
    let mut total = 0i64;
    let mut points: Vec<(i64, f64)> = Vec::new();
    if let Some(first) = entries.first() {
        points.push((first.at - 1, 0.0));
    }
    for h in &entries {
        total += h.physical_before as i64 - h.physical_after as i64;
        total = total.max(0);
        points.push((h.at, total as f64));
    }
    let total = total as u64;
    let label = f(cx, "desk-chart-label", &[("size", i18n.bytes(total).as_str().into())]);
    div().flex().flex_col().gap(rems(0.6)).child(ui::heading(t(cx, "desk-chart-title"), 3, cx)).child(if points.len() >= 2 {
        div()
            .flex()
            .flex_col()
            .gap(rems(0.3))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(ui::small(i18n.date(points[0].0), cx))
                    .child(div().text_size(rems(size::BODY)).font_weight(FontWeight::SEMIBOLD).child(i18n.bytes(total))),
            )
            .child(ui::area_chart(points.clone(), label, 9., cx))
            .child(div().flex().justify_end().child(ui::small(i18n.date(points[points.len() - 1].0), cx)))
            .into_any_element()
    } else {
        ui::muted(t(cx, "desk-chart-empty"), cx).into_any_element()
    })
}

/// Where the space goes, by ecosystem, from the last scan.
fn ecosystems(view: &View, cx: &App) -> impl IntoElement {
    let data = view.data().expect("data");
    let i18n = i18n(cx);
    let mut list = div().flex().flex_col().gap(rems(0.7)).child(ui::heading(t(cx, "desk-ecosystems-title"), 3, cx));
    match data.last_scan.as_deref() {
        Some(scan) if !scan.by_ecosystem.is_empty() => {
            let mut rows: Vec<_> = scan.by_ecosystem.iter().collect();
            rows.sort_by_key(|e| std::cmp::Reverse(e.size.physical));
            let max = rows.first().map_or(1, |r| r.size.physical.max(1));
            for row in rows.iter().take(8) {
                let name =
                    if i18n.has(&format!("ecosystem-{}", row.ecosystem)) { i18n.id("ecosystem", &row.ecosystem) } else { row.ecosystem.clone() };
                let value = format!("{} · ≈ {}", i18n.bytes(row.size.physical), i18n.bytes(row.estimate.compression + row.estimate.dedup));
                list = list.child(ui::labelled_bar(name, value, row.size.physical as f64 / max as f64, cx));
            }
            list = list.child(ui::small(t(cx, "desk-ecosystems-legend"), cx));
        }
        _ => list = list.child(ui::muted(t(cx, "desk-ecosystems-empty"), cx)),
    }
    list
}

/// Is every managed directory served, and can the backends run here?
fn health(view: &View, cx: &App) -> impl IntoElement {
    let data = view.data().expect("data");
    let t_ = theme(cx).clone();
    let mut states: BTreeMap<&str, usize> = BTreeMap::new();
    for m in &data.managed {
        *states.entry(m.state.as_str()).or_default() += 1;
    }
    let problems: usize = states.iter().filter(|(s, _)| !matches!(**s, "mounted" | "native")).map(|(_, n)| n).sum();
    let mut card = div().flex().flex_col().gap(rems(0.6)).child(ui::heading(t(cx, "desk-health-title"), 3, cx));
    card = card.child(if data.managed.is_empty() {
        ui::badge(t_.neutral, "circle", t(cx, "desk-health-nothing")).into_any_element()
    } else if problems == 0 {
        ui::badge(t_.success, "check", f(cx, "desk-health-ok", &[("count", (data.managed.len() as u64).into())])).into_any_element()
    } else {
        ui::badge(t_.danger, "alert", f(cx, "desk-health-problems", &[("count", (problems as u64).into())])).into_any_element()
    });
    for (state, n) in &states {
        card = card.child(ui::field(i18n(cx).id("state", state), n.to_string(), cx));
    }
    let native = data.volumes.iter().any(|v| v.capabilities.native_compression);
    card = card
        .child(ui::field(t(cx, "backend-slimstore-fuse"), ui::capitalized(t(cx, if data.fuse { "desk-available" } else { "desk-unavailable" })), cx))
        .child(ui::field(t(cx, "desk-native-compression"), ui::capitalized(t(cx, if native { "desk-available" } else { "desk-unavailable" })), cx));
    if problems > 0 {
        let repair = view.act(|s, cx| s.review_repair(cx));
        card = card.child(button("repair", t(cx, "desk-repair")).icon("lifebuoy").disabled(view.s.busy()).on_click(repair));
    }
    card
}

fn recent(view: &View, cx: &App) -> impl IntoElement {
    let data = view.data().expect("data");
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let mut list = div().flex().flex_col().gap(rems(0.2)).child(
        div()
            .flex()
            .justify_between()
            .items_center()
            .child(ui::heading(t(cx, "desk-recent-title"), 3, cx))
            .child(button("all-activity", t(cx, "desk-see-all")).ghost().on_click(view.go(Screen::Activity))),
    );
    if data.history.is_empty() {
        return list.child(ui::muted(t(cx, "history-empty"), cx));
    }
    for h in data.history.iter().take(6) {
        let (tone, glyph) = match h.outcome.as_str() {
            "done" => (t_.success, "check"),
            "failed" => (t_.danger, "alert"),
            "cancelled" => (t_.neutral, "close"),
            _ => (t_.neutral, "dot"),
        };
        let what = super::activity::kind_label(&h.kind, cx);
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.6))
                .py(rems(0.35))
                .child(ui::badge(tone, glyph, i18n.id("outcome", &h.outcome)))
                .child(div().flex_1().min_w(gpui::px(0.)).truncate().child(format!("{what} — {}", data.show(std::path::Path::new(&h.path)))))
                .when(h.saved() > 0, |el| el.child(div().flex_none().font_weight(FontWeight::MEDIUM).child(format!("−{}", i18n.bytes(h.saved())))))
                .child(ui::small(i18n.date_time(h.at), cx)),
        );
    }
    list
}

/// Tool settings that keep space from being used, for the ecosystems the last scan found:
/// each with the button that sets it, and once set, the one that puts things back.
fn tunings(view: &View, cx: &App) -> Option<Div> {
    let data = view.data()?;
    let scan = data.last_scan.as_deref()?;
    let found: std::collections::HashSet<&str> =
        scan.projects.iter().flat_map(|p| p.ecosystems.iter().map(|e| e.id())).chain(scan.global_caches.iter().map(|c| c.ecosystem.id())).collect();
    let shown: Vec<&slimmy_engine::Tuning> = data.tunings.iter().filter(|t| t.state != "already" && found.contains(t.ecosystem.as_str())).collect();
    if shown.is_empty() {
        return None;
    }
    let t_ = theme(cx).clone();
    let mut card = ui::card(cx).child(ui::heading(t(cx, "desk-tune-title"), 2, cx)).child(ui::muted(t(cx, "desk-tune-detail"), cx));
    for tuning in shown {
        let key = format!("tuning-{}", tuning.id.replace('.', "-"));
        let id = tuning.id.clone();
        let applied = tuning.state == "applied";
        let pending = view.s.pending.contains(&format!("tuning-{id}"));
        let action: AnyElement = if applied {
            button(SharedString::from(format!("untune-{id}")), t(cx, "desk-tune-undo"))
                .icon("undo")
                .loading(pending)
                .on_click(view.act(move |s, cx| s.undo_tuning(id.clone(), cx)))
                .into_any_element()
        } else {
            button(SharedString::from(format!("tune-{id}")), t(cx, "desk-tune-apply"))
                .primary()
                .icon("check")
                .loading(pending)
                .on_click(view.act(move |s, cx| s.apply_tuning(id.clone(), cx)))
                .into_any_element()
        };
        let place = format!("{}: {} = {}", view.show_path(&tuning.file), tuning.key, tuning.value);
        card = card.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(rems(1.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(rems(0.2))
                        .child(div().text_color(t_.text).child(t(cx, &key)))
                        .child(ui::small(t(cx, &format!("{key}-detail")), cx))
                        .child(ui::small(place, cx))
                        .when(applied, |el| el.child(ui::small(t(cx, "desk-tune-is-applied"), cx))),
                )
                .child(div().flex_none().child(action)),
        );
    }
    Some(card)
}
