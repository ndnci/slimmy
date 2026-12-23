//! The main window: sidebar, current screen, job panel, confirmations.

use crate::input::TextField;
use crate::state::{AppState, Daemon, Data, Finished, Job, Screen, f, i18n, t};
use crate::theme::{BASE_REM, Mode, Theme};
use crate::ui::{self, button, icon, size, theme};
use gpui::{
    Animation, AnimationExt, AnyElement, App, AppContext, Bounds, ClickEvent, Context, Entity, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, TitlebarOptions,
    Toggled, Window, WindowBounds, WindowOptions, actions, div, img, prelude::*, pulsating_between, px, relative, rems, size as gsize,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

actions!(
    slimmy,
    [
        FocusNext,
        FocusPrevious,
        GoDashboard,
        GoProjects,
        GoDocker,
        GoStorage,
        GoActivity,
        GoSettings,
        OpenReview,
        Refresh,
        CloseWindow,
        Dismiss,
        ToggleFullScreen
    ]
);

const CONTEXT: &str = "Slimmy";

/// A shortcut with the platform's primary modifier: Cmd on macOS, Ctrl elsewhere.
#[cfg(target_os = "macos")]
macro_rules! primary {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! primary {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}
pub(crate) use primary;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, Some(CONTEXT)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(CONTEXT)),
        KeyBinding::new(primary!("1"), GoDashboard, Some(CONTEXT)),
        KeyBinding::new(primary!("2"), GoProjects, Some(CONTEXT)),
        KeyBinding::new(primary!("3"), GoDocker, Some(CONTEXT)),
        KeyBinding::new(primary!("4"), GoStorage, Some(CONTEXT)),
        KeyBinding::new(primary!("5"), GoActivity, Some(CONTEXT)),
        KeyBinding::new(primary!("6"), GoSettings, Some(CONTEXT)),
        KeyBinding::new(primary!(","), GoSettings, Some(CONTEXT)),
        KeyBinding::new(primary!("r"), Refresh, Some(CONTEXT)),
        KeyBinding::new(primary!("o"), OpenReview, Some(CONTEXT)),
        KeyBinding::new("f5", Refresh, Some(CONTEXT)),
        KeyBinding::new(primary!("w"), CloseWindow, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
        KeyBinding::new("f11", ToggleFullScreen, Some(CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, Some(CONTEXT)),
    ]);
}

/// A question asked before something that cannot be undone, or that stops work.
pub struct Confirm {
    pub title: SharedString,
    pub body: SharedString,
    pub confirm: SharedString,
    pub danger: bool,
    pub action: Rc<dyn Fn(&mut App)>,
}

/// What the screens remember between frames: filters, selections, open sections.
pub struct Ui {
    pub project_filter: &'static str,
    pub project_sort: &'static str,
    pub selected_project: Option<PathBuf>,
    pub docker_tab: &'static str,
    pub activity_filter: &'static str,
    pub settings_section: &'static str,
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            project_filter: "all",
            project_sort: "size",
            selected_project: None,
            docker_tab: "overview",
            activity_filter: "all",
            settings_section: "general",
        }
    }
}

pub struct Root {
    pub state: Entity<AppState>,
    pub focus: FocusHandle,
    pub ui: Ui,
    pub onboarding: Option<crate::onboarding::Onboarding>,
    pub confirm: Option<Confirm>,
    pub search: Entity<TextField>,
    pub path_input: Entity<TextField>,
    pub pattern_input: Entity<TextField>,
    pub docker_input: Entity<TextField>,
    pub repair_input: Entity<TextField>,
    /// A press on the title bar that becomes a window move once the pointer moves.
    pub drag: Rc<Cell<bool>>,
    pub content_scroll: ui::Scroller,
    pub onboarding_scroll: ui::Scroller,
    /// The screen drawn last: another one starts at its top.
    shown: Option<Screen>,
}

/// Everything a screen needs to draw itself and to act.
pub struct View<'a> {
    pub root: Entity<Root>,
    pub state: Entity<AppState>,
    pub s: &'a AppState,
    pub ui: &'a Ui,
    pub search: &'a Entity<TextField>,
    pub path_input: &'a Entity<TextField>,
    pub pattern_input: &'a Entity<TextField>,
    pub docker_input: &'a Entity<TextField>,
    pub repair_input: &'a Entity<TextField>,
}

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

impl View<'_> {
    pub fn data(&self) -> Option<&Data> {
        self.s.data.as_ref()
    }

    /// A click that changes the shared state.
    pub fn act(&self, f: impl Fn(&mut AppState, &mut Context<AppState>) + 'static) -> Click {
        let state = self.state.clone();
        Box::new(move |_, _, cx| state.update(cx, |s, cx| f(s, cx)))
    }

    /// A click that needs the whole application, with the shared state at hand.
    pub fn act_with_app(&self, f: impl Fn(&Entity<AppState>, &mut App) + 'static) -> Click {
        let state = self.state.clone();
        Box::new(move |_, _, cx| f(&state, cx))
    }

    /// A click that changes this window's view state.
    pub fn local(&self, f: impl Fn(&mut Root, &mut Context<Root>) + 'static) -> Click {
        let root = self.root.clone();
        Box::new(move |_, _, cx| {
            root.update(cx, |r, cx| {
                f(r, cx);
                cx.notify();
            })
        })
    }

    /// A click that asks first.
    pub fn confirm(
        &self,
        title: SharedString,
        body: SharedString,
        confirm: SharedString,
        danger: bool,
        action: impl Fn(&mut App) + 'static,
    ) -> Click {
        let root = self.root.clone();
        let action: Rc<dyn Fn(&mut App)> = Rc::new(action);
        Box::new(move |_, window, cx| {
            let action = action.clone();
            let (title, body, confirm) = (title.clone(), body.clone(), confirm.clone());
            root.update(cx, |r, cx| {
                r.confirm = Some(Confirm { title, body, confirm, danger, action });
                cx.notify();
            });
            window.focus_next(cx);
        })
    }

    pub fn go(&self, screen: Screen) -> Click {
        self.act(move |s, cx| {
            s.screen = screen;
            cx.notify();
        })
    }

    pub fn show_path(&self, path: &std::path::Path) -> String {
        self.data().map_or_else(|| path.display().to_string(), |d| d.show(path))
    }
}

