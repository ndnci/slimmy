//! Projects: every project the last scan found, what it holds, what Slimmy did to it, and
//! the controls to approve, protect or restore it.

use super::{header, table};
use crate::app::View;
use crate::state::{f, i18n, t};
use crate::ui::{self, button, size, theme};
use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, px, rems};
use slimmy_core::model::{Project, ScanMode};
use slimmy_engine::ManagedStatus;
use std::path::Path;
use std::rc::Rc;

const WIDTHS: [f32; 6] = [3.2, 1.6, 1.2, 1.2, 1.4, 1.3];

fn managed_under<'a>(managed: &'a [ManagedStatus], root: &Path) -> Vec<&'a ManagedStatus> {
    managed.iter().filter(|m| m.origin.path.starts_with(root)).collect()
}

pub fn render(view: &View, cx: &App) -> AnyElement {
    let Some(data) = view.data() else { return div().into_any_element() };
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let busy = view.s.busy();
    let scan_now = view.act(|s, cx| s.scan(ScanMode::Quick, Vec::new(), cx));
    let Some(scan) = data.last_scan.as_deref() else {
        return div()
            .child(header(t(cx, "desk-nav-projects"), None, vec![], cx))
            .child(ui::card(cx).child(ui::state_view(
                "projects",
                t(cx, "desk-projects-empty"),
                t(cx, "desk-first-scan-detail"),
                Some(button("scan-projects", t(cx, "desk-scan")).primary().icon("search").disabled(busy).on_click(scan_now).into_any_element()),
                cx,
            )))
            .into_any_element();
    };
    let query = view.search.read(cx).content.to_lowercase();
    let filter = view.ui.project_filter;
    let approved = &data.config.automation.approved_paths;
    let protected = &data.config.scan.protected;
    let is_protected = |p: &Project| p.protected || protected.iter().any(|x| p.root.starts_with(x));
    let mut projects: Vec<&Project> = scan
        .projects
        .iter()
        .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query) || p.root.display().to_string().to_lowercase().contains(&query))
        .filter(|p| match filter {
            "optimized" => !managed_under(&data.managed, &p.root).is_empty(),
            "savable" => p.estimate().compression + p.estimate().dedup > 0,
            "protected" => is_protected(p),
            _ => true,
        })
        .collect();
    match view.ui.project_sort {
        "savings" => projects.sort_by_key(|p| std::cmp::Reverse(p.estimate().compression + p.estimate().dedup)),
        "name" => projects.sort_by_key(|p| p.name.to_lowercase()),
        "activity" => projects.sort_by_key(|p| std::cmp::Reverse(p.last_activity.unwrap_or(0))),
        _ => projects.sort_by_key(|p| std::cmp::Reverse(p.size().physical)),
    }

    let filters: Vec<(SharedString, SharedString, ui::Handler)> = ["all", "optimized", "savable", "protected"]
        .into_iter()
        .map(|k| {
            (SharedString::from(k), t(cx, &format!("desk-filter-{k}")), Rc::from(view.local(move |r, _| r.ui.project_filter = k)) as ui::Handler)
        })
        .collect();
    let sorts: Vec<(SharedString, SharedString, ui::Handler)> = ["size", "savings", "name", "activity"]
        .into_iter()
        .map(|k| (SharedString::from(k), t(cx, &format!("desk-sort-{k}")), Rc::from(view.local(move |r, _| r.ui.project_sort = k)) as ui::Handler))
        .collect();

    let mut rows = table(cx).id("projects-table").role(Role::Table).aria_label(t(cx, "desk-nav-projects")).aria_row_count(projects.len() + 1).child(
        ui::header_row(
            ["column-project", "column-ecosystem", "column-on-disk", "column-savable", "column-state", "column-activity"]
                .iter()
                .map(|k| t(cx, k))
                .collect(),
            &WIDTHS,
            cx,
        ),
    );
    let shown = 200;
    for (index, p) in projects.iter().take(shown).enumerate() {
        let size_now = p.size();
        let est = p.estimate();
        let managed = managed_under(&data.managed, &p.root);
        let (tone, glyph, state) = if is_protected(p) {
            (t_.neutral, "lock", t(cx, "desk-state-protected"))
        } else if !managed.is_empty() {
            (t_.success, "check", t(cx, "desk-state-optimized"))
        } else if approved.iter().any(|a| p.root.starts_with(a)) {
            (t_.info, "clock", t(cx, "desk-state-approved"))
        } else {
            (t_.neutral, "dot", i18n.id("tier", p.tier.id()).into())
        };
        let ecos: Vec<String> = p
            .ecosystems
            .iter()
            .map(|e| if i18n.has(&format!("ecosystem-{}", e.id())) { i18n.id("ecosystem", e.id()) } else { e.id().to_string() })
            .collect();
        let selected = view.ui.selected_project.as_deref() == Some(p.root.as_path());
        let root = p.root.clone();
        let select = view.local(move |r, _| {
            r.ui.selected_project = if r.ui.selected_project.as_deref() == Some(root.as_path()) { None } else { Some(root.clone()) };
        });
        let name_cell = div()
            .flex()
            .flex_col()
            .min_w(px(0.))
            .child(div().font_weight(FontWeight::MEDIUM).truncate().child(p.name.clone()))
            .child(div().text_size(rems(size::SMALL)).text_color(t_.text_faint).truncate().child(data.show(&p.root)));
        let row = ui::row(
            vec![
                name_cell.into_any_element(),
                ui::cell_muted(ecos.join(", "), cx),
                ui::cell(i18n.bytes(size_now.physical), cx),
                ui::cell(if est.compression + est.dedup > 0 { format!("≈ {}", i18n.bytes(est.compression + est.dedup)) } else { "—".into() }, cx),
                ui::badge(tone, glyph, state).into_any_element(),
                ui::cell_muted(p.last_activity.map_or_else(|| "—".to_string(), |a| i18n.date(a)), cx),
            ],
            &WIDTHS,
            cx,
        );
        rows = rows.child(
            div()
                .id(SharedString::from(format!("project-{index}")))
                .role(Role::Row)
                .aria_label(SharedString::from(p.name.clone()))
                .aria_selected(selected)
                .aria_row_index(index + 2)
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .border_2()
                .border_color(gpui::transparent_black())
                .focus_visible(|s| s.border_color(t_.focus))
                .hover(|s| s.bg(t_.hover))
                .when(selected, |el| el.bg(t_.surface_alt))
                .child(row)
                .on_click(move |e, w, cx| select(e, w, cx)),
        );
        if selected {
            rows = rows.child(details(view, p, cx));
        }
    }
    if projects.len() > shown {
        rows = rows.child(div().p(rems(0.75)).child(ui::small(i18n.get("list-more", &[("count", ((projects.len() - shown) as u64).into())]), cx)));
    }
    if projects.is_empty() {
        rows = rows.child(ui::state_view("search", t(cx, "desk-no-match"), t(cx, "desk-no-match-detail"), None, cx));
    }

    div()
        .flex()
        .flex_col()
        .gap(rems(1.))
        .child(header(
            t(cx, "desk-nav-projects"),
            Some(f(
                cx,
                "desk-projects-subtitle",
                &[("count", (scan.projects.len() as u64).into()), ("time", i18n.date_time(scan.started_at).as_str().into())],
            )),
            vec![button("rescan", t(cx, "desk-scan")).icon("refresh").disabled(busy).on_click(scan_now).into_any_element()],
            cx,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap(rems(0.8))
                .child(div().w(rems(20.)).child(view.search.clone()))
                .child(ui::segmented("project-filter", filters, filter, t(cx, "desk-filter"), cx))
                .child(ui::segmented("project-sort", sorts, view.ui.project_sort, t(cx, "desk-sort"), cx)),
        )
        .child(rows)
        .into_any_element()
}

