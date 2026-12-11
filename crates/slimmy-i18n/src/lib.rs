//! Localization for every Slimmy interface. Messages live in one Fluent file per language
//! under `locales/`; English is the source and the fallback. Identifiers that programs read
//! (JSON keys, error codes, reason ids) are never translated.
//!
//! Adding a language is adding one file and one line in [`LANGUAGES`]; the tests then check
//! that it has every message, with the same variables, and nothing else.
// Language names are written in their own language; the tests check French output.
// cspell:ignore Français Español Italiano Português Türkçe Русский dans

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use std::time::Duration;
use unic_langid::LanguageIdentifier;

/// A supported language: its tag, its own name, and its messages.
pub struct Language {
    pub tag: &'static str,
    /// The language's name in that language, as shown in language pickers.
    pub name: &'static str,
    source: &'static str,
    /// Decimal and thousands separators.
    decimal: char,
    group: &'static str,
    /// `strftime`-like order of a numeric date: `ymd`, `dmy` or `mdy`, and its separator.
    date_order: &'static str,
    date_separator: char,
}

macro_rules! language {
    ($tag:literal, $name:literal, $decimal:literal, $group:literal, $order:literal, $separator:literal) => {
        Language {
            tag: $tag,
            name: $name,
            source: include_str!(concat!("../locales/", $tag, ".ftl")),
            decimal: $decimal,
            group: $group,
            date_order: $order,
            date_separator: $separator,
        }
    };
}

/// Every language shipped, English first.
pub static LANGUAGES: [Language; 10] = [
    language!("en", "English", '.', ",", "ymd", '-'),
    language!("fr", "Français", ',', "\u{202f}", "dmy", '/'),
    language!("de", "Deutsch", ',', ".", "dmy", '.'),
    language!("es", "Español", ',', ".", "dmy", '/'),
    language!("it", "Italiano", ',', ".", "dmy", '/'),
    language!("pt", "Português", ',', ".", "dmy", '/'),
    language!("tr", "Türkçe", ',', ".", "dmy", '.'),
    language!("ru", "Русский", ',', "\u{a0}", "dmy", '.'),
    language!("zh", "中文", '.', ",", "ymd", '-'),
    language!("ja", "日本語", '.', ",", "ymd", '/'),
];

pub const DEFAULT_LANGUAGE: &str = "en";

fn find(tag: &str) -> Option<&'static Language> {
    // `fr_FR.UTF-8`, `pt-BR`, `zh_CN` → `fr`, `pt`, `zh`.
    let primary = tag.split(['_', '-', '.', '@']).next().unwrap_or("").to_ascii_lowercase();
    LANGUAGES.iter().find(|language| language.tag == primary)
}

/// The language the environment asks for (`LC_ALL`, `LC_MESSAGES`, `LANGUAGE`, `LANG`), if
/// Slimmy speaks it.
pub fn detect() -> Option<&'static str> {
    ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"].iter().filter_map(|name| std::env::var(name).ok()).filter(|value| !value.is_empty()).find_map(
        |value| {
            // `LANGUAGE` may list several, most wanted first.
            value.split(':').find_map(|tag| find(tag).map(|language| language.tag))
        },
    )
}

/// Resolve a configured language (`auto`, `fr`, `pt_BR`...) to a supported tag.
pub fn resolve(configured: &str) -> &'static str {
    let wanted = if configured.is_empty() || configured == "auto" { detect() } else { find(configured).map(|language| language.tag) };
    wanted.unwrap_or(DEFAULT_LANGUAGE)
}

fn bundle(language: &Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.tag.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Directional isolation marks help mixed-direction text in a GUI but show up as
    // garbage in terminals and logs; no supported language is right-to-left.
    bundle.set_use_isolating(false);
    // A file with a syntax error still yields its valid messages; the tests refuse such a
    // file, so this only matters for a damaged installation.
    let resource = FluentResource::try_new(language.source.to_string()).unwrap_or_else(|(resource, _)| resource);
    let _ = bundle.add_resource(resource);
    bundle
}

