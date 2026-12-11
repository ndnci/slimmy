//! The first-run guide, in thirteen steps, from "what is Slimmy" to automatic mode. Every
//! figure on the way comes from the real scan and the real optimization; nothing changes on
//! disk before the user presses "Optimize now", and automation only covers what the user
//! approves at the end.

use crate::app::View;
use crate::screens::review;
use crate::state::{Finished, JobKind, f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled, div, img, prelude::*, px, rems};
use slimmy_core::model::ScanMode;
use slimmy_storage::backend::{Stability, describe};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

pub const STEPS: usize = 13;

pub struct Onboarding {
    pub step: usize,
    pub automation: bool,
    pub compress: bool,
    pub dedup: bool,
    /// Look for new versions once a day (proposed on; the configuration's default stays off).
    pub updates: bool,
    /// Folders the user unticked in the last step.
    pub declined: HashSet<PathBuf>,
}

impl Default for Onboarding {
    fn default() -> Self {
        // Automatic mode is proposed on; it only ever acts on what is approved below.
        Onboarding { step: 0, automation: true, compress: true, dedup: true, updates: true, declined: HashSet::new() }
    }
}

/// The step to show: running jobs and finished ones move the guide forward on their own.
fn shown_step(o: &Onboarding, view: &View) -> usize {
    match view.s.job.as_ref().map(|j| &j.kind) {
        Some(JobKind::Scan) => return 4,
        Some(JobKind::Optimize) => return 10,
        _ => {}
    }
    let last = view.s.last.as_ref();
    match o.step {
        4 => match last.map(|l| &l.finished) {
            Some(Finished::Scan(..)) => 5,
            _ => 3,
        },
        10 => match last.map(|l| &l.finished) {
            Some(Finished::Optimize(_)) => 11,
            _ => 9,
        },
        s => s,
    }
}

/// Folders to propose for automatic mode: the top-level folders that hold the projects found,
/// with how many projects each holds.
fn candidates(view: &View) -> Vec<(PathBuf, usize)> {
    let Some(data) = view.data() else { return Vec::new() };
    let Some(scan) = data.last_scan.as_deref() else { return Vec::new() };
    let mut by: BTreeMap<PathBuf, usize> = BTreeMap::new();
    for p in &scan.projects {
        let folder = match p.root.strip_prefix(&data.home) {
            Ok(rest) => rest.components().next().map_or_else(|| p.root.clone(), |c| data.home.join(c)),
            Err(_) => p.root.parent().map_or_else(|| p.root.clone(), |d| d.to_path_buf()),
        };
        if folder == data.home {
            continue;
        }
        *by.entry(folder).or_default() += 1;
    }
    let mut out: Vec<_> = by.into_iter().collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.1));
    out.truncate(8);
    out
}

fn set_step(view: &View, step: usize) -> crate::app::Click {
    view.local(move |r, _| {
        if let Some(o) = &mut r.onboarding {
            o.step = step;
        }
        r.onboarding_scroll.scroll_to_top();
    })
}

