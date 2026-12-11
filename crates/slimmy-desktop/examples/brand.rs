//! Regenerates the derived brand assets from the SVG sources in `assets/brand/`:
//!
//! * `logo-light.svg` and `logo-dark.svg`: the mark with the wordmark, for light and dark
//!   backgrounds. The wordmark is set in Lato Heavy and written as outlines, so the files
//!   render the same everywhere without the font.
//! * `png/slimmy-<size>.png`: the application icon at every size packages need.
//! * `slimmy.ico`: the Windows icon, holding the PNG images up to 256 pixels.
//!
//! Run from the repository root with the Lato font installed:
//!
//! ```text
//! cargo run -p slimmy-desktop --example brand
//! ```

use resvg::tiny_skia;
use resvg::usvg;
use std::path::Path;

const ICON_SIZES: [u32; 9] = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const FONT: &str = "font-family=\"Lato\" font-weight=\"900\" font-size=\"80\"";
/// Left edge and baseline of the wordmark, in the logo's coordinates.
const TEXT_X: f32 = 104.0;
const BASELINE: f32 = 78.0;

fn options() -> usvg::Options<'static> {
    let mut options = usvg::Options::default();
    options.fontdb_mut().load_system_fonts();
    options
}

fn parse(svg: &str, options: &usvg::Options) -> usvg::Tree {
    usvg::Tree::from_str(svg, options).unwrap_or_else(|e| panic!("invalid SVG: {e}"))
}

/// Ink bounds of `text` set in the wordmark's font at the wordmark's position.
fn ink(text: &str, options: &usvg::Options) -> tiny_skia::Rect {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"120\"><text x=\"{TEXT_X}\" y=\"{BASELINE}\" {FONT}>{text}</text></svg>"
    );
    let tree = parse(&svg, options);
    // The outlines' bounds: a text element's own box is its line box, ascent to descent.
    let Some(usvg::Node::Text(node)) = tree.root().children().first() else { panic!("no text node") };
    // `None` when nothing was drawn, which also means the font is missing.
    let bounds = node.flattened().abs_bounding_box().filter(|bounds| bounds.width() > 1.0);
    bounds.unwrap_or_else(|| panic!("the Lato font is not installed: `{text}` set in a fallback is not the wordmark"))
}

/// The mark's drawing (everything inside its root element), to embed in the logo.
fn mark_body(root: &Path) -> String {
    let mark = std::fs::read_to_string(root.join("assets/brand/mark.svg")).expect("assets/brand/mark.svg");
    let start = mark.find("<g ").expect("mark drawing");
    let end = mark.rfind("</svg>").expect("end of mark");
    mark[start..end].trim_end().to_string()
}

fn logo(root: &Path, text_colour: &str, dot_colour: &str, options: &usvg::Options) -> String {
    // Dotless ı followed by a round dot in the brand green, as in the original artwork.
    let stem = ink("l", options);
    let upto_i = ink("slı", options);
    let word = ink("slımmy", options);
    let radius = stem.width() * 0.62;
    let dot_x = upto_i.right() - stem.width() / 2.0;
    let dot_y = stem.top() + radius;
    let width = (word.right() + 8.0).ceil();
    let height = 104.0;
    let source = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\">\
         <g transform=\"translate(0 12) scale(1.25)\">{mark}</g>\
         <text x=\"{TEXT_X}\" y=\"{BASELINE}\" {FONT} fill=\"{text_colour}\">slımmy</text>\
         <circle cx=\"{dot_x:.2}\" cy=\"{dot_y:.2}\" r=\"{radius:.2}\" fill=\"{dot_colour}\"/></svg>",
        mark = mark_body(root),
    );
    let tree = parse(&source, options);
    let out = tree.to_string(&usvg::WriteOptions::default());
    // Keep the drawing scalable, and give it a title so it is accessible when shown as an image.
    let open = format!("<svg width=\"{width}\" height=\"{height}\"");
    assert!(out.starts_with(&open), "unexpected SVG header");
    format!("<svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\"{}", &out[open.len()..]).replacen(
        '>',
        ">\n<title>Slimmy</title>",
        1,
    )
}

/// An ICO file whose images are PNG streams, as Windows has accepted since Vista.
fn ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let count = u16::try_from(images.len()).expect("image count");
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&count.to_le_bytes());
    let mut offset = 6 + 16 * u32::from(count);
    for (size, data) in images {
        // A dimension of 256 is written as 0.
        let side = u8::try_from(*size).unwrap_or(0);
        let length = u32::try_from(data.len()).expect("image size");
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += length;
    }
    for (_, data) in images {
        out.extend_from_slice(data);
    }
    out
}

/// Renders an SVG file to PNG, for looking at the result.
fn preview(svg: &Path, png: &Path, options: &usvg::Options) {
    let tree = parse(&std::fs::read_to_string(svg).expect("read SVG"), options);
    let size = tree.size().to_int_size().scale_by(3.0).expect("size");
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).expect("pixmap");
    resvg::render(&tree, tiny_skia::Transform::from_scale(3.0, 3.0), &mut pixmap.as_mut());
    pixmap.save_png(png).expect("write preview");
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let brand = root.join("assets/brand");
    let options = options();

    std::fs::write(brand.join("logo-light.svg"), logo(&root, "#0B3D26", "#12A05C", &options)).expect("write logo-light.svg");
    std::fs::write(brand.join("logo-dark.svg"), logo(&root, "#E8F5EE", "#19E08A", &options)).expect("write logo-dark.svg");

    let icon = std::fs::read_to_string(brand.join("app-icon.svg")).expect("assets/brand/app-icon.svg");
    let tree = parse(&icon, &options);
    let png = brand.join("png");
    std::fs::create_dir_all(&png).expect("create assets/brand/png");
    let mut ico_images = Vec::new();
    for size in ICON_SIZES {
        let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("pixmap");
        let scale = size as f32 / tree.size().width();
        resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
        let encoded = pixmap.encode_png().expect("encode PNG");
        std::fs::write(png.join(format!("slimmy-{size}.png")), &encoded).expect("write PNG");
        if size <= 256 {
            ico_images.push((size, encoded));
        }
    }
    std::fs::write(brand.join("slimmy.ico"), ico(&ico_images)).expect("write slimmy.ico");
    let previews = root.join("target/brand-preview");
    std::fs::create_dir_all(&previews).expect("create target/brand-preview");
    for name in ["logo-light", "logo-dark"] {
        preview(&brand.join(format!("{name}.svg")), &previews.join(format!("{name}.png")), &options);
    }
    println!("brand assets written to {}, previews to {}", brand.display(), previews.display());
}