impl Root {
    pub fn new(state: Entity<AppState>, onboarding: bool, window: &mut Window, cx: &mut Context<Root>) -> Root {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        cx.observe_window_appearance(window, |root, window, cx| root.sync_theme(window, cx)).detach();
        let search = cx.new(|cx| TextField::new(t(cx, "desk-search"), t(cx, "desk-search-placeholder"), cx));
        let path_input = cx.new(|cx| TextField::new(t(cx, "desk-path"), t(cx, "desk-path-placeholder"), cx));
        let pattern_input = cx.new(|cx| TextField::new(t(cx, "desk-pattern"), t(cx, "desk-pattern-placeholder"), cx));
        let docker_input = cx.new(|cx| TextField::new(t(cx, "desk-docker-protect-input"), t(cx, "desk-docker-protect-placeholder"), cx));
        let repair_input = cx.new(|cx| TextField::new(t(cx, "guided-new-path"), t(cx, "desk-path-placeholder"), cx));
        cx.subscribe(&search, |_, _, _: &crate::input::Changed, cx| cx.notify()).detach();
        cx.subscribe(&repair_input, |_, _, _: &crate::input::Changed, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // A button that goes away once used (Analyze, Apply…) takes the focus with it, and
        // the shortcuts only reach a focused window: give the focus back to the root.
        cx.on_focus_lost(window, |root, window, cx| window.focus(&root.focus, cx)).detach();
        // The system's close button, or Alt+F4: the same question as Slimmy's own.
        let this = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| this.upgrade().is_none_or(|root| may_close(&root, cx)));
        let mut root = Root {
            state,
            focus,
            ui: Ui::default(),
            onboarding: onboarding.then(crate::onboarding::Onboarding::default),
            confirm: None,
            search,
            path_input,
            pattern_input,
            docker_input,
            repair_input,
            drag: Rc::new(Cell::new(false)),
            content_scroll: ui::Scroller::default(),
            onboarding_scroll: ui::Scroller::default(),
            shown: None,
        };
        root.sync_theme(window, cx);
        root
    }

    /// Follow the configured theme, or the system's when it is "system".
    pub fn sync_theme(&mut self, window: &mut Window, cx: &mut Context<Root>) {
        let configured = self.state.read(cx).data.as_ref().map_or_else(|| "system".to_string(), |d| d.config.appearance.theme.clone());
        let wanted = Theme::for_appearance(Mode::parse(&configured), window.appearance());
        if wanted.dark != cx.global::<Theme>().dark {
            cx.set_global(wanted);
        }
        cx.notify();
    }

    /// Switch the interface language right away; the caller saves the setting.
    pub fn set_language(&mut self, tag: &str, cx: &mut Context<Root>) {
        cx.set_global(crate::state::Tr(Arc::new(slimmy_i18n::I18n::new(tag))));
        let texts = [
            (&self.search, "desk-search", "desk-search-placeholder"),
            (&self.path_input, "desk-path", "desk-path-placeholder"),
            (&self.pattern_input, "desk-pattern", "desk-pattern-placeholder"),
            (&self.docker_input, "desk-docker-protect-input", "desk-docker-protect-placeholder"),
            (&self.repair_input, "guided-new-path", "desk-path-placeholder"),
        ];
        for (field, label, placeholder) in texts {
            let (label, placeholder) = (t(cx, label), t(cx, placeholder));
            field.update(cx, |f, cx| {
                f.set_texts(label, placeholder);
                cx.notify();
            });
        }
        cx.refresh_windows();
    }

    fn go(&mut self, screen: Screen, cx: &mut Context<Root>) {
        if self.onboarding.is_some() {
            return;
        }
        self.state.update(cx, |s, cx| {
            s.screen = screen;
            cx.notify();
        });
    }
}