pub fn render(o: &Onboarding, view: &View, scroller: &ui::Scroller, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let step = shown_step(o, view);
    let busy = view.s.busy();
    let title = t(cx, &format!("desk-onb-{step}-title"));
    let body = t(cx, &format!("desk-onb-{step}-body"));
    let content = step_content(o, step, view, cx);

    // Navigation: back, skip, next. Steps that run something have their own main button.
    let back = (step > 0 && !matches!(step, 4 | 5 | 10 | 11) && !busy)
        .then(|| button("onb-back", t(cx, "desk-back")).ghost().icon("chevron-left").on_click(set_step(view, step - 1)));
    let next: Option<AnyElement> = match step {
        3 => Some(
            button("onb-scan", t(cx, "desk-scan-my-computer"))
                .primary()
                .large()
                .icon("search")
                .disabled(busy || view.data().is_none_or(|d| d.config.scan.roots.is_empty()))
                .on_click({
                    let scan = view.act(|s, cx| s.scan(ScanMode::Quick, Vec::new(), cx));
                    let next = set_step(view, 4);
                    move |e, w, cx| {
                        scan(e, w, cx);
                        next(e, w, cx);
                    }
                })
                .into_any_element(),
        ),
        4 | 10 => None,
        9 => {
            let blocked = view.s.plan.as_ref().is_none_or(|p| p.selected().count() == 0);
            Some(
                button("onb-optimize", t(cx, "desk-optimize-now"))
                    .primary()
                    .large()
                    .icon("bolt")
                    .disabled(busy || blocked)
                    .on_click({
                        let go = view.act(|s, cx| s.optimize(cx));
                        let next = set_step(view, 10);
                        move |e, w, cx| {
                            go(e, w, cx);
                            next(e, w, cx);
                        }
                    })
                    .into_any_element(),
            )
        }
        12 => {
            let approve: Vec<PathBuf> = candidates(view).into_iter().map(|(p, _)| p).filter(|p| !o.declined.contains(p)).collect();
            let choices = crate::state::Finish { automation: o.automation, compress: o.compress, dedup: o.dedup, updates: o.updates };
            let state = view.state.clone();
            let root = view.root.clone();
            Some(
                button("onb-finish", t(cx, "desk-finish"))
                    .primary()
                    .large()
                    .icon("check")
                    .on_click(move |_, window, cx| {
                        let approve = approve.clone();
                        state.update(cx, |s, cx| s.finish_onboarding(choices, approve, cx));
                        root.update(cx, |r, cx| {
                            r.onboarding = None;
                            cx.notify();
                        });
                        crate::app::switch_to_main(state.clone(), window, cx);
                    })
                    .into_any_element(),
            )
        }
        _ => Some(
            button("onb-next", t(cx, if step == 0 { "desk-get-started" } else { "desk-next" }))
                .primary()
                .large()
                .icon("chevron-right")
                .on_click(set_step(view, step + 1))
                .into_any_element(),
        ),
    };
    let skip = (step < 12 && !busy).then(|| {
        let state = view.state.clone();
        let root = view.root.clone();
        button("onb-skip", t(cx, "desk-skip")).ghost().on_click(move |_, window, cx| {
            state.update(cx, |s, cx| s.skip_onboarding(cx));
            root.update(cx, |r, cx| {
                r.onboarding = None;
                cx.notify();
            });
            crate::app::switch_to_main(state.clone(), window, cx);
        })
    });

    let dots =
        div().flex().gap(rems(0.3)).children((0..STEPS).map(|i| {
            div().h(rems(0.3)).w(rems(if i == step { 1.4 } else { 0.5 })).rounded(px(999.)).bg(if i <= step { t_.accent } else { t_.track })
        }));

    div()
        .id("onboarding")
        .role(Role::Dialog)
        .aria_label(title.clone())
        .size_full()
        .bg(t_.bg)
        .child(ui::scroll_area(
            "onboarding-scroll",
            scroller,
            // Centred both ways while it fits, scrolling from the top once it does not.
            div().flex().flex_col().items_center().justify_center().min_h_full().w_full().p(rems(1.6)).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rems(1.4))
                    .w_full()
                    .max_w(rems(46.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(rems(0.5))
                                    .child(img("brand/mark.svg").size(rems(1.6)))
                                    .child(div().font_weight(FontWeight::BOLD).child("Slimmy")),
                            )
                            .child(
                                div()
                                    .id("onb-progress")
                                    .role(Role::ProgressIndicator)
                                    .aria_label(f(cx, "desk-onb-step", &[("step", (step as u64 + 1).into()), ("total", (STEPS as u64).into())]))
                                    .aria_numeric_value((step + 1) as f64)
                                    .aria_min_numeric_value(1.0)
                                    .aria_max_numeric_value(STEPS as f64)
                                    .flex()
                                    .items_center()
                                    .gap(rems(0.6))
                                    .child(dots)
                                    .child(ui::small(
                                        f(cx, "desk-onb-step", &[("step", (step as u64 + 1).into()), ("total", (STEPS as u64).into())]),
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(rems(0.5))
                            .child(ui::heading(title, 1, cx))
                            .child(div().text_size(rems(size::LEAD)).text_color(t_.text_muted).child(body)),
                    )
                    .child(content)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(rems(0.6))
                            .pt(rems(0.6))
                            .child(div().flex().gap(rems(0.4)).children(back).children(skip))
                            .children(next),
                    ),
            ),
            cx,
        ))
        .into_any_element()
}

