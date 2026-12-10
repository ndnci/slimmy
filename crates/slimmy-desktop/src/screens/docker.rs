//! Docker: what the engine holds, what is protected, and a cleanup preview that only removes
//! what nothing uses, nothing protects and nothing will want back. Volumes are never part of a
//! cleanup.

use super::{cell, grid, header, table, tabs};
use crate::app::View;
use crate::state::{f, i18n, t};
use crate::ui::{self, button, theme};
use gpui::{AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, rems};
use slimmy_docker::model::Protection;
use std::rc::Rc;

const TABS: [&str; 9] = ["overview", "images", "containers", "volumes", "build-cache", "builders", "policies", "protected", "cleanup"];

fn protection(p: &Option<Protection>, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    match p {
        Some(p) => ui::badge(t_.neutral, "lock", i18n(cx).id("protection", &p.reason)).into_any_element(),
        None => ui::cell_muted("—", cx),
    }
}

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(data) = view.data() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let busy = view.s.busy();
    let analyze = view.act(|s, cx| s.docker_scan(cx));
    let mut page = div().flex().flex_col().gap(rems(1.));

    if !data.config.docker.enabled {
        let enable = view.act(|s, cx| s.set_config(vec![("docker.enabled", "true".into())], cx));
        return page
            .child(header(t(cx, "desk-nav-docker"), None, vec![], cx))
            .child(ui::card(cx).child(ui::state_view(
                "docker",
                t(cx, "desk-docker-off"),
                t(cx, "docker-disabled"),
                Some(button("docker-enable", t(cx, "desk-enable")).primary().on_click(enable).into_any_element()),
                cx,
            )))
            .into_any_element();
    }
    let Some(report) = view.s.docker.report.as_deref() else {
        page = page.child(header(t(cx, "desk-nav-docker"), Some(t(cx, "desk-docker-subtitle")), vec![], cx));
        let body = match &view.s.docker.error {
            Some(e) => ui::state_view(
                "alert",
                t(cx, "desk-docker-failed"),
                e.clone(),
                Some(button("docker-retry", t(cx, "desk-retry")).icon("refresh").disabled(busy).on_click(analyze).into_any_element()),
                cx,
            ),
            None => ui::state_view(
                "docker",
                t(cx, "desk-docker-analyze-title"),
                t(cx, "desk-docker-analyze-detail"),
                Some(
                    button("docker-analyze", t(cx, "desk-docker-analyze"))
                        .primary()
                        .icon("search")
                        .disabled(busy)
                        .on_click(analyze)
                        .into_any_element(),
                ),
                cx,
            ),
        };
        return page.child(ui::card(cx).child(body)).into_any_element();
    };

    let subtitle = f(
        cx,
        "desk-docker-header",
        &[
            ("version", report.engine.version.as_str().into()),
            ("context", report.context.name.as_str().into()),
            ("time", i18n.date_time(report.scanned_at).as_str().into()),
        ],
    );
    page = page.child(header(
        t(cx, "desk-nav-docker"),
        Some(subtitle),
        vec![button("docker-refresh", t(cx, "desk-refresh")).icon("refresh").disabled(busy).on_click(analyze).into_any_element()],
        cx,
    ));
    if report.context.remote {
        page = page.child(ui::notice(t_.info, "globe", t(cx, "advice-remote-context"), None, cx));
    }
    let options: Vec<(SharedString, SharedString, ui::Handler)> = TABS
        .iter()
        .map(|&k| {
            (SharedString::from(k), t(cx, &format!("desk-docker-tab-{k}")), Rc::from(view.local(move |r, _| r.ui.docker_tab = k)) as ui::Handler)
        })
        .collect();
    page = page.child(tabs("docker-tabs", options, view.ui.docker_tab, t(cx, "desk-nav-docker"), cx));

    let body: AnyElement = match view.ui.docker_tab {
        "images" => {
            let w = [3.2, 1.1, 1.1, 1.2, 1.0, 1.3];
            let mut tbl = table(cx).child(ui::header_row(
                ["column-image", "column-on-disk", "desk-exclusive", "column-created", "column-used-by", "column-protection"]
                    .iter()
                    .map(|k| t(cx, k))
                    .collect(),
                &w,
                cx,
            ));
            let mut images: Vec<_> = report.images.iter().collect();
            images.sort_by_key(|i| std::cmp::Reverse(i.size));
            for i in images.iter().take(300) {
                tbl = tbl.child(ui::row(
                    vec![
                        ui::cell(i.display_name(), cx),
                        ui::cell(i18n.bytes(i.size), cx),
                        ui::cell_muted(i18n.bytes(i.exclusive_size()), cx),
                        ui::cell_muted(i18n.date(i.created), cx),
                        ui::cell_muted(i.used_by.len().to_string(), cx),
                        protection(&i.protection, cx),
                    ],
                    &w,
                    cx,
                ));
            }
            tbl.into_any_element()
        }
        "containers" => {
            let w = [2.2, 2.2, 1.0, 1.0, 1.4, 1.3];
            let mut tbl = table(cx).child(ui::header_row(
                ["column-name", "column-image", "column-state", "desk-writable", "desk-compose", "column-protection"]
                    .iter()
                    .map(|k| t(cx, k))
                    .collect(),
                &w,
                cx,
            ));
            for c in &report.containers {
                tbl = tbl.child(ui::row(
                    vec![
                        ui::cell(c.name.clone(), cx),
                        ui::cell_muted(c.image.clone(), cx),
                        ui::cell_muted(c.state.clone(), cx),
                        ui::cell_muted(c.size_rw.map_or("—".into(), |s| i18n.bytes(s)), cx),
                        ui::cell_muted(c.compose_project.clone().unwrap_or_else(|| "—".into()), cx),
                        protection(&c.protection, cx),
                    ],
                    &w,
                    cx,
                ));
            }
            if report.containers.is_empty() {
                tbl = tbl.child(div().p(rems(0.8)).child(ui::muted(t(cx, "desk-none"), cx)));
            }
            tbl.into_any_element()
        }
        "volumes" => {
            let w = [3.0, 1.0, 1.0, 1.4, 1.3];
            let mut tbl = table(cx).child(ui::header_row(
                ["column-name", "column-driver", "column-on-disk", "column-used-by", "column-protection"].iter().map(|k| t(cx, k)).collect(),
                &w,
                cx,
            ));
            for v in &report.volumes {
                let name = if v.anonymous { format!("{} ({})", ui_short(&v.name), t(cx, "docker-anonymous")) } else { v.name.clone() };
                tbl = tbl.child(ui::row(
                    vec![
                        ui::cell(name, cx),
                        ui::cell_muted(v.driver.clone(), cx),
                        ui::cell_muted(v.size.map_or("—".into(), |s| i18n.bytes(s)), cx),
                        ui::cell_muted(if v.used_by.is_empty() { "—".into() } else { v.used_by.join(", ") }, cx),
                        protection(&v.protection, cx),
                    ],
                    &w,
                    cx,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap(rems(0.7))
                .child(ui::notice(t_.info, "shield", t(cx, "docker-volumes-never"), Some(t(cx, "docker-volumes-note")), cx))
                .child(tbl)
                .into_any_element()
        }
        "build-cache" => {
            let in_use = report.build_cache.iter().filter(|r| r.in_use).count();
            let prune =
                view.confirm(t(cx, "desk-docker-cache-prune"), t(cx, "docker-cache-prune-confirm"), t(cx, "desk-docker-cache-prune"), true, {
                    let state = view.state.clone();
                    move |cx| state.update(cx, |s, cx| s.docker_cache_prune(cx))
                });
            let w = [3.0, 1.0, 1.0, 1.6];
            let mut records: Vec<_> = report.build_cache.iter().collect();
            records.sort_by_key(|r| std::cmp::Reverse(r.size));
            let mut tbl = table(cx).child(ui::header_row(
                ["column-description", "column-on-disk", "column-state", "column-last-used"].iter().map(|k| t(cx, k)).collect(),
                &w,
                cx,
            ));
            for r in records.iter().take(100) {
                tbl = tbl.child(ui::row(
                    vec![
                        ui::cell(if r.description.is_empty() { r.kind.clone() } else { r.description.clone() }, cx),
                        ui::cell(i18n.bytes(r.size), cx),
                        ui::cell_muted(ui::capitalized(t(cx, if r.in_use { "protection-in-use" } else { "desk-idle" })), cx),
                        ui::cell_muted(r.last_used_at.clone().unwrap_or_else(|| "—".into()), cx),
                    ],
                    &w,
                    cx,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap(rems(0.8))
                .child(
                    ui::card(cx)
                        .child(ui::stat(
                            t(cx, "docker-build-cache"),
                            i18n.bytes(report.totals.build_cache_bytes),
                            Some(
                                i18n.get(
                                    "docker-cache-summary",
                                    &[
                                        ("size", i18n.bytes(report.totals.build_cache_bytes).as_str().into()),
                                        ("count", (report.build_cache.len() as u64).into()),
                                        ("in_use", (in_use as u64).into()),
                                    ],
                                )
                                .into(),
                            ),
                            cx,
                        ))
                        .child(ui::small(t(cx, "docker-cache-gc-hint"), cx))
                        .child(
                            div().child(
                                button("cache-prune", t(cx, "desk-docker-cache-prune"))
                                    .danger()
                                    .icon("broom")
                                    .disabled(busy || report.build_cache.is_empty())
                                    .on_click(prune),
                            ),
                        ),
                )
                .child(tbl)
                .into_any_element()
        }
        "builders" => {
            let w = [2.0, 1.2, 1.0, 1.4, 1.6];
            let mut tbl = table(cx).child(ui::header_row(
                ["column-name", "column-driver", "desk-current", "column-gc", "column-last-used"].iter().map(|k| t(cx, k)).collect(),
                &w,
                cx,
            ));
            for b in &report.builders {
                tbl = tbl.child(ui::row(
                    vec![
                        ui::cell(b.name.clone(), cx),
                        ui::cell_muted(b.driver.clone(), cx),
                        ui::cell_muted(i18n.t(if b.current { "word-yes" } else { "word-no" }), cx),
                        if b.has_gc_policy {
                            ui::badge(t_.success, "check", t(cx, "desk-configured")).into_any_element()
                        } else {
                            ui::badge(t_.warning, "alert", t(cx, "desk-not-configured")).into_any_element()
                        },
                        ui::cell_muted(b.last_activity.clone().unwrap_or_else(|| "—".into()), cx),
                    ],
                    &w,
                    cx,
                ));
            }
            if !report.buildx_available {
                tbl = tbl.child(div().p(rems(0.8)).child(ui::muted(t(cx, "desk-buildx-missing"), cx)));
            }
            tbl.into_any_element()
        }
        "policies" => policies(view, cx),
        "protected" => protected(view, cx),
        "cleanup" => cleanup(view, cx),
        _ => overview(view, cx),
    };
    page.child(body).into_any_element()
}

fn ui_short(name: &str) -> String {
    name.chars().take(12).collect()
}

fn overview(view: &View, cx: &App) -> AnyElement {
    let report = view.s.docker.report.as_deref().expect("report");
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let technical = view.data().is_some_and(|d| d.config.appearance.show_technical_details);
    let totals = &report.totals;
    let stopped = report.containers.iter().filter(|c| c.is_stopped()).count();
    let mut page = div().flex().flex_col().gap(rems(1.)).child(
        grid()
            .child(cell(12., cx).child(ui::stat(
                t(cx, "docker-images"),
                i18n.bytes(totals.images_bytes),
                Some(f(
                    cx,
                    "desk-docker-images-detail",
                    &[("count", (report.images.len() as u64).into()), ("unused", i18n.bytes(totals.unused_images_exclusive_bytes).as_str().into())],
                )),
                cx,
            )))
            .child(cell(12., cx).child(ui::stat(
                t(cx, "docker-containers"),
                i18n.bytes(totals.containers_rw_bytes),
                Some(f(
                    cx,
                    "desk-docker-containers-detail",
                    &[("count", (report.containers.len() as u64).into()), ("stopped", (stopped as u64).into())],
                )),
                cx,
            )))
            .child(cell(12., cx).child(ui::stat(
                t(cx, "docker-volumes"),
                i18n.bytes(totals.volumes_bytes),
                Some(f(
                    cx,
                    "desk-docker-volumes-detail",
                    &[("count", (report.volumes.len() as u64).into()), ("unused", i18n.bytes(totals.unused_volumes_bytes).as_str().into())],
                )),
                cx,
            )))
            .child(cell(12., cx).child(ui::stat(
                t(cx, "docker-build-cache"),
                i18n.bytes(totals.build_cache_bytes),
                Some(f(cx, "desk-docker-cache-detail", &[("size", i18n.bytes(totals.build_cache_in_use_bytes).as_str().into())])),
                cx,
            ))),
    );
    if report.coolify.detected {
        page = page.child(ui::notice(t_.info, "info", t(cx, "docker-coolify"), None, cx));
    }
    if !report.advice.is_empty() {
        let mut advice = ui::card(cx).child(ui::heading(t(cx, "docker-advice-title"), 2, cx));
        for a in &report.advice {
            let mut text = i18n.id("advice", &a.id);
            if let Some(subject) = &a.subject {
                text = format!("{text} ({subject})");
            }
            if let Some(bytes) = a.bytes {
                text = format!("{text} — {}", i18n.bytes(bytes));
            }
            advice = advice.child(div().flex().gap(rems(0.5)).child(ui::icon("info", 1.0, t_.info.fg)).child(ui::muted(text, cx)));
        }
        page = page.child(advice);
    }
    let e = &report.engine;
    let mut engine = ui::card(cx)
        .child(ui::heading(t(cx, "desk-docker-engine"), 2, cx))
        .child(ui::field(t(cx, "desk-version"), format!("{} {}", e.name, e.version), cx))
        .child(ui::field(
            t(cx, "desk-storage-driver"),
            format!("{}{}", e.storage_driver, e.backing_filesystem.as_ref().map(|b| format!(" ({b})")).unwrap_or_default()),
            cx,
        ))
        .child(ui::field(
            t(cx, "desk-docker-kind"),
            t(
                cx,
                if e.desktop {
                    "desk-docker-desktop"
                } else if e.rootless {
                    "desk-docker-rootless"
                } else {
                    "desk-docker-engine-kind"
                },
            ),
            cx,
        ));
    if technical {
        engine = engine
            .child(ui::field("API", e.api_version.clone(), cx))
            .child(ui::field(t(cx, "desk-root-dir"), e.root_dir.clone(), cx))
            .child(ui::field(t(cx, "desk-log-driver"), e.logging_driver.clone(), cx))
            .child(ui::field("containerd", i18n.t(if e.containerd_image_store { "word-yes" } else { "word-no" }), cx))
            .child(ui::field(t(cx, "desk-endpoint"), report.context.host.clone(), cx));
    }
    page.child(engine).into_any_element()
}

fn policies(view: &View, cx: &App) -> AnyElement {
    let data = view.data().expect("data");
    let d = &data.config.docker;
    let i18n = i18n(cx);
    let set = |key: &'static str, value: String| view.act(move |s, cx| s.set_config(vec![(key, value.clone())], cx));
    let age = |key: &'static str, current: u64, choices: &[u64], cx: &App| -> AnyElement {
        let opts = choices
            .iter()
            .map(|&h| {
                (
                    SharedString::from(h.to_string()),
                    SharedString::from(if h == 0 { t(cx, "desk-none").to_string() } else { i18n.duration(std::time::Duration::from_secs(h * 3600)) }),
                    Rc::from(set(key, h.to_string())) as ui::Handler,
                )
            })
            .collect();
        ui::segmented(key, opts, &current.to_string(), t(cx, &format!("desk-cfg-{}", key.replace(['.', '_'], "-"))), cx).into_any_element()
    };
    let budget_opts: Vec<(SharedString, SharedString, ui::Handler)> = [0u64, 5, 10, 20, 50]
        .iter()
        .map(|&g| {
            let bytes = g * 1024 * 1024 * 1024;
            (
                SharedString::from(bytes.to_string()),
                SharedString::from(if g == 0 { t(cx, "desk-none").to_string() } else { i18n.bytes(bytes) }),
                Rc::from(set("docker.build_cache_budget_bytes", bytes.to_string())) as ui::Handler,
            )
        })
        .collect();
    let keep_opts: Vec<(SharedString, SharedString, ui::Handler)> = [1u32, 2, 3, 5]
        .iter()
        .map(|&n| {
            (
                SharedString::from(n.to_string()),
                SharedString::from(n.to_string()),
                Rc::from(set("docker.keep_versions_per_repository", n.to_string())) as ui::Handler,
            )
        })
        .collect();
    let stopped = d.prune_stopped_containers;
    let networks = d.prune_unused_networks;
    ui::card(cx)
        .child(ui::heading(t(cx, "desk-docker-tab-policies"), 2, cx))
        .child(ui::muted(t(cx, "docker-protect-always"), cx))
        .child(super::settings::labelled(
            t(cx, "desk-cfg-docker-image-min-age-hours"),
            age("docker.image_min_age_hours", d.image_min_age_hours, &[24, 72, 168, 720], cx),
            cx,
        ))
        .child(super::settings::labelled(
            t(cx, "desk-cfg-docker-keep-versions-per-repository"),
            ui::segmented("keep", keep_opts, &d.keep_versions_per_repository.to_string(), t(cx, "desk-cfg-docker-keep-versions-per-repository"), cx)
                .into_any_element(),
            cx,
        ))
        .child(super::settings::labelled(
            t(cx, "desk-cfg-docker-build-cache-budget-bytes"),
            ui::segmented("budget", budget_opts, &d.build_cache_budget_bytes.to_string(), t(cx, "desk-cfg-docker-build-cache-budget-bytes"), cx)
                .into_any_element(),
            cx,
        ))
        .child(super::settings::labelled(
            t(cx, "desk-cfg-docker-build-cache-min-age-hours"),
            age("docker.build_cache_min_age_hours", d.build_cache_min_age_hours, &[0, 24, 72, 168], cx),
            cx,
        ))
        .child(ui::toggle(
            "prune-stopped",
            stopped,
            t(cx, "desk-cfg-docker-prune-stopped-containers"),
            Some(t(cx, "advice-stopped-containers")),
            Rc::from(set("docker.prune_stopped_containers", (!stopped).to_string())),
            cx,
        ))
        .child(ui::toggle(
            "prune-networks",
            networks,
            t(cx, "desk-cfg-docker-prune-unused-networks"),
            None,
            Rc::from(set("docker.prune_unused_networks", (!networks).to_string())),
            cx,
        ))
        .into_any_element()
}

fn protected(view: &View, cx: &App) -> AnyElement {
    let data = view.data().expect("data");
    let d = &data.config.docker;
    let lists: [(&'static str, &str, &Vec<String>); 3] = [
        ("docker.protect_labels", "docker-protect-labels", &d.protect_labels),
        ("docker.protect_images", "docker-protect-images", &d.protect_images),
        ("docker.protect_compose_projects", "docker-protect-compose", &d.protect_compose_projects),
    ];
    let mut card = ui::card(cx).child(ui::heading(t(cx, "docker-protect-title"), 2, cx)).child(ui::muted(t(cx, "docker-protect-always"), cx));
    for (key, title, list) in lists {
        card = card.child(super::settings::list_editor(view, key, t(cx, title), list.clone(), None, cx));
    }
    let mut adder = div().flex().flex_wrap().items_end().gap(rems(0.5)).child(div().w(rems(22.)).child(view.docker_input.clone()));
    for (key, title, _) in lists {
        let field = view.docker_input.clone();
        let add = view.act_with_app(move |state, cx| {
            let value = field.read(cx).content.trim().to_string();
            if value.is_empty() {
                return;
            }
            field.update(cx, |f, cx| f.clear(cx));
            state.update(cx, |s, cx| s.edit_list(key, value, true, cx));
        });
        adder = adder.child(
            button(SharedString::from(format!("add-{key}")), f(cx, "desk-add-to", &[("list", t(cx, title).as_ref().into())]))
                .icon("plus")
                .on_click(add),
        );
    }
    card.child(adder).into_any_element()
}

fn cleanup(view: &View, cx: &App) -> AnyElement {
    let i18n = i18n(cx);
    let busy = view.s.busy();
    let o = view.s.docker.options;
    let opt = |id: &'static str, on: bool, setter: fn(&mut slimmy_docker::CleanupOptions, bool), cx: &App| -> AnyElement {
        let act = view.act(move |s, cx| {
            setter(&mut s.docker.options, !on);
            s.update_docker_preview();
            cx.notify();
        });
        ui::checkbox(SharedString::from(format!("docker-opt-{id}")), on, t(cx, &format!("desk-docker-opt-{id}")), None, None, Rc::from(act), cx)
            .into_any_element()
    };
    let mut page = div().flex().flex_col().gap(rems(1.)).child(
        ui::card(cx)
            .child(ui::heading(t(cx, "docker-cleanup-title"), 2, cx))
            .child(ui::muted(t(cx, "docker-volumes-never"), cx))
            .child(opt("images", o.images, |o, v| o.images = v, cx))
            .child(opt("containers", o.stopped_containers, |o, v| o.stopped_containers = v, cx))
            .child(opt("networks", o.unused_networks, |o, v| o.unused_networks = v, cx))
            .child(opt("build-cache", o.build_cache, |o, v| o.build_cache = v, cx)),
    );
    let Some(preview) = view.s.docker.preview.as_ref() else { return page.into_any_element() };
    if preview.is_empty() {
        return page
            .child(ui::card(cx).child(ui::state_view("check", t(cx, "docker-cleanup-empty"), t(cx, "docker-protect-always"), None, cx)))
            .into_any_element();
    }
    let w = [3.0, 1.2, 1.2];
    let mut tbl = table(cx).id("docker-remove").role(Role::Table).aria_label(t(cx, "docker-cleanup-title")).child(ui::header_row(
        ["column-name", "column-kind", "column-on-disk"].iter().map(|k| t(cx, k)).collect(),
        &w,
        cx,
    ));
    for r in &preview.remove {
        tbl = tbl.child(ui::row(
            vec![
                ui::cell(r.name.clone(), cx),
                ui::cell_muted(ui::capitalized(i18n.id("docker-kind", &r.kind)), cx),
                ui::cell_muted(i18n.bytes(r.size), cx),
            ],
            &w,
            cx,
        ));
    }
    if let Some(cache) = &preview.build_cache {
        tbl = tbl.child(ui::row(
            vec![
                ui::cell(t(cx, "docker-build-cache"), cx),
                ui::cell_muted(t(cx, "docker-build-cache"), cx),
                ui::cell_muted(format!("≈ {}", i18n.bytes(cache.estimated_bytes)), cx),
            ],
            &w,
            cx,
        ));
    }
    let count = preview.remove.len() as u64;
    let go = view.confirm(
        t(cx, "docker-cleanup-title"),
        i18n.get("docker-cleanup-confirm", &[("count", count.into())]).into(),
        t(cx, "desk-docker-clean"),
        true,
        {
            let state = view.state.clone();
            move |cx| state.update(cx, |s, cx| s.docker_cleanup(cx))
        },
    );
    let mut kept = div()
        .flex()
        .flex_col()
        .gap(rems(0.2))
        .child(ui::section(i18n.get("docker-cleanup-kept", &[("count", (preview.kept.len() as u64).into())]), cx));
    for k in preview.kept.iter().take(40) {
        kept = kept.child(ui::small(
            format!("{} ({}) — {}", k.resource.name, i18n.id("docker-kind", &k.resource.kind), i18n.id("protection", &k.protection.reason)),
            cx,
        ));
    }
    page = page
        .child(tbl)
        .child(
            ui::card(cx)
                .child(ui::muted(i18n.get("docker-cleanup-estimate", &[("size", i18n.bytes(preview.estimated_bytes).as_str().into())]), cx))
                .child(div().flex().child(button("docker-clean", t(cx, "desk-docker-clean")).danger().icon("trash").disabled(busy).on_click(go))),
        )
        .child(ui::card(cx).child(kept));

    page.into_any_element()
}
