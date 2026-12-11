//! `slimmy-desktop`: Slimmy's native desktop application.
//!
//! Options: `--background` starts in the system tray without opening the window (used when
//! the desktop starts with the session); `--onboarding` shows the first-run guide again.

mod app;
mod assets;
mod chrome;
mod input;
mod instance;
mod notify;
mod onboarding;
mod screens;
mod state;
mod theme;
mod toast;
mod tray;
mod ui;

use gpui::{App, AppContext, QuitMode};
use slimmy_core::Config;
use slimmy_engine::Layout;
use slimmy_i18n::I18n;
use state::Tr;
use std::path::PathBuf;
use std::sync::Arc;

/// A program installed next to this one, or found on `PATH`.
pub fn sibling(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&file)))
        .filter(|p| p.is_file())
        .or_else(|| slimmy_platform::which(name))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("slimmy-desktop {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("slimmy-desktop {}\n\nUsage: slimmy-desktop [--background] [--onboarding]", env!("CARGO_PKG_VERSION"));
        return;
    }
    let background = args.iter().any(|a| a == "--background");
    let onboarding = args.iter().any(|a| a == "--onboarding");
    // Already running: show that one. A start with the session (--background) has nothing
    // to show and simply ends.
    let running = if background {
        instance::running()
    } else {
        instance::forward(if onboarding { instance::Request::Onboarding } else { instance::Request::Open })
    };
    if running {
        return;
    }
    let config = Config::load_from(&Layout::user().config_file).unwrap_or_default();
    let wanted = std::env::var("SLIMMY_LANG").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| config.general.language.clone());
    let language = slimmy_i18n::resolve(&wanted);

    gpui_platform::application().with_assets(assets::Assets).run(move |cx: &mut App| {
        cx.set_global(Tr(Arc::new(I18n::new(language))));
        if let Err(e) = cx.text_system().add_fonts(assets::FONTS.iter().map(|font| std::borrow::Cow::Borrowed(*font)).collect()) {
            eprintln!("slimmy-desktop: the interface font could not be loaded ({e}); using the system's");
        }
        let mode = theme::Mode::parse(&config.appearance.theme);
        cx.set_global(theme::Theme::for_appearance(mode, cx.window_appearance()));
        cx.set_reduce_motion(config.appearance.reduce_motion);
        input::bind_keys(cx);
        app::bind_keys(cx);
        let state = state::create(cx);
        let in_tray = config.appearance.tray_icon && tray::start(state.clone(), cx);
        // What closing the window does is decided when it happens (the setting may change
        // meanwhile): see `app::last_window_closed`.
        cx.set_quit_mode(QuitMode::Explicit);
        {
            let state = state.clone();
            cx.on_window_closed(move |cx, _| {
                if cx.windows().is_empty() {
                    app::last_window_closed(&state, in_tray, cx);
                }
            })
            .detach();
        }
        // Later starts open this application's window.
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<instance::Request>();
        instance::listen(move |request| {
            let _ = tx.unbounded_send(request);
        });
        {
            let state = state.clone();
            cx.spawn(async move |cx| {
                use futures::StreamExt;
                while let Some(request) = rx.next().await {
                    let state = state.clone();
                    cx.update(|cx| {
                        state.update(cx, |s, _| s.quit_when_idle = false);
                        app::open(state, request == instance::Request::Onboarding, cx);
                    });
                }
            })
            .detach();
        }
        if !background || !in_tray {
            app::open(state, onboarding || !config.general.onboarded, cx);
        }
        let _ = cx.new(|_| ());
    });
}
