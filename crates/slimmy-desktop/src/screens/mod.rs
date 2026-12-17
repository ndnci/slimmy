//! The six screens, and the pieces they share.

mod activity;
mod dashboard;
mod docker;
mod projects;
mod repair;
pub mod review;
pub mod settings;
mod storage;

use crate::app::View;
use crate::state::{Screen, t};
use crate::ui::{self, theme};
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px, rems};

pub use settings::language_list as settings_language_list;

pub fn render(view: &View, cx: &App) -> AnyElement {
    if view.data().is_none() {
        return match &view.s.load_error {
            Some(e) => ui::state_view("alert", t(cx, "desk-load-failed"), crate::app::error_text(e, cx), None, cx).into_any_element(),
            None => ui::state_view("clock", t(cx, "desk-loading"), t(cx, "desk-loading-detail"), None, cx).into_any_element(),
        };
    }
    match view.s.screen {
        Screen::Dashboard => dashboard::render(view, cx),
        Screen::Projects => projects::render(view, cx),
        Screen::Docker => docker::render(view, cx),
        Screen::Storage => storage::render(view, cx),
        Screen::Activity => activity::render(view, cx),
        Screen::Settings => settings::render(view, cx),
    }
}

/// A screen's title, its one-line purpose, and its main actions on the right.
pub fn header(title: impl Into<SharedString>, subtitle: Option<SharedString>, actions: Vec<AnyElement>, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(rems(1.))
        .mb(rems(1.4))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.3))
                .min_w(rems(16.))
                .child(ui::heading(title, 1, cx))
                .when_some(subtitle, |el, s| el.child(ui::muted(s, cx))),
        )
        .child(div().flex().flex_wrap().gap(rems(0.5)).children(actions))
}

/// A responsive grid of cards or stats: as many columns as fit.
pub fn grid() -> gpui::Div {
    div().flex().flex_wrap().gap(rems(0.9))
}

/// A card in a grid, at least `min` rems wide, growing with the space.
pub fn cell(min: f32, cx: &App) -> gpui::Div {
    ui::card(cx).flex_1().min_w(rems(min))
}

/// A thin card holding a table.
pub fn table(cx: &App) -> gpui::Div {
    let t_ = theme(cx);
    div().flex().flex_col().rounded(px(10.)).border_1().border_color(t_.border).bg(t_.surface).overflow_hidden()
}

/// A row of tab-like choices inside a screen.
pub fn tabs(
    id: &str,
    options: Vec<(SharedString, SharedString, crate::ui::Handler)>,
    selected: &str,
    label: SharedString,
    cx: &App,
) -> impl IntoElement {
    div().mb(rems(1.)).child(ui::segmented(id, options, selected, label, cx))
}