impl Focusable for Root {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (scale, mode) = self
            .state
            .read(cx)
            .data
            .as_ref()
            .map_or((1.0, Mode::System), |d| (d.config.appearance.text_scale.clamp(0.8, 1.6), Mode::parse(&d.config.appearance.theme)));
        window.set_rem_size(px(BASE_REM * scale));
        let wanted_dark = mode.is_dark(window.appearance());
        if wanted_dark != cx.global::<Theme>().dark {
            cx.set_global(Theme::for_appearance(mode, window.appearance()));
        }
        let t_ = theme(cx).clone();
        let screen = self.state.read(cx).screen;
        if self.shown.replace(screen) != Some(screen) {
            self.content_scroll.scroll_to_top();
        }
        let view = View {
            root: cx.entity(),
            state: self.state.clone(),
            s: self.state.read(cx),
            ui: &self.ui,
            search: &self.search,
            path_input: &self.path_input,
            pattern_input: &self.pattern_input,
            docker_input: &self.docker_input,
            repair_input: &self.repair_input,
        };
        let body: AnyElement = match &self.onboarding {
            Some(onboarding) => crate::onboarding::render(onboarding, &view, &self.onboarding_scroll, cx),
            None => div()
                .flex()
                .size_full()
                .child(sidebar(&view, cx))
                .child(div().flex().flex_col().flex_1().min_w(px(0.)).h_full().when_some(update_bar(&view, cx), |el, bar| el.child(bar)).child(
                    div().id("main").role(Role::Main).flex_1().min_h(px(0.)).child(ui::scroll_area(
                        "content",
                        &self.content_scroll,
                        // On a wide window the content takes the room and stays centred; text keeps
                        // its own measure inside.
                        div().p(rems(1.6)).max_w(rems(112.)).w_full().mx_auto().child(crate::screens::render(&view, cx)),
                        cx,
                    )),
                ))
                .into_any_element(),
        };
        let confirm = self.confirm.as_ref().map(|c| confirm_dialog(c, &view, cx));
        // The guide shows its own progress and results.
        let main = self.onboarding.is_none();
        let review = main.then(|| crate::screens::review::modal(&view, cx)).flatten();
        let toasts = main.then(|| crate::toast::stack(&view, cx)).flatten();
        let client_side = crate::chrome::client_side(window);
        let title_bar = client_side.then(|| crate::chrome::title_bar("Slimmy".into(), self.drag.clone(), window, cx));
        let body = div().flex().flex_col().size_full().children(title_bar).child(div().flex().flex_col().flex_1().min_h(px(0.)).child(body));
        div()
            .id("root")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|r, _: &GoDashboard, _, cx| r.go(Screen::Dashboard, cx)))
            .on_action(cx.listener(|r, _: &GoProjects, _, cx| r.go(Screen::Projects, cx)))
            .on_action(cx.listener(|r, _: &GoDocker, _, cx| r.go(Screen::Docker, cx)))
            .on_action(cx.listener(|r, _: &GoStorage, _, cx| r.go(Screen::Storage, cx)))
            .on_action(cx.listener(|r, _: &GoActivity, _, cx| r.go(Screen::Activity, cx)))
            .on_action(cx.listener(|r, _: &GoSettings, _, cx| r.go(Screen::Settings, cx)))
            .on_action(cx.listener(|r, _: &Refresh, _, cx| r.state.update(cx, |s, cx| s.refresh(cx))))
            .on_action(cx.listener(|r, _: &OpenReview, _, cx| {
                if r.onboarding.is_none() {
                    r.state.update(cx, |s, cx| s.open_review(cx));
                }
            }))
            .on_action(cx.listener(|_, _: &ToggleFullScreen, window, _| window.toggle_fullscreen()))
            .on_action(cx.listener(|_, _: &CloseWindow, window, cx| {
                if may_close(&cx.entity(), cx) {
                    window.remove_window();
                }
            }))
            .on_action(cx.listener(|r, _: &Dismiss, _, cx| {
                if r.confirm.take().is_some() {
                    cx.notify();
                } else {
                    r.state.update(cx, |s, cx| s.close_review(cx));
                }
            }))
            .relative()
            .size_full()
            .bg(t_.bg)
            .text_color(t_.text)
            .text_size(rems(size::BODY))
            .font_family(crate::assets::UI_FONT)
            .child(body)
            .children(review)
            .children(toasts)
            .when_some(confirm, |el, c| el.child(c))
            .children(crate::chrome::resize_borders(window))
    }
}

/// Whether the window may close now. Closing quits when the user turned "keep running" off;
/// with a job running, that is asked first, and the window stays until the answer.
pub fn may_close(root: &Entity<Root>, cx: &mut App) -> bool {
    let state = root.read(cx).state.clone();
    let s = state.read(cx);
    let keep = s.data.as_ref().is_none_or(|d| d.config.appearance.keep_running);
    if keep || s.job.is_none() {
        return true;
    }
    let action: Rc<dyn Fn(&mut App)> = Rc::new(move |cx: &mut App| {
        // Stop at the next safe point, and quit once stopped.
        state.update(cx, |s, cx| {
            s.quit_when_idle = true;
            s.cancel_job(cx);
        });
        for window in cx.windows() {
            let _ = window.update(cx, |_, window, _| window.remove_window());
        }
    });
    let confirm = Confirm { title: t(cx, "desk-quit-busy"), body: t(cx, "desk-quit-busy-detail"), confirm: t(cx, "desk-quit"), danger: true, action };
    root.update(cx, |r, cx| {
        r.confirm = Some(confirm);
        cx.notify();
    });
    false
}

/// The last window was closed: keep running in the tray, finish the running job first, or quit.
pub fn last_window_closed(state: &Entity<AppState>, in_tray: bool, cx: &mut App) {
    let s = state.read(cx);
    let keep = s.data.as_ref().is_none_or(|d| d.config.appearance.keep_running);
    if keep && in_tray {
        return;
    }
    if s.busy() {
        // Without a tray to come back to, the job finishes and then Slimmy ends; starting it
        // again meanwhile shows the window with the job.
        let config = s.data.as_ref().map(|d| d.config.clone());
        state.update(cx, |s, _| s.quit_when_idle = true);
        crate::notify::continuing(config.as_ref(), cx);
        return;
    }
    cx.quit();
}

