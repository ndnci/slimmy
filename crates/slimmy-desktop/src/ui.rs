//! Slimmy's components, drawn with GPUI primitives only.
//!
//! Every interactive component is focusable, reachable with Tab, activated with Enter or
//! Space, has a visible focus ring for keyboard users and an accessible role and label. A
//! state is always shown with a word and an icon, never by colour alone.

use crate::theme::{Theme, Tone};
use gpui::{
    AnimationExt, AnyElement, AnyView, App, AppContext, ClickEvent, Context, Div, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    PathBuilder, Pixels, Render, Role, SharedString, Stateful, Styled, Svg, Toggled, Window, canvas, div, point, prelude::*, px, relative, rems, svg,
};
use std::rc::Rc;

pub type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub fn theme(cx: &App) -> &Theme {
    cx.global::<Theme>()
}

/// A monochrome icon from `assets/icons`, tinted with `color`.
pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg().path(SharedString::from(format!("icons/{name}.svg"))).size(rems(size)).flex_none().text_color(color)
}

/// The text shown when the pointer rests on an element.
pub struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        div()
            .max_w(rems(24.))
            .px(rems(0.6))
            .py(rems(0.35))
            .rounded(px(7.))
            .bg(t.text)
            .text_color(t.bg)
            .text_size(rems(size::SMALL))
            .line_height(relative(1.4))
            .shadow_md()
            .child(self.0.clone())
    }
}

/// A tooltip builder for `.tooltip(...)`: `text` in a small box near the pointer.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

/// A small icon that says what it means when the pointer rests on it (and to screen readers).
pub fn icon_tip(id: impl Into<ElementId>, name: &str, color: Hsla, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(id).role(Role::Image).aria_label(text.clone()).flex_none().p(rems(0.15)).child(icon(name, 0.95, color)).tooltip(tip(text))
}

/// Text sizes, in rems of the user's text scale.
pub mod size {
    pub const SMALL: f32 = 0.8;
    pub const BODY: f32 = 0.93;
    pub const LEAD: f32 = 1.07;
    pub const TITLE: f32 = 1.33;
}

pub fn heading(text: impl Into<SharedString>, level: usize, cx: &App) -> Stateful<Div> {
    let text = text.into();
    let size = match level {
        1 => size::TITLE + 0.2,
        2 => size::TITLE - 0.13,
        _ => size::LEAD,
    };
    div()
        .id(ElementId::Name(SharedString::from(format!("heading-{level}-{text}"))))
        .role(Role::Heading)
        .aria_level(level)
        .aria_label(text.clone())
        .text_size(rems(size))
        .font_weight(if level == 1 { FontWeight::BOLD } else { FontWeight::SEMIBOLD })
        .text_color(theme(cx).text)
        .child(text)
}

/// `text` with a capital first letter: identifiers' messages are written to fit inside a
/// sentence ("in use right now"), and start one where they stand alone.
pub fn capitalized(text: impl Into<SharedString>) -> SharedString {
    let text: SharedString = text.into();
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => SharedString::from(first.to_uppercase().chain(chars).collect::<String>()),
        _ => text,
    }
}

pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(rems(size::BODY)).text_color(theme(cx).text_muted).line_height(relative(1.45)).child(text.into())
}

pub fn small(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(rems(size::SMALL)).text_color(theme(cx).text_faint).child(text.into())
}

pub fn card(cx: &App) -> Div {
    let t = theme(cx);
    div().flex().flex_col().gap(rems(0.75)).p(rems(1.1)).rounded(px(10.)).bg(t.surface).border_1().border_color(t.border)
}

/// A label above a large number, and an optional line of context below.
/// The detail shows when the pointer rests on the figure, and is read with it.
pub fn stat(label: impl Into<SharedString>, value: impl Into<SharedString>, detail: Option<SharedString>, cx: &App) -> Stateful<Div> {
    let t = theme(cx);
    let label = label.into();
    let value = value.into();
    div()
        .id(SharedString::from(format!("stat-{label}")))
        .role(Role::Group)
        .aria_label(SharedString::from(format!("{label}: {value}")))
        .when_some(detail.clone(), |el, d| el.aria_description(capitalized(d)))
        .flex()
        .flex_col()
        .gap(rems(0.25))
        .min_w(rems(9.))
        .flex_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.3))
                .text_size(rems(size::SMALL))
                .text_color(t.text_muted)
                .child(label)
                .when(detail.is_some(), |el| el.child(icon("info", 0.8, t.text_faint))),
        )
        .child(div().text_size(rems(size::TITLE + 0.2)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(value))
        .when_some(detail, |el, d| el.tooltip(tip(capitalized(d))))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// A button. Disabled buttons stay focusable so screen readers can explain why.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<&'static str>,
    variant: Variant,
    disabled: bool,
    large: bool,
    /// Only the icon shows; the label is the tooltip and what screen readers say.
    icon_only: bool,
    /// What it started is under way: a turning icon, and no second click.
    loading: bool,
    description: Option<SharedString>,
    on_click: Option<Handler>,
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button {
        id: id.into(),
        label: label.into(),
        icon: None,
        variant: Variant::Secondary,
        disabled: false,
        large: false,
        icon_only: false,
        loading: false,
        description: None,
        on_click: None,
    }
}