/// A value substituted into a message.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg<'a> {
    Text(&'a str),
    /// Numbers select plural forms.
    Number(f64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(value: &'a str) -> Self {
        Arg::Text(value)
    }
}

impl<'a> From<&'a String> for Arg<'a> {
    fn from(value: &'a String) -> Self {
        Arg::Text(value)
    }
}

macro_rules! number_arg {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg<'_> {
            fn from(value: $t) -> Self {
                Arg::Number(value as f64)
            }
        }
    )*};
}
number_arg!(u8, u16, u32, u64, usize, i32, i64, f64);

/// Translator for one language, falling back to English message by message.
pub struct I18n {
    language: &'static Language,
    bundle: FluentBundle<FluentResource>,
    fallback: Option<FluentBundle<FluentResource>>,
    /// Dates and times in the machine's time zone (the default), or in UTC.
    local_time: bool,
}

impl I18n {
    /// `language` may be `auto`, a tag, or a locale name; anything unknown means English.
    pub fn new(language: &str) -> I18n {
        let language = find(resolve(language)).unwrap_or(&LANGUAGES[0]);
        I18n { language, bundle: bundle(language), fallback: (language.tag != DEFAULT_LANGUAGE).then(|| bundle(&LANGUAGES[0])), local_time: true }
    }

    /// Dates and times in UTC rather than the machine's time zone.
    pub fn in_utc(mut self) -> I18n {
        self.local_time = false;
        self
    }

    /// Seconds to add to a Unix time to read it on the wall clock here.
    fn offset(&self, unix_seconds: i64) -> i64 {
        if self.local_time { utc_offset(unix_seconds) } else { 0 }
    }