const MAIN_SIZE: gpui::Size<gpui::Pixels> = gsize(px(1180.), px(800.));
const ONBOARDING_SIZE: gpui::Size<gpui::Pixels> = gsize(px(860.), px(760.));

/// Give the window the size of the full application, when the guide ends.
/// The guide ended in its small window: the application continues in a window of its own size,
/// centred, which replaces the guide's. Growing the guide's window instead would keep its
/// corner where it was and push the rest past the edge of the screen.
pub fn switch_to_main(state: Entity<AppState>, window: &mut Window, cx: &mut App) {
    let current = window.bounds().size;
    if window.is_maximized() || (current.width >= MAIN_SIZE.width && current.height >= MAIN_SIZE.height) {
        return;
    }
    // The old window goes once the new one exists (opening one is deferred): with no window
    // in between, the application would take itself for closed and quit.
    let old = window.window_handle();
    let opening = open_window(state, false, cx);
    cx.spawn(async move |cx| {
        if opening.await.is_ok() {
            let _ = cx.update_window(old, |_, window, _| window.remove_window());
        }
    })
    .detach();
}

pub fn open(state: Entity<AppState>, onboarding: bool, cx: &mut App) {
    if let Some(handle) = cx.windows().into_iter().find_map(|w| w.downcast::<Root>()) {
        let _ = handle.update(cx, |root, window, cx| {
            if onboarding && root.onboarding.is_none() {
                root.onboarding = Some(crate::onboarding::Onboarding::default());
            }
            window.activate_window();
            cx.notify();
        });
        return;
    }
    open_window(state, onboarding, cx).detach();
}

/// A new window, centred on the screen: the guide's size or the application's.
fn open_window(state: Entity<AppState>, onboarding: bool, cx: &mut App) -> gpui::Task<gpui::Result<gpui::WindowHandle<Root>>> {
    let bounds = Bounds::centered(None, if onboarding { ONBOARDING_SIZE } else { MAIN_SIZE }, cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions { title: Some("Slimmy".into()), ..Default::default() }),
        app_id: Some("slimmy".to_string()),
        window_min_size: Some(gsize(px(720.), px(520.))),
        icon: crate::assets::rasterize(crate::assets::APP_ICON, 256).and_then(|px| image::RgbaImage::from_raw(256, 256, px)).map(Arc::new),
        ..Default::default()
    };
    cx.open_window(options, move |window, cx| cx.new(|cx| Root::new(state, onboarding, window, cx)))
}

// -- Sidebar ------------------------------------------------------------------------------------

fn sidebar(view: &View, cx: &App) -> impl IntoElement {
    let t_ = theme(cx).clone();
    let current = view.s.screen;
    let nav = div().id("nav").role(Role::Navigation).aria_label(t(cx, "desk-nav")).flex().flex_col().gap(px(2.)).children(
        Screen::ALL.iter().enumerate().map(|(i, &screen)| {
            let on = screen == current;
            let label = t(cx, &format!("desk-nav-{}", screen.key()));
            let shortcut = if cfg!(target_os = "macos") { format!("Cmd+{}", i + 1) } else { format!("Ctrl+{}", i + 1) };
            let go = view.go(screen);
            div()
                .id(SharedString::from(format!("nav-{}", screen.key())))
                .role(Role::Tab)
                .aria_label(label.clone())
                .aria_selected(on)
                .aria_keyshortcuts(shortcut)
                .focusable()
                .tab_stop(true)
                .flex()
                .items_center()
                .gap(rems(0.6))
                .px(rems(0.65))
                .h(rems(2.2))
                .rounded(px(7.))
                .border_2()
                .border_color(gpui::transparent_black())
                .cursor_pointer()
                .focus_visible(|s| s.border_color(t_.focus))
                .when(on, |el| el.bg(t_.surface).text_color(t_.text).font_weight(FontWeight::SEMIBOLD))
                .when(!on, |el| el.text_color(t_.text_muted).hover(|s| s.bg(t_.hover)))
                .child(icon(screen.icon(), 1.05, if on { t_.accent_text } else { t_.text_muted }))
                .child(div().flex_1().truncate().child(label))
                .on_click(move |e, w, cx| go(e, w, cx))
        }),
    );
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(rems(14.5))
        .h_full()
        .bg(t_.surface_alt)
        .border_r_1()
        .border_color(t_.border)
        .p(rems(0.8))
        .gap(rems(1.2))
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.55))
                .px(rems(0.4))
                .pt(rems(0.3))
                .child(img("brand/mark.svg").size(rems(1.7)).flex_none())
                .child(div().text_size(rems(size::LEAD + 0.1)).font_weight(FontWeight::BOLD).text_color(t_.text).child("Slimmy")),
        )
        .child(nav)
        .child(div().flex_1())
        .child(daemon_card(view, cx))
}

