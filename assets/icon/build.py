import math
import re
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
CANVAS = 1024
TILE = 824
CENTER = CANVAS / 2
CORNER = 185.4
SMOOTHING = 1.528
CORNER_POINTS = 90
MARK = 602.0
SMALL_MARK = 688.0
VIEW = (40.0, 32.0, 460.0)
SMALL_ICON = 64

HEAD = (
    "M120.4 216.4C129.9 127.1 198.3 70.1 285.7 68.2C337 67.2 380.7 81.5 411.1 111.9"
    "C456.7 123.3 489 161.3 490.9 214.5C491.8 260.1 479.5 300 452.9 339.9"
    "C454.8 301.9 439.6 279.1 407.3 270.6L344.6 258.2C321.8 254.4 306.6 265.8 309.4 285.8"
    "C315.1 323.8 333.2 353.2 361.7 377.9L281.9 455.8C283.8 431.1 280 410.2 272.4 393.1L190.7 455.8"
    "C196.4 433 194.5 412.1 188.8 393.1L101.4 438.7C112.8 415.9 118.5 393.1 118.5 372.2L48.2 387.4"
    "C76.7 357 95.7 324.7 103.3 288.6L59.6 286.7C91.9 267.7 112.8 244.9 120.4 216.4Z"
)
EYE = "M245.8 146.1L361.7 184.1C344.6 201.2 319.9 205 297.1 196.4C272.4 186.9 253.4 168.9 245.8 146.1Z"
PUPIL = (301.5, 178.1)
LARGE_EYE = 1.18

THEMES = {
    "dark": {
        "tile": "#0b0b0c",
        "edge": "#ffffff",
        "edge_opacity": 0.12,
        "shadow": 0.35,
        "mark": "#2ddcc8",
    },
    "light": {
        "tile": "#2ddcc8",
        "edge": "#000000",
        "edge_opacity": 0.08,
        "shadow": 0.22,
        "mark": "#050505",
    },
}

ROWS = 11
TOP = 60.0
STEP = 400 / ROWS
ROW_GAP = 10.0
WORD_GAP = 9.0
CURSOR = 15.0
WRITING = 2.3
CLOSING = 0.3
LIT = 1.9
LEAVING = 0.35
SAMPLE = 0.08
AROUND = 54.0
SPARK = "#eafff3"
GLOW = "#5cd67a"
BODY = "#2ddcc8"
MIST = "#9ffbe9"
DEEP = "#1ea796"

ICONSET = [
    ("16x16", 16),
    ("16x16@2x", 32),
    ("32x32", 32),
    ("32x32@2x", 64),
    ("128x128", 128),
    ("128x128@2x", 256),
    ("256x256", 256),
    ("256x256@2x", 512),
    ("512x512", 512),
    ("512x512@2x", 1024),
]


def corner_exponent() -> float:
    circle_gap = math.sqrt(2) - 1
    return -1 / math.log2(1 - circle_gap / (SMOOTHING * math.sqrt(2)))


def squircle() -> str:
    reach = CORNER * SMOOTHING
    near = CENTER - TILE / 2 + reach
    far = CENTER + TILE / 2 - reach
    power = 2 / corner_exponent()
    corners = [(far, near, -90), (far, far, 0), (near, far, 90), (near, near, 180)]
    points = []
    for cx, cy, start in corners:
        for step in range(CORNER_POINTS + 1):
            turn = math.radians(start + 90 * step / CORNER_POINTS)
            cos, sin = math.cos(turn), math.sin(turn)
            x = cx + reach * math.copysign(abs(cos) ** power, cos)
            y = cy + reach * math.copysign(abs(sin) ** power, sin)
            points.append(f"{x:.2f} {y:.2f}")
    return "M" + " L".join(points) + " Z"


def mark(theme: dict, small: bool) -> str:
    side = SMALL_MARK if small else MARK
    scale = side / VIEW[2]
    left = CENTER - side / 2 - VIEW[0] * scale
    top = CENTER - side / 2 - VIEW[1] * scale
    eye = LARGE_EYE if small else 1.0
    return (
        f'<g transform="translate({left:.2f} {top:.2f}) scale({scale:.4f})">'
        f'<path d="{HEAD}" fill="{theme["mark"]}"/>'
        f'<path d="{EYE}" fill="{theme["tile"]}" transform="translate({PUPIL[0]} {PUPIL[1]}) scale({eye}) translate(-{PUPIL[0]} -{PUPIL[1]})"/></g>'
    )


