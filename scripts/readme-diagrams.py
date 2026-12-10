#!/usr/bin/env python3
"""Draw the architecture diagram of the README and the documentation, light and dark.

    python3 scripts/readme-diagrams.py

Writes docs/public/diagrams/architecture-{light,dark}.svg. Icons are Tabler's (MIT), read from
the documentation's dependencies: run `pnpm install` first.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ICONS = next(ROOT.glob("node_modules/.pnpm/@tabler+icons@*/node_modules/@tabler/icons/icons/outline"))
OUT = ROOT / "docs/public/diagrams"

THEMES = {
    "light": dict(bg="#ffffff", frame="#d9e4de", card="#f6faf8", line="#d9e4de", text="#12261d", muted="#4f6359",
                  accent="#0b7a45", accent_soft="#e3f4ea", accent_line="#7fcfa5", arrow="#8aa197"),
    "dark": dict(bg="#0d1210", frame="#26332d", card="#131a17", line="#26332d", text="#e8f1ec", muted="#9db0a6",
                 accent="#3ee49b", accent_soft="#123323", accent_line="#1f8f58", arrow="#5f746a"),
}
FONT = "Inter, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
W = 880


def icon(name: str, x: float, y: float, size: float, color: str) -> str:
    """A Tabler outline icon at (x, y), `size` pixels wide."""
    svg = (ICONS / f"{name}.svg").read_text()
    body = re.search(r"<svg[^>]*>(.*)</svg>", svg, re.S).group(1)
    body = re.sub(r'<path stroke="none" d="M0 0h24v24H0z" fill="none"\s*/>', "", body).strip()
    scale = size / 24
    return (f'<g transform="translate({x} {y}) scale({scale})" fill="none" stroke="{color}" stroke-width="1.75" '
            f'stroke-linecap="round" stroke-linejoin="round">{body}</g>')


def mark(x: float, y: float, size: float) -> str:
    """Slimmy's own mark (assets/brand/mark.svg), `size` pixels wide."""
    svg = (ROOT / "assets/brand/mark.svg").read_text()
    body = re.search(r"<svg[^>]*>(.*)</svg>", svg, re.S).group(1)
    body = re.sub(r"<title>.*?</title>|<!--.*?-->", "", body, flags=re.S).strip()
    return f'<g transform="translate({x} {y}) scale({size / 64})">{body}</g>'


def text(x, y, s, size, color, weight=400, anchor="start") -> str:
    return f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{s}</text>'


def arrow(x, y, c) -> str:
    return (f'<path d="M{x} {y} v18" stroke="{c["arrow"]}" stroke-width="1.5" fill="none"/>'
            f'<path d="M{x - 4} {y + 13} L{x} {y + 18} L{x + 4} {y + 13}" stroke="{c["arrow"]}" stroke-width="1.5" fill="none" '
            f'stroke-linecap="round" stroke-linejoin="round"/>')


def diagram(c: dict) -> str:
    parts = []
    pad, inner = 28, W - 56
    y = 28
    # Your environment
    parts.append(icon("device-desktop", pad + 4, y + 2, 22, c["text"]))
    parts.append(text(pad + 38, y + 14, "Your development environment", 16, c["text"], 600))
    parts.append(text(pad + 38, y + 34, "Editors, terminals, build tools and AI agents keep using the same paths", 13, c["muted"]))
    y += 58
    parts.append(arrow(W / 2, y, c))
    y += 28
    # Ecosystems
    chips = ["Rust", "JavaScript", "Python", "PHP", "Go", "JVM", "C / C++", "Docker"]
    cols, gap, ch = 4, 10, 40
    cw = (inner - gap * (cols - 1)) / cols
    for i, name in enumerate(chips):
        cx, cy = pad + (i % cols) * (cw + gap), y + (i // cols) * (ch + gap)
        parts.append(f'<rect x="{cx}" y="{cy}" width="{cw}" height="{ch}" rx="9" fill="{c["card"]}" stroke="{c["line"]}"/>')
        parts.append(text(cx + cw / 2, cy + 25, name, 14, c["text"], 600, "middle"))
    y += 2 * ch + gap + 14
    parts.append(arrow(W / 2, y, c))
    y += 28
    # Slimmy
    box_h = 190
    parts.append(f'<rect x="{pad}" y="{y}" width="{inner}" height="{box_h}" rx="14" fill="{c["bg"]}" stroke="{c["accent_line"]}" stroke-width="1.5"/>')
    parts.append(mark(pad + 18, y + 18, 28))
    parts.append(text(pad + 56, y + 32, "Slimmy", 17, c["text"], 700))
    parts.append(text(pad + 56, y + 52, "A background service, as your user, in the folders you approve", 13, c["muted"]))
    badge_w = 128
    bx = pad + inner - badge_w - 18
    parts.append(f'<rect x="{bx}" y="{y + 20}" width="{badge_w}" height="24" rx="12" fill="{c["accent_soft"]}"/>')
    parts.append(text(bx + badge_w / 2, y + 36, "Never deletes alone", 12, c["accent"], 600, "middle"))
    parts.append(f'<path d="M{pad + 20} {y + 72} H{pad + inner - 20}" stroke="{c["line"]}"/>')
    features = [
        ("scan", "Detection by manifest"), ("file-zip", "Transparent compression"),
        ("copy", "Deduplication"), ("shield-check", "Verified, crash-safe moves"),
        ("gauge", "Pauses under load"), ("arrow-back-up", "Reversible at any time"),
    ]
    half = (inner - 40) / 2
    for i, (name, label) in enumerate(features):
        fx, fy = pad + 20 + (i % 2) * half, y + 92 + (i // 2) * 32
        parts.append(icon(name, fx, fy, 18, c["muted"]))
        parts.append(text(fx + 28, fy + 14, label, 14, c["text"]))
    y += box_h + 14
    parts.append(arrow(W / 2, y, c))
    y += 28
    # Disk
    parts.append(icon("database", pad + 4, y + 2, 22, c["text"]))
    parts.append(text(pad + 38, y + 14, "Your disk", 16, c["text"], 600))
    parts.append(text(pad + 38, y + 34, "Each folder in a checked, compressed store beside it, served at the same path", 13, c["muted"]))
    y += 52
    h = y + 24
    frame = f'<rect x="0.5" y="0.5" width="{W - 1}" height="{h - 1}" rx="16" fill="{c["bg"]}" stroke="{c["frame"]}"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{h}" viewBox="0 0 {W} {h}" font-family="{FONT}">'
            f'<title>How Slimmy fits in</title>{frame}{"".join(parts)}</svg>\n')


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for name, colors in THEMES.items():
        (OUT / f"architecture-{name}.svg").write_text(diagram(colors))
        print(OUT / f"architecture-{name}.svg")


if __name__ == "__main__":
    main()