    pub fn tag(&self) -> &'static str {
        self.language.tag
    }

    fn format(bundle: &FluentBundle<FluentResource>, key: &str, args: &[(&str, Arg<'_>)]) -> Option<String> {
        let pattern = bundle.get_message(key)?.value()?;
        let mut fluent_args = FluentArgs::new();
        for (name, value) in args {
            match value {
                Arg::Text(text) => fluent_args.set(*name, FluentValue::from(*text)),
                Arg::Number(number) => fluent_args.set(*name, FluentValue::from(*number)),
            }
        }
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
        errors.is_empty().then(|| text.into_owned())
    }

    /// The message `key` with `args`. A key that does not exist comes back as the key itself,
    /// which is visible and searchable rather than silently empty.
    pub fn get(&self, key: &str, args: &[(&str, Arg<'_>)]) -> String {
        Self::format(&self.bundle, key, args)
            .or_else(|| self.fallback.as_ref().and_then(|fallback| Self::format(fallback, key, args)))
            .unwrap_or_else(|| key.to_string())
    }

    /// The message `key`, which takes no variables.
    pub fn t(&self, key: &str) -> String {
        self.get(key, &[])
    }

    pub fn has(&self, key: &str) -> bool {
        self.bundle.has_message(key) || self.fallback.as_ref().is_some_and(|fallback| fallback.has_message(key))
    }

    /// The localized text of a stable identifier (`reason-active`, `error-busy`...), or the
    /// identifier itself when there is no message for it.
    pub fn id(&self, prefix: &str, id: &str) -> String {
        let key = format!("{prefix}-{id}");
        if self.has(&key) { self.t(&key) } else { id.to_string() }
    }

    /// A whole number with the language's digit grouping.
    pub fn number(&self, value: u64) -> String {
        let digits = value.to_string();
        let mut out = String::with_capacity(digits.len() + digits.len() / 3 * self.language.group.len());
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                out.push_str(self.language.group);
            }
            out.push(digit);
        }
        out
    }

    /// A number with a fixed count of decimals and the language's decimal separator.
    pub fn decimal(&self, value: f64, decimals: usize) -> String {
        let text = format!("{value:.decimals$}");
        match text.split_once('.') {
            Some((whole, fraction)) => {
                let sign = if whole.starts_with('-') { "-" } else { "" };
                format!("{sign}{}{}{fraction}", self.number(whole.trim_start_matches('-').parse().unwrap_or(0)), self.language.decimal)
            }
            None => text,
        }
    }

    /// A storage size in binary units, written the way the language writes them
    /// (`1.5 GiB`, `1,5 Gio`).
    pub fn bytes(&self, bytes: u64) -> String {
        let (value, unit) = slimmy_core::units::scale(bytes);
        let name = self.t(&format!("unit-{}", ["b", "kib", "mib", "gib", "tib", "pib"][unit.min(5)]));
        if unit == 0 {
            format!("{} {name}", self.number(bytes))
        } else {
            format!(
                "{} {name}",
                self.decimal(
                    value,
                    if value >= 100.0 {
                        0
                    } else if value >= 10.0 {
                        1
                    } else {
                        2
                    }
                )
            )
        }
    }

    pub fn percent(&self, value: f64) -> String {
        format!(
            "{}{}%",
            self.decimal(value, 1),
            if matches!(self.language.tag, "fr" | "de" | "ru" | "tr" | "es" | "it" | "pt") { "\u{a0}" } else { "" }
        )
    }

    /// A calendar date (local time) in the language's numeric form.
    pub fn date(&self, unix_seconds: i64) -> String {
        let (year, month, day) = civil(unix_seconds + self.offset(unix_seconds));
        let s = self.language.date_separator;
        match self.language.date_order {
            "dmy" => format!("{day:02}{s}{month:02}{s}{year:04}"),
            "mdy" => format!("{month:02}{s}{day:02}{s}{year:04}"),
            _ => format!("{year:04}{s}{month:02}{s}{day:02}"),
        }
    }

    /// Date and time of day (local time).
    pub fn date_time(&self, unix_seconds: i64) -> String {
        let seconds = (unix_seconds + self.offset(unix_seconds)).rem_euclid(86_400);
        format!("{} {:02}:{:02}", self.date(unix_seconds), seconds / 3600, seconds % 3600 / 60)
    }

    /// How far `at` is from `now`, to the minute: "in 3 h 20 min", "12 min ago", "in a moment".
    /// A day or more away, the date and time instead.
    pub fn relative(&self, at: i64, now: i64) -> String {
        let delta = at - now;
        if delta.abs() < 60 {
            return self.t(if delta >= 0 { "time-soon" } else { "time-just-now" });
        }
        let minutes = (delta.unsigned_abs() + 30) / 60;
        if minutes >= 24 * 60 {
            return self.date_time(at);
        }
        let (h, min) = (self.t("unit-hour"), self.t("unit-minute"));
        let span = match (minutes / 60, minutes % 60) {
            (0, m) => format!("{m} {min}"),
            (hours, 0) => format!("{hours} {h}"),
            (hours, m) => format!("{hours} {h} {m:02} {min}"),
        };
        self.get(if delta > 0 { "time-in" } else { "time-ago" }, &[("span", span.as_str().into())])
    }

    /// A duration in the two largest units that matter (`1 h 05 min`, `42 s`).
    pub fn duration(&self, duration: Duration) -> String {
        let seconds = duration.as_secs();
        let (h, min, s) = (self.t("unit-hour"), self.t("unit-minute"), self.t("unit-second"));
        if seconds >= 3600 {
            format!("{} {h} {:02} {min}", seconds / 3600, seconds % 3600 / 60)
        } else if seconds >= 60 {
            format!("{} {min} {:02} {s}", seconds / 60, seconds % 60)
        } else if seconds >= 10 {
            format!("{seconds} {s}")
        } else {
            format!("{} {s}", self.decimal(duration.as_secs_f64(), 1))
        }
    }
}

/// The machine's offset from UTC at `unix_seconds`, daylight saving included.
#[cfg(unix)]
fn utc_offset(unix_seconds: i64) -> i64 {
    let time = unix_seconds as libc::time_t;
    // SAFETY: `tm` is plain data that `localtime_r` fills; both pointers are valid for the call.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&time, &mut tm).is_null() { 0 } else { tm.tm_gmtoff as i64 }
    }
}

