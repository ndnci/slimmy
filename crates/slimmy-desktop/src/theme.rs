//! Slimmy's design tokens: colours for the light and dark themes, spacing and type scale.
//!
//! Every pairing of text and background below meets WCAG AA for normal text (4.5:1), and
//! accents used as text meet it against the surfaces they sit on. State is never told by
//! colour alone: each status colour comes with an icon and a word in the components.

use gpui::{Global, Hsla, Rgba, WindowAppearance};

fn hex(value: u32) -> Hsla {
    Rgba { r: ((value >> 16) & 0xff) as f32 / 255.0, g: ((value >> 8) & 0xff) as f32 / 255.0, b: (value & 0xff) as f32 / 255.0, a: 1.0 }.into()
}

/// What the user asked for in Settings › Appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    System,
    Light,
    Dark,
}

impl Mode {
    pub fn parse(value: &str) -> Mode {
        match value {
            "light" => Mode::Light,
            "dark" => Mode::Dark,
            _ => Mode::System,
        }
    }

    pub fn is_dark(self, appearance: WindowAppearance) -> bool {
        match self {
            Mode::Light => false,
            Mode::Dark => true,
            Mode::System => matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark),
        }
    }
}

/// A colour for a state, with the soft background it is shown on.
#[derive(Debug, Clone, Copy)]
pub struct Tone {
    pub fg: Hsla,
    pub bg: Hsla,
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub dark: bool,
    /// Window background.
    pub bg: Hsla,
    /// Cards and panels.
    pub surface: Hsla,
    /// Sidebar, table headers, inset areas.
    pub surface_alt: Hsla,
    /// Hovered rows and buttons.
    pub hover: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_faint: Hsla,
    /// Filled primary buttons and the selected navigation item marker.
    pub accent: Hsla,
    pub accent_hover: Hsla,
    /// Text on `accent`.
    pub on_accent: Hsla,
    /// Emerald used as text or icon colour on surfaces.
    pub accent_text: Hsla,
    pub success: Tone,
    pub warning: Tone,
    pub danger: Tone,
    pub info: Tone,
    pub neutral: Tone,
    pub focus: Hsla,
    /// The track of progress bars and meters.
    pub track: Hsla,
    /// Data marks (bars, the area of the storage chart).
    pub data: Hsla,
    pub data_soft: Hsla,
    /// Scrollbar thumbs, at rest and under the pointer.
    pub thumb: Hsla,
    pub thumb_hover: Hsla,
}

impl Theme {
    pub fn light() -> Theme {
        Theme {
            dark: false,
            bg: hex(0xF4F7F5),
            surface: hex(0xFFFFFF),
            surface_alt: hex(0xEDF2EF),
            hover: hex(0xE6EDE9),
            border: hex(0xDDE5E0),
            border_strong: hex(0xC3CFC8),
            text: hex(0x0E1D16),
            text_muted: hex(0x46594F),
            text_faint: hex(0x56675E),
            accent: hex(0x047857),
            accent_hover: hex(0x065F46),
            on_accent: hex(0xFFFFFF),
            accent_text: hex(0x047857),
            success: Tone { fg: hex(0x065F46), bg: hex(0xD1FAE5) },
            warning: Tone { fg: hex(0x8A3B0B), bg: hex(0xFEF0C7) },
            danger: Tone { fg: hex(0xB42318), bg: hex(0xFEE4E2) },
            info: Tone { fg: hex(0x1E4FC2), bg: hex(0xDCE8FD) },
            neutral: Tone { fg: hex(0x3B4B43), bg: hex(0xE6ECE8) },
            focus: hex(0x059669),
            track: hex(0xE3EAE6),
            data: hex(0x0F9D63),
            data_soft: hex(0xBFEBD6),
            thumb: hex(0xB4C2BA),
            thumb_hover: hex(0x7D9187),
        }
    }

    pub fn dark() -> Theme {
        Theme {
            dark: true,
            bg: hex(0x0B110E),
            surface: hex(0x121A16),
            surface_alt: hex(0x0E1512),
            hover: hex(0x1A2520),
            border: hex(0x223029),
            border_strong: hex(0x34463D),
            text: hex(0xE7F0EB),
            text_muted: hex(0xA9BAB1),
            text_faint: hex(0x8A9C93),
            accent: hex(0x34D399),
            accent_hover: hex(0x6EE7B7),
            on_accent: hex(0x03261A),
            accent_text: hex(0x4ADE9F),
            success: Tone { fg: hex(0x6EE7B7), bg: hex(0x0E3B2A) },
            warning: Tone { fg: hex(0xFCD34D), bg: hex(0x3B2B08) },
            danger: Tone { fg: hex(0xFDA29B), bg: hex(0x3F1512) },
            info: Tone { fg: hex(0x93C5FD), bg: hex(0x112847) },
            neutral: Tone { fg: hex(0xC3D0C9), bg: hex(0x1F2A25) },
            focus: hex(0x6EE7B7),
            track: hex(0x1E2A24),
            data: hex(0x34D399),
            data_soft: hex(0x175A3F),
            thumb: hex(0x3A4C43),
            thumb_hover: hex(0x5E7569),
        }
    }

    pub fn for_appearance(mode: Mode, appearance: WindowAppearance) -> Theme {
        if mode.is_dark(appearance) { Theme::dark() } else { Theme::light() }
    }
}

impl Global for Theme {}

/// Base font size in pixels at a text scale of 1. Everything else is in rems, so the user's
/// text scale enlarges the whole interface consistently.
pub const BASE_REM: f32 = 15.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Hsla) -> f32 {
        let rgb = c.to_rgb();
        let channel = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_meets_wcag_aa_in_both_themes() {
        for theme in [Theme::light(), Theme::dark()] {
            for surface in [theme.bg, theme.surface, theme.surface_alt, theme.hover] {
                for (name, text) in [("text", theme.text), ("muted", theme.text_muted), ("faint", theme.text_faint), ("accent", theme.accent_text)] {
                    let ratio = contrast(text, surface);
                    assert!(ratio >= 4.5, "{name} on a surface of the {} theme: {ratio:.2}", if theme.dark { "dark" } else { "light" });
                }
            }
            assert!(contrast(theme.on_accent, theme.accent) >= 4.5);
            assert!(contrast(theme.on_accent, theme.accent_hover) >= 4.5);
            for tone in [theme.success, theme.warning, theme.danger, theme.info, theme.neutral] {
                assert!(contrast(tone.fg, tone.bg) >= 4.5, "status colours on their background");
            }
            // Non-text elements (focus ring, data marks) need 3:1 against the surface.
            assert!(contrast(theme.focus, theme.surface) >= 3.0);
            assert!(contrast(theme.data, theme.surface) >= 3.0);
        }
    }
}
