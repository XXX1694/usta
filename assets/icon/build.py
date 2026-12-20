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
MARK = 704.0
SPREAD = 0.27
SMALL = 0.15
LARGE = 0.24
HALO_RADIUS = 330
SMALL_ICON = 64

BRIGHT, MID, DIM = "bright", "mid", "dim"

EMBERS = [
    (None, 0.65, BRIGHT),
    (0, 0.05, DIM),
    (60, 0.35, MID),
    (120, 0.65, BRIGHT),
    (180, 0.35, MID),
    (240, 0.05, DIM),
    (300, 0.65, BRIGHT),
]

THEMES = {
    "dark": {
        "inner": "#1c1d21",
        "outer": "#111113",
        "edge": "#ffffff",
        "edge_opacity": 0.08,
        "shadow": 0.35,
        "glow": "#2fd3c1",
        "halo": 0.12,
        "embers": {
            BRIGHT: ("#2fd3c1", 1.0, 0.6),
            MID: ("#2fd3c1", 0.6, 0.3),
            DIM: ("#2fd3c1", 0.3, 0.0),
        },
        "small": {
            BRIGHT: ("#2fd3c1", 1.0, 0.0),
            MID: ("#2fd3c1", 0.75, 0.0),
            DIM: ("#2fd3c1", 0.5, 0.0),
        },
    },
    "light": {
        "inner": "#fcfcfd",
        "outer": "#ededf0",
        "edge": "#000000",
        "edge_opacity": 0.06,
        "shadow": 0.18,
        "glow": "#2fd3c1",
        "halo": 0.10,
        "embers": {
            BRIGHT: ("#14a394", 1.0, 0.35),
            MID: ("#4fc3b6", 1.0, 0.15),
            DIM: ("#a3e4dc", 1.0, 0.0),
        },
        "small": {
            BRIGHT: ("#14a394", 1.0, 0.0),
            MID: ("#3bb8aa", 1.0, 0.0),
            DIM: ("#86d7cd", 1.0, 0.0),
        },
    },
}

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


def ember_circles(palette: dict) -> tuple[str, str]:
    glows, dots = [], []
    for angle, swell, level in EMBERS:
        color, opacity, glow = palette[level]
        if angle is None:
            x, y = CENTER, CENTER
        else:
            x = CENTER + MARK * SPREAD * math.cos(math.radians(angle))
            y = CENTER + MARK * SPREAD * math.sin(math.radians(angle))
        radius = MARK * (SMALL + (LARGE - SMALL) * swell) / 2
        circle = f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{radius:.2f}"'
        if glow > 0:
            glows.append(f'{circle} fill="{color}" fill-opacity="{glow}" filter="url(#glow)"/>')
        dots.append(f'{circle} fill="{color}" fill-opacity="{opacity}"/>')
    return "\n".join(glows), "\n".join(dots)


def svg(theme: dict, small: bool) -> str:
    tile = squircle()
    glows, dots = ember_circles(theme["small" if small else "embers"])
    halo = 0.0 if small else theme["halo"]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{CANVAS}" height="{CANVAS}" viewBox="0 0 {CANVAS} {CANVAS}">
<defs>
<radialGradient id="tile" cx="50%" cy="40%" r="70%"><stop offset="0" stop-color="{theme["inner"]}"/><stop offset="1" stop-color="{theme["outer"]}"/></radialGradient>
<radialGradient id="halo" cx="50%" cy="50%" r="50%"><stop offset="0" stop-color="{theme["glow"]}" stop-opacity="{halo}"/><stop offset="1" stop-color="{theme["glow"]}" stop-opacity="0"/></radialGradient>
<filter id="shadow" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="12"/></filter>
<filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="18"/></filter>
<clipPath id="inside"><path d="{tile}"/></clipPath>
</defs>
<path d="{tile}" fill="#000000" fill-opacity="{theme["shadow"]}" transform="translate(0 10)" filter="url(#shadow)"/>
<path d="{tile}" fill="url(#tile)"/>
<g clip-path="url(#inside)">
<circle cx="{CENTER}" cy="{CENTER}" r="{HALO_RADIUS}" fill="url(#halo)"/>
{glows}
{dots}
<path d="{tile}" fill="none" stroke="{theme["edge"]}" stroke-opacity="{theme["edge_opacity"]}" stroke-width="4"/>
</g>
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
    for theme_name, theme_values in THEMES.items():
        build(theme_name, theme_values)
