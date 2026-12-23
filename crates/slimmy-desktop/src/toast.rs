//! Toasts: short messages at the bottom right of the window, over the content.
//!
//! The running job is always the first, with its progress, and turns into its result when it
//! ends; quick actions, waits and errors come after. Each can be closed. Information goes away
//! by itself after a few seconds (not while the pointer rests on it); errors and toasts that
//! offer something to do stay until they are closed or acted on. Toasts of the same kind
//! replace each other, and repeated ones count up instead of piling up.

use crate::app::View;
use crate::state::{AppState, Finished, JobKind, Last, f, i18n, t};
use crate::theme::Tone;
use crate::ui::{self, button, icon, icon_button, size, theme};
use gpui::{AnyElement, App, Context, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*, px, rems};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How long information stays on screen.
pub const SHOWN_FOR: Duration = Duration::from_secs(6);

pub type Act = Rc<dyn Fn(&mut AppState, &mut Context<AppState>)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Success,
    Warning,
    Danger,
    Neutral,
}

impl Level {
    pub fn tone(self, cx: &App) -> Tone {
        let t = theme(cx);
        match self {
            Level::Success => t.success,
            Level::Warning => t.warning,
            Level::Danger => t.danger,
            Level::Neutral => t.neutral,
        }
    }
}

#[derive(Clone)]
pub struct ToastAction {
    pub label: SharedString,
    pub icon: Option<&'static str>,
    pub primary: bool,
    pub act: Act,
}

#[derive(Clone)]
pub struct Toast {
    pub id: u64,
    /// Toasts with the same key replace each other.
    pub key: SharedString,
    pub level: Level,
    pub icon: &'static str,
    pub title: SharedString,
    pub body: Option<SharedString>,
    /// How many times the same message came, while it was on screen.
    pub count: u32,
    pub actions: Vec<ToastAction>,
    /// Stays until closed or acted on.
    pub sticky: bool,
    pub shown_at: Instant,
    pub hovered: bool,
}

impl Toast {
    pub fn new(key: impl Into<SharedString>, level: Level, icon: &'static str, title: impl Into<SharedString>) -> Toast {
        Toast {
            id: 0,
            key: key.into(),
            level,
            icon,
            title: title.into(),
            body: None,
            count: 1,
            actions: Vec::new(),
            // Errors stay: they are read, not glanced at.
            sticky: level == Level::Danger,
            shown_at: Instant::now(),
            hovered: false,
        }
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Toast {
        self.body = Some(body.into());
        self
    }

    pub fn maybe_body(mut self, body: Option<SharedString>) -> Toast {
        self.body = body;
        self
    }

    /// Something to do from the toast; the toast closes once it is done. A toast that offers
    /// something stays until then.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        icon: &'static str,
        primary: bool,
        act: impl Fn(&mut AppState, &mut Context<AppState>) + 'static,
    ) -> Toast {
        self.actions.push(ToastAction { label: label.into(), icon: Some(icon), primary, act: Rc::new(act) });
        self.sticky = true;
        self
    }
}

impl AppState {
    /// Show `toast`, replacing the one with the same key (and counting it when it says the
    /// same thing again).
    pub fn toast(&mut self, mut toast: Toast, cx: &mut Context<AppState>) {
        toast.shown_at = Instant::now();
        if let Some(existing) = self.toasts.iter_mut().find(|t| t.key == toast.key) {
            toast.id = existing.id;
            toast.count = if existing.title == toast.title && existing.body == toast.body { existing.count + 1 } else { 1 };
            toast.hovered = existing.hovered;
            *existing = toast.clone();
        } else {
            self.next_toast += 1;
            toast.id = self.next_toast;
            self.toasts.push(toast.clone());
            // A handful at most: the oldest information goes first.
            while self.toasts.len() > 4 {
                let Some(i) = self.toasts.iter().position(|t| !t.sticky).or(Some(0)) else { break };
                self.toasts.remove(i);
            }
        }
        if !toast.sticky {
            self.expire_later(toast.id, toast.shown_at, cx);
        }
        cx.notify();
    }

