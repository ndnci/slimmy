//! Storage: disks and filesystems, what each can do, which backends are usable on each (and
//! how proven they are), and the state of every managed directory.

use super::{header, table};
use crate::app::View;
use crate::state::{f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, px, rems};
use slimmy_engine::DiskAlert;
use slimmy_platform::disk::Trim;
use slimmy_storage::backend::{Stability, describe};

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(data) = view.data() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let busy = view.s.busy();
    let technical = data.config.appearance.show_technical_details;

    // Volumes.
    let mut volumes = div().flex().flex_col().gap(rems(0.8));
    for (index, v) in data.volumes.iter().enumerate() {
        let used = v.total.saturating_sub(v.available);
        let fraction = if v.total > 0 { used as f64 / v.total as f64 } else { 0.0 };
        let mut flags: Vec<SharedString> = Vec::new();
        if v.read_only {
            flags.push(t(cx, "desk-read-only"));
        }
        if v.removable {
            flags.push(t(cx, "desk-removable"));
        }
        if v.network {
            flags.push(t(cx, "desk-network"));
        }
        let caps = &v.capabilities;
        let mut capabilities: Vec<(bool, &str)> = vec![
            (caps.native_compression, "desk-cap-compression"),
            (caps.reflink, "desk-cap-reflink"),
            (caps.fuse, "desk-cap-fuse"),
            (caps.sparse, "desk-cap-sparse"),
        ];
        if technical {
            capabilities.extend([
                (caps.dedupe_range, "desk-cap-dedupe-range"),
                (caps.hardlinks, "desk-cap-hardlinks"),
                (caps.per_directory_compression, "desk-cap-per-directory"),
            ]);
        }
        let mut backends = div().flex().flex_col().gap(rems(0.25));
        for b in describe(v) {
            let (tone, glyph) = match b.stability {
                Stability::Validated => (t_.success, "check"),
                Stability::Experimental => (t_.warning, "alert"),
                Stability::Unavailable => (t_.neutral, "minus"),
            };
            let stability = match b.stability {
                Stability::Validated => "validated",
                Stability::Experimental => "experimental",
                Stability::Unavailable => "unavailable",
            };
            backends = backends.child(
                div()
                    .flex()
                    .items_center()
                    .gap(rems(0.6))
                    .child(div().w(rems(13.)).flex_none().child(i18n.id("backend", b.backend.id())))
                    .child(ui::badge(tone, glyph, t(cx, &format!("desk-stability-{stability}"))))
                    .when_some(b.reason, |el, r| el.child(ui::small(ui::capitalized(i18n.id("desk-backend-reason", &r)), cx))),
            );
        }
        volumes =
            volumes.child(
                ui::card(cx)
                    .id(SharedString::from(format!("volume-{index}")))
                    .role(Role::Group)
                    .aria_label(SharedString::from(v.mount_point.display().to_string()))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(rems(0.6))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(rems(0.6))
                                    .child(ui::icon("storage", 1.2, t_.text_muted))
                                    .child(div().font_weight(FontWeight::SEMIBOLD).child(data.show(&v.mount_point)))
                                    .child(ui::small(format!("{} · {}", v.fs_type, v.device), cx))
                                    .children(flags.into_iter().map(|fl| ui::badge(t_.neutral, "info", fl))),
                            )
                            .child(div().text_size(rems(size::BODY)).child(f(
                                cx,
                                "desk-volume-usage",
                                &[
                                    ("used", i18n.bytes(used).as_str().into()),
                                    ("total", i18n.bytes(v.total).as_str().into()),
                                    ("free", i18n.bytes(v.available).as_str().into()),
                                ],
                            ))),
                    )
                    .child(ui::meter(fraction, if fraction > 0.9 { t_.danger.fg } else { t_.data }, cx))
                    .child(div().flex().flex_wrap().gap(rems(0.4)).children(
                        capabilities.into_iter().map(|(on, key)| {
                            if on { ui::badge(t_.success, "check", t(cx, key)) } else { ui::badge(t_.neutral, "minus", t(cx, key)) }
                        }),
                    ))
                    .child(ui::section(t(cx, "desk-backends"), cx))
                    .child(backends),
            );
    }
    if data.volumes.is_empty() {
        volumes = volumes.child(ui::state_view("storage", t(cx, "desk-no-volumes"), t(cx, "desk-no-volumes-detail"), None, cx));
    }

    // The physical disks: nothing to show where the system keeps them to itself.
    let state = &data.disks;
    let mut disks = div().flex().flex_col().gap(rems(0.8));
    for (index, status) in state.disks.iter().enumerate() {
        let d = &status.disk;
        let name = if d.model.is_empty() { d.name.clone() } else { d.model.clone() };
        let trim = match d.trim {
            Trim::Supported => "disk-trim-supported",
            Trim::Blocked => "disk-trim-blocked",
            Trim::Unsupported => "disk-trim-unsupported",
        };
        let mut lines = vec![t(cx, trim)];
        match status.wear {
            Some(wear) => {
                lines.push(f(cx, "disk-wear", &[("percent", i18n.percent(f64::from(wear.percent_used)).as_str().into())]));
                lines.extend(wear.written.map(|bytes| f(cx, "disk-lifetime-written", &[("size", i18n.bytes(bytes).as_str().into())])));
            }
            None if d.rotational => {}
            None => lines.push(t(cx, "disk-wear-unknown")),
        }
        lines.push(match status.written_per_day {
            Some(bytes) => f(cx, "disk-written-per-day", &[("size", i18n.bytes(bytes).as_str().into())]),
            None => t(cx, "disk-written-unknown"),
        });
        let alert = status.alert.map(|alert| {
            let key = format!("disk-alert-{}", alert.id());
            match alert {
                DiskAlert::Worn { percent } => f(cx, &key, &[("percent", i18n.percent(f64::from(percent)).as_str().into())]),
                DiskAlert::WearingFast { months_left } => f(cx, &key, &[("months", i18n.number(u64::from(months_left)).as_str().into())]),
                DiskAlert::UnusualWrites { per_day, usual } => {
                    f(cx, &key, &[("size", i18n.bytes(per_day).as_str().into()), ("usual", i18n.bytes(usual).as_str().into())])
                }
            }
        });
        disks = disks.child(
            ui::card(cx)
                .id(SharedString::from(format!("disk-{index}")))
                .role(Role::Group)
                .aria_label(SharedString::from(name.clone()))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(rems(0.6))
                        .child(ui::icon("storage", 1.2, t_.text_muted))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                        .child(ui::small(format!("{} · {}", d.name, i18n.bytes(d.size)), cx)),
                )
                .children(lines.into_iter().map(|line| ui::muted(line, cx)))
                .when_some(alert, |el, text| el.child(ui::notice(t_.warning, "alert", text, None, cx))),
        );
    }
    let mut about: Vec<SharedString> = Vec::new();
    about.extend(state.slimmy_per_day.map(|bytes| f(cx, "disk-slimmy-per-day", &[("size", i18n.bytes(bytes).as_str().into())])));
    about.extend(state.trim.scheduled.map(|on| t(cx, if on { "disk-schedule-on" } else { "disk-schedule-off" })));
    about.extend(state.trim.last.map(|at| f(cx, "disk-schedule-last", &[("when", i18n.date_time(at).as_str().into())])));
    let trim = view.act(|s, cx| s.trim(cx));

    // Managed directories.
    let w = [3.0, 1.3, 1.2, 1.2, 1.3];
    let mut managed = table(cx).id("managed").role(Role::Table).aria_label(t(cx, "desk-managed-title")).child(ui::header_row(
        ["column-directory", "column-backend", "desk-content", "column-on-disk", "column-state"].iter().map(|k| t(cx, k)).collect(),
        &w,
        cx,
    ));
    for m in &data.managed {
        let (tone, glyph) = match m.state.as_str() {
            "mounted" | "native" => (t_.success, "check"),
            "migrating" | "stale" | "obstructed" => (t_.danger, "alert"),
            _ => (t_.warning, "alert"),
        };
        let mut row = ui::row(
            vec![
                ui::cell(data.show(&m.origin.path), cx),
                ui::cell_muted(i18n.id("backend", m.origin.backend.id()), cx),
                // The current size; for a folder its filesystem compresses, the one it had then.
                ui::cell_muted(
                    match m.content_bytes {
                        Some(content) => i18n.bytes(content),
                        None if m.state == "native" => i18n.bytes(m.origin.logical_bytes),
                        None => "?".into(),
                    },
                    cx,
                ),
                ui::cell(i18n.bytes(m.disk_bytes), cx),
                ui::badge(tone, glyph, i18n.id("state", &m.state)).into_any_element(),
            ],
            &w,
            cx,
        );
        if technical {
            row = row.flex_wrap().child(div().w_full().child(ui::small(
                f(
                    cx,
                    "desk-tech-managed",
                    &[
                        ("location", data.show(&m.location).as_str().into()),
                        ("codec", m.origin.codec.as_str().into()),
                        ("level", m.origin.level.into()),
                        ("files", m.origin.files.into()),
                        ("created", i18n.date_time(m.origin.created_at).as_str().into()),
                    ],
                ),
                cx,
            )));
        }
        managed = managed.child(row);
    }
    if data.managed.is_empty() {
        managed = managed.child(div().p(rems(0.9)).child(ui::muted(t(cx, "managed-none"), cx)));
    }
    let any_problem = data.managed.iter().any(|m| !matches!(m.state.as_str(), "mounted" | "native"));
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

    div()
        .flex()
        .flex_col()
        .gap(rems(1.2))
        .child(header(t(cx, "desk-nav-storage"), Some(t(cx, "desk-storage-subtitle")), vec![], cx))
        .when_some(super::repair::render(view, cx), |el, repair| el.child(repair))
        .child(volumes)
        .when(!state.disks.is_empty(), |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rems(0.7))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(rems(0.6))
                            .child(ui::heading(t(cx, "desk-disks-title"), 2, cx))
                            .when(state.can_trim(), |el| {
                                el.child(
                                    button("trim", t(cx, "desk-trim-now"))
                                        .icon("bolt")
                                        .disabled(busy)
                                        .description(t(cx, "disk-trim-password"))
                                        .on_click(trim),
                                )
                            }),
                    )
                    .children(about.into_iter().map(|line| ui::muted(line, cx)))
                    .child(disks),
            )
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.7))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(rems(0.6))
                        .child(ui::heading(t(cx, "desk-managed-title"), 2, cx))
                        .child(
                            div()
                                .flex()
                                .gap(rems(0.5))
                                .child(button("repair-mounts", t(cx, "desk-repair")).icon("lifebuoy").disabled(busy || !any_problem).on_click(repair))
                                .child(
                                    button("verify", t(cx, "desk-verify"))
                                        .icon("shield")
                                        .disabled(busy || empty)
                                        .description(t(cx, "verify-offline-note"))
                                        .on_click(verify),
                                )
                                .child(
                                    button("compact", t(cx, "desk-compact"))
                                        .icon("bolt")
                                        .disabled(busy || empty)
                                        .description(t(cx, "desk-compact-detail"))
                                        .on_click(view.act(|s, cx| s.compact(cx))),
                                )
                                .child(
                                    button("restore-all", t(cx, "desk-restore-all"))
                                        .icon("undo")
                                        .danger()
                                        .disabled(busy || empty)
                                        .on_click(restore_all),
                                ),
                        ),
                )
                .when(!data.fuse && cfg!(target_os = "linux"), |el| el.child(ui::notice(t_.warning, "alert", t(cx, "desk-fuse-missing"), None, cx)))
                .child(managed),
        )
        .child(div().h(px(1.)))
        .into_any_element()
}