/// The daemon's state: a coloured dot that breathes while it works for the user, a word, a
/// line of detail, and the one action that makes sense now. The word is always there: the
/// colour is never the only sign.
fn daemon_card(view: &View, cx: &App) -> impl IntoElement {
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let Some(data) = view.data() else {
        return div().child(ui::small(t(cx, "desk-loading"), cx)).into_any_element();
    };
    // (colour, breathing, state, detail)
    let (color, alive, title, detail): (_, bool, SharedString, Option<SharedString>) = match &data.daemon {
        Daemon::Running(status) if status.paused => (
            t_.warning.fg,
            false,
            t(cx, "desk-daemon-paused"),
            Some(match status.paused_until {
                Some(until) => f(cx, "desk-until", &[("time", i18n.relative(until, slimmy_platform::now()).as_str().into())]),
                None => t(cx, "desk-until-resumed"),
            }),
        ),
        Daemon::Running(status) => match (&status.job, &status.holding) {
            (Some(job), _) => (t_.info.fg, true, t(cx, "desk-daemon-working"), Some(i18n.id("job", &job.kind).into())),
            (None, Some(holding)) => (t_.warning.fg, false, t(cx, "desk-daemon-holding"), Some(i18n.id("holding", holding).into())),
            (None, None) if !status.automation => (t_.text_faint, false, t(cx, "desk-daemon-manual"), None),
            (None, None) => (
                t_.data,
                true,
                t(cx, "desk-daemon-active"),
                status.next_cycle_at.map(|at| f(cx, "desk-next-cycle", &[("time", i18n.relative(at, slimmy_platform::now()).as_str().into())])),
            ),
        },
        Daemon::NotRunning => (t_.danger.fg, false, t(cx, "desk-daemon-off"), Some(t(cx, &format!("desk-service-{}", data.service)))),
    };
    let running = matches!(data.daemon, Daemon::Running(_));
    let paused = data.paused();
    let pending = view.s.pending.contains("pause");
    // Icons only, each saying what it does when the pointer rests on it.
    let mut actions: Vec<AnyElement> = Vec::new();
    if !running && matches!(data.service, "installed" | "not-installed") {
        let args: &'static [&'static str] = if data.service == "installed" { &["daemon", "start"] } else { &["daemon", "install"] };
        let key = format!("daemon-{}", args.join("-"));
        let act = view.act(move |s, cx| s.daemon_command(args, cx));
        actions.push(
            ui::icon_button("daemon-start", "play", t(cx, "desk-daemon-start"))
                .loading(view.s.pending.contains(&key))
                .on_click(act)
                .into_any_element(),
        );
    } else if paused {
        let act = view.act(|s, cx| s.resume_automation(cx));
        actions.push(ui::icon_button("daemon-resume", "play", t(cx, "desk-resume")).loading(pending).on_click(act).into_any_element());
    } else if running {
        // Two lengths of pause: an hour (it comes back by itself) or until the person resumes.
        let hour = view.act(|s, cx| s.pause_automation(Some(60), cx));
        let forever = view.act(|s, cx| s.pause_automation(None, cx));
        actions.push(ui::icon_button("daemon-pause", "clock", t(cx, "desk-pause-hour-detail")).loading(pending).on_click(hour).into_any_element());
        actions.push(
            ui::icon_button("daemon-pause-forever", "pause", t(cx, "desk-pause-forever-detail"))
                .disabled(pending)
                .on_click(forever)
                .into_any_element(),
        );
    }
    let dot_size = rems(0.62);
    let halo = div().absolute().size(dot_size).rounded(px(999.)).bg(color);
    let halo: AnyElement = if alive && !cx.reduce_motion() {
        halo.with_animation("daemon-pulse", Animation::new(Duration::from_millis(2000)).repeat(), |el, delta| {
            // A ring that grows out of the dot and fades.
            let grow = 1.0 + delta * 1.6;
            el.size(rems(0.62 * grow)).opacity(0.45 * (1.0 - delta)).top(rems(-0.31 * (grow - 1.0))).left(rems(-0.31 * (grow - 1.0)))
        })
        .into_any_element()
    } else {
        halo.opacity(0.).into_any_element()
    };
    let dot = div().relative().flex_none().size(dot_size).child(halo).child(div().absolute().size(dot_size).rounded(px(999.)).bg(color));
    let said = SharedString::from(format!("{}: {title}. {}", t(cx, "desk-daemon"), detail.clone().unwrap_or_default()));
    div()
        .id("daemon-status")
        .role(Role::Status)
        .aria_label(said.clone())
        .tooltip(ui::tip(said))
        .flex()
        .flex_col()
        .gap(rems(0.1))
        .px(rems(0.6))
        .py(rems(0.45))
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.55))
                .child(dot)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(rems(size::BODY))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t_.text)
                        .truncate()
                        .child(title),
                )
                .children(actions),
        )
        .when_some(detail, |el, d| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(rems(0.35))
                    .pl(rems(1.15))
                    .text_size(rems(size::SMALL))
                    .text_color(t_.text_faint)
                    .child(icon("clock", 0.8, t_.text_faint))
                    .child(div().min_w(px(0.)).truncate().child(ui::capitalized(d))),
            )
        })
        .into_any_element()
}

// -- Job progress -------------------------------------------------------------------------------

/// A progress bar; without a known fraction it breathes, so that it does not look stuck.
pub fn progress_bar(fraction: Option<f64>, paused: bool, label: SharedString, cx: &App) -> AnyElement {
    let bar = ui::progress(fraction, label, cx);
    if fraction.is_none() && !paused && !cx.reduce_motion() {
        bar.with_animation("job-pulse", Animation::new(Duration::from_millis(1400)).repeat().with_easing(pulsating_between(0.35, 0.9)), |el, v| {
            el.opacity(v)
        })
        .into_any_element()
    } else {
        bar.into_any_element()
    }
}