fn step_content(o: &Onboarding, step: usize, view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let Some(data) = view.data() else {
        return ui::state_view("clock", t(cx, "desk-loading"), t(cx, "desk-loading-detail"), None, cx).into_any_element();
    };
    let scan = data.last_scan.as_deref();
    match step {
        0 => {
            let point = |glyph: &str, key: &str| {
                div()
                    .flex()
                    .gap(rems(0.8))
                    .items_start()
                    .child(div().p(rems(0.5)).rounded(px(9.)).bg(t_.success.bg).child(ui::icon(glyph, 1.2, t_.accent_text)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(rems(0.2))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(t(cx, &format!("{key}-title"))))
                            .child(ui::muted(t(cx, &format!("{key}-body")), cx)),
                    )
            };
            ui::card(cx)
                .gap(rems(1.1))
                .child(point("compress", "desk-onb-point-compress"))
                .child(point("duplicate", "desk-onb-point-dedup"))
                .child(point("undo", "desk-onb-point-undo"))
                .child(point("shield", "desk-onb-point-safe"))
                .into_any_element()
        }
        1 => ui::card(cx).child(crate::screens::settings_language_list(view, cx)).into_any_element(),
        2 => {
            let mut seen = HashSet::new();
            let mut card = ui::card(cx);
            for v in data.volumes.iter().filter(|v| !v.network && v.total > 0 && seen.insert(v.device.clone())) {
                let usable = describe(v).into_iter().find(|b| {
                    b.stability == Stability::Validated || (data.config.compression.experimental_backends && b.stability == Stability::Experimental)
                });
                let (tone, glyph, text) = match (&usable, v.capabilities.native_compression) {
                    (_, true) => (t_.success, "check", t(cx, "desk-onb-volume-native")),
                    (Some(b), _) => {
                        (t_.success, "check", f(cx, "desk-onb-volume-ok", &[("method", i18n.id("backend", b.backend.id()).as_str().into())]))
                    }
                    (None, _) => (t_.neutral, "minus", t(cx, "desk-onb-volume-none")),
                };
                card = card.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(rems(0.7))
                        .child(ui::icon("storage", 1.2, t_.text_muted))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(rems(12.))
                                .child(div().font_weight(FontWeight::MEDIUM).child(data.show(&v.mount_point)))
                                .child(ui::small(
                                    f(
                                        cx,
                                        "desk-volume-usage",
                                        &[
                                            ("used", i18n.bytes(v.total.saturating_sub(v.available)).as_str().into()),
                                            ("total", i18n.bytes(v.total).as_str().into()),
                                            ("free", i18n.bytes(v.available).as_str().into()),
                                        ],
                                    ),
                                    cx,
                                )),
                        )
                        .child(ui::badge(tone, glyph, text)),
                );
            }
            if seen.is_empty() {
                card = card.child(ui::muted(t(cx, "desk-no-volumes-detail"), cx));
            }
            card.into_any_element()
        }
        3 => ui::card(cx)
            .child(crate::screens::settings::list_editor(
                view,
                "scan.roots",
                t(cx, "desk-scan-roots"),
                data.config.scan.roots.iter().map(|p| p.display().to_string()).collect(),
                Some(view.path_input),
                cx,
            ))
            .child(ui::small(t(cx, "desk-onb-scan-roots-note"), cx))
            .child(ui::small(t(cx, "desk-onb-scan-note"), cx))
            .when_some(crate::app::outcome(view, cx), |el, o| el.child(o))
            .into_any_element(),
        4 | 10 => match &view.s.job {
            Some(job) => ui::card(cx).p(rems(0.)).overflow_hidden().child(crate::app::job_progress(job, view, cx)).into_any_element(),
            None => ui::state_view("clock", t(cx, "desk-starting"), SharedString::default(), None, cx).into_any_element(),
        },
        5 => {
            let Some(scan) = scan else { return div().into_any_element() };
            let savable = scan.estimate.compression + scan.estimate.dedup;
            // Docker is analyzed with the scan (when it runs here): what it could give back.
            let docker: u64 = view
                .s
                .plan
                .as_ref()
                .map_or(0, |p| p.actions.iter().filter(|a| crate::state::category(&a.kind) == "docker").map(|a| a.estimated_savings).sum());
            ui::card(cx)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(rems(1.6))
                        .child(ui::stat(
                            t(cx, "desk-onb-found"),
                            i18n.bytes(scan.totals.physical),
                            Some(i18n.get("count-projects", &[("count", (scan.projects.len() as u64).into())]).into()),
                            cx,
                        ))
                        .child(ui::stat(
                            t(cx, "desk-stat-remaining"),
                            format!("≈ {}", i18n.bytes(savable)),
                            Some(
                                i18n.get(
                                    "scan-savable-detail",
                                    &[
                                        ("compression", i18n.bytes(scan.estimate.compression).as_str().into()),
                                        ("dedup", i18n.bytes(scan.estimate.dedup).as_str().into()),
                                    ],
                                )
                                .into(),
                            ),
                            cx,
                        ))
                        .child(ui::stat(
                            t(cx, "desk-onb-regenerable"),
                            i18n.bytes(scan.estimate.cleanup),
                            Some(t(cx, "desk-onb-regenerable-detail")),
                            cx,
                        ))
                        .when(docker > 0, |el| {
                            el.child(ui::stat(
                                t(cx, "desk-onb-docker"),
                                format!("≈ {}", i18n.bytes(docker)),
                                Some(t(cx, "desk-onb-docker-detail")),
                                cx,
                            ))
                        }),
                )
                .children(ui::disk_effects(
                    &crate::state::disk_effects(
                        &data.volumes,
                        scan.targets().filter(|t| !t.managed).map(|t| (t.path.as_path(), t.estimate.compression + t.estimate.dedup)),
                        false,
                    ),
                    cx,
                ))
                .when(!scan.completed, |el| el.child(ui::notice(t_.warning, "alert", t(cx, "scan-incomplete"), None, cx)))
                .child(ui::small(t(cx, "scan-estimates-note"), cx))
                .into_any_element()
        }
        6 => {
            let Some(scan) = scan else { return div().into_any_element() };
            let mut kinds: BTreeMap<&str, u64> = BTreeMap::new();
            for target in scan.targets() {
                *kinds.entry(target.kind.id()).or_default() += target.size.physical;
            }
            let max = kinds.values().copied().max().unwrap_or(1).max(1);
            let mut card = ui::card(cx).child(ui::section(t(cx, "desk-onb-kinds"), cx));
            for (kind, bytes) in &kinds {
                card = card.child(ui::labelled_bar(ui::capitalized(i18n.id("kind", kind)), i18n.bytes(*bytes), *bytes as f64 / max as f64, cx));
            }
            let mut ecos: Vec<_> = scan.by_ecosystem.iter().collect();
            ecos.sort_by_key(|e| std::cmp::Reverse(e.size.physical));
            let names: Vec<String> = ecos
                .iter()
                .take(10)
                .map(|e| if i18n.has(&format!("ecosystem-{}", e.ecosystem)) { i18n.id("ecosystem", &e.ecosystem) } else { e.ecosystem.clone() })
                .collect();
            card.child(ui::section(t(cx, "desk-ecosystems-title"), cx)).child(ui::muted(names.join(" · "), cx)).into_any_element()
        }
        7 => ui::card(cx).child(review::allowed_switches(view, cx)).child(ui::small(t(cx, "desk-onb-allowed-note"), cx)).into_any_element(),
        8 => ui::card(cx).child(review::plan(view, data.config.appearance.show_technical_details, &review::CATEGORIES, cx)).into_any_element(),
        9 => {
            let Some(plan) = view.s.plan.as_ref() else { return div().into_any_element() };
            let selected = plan.selected().count() as u64;
            let mut card = ui::card(cx).child(div().text_size(rems(size::LEAD)).font_weight(FontWeight::SEMIBOLD).child(f(
                cx,
                "desk-plan-total",
                &[("count", selected.into()), ("size", i18n.bytes(plan.estimated_savings()).as_str().into())],
            )));
            card = card.children(review::plan_effects(view, cx)).child(review::mode_choice(view, cx)).child(review::deletion_summary(view, cx));
            card = card.child(ui::small(t(cx, "desk-onb-optimize-note"), cx));
            card.into_any_element()
        }
        11 => ui::card(cx)
            .when_some(crate::app::outcome(view, cx), |el, o| el.child(o))
            .child(ui::small(t(cx, "apply-measured-note"), cx))
            .into_any_element(),
        12 => {
            let toggle = |id: &'static str, on: bool, setter: fn(&mut Onboarding, bool), cx: &App| -> AnyElement {
                let act = view.local(move |r, _| {
                    if let Some(o) = &mut r.onboarding {
                        setter(o, !on);
                    }
                });
                ui::toggle(SharedString::from(id), on, t(cx, &format!("desk-{id}")), Some(t(cx, &format!("desk-{id}-detail"))), Rc::from(act), cx)
                    .into_any_element()
            };
            let mut card = ui::card(cx).child(toggle("onb-automation", o.automation, |o, v| o.automation = v, cx));
            if o.automation {
                card = card
                    .child(toggle("onb-compress", o.compress, |o, v| o.compress = v, cx))
                    .child(toggle("onb-dedup", o.dedup, |o, v| o.dedup = v, cx))
                    .child(ui::section(t(cx, "projects-approved"), cx));
                let list = candidates(view);
                if list.is_empty() {
                    card = card.child(ui::muted(t(cx, "desk-onb-no-folders"), cx));
                }
                for (path, count) in list {
                    let on = !o.declined.contains(&path);
                    let p = path.clone();
                    let act = view.local(move |r, _| {
                        if let Some(o) = &mut r.onboarding
                            && !o.declined.remove(&p)
                        {
                            o.declined.insert(p.clone());
                        }
                    });
                    card = card.child(ui::checkbox(
                        SharedString::from(format!("approve-{}", path.display())),
                        on,
                        data.show(&path),
                        Some(i18n.get("count-projects", &[("count", (count as u64).into())]).into()),
                        None,
                        Rc::from(act),
                        cx,
                    ));
                }
                card = card.child(ui::small(t(cx, "desk-onb-cleanup-never"), cx));
            }
            card.child(ui::divider(cx)).child(toggle("onb-updates", o.updates, |o, v| o.updates = v, cx)).into_any_element()
        }
        _ => div().into_any_element(),
    }
}
