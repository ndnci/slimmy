//! The icon in the system tray, with its quick menu.
//!
//! Linux: a StatusNotifierItem over D-Bus (KDE, XFCE, Cinnamon, MATE, Budgie, and GNOME with
//! the AppIndicator extension). When no tray host is running, `start` returns false and the
//! desktop behaves as an ordinary window: closing it quits. Slimmy never installs a shell
//! extension. Other platforms have no tray yet.
//!
//! Quitting the desktop from here never stops the daemon.

use gpui::App;

/// Whether a tray icon is shown in this session.
pub struct TrayShown(pub bool);
impl gpui::Global for TrayShown {}

pub fn shown(cx: &App) -> bool {
    cx.try_global::<TrayShown>().is_some_and(|t| t.0)
}

#[cfg(not(target_os = "linux"))]
pub fn start(_state: gpui::Entity<crate::state::AppState>, cx: &mut App) -> bool {
    cx.set_global(TrayShown(false));
    false
}

#[cfg(target_os = "linux")]
pub use linux::start;

#[cfg(target_os = "linux")]
mod linux {
    use super::TrayShown;
    use crate::state::{AppState, Daemon, Screen, i18n};
    use futures::StreamExt;
    use futures::channel::mpsc::{UnboundedSender, unbounded};
    use gpui::{App, Entity};
    use ksni::blocking::TrayMethods;
    use ksni::menu::{MenuItem, StandardItem};

    #[derive(Debug, Clone, Copy)]
    enum Command {
        Open,
        Scan,
        Pause,
        Resume,
        Settings,
        Update,
        Quit,
    }

    /// What the menu shows, already in the user's language.
    #[derive(Debug, Clone, PartialEq, Default)]
    struct Texts {
        tooltip: String,
        open: String,
        saved: String,
        daemon: String,
        progress: Option<String>,
        scan: String,
        pause: Option<String>,
        resume: Option<String>,
        settings: String,
        quit: String,
        busy: bool,
        /// A new version: what the menu item says.
        update: Option<String>,
    }

    struct Tray {
        tx: UnboundedSender<Command>,
        texts: Texts,
        icons: Vec<ksni::Icon>,
        /// The same icons with a dot: a new version is waiting.
        badged: Vec<ksni::Icon>,
    }

    impl Tray {
        fn item(&self, label: &str, enabled: bool, command: Option<Command>) -> MenuItem<Self> {
            let tx = self.tx.clone();
            StandardItem {
                label: label.replace('_', "__"),
                enabled,
                activate: Box::new(move |_: &mut Self| {
                    if let Some(c) = command {
                        let _ = tx.unbounded_send(c);
                    }
                }),
                ..Default::default()
            }
            .into()
        }
    }

    impl ksni::Tray for Tray {
        fn id(&self) -> String {
            "slimmy".into()
        }

        fn title(&self) -> String {
            "Slimmy".into()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            if self.texts.update.is_some() { self.badged.clone() } else { self.icons.clone() }
        }