/// The running job, with the real figures the engine reports, and pause and cancel when the
/// job can stop at a safe point.
pub fn job_progress(job: &Job, view: &View, cx: &App) -> impl IntoElement {
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let title = t(cx, &format!("desk-job-{}", job.kind.key()));
    let paused = job.cancel.is_paused();
    let cancelling = job.cancel.is_cancelled();
    let mut facts: Vec<SharedString> = Vec::new();
    let mut phase: Option<SharedString> = None;
    let mut current: Option<String> = None;
    let fraction = job.progress.as_ref().and_then(|p| p.percent()).map(|p| p / 100.0);
    if let Some(p) = &job.progress {
        phase = Some(i18n.id("phase", &p.phase.replace('.', "-")).into());
        if p.files_scanned > 0 {
            facts.push(f(cx, "desk-files-scanned", &[("count", p.files_scanned.into())]));
        }
        if p.files_processed > 0 {
            facts.push(f(cx, "desk-files-processed", &[("count", p.files_processed.into())]));
        }
        if p.bytes_processed > 0 {
            let amount = match p.bytes_total {
                Some(total) => format!("{} / {}", i18n.bytes(p.bytes_processed), i18n.bytes(total)),
                None => i18n.bytes(p.bytes_processed),
            };
            facts.push(amount.into());
        }
        if let Some(rate) = p.rate().filter(|r| *r > 0.0) {
            facts.push(f(cx, "desk-rate", &[("size", i18n.bytes(rate as u64).as_str().into())]));
        }
        if p.bytes_saved > 0 {
            facts.push(f(cx, "desk-saved-so-far", &[("size", i18n.bytes(p.bytes_saved).as_str().into())]));
        }
        if let Some(eta) = p.eta() {
            facts.push(f(cx, "progress-remaining", &[("time", i18n.duration(eta).as_str().into())]));
        }
        if p.warnings > 0 {
            facts.push(i18n.get("count-warnings", &[("count", p.warnings.into())]).into());
        }
        if p.errors > 0 {
            facts.push(f(cx, "desk-errors", &[("count", p.errors.into())]));
        }
        current = p.current.clone();
    }
    let status: SharedString = if cancelling {
        t(cx, "desk-cancelling")
    } else if paused {
        t(cx, "desk-job-paused")
    } else {
        phase.clone().unwrap_or_else(|| t(cx, "desk-starting"))
    };
    let bar = progress_bar(fraction, paused, title.clone(), cx);
    let interruptible = job.kind.interruptible() && !cancelling;
    let pause = view.act(|s, cx| s.toggle_job_pause(cx));
    let cancel = view.act(|s, cx| s.cancel_job(cx));
    div()
        .id("job")
        .role(Role::Status)
        .aria_label(SharedString::from(format!("{title}: {status}")))
        .flex()
        .flex_col()
        .gap(rems(0.5))
        .px(rems(1.6))
        .py(rems(0.9))
        .bg(t_.surface)
        .border_b_1()
        .border_color(t_.border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.75))
                .child(icon(if paused { "pause" } else { "bolt" }, 1.1, t_.accent_text))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(div().text_size(rems(size::SMALL)).text_color(t_.text_muted).child(status)),
                )
                .when_some(fraction, |el, fr| el.child(div().font_weight(FontWeight::SEMIBOLD).child(i18n.percent(fr * 100.0))))
                .when(interruptible, |el| {
                    el.child(
                        button("job-pause", t(cx, if paused { "desk-continue" } else { "desk-pause" }))
                            .icon(if paused { "play" } else { "pause" })
                            .on_click(pause),
                    )
                    .child(button("job-cancel", t(cx, "desk-cancel")).icon("close").ghost().on_click(cancel))
                }),
        )
        .child(bar)
        .when(!facts.is_empty(), |el| {
            el.child(
                div().flex().flex_wrap().gap_x(rems(1.2)).gap_y(rems(0.2)).text_size(rems(size::SMALL)).text_color(t_.text_muted).children(facts),
            )
        })
        .when_some(current, |el, c| el.child(div().text_size(rems(size::SMALL)).text_color(t_.text_faint).truncate().child(c)))
}

