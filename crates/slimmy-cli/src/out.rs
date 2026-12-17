//! How the CLI talks: localized text or one JSON document, colors when the terminal wants
//! them, questions only when someone can answer.

use serde::Serialize;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink};
use slimmy_core::{Error, Result};
use slimmy_i18n::{Arg, I18n};
use std::io::{IsTerminal, Write};
use std::sync::Mutex;
use std::time::Instant;

pub struct Ctx {
    pub i18n: I18n,
    pub json: bool,
    pub yes: bool,
    /// Someone can answer a question: a terminal on both ends and no `--no-input`.
    pub interactive: bool,
    pub color: bool,
    pub quiet: bool,
    pub cancel: CancelToken,
}

/// Exit status of a command that ran to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Ok,
    /// Problems were found (`doctor`), nothing was changed.
    Problems,
    /// The work finished but some actions failed.
    Partial,
    /// The status of a program run on the user's behalf.
    Code(i32),
}

impl Exit {
    pub fn code(self) -> i32 {
        match self {
            Exit::Ok => 0,
            Exit::Problems => 1,
            Exit::Partial => 12,
            Exit::Code(code) => code,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Style {
    Bold,
    Dim,
    Green,
    Yellow,
    Red,
}

/// Width of `text` on a terminal: wide East Asian characters take two columns.
pub fn width(text: &str) -> usize {
    text.chars()
        .map(|c| match c as u32 {
            0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F => 0,
            0x1100..=0x115F
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1FAFF
            | 0x20000..=0x3FFFD => 2,
            _ => 1,
        })
        .sum()
}

impl Ctx {
    pub fn t(&self, key: &str) -> String {
        self.i18n.t(key)
    }

    pub fn f(&self, key: &str, args: &[(&str, Arg<'_>)]) -> String {
        self.i18n.get(key, args)
    }

    pub fn bytes(&self, bytes: u64) -> String {
        self.i18n.bytes(bytes)
    }

    pub fn paint(&self, style: Style, text: &str) -> String {
        if !self.color {
            return text.to_string();
        }
        let code = match style {
            Style::Bold => "1",
            Style::Dim => "2",
            Style::Green => "32",
            Style::Yellow => "33",
            Style::Red => "31",
        };
        format!("\x1b[{code}m{text}\x1b[0m")
    }

    /// A line of the result. Silent in JSON mode, where the document is the result.
    pub fn say(&self, text: impl AsRef<str>) {
        if !self.json {
            // A closed pipe (`slimmy history | head`) is not an error worth a panic.
            let _ = writeln!(std::io::stdout(), "{}", text.as_ref());
        }
    }

    pub fn heading(&self, text: impl AsRef<str>) {
        self.say(self.paint(Style::Bold, text.as_ref()));
    }

    /// Something worth knowing that is not the result: goes to standard error.
    pub fn note(&self, text: impl AsRef<str>) {
        if !self.quiet {
            let _ = writeln!(std::io::stderr(), "{}", text.as_ref());
        }
    }

    pub fn warn(&self, text: impl AsRef<str>) {
        let _ = writeln!(std::io::stderr(), "{} {}", self.paint(Style::Yellow, &self.t("label-warning")), text.as_ref());
    }

    /// The JSON document of the command. Does nothing in text mode.
    pub fn emit<T: Serialize>(&self, value: &T) -> Result<()> {
        if self.json {
            let text = serde_json::to_string_pretty(value).map_err(|e| Error::Invalid(format!("this result cannot be written as JSON: {e}")))?;
            let _ = writeln!(std::io::stdout(), "{text}");
        }
        Ok(())
    }

    /// Ask a yes/no question. `--yes` answers it; without anyone to ask, the command is
    /// refused rather than guessed.
    pub fn confirm(&self, question: &str) -> Result<bool> {
        if self.yes {
            return Ok(true);
        }
        if !self.interactive {
            return Err(Error::Refused(self.t("confirm-needs-yes")));
        }
        let mut err = std::io::stderr();
        let _ = write!(err, "{question} {} ", self.t("confirm-choices"));
        let _ = err.flush();
        let mut answer = String::new();
        if std::io::stdin().read_line(&mut answer).is_err() {
            return Ok(false);
        }
        Ok(self.is_yes(&answer))
    }

    /// Ask a yes/no question that `--yes` does not answer: only a person can. Without anyone
    /// to ask, the answer is no.
    pub fn ask_person(&self, question: &str) -> bool {
        if !self.interactive {
            return false;
        }
        let mut err = std::io::stderr();
        let _ = write!(err, "{question} {} ", self.t("confirm-choices"));
        let _ = err.flush();
        let mut answer = String::new();
        if std::io::stdin().read_line(&mut answer).is_err() {
            return false;
        }
        self.is_yes(&answer)
    }

    pub fn read_answer(&self, prompt: &str) -> Option<String> {
        if !self.interactive {
            return None;
        }
        let mut err = std::io::stderr();
        write!(err, "{prompt} ").ok()?;
        err.flush().ok()?;
        let mut answer = String::new();
        (std::io::stdin().read_line(&mut answer).ok()? > 0).then(|| answer.trim().to_owned())
    }

    fn is_yes(&self, answer: &str) -> bool {
        let answer = answer.trim().to_lowercase();
        let yes = self.t("confirm-yes").to_lowercase();
        !answer.is_empty() && (answer == "y" || answer == "yes" || answer == yes || yes.starts_with(&answer))
    }

    /// Columns aligned on their widest cell. `right` lists the columns holding numbers.
    pub fn table(&self, headers: &[String], rows: &[Vec<String>], right: &[usize]) {
        if self.json {
            return;
        }
        let mut widths: Vec<usize> = headers.iter().map(|h| width(h)).collect();
        for row in rows {
            for (index, cell) in row.iter().enumerate() {
                if index < widths.len() {
                    widths[index] = widths[index].max(width(cell));
                }
            }
        }
        let line = |cells: &[String], style: Option<Style>| {
            let mut out = String::new();
            for (index, cell) in cells.iter().enumerate().take(widths.len()) {
                let pad = " ".repeat(widths[index].saturating_sub(width(cell)));
                let last = index + 1 == widths.len();
                let shown = style.map_or(cell.clone(), |s| self.paint(s, cell));
                if right.contains(&index) {
                    out.push_str(&pad);
                    out.push_str(&shown);
                } else {
                    out.push_str(&shown);
                    if !last {
                        out.push_str(&pad);
                    }
                }
                if !last {
                    out.push_str("  ");
                }
            }
            self.say(out.trim_end());
        };
        line(headers, Some(Style::Dim));
        for row in rows {
            line(row, None);
        }
    }

    /// A progress display on standard error, when it is a terminal.
    pub fn progress(&self) -> Meter<'_> {
        Meter { ctx: self, live: !self.json && !self.quiet && std::io::stderr().is_terminal(), state: Mutex::new((Instant::now(), 0)) }
    }
}

pub struct Meter<'a> {
    ctx: &'a Ctx,
    live: bool,
    /// When the line was last drawn, and how wide it was.
    state: Mutex<(Instant, usize)>,
}

impl Meter<'_> {
    /// Erase the progress line before something else is printed.
    pub fn clear(&self) {
        if self.live
            && let Ok(mut state) = self.state.lock()
            && state.1 > 0
        {
            let _ = write!(std::io::stderr(), "\r{}\r", " ".repeat(state.1));
            state.1 = 0;
        }
    }
}

impl ProgressSink for Meter<'_> {
    fn update(&self, progress: &Progress) {
        if !self.live {
            return;
        }
        let Ok(mut state) = self.state.lock() else { return };
        if state.1 > 0 && state.0.elapsed().as_millis() < 100 {
            return;
        }
        let ctx = self.ctx;
        let mut line = ctx.i18n.id("phase", &progress.phase.replace('.', "-"));
        if let Some(percent) = progress.percent() {
            line.push_str(&format!(" {}", ctx.i18n.percent(percent)));
        }
        if progress.files_scanned > 0 {
            line.push_str(&format!(" · {}", ctx.f("count-files", &[("count", progress.files_scanned.into())])));
        } else if progress.bytes_processed > 0 {
            line.push_str(&format!(" · {}", ctx.bytes(progress.bytes_processed)));
        }
        if let Some(eta) = progress.eta().filter(|eta| eta.as_secs() >= 5) {
            line.push_str(&format!(" · {}", ctx.f("progress-remaining", &[("time", (&ctx.i18n.duration(eta)).into())])));
        }
        let limit = 78;
        if let Some(current) = progress.current.as_deref().filter(|_| width(&line) + 12 < limit) {
            let room = limit - width(&line) - 3;
            let tail: String = current.chars().rev().take(room).collect::<Vec<_>>().into_iter().rev().collect();
            line.push_str(&format!(" · {tail}"));
        }
        let shown = width(&line);
        let pad = " ".repeat(state.1.saturating_sub(shown));
        let _ = write!(std::io::stderr(), "\r{line}{pad}");
        let _ = std::io::stderr().flush();
        *state = (Instant::now(), shown);
    }
}

impl Drop for Meter<'_> {
    fn drop(&mut self) {
        self.clear();
    }
}

