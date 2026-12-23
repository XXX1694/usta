import math
import os
import re
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FONTS = ROOT / "crates" / "ade-ui" / "assets" / "fonts"
LAYOUT = runpy.run_path(str(HERE / "layout.py"))
ICON = runpy.run_path(str(ROOT / "assets" / "icon" / "build.py"))
SOURCES = [ROOT / "crates" / "ade-ui" / "src" / name for name in ("app.rs", "agent_look.rs", "quit.rs", "smoke.rs")]

WIDTH, HEIGHT = 1600, 1000
SCALE = 1.36
SHIFT = (-72, -44)
APP, FOLDER = LAYOUT["APP"], LAYOUT["FOLDER"]
FLIGHT = 'mv Usta.app /Applications'
HINT = (620, 56)
FIRST_START = (
    ("If macOS stops the first start:", "#ececee"),
    ("System Settings", "#a1a1aa"),
    ("→ Privacy & Security", "#a1a1aa"),
    ("→ Open Anyway", "#2ddcc8"),
)
NAMES = ((APP, 48), (FOLDER, 96))
NAME_DROP = 84
NAME_HEIGHT = 22
ROW = 8.2
GLYPH = 7.6
ADVANCE = GLYPH * 0.6

GROUND = "#070708"
BODY, MIST, DEEP, SPARK = ICON["BODY"], ICON["MIST"], ICON["DEEP"], ICON["SPARK"]
WARM = {"fn", "let", "mut", "impl", "struct", "enum", "match", "if", "else", "for", "in", "while", "pub", "use", "return", "self", "Self", "const", "move", "where", "async", "await"}


def code() -> str:
    lines = []
    for source in SOURCES:
        lines += [line.strip() for line in source.read_text().splitlines() if line.strip()]
    return " ".join(lines)


def tint(token: str) -> str:
    if token in WARM:
        return MIST
    if re.fullmatch(r"\W+", token):
        return DEEP
    return BODY


def written() -> str:
    text = code()
    spots = ICON["outline"]()
    columns = int(480 * SCALE / ADVANCE)
    rows, at = [], 0
    y = 60.0
    while y < 470:
        line = text[at : at + columns]
        at = (at + columns) % max(1, len(text) - columns)
        spans = [
            f'<tspan fill="{tint(token)}">{escape(token)}</tspan>' if token.strip() else token
            for token in re.findall(r"\w+|\s+|[^\w\s]+", line)
        ]
        rows.append(f'<text x="40" y="{y:.2f}" xml:space="preserve">{"".join(spans)}</text>')
        y += ROW / SCALE
    return "\n".join(rows)


def flight() -> str:
    start = (APP[0] + 38, APP[1] + 66)
    end = (FOLDER[0] - 78, FOLDER[1] + 6)
    peak = ((start[0] + end[0]) / 2 + 28, APP[1] + 172)
    steps = 400
    path = []
    for step in range(steps + 1):
        share = step / steps
        rest = 1 - share
        path.append(tuple(rest * rest * a + 2 * rest * share * b + share * share * c for a, b, c in zip(start, peak, end)))
    lengths = [0.0]
    for (x0, y0), (x1, y1) in zip(path, path[1:]):
        lengths.append(lengths[-1] + math.hypot(x1 - x0, y1 - y0))
    total = lengths[-1]
    size = 13.0
    gap = (total - 26) / len(FLIGHT)
    drawn = []
    for index, letter in enumerate(FLIGHT):
        along = gap * (index + 0.5)
        spot = next(i for i, length in enumerate(lengths) if length >= along)
        (x0, y0), (x1, y1) = path[max(0, spot - 2)], path[min(steps, spot + 2)]
        turn = math.degrees(math.atan2(y1 - y0, x1 - x0))
        x, y = path[spot]
        shade = 0.55 + 0.45 * index / len(FLIGHT)
        if letter != " ":
            drawn.append(
                f'<text transform="translate({x:.2f} {y:.2f}) rotate({turn:.2f})" y="5" text-anchor="middle" '
                f'font-size="{size}" fill="{BODY}" fill-opacity="{shade:.2f}">{escape(letter)}</text>'
            )
    (x0, y0), (x1, y1) = path[-12], path[-1]
    turn = math.degrees(math.atan2(y1 - y0, x1 - x0))
    drawn.append(
        f'<path transform="translate({x1:.2f} {y1:.2f}) rotate({turn:.2f})" d="M-9 -8L0 0L-9 8" '
        f'fill="none" stroke="{BODY}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>'
    )
    return "\n".join(drawn)


