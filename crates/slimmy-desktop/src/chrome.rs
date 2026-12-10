//! The window's title bar and resize borders, drawn by the application where the system leaves
//! that to it: Wayland compositors without server-side decorations, GNOME among them. Elsewhere
//! the system draws them and nothing here is shown.

use crate::state::t;
use crate::ui::{icon, size, theme};
use gpui::{
    AnyElement, App, CursorStyle, Decorations, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, ResizeEdge, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px, rems,
};
use std::cell::Cell;
use std::rc::Rc;

/// Width of the band along each edge that resizes the window.
const EDGE: f32 = 5.0;
/// Side of the corner squares, which resize in both directions.
const CORNER: f32 = 12.0;

/// True when the application has to draw the title bar and the resize borders itself.
pub fn client_side(window: &Window) -> bool {
    matches!(window.window_decorations(), Decorations::Client { .. })
}

/// The title bar: a drag area with the title, and minimize, maximize and close. A double click
/// maximizes, a right click opens the system's window menu. `armed` remembers a press on the
/// drag area until the pointer moves, which then hands the move over to the compositor.
pub fn title_bar(title: SharedString, armed: Rc<Cell<bool>>, window: &Window, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let controls = window.window_controls();
    let maximized = window.is_maximized();
    let control = |id: &'static str, glyph: &'static str, label: SharedString, close: bool, act: fn(&mut Window)| {
        let hover = if close { t_.danger.bg } else { t_.hover };
        let tint = if close { t_.danger.fg } else { t_.text };
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(rems(1.7))
            .rounded(px(999.))
            .cursor_pointer()
            .text_color(t_.text_muted)
            .hover(move |s| s.bg(hover).text_color(tint))
            .child(icon(glyph, 0.85, t_.text_muted))
            // A press on a button is not the start of a move.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, _| act(window))
    };
    let (down, moved, up) = (armed.clone(), armed.clone(), armed);
    div()
        .id("title-bar")
        .flex()
        .flex_none()
        .items_center()
        .h(rems(2.3))
        .px(rems(0.5))
        .bg(t_.surface_alt)
        .border_b_1()
        .border_color(t_.border)
        .on_mouse_down(MouseButton::Left, move |e, window, _| {
            if e.click_count >= 2 {
                down.set(false);
                window.zoom_window();
            } else {
                down.set(true);
            }
        })
        .on_mouse_move(move |_, window, _| {
            if moved.replace(false) {
                window.start_window_move();
            }
        })
        .on_mouse_up(MouseButton::Left, move |_, _, _| up.set(false))
        .on_mouse_down(MouseButton::Right, |e, window, _| window.show_window_menu(e.position))
        // The title, centred on the bar, between two columns of the same width.
        .child(div().flex_1())
        .child(div().text_size(rems(size::SMALL)).font_weight(FontWeight::SEMIBOLD).text_color(t_.text_muted).child(title))
        .child(
            div()
                .flex_1()
                .flex()
                .justify_end()
                .gap(rems(0.35))
                .when(controls.minimize, |el| {
                    el.child(control("window-minimize", "minus", t(cx, "desk-window-minimize"), false, |w| w.minimize_window()))
                })
                .when(controls.maximize, |el| {
                    el.child(control(
                        "window-maximize",
                        if maximized { "squares" } else { "square" },
                        t(cx, if maximized { "desk-window-restore" } else { "desk-window-maximize" }),
                        false,
                        |w| w.zoom_window(),
                    ))
                })
                .child(control("window-close", "close", t(cx, "desk-window-close"), true, |w| w.remove_window())),
        )
        .into_any_element()
}

/// Invisible bands along the edges and corners that resize the window, unless it fills the
/// screen or is tiled against an edge.
pub fn resize_borders(window: &Window) -> Vec<AnyElement> {
    let Decorations::Client { tiling } = window.window_decorations() else { return Vec::new() };
    if window.is_maximized() || window.is_fullscreen() {
        return Vec::new();
    }
    let band = |id: &'static str, edge: ResizeEdge, cursor: CursorStyle| {
        div().id(id).absolute().occlude().cursor(cursor).on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.start_window_resize(edge);
        })
    };
    let (e, c) = (px(EDGE), px(CORNER));
    let mut out = Vec::new();
    if !tiling.top {
        out.push(band("resize-top", ResizeEdge::Top, CursorStyle::ResizeUpDown).top_0().left(c).right(c).h(e).into_any_element());
    }
    if !tiling.bottom {
        out.push(band("resize-bottom", ResizeEdge::Bottom, CursorStyle::ResizeUpDown).bottom_0().left(c).right(c).h(e).into_any_element());
    }
    if !tiling.left {
        out.push(band("resize-left", ResizeEdge::Left, CursorStyle::ResizeLeftRight).left_0().top(c).bottom(c).w(e).into_any_element());
    }
    if !tiling.right {
        out.push(band("resize-right", ResizeEdge::Right, CursorStyle::ResizeLeftRight).right_0().top(c).bottom(c).w(e).into_any_element());
    }
    if !(tiling.top || tiling.left) {
        out.push(band("resize-top-left", ResizeEdge::TopLeft, CursorStyle::ResizeUpLeftDownRight).top_0().left_0().size(c).into_any_element());
    }
    if !(tiling.top || tiling.right) {
        out.push(band("resize-top-right", ResizeEdge::TopRight, CursorStyle::ResizeUpRightDownLeft).top_0().right_0().size(c).into_any_element());
    }
    if !(tiling.bottom || tiling.left) {
        out.push(
            band("resize-bottom-left", ResizeEdge::BottomLeft, CursorStyle::ResizeUpRightDownLeft).bottom_0().left_0().size(c).into_any_element(),
        );
    }
    if !(tiling.bottom || tiling.right) {
        out.push(
            band("resize-bottom-right", ResizeEdge::BottomRight, CursorStyle::ResizeUpLeftDownRight).bottom_0().right_0().size(c).into_any_element(),
        );
    }
    out
}