/// `30m`, `2h`, `1d`, or a bare number of minutes.
pub fn parse_minutes(text: &str) -> Result<u64> {
    let text = text.trim().to_lowercase();
    let (number, unit) = match text.find(|c: char| !c.is_ascii_digit()) {
        Some(at) => text.split_at(at),
        None => (text.as_str(), "m"),
    };
    let number: u64 = number.parse().map_err(|_| Error::Invalid(format!("{text}: expected a duration such as 30m, 2h or 1d")))?;
    let minutes = match unit.trim() {
        "m" | "min" => number,
        "h" => number * 60,
        "d" => number * 60 * 24,
        _ => return Err(Error::Invalid(format!("{text}: expected a duration such as 30m, 2h or 1d"))),
    };
    if minutes == 0 {
        return Err(Error::Invalid("a pause needs a duration above zero".into()));
    }
    Ok(minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_are_read_in_minutes_hours_and_days() {
        assert_eq!(parse_minutes("45").ok(), Some(45));
        assert_eq!(parse_minutes("30m").ok(), Some(30));
        assert_eq!(parse_minutes("2H").ok(), Some(120));
        assert_eq!(parse_minutes("1d").ok(), Some(1440));
        assert!(parse_minutes("0h").is_err());
        assert!(parse_minutes("soon").is_err());
        assert!(parse_minutes("3w").is_err());
    }

    #[test]
    fn wide_characters_count_for_two_columns() {
        assert_eq!(width("abc"), 3);
        assert_eq!(width("日本語"), 6);
        assert_eq!(width("é"), 1);
    }
}
