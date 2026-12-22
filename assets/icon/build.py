import math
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
MARK = 560.0
SMALL_MARK = 640.0
VIEW = (56.0, 48.0, 428.0)
SMALL_ICON = 64

HEAD = (
    "M92 232C92 130 174 54 278 54C388 54 466 132 466 238C466 270 460 296 447 322"
    "C440 288 416 266 380 266H318C303 266 295 274 297 288C301 334 320 370 350 400"
    "L262 470V404L170 470V398L74 458C88 400 92 330 92 232Z"
)
EYE = "M250 152L350 176A51 51 0 0 1 250 152Z"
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

ROWS = 10
ROW_GAP = 11.0
ROUND = 2.4
WRITING = 2 * ROUND
CLOSING = 0.35
LIT = 2.6
SAMPLE = 0.08
AROUND = 70.0
SPARK = "#eafff3"
GLOW = "#5cd67a"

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
        f'<path d="{EYE}" fill="{theme["tile"]}" transform="translate(300 178) scale({eye}) translate(-300 -178)"/></g>'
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


def written(moment: float, row: int) -> tuple[float, float]:
    closing = smooth((moment - WRITING) / CLOSING)
    turn = (moment / ROUND - row / ROWS) % 1.0
    typed = min(1.0, turn / 0.4)
    share = max(0.0, 1 - (1 - typed) ** 1.6 - smooth((turn - 0.9) / 0.1))
    return max(closing, share), 1.0 if typed < 1 and closing < 0.05 else 0.0


def alive() -> str:
    length = WRITING + CLOSING + LIT
    moments = [step * SAMPLE for step in range(int(length / SAMPLE) + 1)]
    step = 432 / ROWS
    clips, rows = [], []
    for row in range(ROWS):
        y = 46 + row * step + ROW_GAP / 2
        shown = [written(moment, row) for moment in moments]
        widths = [412 * share for share, _ in shown]
        clips.append(f'<clipPath id="row{row}"><rect x="64" y="{y:.1f}" width="412" height="{step - ROW_GAP:.1f}" rx="8">{animated("width", widths, length)}</rect></clipPath>')
        cursor = [max(64.0, 64 + width - 26) for width in widths]
        rows.append(f'<path d="{HEAD}" fill="#2ddcc8" clip-path="url(#row{row})"/>')
        rows.append(
            f'<rect x="64" y="{y:.1f}" width="26" height="{step - ROW_GAP:.1f}" rx="7" fill="{SPARK}" clip-path="url(#head)">'
            f'{animated("x", cursor, length)}{animated("opacity", [on for _, on in shown], length, 0)}</rect>'
        )
    done = WRITING + CLOSING
    whole = [smooth((moment - WRITING) / CLOSING) for moment in moments]
    lit = [smooth((moment - done) / 0.2) * (1 - smooth((moment - length + 0.25) / 0.2)) for moment in moments]
    halo = [value * (150 + 90 * (1 - smooth((moment - done - 0.2) / 0.6))) for value, moment in zip(lit, moments)]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW[0] - AROUND:g} {VIEW[1] - AROUND:g} {VIEW[2] + 2 * AROUND:g} {VIEW[2] + 2 * AROUND:g}">
<defs>
<clipPath id="head"><path d="{HEAD}"/></clipPath>
<mask id="open"><rect width="512" height="512" fill="#fff"/><path d="{EYE}" fill="#000"/></mask>
<radialGradient id="halo"><stop offset="0" stop-color="{SPARK}" stop-opacity=".9"/><stop offset=".35" stop-color="{GLOW}" stop-opacity=".45"/><stop offset="1" stop-color="{GLOW}" stop-opacity="0"/></radialGradient>
{"".join(clips)}
</defs>
<g mask="url(#open)">
<path d="{HEAD}" fill="#2ddcc8" fill-opacity=".18"/>
{"".join(rows)}
<path d="{HEAD}" fill="#2ddcc8" opacity="0">{animated("opacity", whole, length, 2)}</path>
</g>
<circle cx="299" cy="184" r="0" fill="url(#halo)">{animated("r", halo, length)}</circle>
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
