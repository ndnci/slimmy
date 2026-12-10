//! `slimmy-desktop`: Slimmy's native desktop application.
//!
//! Options: `--background` starts in the system tray without opening the window (used when
//! the desktop starts with the session); `--onboarding` shows the first-run guide again.

mod app;
mod assets;
mod input;
mod notify;
mod onboarding;
mod screens;
mod state;
mod theme;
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
        // With a tray icon, closing the window keeps the application (and its icon) alive;
        // "Quit" in the tray menu ends it. Without one, closing the window quits.
        cx.set_quit_mode(if in_tray { QuitMode::Explicit } else { QuitMode::LastWindowClosed });
        if !background || !in_tray {
            app::open(state, onboarding || !config.general.onboarded, cx);
        }
        let _ = cx.new(|_| ());
    });
}