/// A square button with only an icon: `label` shows on hover and is read by screen readers.
pub fn icon_button(id: impl Into<ElementId>, name: &'static str, label: impl Into<SharedString>) -> Button {
    let mut b = button(id, label).icon(name).ghost();
    b.icon_only = true;
    b
}

impl Button {
    pub fn primary(mut self) -> Self {
        self.variant = Variant::Primary;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = Variant::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = Variant::Danger;
        self
    }

    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme(cx).clone();
        let (bg, fg, hover, border) = match self.variant {
            Variant::Primary => (t.accent, t.on_accent, t.accent_hover, t.accent),
            Variant::Secondary => (t.surface, t.text, t.hover, t.border_strong),
            Variant::Ghost => (gpui::transparent_black(), t.text_muted, t.hover, gpui::transparent_black()),
            Variant::Danger => (t.surface, t.danger.fg, t.danger.bg, t.danger.fg),
        };
        let disabled = self.disabled || self.loading;
        let glyph: Option<AnyElement> = if self.loading {
            let spinner = icon("refresh", 1.0, fg);
            Some(if cx.reduce_motion() {
                spinner.into_any_element()
            } else {
                spinner
                    .with_animation("spin", gpui::Animation::new(std::time::Duration::from_millis(900)).repeat(), |svg, delta| {
                        svg.with_transformation(gpui::Transformation::rotate(gpui::percentage(delta)))
                    })
                    .into_any_element()
            })
        } else {
            self.icon.map(|name| icon(name, 1.0, fg).into_any_element())
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when_some(self.description.clone(), |el, d| el.aria_description(d))
            .when_some(self.description.or_else(|| self.icon_only.then(|| self.label.clone())), |el, d| el.tooltip(tip(d)))
            .focusable()
            .tab_stop(true)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(rems(0.45))
            .when(self.icon_only, |el| el.w(rems(if self.large { 2.75 } else { 2.15 })))
            .when(!self.icon_only, |el| el.px(rems(if self.large { 1.4 } else { 0.85 })))
            .h(rems(if self.large { 2.75 } else { 2.15 }))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_size(rems(if self.large { size::LEAD } else { size::BODY }))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .focus_visible(|s| s.border_2().border_color(t.focus))
            .when(disabled, |el| el.opacity(0.5))
            .when(!disabled, |el| el.cursor_pointer().hover(|s| s.bg(hover)))
            .children(glyph)
            .when(!self.icon_only, |el| el.child(self.label))
            .when_some(self.on_click.filter(|_| !disabled), |el, f| el.on_click(move |e, w, cx| f(e, w, cx)))
    }
}

/// A status pill: icon and word, on a soft background of the state's colour.
pub fn badge(tone: Tone, icon_name: &str, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(rems(0.3))
        .px(rems(0.5))
        .py(rems(0.12))
        .rounded(px(999.))
        .bg(tone.bg)
        .text_color(tone.fg)
        .text_size(rems(size::SMALL))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(icon(icon_name, 0.85, tone.fg))
        .child(capitalized(text))
}

