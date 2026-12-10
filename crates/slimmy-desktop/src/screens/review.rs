//! The plan under review: what would happen, why, how much it should save, whether it can be
//! undone, and the user's choices. Shared by the dashboard and the onboarding.

use crate::app::View;
use crate::state::{AppState, category, f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, rems};
use slimmy_core::plan::{Action, ActionKind, Reversibility};
use std::rc::Rc;

/// The categories a plan can hold, in the order they are presented.
pub const CATEGORIES: [&str; 4] = ["compression", "dedup", "cleanup", "docker"];

/// The path or subject an action is about, for people.
pub fn subject(view: &View, action: &Action) -> String {
    match &action.kind {
        ActionKind::CompressNative { path, .. } | ActionKind::AdoptIntoStore { path } | ActionKind::CleanDirectory { path } => view.show_path(path),
        ActionKind::DedupFiles { paths, .. } => {
            let first = paths.first().map(|p| view.show_path(p)).unwrap_or_default();
            if paths.len() > 1 { format!("{first} (+{})", paths.len() - 1) } else { first }
        }
        ActionKind::DockerRemove { resources, .. } => resources.iter().map(|r| r.name.clone()).collect::<Vec<_>>().join(", "),
        ActionKind::DockerBuildCachePrune { context, .. } => context.clone(),
    }
}

/// The category switches: what kinds of change the user allows.
pub fn allowed_switches(view: &View, cx: &App) -> impl IntoElement {
    let allowed = view.s.allowed;
    let plan = view.s.plan.as_ref();
    let count = |c: &str| plan.map_or(0, |p| p.actions.iter().filter(|a| category(&a.kind) == c).count());
    let savings = |c: &str| plan.map_or(0, |p| p.actions.iter().filter(|a| category(&a.kind) == c).map(|a| a.estimated_savings).sum::<u64>());
    let i18n = i18n(cx);
    let row = |key: &'static str, on: bool, setter: fn(&mut AppState, bool), cx: &App| -> AnyElement {
        let n = count(key);
        let act = view.act(move |s, cx| {
            setter(s, !on);
            s.apply_allowed();
            cx.notify();
        });
        ui::checkbox(
            SharedString::from(format!("allow-{key}")),
            on,
            t(cx, &format!("desk-allow-{key}")),
            Some(t(cx, &format!("desk-allow-{key}-detail"))),
            (n > 0).then(|| SharedString::from(format!("≈ {}", i18n.bytes(savings(key))))),
            Rc::from(act),
            cx,
        )
        .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .child(row("compression", allowed.compression, |s, v| s.allowed.compression = v, cx))
        .child(row("dedup", allowed.dedup, |s, v| s.allowed.dedup = v, cx))
        .child(row("cleanup", allowed.cleanup, |s, v| s.allowed.cleanup = v, cx))
}