    fn expire_later(&self, id: u64, shown_at: Instant, cx: &mut Context<AppState>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(SHOWN_FOR).await;
                let again = this
                    .update(cx, |s, cx| {
                        let Some(i) = s.toasts.iter().position(|t| t.id == id && t.shown_at == shown_at) else { return false };
                        if s.toasts[i].hovered || s.toasts[i].sticky {
                            return !s.toasts[i].sticky;
                        }
                        s.toasts.remove(i);
                        cx.notify();
                        false
                    })
                    .unwrap_or(false);
                if !again {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<AppState>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    /// Close the toasts whose key starts with `prefix`: their reason is gone.
    pub fn drop_toasts(&mut self, prefix: &str, cx: &mut Context<AppState>) {
        let before = self.toasts.len();
        self.toasts.retain(|t| !t.key.starts_with(prefix));
        if self.toasts.len() != before {
            cx.notify();
        }
    }
}

/// What a finished job says, with what can be done next.
pub fn result(last: &Last, state: &AppState, cx: &App) -> Option<Toast> {
    let i18n = i18n(cx);
    let took = i18n.duration(last.duration);
    let toast = match &last.finished {
        Finished::Scan(report, plan) => {
            let savings: u64 = plan.actions.iter().filter(|a| a.selected).map(|a| a.estimated_savings).sum();
            let toast = Toast::new(
                "job",
                if report.completed { Level::Success } else { Level::Warning },
                if report.completed { "check" } else { "alert" },
                t(cx, if report.completed { "desk-scan-done" } else { "desk-scan-partial" }),
            )
            .body(f(
                cx,
                "desk-scan-done-detail",
                &[
                    ("projects", (report.projects.len() as u64).into()),
                    ("size", i18n.bytes(report.totals.physical).as_str().into()),
                    ("time", took.as_str().into()),
                ],
            ));
            if savings > 0 || plan.actions.iter().any(|a| !a.selected) {
                toast.action(t(cx, "desk-review-and-optimize"), "bolt", true, |s, cx| s.open_review(cx))
            } else {
                toast
            }
        }
        Finished::Plan(_) | Finished::Docker(_) => return None,
        Finished::Optimize(report) => {
            let saved = report.saved_compression + report.saved_dedup;
            let failed = report.failed();
            let toast = Toast::new(
                "job",
                if failed == 0 { Level::Success } else { Level::Warning },
                if failed == 0 { "check" } else { "alert" },
                if failed == 0 { t(cx, "desk-optimize-done") } else { t(cx, "desk-optimize-partial") },
            )
            .body(f(
                cx,
                if report.freed_cleanup == 0 { "desk-optimize-saved-detail" } else { "desk-optimize-done-detail" },
                &[
                    ("saved", i18n.bytes(saved).as_str().into()),
                    ("freed", i18n.bytes(report.freed_cleanup).as_str().into()),
                    ("failed", (failed as u64).into()),
                    ("time", took.as_str().into()),
                ],
            ));
            // The folders this run could not move because another user owns part of them (the
            // history is read again only after this).
            let blocked: Vec<std::path::PathBuf> = report
                .results
                .iter()
                .filter(|r| matches!(&r.outcome, slimmy_core::plan::Outcome::Failed { error } if error.code == "permission-denied"))
                .filter(|r| matches!(r.kind.as_str(), "adopt-into-store" | "clean-directory" | "compress-native"))
                .filter_map(|r| state.applied_paths.get(&r.action).cloned())
                .collect();
            if !blocked.is_empty() {
                toast.action(f(cx, "desk-fix-all", &[("count", (blocked.len() as u64).into())]), "lock", true, move |s, cx| {
                    s.fix_access(blocked.clone(), cx)
                })
            } else if failed > 0 {
                toast.action(t(cx, "desk-open-activity"), "activity", false, |s, cx| {
                    s.screen = crate::state::Screen::Activity;
                    cx.notify();
                })
            } else {
                toast
            }
        }
        Finished::FixAccess(report, paths) => {
            let fixed = report.fixed();
            let failed = report.failed();
            let toast = Toast::new(
                "job",
                if failed == 0 { Level::Success } else { Level::Warning },
                if failed == 0 { "check" } else { "alert" },
                f(cx, "desk-fixed", &[("count", (fixed as u64).into())]),
            )
            .maybe_body((report.fixed_with_password > 0).then(|| f(cx, "desk-fixed-password", &[("count", report.fixed_with_password.into())])));
            let paths = paths.clone();
            if fixed > 0 { toast.action(t(cx, "desk-optimize-them"), "bolt", true, move |s, cx| s.review_paths(paths.clone(), cx)) } else { toast }
        }
        Finished::Restore(results) => {
            let failed = results.iter().filter(|(_, r)| r.is_err()).count();
            let errors: Vec<String> = results.iter().filter_map(|(p, r)| r.as_ref().err().map(|e| format!("{}: {e}", state.show(p)))).collect();
            Toast::new(
                "job",
                if failed == 0 { Level::Success } else { Level::Danger },
                if failed == 0 { "undo" } else { "alert" },
                f(cx, "desk-restore-done", &[("count", ((results.len() - failed) as u64).into())]),
            )
            .maybe_body((!errors.is_empty()).then(|| errors.join("\n").into()))
        }
        Finished::Repair(results, detached) => {
            let failed: Vec<String> = results.iter().filter_map(|(p, r)| r.as_ref().err().map(|e| format!("{}: {e}", state.show(p)))).collect();
            let fine = results.len() - failed.len();
            Toast::new(
                "job",
                if failed.is_empty() { Level::Success } else { Level::Danger },
                if failed.is_empty() { "check" } else { "alert" },
                if let [(path, Ok("exported"))] = results.as_slice() {
                    f(cx, "guided-exported", &[("path", state.show(path).as_str().into())])
                } else if results.is_empty() {
                    t(cx, if detached.is_empty() { "repair-nothing" } else { "guided-title" })
                } else {
                    f(cx, "desk-repair-done", &[("count", (fine as u64).into())])
                },
            )
            .maybe_body((!failed.is_empty()).then(|| failed.join("\n").into()))
        }
        Finished::Compact(results) => {
            let (title, failed) = crate::app::compacted(results, |p| state.show(p), cx);
            let level = if failed.is_some() { Level::Warning } else { Level::Success };
            Toast::new("job", level, if failed.is_some() { "alert" } else { "check" }, title).maybe_body(failed)
        }
        Finished::Verify(results) => {
            let damaged: Vec<String> = results
                .iter()
                .filter_map(|(p, r)| match r {
                    Ok(files) if files.is_empty() => None,
                    Ok(files) => Some(format!("{}: {}", state.show(p), files.join(", "))),
                    Err(e) => Some(format!("{}: {e}", state.show(p))),
                })
                .collect();
            Toast::new(
                "job",
                if damaged.is_empty() { Level::Success } else { Level::Danger },
                if damaged.is_empty() { "shield" } else { "alert" },
                if damaged.is_empty() { f(cx, "desk-verify-ok", &[("count", (results.len() as u64).into())]) } else { t(cx, "desk-verify-damaged") },
            )
            .maybe_body((!damaged.is_empty()).then(|| damaged.join("\n").into()))
        }
        Finished::Trim(announced) => {
            Toast::new("job", Level::Success, "check", f(cx, "disk-trim-done", &[("size", i18n.bytes(*announced).as_str().into())]))
        }
        Finished::DockerCleanup { removed, refused, freed } => Toast::new(
            "job",
            Level::Success,
            "check",
            f(cx, "desk-docker-cleaned", &[("count", (*removed as u64).into()), ("size", i18n.bytes(*freed).as_str().into())]),
        )
        .maybe_body((*refused > 0).then(|| f(cx, "desk-docker-refused", &[("count", (*refused as u64).into())]))),
        Finished::DockerCachePrune { freed } => {
            Toast::new("job", Level::Success, "check", f(cx, "desk-docker-cache-pruned", &[("size", i18n.bytes(*freed).as_str().into())]))
        }
        Finished::Cancelled => Toast::new("job", Level::Neutral, "close", t(cx, "desk-cancelled")).body(t(cx, "desk-cancelled-detail")),
        Finished::Failed(e) => {
            // Busy: another Slimmy operation held the lock; it goes away when that one ends.
            let key = if e.code() == "busy" { "busy" } else { "job" };
            let kind = last.kind.clone();
            let toast =
                Toast::new(key, Level::Danger, "alert", t(cx, &format!("desk-job-{}-failed", last.kind.key()))).body(crate::app::error_text(e, cx));
            if matches!(kind, JobKind::Scan | JobKind::Optimize) {
                toast.action(t(cx, "desk-retry"), "refresh", false, move |s, cx| match kind {
                    JobKind::Scan => s.scan_again(cx),
                    _ => s.open_review(cx),
                })
            } else {
                toast
            }
        }
    };
    Some(toast)
}

/// The stack of toasts, bottom right: the job first, then the others, newest at the bottom.
pub fn stack(view: &View, cx: &App) -> Option<AnyElement> {
    let mut items: Vec<AnyElement> = Vec::new();
    if let Some(job) = &view.s.job {
        items.push(job_toast(job, view, cx));
    }
    if let Some(queued) = &view.s.queued {
        items.push(waiting_toast(&queued.kind, view, cx));
    }
    if view.s.job.is_none()
        && let Some(daemon) = daemon_toast(view, cx)
    {
        items.push(daemon);
    }
    items.extend(view.s.toasts.iter().map(|toast| card(toast, view, cx)));
    if items.is_empty() {
        return None;
    }
    Some(
        div()
            .id("toasts")
            .role(Role::Log)
            .aria_label(t(cx, "desk-notifications"))
            .absolute()
            .bottom(rems(1.))
            .right(rems(1.2))
            .w(rems(25.))
            .max_w(gpui::relative(0.9))
            .flex()
            .flex_col()
            .gap(rems(0.6))
            .children(items)
            .into_any_element(),
    )
}

fn frame(id: SharedString, cx: &App) -> gpui::Stateful<gpui::Div> {
    let t_ = theme(cx);
    div()
        .id(id)
        .occlude()
        .flex()
        .flex_col()
        .gap(rems(0.5))
        .p(rems(0.85))
        .rounded(px(10.))
        .bg(t_.surface)
        .border_1()
        .border_color(t_.border_strong)
        .shadow_lg()
}

fn card(toast: &Toast, view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let tone = toast.level.tone(cx);
    let id = toast.id;
    let state = view.state.clone();
    let close = view.act(move |s, cx| s.dismiss_toast(id, cx));
    let title: SharedString = if toast.count > 1 { format!("{} ({})", toast.title, toast.count).into() } else { toast.title.clone() };
    let actions = toast.actions.iter().enumerate().map(|(i, a)| {
        let act = a.act.clone();
        let run = view.act(move |s, cx| {
            s.dismiss_toast(id, cx);
            act(s, cx);
        });
        let b = button(SharedString::from(format!("toast-{id}-{i}")), a.label.clone()).on_click(run);
        let b = if a.primary { b.primary() } else { b };
        match a.icon {
            Some(name) => b.icon(name).into_any_element(),
            None => b.into_any_element(),
        }
    });
    frame(SharedString::from(format!("toast-{id}")), cx)
        .role(if toast.level == Level::Danger { Role::Alert } else { Role::Status })
        .aria_label(title.clone())
        .on_hover(move |hovered, _, cx| {
            let hovered = *hovered;
            state.update(cx, |s, _| {
                if let Some(t) = s.toasts.iter_mut().find(|t| t.id == id) {
                    t.hovered = hovered;
                }
            })
        })
        .child(
            div()
                .flex()
                .items_start()
                .gap(rems(0.6))
                .child(div().mt(rems(0.1)).child(icon(toast.icon, 1.1, tone.fg)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(rems(0.2))
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t_.text).child(title))
                        .when_some(toast.body.clone(), |el, b| {
                            el.child(div().text_size(rems(size::SMALL)).text_color(t_.text_muted).line_height(gpui::relative(1.4)).child(b))
                        }),
                )
                .child(icon_button(SharedString::from(format!("toast-{id}-close")), "close", t(cx, "desk-dismiss")).on_click(close)),
        )
        .when(!toast.actions.is_empty(), |el| el.child(div().flex().flex_wrap().justify_end().gap(rems(0.4)).children(actions)))
        .into_any_element()
}

/// The job running here, with its real progress, and pause and cancel when it can stop at a
/// safe point. The Activity screen shows its details.
fn job_toast(job: &crate::state::Job, view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let title = t(cx, &format!("desk-job-{}", job.kind.key()));
    let paused = job.cancel.is_paused();
    let cancelling = job.cancel.is_cancelled();
    let fraction = job.progress.as_ref().and_then(|p| p.percent()).map(|p| p / 100.0);
    let status: SharedString = if cancelling {
        t(cx, "desk-cancelling")
    } else if paused {
        t(cx, "desk-job-paused")
    } else {
        job.progress.as_ref().map_or_else(|| t(cx, "desk-starting"), |p| i18n.id("phase", &p.phase.replace('.', "-")).into())
    };
    let current = job.progress.as_ref().and_then(|p| p.current.clone());
    let interruptible = job.kind.interruptible() && !cancelling;
    let pause = view.act(|s, cx| s.toggle_job_pause(cx));
    let cancel = view.act(|s, cx| s.cancel_job(cx));
    frame("toast-job".into(), cx)
        .role(Role::Status)
        .aria_label(SharedString::from(format!("{title}: {status}")))
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.6))
                .child(icon(if paused { "pause" } else { "bolt" }, 1.1, t_.accent_text))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t_.text).truncate().child(title.clone()))
                        .child(div().text_size(rems(size::SMALL)).text_color(t_.text_muted).truncate().child(status)),
                )
                .when_some(fraction, |el, fr| el.child(div().font_weight(FontWeight::SEMIBOLD).child(i18n.percent(fr * 100.0))))
                .when(interruptible, |el| {
                    el.child(
                        icon_button(
                            "toast-job-pause",
                            if paused { "play" } else { "pause" },
                            t(cx, if paused { "desk-continue" } else { "desk-pause" }),
                        )
                        .on_click(pause),
                    )
                    .child(icon_button("toast-job-cancel", "close", t(cx, "desk-cancel")).on_click(cancel))
                }),
        )
        .child(crate::app::progress_bar(fraction, paused, title, cx))
        .when_some(current, |el, c| el.child(div().text_size(rems(size::SMALL)).text_color(t_.text_faint).truncate().child(c)))
        .into_any_element()
}