/// A switch with its label. The whole row toggles.
pub fn toggle(
    id: impl Into<ElementId>,
    on: bool,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    f: Handler,
    cx: &App,
) -> Stateful<Div> {
    let t = theme(cx).clone();
    let label = label.into();
    div()
        .id(id)
        .role(Role::Switch)
        .aria_label(label.clone())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .when_some(description.clone(), |el, d| el.aria_description(d))
        .focusable()
        .tab_stop(true)
        .flex()
        .items_center()
        .justify_between()
        .gap(rems(1.))
        .py(rems(0.55))
        .px(rems(0.4))
        .rounded(px(8.))
        .border_2()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .focus_visible(|s| s.border_color(t.focus))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.15))
                .flex_1()
                // Without it a long description keeps its one-line width and pushes the
                // switch out of the card instead of wrapping.
                .min_w_0()
                .child(div().text_size(rems(size::BODY)).text_color(t.text).child(label))
                .when_some(description, |el, d| el.child(div().text_size(rems(size::SMALL)).text_color(t.text_faint).child(d))),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(rems(0.4))
                .child(
                    div().text_size(rems(size::SMALL)).text_color(t.text_muted).child(crate::state::t(cx, if on { "desk-on" } else { "desk-off" })),
                )
                .child(
                    div()
                        .w(rems(2.4))
                        .h(rems(1.35))
                        .rounded(px(999.))
                        .p(px(2.))
                        .bg(if on { t.accent } else { t.border_strong })
                        .flex()
                        .when(on, |el| el.justify_end())
                        .child(div().size(rems(1.35)).h_full().w(rems(1.1)).rounded(px(999.)).bg(if on { t.on_accent } else { t.surface })),
                ),
        )
        .on_click(move |e, w, cx| f(e, w, cx))
}

/// The state of a checkbox that can stand for several others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    On,
    Off,
    /// Some of the boxes it stands for are ticked.
    Mixed,
}

impl Check {
    /// The state of a box standing for `on` ticked boxes out of `total`.
    pub fn of(on: usize, total: usize) -> Check {
        match on {
            0 => Check::Off,
            n if n >= total => Check::On,
            _ => Check::Mixed,
        }
    }
}

/// A checkbox row with a label and an optional description and trailing text.
pub fn checkbox(
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    trailing: Option<SharedString>,
    f: Handler,
    cx: &App,
) -> Stateful<Div> {
    tristate(id, if checked { Check::On } else { Check::Off }, label, description, trailing, f, cx)
}

/// A checkbox row whose box may also show "some", for a box that ticks a whole list.
pub fn tristate(
    id: impl Into<ElementId>,
    check: Check,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    trailing: Option<SharedString>,
    f: Handler,
    cx: &App,
) -> Stateful<Div> {
    let t = theme(cx).clone();
    let label = label.into();
    let filled = check != Check::Off;
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label.clone())
        .aria_toggled(match check {
            Check::On => Toggled::True,
            Check::Off => Toggled::False,
            Check::Mixed => Toggled::Mixed,
        })
        .when_some(description.clone(), |el, d| el.aria_description(d))
        .focusable()
        .tab_stop(true)
        .flex()
        .items_start()
        .gap(rems(0.7))
        .py(rems(0.55))
        .px(rems(0.5))
        .rounded(px(8.))
        .border_2()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .focus_visible(|s| s.border_color(t.focus))
        .child(
            div()
                .mt(rems(0.1))
                .size(rems(1.1))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .border_1()
                .border_color(if filled { t.accent } else { t.border_strong })
                .bg(if filled { t.accent } else { t.surface })
                .when(check == Check::On, |el| el.child(icon("check", 0.8, t.on_accent)))
                .when(check == Check::Mixed, |el| el.child(icon("minus", 0.8, t.on_accent))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.15))
                .flex_1()
                .min_w(px(0.))
                .child(div().text_size(rems(size::BODY)).text_color(t.text).child(label))
                .when_some(description, |el, d| el.child(div().text_size(rems(size::SMALL)).text_color(t.text_faint).child(capitalized(d)))),
        )
        .when_some(trailing, |el, text| {
            el.child(div().flex_none().text_size(rems(size::BODY)).font_weight(FontWeight::MEDIUM).text_color(t.text).child(text))
        })
        .on_click(move |e, w, cx| f(e, w, cx))
}

