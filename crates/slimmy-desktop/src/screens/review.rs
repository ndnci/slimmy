//! The plan under review: what would happen, why, how much it should save, whether it can be
//! undone, and the user's choices. Shared by the dashboard and the onboarding.

use crate::app::View;
use crate::state::{AppState, category, f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, px, rems};
use slimmy_core::plan::{Action, ActionKind, Reversibility};
use slimmy_engine::Migration;
use std::rc::Rc;

/// The categories a plan can hold, in the order they are presented.
pub const CATEGORIES: [&str; 5] = ["access", "compression", "dedup", "cleanup", "docker"];

/// The path or subject an action is about, for people.
pub fn subject(view: &View, action: &Action) -> String {
    match &action.kind {
        ActionKind::CompressNative { path, .. }
        | ActionKind::AdoptIntoStore { path }
        | ActionKind::CleanDirectory { path }
        | ActionKind::PruneCache { path }
        | ActionKind::FixAccess { path } => view.show_path(path),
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
        .when(count("docker") > 0, |el| el.child(row("docker", allowed.docker, |s, v| s.allowed.docker = v, cx)))
}

/// Rows shown per category; "select all" also covers the ones beyond.
const SHOWN: usize = 300;

/// A checkbox that ticks or unticks the actions `ids` at once.
fn select_all(view: &View, id: &str, ids: Vec<u32>, check: ui::Check, label: SharedString, detail: Option<SharedString>, cx: &App) -> AnyElement {
    let on = check != ui::Check::On;
    let act = view.act(move |s, cx| s.set_actions(&ids, on, cx));
    ui::tristate(SharedString::from(id.to_string()), check, label, detail, None, Rc::from(act), cx)
        .font_weight(FontWeight::SEMIBOLD)
        .into_any_element()
}

/// The plan, grouped by category, each action with its checkbox. Each category has a box
/// that ticks all of it, and shift-click ticks every row between two clicks.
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
    let enabled = |cat: &str| match cat {
        "compression" => allowed.compression,
        "dedup" => allowed.dedup,
        "cleanup" => allowed.cleanup,
        "docker" => allowed.docker,
        _ => true,
    };
    let mut groups = div().flex().flex_col().gap(rems(1.));

    // One box for everything that changes nothing irreversibly; deletions are chosen in
    // their own category, never by this box.
    let safe: Vec<&Action> = plan
        .actions
        .iter()
        .filter(|a| matches!(category(&a.kind), "compression" | "dedup") && enabled(category(&a.kind)) && !waits_for_fix(plan, a))
        .collect();
    if safe.len() > 1 {
        let on = safe.iter().filter(|a| a.selected).count();
        groups = groups.child(div().pb(rems(0.4)).border_b_1().border_color(t_.border).child(select_all(
            view,
            "select-all",
            safe.iter().map(|a| a.id).collect(),
            ui::Check::of(on, safe.len()),
            f(cx, "desk-select-all", &[("count", (safe.len() as u64).into())]),
            Some(f(cx, "desk-select-all-detail", &[("selected", (on as u64).into())])),
            cx,
        )));
    }

    for cat in CATEGORIES {
        let actions: Vec<&Action> = plan.actions.iter().filter(|a| category(&a.kind) == cat).collect();
        if actions.is_empty() {
            continue;
        }
        let title = f(cx, &format!("desk-category-{cat}"), &[("count", (actions.len() as u64).into())]);
        let mut group = div().flex().flex_col();
        if enabled(cat) && actions.len() > 1 {
            let on = actions.iter().filter(|a| a.selected).count();
            let savings: u64 = actions.iter().filter(|a| a.selected).map(|a| a.estimated_savings).sum();
            group = group.child(select_all(
                view,
                &format!("select-{cat}"),
                actions.iter().map(|a| a.id).collect(),
                ui::Check::of(on, actions.len()),
                title,
                Some(f(cx, "desk-category-selected", &[("selected", (on as u64).into()), ("size", i18n.bytes(savings).as_str().into())])),
                cx,
            ));
        } else {
            group = group.child(ui::section(title, cx));
        }
        if !enabled(cat) {
            group = group.child(ui::small(t(cx, "desk-category-not-allowed"), cx));
        }
        let order: Rc<Vec<u32>> = Rc::new(actions.iter().take(SHOWN).map(|a| a.id).collect());
        for action in actions.iter().take(SHOWN) {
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
            let state = view.state.clone();
            let order = order.clone();
            let click: ui::Handler = Rc::new(move |e: &gpui::ClickEvent, _, cx| {
                let shift = e.modifiers().shift;
                state.update(cx, |s, cx| s.click_action(id, shift, &order, cx));
            });
            let label = format!("{} — {}", i18n.id("action", action.kind.id()), subject(view, action));
            let row = ui::checkbox(
                SharedString::from(format!("action-{id}")),
                action.selected,
                label,
                Some(details.join(" · ").into()),
                Some(if matches!(action.kind, ActionKind::PruneCache { .. }) {
                    t(cx, "estimate-after-run")
                } else {
                    format!("≈ {}", i18n.bytes(action.estimated_savings)).into()
                }),
                click,
                cx,
            )
            .pl(rems(1.6));
            group = group.child(if irreversible { row.child(ui::badge(t_.danger, "trash", t(cx, "desk-irreversible"))) } else { row });
        }
        if actions.len() > SHOWN {
            group = group.child(ui::small(i18n.get("list-more", &[("count", ((actions.len() - SHOWN) as u64).into())]), cx).pl(rems(2.1)));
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

/// When deletions are selected: how many, what they give back, and that it cannot be undone.
/// Each one was ticked on its own in the list; that is the confirmation.
pub fn deletion_summary(view: &View, cx: &App) -> AnyElement {
    let (count, size) = view.s.selected_deletions();
    if count == 0 {
        return div().into_any_element();
    }
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    ui::notice(
        t_.danger,
        "trash",
        SharedString::from(i18n.get("desk-cleanup-summary", &[("count", (count as u64).into()), ("size", i18n.bytes(size).as_str().into())])),
        Some(t(cx, "cleanup-explanation")),
        cx,
    )
    .into_any_element()
}

/// True when `action` is on a directory whose files must be given back to the user first,
/// and that fix is not ticked.
fn waits_for_fix(plan: &slimmy_core::plan::Plan, action: &Action) -> bool {
    let Some(path) = crate::state::action_path(&action.kind) else { return false };
    !matches!(action.kind, ActionKind::FixAccess { .. })
        && plan.actions.iter().any(|a| matches!(&a.kind, ActionKind::FixAccess { path: fix } if path.starts_with(fix)) && !a.selected)
}

/// The total, the acknowledgement for deletions, and the button that carries the plan out.
/// What the selected actions should give back, disk by disk (estimated).
pub fn plan_effects(view: &View, cx: &App) -> Option<gpui::Div> {
    let (plan, data) = (view.s.plan.as_ref()?, view.s.data.as_ref()?);
    let items = plan.selected().filter_map(|a| crate::state::action_path(&a.kind).map(|p| (p, a.estimated_savings)));
    ui::disk_effects(&crate::state::disk_effects(&data.volumes, items, false), cx)
}

pub fn footer(view: &View, cx: &App) -> AnyElement {
    let Some(plan) = view.s.plan.as_ref() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let selected = plan.selected().count();
    let blocked = selected == 0 || view.s.busy();
    let go = view.act(|s, cx| s.optimize(cx));
    div()
        .flex()
        .flex_col()
        .gap(rems(0.8))
        .children(plan_effects(view, cx))
        .child(deletion_summary(view, cx))
        .child(mode_choice(view, cx))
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
                        .description(if selected == 0 { t(cx, "desk-nothing-selected") } else { t(cx, "apply-downtime-note") })
                        .on_click(go),
                ),
        )
        .into_any_element()
}

/// How folders move into their stores: a safe copy, or a space-saving move. The free space
/// preselects one, and rules out the copy when it could not fit.
pub fn mode_choice(view: &View, cx: &App) -> AnyElement {
    let Some(space) = view.s.migration_space() else { return div().into_any_element() };
    let chosen = view.s.migration().unwrap_or(space.recommended);
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let (needs, free) = (i18n.bytes(space.needs), i18n.bytes(space.available));
    let option = |mode: Migration, glyph: &'static str, enabled: bool, requirement: SharedString| -> AnyElement {
        let on = chosen == mode;
        let key = mode.id();
        let title = t(cx, &format!("desk-migration-{key}"));
        let pick = view.act(move |s, cx| {
            s.migration_choice = Some(mode);
            cx.notify();
        });
        div()
            .id(SharedString::from(format!("migration-{key}")))
            .role(Role::RadioButton)
            .aria_label(title.clone())
            .aria_toggled(crate::app::toggled(on))
            .aria_description(requirement.clone())
            .focusable()
            .tab_stop(enabled)
            .flex()
            .flex_col()
            .gap(rems(0.4))
            .flex_1()
            .min_w(rems(15.))
            .p(rems(0.9))
            .rounded(px(10.))
            .border_2()
            .border_color(if on { t_.accent } else { t_.border })
            .bg(if on { t_.success.bg } else { t_.surface })
            .focus_visible(|s| s.border_color(t_.focus))
            .when(!enabled, |el| el.opacity(0.55))
            .when(enabled && !on, |el| el.cursor_pointer().hover(|s| s.bg(t_.hover)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(rems(0.5))
                    .child(
                        div()
                            .size(rems(1.05))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(999.))
                            .border_2()
                            .border_color(if on { t_.accent } else { t_.border_strong })
                            .when(on, |el| el.child(div().size(rems(0.45)).rounded(px(999.)).bg(t_.accent))),
                    )
                    .child(ui::icon(glyph, 1.0, t_.accent_text))
                    .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(title))
                    .when(mode == space.recommended && enabled, |el| el.child(ui::badge(t_.success, "check", t(cx, "desk-recommended")))),
            )
            .child(ui::muted(t(cx, &format!("desk-migration-{key}-detail")), cx))
            .child(ui::small(requirement, cx))
            .when(enabled, |el| el.on_click(move |e, w, cx| pick(e, w, cx)))
            .into_any_element()
    };
    let copy_requirement = if space.copy_fits {
        f(cx, "desk-migration-copy-needs", &[("needs", needs.as_str().into()), ("free", free.as_str().into())])
    } else {
        f(cx, "desk-migration-copy-impossible", &[("needs", needs.as_str().into()), ("free", free.as_str().into())])
    };
    let batch = i18n.bytes(space.in_place_needs);
    div()
        .id("migration")
        .role(Role::RadioGroup)
        .aria_label(t(cx, "desk-migration-title"))
        .flex()
        .flex_col()
        .gap(rems(0.5))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(t(cx, "desk-migration-title")))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(rems(0.6))
                .child(option(Migration::InPlace, "compress", true, f(cx, "desk-migration-in-place-needs", &[("needs", batch.as_str().into())])))
                .child(option(Migration::Copy, "shield", space.copy_fits, copy_requirement)),
        )
        .child(ui::small(f(cx, "desk-migration-reserve", &[("reserve", i18n.bytes(space.reserve).as_str().into())]), cx))
        .into_any_element()
}
