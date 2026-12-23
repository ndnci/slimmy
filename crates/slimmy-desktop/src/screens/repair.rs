//! Review and resolve folders that could not be remounted.

use crate::app::View;
use crate::state::{RepairEdit, f, i18n, t};
use crate::ui::{self, button, theme};
use gpui::{AnyElement, App, IntoElement, ParentElement, PathPromptOptions, SharedString, Styled, div, prelude::*, px, rems};
use slimmy_core::paths::expand_tilde;
use slimmy_engine::{DetachedStore, suggested_relocations};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub fn render(view: &View, cx: &App) -> Option<AnyElement> {
    let rows = view.s.detached.as_ref()?;
    if rows.is_empty() {
        return None;
    }
    let busy = view.s.busy();
    let pairs = suggested_relocations(rows);
    let picked: Vec<_> = rows.iter().filter(|row| row.can_discard && view.s.repair_discard.contains(&row.path)).cloned().collect();
    let browse = view.act_with_app(|state, cx| {
        let dialog = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        let state = state.clone();
        cx.spawn(async move |cx| {
            if let Ok(Ok(Some(paths))) = dialog.await
                && let Some(path) = paths.into_iter().next()
            {
                state.update(cx, |s, cx| s.find_detached(path, cx));
            }
        })
        .detach();
    });
    let mut actions = div()
        .flex()
        .flex_wrap()
        .gap(rems(0.5))
        .child(button("repair-search-roots", t(cx, "guided-find")).icon("search").disabled(busy).on_click(browse));
    if !pairs.is_empty() {
        let preview = pairs.iter().map(|(old, new)| format!("{} → {}", view.show_path(old), view.show_path(new))).collect::<Vec<_>>().join("\n");
        actions = actions.child(button("repair-relocate-bulk", t(cx, "guided-relocate-many")).disabled(busy).on_click(relocate(
            view,
            pairs,
            preview.into(),
            true,
            cx,
        )));
    }
    if !picked.is_empty() {
        let confirm = discard(view, picked, cx);
        actions = actions.child(button("repair-discard-bulk", t(cx, "guided-discard-selected")).danger().disabled(busy).on_click(confirm));
    }
    Some(
        div()
            .id("detached-review")
            .flex()
            .flex_col()
            .gap(rems(0.75))
            .child(ui::heading(t(cx, "guided-title"), 2, cx))
            .child(actions)
            .children(rows.iter().enumerate().map(|(index, row)| render_row(view, index, row, cx)))
            .into_any_element(),
    )
}

