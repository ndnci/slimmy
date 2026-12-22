//! Settings, in sixteen sections. Every change goes through `Config::set` (validated), is
//! saved and is sent to the daemon, exactly as `slimmy config set` does.

use super::header;
use crate::app::View;
use crate::input::TextField;
use crate::state::{Screen, f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{
    AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, PathPromptOptions, Role, SharedString, Styled, div, prelude::*, px, rems,
};
use std::rc::Rc;

pub const SECTIONS: [&str; 16] = [
    "general",
    "automation",
    "locations",
    "exclusions",
    "backends",
    "compression",
    "dedup",
    "docker",
    "performance",
    "notifications",
    "appearance",
    "language",
    "privacy",
    "updates",
    "advanced",
    "recovery",
];

/// The icon of a section of the settings.
fn section_icon(key: &str) -> &'static str {
    match key {
        "general" => "settings",
        "automation" => "clock",
        "locations" => "folder",
        "exclusions" => "eye-off",
        "backends" => "layers",
        "compression" => "compress",
        "dedup" => "duplicate",
        "docker" => "docker",
        "performance" => "gauge",
        "notifications" => "bell",
        "appearance" => "palette",
        "language" => "globe",
        "privacy" => "shield",
        "updates" => "download",
        "advanced" => "squares",
        _ => "lifebuoy",
    }
}

/// A label above a control.
pub fn labelled(label: SharedString, control: AnyElement, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(rems(0.35))
        .py(rems(0.4))
        .child(div().text_size(rems(size::BODY)).text_color(theme(cx).text).child(label))
        .child(control)
}

/// One of a few values for a setting.
fn choice(view: &View, key: &'static str, current: String, options: Vec<(String, SharedString)>, cx: &App) -> AnyElement {
    let label = t(cx, &format!("desk-cfg-{}", key.replace(['.', '_'], "-")));
    let opts = options
        .into_iter()
        .map(|(value, text)| {
            let v = value.clone();
            (SharedString::from(value), text, Rc::from(view.act(move |s, cx| s.set_config(vec![(key, v.clone())], cx))) as ui::Handler)
        })
        .collect();
    labelled(label.clone(), ui::segmented(key, opts, &current, label, cx).into_any_element(), cx).into_any_element()
}

/// A yes/no setting.
fn switch(view: &View, key: &'static str, on: bool, detail: bool, cx: &App) -> AnyElement {
    let name = key.replace(['.', '_'], "-");
    let act = view.act(move |s, cx| s.set_config(vec![(key, (!on).to_string())], cx));
    ui::toggle(
        SharedString::from(format!("cfg-{key}")),
        on,
        t(cx, &format!("desk-cfg-{name}")),
        detail.then(|| t(cx, &format!("desk-cfg-{name}-detail"))),
        Rc::from(act),
        cx,
    )
    .into_any_element()
}

