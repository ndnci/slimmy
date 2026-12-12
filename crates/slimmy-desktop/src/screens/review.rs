//! The plan under review: what would happen, why, how much it should save, whether it can be
//! undone, and the user's choices. Shown in a window of steps over the application, and in
//! the first-run guide.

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
        | ActionKind::CleanVariants { path }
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

/// What an action is for, as a small icon: why it is proposed.
fn reason_icon(reason: &str) -> &'static str {
    match reason {
        "compressible-content" => "compress",
        "duplicate-content" => "duplicate",
        "unused-regenerable" | "recently-used" => "clock",
        "rebuildable-cache" | "rebuilt-on-next-build" => "refresh",
        "tool-prune" | "superseded-builds" => "broom",
        "worktree-orphaned" | "worktree-branch-deleted" => "trash",
        "unmovable" => "lock",
        _ => "info",
    }
}

/// Whether the group `cat` of `len` rows is open: as the user left it, otherwise open when short.
pub fn group_open(view: &View, cat: &str, len: usize) -> bool {
    view.s.groups.get(cat).copied().unwrap_or(len <= 10)
}

/// The plan's categories `cats`, each action with its checkbox on one line. Each category has
/// a box that ticks all of it and opens or closes, and shift-click ticks every row between two
/// clicks.
pub fn plan(view: &View, technical: bool, cats: &[&str], cx: &App) -> AnyElement {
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
        .filter(|a| {
            let cat = category(&a.kind);
            matches!(cat, "compression" | "dedup") && cats.contains(&cat) && enabled(cat) && !waits_for_fix(plan, a)
        })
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

    let mut shown = 0;
    for &cat in CATEGORIES.iter().filter(|c| cats.contains(c)) {
        let actions: Vec<&Action> = plan.actions.iter().filter(|a| category(&a.kind) == cat).collect();
        if actions.is_empty() {
            continue;
        }
        shown += 1;
        let open = group_open(view, cat, actions.len());
        let title = f(cx, &format!("desk-category-{cat}"), &[("count", (actions.len() as u64).into())]);
        let toggle = view.act(move |s, cx| {
            s.groups.insert(cat.to_string(), !open);
            cx.notify();
        });
        let opener = ui::icon_button(
            SharedString::from(format!("open-{cat}")),
            if open { "chevron-down" } else { "chevron-right" },
            if open { t(cx, "desk-collapse") } else { t(cx, "desk-expand") },
        )
        .on_click(toggle);
        let head: AnyElement = if enabled(cat) && actions.len() > 1 {
            let on = actions.iter().filter(|a| a.selected).count();
            let savings: u64 = actions.iter().filter(|a| a.selected).map(|a| a.estimated_savings).sum();
            select_all(
                view,
                &format!("select-{cat}"),
                actions.iter().map(|a| a.id).collect(),
                ui::Check::of(on, actions.len()),
                title,
                Some(f(cx, "desk-category-selected", &[("selected", (on as u64).into()), ("size", i18n.bytes(savings).as_str().into())])),
                cx,
            )
        } else {
            ui::section(title, cx).into_any_element()
        };
        let mut group =
            div().flex().flex_col().child(div().flex().items_center().gap(rems(0.2)).child(opener).child(div().flex_1().min_w(px(0.)).child(head)));
        if !enabled(cat) {
            group = group.child(ui::small(t(cx, "desk-category-not-allowed"), cx).pl(rems(2.4)));
        }
        if !open {
            groups = groups.child(group);
            continue;
        }
        let order: Rc<Vec<u32>> = Rc::new(actions.iter().take(SHOWN).map(|a| a.id).collect());
        for action in actions.iter().take(SHOWN) {
            let id = action.id;
            let reason = i18n.id("reason", &action.reason);
            let undo = f(cx, "desk-undo", &[("value", i18n.id("reversibility", action.reversibility.id()).as_str().into())]);
            let irreversible = action.reversibility == Reversibility::Irreversible;
            let state = view.state.clone();
            let order = order.clone();
            let click: ui::Handler = Rc::new(move |e: &gpui::ClickEvent, _, cx| {
                let shift = e.modifiers().shift;
                state.update(cx, |s, cx| s.click_action(id, shift, &order, cx));
            });
            let label = format!("{} — {}", i18n.id("action", action.kind.id()), subject(view, action));
            let size: SharedString = if matches!(action.kind, ActionKind::PruneCache { .. }) {
                t(cx, "estimate-after-run")
            } else {
                format!("≈ {}", i18n.bytes(action.estimated_savings)).into()
            };
            let mut trailing: Vec<AnyElement> = vec![
                ui::icon_tip(SharedString::from(format!("why-{id}")), reason_icon(&action.reason), t_.text_muted, ui::capitalized(reason.clone()))
                    .into_any_element(),
                if irreversible {
                    ui::icon_tip(SharedString::from(format!("undo-{id}")), "trash", t_.danger.fg, t(cx, "desk-irreversible")).into_any_element()
                } else {
                    ui::icon_tip(SharedString::from(format!("undo-{id}")), "undo", t_.text_faint, undo.clone()).into_any_element()
                },
            ];
            if technical {
                let facts =
                    format!("{} · {} · {}", action.kind.id(), i18n.id("risk", action.risk.id()), action.ecosystem.clone().unwrap_or_default());
                trailing.push(ui::icon_tip(SharedString::from(format!("tech-{id}")), "info", t_.text_faint, facts).into_any_element());
            }
            trailing.push(
                div().min_w(rems(5.2)).text_size(rems(size::SMALL)).text_color(t_.text_muted).flex().justify_end().child(size).into_any_element(),
            );
            let row = ui::check_row(
                SharedString::from(format!("action-{id}")),
                if action.selected { ui::Check::On } else { ui::Check::Off },
                label,
                Some(SharedString::from(format!("{reason}. {undo}"))),
                trailing,
                click,
                cx,
            )
            .pl(rems(2.4));
            group = group.child(row);
        }
        if actions.len() > SHOWN {
            group = group.child(ui::small(i18n.get("list-more", &[("count", ((actions.len() - SHOWN) as u64).into())]), cx).pl(rems(2.9)));
        }
        groups = groups.child(group);
    }
    if shown == 0 {
        return ui::state_view("check", t(cx, "plan-empty"), t(cx, "desk-plan-empty-detail"), None, cx).into_any_element();
    }
    if !plan.skipped.is_empty() && cats.contains(&"compression") {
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

/// The steps of the review window: what Slimmy may do, the folders, the deletions when the
/// plan offers any, and the confirmation.
pub fn steps(view: &View) -> Vec<&'static str> {
    let deletions = view.s.plan.as_ref().is_some_and(|p| p.actions.iter().any(|a| matches!(category(&a.kind), "cleanup" | "docker")));
    let mut steps = vec!["allow", "folders"];
    if deletions {
        steps.push("deletions");
    }
    steps.push("confirm");
    steps
}

/// The review, in a window over the application, one step at a time.
pub fn modal(view: &View, cx: &App) -> Option<AnyElement> {
    let step = view.s.review_step?;
    let steps = steps(view);
    let step = step.min(steps.len() - 1);
    let name = steps[step];
    let last = step + 1 == steps.len();
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let technical = view.data().is_some_and(|d| d.config.appearance.show_technical_details);
    let close: ui::Handler = Rc::from(view.act(|s, cx| s.close_review(cx)));
    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(rems(1.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.15))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(t(cx, &format!("desk-review-step-{name}"))))
                .child(ui::small(t(cx, &format!("desk-review-step-{name}-detail")), cx)),
        )
        .child(ui::stepper(
            step,
            steps.len(),
            f(cx, "desk-onb-step", &[("step", (step as u64 + 1).into()), ("total", (steps.len() as u64).into())]),
            cx,
        ))
        .into_any_element();
    let body: AnyElement = match (&view.s.plan, name) {
        (None, _) => div()
            .flex()
            .flex_col()
            .gap(rems(0.8))
            .child(ui::state_view("search", t(cx, "desk-job-plan"), t(cx, "desk-plan-preparing"), None, cx))
            .child(crate::app::progress_bar(None, false, t(cx, "desk-job-plan"), cx))
            .into_any_element(),
        (Some(_), "allow") => allowed_switches(view, cx).into_any_element(),
        (Some(_), "folders") => plan(view, technical, &["access", "compression", "dedup"], cx),
        (Some(_), "deletions") => div()
            .flex()
            .flex_col()
            .gap(rems(0.8))
            .child(plan(view, technical, &["cleanup", "docker"], cx))
            .child(deletion_summary(view, cx))
            .into_any_element(),
        (Some(_), _) => div()
            .flex()
            .flex_col()
            .gap(rems(1.))
            .children(plan_effects(view, cx))
            .child(deletion_summary(view, cx))
            .child(mode_choice(view, cx))
            .into_any_element(),
    };
    let (selected, savings) = view.s.plan.as_ref().map_or((0, 0), |p| (p.selected().count(), p.estimated_savings()));
    let back = view.act(move |s, cx| {
        s.review_step = Some(step.saturating_sub(1));
        cx.notify();
    });
    let next = view.act(move |s, cx| {
        s.review_step = Some(step + 1);
        cx.notify();
    });
    let go = view.act(|s, cx| s.optimize(cx));
    let blocked = selected == 0 || view.s.busy();
    let footer = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(rems(1.))
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().font_weight(FontWeight::SEMIBOLD).child(f(
                    cx,
                    "desk-plan-total",
                    &[("count", (selected as u64).into()), ("size", i18n.bytes(savings).as_str().into())],
                )))
                .child(div().text_size(rems(size::SMALL)).text_color(t_.text_faint).child(t(cx, "scan-estimates-note"))),
        )
        .child(
            div()
                .flex()
                .gap(rems(0.5))
                .when(step > 0, |el| el.child(button("review-back", t(cx, "desk-back")).icon("chevron-left").ghost().on_click(back)))
                .child(if last {
                    button("optimize-now", t(cx, "desk-optimize-now"))
                        .primary()
                        .icon("bolt")
                        .disabled(blocked)
                        .description(if selected == 0 { t(cx, "desk-nothing-selected") } else { t(cx, "apply-downtime-note") })
                        .on_click(go)
                        .into_any_element()
                } else {
                    button("review-next", t(cx, "desk-next"))
                        .primary()
                        .icon("chevron-right")
                        .disabled(view.s.plan.is_none())
                        .on_click(next)
                        .into_any_element()
                }),
        )
        .into_any_element();
    Some(ui::modal("review", t(cx, "desk-review-title"), t(cx, "desk-close"), close, Some(header), body, footer, cx).into_any_element())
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