fn render_row(view: &View, index: usize, row: &DetachedStore, cx: &App) -> AnyElement {
    let busy = view.s.busy();
    let shown = view.show_path(&row.path);
    let tr = i18n(cx);
    let state = tr.id("detached", row.state);
    let bytes = tr.bytes(row.disk_bytes);
    let mut buttons = div().flex().flex_wrap().gap(rems(0.5));
    if row.can_set_aside {
        buttons = buttons.child(button("repair-set-aside", t(cx, "guided-set-aside")).disabled(busy).on_click(set_aside(view, row, cx)));
    }
    if row.can_relocate {
        let restore = edit(view, &row.path, RepairEdit::Restore);
        buttons = buttons
            .child(button("repair-restore-elsewhere", t(cx, "guided-restore-elsewhere")).disabled(busy).on_click(restore))
            .child(button("repair-choose-path", t(cx, "guided-choose")).disabled(busy).on_click(edit(view, &row.path, RepairEdit::Relocate)));
    }
    if row.can_export {
        buttons = buttons.child(button("repair-export", t(cx, "guided-export")).disabled(busy).on_click(edit(view, &row.path, RepairEdit::Export)));
    }
    if row.can_discard {
        let confirm = discard(view, vec![row.clone()], cx);
        buttons = buttons.child(button("repair-discard-one", t(cx, "guided-discard")).danger().disabled(busy).on_click(confirm));
    }
    let mut card = div()
        .id(("detached-row", index))
        .flex()
        .flex_col()
        .gap(rems(0.5))
        .p(rems(0.75))
        .border_1()
        .border_color(theme(cx).border)
        .rounded(px(8.))
        .child(div().child(shown.clone()))
        .child(ui::muted(format!("{state} · {bytes}"), cx));
    if row.state == "occupied" {
        let args = [("path", shown.as_str().into()), ("size", bytes.as_str().into())];
        card = card.child(ui::muted(f(cx, "detached-recreated", &args), cx));
    }
    if row.unfinished {
        card = card.child(ui::muted(t(cx, "detached-unfinished"), cx));
    }
    if let Some(original) = &row.original {
        card = card.child(ui::muted(f(cx, "detached-original", &[("path", view.show_path(original).as_str().into())]), cx));
    }
    card = card.child(buttons);
    if row.can_relocate {
        for (i, candidate) in row.candidates.iter().enumerate() {
            let pair = (row.path.clone(), candidate.path.clone());
            let body = relocation_body(view, &pair.0, &pair.1, cx);
            let key = if candidate.matched_identity { "detached-identity" } else { "detached-candidate" };
            card = card.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(rems(0.5))
                    .child(ui::muted(f(cx, key, &[("path", view.show_path(&candidate.path).as_str().into())]), cx))
                    .child(button(("repair-candidate", i), t(cx, "guided-relocate")).disabled(busy).on_click(relocate(
                        view,
                        vec![pair],
                        body,
                        true,
                        cx,
                    ))),
            );
        }
    }
    for path in &row.trash {
        card = card.child(ui::muted(f(cx, "detached-trash-path", &[("path", view.show_path(path).as_str().into())]), cx));
    }
    if let Some((old, purpose)) = &view.s.repair_edit
        && old == &row.path
    {
        let value = view.repair_input.read(cx).content.trim();
        let path = expand_tilde(Path::new(value));
        let cancel = view.act(|s, cx| {
            s.repair_edit = None;
            cx.notify();
        });
        let (label, action) = match purpose {
            RepairEdit::Export => {
                let entry = row.clone();
                (t(cx, "guided-export"), view.act(move |s, cx| s.export_detached(entry.clone(), path.clone(), cx)))
            }
            RepairEdit::Restore => {
                let old = row.path.clone();
                (t(cx, "action-restore"), view.act(move |s, cx| s.restore_elsewhere(old.clone(), path.clone(), cx)))
            }
            RepairEdit::Relocate => {
                let body = relocation_body(view, &row.path, &path, cx);
                (t(cx, "guided-relocate"), relocate(view, vec![(row.path.clone(), path)], body, false, cx))
            }
        };
        card = card.child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap(rems(0.5))
                .child(div().w(rems(23.)).max_w_full().child(view.repair_input.clone()))
                .child(button("repair-confirm-path", label).primary().disabled(busy || value.is_empty()).on_click(action))
                .child(button("repair-close-edit", t(cx, "desk-cancel")).ghost().on_click(cancel)),
        );
    }
    if row.can_discard && !busy {
        let path = row.path.clone();
        let toggle = view.act(move |s, cx| {
            if !s.repair_discard.remove(&path) {
                s.repair_discard.insert(path.clone());
            }
            cx.notify();
        });
        card = card.child(ui::checkbox(
            "repair-select-discard",
            view.s.repair_discard.contains(&row.path),
            t(cx, "guided-select-discard"),
            None,
            None,
            Rc::from(toggle),
            cx,
        ));
    }
    card.into_any_element()
}

fn edit(view: &View, path: &Path, purpose: RepairEdit) -> crate::app::Click {
    let path = path.to_path_buf();
    let field = view.repair_input.clone();
    view.act_with_app(move |state, cx| {
        field.update(cx, |f, cx| f.clear(cx));
        state.update(cx, |s, cx| {
            s.repair_edit = Some((path.clone(), purpose));
            cx.notify();
        });
    })
}

fn relocation_body(view: &View, old: &Path, new: &Path, cx: &App) -> SharedString {
    f(cx, "detached-relocate-confirm", &[("from", view.show_path(old).as_str().into()), ("to", view.show_path(new).as_str().into())])
}

fn relocate(view: &View, pairs: Vec<(PathBuf, PathBuf)>, body: SharedString, suggested: bool, cx: &App) -> crate::app::Click {
    let state = view.state.clone();
    view.confirm(t(cx, "guided-relocate"), body, t(cx, "guided-relocate"), false, move |cx| {
        state.update(cx, |s, cx| s.relocate_detached(pairs.clone(), suggested, cx));
    })
}

fn set_aside(view: &View, row: &DetachedStore, cx: &App) -> crate::app::Click {
    let (state, path) = (view.state.clone(), row.path.clone());
    let body = f(cx, "guided-set-aside-confirm", &[("path", view.show_path(&path).as_str().into())]);
    view.confirm(t(cx, "guided-set-aside"), body, t(cx, "guided-set-aside"), false, move |cx| {
        state.update(cx, |s, cx| s.set_aside(path.clone(), cx));
    })
}

fn discard(view: &View, entries: Vec<DetachedStore>, cx: &App) -> crate::app::Click {
    let line = |entry: &DetachedStore| {
        let left = entry.original.as_ref().map(|original| format!(" + {}", view.show_path(original))).unwrap_or_default();
        format!("{} · {}{left}", view.show_path(&entry.path), i18n(cx).bytes(entry.disk_bytes))
    };
    let paths = entries.iter().map(line).collect::<Vec<_>>().join("\n");
    let body = f(cx, "guided-discard-preview", &[("paths", paths.as_str().into())]);
    let state = view.state.clone();
    view.confirm(t(cx, "guided-discard"), body, t(cx, "guided-discard"), true, move |cx| {
        state.update(cx, |s, cx| s.discard_detached(entries.clone(), cx));
    })
}
