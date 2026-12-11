#!/usr/bin/env python3
"""Compose the README's presentation image from two real screenshots.

    presentation.py LIGHT.png DARK.png OUT.png [MARK.png]

Also imported by publish.py, which calls compose(light, dark, out).

The light screenshot fills the frame; the dark one shows to the right of a diagonal cut. Around
them: the name, a headline, and a footer saying they are actual application screenshots.
Needs Pillow and the Inter font (fonts-inter).
"""
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

W, H = 1680, 1200
INK = (16, 42, 31)
MUTED = (74, 99, 88)
FAINT = (98, 128, 114)
ACCENT = (11, 122, 69)
MARK = Path(__file__).resolve().parents[2] / "assets/brand/png/slimmy-256.png"


def font(weight: str, size: int) -> ImageFont.FreeTypeFont:
    path = subprocess.run(["fc-match", "-f", "%{file}", f"Inter:style={weight}"], capture_output=True, text=True).stdout
    return ImageFont.truetype(path, size)


def spaced(draw: ImageDraw.ImageDraw, xy, text: str, fnt, fill, spacing: float = 3.2, anchor_right: bool = False):
    """Letter-spaced capitals."""
    widths = [draw.textlength(c, font=fnt) for c in text]
    total = sum(widths) + spacing * (len(text) - 1)
    x, y = xy
    if anchor_right:
        x -= total
    for c, w in zip(text, widths):
        draw.text((x, y), c, font=fnt, fill=fill)
        x += w + spacing
    return total


def compose(light_path: str, dark_path: str, out_path: str, mark_path: str = str(MARK)) -> None:
    canvas = Image.new("RGB", (W, H), (240, 247, 243))
    # A soft wash of the brand colour in the top right corner.
    glow = Image.new("L", (W, H), 0)
    ImageDraw.Draw(glow).ellipse((W - 760, -420, W + 300, 520), fill=150)
    glow = glow.filter(ImageFilter.GaussianBlur(160))
    canvas.paste(Image.new("RGB", (W, H), (214, 240, 226)), (0, 0), glow)
    draw = ImageDraw.Draw(canvas)

    mark = Image.open(mark_path).convert("RGBA").resize((52, 52), Image.LANCZOS)
    canvas.paste(mark, (90, 62), mark)
    draw.text((154, 64), "Slimmy", font=font("Bold", 34), fill=INK)
    small = font("Medium", 14)
    spaced(draw, (W - 90, 80), "BUILD MORE · STORE LESS", small, MUTED, anchor_right=True)

    draw.text((88, 150), "Your disk, back from your builds.", font=font("Bold", 58), fill=INK)
    draw.text(
        (90, 230),
        "Finds dependencies, build output and caches, and compresses them where they are. Tools never notice.",
        font=font("Regular", 21),
        fill=MUTED,
    )
    spaced(draw, (W - 90, 238), "LIGHT  /  DARK", small, MUTED, anchor_right=True)

    # The screenshots, cut along a diagonal.
    box = (90, 290, W - 90, 1090)
    bw, bh = box[2] - box[0], box[3] - box[1]

    def fit(path: str) -> Image.Image:
        shot = Image.open(path).convert("RGB")
        scale = max(bw / shot.width, bh / shot.height)
        shot = shot.resize((round(shot.width * scale), round(shot.height * scale)), Image.LANCZOS)
        return shot.crop((0, 0, bw, bh))

    light, dark = fit(light_path), fit(dark_path)
    cut = Image.new("L", (bw, bh), 0)
    ImageDraw.Draw(cut).polygon([(bw * 0.62, 0), (bw, 0), (bw, bh), (bw * 0.44, bh)], fill=255)
    shot = light.copy()
    shot.paste(dark, (0, 0), cut)

    corners = Image.new("L", (bw, bh), 0)
    ImageDraw.Draw(corners).rounded_rectangle((0, 0, bw - 1, bh - 1), radius=22, fill=255)
    shadow = Image.new("L", (W, H), 0)
    ImageDraw.Draw(shadow).rounded_rectangle((box[0], box[1] + 14, box[2], box[3] + 14), radius=26, fill=70)
    shadow = shadow.filter(ImageFilter.GaussianBlur(26))
    canvas.paste(Image.new("RGB", (W, H), (150, 180, 165)), (0, 0), shadow)
    canvas.paste(shot, box[:2], corners)
    draw = ImageDraw.Draw(canvas)
    draw.rounded_rectangle(box, radius=22, outline=(205, 222, 213), width=1)

    footer = font("Medium", 13)
    spaced(draw, (90, 1132), "RUST · GPUI · FUSE  /  LINUX · MACOS · WINDOWS", footer, FAINT)
    label = "ACTUAL APPLICATION SCREENSHOTS"
    width = spaced(ImageDraw.Draw(Image.new("RGB", (1, 1))), (0, 0), label, footer, FAINT)
    x = (W - width) / 2
    draw.rounded_rectangle((x - 18, 1118, x + width + 18, 1156), radius=6, outline=(170, 198, 184), width=1)
    spaced(draw, (x, 1132), label, footer, FAINT)
    bold = font("Bold", 13)
    # A small north-east arrow, drawn: not every font has the glyph.
    end = W - 90 - 16
    ax, ay = W - 90 - 9, 1134
    draw.line((ax, ay + 9, ax + 9, ay), fill=FAINT, width=2)
    draw.line((ax + 2, ay, ax + 9, ay, ax + 9, ay + 7), fill=FAINT, width=2)
    name_width = spaced(ImageDraw.Draw(Image.new("RGB", (1, 1))), (0, 0), "NDNCI", bold, INK)
    spaced(draw, (end - name_width, 1132), "NDNCI", bold, INK)
    spaced(draw, (end - name_width - 8, 1132), "CREATED BY", footer, FAINT, anchor_right=True)

    canvas.save(out_path, optimize=True)


if __name__ == "__main__":
    compose(*sys.argv[1:5])