def svg(theme: dict, small: bool) -> str:
    tile = squircle()
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{CANVAS}" height="{CANVAS}" viewBox="0 0 {CANVAS} {CANVAS}">
<defs>
<filter id="shadow" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="12"/></filter>
<clipPath id="inside"><path d="{tile}"/></clipPath>
</defs>
<path d="{tile}" fill="#000000" fill-opacity="{theme["shadow"]}" transform="translate(0 10)" filter="url(#shadow)"/>
<path d="{tile}" fill="{theme["tile"]}"/>
{mark(theme, small)}
<path d="{tile}" clip-path="url(#inside)" fill="none" stroke="{theme["edge"]}" stroke-opacity="{theme["edge_opacity"]}" stroke-width="4"/>
</svg>
"""


def plain() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW[0]:g} {VIEW[1]:g} {VIEW[2]:g} {VIEW[2]:g}">
<path d="{HEAD}{EYE}" fill="#2ddcc8" fill-rule="evenodd"/>
</svg>
"""


def smooth(share: float) -> float:
    share = min(1.0, max(0.0, share))
    return share * share * (3 - 2 * share)


def animated(name: str, values: list[float], length: float, digits: int = 1) -> str:
    listed = ";".join(f"{value:.{digits}f}" for value in values)
    return f'<animate attributeName="{name}" dur="{length:.2f}s" repeatCount="indefinite" values="{listed}"/>'


def outline() -> list[tuple[float, float]]:
    spots: list[tuple[float, float]] = []
    for command, tail in re.findall(r"([MCL])([^MCLZ]*)", HEAD):
        numbers = [float(number) for number in tail.split()]
        points = list(zip(numbers[::2], numbers[1::2]))
        if command != "C":
            spots.append(points[0])
            continue
        start, (first, second, end) = spots[-1], points
        for bend in range(1, 15):
            share, rest = bend / 14, 1 - bend / 14
            weights = (rest**3, 3 * rest**2 * share, 3 * rest * share**2, share**3)
            spots.append(tuple(sum(weight * point[axis] for weight, point in zip(weights, (start, first, second, end))) for axis in (0, 1)))
    return spots


def span(spots: list[tuple[float, float]], top: float) -> tuple[float, float]:
    edges = []
    for y in (top, top + STEP / 4, top + STEP / 2, top + 3 * STEP / 4, top + STEP):
        for (x0, y0), (x1, y1) in zip(spots, spots[1:] + spots[:1]):
            if (y0 > y) != (y1 > y):
                edges.append(x0 + (y - y0) / (y1 - y0) * (x1 - x0))
    return min(edges) - 6, max(edges) + 8


def chance(seed: float) -> float:
    wave = math.sin(seed * 127.1 + 311.7) * 43758.5453
    return wave - math.floor(wave)


def words(row: int, left: float, right: float, y: float) -> str:
    drawn, at, word = [], left, 0
    while at < right - 4:
        seed = row * 17 + word * 3 + 1
        width = min(34 + chance(seed) * 104, right - at)
        kind = chance(seed + 90)
        tint = MIST if kind > 0.82 else DEEP if kind < 0.24 else BODY
        if width > WORD_GAP + 2:
            drawn.append(f'<rect x="{at:.1f}" y="{y:.1f}" width="{width - WORD_GAP:.1f}" height="{STEP - ROW_GAP:.1f}" rx="7" fill="{tint}"/>')
        at += width
        word += 1
    return "".join(drawn)


