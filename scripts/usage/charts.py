from html import escape
from itertools import count

WIDE = 860
LEFT = 52
RIGHT = 8
TOP = 22
PLOT = 150
LINE = 18
INK = "#737c87"
MARK = "#12988a"
THICKEST = 24
ROUND = 4
NOT_OVER = 0.45
TICKS = 4
LEAST_TICKS = 2
APART = 30
ROW = 26
BAR = 12
NAMES = 150
FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
LETTER = 6.1
AROUND = 12
BADGE = 20


def grouped(number):
    return f"{number:,}".replace(",", "\u202f")


def text(x, y, said, anchor="middle"):
    return f'<text x="{x:.1f}" y="{y:.1f}" text-anchor="{anchor}">{escape(said)}</text>'


def picture(high, named, parts):
    return "\n".join(
        [
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDE} {high}" width="{WIDE}" height="{high}" role="img" aria-label="{escape(named)}">',
            f'<g font-family="{FONT}" font-size="12" fill="{INK}">',
            *parts,
            "</g>",
            "</svg>",
            "",
        ]
    )


def scale(most):
    steps = (lead * 10**power for power in count() for lead in (1, 2, 5))
    step = next(step for step in steps if step * TICKS >= most)
    lines = max(-(-most // step), LEAST_TICKS)
    return range(0, lines * step + 1, step)


def column(x, wide, high, bottom, shade):
    bend = min(ROUND, wide / 2, high)
    top = bottom - high
    return (
        f'<path fill="{MARK}" fill-opacity="{shade}" d="M{x:.1f} {bottom}V{top + bend:.1f}'
        f"Q{x:.1f} {top:.1f} {x + bend:.1f} {top:.1f}H{x + wide - bend:.1f}"
        f'Q{x + wide:.1f} {top:.1f} {x + wide:.1f} {top + bend:.1f}V{bottom}Z"/>'
    )


def columns(named, values, below, is_going=True):
    ticks = scale(max(values))
    slot = (WIDE - LEFT - RIGHT) / len(values)
    wide = min(THICKEST, slot - max(2, slot * 0.3))
    bottom = TOP + PLOT
    parts = []
    for tick in ticks:
        y = bottom - PLOT * tick / ticks[-1]
        parts.append(f'<path stroke="{INK}" stroke-opacity="0.25" d="M{LEFT} {y:.1f}H{WIDE - RIGHT}"/>')
        parts.append(text(LEFT - 8, y + 4, grouped(tick), "end"))
    last = len(values) - 1
    highest = values.index(max(values))
    said = {last, highest} if (last - highest) * slot > APART else {last}
    for place, value in enumerate(values):
        middle = LEFT + slot * (place + 0.5)
        high = PLOT * value / ticks[-1]
        shade = NOT_OVER if is_going and place == last else 1
        if value:
            parts.append(column(middle - wide / 2, wide, high, bottom, shade))
        if value and place in said:
            parts.append(text(middle, bottom - high - 6, grouped(value)))
    for line, (name, labels) in enumerate(below):
        y = bottom + LINE * (line + 1)
        if name:
            parts.append(text(LEFT - 8, y, name, "end"))
        for place, label in labels:
            parts.append(under(LEFT + slot * (place + 0.5), y, label))
    return picture(bottom + LINE * len(below) + 6, named, parts)


def under(x, y, label):
    if x + len(label) * LETTER / 2 > WIDE:
        return text(WIDE, y, label, "end")
    return text(x, y, label)


def every(labels, step):
    last = len(labels) - 1
    return [(place, label) for place, label in enumerate(labels) if (last - place) % step == 0]


def rows(named, pairs):
    most = max((value for _, value in pairs), default=0) or 1
    room = WIDE - NAMES - RIGHT - 60
    parts = []
    for place, (name, value) in enumerate(pairs):
        y = ROW * place + ROW / 2
        long = room * value / most
        parts.append(text(NAMES - 10, y + 4, name, "end"))
        if value:
            bend = min(ROUND, long)
            parts.append(
                f'<path fill="{MARK}" d="M{NAMES} {y - BAR / 2}H{NAMES + long - bend:.1f}'
                f"Q{NAMES + long:.1f} {y - BAR / 2} {NAMES + long:.1f} {y - BAR / 2 + bend:.1f}"
                f"V{y + BAR / 2 - bend:.1f}Q{NAMES + long:.1f} {y + BAR / 2} {NAMES + long - bend:.1f} {y + BAR / 2}"
                f'H{NAMES}Z"/>'
            )
        parts.append(text(NAMES + long + 8, y + 4, grouped(value), "start"))
    return picture(ROW * max(len(pairs), 1), named, parts)


def badge(name, value):
    boxes = [round(len(said) * LETTER) + AROUND for said in (name, value)]
    wide = sum(boxes)
    middles = (boxes[0] / 2, boxes[0] + boxes[1] / 2)
    letters = [
        f'<text x="{middle}" y="14" textLength="{box - AROUND}">{escape(said)}</text>'
        for said, box, middle in zip((name, value), boxes, middles)
    ]
    return "\n".join(
        [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{BADGE}" role="img" aria-label="{escape(name)}: {escape(value)}">',
            f'<path fill="#555" d="M0 0h{boxes[0]}v{BADGE}H0z"/>',
            f'<path fill="#18181b" d="M{boxes[0]} 0h{boxes[1]}v{BADGE}h-{boxes[1]}z"/>',
            '<g fill="#fff" text-anchor="middle" font-family="Verdana, Geneva, DejaVu Sans, sans-serif" font-size="11">',
            *letters,
            "</g>",
            "</svg>",
            "",
        ]
    )
