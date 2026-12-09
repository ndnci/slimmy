//! Local desktop notifications through the tools each desktop already ships. Nothing is sent
//! anywhere else, and a missing notifier is not an error.

use std::process::{Command, Stdio};

/// Returns true when a notifier accepted the message.
pub fn send(title: &str, body: &str) -> bool {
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
            return false;
        }
        let mut c = Command::new("notify-send");
        c.args(["--app-name=Slimmy", "--icon=slimmy", "--", title, body]);
        c
    };
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    #[test]
    fn quotes_applescript_strings() {
        assert_eq!(super::quote(r#"a "b" \c"#), r#""a \"b\" \\c""#);
    }
}