/// A job asked for while the daemon works: it starts by itself once the daemon is done.
fn waiting_toast(kind: &JobKind, view: &View, cx: &App) -> AnyElement {
    let t_ = theme(cx).clone();
    let cancel = view.act(|s, cx| {
        s.queued = None;
        cx.notify();
    });
    let title = t(cx, &format!("desk-job-{}", kind.key()));
    frame("toast-waiting".into(), cx)
        .role(Role::Status)
        .aria_label(title.clone())
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.6))
                .child(icon("clock", 1.1, t_.info.fg))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t_.text).child(title))
                        .child(div().text_size(rems(size::SMALL)).text_color(t_.text_muted).child(t(cx, "desk-waiting-daemon"))),
                )
                .child(icon_button("toast-waiting-cancel", "close", t(cx, "desk-cancel")).on_click(cancel)),
        )
        .into_any_element()
}

/// What the daemon is doing on its own, live from its events, until the user closes it.
fn daemon_toast(view: &View, cx: &App) -> Option<AnyElement> {
    if view.s.daemon_job_hidden {
        return None;
    }
    let crate::state::Daemon::Running(status) = &view.data()?.daemon else { return None };
    let job = status.job.as_ref()?;
    let t_ = theme(cx).clone();
    let i18n = i18n(cx);
    let progress = view.s.daemon_progress.as_ref();
    let fraction = progress.and_then(|p| p.percent()).map(|p| p / 100.0);
    let title: SharedString = ui::capitalized(i18n.id("job", &job.kind));
    let status: SharedString = progress.map_or_else(|| t(cx, "desk-daemon-working"), |p| i18n.id("phase", &p.phase.replace('.', "-")).into());
    let hide = view.act(|s, cx| {
        s.daemon_job_hidden = true;
        cx.notify();
    });
    Some(
        frame("toast-daemon".into(), cx)
            .role(Role::Status)
            .aria_label(title.clone())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(rems(0.6))
                    .child(icon("refresh", 1.1, t_.info.fg))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t_.text).truncate().child(title.clone()))
                            .child(div().text_size(rems(size::SMALL)).text_color(t_.text_muted).truncate().child(status)),
                    )
                    .when_some(fraction, |el, fr| el.child(div().font_weight(FontWeight::SEMIBOLD).child(i18n.percent(fr * 100.0))))
                    .child(icon_button("toast-daemon-close", "close", t(cx, "desk-dismiss")).on_click(hide)),
            )
            .child(crate::app::progress_bar(fraction, false, title, cx))
            .into_any_element(),
    )
}