/// A list setting (paths or patterns): its entries with a remove button, and a field to add one.
pub fn list_editor(
    view: &View,
    key: &'static str,
    title: SharedString,
    items: Vec<String>,
    input: Option<&Entity<TextField>>,
    cx: &App,
) -> AnyElement {
    let t_ = theme(cx).clone();
    let paths = matches!(key, "automation.approved_paths" | "automation.skip" | "scan.protected" | "scan.roots");
    let mut list = div().flex().flex_col().gap(rems(0.3)).child(div().font_weight(FontWeight::SEMIBOLD).child(title.clone()));
    if items.is_empty() {
        list = list.child(ui::small(t(cx, "desk-list-empty"), cx));
    }
    for (i, item) in items.iter().enumerate() {
        let value = item.clone();
        let remove = view.act(move |s, cx| s.edit_list(key, value.clone(), false, cx));
        let shown = if paths { view.show_path(std::path::Path::new(item)) } else { item.clone() };
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.5))
                .px(rems(0.6))
                .py(rems(0.25))
                .rounded(px(7.))
                .bg(t_.surface_alt)
                .child(div().flex_1().min_w(px(0.)).truncate().child(shown.clone()))
                .child(
                    button(SharedString::from(format!("remove-{key}-{i}")), t(cx, "desk-remove"))
                        .ghost()
                        .icon("close")
                        .description(f(cx, "desk-remove-item", &[("item", shown.as_str().into())]))
                        .on_click(remove),
                ),
        );
    }
    let Some(input) = input else { return list.into_any_element() };
    let field = input.clone();
    let add = view.act_with_app(move |state, cx| {
        let value = field.read(cx).content.trim().to_string();
        if value.is_empty() {
            return;
        }
        field.update(cx, |f, cx| f.clear(cx));
        state.update(cx, |s, cx| s.edit_list(key, value, true, cx));
    });
    let mut adder = div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap(rems(0.5))
        .child(div().w(rems(22.)).child(input.clone()))
        .child(button(SharedString::from(format!("add-{key}")), t(cx, "desk-add")).icon("plus").on_click(add));
    if paths {
        let browse = view.act_with_app(move |state, cx| {
            let picked = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
            let state = state.clone();
            cx.spawn(async move |cx| {
                if let Ok(Ok(Some(paths))) = picked.await
                    && let Some(path) = paths.into_iter().next()
                {
                    cx.update(|cx| state.update(cx, |s, cx| s.edit_list(key, path.display().to_string(), true, cx)));
                }
            })
            .detach();
        });
        adder = adder.child(button(SharedString::from(format!("browse-{key}")), t(cx, "desk-browse")).icon("folder-plus").on_click(browse));
    }
    list.child(adder).into_any_element()
}

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(_) = view.data() else { return div().into_any_element() };
    let t_ = theme(cx).clone();
    let current = view.ui.settings_section;
    let nav = div()
        .id("settings-nav")
        .role(Role::TabList)
        .aria_label(t(cx, "desk-nav-settings"))
        .flex()
        .flex_col()
        .gap(px(2.))
        .w(rems(13.))
        .flex_none()
        .children(SECTIONS.iter().map(|&key| {
            let on = key == current;
            let label = t(cx, &format!("desk-settings-{key}"));
            let go = view.local(move |r, _| r.ui.settings_section = key);
            div()
                .id(SharedString::from(format!("settings-{key}")))
                .role(Role::Tab)
                .aria_label(label.clone())
                .aria_selected(on)
                .focusable()
                .tab_stop(true)
                .px(rems(0.65))
                .py(rems(0.4))
                .rounded(px(7.))
                .border_2()
                .border_color(gpui::transparent_black())
                .cursor_pointer()
                .focus_visible(|s| s.border_color(t_.focus))
                .when(on, |el| el.bg(t_.surface).font_weight(FontWeight::SEMIBOLD).text_color(t_.text))
                .when(!on, |el| el.text_color(t_.text_muted).hover(|s| s.bg(t_.hover)))
                .flex()
                .items_center()
                .gap(rems(0.55))
                .child(ui::icon(section_icon(key), 1.0, if on { t_.accent_text } else { t_.text_muted }))
                .child(div().flex_1().truncate().child(label))
                .on_click(move |e, w, cx| go(e, w, cx))
        }));
    let body = ui::card(cx)
        .id("settings-body")
        .role(Role::TabPanel)
        .aria_label(t(cx, &format!("desk-settings-{current}")))
        .flex_1()
        .min_w(rems(24.))
        .child(ui::heading(t(cx, &format!("desk-settings-{current}")), 2, cx))
        .children(section(view, current, cx));
    div()
        .flex()
        .flex_col()
        .child(header(t(cx, "desk-nav-settings"), Some(t(cx, "desk-settings-subtitle")), vec![], cx))
        .child(div().flex().items_start().gap(rems(1.2)).child(nav).child(body))
        .into_any_element()
}

