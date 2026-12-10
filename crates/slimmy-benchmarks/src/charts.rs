//! Static SVG charts of measured results, one file per colour scheme. Plain SVG written by
//! hand: no font files, no scripts, readable on a README in both themes.

use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// Colours by role. The two series hues were checked for colour-vision separation against
/// each surface; text always uses the text inks, never a series colour.
struct Palette {
    text: &'static str,
    muted: &'static str,
    grid: &'static str,
    /// The reference everything is compared with: neutral on purpose.
    baseline: &'static str,
    /// Slimmy with compression: the brand emerald.
    primary: &'static str,
    secondary: &'static str,
}

/// The card the charts are drawn on, so that they read the same on any page background.
struct Card {
    background: &'static str,
    border: &'static str,
    /// The empty part of a bar's lane.
    track: &'static str,
    /// Text on a filled bar.
    on_bar: &'static str,
    /// Savings: the brand green, as text.
    positive: &'static str,
}

impl Theme {
    fn card(self) -> Card {
        match self {
            Theme::Light => Card { background: "#ffffff", border: "#d9e4de", track: "#eef3f0", on_bar: "#ffffff", positive: "#0b7a45" },
            Theme::Dark => Card { background: "#161b19", border: "#2a3530", track: "#202825", on_bar: "#0b130f", positive: "#3ee49b" },
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    fn palette(self) -> Palette {
        match self {
            Theme::Light => {
                Palette { text: "#191919", muted: "#5f6b66", grid: "#d9e4de", baseline: "#64748b", primary: "#047857", secondary: "#257de0" }
            }
            Theme::Dark => {
                Palette { text: "#efefef", muted: "#9c9c9c", grid: "#3d3d3d", baseline: "#7d848c", primary: "#10b981", secondary: "#338ced" }
            }
        }
    }
}

const WIDTH: f64 = 880.0;
const FONT: &str = "system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif";

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A horizontal bar from `x`, square at the baseline and rounded at the data end.
fn bar(out: &mut String, x: f64, y: f64, width: f64, height: f64, fill: &str) {
    let width = width.max(1.0);
    let r = 4f64.min(width / 2.0).min(height / 2.0);
    let _ = writeln!(
        out,
        r#"<path d="M{x:.1} {y:.1}h{:.1}a{r} {r} 0 0 1 {r} {r}v{:.1}a{r} {r} 0 0 1 -{r} {r}h-{:.1}z" fill="{fill}"/>"#,
        width - r,
        height - 2.0 * r,
        width - r
    );
}

/// One line of text; `style` is the font size and weight.
fn text(out: &mut String, x: f64, y: f64, (size, weight): (u32, u32), fill: &str, anchor: &str, content: &str) {
    let _ = writeln!(
        out,
        r#"<text x="{x:.1}" y="{y:.1}" font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{}</text>"#,
        escape(content)
    );
}

fn open(height: f64, title: &str, description: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {height:.0}\" width=\"{WIDTH}\" height=\"{height:.0}\" role=\"img\" aria-labelledby=\"t d\" font-family=\"{FONT}\">\n<title id=\"t\">{}</title>\n<desc id=\"d\">{}</desc>\n",
        escape(title),
        escape(description)
    )
}

fn legend(out: &mut String, y: f64, entries: &[(&str, &str)], palette: &Palette) {
    let mut x = 24.0;
    for (colour, label) in entries {
        let _ = writeln!(out, r#"<rect x="{x:.1}" y="{:.1}" width="12" height="12" rx="3" fill="{colour}"/>"#, y - 10.0);
        text(out, x + 18.0, y, (13, 400), palette.muted, "start", label);
        // An approximation of the label's width is enough to space legend entries.
        x += 18.0 + label.chars().count() as f64 * 6.9 + 24.0;
    }
}

/// Wrap a footer into lines that fit the chart width.
fn wrap(words: &str, max_chars: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= max_chars => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

pub fn mib(bytes: u64) -> String {
    let value = bytes as f64 / 1_048_576.0;
    if value >= 1024.0 {
        format!("{:.2} GiB", value / 1024.0)
    } else if value >= 100.0 {
        format!("{value:.0} MiB")
    } else {
        format!("{value:.1} MiB")
    }
}

pub struct StorageRow {
    pub label: String,
    pub detail: String,
    pub original_bytes: u64,
    pub slimmy_bytes: u64,
}

/// Disk space of real directories before and after, largest first: a card with the totals,
/// the overall saving, and for each directory its original size against its store's.
pub fn storage(rows: &[StorageRow], config: &str, footer: &str, theme: Theme) -> String {
    let palette = theme.palette();
    let card = theme.card();
    let (left, right) = (28.0, WIDTH - 28.0);
    let plot = right - left;
    let row_height = 98.0;
    let top = 196.0;
    let footer_lines = wrap(footer, 124);
    let rows_end = top + rows.len() as f64 * row_height;
    let height = rows_end + 40.0 + footer_lines.len() as f64 * 16.0 + 22.0;
    let max = rows.iter().map(|r| r.original_bytes).max().unwrap_or(1).max(1) as f64;
    let total_before: u64 = rows.iter().map(|r| r.original_bytes).sum();
    let total_after: u64 = rows.iter().map(|r| r.slimmy_bytes).sum();
    let description = format!(
        "Bar chart. {} directories measured; together {} on the original filesystem and {} in Slimmy stores. {}",
        rows.len(),
        mib(total_before),
        mib(total_after),
        rows.iter().map(|r| format!("{}: {} before, {} after.", r.label, mib(r.original_bytes), mib(r.slimmy_bytes))).collect::<Vec<_>>().join(" ")
    );
    let mut out = open(height, "Disk space used by real development directories, before and after Slimmy", &description);
    let _ = writeln!(
        out,
        r#"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="16" fill="{}" stroke="{}"/>"#,
        WIDTH - 1.0,
        height - 1.0,
        card.background,
        card.border
    );
    text(&mut out, left, 36.0, (13, 400), palette.muted, "start", &format!("Real development directories in Slimmy stores · {config}"));
    text(&mut out, left, 70.0, (13, 400), palette.muted, "start", "Original size");
    text(&mut out, left, 100.0, (26, 600), palette.text, "start", &mib(total_before));
    text(&mut out, WIDTH / 2.0, 70.0, (13, 400), palette.muted, "start", "In Slimmy stores");
    text(&mut out, WIDTH / 2.0, 100.0, (26, 600), card.positive, "start", &mib(total_after));
    text(&mut out, left, 150.0, (30, 700), card.positive, "start", &format!("{} disk space", change(total_before, total_after)));
    legend(&mut out, 178.0, &[(palette.baseline, "Original directory"), (palette.primary, "Slimmy store")], &palette);
    for (index, row) in rows.iter().enumerate() {
        let y = top + 14.0 + index as f64 * row_height;
        text(&mut out, left, y + 14.0, (15, 600), palette.text, "start", &row.label);
        text(&mut out, left + row.label.chars().count() as f64 * 8.6 + 12.0, y + 14.0, (12, 400), palette.muted, "start", &row.detail);
        text(&mut out, right, y + 14.0, (15, 600), card.positive, "end", &change(row.original_bytes, row.slimmy_bytes));
        for (offset, bytes, colour) in [(26.0, row.original_bytes, palette.baseline), (56.0, row.slimmy_bytes, palette.primary)] {
            let _ = writeln!(out, r#"<rect x="{left}" y="{:.1}" width="{plot:.1}" height="24" rx="6" fill="{}"/>"#, y + offset, card.track);
            let width = (bytes as f64 / max * plot).max(6.0);
            let _ = writeln!(out, r#"<rect x="{left}" y="{:.1}" width="{width:.1}" height="24" rx="6" fill="{colour}"/>"#, y + offset);
            // The value sits inside its bar when there is room, after it otherwise.
            let label = mib(bytes);
            let inside = width > label.chars().count() as f64 * 7.4 + 20.0;
            let (x, ink) = if inside { (left + 10.0, card.on_bar) } else { (left + width + 8.0, palette.text) };
            text(&mut out, x, y + offset + 16.5, (13, 500), ink, "start", &label);
        }
    }
    let mut y = rows_end + 26.0;
    let _ = writeln!(out, r#"<line x1="{left}" y1="{:.1}" x2="{right:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#, y - 12.0, y - 12.0, palette.grid);
    for line in footer_lines {
        text(&mut out, left, y + 6.0, (11, 400), palette.muted, "start", &line);
        y += 16.0;
    }
    out.push_str("</svg>\n");
    out
}

/// `−67.7 %`, or `+3.0 %` when the store is larger.
fn change(before: u64, after: u64) -> String {
    let saved = if before == 0 { 0.0 } else { (1.0 - after as f64 / before as f64) * 100.0 };
    if saved >= 0.0 { format!("−{saved:.1} %") } else { format!("+{:.1} %", -saved) }
}

pub struct BuildRow {
    pub label: String,
    /// The time on the original filesystem, already formatted.
    pub reference: String,
    /// Wall time relative to the original filesystem (1.0 = the same).
    pub uncompressed: Option<f64>,
    pub compressed: Option<f64>,
}

/// Wall time of real build steps relative to the original filesystem.
pub fn build(groups: &[(String, Vec<BuildRow>)], footer: &str, theme: Theme) -> String {
    let palette = theme.palette();
    let (left, label_width, right) = (24.0, 250.0, 70.0);
    let x0 = left + label_width;
    let plot = WIDTH - x0 - right;
    let (row_height, group_gap, top) = (40.0, 34.0, 112.0);
    let rows: usize = groups.iter().map(|(_, rows)| rows.len()).sum();
    let footer_lines = wrap(footer, 128);
    let height = top + rows as f64 * row_height + groups.len() as f64 * group_gap + 10.0 + footer_lines.len() as f64 * 16.0 + 14.0;
    let worst = groups.iter().flat_map(|(_, rows)| rows.iter()).flat_map(|r| [r.uncompressed, r.compressed]).flatten().fold(1.0f64, f64::max);
    // Whole or half steps on the axis, always showing a little more than the worst case.
    let step = if worst > 4.0 { 1.0 } else { 0.5 };
    let max = ((worst * 1.05) / step).ceil() * step;
    let scale = |ratio: f64| ratio / max * plot;
    let description = format!(
        "Bar chart of wall-clock time relative to the original filesystem (1×). {}",
        groups
            .iter()
            .flat_map(|(group, rows)| rows.iter().map(move |r| {
                let part = |name: &str, value: Option<f64>| value.map(|v| format!(" {name} {v:.2}×")).unwrap_or_default();
                format!(
                    "{group}, {} ({} originally):{}{}.",
                    r.label,
                    r.reference,
                    part("without compression", r.uncompressed),
                    part("with zstd 3", r.compressed)
                )
            }))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let mut out = open(height, "Build time with the managed directory on Slimmy, relative to the original filesystem", &description);
    let card = theme.card();
    let _ = writeln!(
        out,
        r#"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="16" fill="{}" stroke="{}"/>"#,
        WIDTH - 1.0,
        height - 1.0,
        card.background,
        card.border
    );
    text(&mut out, left, 32.0, (18, 600), palette.text, "start", "Build time with the managed directory on Slimmy");
    text(
        &mut out,
        left,
        54.0,
        (13, 400),
        palette.muted,
        "start",
        "Median wall-clock time relative to the same step on the original filesystem (1×). Shorter is better.",
    );
    legend(&mut out, 82.0, &[(palette.secondary, "Slimmy FUSE, no compression"), (palette.primary, "Slimmy FUSE, zstd 3")], &palette);
    let bottom = top + rows as f64 * row_height + groups.len() as f64 * group_gap - 6.0;
    let mut tick = 0.0;
    while tick <= max + 1e-9 {
        let x = x0 + scale(tick);
        let reference = (tick - 1.0).abs() < 1e-9;
        let _ = writeln!(
            out,
            r#"<line x1="{x:.1}" y1="{:.1}" x2="{x:.1}" y2="{bottom:.1}" stroke="{}" stroke-width="{}"{}/>"#,
            top - 8.0,
            if reference { palette.muted } else { palette.grid },
            if reference { 1.5 } else { 1.0 },
            if reference { "" } else { r#" stroke-dasharray="2 4""# }
        );
        let label = if reference {
            "1× original".to_string()
        } else if tick == 0.0 {
            "0".to_string()
        } else {
            format!("{tick}×")
        };
        text(&mut out, x, top - 14.0, (11, if reference { 600 } else { 400 }), palette.muted, "middle", &label);
        tick += step;
    }
    let mut y = top;
    for (group, rows) in groups {
        text(&mut out, left, y + 18.0, (13, 600), palette.text, "start", group);
        y += group_gap;
        for row in rows {
            text(&mut out, left, y + 12.0, (13, 400), palette.text, "start", &row.label);
            text(&mut out, left, y + 27.0, (11, 400), palette.muted, "start", &format!("{} on the original filesystem", row.reference));
            for (offset, value, colour) in [(1.0, row.uncompressed, palette.secondary), (17.0, row.compressed, palette.primary)] {
                match value {
                    Some(ratio) => {
                        bar(&mut out, x0, y + offset, scale(ratio), 14.0, colour);
                        text(
                            &mut out,
                            x0 + scale(ratio).max(1.0) + 6.0,
                            y + offset + 11.0,
                            (12, 400),
                            palette.text,
                            "start",
                            &format!("{ratio:.2}×"),
                        );
                    }
                    None => text(&mut out, x0 + 6.0, y + offset + 11.0, (11, 400), palette.muted, "start", "not measured"),
                }
            }
            y += row_height;
        }
    }
    y += 10.0;
    let _ = writeln!(
        out,
        r#"<line x1="{left}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
        y - 12.0,
        WIDTH - 24.0,
        y - 12.0,
        palette.grid
    );
    for line in footer_lines {
        text(&mut out, left, y + 4.0, (11, 400), palette.muted, "start", &line);
        y += 16.0;
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn well_formed(svg: &str) {
        assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
        assert_eq!(svg.matches("<text").count(), svg.matches("</text>").count());
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }

    #[test]
    fn charts_are_well_formed_in_both_themes_and_describe_their_data() {
        let rows = vec![
            StorageRow {
                label: "JavaScript <node_modules>".into(),
                detail: "12 345 files".into(),
                original_bytes: 200 << 20,
                slimmy_bytes: 60 << 20,
            },
            StorageRow { label: "Already compressed".into(), detail: "9 files".into(), original_bytes: 10 << 20, slimmy_bytes: 11 << 20 },
        ];
        let groups = vec![(
            "Rust & co".to_string(),
            vec![
                BuildRow { label: "cold build".into(), reference: "21.4 s".into(), uncompressed: Some(1.08), compressed: Some(1.21) },
                BuildRow { label: "tests".into(), reference: "3.0 s".into(), uncompressed: None, compressed: Some(5.4) },
            ],
        )];
        for theme in [Theme::Light, Theme::Dark] {
            let svg = storage(&rows, "zstd 3, 128 KiB blocks.", "Measured somewhere, some day.", theme);
            well_formed(&svg);
            assert!(svg.contains("−70.0 %") && svg.contains("+10.0 %") && svg.contains("&lt;node_modules&gt;"));
            assert!(svg.contains("210 MiB on the original filesystem"));
            let svg = build(&groups, &"word ".repeat(80), theme);
            well_formed(&svg);
            assert!(svg.contains("1.21×") && svg.contains("not measured") && svg.contains("Rust &amp; co") && svg.contains("6×"));
        }
        assert_ne!(storage(&rows, "", "", Theme::Light), storage(&rows, "", "", Theme::Dark));
        assert_eq!(mib(3 << 30), "3.00 GiB");
        assert_eq!(wrap("a bb ccc", 4), ["a bb", "ccc"]);
    }
}