/// The plan, grouped by category, each action with its checkbox.
pub fn plan(view: &View, technical: bool, cx: &App) -> AnyElement {
    let Some(plan) = view.s.plan.as_ref() else {
        return ui::state_view("search", t(cx, "desk-no-plan"), t(cx, "desk-no-plan-detail"), None, cx).into_any_element();
    };
    if plan.actions.is_empty() {
        return ui::state_view("check", t(cx, "plan-empty"), t(cx, "desk-plan-empty-detail"), None, cx).into_any_element();
    }
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let allowed = view.s.allowed;
    let mut groups = div().flex().flex_col().gap(rems(1.));
    for cat in CATEGORIES {
        let actions: Vec<&Action> = plan.actions.iter().filter(|a| category(&a.kind) == cat).collect();
        if actions.is_empty() {
            continue;
        }
        let enabled = match cat {
            "compression" => allowed.compression,
            "dedup" => allowed.dedup,
            "cleanup" => allowed.cleanup,
            _ => true,
        };
        let shown = 40;
        let mut group =
            div().flex().flex_col().child(ui::section(f(cx, &format!("desk-category-{cat}"), &[("count", (actions.len() as u64).into())]), cx));
        if !enabled {
            group = group.child(ui::small(t(cx, "desk-category-not-allowed"), cx));
        }
        for action in actions.iter().take(shown) {
            let id = action.id;
            let mut details = vec![i18n.id("reason", &action.reason)];
            details.push(f(cx, "desk-undo", &[("value", i18n.id("reversibility", action.reversibility.id()).as_str().into())]).to_string());
            if technical {
                details.push(format!(
                    "{} · {} · {}",
                    action.kind.id(),
                    i18n.id("risk", action.risk.id()),
                    action.ecosystem.clone().unwrap_or_default()
                ));
            }
            let irreversible = action.reversibility == Reversibility::Irreversible;
            let toggle = view.act(move |s, cx| s.toggle_action(id, cx));
            let label = format!("{} — {}", i18n.id("action", action.kind.id()), subject(view, action));
            let row = ui::checkbox(
                SharedString::from(format!("action-{id}")),
                action.selected,
                label,
                Some(details.join(" · ").into()),
                Some(format!("≈ {}", i18n.bytes(action.estimated_savings)).into()),
                Rc::from(toggle),
                cx,
            );
            group = group.child(if irreversible { row.child(ui::badge(t_.danger, "trash", t(cx, "desk-irreversible"))) } else { row });
        }
        if actions.len() > shown {
            group = group.child(ui::small(i18n.get("list-more", &[("count", ((actions.len() - shown) as u64).into())]), cx));
        }
        groups = groups.child(group);
    }
    if !plan.skipped.is_empty() {
        let mut skipped =
            div().flex().flex_col().gap(rems(0.2)).child(ui::section(i18n.get("plan-skipped", &[("count", (plan.skipped.len() as u64).into())]), cx));
        if technical {
            for s in plan.skipped.iter().take(30) {
                skipped = skipped.child(ui::small(format!("{} — {}", view.show_path(&s.path), i18n.id("reason", &s.reason)), cx));
            }
        }
        groups = groups.child(skipped);
    }
    groups.into_any_element()
}

/// The total, the acknowledgement for deletions, and the button that carries the plan out.
pub fn footer(view: &View, cx: &App) -> AnyElement {
    let Some(plan) = view.s.plan.as_ref() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let selected = plan.selected().count();
    let deletions = plan.selected().filter(|a| matches!(a.kind, ActionKind::CleanDirectory { .. })).count();
    let needs_ack = view.s.needs_acknowledgement();
    let acknowledged = view.s.cleanup_acknowledged;
    let blocked = selected == 0 || (needs_ack && !acknowledged) || view.s.busy();
    let go = view.act(|s, cx| s.optimize(cx));
    let ack = view.act(|s, cx| {
        s.cleanup_acknowledged = !s.cleanup_acknowledged;
        cx.notify();
    });
    div()
        .flex()
        .flex_col()
        .gap(rems(0.8))
        .when(needs_ack, |el| {
            el.child(ui::notice(t_.danger, "trash", t(cx, "desk-cleanup-warning"), Some(t(cx, "cleanup-explanation")), cx)).child(ui::checkbox(
                "ack-cleanup",
                acknowledged,
                i18n.get("cleanup-confirm", &[("count", (deletions as u64).into())]),
                None,
                None,
                Rc::from(ack),
                cx,
            ))
        })
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(rems(1.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().text_size(rems(size::LEAD)).font_weight(FontWeight::SEMIBOLD).child(f(
                            cx,
                            "desk-plan-total",
                            &[("count", (selected as u64).into()), ("size", i18n.bytes(plan.estimated_savings()).as_str().into())],
                        )))
                        .child(ui::small(t(cx, "scan-estimates-note"), cx)),
                )
                .child(
                    button("optimize-now", t(cx, "desk-optimize-now"))
                        .primary()
                        .large()
                        .icon("bolt")
                        .disabled(blocked)
                        .description(if needs_ack && !acknowledged { t(cx, "desk-ack-first") } else { t(cx, "apply-downtime-note") })
                        .on_click(go),
                ),
        )
        .into_any_element()
}
