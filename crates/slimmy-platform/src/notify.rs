//! Local desktop notifications through the tools each desktop already ships. Nothing is sent
//! anywhere else, and a missing notifier is not an error.

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Notices of one kind that come close together are shown as one, with a count.
pub const GROUP_WINDOW: Duration = Duration::from_secs(600);

/// Returns true when a notifier accepted the message.
pub fn send(title: &str, body: &str) -> bool {
    show(title, body, None).0
}

/// Shows a notification; on Linux, `replace` is the id of one to replace, and the id of the one
/// shown is returned when the notifier gives it.
fn show(title: &str, body: &str, replace: Option<u32>) -> (bool, Option<u32>) {
    let mut command = if cfg!(target_os = "macos") {
        let script = format!("display notification {} with title {}", quote(body), quote(title));
        let mut c = Command::new("osascript");
        c.args(["-e", &script]);
        c
    } else if cfg!(windows) {
        // Passed as arguments, never interpolated into the script text.
        let script = "param($t,$b) [reflection.assembly]::LoadWithPartialName('System.Windows.Forms') | Out-Null; \
                      $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; \
                      $n.Visible = $true; $n.ShowBalloonTip(5000, $t, $b, 'Info'); Start-Sleep -Seconds 6; $n.Dispose()";
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", script, title, body]);
        c
    } else {
        if crate::which("notify-send").is_none() {
            return (false, None);
        }
        // `--print-id` and `--replace-id` came with libnotify 0.7.9; without them, a plain one.
        let mut c = Command::new("notify-send");
        c.args(["--app-name=Slimmy", "--icon=slimmy", "--print-id"]);
        if let Some(id) = replace {
            c.arg(format!("--replace-id={id}"));
        }
        c.args(["--", title, body]);
        if let Ok(out) = c.stdin(Stdio::null()).stderr(Stdio::null()).output()
            && out.status.success()
        {
            return (true, String::from_utf8_lossy(&out.stdout).trim().parse().ok());
        }
        let mut c = Command::new("notify-send");
        c.args(["--app-name=Slimmy", "--icon=slimmy", "--", title, body]);
        c
    };
    (command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false), None)
}

/// What to do with a notice, given the ones of its kind shown before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Show it; `count` notices of this kind came within the window (1 for the first), and
    /// `replace` is the one already on screen, where the system can replace it.
    Show { count: u32, replace: Option<u32> },
    /// Not now: the system cannot replace the one on screen, and it is too recent. The next one
    /// shown carries the count.
    Hold,
}

#[derive(Debug, Default)]
struct Entry {
    /// When the group began: the first notice shown.
    first: Option<Instant>,
    /// Notices in the group, shown or held.
    count: u32,
    /// Notices held back since the last one shown.
    held: u32,
    id: Option<u32>,
}

/// Groups notices by kind so that a burst never floods the screen: on Linux, the notification
/// of a kind is replaced and counts up ("Slimmy (5)"); elsewhere, a kind is shown at most once
/// per window and the next one says how many came.
#[derive(Debug, Default)]
pub struct Grouped {
    entries: Mutex<HashMap<String, Entry>>,
}

impl Grouped {
    pub fn new() -> Grouped {
        Grouped::default()
    }

    /// Decide for a notice of kind `key` at `now`, where `replaces` says whether the system can
    /// replace a shown notification.
    pub fn decide(&self, key: &str, now: Instant, replaces: bool) -> Decision {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = entries.entry(key.to_string()).or_default();
        let fresh = entry.first.is_none_or(|first| now.duration_since(first) > GROUP_WINDOW);
        if fresh {
            let count = entry.held + 1;
            *entry = Entry { first: Some(now), count: 1, held: 0, id: None };
            return Decision::Show { count, replace: None };
        }
        entry.count += 1;
        if replaces && entry.id.is_some() {
            return Decision::Show { count: entry.count, replace: entry.id };
        }
        entry.held += 1;
        Decision::Hold
    }

    fn remember(&self, key: &str, id: Option<u32>) {
        if let Some(entry) = self.entries.lock().unwrap_or_else(|e| e.into_inner()).get_mut(key) {
            entry.id = id.or(entry.id);
        }
    }

    /// Show a notice of kind `key`, grouped with the recent ones of the same kind.
    pub fn send(&self, key: &str, title: &str, body: &str) -> bool {
        let replaces = !cfg!(any(target_os = "macos", windows));
        match self.decide(key, Instant::now(), replaces) {
            Decision::Hold => true,
            Decision::Show { count, replace } => {
                let title = if count > 1 { format!("{title} ({count})") } else { title.to_string() };
                let (ok, id) = show(&title, body, replace);
                self.remember(key, id);
                ok
            }
        }
    }
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_of_one_kind_counts_up_in_one_notification() {
        let grouped = Grouped::new();
        let start = Instant::now();
        assert_eq!(grouped.decide("failed", start, true), Decision::Show { count: 1, replace: None });
        grouped.remember("failed", Some(7));
        let later = start + Duration::from_secs(5);
        assert_eq!(grouped.decide("failed", later, true), Decision::Show { count: 2, replace: Some(7) });
        assert_eq!(grouped.decide("failed", later, true), Decision::Show { count: 3, replace: Some(7) });
        // Another kind is apart; after the window, it starts again.
        assert_eq!(grouped.decide("saved", later, true), Decision::Show { count: 1, replace: None });
        let much_later = start + GROUP_WINDOW + Duration::from_secs(1);
        assert_eq!(grouped.decide("failed", much_later, true), Decision::Show { count: 1, replace: None });
    }

    #[test]
    fn without_replacement_a_kind_waits_and_then_says_how_many_came() {
        let grouped = Grouped::new();
        let start = Instant::now();
        assert_eq!(grouped.decide("failed", start, false), Decision::Show { count: 1, replace: None });
        assert_eq!(grouped.decide("failed", start + Duration::from_secs(1), false), Decision::Hold);
        assert_eq!(grouped.decide("failed", start + Duration::from_secs(2), false), Decision::Hold);
        // The window is counted from the first of the group; the next one shown counts the held.
        let next = start + GROUP_WINDOW + Duration::from_secs(1);
        assert_eq!(grouped.decide("failed", next, false), Decision::Show { count: 3, replace: None });
        assert_eq!(grouped.decide("failed", next + Duration::from_secs(1), false), Decision::Hold);
    }

    #[test]
    fn quotes_applescript_strings() {
        assert_eq!(super::quote(r#"a "b" \c"#), r#""a \"b\" \\c""#);
    }
}