        fn status(&self) -> ksni::Status {
            if self.texts.update.is_some() { ksni::Status::NeedsAttention } else { ksni::Status::Active }
        }

        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip { title: "Slimmy".into(), description: self.texts.tooltip.clone(), ..Default::default() }
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            let _ = self.tx.unbounded_send(Command::Open);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            let t = &self.texts;
            let mut items = vec![self.item(&t.open, true, Some(Command::Open))];
            if let Some(update) = &t.update {
                items.push(self.item(update, !t.busy, Some(Command::Update)));
            }
            items.extend([MenuItem::Separator, self.item(&t.saved, false, None), self.item(&t.daemon, false, None)]);
            if let Some(progress) = &t.progress {
                items.push(self.item(progress, false, None));
            }
            items.push(MenuItem::Separator);
            items.push(self.item(&t.scan, !t.busy, Some(Command::Scan)));
            if let Some(pause) = &t.pause {
                items.push(self.item(pause, true, Some(Command::Pause)));
            }
            if let Some(resume) = &t.resume {
                items.push(self.item(resume, true, Some(Command::Resume)));
            }
            items.push(self.item(&t.settings, true, Some(Command::Settings)));
            items.push(MenuItem::Separator);
            items.push(self.item(&t.quit, true, Some(Command::Quit)));
            items
        }
    }

    /// The pixmaps the tray host picks from, in ARGB32, network byte order. `badge` adds a dot
    /// in the top right corner, in the accent colour with a white ring.
    fn icons(badge: bool) -> Vec<ksni::Icon> {
        [22u32, 32, 48, 64]
            .iter()
            .filter_map(|&size| {
                let mut rgba = crate::assets::rasterize(crate::assets::MARK, size)?;
                if badge {
                    let s = size as f32;
                    let (cx, cy, r) = (s * 0.78, s * 0.22, s * 0.22);
                    for y in 0..size {
                        for x in 0..size {
                            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                            let colour = if d <= r * 0.72 {
                                [0xE1, 0x1D, 0x48, 0xFF]
                            } else if d <= r {
                                [0xFF, 0xFF, 0xFF, 0xFF]
                            } else {
                                continue;
                            };
                            let i = ((y * size + x) * 4) as usize;
                            rgba[i..i + 4].copy_from_slice(&colour);
                        }
                    }
                }
                let data = rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[3], p[0], p[1], p[2]]).collect();
                Some(ksni::Icon { width: size as i32, height: size as i32, data })
            })
            .collect()
    }

    fn texts(state: &AppState, cx: &App) -> Texts {
        let i18n = i18n(cx);
        let t = |key: &str| i18n.t(key);
        let saved = state.data.as_ref().map_or(0, |d| d.saved());
        let (daemon, paused) = match state.data.as_ref().map(|d| (&d.daemon, d.paused())) {
            Some((Daemon::Running(_), true)) => (t("desk-daemon-paused"), true),
            Some((Daemon::Running(s), false)) if s.job.is_some() => (t("desk-daemon-working"), false),
            Some((Daemon::Running(_), false)) => (t("desk-daemon-active"), false),
            Some((Daemon::NotRunning, p)) => (t("desk-daemon-off"), p),
            None => (t("desk-loading"), false),
        };
        let job = state.job.as_ref();
        let progress = job.map(|j| {
            let name = t(&format!("desk-job-{}", j.kind.key()));
            match j.progress.as_ref().and_then(|p| p.percent()) {
                Some(p) => format!("{name} — {}", i18n.percent(p)),
                None => format!("{name}…"),
            }
        });
        let interruptible = job.is_some_and(|j| j.kind.interruptible() && !j.cancel.is_cancelled());
        let job_paused = job.is_some_and(|j| j.cancel.is_paused());
        let (pause, resume) = if interruptible {
            if job_paused { (None, Some(t("desk-tray-resume-job"))) } else { (Some(t("desk-tray-pause-job")), None) }
        } else if paused {
            (None, Some(t("desk-resume")))
        } else {
            (Some(t("desk-pause-hour")), None)
        };
        let saved_text = i18n.get("desk-tray-saved", &[("size", i18n.bytes(saved).as_str().into())]);
        Texts {
            tooltip: format!("{saved_text}\n{daemon}"),
            open: t("desk-tray-open"),
            saved: saved_text,
            daemon: format!("{}: {daemon}", t("desk-daemon")),
            progress,
            scan: t("desk-tray-scan"),
            pause,
            resume,
            settings: t("desk-nav-settings"),
            quit: t("desk-tray-quit"),
            busy: job.is_some(),
            update: state.available_update().map(|r| {
                let key = if state.update.installation.updates_itself() { "desk-update-install" } else { "desk-notice-update" };
                i18n.get(key, &[("version", r.version.as_str().into())])
            }),
        }
    }

    fn run(command: Command, state: &Entity<AppState>, cx: &mut App) {
        match command {
            Command::Open => crate::app::open(state.clone(), false, cx),
            Command::Settings => {
                state.update(cx, |s, cx| {
                    s.screen = Screen::Settings;
                    cx.notify();
                });
                crate::app::open(state.clone(), false, cx);
            }
            Command::Scan => {
                state.update(cx, |s, cx| s.scan(slimmy_core::model::ScanMode::Quick, Vec::new(), cx));
                crate::app::open(state.clone(), false, cx);
            }
            Command::Pause | Command::Resume => state.update(cx, |s, cx| {
                let local = s.job.as_ref().is_some_and(|j| j.kind.interruptible());
                match (local, command) {
                    (true, _) => s.toggle_job_pause(cx),
                    (false, Command::Pause) => s.pause_automation(Some(60), cx),
                    (false, _) => s.resume_automation(cx),
                }
            }),
            Command::Update => {
                // Where Slimmy can install it, the menu item installs it; the window shows how it goes.
                state.update(cx, |s, cx| {
                    if s.update.installation.updates_itself() {
                        s.install_update(cx);
                    } else {
                        s.screen = Screen::Settings;
                        cx.notify();
                    }
                });
                crate::app::open(state.clone(), false, cx);
            }
            Command::Quit => cx.quit(),
        }
    }

    pub fn start(state: Entity<AppState>, cx: &mut App) -> bool {
        let (tx, mut rx) = unbounded();
        let tray = Tray { tx, texts: texts(state.read(cx), cx), icons: icons(false), badged: icons(true) };
        let handle = match tray.spawn() {
            Ok(handle) => handle,
            Err(_) => {
                // Most often: no StatusNotifierItem host (GNOME without the AppIndicator
                // extension). The window then stays the way in, and Settings says why.
                cx.set_global(TrayShown(false));
                return false;
            }
        };
        cx.set_global(TrayShown(true));
        let commands = state.clone();
        cx.spawn(async move |cx| {
            while let Some(command) = rx.next().await {
                cx.update(|cx| run(command, &commands, cx));
            }
        })
        .detach();
        let mut last = Texts::default();
        cx.observe(&state, move |state, cx| {
            let now = texts(state.read(cx), cx);
            if now != last {
                last = now.clone();
                handle.update(|tray| tray.texts = now);
            }
        })
        .detach();
        true
    }
}