/// A checkbox row on one line: the box, the label, then small trailing elements (icons with
/// tooltips, a size) on the right. What a description would say goes in those tooltips.
pub fn check_row(
    id: impl Into<ElementId>,
    check: Check,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    trailing: Vec<AnyElement>,
    f: Handler,
    cx: &App,
) -> Stateful<Div> {
    let t = theme(cx).clone();
    let label = label.into();
    let filled = check != Check::Off;
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label.clone())
        .aria_toggled(match check {
            Check::On => Toggled::True,
            Check::Off => Toggled::False,
            Check::Mixed => Toggled::Mixed,
        })
        .when_some(description, |el, d| el.aria_description(d))
        .focusable()
        .tab_stop(true)
        .flex()
        .items_center()
        .gap(rems(0.6))
        .py(rems(0.35))
        .px(rems(0.5))
        .rounded(px(8.))
        .border_2()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .focus_visible(|s| s.border_color(t.focus))
        .child(
            div()
                .size(rems(1.1))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .border_1()
                .border_color(if filled { t.accent } else { t.border_strong })
                .bg(if filled { t.accent } else { t.surface })
                .when(check == Check::On, |el| el.child(icon("check", 0.8, t.on_accent)))
                .when(check == Check::Mixed, |el| el.child(icon("minus", 0.8, t.on_accent))),
        )
        .child(div().flex_1().min_w(px(0.)).truncate().text_size(rems(size::BODY)).text_color(t.text).child(label))
        .child(div().flex().flex_none().items_center().gap(rems(0.35)).children(trailing))
        .on_click(move |e, w, cx| f(e, w, cx))
}

/// A dialog over the window: a title with a close button, a body that scrolls, and a footer.
#[allow(clippy::too_many_arguments)]
pub fn modal(
    id: &str,
    title: impl Into<SharedString>,
    close_label: SharedString,
    on_close: Handler,
    header: Option<AnyElement>,
    body: AnyElement,
    footer: AnyElement,
    cx: &App,
) -> Stateful<Div> {
    let t = theme(cx).clone();
    let title = title.into();
    let close = on_close.clone();
    div()
        .id(SharedString::from(format!("{id}-overlay")))
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::black().opacity(0.45))
        .child(
            div()
                .id(SharedString::from(id.to_string()))
                .role(Role::Dialog)
                .aria_label(title.clone())
                .flex()
                .flex_col()
                .w(rems(52.))
                .max_w(relative(0.94))
                .max_h(relative(0.92))
                .rounded(px(12.))
                .bg(t.surface)
                .border_1()
                .border_color(t.border_strong)
                .shadow_lg()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(rems(0.8))
                        .px(rems(1.4))
                        .pt(rems(1.2))
                        .pb(rems(0.9))
                        .border_b_1()
                        .border_color(t.border)
                        .child(div().flex().items_center().gap(rems(0.6)).child(div().flex_1().child(heading(title, 2, cx))).child(
                            icon_button(SharedString::from(format!("{id}-close")), "close", close_label).on_click(move |e, w, cx| close(e, w, cx)),
                        ))
                        .children(header),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-body")))
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .px(rems(1.4))
                        .py(rems(1.1))
                        .child(body),
                )
                .child(div().px(rems(1.4)).py(rems(0.9)).border_t_1().border_color(t.border).child(footer)),
        )
}

/// Steps as pills, the current one long: where a guided sequence stands.
pub fn stepper(current: usize, count: usize, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let t = theme(cx).clone();
    div()
        .id("stepper")
        .role(Role::ProgressIndicator)
        .aria_label(label.into())
        .aria_numeric_value((current + 1) as f64)
        .aria_min_numeric_value(1.0)
        .aria_max_numeric_value(count as f64)
        .flex()
        .items_center()
        .gap(rems(0.3))
        .children((0..count).map(move |i| {
            div().h(rems(0.42)).rounded(px(999.)).w(rems(if i == current { 1.6 } else { 0.5 })).bg(if i <= current { t.accent } else { t.track })
        }))
}

/// A choice among a few options, as a row of buttons where the chosen one is marked.
pub fn segmented(
    id: &str,
    options: Vec<(SharedString, SharedString, Handler)>,
    selected: &str,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let t = theme(cx).clone();
    let group = div()
        .id(SharedString::from(id.to_string()))
        .role(Role::RadioGroup)
        .aria_label(label.into())
        .flex()
        .flex_wrap()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(9.))
        .bg(t.surface_alt)
        .border_1()
        .border_color(t.border);
    group.children(options.into_iter().map(|(value, text, f)| {
        let on = value.as_ref() == selected;
        div()
            .id(SharedString::from(format!("{id}-{value}")))
            .role(Role::RadioButton)
            .aria_label(text.clone())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .focusable()
            .tab_stop(true)
            .px(rems(0.75))
            .py(rems(0.3))
            .rounded(px(7.))
            .border_2()
            .border_color(gpui::transparent_black())
            .text_size(rems(size::BODY))
            .cursor_pointer()
            .focus_visible(|s| s.border_color(t.focus))
            .when(on, |el| el.bg(t.surface).text_color(t.text).font_weight(FontWeight::SEMIBOLD))
            .when(!on, |el| el.text_color(t.text_muted).hover(|s| s.bg(t.hover)))
            .flex()
            .items_center()
            .gap(rems(0.3))
            .when(on, |el| el.child(icon("check", 0.8, t.accent_text)))
            .child(text)
            .on_click(move |e, w, cx| f(e, w, cx))
    }))
}