/// A new version, offered on every screen until it is installed or put off: install it in one
/// click where Slimmy can, or say how. Once installed, restart in one click.
fn update_bar(view: &View, cx: &App) -> Option<AnyElement> {
    let t_ = theme(cx).clone();
    let u = &view.s.update;
    let (text, actions): (SharedString, Vec<AnyElement>) = if let Some(version) = &u.installed {
        let restart = view.act_with_app(|_, cx| restart(cx));
        (
            f(cx, "desk-update-restart", &[("version", version.as_str().into())]),
            vec![
                button("update-restart", t(cx, "desk-restart"))
                    .primary()
                    .icon("refresh")
                    .disabled(view.s.busy())
                    .on_click(restart)
                    .into_any_element(),
            ],
        )
    } else {
        let release = view.s.available_update()?;
        if u.dismissed.as_deref() == Some(release.version.as_str()) {
            return None;
        }
        let version = release.version.clone();
        let later = view.act(move |s, cx| {
            s.update.dismissed = Some(version.clone());
            cx.notify();
        });
        let main = if u.installation.updates_itself() {
            let label = if u.installing {
                f(cx, "desk-update-installing", &[("version", release.version.as_str().into())])
            } else {
                f(cx, "desk-update-install", &[("version", release.version.as_str().into())])
            };
            let install = view.act(|s, cx| s.install_update(cx));
            button("update-now", label).primary().icon("bolt").disabled(u.installing || view.s.busy()).on_click(install)
        } else {
            let how = view.local(|r, cx| {
                r.ui.settings_section = "updates";
                r.go(Screen::Settings, cx);
            });
            button("update-how", t(cx, "desk-update-how")).primary().icon("external").on_click(how)
        };
        (
            f(cx, "desk-notice-update", &[("version", release.version.as_str().into())]),
            vec![
                main.into_any_element(),
                button("update-later", t(cx, "desk-update-later")).ghost().disabled(u.installing).on_click(later).into_any_element(),
            ],
        )
    };
    Some(
        div()
            .id("update-bar")
            .role(Role::Status)
            .aria_label(text.clone())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(rems(0.6))
            .px(rems(1.6))
            .py(rems(0.55))
            .bg(t_.info.bg)
            .border_b_1()
            .border_color(t_.border)
            .child(icon("bell", 1.0, t_.info.fg))
            .child(div().flex_1().min_w(rems(12.)).text_color(t_.text).child(text))
            .children(actions)
            .into_any_element(),
    )
}

/// Start the installed version again: this process lets go of its single-instance socket,
/// starts the new executable and quits.
pub fn restart(cx: &mut App) {
    crate::instance::release();
    if let Ok(exe) = std::env::current_exe() {
        // An executable replaced while running shows as "… (deleted)" on Linux.
        let path = exe.to_string_lossy().trim_end_matches(" (deleted)").to_string();
        let _ = std::process::Command::new(path).stdin(std::process::Stdio::null()).spawn();
    }
    cx.quit();
}

fn confirm_dialog(c: &Confirm, view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let action = c.action.clone();
    let root = view.root.clone();
    let root2 = view.root.clone();
    let go = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        root.update(cx, |r, cx| {
            r.confirm = None;
            cx.notify();
        });
        action(cx);
    };
    let close = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        root2.update(cx, |r, cx| {
            r.confirm = None;
            cx.notify();
        })
    };
    let confirm = button("confirm-yes", c.confirm.clone()).on_click(go);
    let confirm = if c.danger { confirm.danger() } else { confirm.primary() };
    div()
        .id("confirm-overlay")
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::black().opacity(0.45))
        .child(
            div()
                .id("confirm")
                .role(Role::AlertDialog)
                .aria_label(c.title.clone())
                .aria_description(c.body.clone())
                .flex()
                .flex_col()
                .gap(rems(0.9))
                .w(rems(30.))
                .max_w(relative(0.9))
                .p(rems(1.4))
                .rounded(px(12.))
                .bg(t_.surface)
                .border_1()
                .border_color(t_.border_strong)
                .shadow_lg()
                .child(ui::heading(c.title.clone(), 2, cx))
                .child(div().id("confirm-body").max_h(rems(17.)).overflow_y_scroll().child(ui::muted(c.body.clone(), cx)))
                .child(div().flex().justify_end().gap(rems(0.5)).child(button("confirm-no", t(cx, "desk-cancel")).on_click(close)).child(confirm)),
        )
        .into_any_element()
}