def first_start() -> str:
    lines = "".join(
        f'<tspan x="{HINT[0]}" y="{HINT[1] + 20 * index}" fill="{color}">{escape(line)}</tspan>'
        for index, (line, color) in enumerate(FIRST_START)
    )
    return f'<text font-family="JetBrains Mono" font-weight="500" font-size="12">{lines}</text>'


def names() -> str:
    return "".join(
        f'<rect x="{x - width / 2}" y="{y + NAME_DROP - NAME_HEIGHT / 2}" width="{width}" height="{NAME_HEIGHT}" rx="6" '
        f'fill="{BODY}" stroke="{GROUND}" stroke-width="6" paint-order="stroke"/>'
        for (x, y), width in NAMES
    )


def scene() -> str:
    left = SHIFT[0]
    top = SHIFT[1]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">
<defs>
<clipPath id="head"><path d="{ICON["HEAD"]}"/></clipPath>
<mask id="open"><rect width="600" height="600" fill="#fff"/><path d="{ICON["EYE"]}" fill="#000"/></mask>
</defs>
<rect width="{WIDTH}" height="{HEIGHT}" fill="{GROUND}"/>
<g transform="translate({left} {top}) scale({SCALE})">
<g mask="url(#open)">
<path d="{ICON["HEAD"]}" fill="{BODY}" fill-opacity=".16"/>
<g clip-path="url(#head)" font-family="JetBrains Mono" font-weight="700" font-size="{GLYPH / SCALE:.3f}">
{written()}
</g>
</g>
<path d="{ICON["EYE"]}" fill="{SPARK}"/>
</g>
<g font-family="JetBrains Mono" font-weight="500">
{flight()}
</g>
{names()}
{first_start()}
</svg>
"""


def font_config(scratch: Path) -> Path:
    config = scratch / "fonts.conf"
    config.write_text(
        '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig>'
        f"<dir>{FONTS}</dir><cachedir>{scratch / 'cache'}</cachedir></fontconfig>"
    )
    return config


def build(target: Path) -> None:
    with tempfile.TemporaryDirectory() as folder:
        scratch = Path(folder)
        source = scratch / "window.svg"
        source.write_text(scene())
        environment = dict(os.environ, FONTCONFIG_FILE=str(font_config(scratch)), PANGOCAIRO_BACKEND="fc")
        for scale, name in ((1, "window.png"), (2, "window@2x.png")):
            subprocess.run(
                ["rsvg-convert", "-z", str(scale), str(source), "-o", str(scratch / name)], check=True, env=environment
            )
            subprocess.run(
                ["sips", "-s", "dpiWidth", str(72 * scale), "-s", "dpiHeight", str(72 * scale), str(scratch / name)],
                check=True,
                stdout=subprocess.DEVNULL,
            )
        subprocess.run(
            ["tiffutil", "-cathidpicheck", str(scratch / "window.png"), str(scratch / "window@2x.png"), "-out", str(scratch / "both.tiff")],
            check=True,
            stderr=subprocess.DEVNULL,
        )
        subprocess.run(["tiffutil", "-lzw", str(scratch / "both.tiff"), "-out", str(target)], check=True, stderr=subprocess.DEVNULL)
        if len(sys.argv) > 1:
            Path(sys.argv[1]).write_bytes((scratch / "window@2x.png").read_bytes())


if __name__ == "__main__":
    build(HERE / "window.tiff")