/// The interface languages, applied at once and saved.
pub fn language_list(view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let configured = view.data().map_or_else(|| "auto".to_string(), |d| d.config.general.language.clone());
    let mut options: Vec<(String, SharedString)> = vec![("auto".into(), t(cx, "desk-language-auto"))];
    options.extend(slimmy_i18n::LANGUAGES.iter().map(|l| (l.tag.to_string(), SharedString::from(l.name))));
    let mut list = div().id("languages").role(Role::RadioGroup).aria_label(t(cx, "desk-settings-language")).flex().flex_col().gap(px(2.));
    for (tag, name) in options {
        let on = tag == configured;
        let root = view.root.clone();
        let state = view.state.clone();
        let value = tag.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("lang-{tag}")))
                .role(Role::RadioButton)
                .aria_label(name.clone())
                .aria_toggled(crate::app::toggled(on))
                .focusable()
                .tab_stop(true)
                .flex()
                .items_center()
                .gap(rems(0.6))
                .px(rems(0.6))
                .py(rems(0.4))
                .rounded(px(7.))
                .border_2()
                .border_color(gpui::transparent_black())
                .cursor_pointer()
                .focus_visible(|s| s.border_color(t_.focus))
                .hover(|s| s.bg(t_.hover))
                .when(on, |el| el.bg(t_.surface_alt).font_weight(FontWeight::SEMIBOLD))
                .child(ui::icon(if on { "check" } else { "circle" }, 0.95, if on { t_.accent_text } else { t_.text_faint }))
                .child(name)
                .on_click(move |_, _, cx| {
                    let resolved = slimmy_i18n::resolve(&value);
                    root.update(cx, |r, cx| r.set_language(resolved, cx));
                    let v = value.clone();
                    state.update(cx, |s, cx| s.set_config(vec![("general.language", v)], cx));
                }),
        );
    }
    list.into_any_element()
}

fn hours(i18n: &slimmy_i18n::I18n, h: u64) -> SharedString {
    i18n.duration(std::time::Duration::from_secs(h * 3600)).into()
}

