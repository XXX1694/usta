import math
import os
import random
import re
import subprocess
import tempfile
from pathlib import Path
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FONTS = (HERE / "fonts", ROOT / "crates" / "ade-ui" / "assets" / "fonts")
ICON = ROOT / "assets" / "icon" / "usta-dark.svg"
TARGET = HERE / "preview.png"

WIDTH, HEIGHT = 1280, 640
ICON_X, ICON_Y, ICON_SIZE = 96, 150, 340
TEXT_X = 470
ROW_HEIGHT = 30
GLYPH_SIZE = 15
GLYPH_ADVANCE = 9.0
GLYPH_OPACITY = 0.05
HEAT_RADIUS = 300.0
HEAT_OPACITY = 0.32
TEXT_CENTER = (790, 380)
CLEAR_RADIUS = 300.0
FADE = 260.0
ROW_SHARE = 0.45
SEED = 0x55535441

TOKENS = [
    "fn", "let", "mut", "impl", "struct", "enum", "match", "async", "await", "pub",
    "Ok(())", "Some(x)", "None", "self", "&mut", "->", "=>", "::", "{", "}", "(", ")",
    "<T>", "[..]", "?;", "move", "where", "trait", "dyn", "Vec<u8>", "cx.spawn",
    "window", "notify()", "embers", "temper", "forge", "0x2fd3c1", "40ms", "git diff",
]


def heat(x: float, y: float) -> float:
    cx, cy = ICON_X + ICON_SIZE / 2, ICON_Y + ICON_SIZE / 2
    distance = math.hypot(x - cx, y - cy)
    return max(0.0, 1.0 - distance / HEAT_RADIUS) ** 2


def fade(x: float, y: float) -> float:
    distance = math.hypot((x - TEXT_CENTER[0]) * 0.6, y - TEXT_CENTER[1])
    return min(1.0, max(0.0, (distance - CLEAR_RADIUS * 0.6) / FADE))


def glyph_rows() -> str:
    pick = random.Random(SEED)
    spans = []
    for line in range(HEIGHT // ROW_HEIGHT + 1):
        y = ROW_HEIGHT * line + 20
        if pick.random() > ROW_SHARE:
            continue
        x = 24 + 2 * GLYPH_ADVANCE * pick.randint(0, 6)
        end = WIDTH - 24 - pick.random() * 260
        while x < end:
            token = pick.choice(TOKENS)
            warmth = heat(x, y)
            opacity = (GLYPH_OPACITY * (0.4 + 0.6 * pick.random()) + HEAT_OPACITY * warmth) * fade(x, y)
            if opacity > 0.01:
                color = "#2fd3c1" if warmth > 0.15 else "#ececee"
                spans.append(
                    f'<text x="{x:.1f}" y="{y}" fill="{color}" fill-opacity="{opacity:.3f}">{escape(token)}</text>'
                )
            x += GLYPH_ADVANCE * (len(token) + pick.choice([1, 1, 1, 2, 3]))
    return "\n".join(spans)


def icon() -> str:
    source = ICON.read_text()
    body = re.sub(r"^<svg[^>]*>", "", source.strip()).removesuffix("</svg>")
    return (
        f'<svg x="{ICON_X}" y="{ICON_Y}" width="{ICON_SIZE}" height="{ICON_SIZE}" '
        f'viewBox="0 0 1024 1024">{body}</svg>'
    )


def scene() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">
<defs>
<radialGradient id="ground" cx="28%" cy="50%" r="80%"><stop offset="0" stop-color="#18191d"/><stop offset="1" stop-color="#0e0e10"/></radialGradient>
</defs>
<rect width="{WIDTH}" height="{HEIGHT}" fill="url(#ground)"/>
<g font-family="JetBrains Mono" font-size="{GLYPH_SIZE}">
{glyph_rows()}
</g>
{icon()}
<text x="{TEXT_X}" y="300" font-family="Manrope" font-weight="700" font-size="124" fill="#ececee" letter-spacing="-3">Usta</text>
<text font-family="Manrope" font-weight="500" font-size="34" fill="#a1a1aa">
<tspan x="{TEXT_X + 4}" y="368">The agentic development environment</tspan>
<tspan x="{TEXT_X + 4}" y="414">around your own Claude Code</tspan>
</text>
<text x="{TEXT_X + 4}" y="476" font-family="JetBrains Mono" font-weight="500" font-size="21" fill="#2fd3c1">native · GPU-accelerated · Rust + GPUI · macOS</text>
</svg>
"""


def font_config(scratch: Path) -> Path:
    config = scratch / "fonts.conf"
    config.write_text(
        '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig>'
        + "".join(f"<dir>{folder}</dir>" for folder in FONTS)
        + '<include ignore_missing="yes">/opt/homebrew/etc/fonts/fonts.conf</include>'
        f"<cachedir>{scratch / 'cache'}</cachedir>"
        "</fontconfig>"
    )
    return config


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        scratch = Path(folder)
        source = scratch / "preview.svg"
        source.write_text(scene())
        environment = dict(os.environ, FONTCONFIG_FILE=str(font_config(scratch)), PANGOCAIRO_BACKEND="fc")
        subprocess.run(["rsvg-convert", str(source), "-o", str(TARGET)], check=True, env=environment)