/// A project's detail: its directories, before and after, and what can be done.
fn details(view: &View, p: &Project, cx: &App) -> AnyElement {
    let data = view.data().expect("data");
    let i18n = i18n(cx);
    let t_ = theme(cx).clone();
    let technical = data.config.appearance.show_technical_details;
    let busy = view.s.busy();
    let managed = managed_under(&data.managed, &p.root);
    let approved = data.config.automation.approved_paths.iter().any(|a| p.root.starts_with(a));
    let protected = data.config.scan.protected.iter().any(|x| p.root.starts_with(x));
    let root = p.root.display().to_string();

    let before: u64 = managed.iter().map(|m| m.origin.physical_before).sum();
    let after: u64 = managed.iter().map(|m| m.disk_bytes).sum();

    let mut panel = div().flex().flex_col().gap(rems(0.8)).p(rems(1.1)).bg(t_.surface_alt).border_b_1().border_color(t_.border);
    panel = panel.child(
        div()
            .flex()
            .flex_wrap()
            .gap(rems(1.6))
            .child(ui::stat(
                t(cx, "column-on-disk"),
                i18n.bytes(p.size().physical),
                Some(f(cx, "desk-logical", &[("size", i18n.bytes(p.size().logical).as_str().into())])),
                cx,
            ))
            .when(!managed.is_empty(), |el| {
                el.child(ui::stat(
                    t(cx, "desk-before-after"),
                    format!("{} → {}", i18n.bytes(before), i18n.bytes(after)),
                    Some(f(cx, "desk-saved-measured", &[("size", i18n.bytes(before.saturating_sub(after)).as_str().into())])),
                    cx,
                ))
            })
            .child(ui::stat(
                t(cx, "column-savable"),
                format!("≈ {}", i18n.bytes(p.estimate().compression + p.estimate().dedup)),
                Some(t(cx, "desk-estimate")),
                cx,
            )),
    );

    // Its directories.
    let mut dirs = div().flex().flex_col();
    for target in &p.targets {
        let m = managed.iter().find(|m| m.origin.path == target.path);
        let state: SharedString = ui::capitalized(match m {
            Some(m) => SharedString::from(i18n.id("state", &m.state)),
            None if target.active => t(cx, "reason-active"),
            None if target.blocked.is_some() => t(cx, "reason-unmovable"),
            None => i18n.id("tier", target.tier.id()).into(),
        });
        let mut line = div()
            .flex()
            .items_center()
            .gap(rems(0.75))
            .py(rems(0.3))
            .child(div().flex_1().min_w(px(0.)).truncate().child(format!("{} · {}", data.show(&target.path), i18n.id("kind", target.kind.id()))))
            .child(ui::small(state, cx))
            .child(div().w(rems(7.)).flex_none().text_color(t_.text_muted).child(i18n.bytes(target.size.physical)));
        if let Some(m) = m {
            let path = m.origin.path.clone();
            let shown = data.show(&path);
            let restore = view.confirm(
                f(cx, "desk-restore-confirm-title", &[("path", shown.as_str().into())]),
                t(cx, "desk-restore-confirm-body"),
                t(cx, "action-restore"),
                false,
                {
                    let state = view.state.clone();
                    move |cx| state.update(cx, |s, cx| s.restore(path.clone(), cx))
                },
            );
            line = line.child(
                button(SharedString::from(format!("restore-{}", target.path.display())), t(cx, "action-restore"))
                    .icon("undo")
                    .disabled(busy)
                    .on_click(restore),
            );
        }
        dirs = dirs.child(line);
        if technical {
            let yes_no = |v: bool| i18n.t(if v { "word-yes" } else { "word-no" });
            dirs = dirs.child(ui::small(
                f(
                    cx,
                    "desk-tech-target",
                    &[
                        ("rule", target.rule.as_str().into()),
                        ("ecosystem", target.ecosystem.id().into()),
                        ("regenerable", yes_no(target.regenerable).as_str().into()),
                        ("logical", i18n.bytes(target.size.logical).as_str().into()),
                        ("shared", i18n.bytes(target.size.shared).as_str().into()),
                        ("files", target.size.files.into()),
                        ("evidence", target.evidence.as_ref().map(|e| data.show(e)).unwrap_or_else(|| "—".into()).as_str().into()),
                    ],
                ),
                cx,
            ));
        }
    }
    panel = panel.child(ui::section(t(cx, "desk-directories"), cx)).child(dirs);

    let r1 = root.clone();
    let approve = view.act(move |s, cx| s.edit_list("automation.approved_paths", r1.clone(), !approved, cx));
    let r2 = root.clone();
    let protect = view.act(move |s, cx| s.edit_list("scan.protected", r2.clone(), !protected, cx));
    let reveal_path = p.root.clone();
    // Act on this project now, rather than wait for the automatic check.
    let savable = p.targets.iter().any(|t| managed.iter().all(|m| m.origin.path != t.path) && t.estimate.compression + t.estimate.dedup > 0);
    let r3 = p.root.clone();
    let optimize = view.act(move |s, cx| s.review_project(r3.clone(), cx));
    panel = panel.child(
        div()
            .flex()
            .flex_wrap()
            .gap(rems(0.5))
            .when(savable && !protected, |el| {
                el.child(
                    button("optimize-project", t(cx, "desk-optimize-project"))
                        .primary()
                        .icon("bolt")
                        .disabled(busy)
                        .description(t(cx, "desk-optimize-project-detail"))
                        .on_click(optimize),
                )
            })
            .child(
                button("approve", t(cx, if approved { "desk-unapprove" } else { "desk-approve" }))
                    .icon("bolt")
                    .disabled(protected)
                    .description(t(cx, "desk-approve-detail"))
                    .on_click(approve),
            )
            .child(
                button("protect", t(cx, if protected { "desk-unprotect" } else { "desk-protect" }))
                    .icon("lock")
                    .description(t(cx, "desk-protect-detail"))
                    .on_click(protect),
            )
            .child(button("reveal", t(cx, "desk-reveal")).icon("external").ghost().on_click(move |_, _, cx| cx.reveal_path(&reveal_path))),
    );
    if technical {
        let yes_no = |v: bool| i18n.t(if v { "word-yes" } else { "word-no" });
        let manifests = p.manifests.iter().map(|m| data.show(m)).collect::<Vec<_>>().join(", ");
        panel = panel.child(ui::small(
            f(
                cx,
                "desk-tech-project",
                &[
                    ("git", yes_no(p.vcs.is_git).as_str().into()),
                    ("worktree", yes_no(p.vcs.is_worktree).as_str().into()),
                    ("monorepo", yes_no(p.monorepo).as_str().into()),
                    ("manifests", manifests.as_str().into()),
                ],
            ),
            cx,
        ));
    }
    panel.into_any_element()
}