fn section(view: &View, key: &str, cx: &App) -> Vec<AnyElement> {
    let data = view.data().expect("data");
    let c = &data.config;
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let busy = view.s.busy();
    let gib = |g: u64| g * 1024 * 1024 * 1024;
    let mut out: Vec<AnyElement> = Vec::new();
    match key {
        "general" => {
            out.push(ui::muted(t(cx, "desk-settings-general-detail"), cx).into_any_element());
            let service = data.service;
            let (label, args): (&str, &'static [&'static str]) = match service {
                "not-installed" => ("desk-service-install", &["daemon", "install"]),
                _ => ("desk-service-uninstall", &["daemon", "uninstall"]),
            };
            out.push(ui::field(t(cx, "desk-service"), t(cx, &format!("service-{service}")), cx).into_any_element());
            if service != "unavailable" {
                let act = view.act(move |s, cx| s.daemon_command(args, cx));
                out.push(div().child(button("service", t(cx, label)).icon("settings").disabled(busy).on_click(act)).into_any_element());
            }
            let onboarding = view.local(|r, _| r.onboarding = Some(crate::onboarding::Onboarding::default()));
            out.push(div().child(button("onboarding", t(cx, "desk-show-onboarding")).ghost().icon("play").on_click(onboarding)).into_any_element());
        }
        "automation" => {
            out.push(ui::muted(t(cx, "desk-settings-automation-detail"), cx).into_any_element());
            out.push(switch(view, "automation.enabled", c.automation.enabled, true, cx));
            out.push(switch(view, "automation.compress", c.automation.compress, false, cx));
            out.push(switch(view, "automation.dedup", c.automation.dedup, false, cx));
            out.push(switch(view, "automation.adopt_cold", c.automation.adopt_cold, true, cx));
            out.push(choice(
                view,
                "automation.scan_interval_minutes",
                c.automation.scan_interval_minutes.to_string(),
                [60u64, 180, 360, 720, 1440].iter().map(|&m| (m.to_string(), hours(&i18n, m / 60))).collect(),
                cx,
            ));
            out.push(choice(
                view,
                "automation.disk_pressure_percent",
                c.automation.disk_pressure_percent.to_string(),
                [5u8, 10, 15, 20].iter().map(|&p| (p.to_string(), i18n.percent(p as f64).into())).collect(),
                cx,
            ));
            out.push(switch(view, "automation.act_on_disk_pressure", c.automation.act_on_disk_pressure, true, cx));
            out.push(switch(view, "automation.compact", c.automation.compact, true, cx));
            out.push(choice(
                view,
                "automation.managed_quota_bytes",
                c.automation.managed_quota_bytes.to_string(),
                [0u64, 10, 50, 100, 500]
                    .iter()
                    .map(|&g| (gib(g).to_string(), if g == 0 { t(cx, "desk-unlimited") } else { i18n.bytes(gib(g)).into() }))
                    .collect(),
                cx,
            ));
            out.push(list_editor(
                view,
                "automation.approved_paths",
                t(cx, "projects-approved"),
                c.automation.approved_paths.iter().map(|p| p.display().to_string()).collect(),
                Some(view.path_input),
                cx,
            ));
            if !c.automation.skip.is_empty() {
                let skipped = c.automation.skip.iter().map(|p| p.display().to_string()).collect();
                out.push(list_editor(view, "automation.skip", t(cx, "desk-left-alone"), skipped, None, cx));
            }
        }
        "locations" => {
            out.push(ui::muted(t(cx, "desk-settings-locations-detail"), cx).into_any_element());
            out.push(list_editor(
                view,
                "scan.roots",
                t(cx, "desk-scan-roots"),
                c.scan.roots.iter().map(|p| p.display().to_string()).collect(),
                Some(view.path_input),
                cx,
            ));
            out.push(switch(view, "scan.estimate_compression", c.scan.estimate_compression, true, cx));
            out.push(choice(
                view,
                "scan.hot_window_secs",
                c.scan.hot_window_secs.to_string(),
                [1u64, 2, 6, 24].iter().map(|&h| ((h * 3600).to_string(), hours(&i18n, h))).collect(),
                cx,
            ));
            out.push(choice(
                view,
                "scan.cold_after_secs",
                c.scan.cold_after_secs.to_string(),
                [7u64, 14, 30, 90].iter().map(|&d| ((d * 86400).to_string(), hours(&i18n, d * 24))).collect(),
                cx,
            ));
        }
        "exclusions" => {
            out.push(ui::muted(t(cx, "desk-settings-exclusions-detail"), cx).into_any_element());
            out.push(list_editor(
                view,
                "scan.protected",
                t(cx, "projects-excluded"),
                c.scan.protected.iter().map(|p| p.display().to_string()).collect(),
                Some(view.path_input),
                cx,
            ));
            out.push(list_editor(view, "scan.exclude", t(cx, "desk-exclude-patterns"), c.scan.exclude.clone(), Some(view.pattern_input), cx));
        }
        "backends" => {
            out.push(ui::muted(t(cx, "desk-settings-backends-detail"), cx).into_any_element());
            out.push(switch(view, "compression.experimental_backends", c.compression.experimental_backends, true, cx));
            if c.compression.experimental_backends {
                out.push(ui::notice(t_.warning, "alert", t(cx, "desk-experimental-warning"), None, cx).into_any_element());
            }
            out.push(
                div().child(button("to-storage", t(cx, "desk-see-storage")).icon("storage").on_click(view.go(Screen::Storage))).into_any_element(),
            );
        }
        "compression" => {
            out.push(ui::muted(t(cx, "desk-settings-compression-detail"), cx).into_any_element());
            out.push(choice(
                view,
                "compression.codec",
                c.compression.codec.clone(),
                ["zstd", "lz4", "none"].iter().map(|v| (v.to_string(), t(cx, &format!("desk-codec-{v}")))).collect(),
                cx,
            ));
            out.push(choice(
                view,
                "compression.migration",
                c.compression.migration.clone(),
                ["auto", "copy", "in-place"].iter().map(|v| (v.to_string(), t(cx, &format!("desk-migration-choice-{v}")))).collect(),
                cx,
            ));
            out.push(ui::small(t(cx, "desk-cfg-compression-migration-detail"), cx).into_any_element());
            for (k, v) in [
                ("compression.level_hot", c.compression.level_hot),
                ("compression.level_warm", c.compression.level_warm),
                ("compression.level_cold", c.compression.level_cold),
            ] {
                out.push(choice(
                    view,
                    k,
                    v.to_string(),
                    [1, 3, 6, 9, 12, 15, 19].iter().map(|l: &i32| (l.to_string(), SharedString::from(l.to_string()))).collect(),
                    cx,
                ));
            }
            out.push(choice(
                view,
                "compression.min_gain_percent",
                c.compression.min_gain_percent.to_string(),
                [0u8, 5, 10, 20].iter().map(|&p| (p.to_string(), i18n.percent(p as f64).into())).collect(),
                cx,
            ));
            if c.appearance.show_technical_details {
                out.push(choice(
                    view,
                    "compression.block_size_kib",
                    c.compression.block_size_kib.to_string(),
                    [64u32, 128, 256].iter().map(|&k| (k.to_string(), i18n.bytes(k as u64 * 1024).into())).collect(),
                    cx,
                ));
                out.push(choice(
                    view,
                    "compression.cache_mib",
                    c.compression.cache_mib.to_string(),
                    [32u32, 64, 128, 256].iter().map(|&m| (m.to_string(), i18n.bytes(m as u64 * 1024 * 1024).into())).collect(),
                    cx,
                ));
            }
        }
        "dedup" => {
            out.push(ui::muted(t(cx, "dedup-explanation"), cx).into_any_element());
            out.push(switch(view, "dedup.enabled", c.dedup.enabled, false, cx));
            out.push(choice(
                view,
                "dedup.min_file_size",
                c.dedup.min_file_size.to_string(),
                [4u64 * 1024, 64 * 1024, 1024 * 1024].iter().map(|&b| (b.to_string(), i18n.bytes(b).into())).collect(),
                cx,
            ));
            out.push(
                ui::field(t(cx, "dedup-title"), i18n.get("dedup-saved", &[("size", i18n.bytes(data.totals.saved_dedup).as_str().into())]), cx)
                    .into_any_element(),
            );
        }
        "docker" => {
            out.push(switch(view, "docker.enabled", c.docker.enabled, true, cx));
            let go = view.act(|s, cx| {
                s.screen = Screen::Docker;
                cx.notify();
            });
            let tab = view.local(|r, _| r.ui.docker_tab = "policies");
            out.push(
                div()
                    .child(button("docker-policies", t(cx, "desk-docker-tab-policies")).icon("docker").on_click(move |e, w, cx| {
                        tab(e, w, cx);
                        go(e, w, cx);
                    }))
                    .into_any_element(),
            );
        }
        "performance" => {
            out.push(ui::muted(t(cx, "desk-settings-performance-detail"), cx).into_any_element());
            out.push(choice(
                view,
                "performance.workers",
                c.performance.workers.to_string(),
                [0u32, 1, 2, 4, 8].iter().map(|&w| (w.to_string(), if w == 0 { t(cx, "desk-auto") } else { w.to_string().into() })).collect(),
                cx,
            ));
            out.push(choice(
                view,
                "performance.pause_above_load_percent",
                c.performance.pause_above_load_percent.to_string(),
                [50u32, 70, 90, 100]
                    .iter()
                    .map(|&p| (p.to_string(), if p == 100 { t(cx, "desk-never") } else { i18n.percent(p as f64).into() }))
                    .collect(),
                cx,
            ));
            out.push(switch(view, "performance.pause_on_battery", c.performance.pause_on_battery, false, cx));
            out.push(choice(
                view,
                "performance.min_available_memory_mib",
                c.performance.min_available_memory_mib.to_string(),
                [256u64, 512, 1024, 2048].iter().map(|&m| (m.to_string(), i18n.bytes(m * 1024 * 1024).into())).collect(),
                cx,
            ));
        }
        "notifications" => {
            out.push(switch(view, "notifications.enabled", c.notifications.enabled, false, cx));
            if c.notifications.enabled {
                out.push(switch(view, "notifications.on_completion", c.notifications.on_completion, false, cx));
                out.push(switch(view, "notifications.on_error", c.notifications.on_error, false, cx));
                out.push(switch(view, "notifications.on_disk_pressure", c.notifications.on_disk_pressure, false, cx));
                out.push(switch(view, "notifications.on_disk_wear", c.notifications.on_disk_wear, false, cx));
                out.push(switch(view, "notifications.on_cycle_start", c.notifications.on_cycle_start, false, cx));
            }
        }
        "appearance" => {
            out.push(choice(
                view,
                "appearance.theme",
                c.appearance.theme.clone(),
                ["auto", "light", "dark"].iter().map(|v| (v.to_string(), t(cx, &format!("desk-theme-{v}")))).collect(),
                cx,
            ));
            out.push(choice(
                view,
                "appearance.text_scale",
                format!("{}", c.appearance.text_scale),
                [0.9f32, 1.0, 1.15, 1.3, 1.5].iter().map(|&s| (format!("{s}"), i18n.percent(s as f64 * 100.0).into())).collect(),
                cx,
            ));
            let on = c.appearance.reduce_motion;
            let motion = view.act(move |s, cx| {
                cx.set_reduce_motion(!on);
                s.set_config(vec![("appearance.reduce_motion", (!on).to_string())], cx);
            });
            out.push(
                ui::toggle(
                    "cfg-reduce-motion",
                    on,
                    t(cx, "desk-cfg-appearance-reduce-motion"),
                    Some(t(cx, "desk-cfg-appearance-reduce-motion-detail")),
                    Rc::from(motion),
                    cx,
                )
                .into_any_element(),
            );
            out.push(switch(view, "appearance.keep_running", c.appearance.keep_running, true, cx));
            out.push(switch(view, "appearance.tray_icon", c.appearance.tray_icon, true, cx));
            if c.appearance.tray_icon && !crate::tray::shown(cx) {
                out.push(
                    ui::notice(t_.info, "info", t(cx, "desk-tray-unavailable"), Some(t(cx, "desk-tray-unavailable-detail")), cx).into_any_element(),
                );
            }
            out.push(switch(view, "appearance.show_technical_details", c.appearance.show_technical_details, true, cx));
        }
        "language" => {
            out.push(ui::muted(t(cx, "desk-settings-language-detail"), cx).into_any_element());
            out.push(language_list(view, cx));
        }
        "privacy" => {
            out.push(ui::notice(t_.success, "shield", t(cx, "desk-privacy-title"), Some(t(cx, "desk-privacy-detail")), cx).into_any_element());
            let export = view.act(|s, cx| s.export_history(cx));
            let clear = view.confirm(t(cx, "desk-clear-history"), t(cx, "history-clear-confirm"), t(cx, "desk-clear-history"), true, {
                let state = view.state.clone();
                move |cx| state.update(cx, |s, cx| s.clear_history(cx))
            });
            out.push(
                div()
                    .flex()
                    .gap(rems(0.5))
                    .child(button("privacy-export", t(cx, "desk-export-csv")).icon("copy").on_click(export))
                    .child(button("privacy-clear", t(cx, "desk-clear-history")).danger().icon("trash").on_click(clear))
                    .into_any_element(),
            );
        }
        "updates" => out.extend(updates(view, cx)),
        "advanced" => {
            out.push(ui::muted(t(cx, "desk-settings-advanced-detail"), cx).into_any_element());
            out.push(switch(view, "appearance.show_technical_details", c.appearance.show_technical_details, true, cx));
            out.push(ui::field(t(cx, "desk-config-file"), data.show(&data.layout.config_file), cx).into_any_element());
            out.push(ui::field(t(cx, "desk-rules-dir"), data.show(&data.layout.rules_dir), cx).into_any_element());
            out.push(ui::field(t(cx, "desk-data-dir"), data.show(&data.layout.data_dir), cx).into_any_element());
            let config = data.layout.config_file.clone();
            let rules = data.layout.rules_dir.clone();
            out.push(
                div()
                    .flex()
                    .gap(rems(0.5))
                    .child(button("open-config", t(cx, "desk-open-config")).icon("external").on_click(move |_, _, cx| cx.reveal_path(&config)))
                    .child(button("open-rules", t(cx, "desk-open-rules")).icon("external").ghost().on_click(move |_, _, cx| cx.reveal_path(&rules)))
                    .into_any_element(),
            );
            out.push(ui::small(t(cx, "desk-cli-hint"), cx).into_any_element());
        }
        "recovery" => {
            out.push(ui::muted(t(cx, "desk-settings-recovery-detail"), cx).into_any_element());
            let repair = view.act(|s, cx| s.review_repair(cx));
            let verify = view.confirm(t(cx, "desk-verify"), t(cx, "verify-offline-note"), t(cx, "desk-verify"), false, {
                let state = view.state.clone();
                move |cx| state.update(cx, |s, cx| s.verify(cx))
            });
            let restore_all = view.confirm(t(cx, "desk-restore-all"), t(cx, "desk-restore-all-body"), t(cx, "desk-restore-all"), true, {
                let state = view.state.clone();
                move |cx| state.update(cx, |s, cx| s.restore_all(cx))
            });
            let empty = data.managed.is_empty();
            out.push(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(rems(0.5))
                    .child(
                        button("rec-repair", t(cx, "desk-repair"))
                            .icon("lifebuoy")
                            .disabled(busy)
                            .description(t(cx, "desk-repair-detail"))
                            .on_click(repair),
                    )
                    .child(button("rec-verify", t(cx, "desk-verify")).icon("shield").disabled(busy || empty).on_click(verify))
                    .child(button("rec-restore", t(cx, "desk-restore-all")).danger().icon("undo").disabled(busy || empty).on_click(restore_all))
                    .into_any_element(),
            );
            out.push(ui::notice(t_.info, "lifebuoy", t(cx, "desk-rescue-title"), Some(t(cx, "desk-rescue-detail")), cx).into_any_element());
        }
        _ => {}
    }
    out
}