def alive() -> str:
    length = WRITING + CLOSING + LIT + LEAVING
    moments = [step * SAMPLE for step in range(int(length / SAMPLE) + 1)]
    spots = outline()
    clips, rows = [], []
    for row in range(ROWS):
        top = TOP + row * STEP
        y = top + ROW_GAP / 2
        left, right = span(spots, top)
        done = [min(1.0, max(0.0, (moment / WRITING * (ROWS + 0.12) - row) / 1.12)) for moment in moments]
        reach = [(right - left) * (1 - (1 - share) ** 1.25) for share in done]
        clips.append(f'<clipPath id="row{row}"><rect x="{left:.1f}" y="{top:.1f}" width="{right - left:.1f}" height="{STEP:.1f}">{animated("width", reach, length)}</rect></clipPath>')
        rows.append(f'<g clip-path="url(#row{row})">{words(row, left, right, y)}</g>')
        typing = [1.0 if 0 < share < 1 else 0.0 for share in done]
        rows.append(
            f'<rect x="{left:.1f}" y="{y - 3:.1f}" width="{CURSOR:g}" height="{STEP - ROW_GAP + 6:.1f}" rx="4" fill="{SPARK}" opacity="0">'
            f'{animated("x", [left + width - 4 for width in reach], length)}{animated("opacity", typing, length, 0)}</rect>'
        )
    done_at = WRITING + CLOSING
    gone = [1 - smooth((moment - length + LEAVING) / (LEAVING - SAMPLE)) for moment in moments]
    whole = [smooth((moment - WRITING) / CLOSING) * stays for moment, stays in zip(moments, gone)]
    lit = [smooth((moment - done_at + 0.1) / 0.2) * stays for moment, stays in zip(moments, gone)]
    halo = [value * (150 + 100 * (1 - smooth((moment - done_at - 0.15) / 0.6))) for value, moment in zip(lit, moments)]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW[0] - AROUND:g} {VIEW[1] - AROUND:g} {VIEW[2] + 2 * AROUND:g} {VIEW[2] + 2 * AROUND:g}">
<defs>
<clipPath id="head"><path d="{HEAD}"/></clipPath>
<mask id="open"><rect width="560" height="560" fill="#fff"/><path d="{EYE}" fill="#000"/></mask>
<radialGradient id="halo"><stop offset="0" stop-color="{SPARK}" stop-opacity=".9"/><stop offset=".35" stop-color="{GLOW}" stop-opacity=".45"/><stop offset="1" stop-color="{GLOW}" stop-opacity="0"/></radialGradient>
{"".join(clips)}
</defs>
<g mask="url(#open)">
<path d="{HEAD}" fill="{BODY}" fill-opacity=".18"/>
<g clip-path="url(#head)">{animated("opacity", gone, length, 2)}{"".join(rows)}</g>
<path d="{HEAD}" fill="{BODY}" opacity="0">{animated("opacity", whole, length, 2)}</path>
</g>
<circle cx="{PUPIL[0]}" cy="{PUPIL[1]}" r="0" fill="url(#halo)">{animated("r", halo, length)}</circle>
<path d="{EYE}" fill="{SPARK}" opacity="0">{animated("opacity", lit, length, 2)}</path>
</svg>
"""


def render(source: Path, size: int, target: Path) -> None:
    subprocess.run(
        ["rsvg-convert", "-w", str(size), "-h", str(size), str(source), "-o", str(target)],
        check=True,
    )


def build(name: str, theme: dict) -> None:
    full = HERE / f"usta-{name}.svg"
    small = HERE / f"usta-{name}-small.svg"
    full.write_text(svg(theme, small=False))
    small.write_text(svg(theme, small=True))
    render(full, CANVAS, HERE / f"usta-{name}.png")
    with tempfile.TemporaryDirectory() as scratch:
        iconset = Path(scratch) / f"usta-{name}.iconset"
        iconset.mkdir()
        for label, size in ICONSET:
            render(small if size <= SMALL_ICON else full, size, iconset / f"icon_{label}.png")
        subprocess.run(
            ["iconutil", "-c", "icns", str(iconset), "-o", str(HERE / f"usta-{name}.icns")],
            check=True,
        )


if __name__ == "__main__":
    (HERE / "usta-mark.svg").write_text(plain())
    (HERE / "usta-alive.svg").write_text(alive())
    for theme_name, theme_values in THEMES.items():
        build(theme_name, theme_values)
