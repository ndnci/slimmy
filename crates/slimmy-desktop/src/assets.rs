//! Icons and brand artwork, embedded in the binary.

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

macro_rules! embed {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/icons/", $name, ".svg")) as &[u8])),*]
    };
}

const ICONS: &[(&str, &[u8])] = embed!(
    "activity",
    "alert",
    "bell",
    "bolt",
    "broom",
    "check",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "circle",
    "clock",
    "close",
    "compress",
    "copy",
    "dashboard",
    "docker",
    "dot",
    "duplicate",
    "external",
    "eye",
    "folder-plus",
    "gauge",
    "globe",
    "info",
    "layers",
    "lifebuoy",
    "lock",
    "minus",
    "monitor",
    "moon",
    "pause",
    "play",
    "plus",
    "projects",
    "refresh",
    "search",
    "settings",
    "shield",
    "storage",
    "sun",
    "trash",
    "undo",
);

pub const MARK: &[u8] = include_bytes!("../../../assets/brand/mark.svg");
pub const MARK_MONO: &[u8] = include_bytes!("../../../assets/brand/mark-mono.svg");
pub const APP_ICON: &[u8] = include_bytes!("../../../assets/brand/app-icon.svg");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix("icons/").and_then(|p| p.strip_suffix(".svg")) {
            return Ok(ICONS.iter().find(|(n, _)| *n == name).map(|(_, bytes)| Cow::Borrowed(*bytes)));
        }
        Ok(match path {
            "brand/mark.svg" => Some(Cow::Borrowed(MARK)),
            "brand/mark-mono.svg" => Some(Cow::Borrowed(MARK_MONO)),
            "brand/app-icon.svg" => Some(Cow::Borrowed(APP_ICON)),
            _ => None,
        })
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(if path.starts_with("icons") { ICONS.iter().map(|(n, _)| SharedString::from(format!("icons/{n}.svg"))).collect() } else { Vec::new() })
    }
}

/// Rasterize an SVG to straight RGBA pixels, for window and tray icons.
pub fn rasterize(svg: &[u8], size: u32) -> Option<Vec<u8>> {
    let tree = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let scale = size as f32 / tree.size().width().max(tree.size().height());
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    // tiny-skia stores premultiplied alpha.
    let mut out = pixmap.take();
    for px in out.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_icon_is_valid_svg_and_rasterizes() {
        for (name, bytes) in super::ICONS {
            assert!(super::rasterize(bytes, 24).is_some(), "{name}");
        }
        for brand in [super::MARK, super::MARK_MONO, super::APP_ICON] {
            let pixels = super::rasterize(brand, 32).unwrap();
            assert!(pixels.chunks(4).any(|p| p[3] > 0));
        }
    }
}