/// A finished job's outcome, in words, for the dashboard and the onboarding.
pub fn outcome(view: &View, cx: &App) -> Option<AnyElement> {
    let last = view.s.last.as_ref()?;
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let took = i18n.duration(last.duration);
    let (tone, glyph, title, body): (_, _, SharedString, Option<SharedString>) = match &last.finished {
        Finished::Scan(report, _) => (
            if report.completed { t_.success } else { t_.warning },
            if report.completed { "check" } else { "alert" },
            t(cx, if report.completed { "desk-scan-done" } else { "desk-scan-partial" }),
            Some(f(
                cx,
                "desk-scan-done-detail",
                &[
                    ("projects", (report.projects.len() as u64).into()),
                    ("size", i18n.bytes(report.totals.physical).as_str().into()),
                    ("time", took.as_str().into()),
                ],
            )),
        ),
        Finished::Plan(_) | Finished::FixAccess(..) => return None,
        Finished::Optimize(report) => {
            let saved = report.saved_compression + report.saved_dedup;
            let failed = report.failed();
            (
                if failed == 0 { t_.success } else { t_.warning },
                if failed == 0 { "check" } else { "alert" },
                if failed == 0 { t(cx, "desk-optimize-done") } else { t(cx, "desk-optimize-partial") },
                Some(f(
                    cx,
                    // "Freed 0 B" beside a saving reads as if nothing happened.
                    if report.freed_cleanup == 0 { "desk-optimize-saved-detail" } else { "desk-optimize-done-detail" },
                    &[
                        ("saved", i18n.bytes(saved).as_str().into()),
                        ("freed", i18n.bytes(report.freed_cleanup).as_str().into()),
                        ("failed", (failed as u64).into()),
                        ("time", took.as_str().into()),
                    ],
                )),
            )
        }
        Finished::Restore(results) => {
            let failed = results.iter().filter(|(_, r)| r.is_err()).count();
            let errors: Vec<String> = results.iter().filter_map(|(p, r)| r.as_ref().err().map(|e| format!("{}: {e}", view.show_path(p)))).collect();
            (
                if failed == 0 { t_.success } else { t_.danger },
                if failed == 0 { "undo" } else { "alert" },
                f(cx, "desk-restore-done", &[("count", ((results.len() - failed) as u64).into())]),
                (!errors.is_empty()).then(|| errors.join("\n").into()),
            )
        }
        Finished::Repair(results, detached) => {
            let failed: Vec<String> = results.iter().filter_map(|(p, r)| r.as_ref().err().map(|e| format!("{}: {e}", view.show_path(p)))).collect();
            let fine = results.len() - failed.len();
            (
                if failed.is_empty() { t_.success } else { t_.danger },
                if failed.is_empty() { "check" } else { "alert" },
                if let [(path, Ok("exported"))] = results.as_slice() {
                    f(cx, "guided-exported", &[("path", view.show_path(path).as_str().into())])
                } else if results.is_empty() {
                    t(cx, if detached.is_empty() { "repair-nothing" } else { "guided-title" })
                } else {
                    f(cx, "desk-repair-done", &[("count", (fine as u64).into())])
                },
                (!failed.is_empty()).then(|| failed.join("\n").into()),
            )
        }
        Finished::Compact(results) => {
            let (title, failed) = compacted(results, |p| view.show_path(p), cx);
            (if failed.is_some() { t_.warning } else { t_.success }, if failed.is_some() { "alert" } else { "check" }, title, failed)
        }
        Finished::Verify(results) => {
            let damaged: Vec<String> = results
                .iter()
                .filter_map(|(p, r)| match r {
                    Ok(files) if files.is_empty() => None,
                    Ok(files) => Some(format!("{}: {}", view.show_path(p), files.join(", "))),
                    Err(e) => Some(format!("{}: {e}", view.show_path(p))),
                })
                .collect();
            (
                if damaged.is_empty() { t_.success } else { t_.danger },
                if damaged.is_empty() { "shield" } else { "alert" },
                if damaged.is_empty() { f(cx, "desk-verify-ok", &[("count", (results.len() as u64).into())]) } else { t(cx, "desk-verify-damaged") },
                (!damaged.is_empty()).then(|| damaged.join("\n").into()),
            )
        }
        Finished::Docker(_) => return None,
        Finished::Trim(announced) => (t_.success, "check", f(cx, "disk-trim-done", &[("size", i18n.bytes(*announced).as_str().into())]), None),
        Finished::DockerCleanup { removed, refused, freed } => (
            t_.success,
            "check",
            f(cx, "desk-docker-cleaned", &[("count", (*removed as u64).into()), ("size", i18n.bytes(*freed).as_str().into())]),
            (*refused > 0).then(|| f(cx, "desk-docker-refused", &[("count", (*refused as u64).into())])),
        ),
        Finished::DockerCachePrune { freed } => {
            (t_.success, "check", f(cx, "desk-docker-cache-pruned", &[("size", i18n.bytes(*freed).as_str().into())]), None)
        }
        Finished::Cancelled => (t_.neutral, "close", t(cx, "desk-cancelled"), Some(t(cx, "desk-cancelled-detail"))),
        Finished::Failed(e) => (t_.danger, "alert", t(cx, &format!("desk-job-{}-failed", last.kind.key())), Some(error_text(e, cx))),
    };
    // What the space given back means for each disk, measured.
    let disks = match (&last.finished, view.s.data.as_ref()) {
        (Finished::Optimize(report), Some(data)) => crate::state::disk_effects(
            &data.volumes,
            report.results.iter().filter_map(|r| view.s.applied_paths.get(&r.action).map(|p| (p.as_path(), r.saved()))),
            true,
        ),
        _ => Vec::new(),
    };
    Some(
        div()
            .id("outcome")
            .role(Role::Status)
            .aria_label(title.clone())
            .flex()
            .flex_col()
            .gap(rems(1.))
            .child(ui::notice(tone, glyph, title, body, cx))
            .children(ui::disk_effects(&disks, cx))
            .into_any_element(),
    )
}

/// An error in words, with its hint when there is one.
pub fn error_text(e: &slimmy_core::Error, cx: &App) -> SharedString {
    let i18n = i18n(cx);
    let code = e.code();
    let mut text = format!("{} {e}", i18n.id("error", code));
    if i18n.has(&format!("hint-{code}")) {
        text.push('\n');
        text.push_str(&i18n.t(&format!("hint-{code}")));
    }
    text.into()
}

/// The toggled state for a boolean, for accessible checkable rows.
pub fn toggled(on: bool) -> Toggled {
    if on { Toggled::True } else { Toggled::False }
}

/// What a compaction gave back, and the folders it could not deal with.
pub fn compacted(
    results: &[(std::path::PathBuf, Result<u64, String>)],
    show: impl Fn(&std::path::Path) -> String,
    cx: &App,
) -> (SharedString, Option<SharedString>) {
    let given_back: u64 = results.iter().filter_map(|(_, r)| r.as_ref().ok()).sum();
    let failed: Vec<String> = results.iter().filter_map(|(p, r)| r.as_ref().err().map(|e| format!("{}: {e}", show(p)))).collect();
    let title = if given_back > 0 {
        f(cx, "desk-compact-done", &[("size", i18n(cx).bytes(given_back).as_str().into())])
    } else {
        t(cx, "desk-compact-nothing")
    };
    (title, (!failed.is_empty()).then(|| failed.join("\n").into()))
}