/// The installed version, the last check and what can be done about a new version.
fn updates(view: &View, cx: &App) -> Vec<AnyElement> {
    let data = view.data().expect("data");
    let c = &data.config;
    let u = &view.s.update;
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let mut out: Vec<AnyElement> = vec![ui::muted(t(cx, "desk-settings-updates-detail"), cx).into_any_element()];
    out.push(ui::field(t(cx, "desk-update-installed-version"), slimmy_update::current(), cx).into_any_element());
    out.push(switch(view, "updates.check_automatically", c.updates.check_automatically, true, cx));
    out.push(choice(
        view,
        "updates.channel",
        c.updates.channel.clone(),
        ["auto", "stable", "pre-release"].iter().map(|&k| (k.to_string(), t(cx, &format!("desk-update-channel-{k}")))).collect(),
        cx,
    ));

    let check_now = view.act(|s, cx| s.check_updates(true, cx));
    let label = if u.checking { t(cx, "desk-update-checking") } else { t(cx, "desk-update-check") };
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(rems(0.75))
        .child(button("update-check", label).icon("refresh").disabled(u.checking || u.installing).on_click(check_now));
    if let Some(check) = &u.check {
        row = row.child(ui::small(f(cx, "desk-update-last-checked", &[("date", i18n.date_time(check.checked_at).as_str().into())]), cx));
    }
    out.push(row.into_any_element());

    if let Some(error) = &u.error {
        out.push(ui::notice(t_.danger, "alert", error.clone(), None, cx).into_any_element());
    }
    if let Some(version) = &u.installed {
        out.push(ui::notice(t_.success, "check", f(cx, "desk-update-restart", &[("version", version.as_str().into())]), None, cx).into_any_element());
        return out;
    }
    let Some(check) = &u.check else { return out };
    let Some(release) = check.latest.as_ref().filter(|_| check.update_available) else {
        let text = match &check.latest {
            Some(_) => f(cx, "update-up-to-date", &[("version", check.current.as_str().into())]),
            None => t(cx, "update-none-published"),
        };
        out.push(ui::notice(t_.success, "check", text, None, cx).into_any_element());
        return out;
    };

    let title = f(cx, "update-available", &[("version", release.version.as_str().into()), ("current", check.current.as_str().into())]);
    let installation = &u.installation;
    let how_to = installation.how_to(release);
    let detail: Option<SharedString> = if installation.updates_itself() {
        None
    } else {
        let key = match installation {
            slimmy_update::Installation::Debian { .. } | slimmy_update::Installation::Rpm { .. } => "update-how-package",
            slimmy_update::Installation::Other => "update-how-source",
            _ => "update-how-page",
        };
        Some(format!("{} {how_to}", t(cx, key)).into())
    };
    out.push(ui::notice(t_.info, "bell", title, detail, cx).into_any_element());

    let mut actions = div().flex().flex_wrap().gap(rems(0.5));
    if installation.updates_itself() {
        let label = if u.installing {
            f(cx, "desk-update-installing", &[("version", release.version.as_str().into())])
        } else {
            f(cx, "desk-update-install", &[("version", release.version.as_str().into())])
        };
        let install = view.act(|s, cx| s.install_update(cx));
        actions = actions.child(button("update-install", label).icon("bolt").disabled(u.installing || view.s.busy()).on_click(install));
    }
    let page = release.url.clone();
    let open = view.act_with_app(move |_, cx| cx.open_url(&page));
    actions = actions.child(button("update-page", t(cx, "desk-update-open-page")).ghost().icon("external").on_click(open));
    if matches!(installation, slimmy_update::Installation::Debian { .. } | slimmy_update::Installation::Rpm { .. }) {
        let command = how_to.clone();
        let copy = view.act_with_app(move |state, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(command.clone()));
            let copied = t(cx, "desk-update-copied");
            state.update(cx, |s, cx| s.toast(crate::toast::Toast::new("quick-copy", crate::toast::Level::Success, "copy", copied), cx));
        });
        actions = actions.child(button("update-copy", t(cx, "desk-update-copy-command")).ghost().icon("copy").on_click(copy));
    }
    out.push(actions.into_any_element());
    out
}