/// Without the C library's time zone database, times are shown in UTC.
#[cfg(not(unix))]
fn utc_offset(_: i64) -> i64 {
    0
}

/// Year, month, day of a Unix time (UTC, proleptic Gregorian).
fn civil(unix_seconds: i64) -> (i64, i64, i64) {
    let z = unix_seconds.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// Message identifiers and the variables each one uses, read from a Fluent source.
pub fn catalogue(source: &str) -> Result<std::collections::BTreeMap<String, std::collections::BTreeSet<String>>, String> {
    use fluent_bundle::FluentResource;
    let resource = FluentResource::try_new(source.to_string())
        .map_err(|(_, errors)| format!("{} syntax error(s), first: {:?}", errors.len(), errors.first()))?;
    let mut out = std::collections::BTreeMap::new();
    // Variables are read from the source text of each entry: every `$name` in it.
    let mut current: Option<String> = None;
    for line in source.lines() {
        if let Some((key, _)) = line.split_once('=')
            && !line.starts_with([' ', '\t', '#', '.', '[', '*', '}'])
            && key.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            && !key.trim().is_empty()
        {
            current = Some(key.trim().to_string());
            out.entry(key.trim().to_string()).or_insert_with(std::collections::BTreeSet::new);
        }
        if let Some(key) = &current {
            let mut rest = line;
            while let Some(position) = rest.find('$') {
                let name: String = rest[position + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
                if !name.is_empty()
                    && let Some(variables) = out.get_mut(key)
                {
                    variables.insert(name.clone());
                }
                rest = &rest[position + 1..];
            }
        }
    }
    let parsed = resource.entries().filter(|entry| matches!(entry, fluent_syntax::ast::Entry::Message(_))).count();
    if parsed != out.len() {
        return Err(format!("{parsed} messages parsed but {} identifiers found", out.len()));
    }
    Ok(out)
}

/// The Fluent source of a shipped language.
pub fn source(tag: &str) -> Option<&'static str> {
    LANGUAGES.iter().find(|language| language.tag == tag).map(|language| language.source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_exactly_the_english_messages_with_the_same_variables() {
        let english = catalogue(LANGUAGES[0].source).expect("English catalogue");
        assert!(english.len() > 100, "the catalogue looks truncated: {} messages", english.len());
        let mut problems = Vec::new();
        for language in &LANGUAGES[1..] {
            let other = match catalogue(language.source) {
                Ok(other) => other,
                Err(error) => {
                    problems.push(format!("{}: {error}", language.tag));
                    continue;
                }
            };
            for (key, variables) in &english {
                match other.get(key) {
                    None => problems.push(format!("{}: missing {key}", language.tag)),
                    Some(theirs) if theirs != variables => {
                        problems.push(format!("{}: {key} uses {theirs:?}, English uses {variables:?}", language.tag))
                    }
                    Some(_) => {}
                }
            }
            for key in other.keys().filter(|key| !english.contains_key(*key)) {
                problems.push(format!("{}: {key} does not exist in English", language.tag));
            }
        }
        assert!(problems.is_empty(), "{} problem(s):\n{}", problems.len(), problems.join("\n"));
    }

    #[test]
    fn every_message_formats_in_every_language() {
        let english = catalogue(LANGUAGES[0].source).expect("English catalogue");
        for language in &LANGUAGES {
            let i18n = I18n::new(language.tag);
            assert_eq!(i18n.tag(), language.tag);
            for (key, variables) in &english {
                let args: Vec<(&str, Arg<'_>)> = variables.iter().map(|name| (name.as_str(), Arg::Number(3.0))).collect();
                let text = I18n::format(&i18n.bundle, key, &args).unwrap_or_else(|| panic!("{}: {key} does not format", language.tag));
                assert!(!text.trim().is_empty() && !text.contains("{$") && !text.contains("{ $"), "{}: {key} → {text:?}", language.tag);
            }
        }
    }

    #[test]
    fn languages_resolve_and_fall_back() {
        assert_eq!(resolve("fr_FR.UTF-8"), "fr");
        assert_eq!(resolve("pt-BR"), "pt");
        assert_eq!(resolve("zh_CN"), "zh");
        assert_eq!(resolve("tlh"), "en");
        assert_eq!(I18n::new("nonsense").tag(), "en");
        let fr = I18n::new("fr");
        assert_eq!(fr.t("no-such-message"), "no-such-message");
        assert_eq!(fr.id("reason", "never-heard-of-it"), "never-heard-of-it");
        assert_eq!(LANGUAGES.iter().map(|l| l.tag).collect::<Vec<_>>(), ["en", "fr", "de", "es", "it", "pt", "tr", "ru", "zh", "ja"]);
    }

    #[test]
    fn plurals_follow_each_language() {
        let en = I18n::new("en");
        assert_eq!(en.get("count-files", &[("count", 1.into())]), "1 file");
        assert_eq!(en.get("count-files", &[("count", 2.into())]), "2 files");
        let ru = I18n::new("ru");
        let forms: Vec<String> = [1, 2, 5, 21].iter().map(|n| ru.get("count-files", &[("count", (*n as u64).into())])).collect();
        assert_eq!(forms[0].split(' ').nth(1), forms[3].split(' ').nth(1), "1 and 21 share a form in Russian");
        assert_ne!(forms[0].split(' ').nth(1), forms[1].split(' ').nth(1));
        assert_ne!(forms[1].split(' ').nth(1), forms[2].split(' ').nth(1));
    }

    #[test]
    fn numbers_sizes_dates_and_durations_follow_the_language() {
        let (en, fr, de, ja) = (I18n::new("en").in_utc(), I18n::new("fr").in_utc(), I18n::new("de").in_utc(), I18n::new("ja").in_utc());
        assert_eq!(en.number(1_234_567), "1,234,567");
        assert_eq!(de.number(1_234_567), "1.234.567");
        assert_eq!(fr.number(999), "999");
        assert_eq!(en.bytes(1536), "1.50 KiB");
        assert_eq!(fr.bytes(1536), "1,50 Kio");
        assert_eq!(en.bytes(512), "512 B");
        assert_eq!(fr.bytes(3 << 30), "3,00 Gio");
        assert_eq!(en.date(1_796_947_200), "2026-12-11");
        assert_eq!(fr.date(1_796_947_200), "11/12/2026");
        assert_eq!(de.date(1_796_947_200), "11.12.2026");
        assert_eq!(ja.date(1_796_947_200), "2026/12/11");
        assert_eq!(en.date_time(1_796_947_200 + 3723), "2026-12-11 01:02");
        assert_eq!(en.relative(1000 + 3 * 3600 + 20 * 60, 1000), "in 3 h 20 min");
        assert_eq!(en.relative(1000 + 12 * 60 + 10, 1000), "in 12 min");
        assert_eq!(en.relative(1000 + 2 * 3600, 1000), "in 2 h");
        assert_eq!(en.relative(1000 + 20, 1000), "in a moment");
        assert_eq!(en.relative(1000, 1000 + 5 * 60), "5 min ago");
        assert_eq!(en.relative(1_796_947_200 + 2 * 86_400, 1_796_947_200), "2026-12-13 00:00");
        assert_eq!(fr.relative(1000 + 90 * 60, 1000), "dans 1 h 30 min");
        assert_eq!(en.duration(Duration::from_secs(3900)), "1 h 05 min");
        assert_eq!(en.duration(Duration::from_secs(75)), "1 min 15 s");
        assert_eq!(de.duration(Duration::from_millis(1500)), "1,5 s");
        assert_eq!(en.percent(67.71), "67.7%");
        assert_eq!(de.decimal(-1234.5, 1), "-1.234,5");
    }
}