/// A determinate progress bar, or an honest "in progress" bar when no total is known.
pub fn progress(fraction: Option<f64>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let t = theme(cx).clone();
    let label = label.into();
    let bar = div().h(rems(0.5)).rounded(px(999.)).bg(t.track).overflow_hidden().w_full();
    let filled = match fraction {
        Some(f) => div().h_full().rounded(px(999.)).bg(t.accent).w(relative(f.clamp(0.0, 1.0) as f32)),
        // Without a total, a short static segment marks activity without inventing a percentage.
        None => div().h_full().rounded(px(999.)).bg(t.data_soft).w(relative(1.)),
    };
    div()
        .id(SharedString::from(format!("progress-{label}")))
        .role(Role::ProgressIndicator)
        .aria_label(label)
        .when_some(fraction, |el, f| el.aria_numeric_value(f * 100.0).aria_min_numeric_value(0.0).aria_max_numeric_value(100.0))
        .w_full()
        .child(bar.child(filled))
}

/// A thin horizontal meter, for shares of a whole (disk usage, an ecosystem's part).
pub fn meter(fraction: f64, color: Hsla, cx: &App) -> Div {
    let t = theme(cx);
    div()
        .h(rems(0.42))
        .w_full()
        .rounded(px(999.))
        .bg(t.track)
        .overflow_hidden()
        .child(div().h_full().rounded(px(999.)).bg(color).w(relative(fraction.clamp(0.0, 1.0) as f32)))
}

/// A notice: icon, title and text on the soft colour of its state.
pub fn notice(tone: Tone, icon_name: &str, title: impl Into<SharedString>, body: Option<SharedString>, cx: &App) -> Div {
    let t = theme(cx);
    div()
        .flex()
        .gap(rems(0.7))
        .p(rems(0.85))
        .rounded(px(9.))
        .bg(tone.bg)
        .border_1()
        .border_color(t.border)
        .child(div().mt(rems(0.1)).child(icon(icon_name, 1.1, tone.fg)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.2))
                .flex_1()
                .min_w(px(0.))
                .child(div().text_size(rems(size::BODY)).font_weight(FontWeight::SEMIBOLD).text_color(tone.fg).child(title.into()))
                .when_some(body, |el, b| el.child(div().text_size(rems(size::BODY)).text_color(t.text).line_height(relative(1.45)).child(b))),
        )
}

/// An empty, loading, error or unsupported state: one icon, a title, a sentence, an action.
pub fn state_view(icon_name: &str, title: impl Into<SharedString>, body: impl Into<SharedString>, action: Option<AnyElement>, cx: &App) -> Div {
    let t = theme(cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(rems(0.6))
        .py(rems(2.5))
        .px(rems(1.5))
        .child(div().p(rems(0.7)).rounded(px(999.)).bg(t.surface_alt).child(icon(icon_name, 1.6, t.text_muted)))
        .child(div().text_size(rems(size::LEAD)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(title.into()))
        .child(div().max_w(rems(30.)).text_size(rems(size::BODY)).text_color(t.text_muted).line_height(relative(1.45)).child(body.into()))
        .when_some(action, |el, a| el.child(div().mt(rems(0.5)).child(a)))
}

/// A table row: cells laid out with the given relative widths.
pub fn row(cells: Vec<AnyElement>, widths: &[f32], cx: &App) -> Div {
    let t = theme(cx);
    div().flex().items_center().gap(rems(0.75)).px(rems(0.75)).py(rems(0.55)).border_b_1().border_color(t.border).children(
        cells.into_iter().zip(widths.iter()).map(|(cell, w)| div().flex_basis(px(0.)).flex_grow(*w).min_w(px(0.)).overflow_hidden().child(cell)),
    )
}

pub fn header_row(labels: Vec<SharedString>, widths: &[f32], cx: &App) -> Div {
    let t = theme(cx);
    div()
        .flex()
        .items_center()
        .gap(rems(0.75))
        .px(rems(0.75))
        .py(rems(0.45))
        .bg(t.surface_alt)
        .border_b_1()
        .border_color(t.border)
        .text_size(rems(size::SMALL))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text_muted)
        .children(
            labels.into_iter().zip(widths.iter()).map(|(label, w)| div().flex_basis(px(0.)).flex_grow(*w).min_w(px(0.)).truncate().child(label)),
        )
}

pub fn cell(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div().text_size(rems(size::BODY)).text_color(theme(cx).text).truncate().child(text.into()).into_any_element()
}

pub fn cell_muted(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div().text_size(rems(size::BODY)).text_color(theme(cx).text_muted).truncate().child(text.into()).into_any_element()
}

/// A single-series area chart of a running total over time, with its first and last values
/// labelled. Points are `(unix seconds, value)`, sorted by time.
pub fn area_chart(points: Vec<(i64, f64)>, label: impl Into<SharedString>, height: f32, cx: &App) -> Stateful<Div> {
    let t = theme(cx).clone();
    let label = label.into();
    let line = t.data;
    let fill = t.data_soft;
    let grid = t.border;
    div().id(SharedString::from(format!("chart-{label}"))).role(Role::Image).aria_label(label).w_full().h(rems(height)).child(
        canvas(
            move |_, _, _| (),
            move |bounds, _, window, _| {
                let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let origin = bounds.origin;
                // Recessive baseline.
                let mut base = PathBuilder::stroke(px(1.));
                base.move_to(point(origin.x, origin.y + px(h - 0.5)));
                base.line_to(point(origin.x + px(w), origin.y + px(h - 0.5)));
                if let Ok(path) = base.build() {
                    window.paint_path(path, grid);
                }
                if points.len() < 2 {
                    return;
                }
                let (t0, t1) = (points[0].0 as f64, points[points.len() - 1].0 as f64);
                let max = points.iter().map(|p| p.1).fold(0.0_f64, f64::max).max(1.0);
                let span = (t1 - t0).max(1.0);
                let at = |(time, value): (i64, f64)| -> gpui::Point<Pixels> {
                    let x = ((time as f64 - t0) / span) as f32 * (w - 2.0) + 1.0;
                    let y = h - 2.0 - (value / max) as f32 * (h - 6.0);
                    point(origin.x + px(x), origin.y + px(y))
                };
                let mut area = PathBuilder::fill();
                area.move_to(point(origin.x + px(1.0), origin.y + px(h - 1.0)));
                for p in &points {
                    area.line_to(at(*p));
                }
                area.line_to(point(origin.x + px(w - 1.0), origin.y + px(h - 1.0)));
                area.close();
                if let Ok(path) = area.build() {
                    window.paint_path(path, fill);
                }
                let mut stroke = PathBuilder::stroke(px(2.));
                stroke.move_to(at(points[0]));
                for p in &points[1..] {
                    stroke.line_to(at(*p));
                }
                if let Ok(path) = stroke.build() {
                    window.paint_path(path, line);
                }
            },
        )
        .size_full(),
    )
}

/// A horizontal bar with a label on the left and a value on the right, for one category's
/// share. All bars of a chart share one colour: they are one series.
pub fn labelled_bar(label: impl Into<SharedString>, value: impl Into<SharedString>, fraction: f64, cx: &App) -> Div {
    let t = theme(cx);
    div()
        .flex()
        .flex_col()
        .gap(rems(0.25))
        .child(
            div()
                .flex()
                .justify_between()
                .gap(rems(0.5))
                .text_size(rems(size::BODY))
                .child(div().text_color(t.text).truncate().child(label.into()))
                .child(div().flex_none().text_color(t.text_muted).child(value.into())),
        )
        .child(meter(fraction, t.data, cx))
}

/// Section title inside a card.
pub fn section(title: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(rems(size::SMALL)).font_weight(FontWeight::SEMIBOLD).text_color(theme(cx).text_muted).child(title.into())
}

pub fn divider(cx: &App) -> Div {
    div().h(px(1.)).w_full().bg(theme(cx).border)
}

/// A key and its value on one line, for details panels.
pub fn field(key: impl Into<SharedString>, value: impl Into<SharedString>, cx: &App) -> Div {
    let t = theme(cx);
    div()
        .flex()
        .gap(rems(1.))
        .py(rems(0.3))
        .text_size(rems(size::BODY))
        .child(div().w(rems(11.)).flex_none().text_color(t.text_muted).child(key.into()))
        .child(div().flex_1().min_w(px(0.)).text_color(t.text).child(value.into()))
}

/// A vertical scroll area with a visible scrollbar: its thumb can be dragged, and a click on
/// the track jumps there. The state lives in the view, so that it survives frames.
#[derive(Clone, Default)]
pub struct Scroller {
    pub handle: gpui::ScrollHandle,
    /// Where the thumb was grabbed, from its top, while it is being dragged.
    grab: Rc<std::cell::Cell<Option<f32>>>,
}

impl Scroller {
    pub fn scroll_to_top(&self) {
        self.handle.set_offset(point(px(0.), px(0.)));
    }
}

/// Track width, and the thumb's width at rest and under the pointer.
const TRACK: f32 = 12.0;
const THUMB: f32 = 6.0;
const THUMB_HOVER: f32 = 9.0;
const THUMB_MIN: f32 = 28.0;

/// `content` in a scroll area that fills its parent, with a scrollbar on the right.
pub fn scroll_area(id: impl Into<ElementId>, scroller: &Scroller, content: impl IntoElement, cx: &App) -> Div {
    let t = theme(cx).clone();
    let handle = scroller.handle.clone();
    let grab = scroller.grab.clone();
    let geometry = move |track: gpui::Bounds<Pixels>, handle: &gpui::ScrollHandle| -> Option<(f32, f32, f32)> {
        // (thumb top, thumb height, scrollable distance), all in pixels.
        let max = f32::from(handle.max_offset().y);
        let viewport = f32::from(handle.bounds().size.height);
        if max <= 0.5 || viewport <= 0.0 {
            return None;
        }
        let height = f32::from(track.size.height);
        let thumb = (height * viewport / (viewport + max)).clamp(THUMB_MIN.min(height), height);
        let offset = (-f32::from(handle.offset().y)).clamp(0.0, max);
        Some((f32::from(track.origin.y) + (height - thumb) * offset / max, thumb, max))
    };
    let bar = canvas(
        |_, _, _| (),
        move |track, _, window, _| {
            let Some((top, thumb, _)) = geometry(track, &handle) else { return };
            let mouse = window.mouse_position();
            let hot = grab.get().is_some() || track.contains(&mouse);
            let width = if hot { THUMB_HOVER } else { THUMB };
            let x = f32::from(track.origin.x) + f32::from(track.size.width) - width - 2.0;
            let bounds = gpui::Bounds::new(point(px(x), px(top)), gpui::size(px(width), px(thumb)));
            window.paint_quad(gpui::fill(bounds, if hot { t.thumb_hover } else { t.thumb }).corner_radii(px(width / 2.0)));

            let (down_handle, move_handle) = (handle.clone(), handle.clone());
            let (down_grab, move_grab, up_grab) = (grab.clone(), grab.clone(), grab.clone());
            window.on_mouse_event(move |e: &gpui::MouseDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble || e.button != gpui::MouseButton::Left || !track.contains(&e.position) {
                    return;
                }
                let Some((top, thumb, max)) = geometry(track, &down_handle) else { return };
                let y = f32::from(e.position.y);
                let at = if (top..top + thumb).contains(&y) {
                    y - top
                } else {
                    // A click on the track brings the thumb's middle there.
                    let at = thumb / 2.0;
                    let travel = (f32::from(track.size.height) - thumb).max(1.0);
                    let fraction = ((y - at - f32::from(track.origin.y)) / travel).clamp(0.0, 1.0);
                    down_handle.set_offset(point(px(0.), px(-fraction * max)));
                    at
                };
                down_grab.set(Some(at));
                cx.stop_propagation();
                window.refresh();
            });
            window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                let Some(at) = move_grab.get() else {
                    // Hovering the track widens the thumb.
                    if track.contains(&e.position) {
                        window.refresh();
                    }
                    return;
                };
                if e.pressed_button != Some(gpui::MouseButton::Left) {
                    move_grab.set(None);
                    window.refresh();
                    return;
                }
                let Some((_, thumb, max)) = geometry(track, &move_handle) else { return };
                let travel = (f32::from(track.size.height) - thumb).max(1.0);
                let fraction = ((f32::from(e.position.y) - at - f32::from(track.origin.y)) / travel).clamp(0.0, 1.0);
                move_handle.set_offset(point(px(0.), px(-fraction * max)));
                cx.stop_propagation();
                window.refresh();
            });
            window.on_mouse_event(move |_: &gpui::MouseUpEvent, _, window, _| {
                if up_grab.take().is_some() {
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .right_0()
    .bottom_0()
    .w(px(TRACK));
    let id = id.into();
    div()
        .relative()
        .size_full()
        .min_h(px(0.))
        .child(div().id(id).size_full().overflow_y_scroll().track_scroll(&scroller.handle).child(content))
        .child(bar)
}

/// A disk as a ring, clockwise from the top: the space that stays in use, the space given
/// back (in the data colour), then the free space. `after` and `before` are fractions of
/// the disk in use.
fn disk_ring(after: f32, before: f32, t: &Theme) -> impl IntoElement {
    let (kept, freed, free) = (t.thumb, t.data, t.track);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center = bounds.center();
            let outer = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
            let inner = outer * 0.86;
            let at = |radius: f32, turn: f32| {
                let angle = std::f32::consts::TAU * turn - std::f32::consts::FRAC_PI_2;
                point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
            };
            let mut paint = |from: f32, to: f32, color: Hsla| {
                if to <= from {
                    return;
                }
                let steps = ((to - from) * 160.).ceil().max(2.) as usize;
                let mut path = PathBuilder::fill();
                path.move_to(at(outer, from));
                for i in 1..=steps {
                    path.line_to(at(outer, from + (to - from) * i as f32 / steps as f32));
                }
                for i in (0..=steps).rev() {
                    path.line_to(at(inner, from + (to - from) * i as f32 / steps as f32));
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            // A saving too small to see still shows as a sliver; the figure in the middle
            // stays exact.
            let before = before.max(after + 0.006).min(1.);
            paint(0., after, kept);
            paint(after, before, freed);
            paint(before, 1., free);
        },
    )
    .size_full()
}

/// What some space given back means for one disk: a ring with the disk's share in the
/// middle, and the use before and after beside it.
pub fn disk_effect(effect: &crate::state::DiskEffect, cx: &App) -> Stateful<Div> {
    let t = theme(cx).clone();
    let i18n = crate::state::i18n(cx);
    let total = effect.total.max(1) as f64;
    let given = effect.before.saturating_sub(effect.after);
    let share = given as f64 / total * 100.;
    let share = if share > 0. && share < 0.1 { format!("< {}", i18n.percent(0.1)) } else { i18n.percent(share) };
    let before = i18n.percent(effect.before as f64 / total * 100.);
    let after = i18n.percent(effect.after as f64 / total * 100.);
    let disk = effect.mount_point.display().to_string();
    let label = crate::state::f(
        cx,
        "desk-disk-effect-label",
        &[("disk", disk.as_str().into()), ("share", share.as_str().into()), ("before", before.as_str().into()), ("after", after.as_str().into())],
    );
    let amount = crate::state::f(
        cx,
        if effect.estimated { "desk-disk-effect-estimated" } else { "desk-disk-effect-measured" },
        &[("size", i18n.bytes(given).as_str().into()), ("total", i18n.bytes(effect.total).as_str().into())],
    );
    div()
        .id(ElementId::Name(SharedString::from(format!("disk-effect-{disk}"))))
        .role(Role::Image)
        .aria_label(label)
        .flex()
        .items_center()
        .gap(rems(1.))
        .child(
            div()
                .relative()
                .flex_none()
                .size(rems(6.4))
                .child(disk_ring(effect.after as f32 / total as f32, effect.before as f32 / total as f32, &t))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(div().text_size(rems(size::LEAD)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(share))
                        .child(
                            div().text_size(rems(size::SMALL * 0.9)).text_color(t.text_muted).child(crate::state::t(cx, "desk-disk-effect-share")),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(rems(0.2))
                .min_w_0()
                .child(div().text_size(rems(size::BODY)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).truncate().child(crate::state::f(
                    cx,
                    "desk-disk-effect-title",
                    &[("disk", disk.as_str().into())],
                )))
                .child(div().text_size(rems(size::BODY)).text_color(t.text_muted).child(crate::state::f(
                    cx,
                    "desk-disk-effect-usage",
                    &[("before", before.as_str().into()), ("after", after.as_str().into())],
                )))
                .child(div().text_size(rems(size::SMALL)).text_color(t.text_muted).child(amount)),
        )
}

/// The disks some space comes back to, side by side (three at most: the largest).
pub fn disk_effects(effects: &[crate::state::DiskEffect], cx: &App) -> Option<Div> {
    if effects.is_empty() {
        return None;
    }
    Some(div().flex().flex_wrap().gap_x(rems(2.)).gap_y(rems(1.)).children(effects.iter().take(3).map(|e| disk_effect(e, cx))))
}
