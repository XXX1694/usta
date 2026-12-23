from textforms.common import Cursor, ParseError

DIGITS = "0123456789"
UNITS = [
    ("w", 7 * 24 * 60 * 60 * 1000),
    ("d", 24 * 60 * 60 * 1000),
    ("h", 60 * 60 * 1000),
    ("m", 60 * 1000),
    ("s", 1000),
    ("ms", 1),
]
SIZES = dict(UNITS)
ORDER = [name for name, _ in UNITS]


def scaled(whole, fraction, size):
    return int(whole + fraction) * size // 10 ** len(fraction)


def read_fraction(cursor):
    if not cursor.accept("."):
        return ""
    fraction = cursor.take_while(DIGITS)
    if not fraction:
        raise ParseError("a digit is missing after the point")
    return fraction


def read_unit(cursor):
    for name in sorted(ORDER, key=len, reverse=True):
        if cursor.accept(name):
            return name
    raise ParseError("a unit is missing")


def read_parts(text):
    cursor = Cursor(text)
    total = 0
    last = -1
    while not cursor.at_end:
        whole = cursor.take_while(DIGITS)
        if not whole:
            raise ParseError("a number is missing")
        fraction = read_fraction(cursor)
        unit = read_unit(cursor)
        place = ORDER.index(unit)
        if place <= last:
            raise ParseError(f"the unit {unit} is out of order")
        last = place
        total += scaled(whole, fraction, SIZES[unit])
        cursor.take_while(" ")
        if fraction and not cursor.at_end:
            raise ParseError("only the last part can have a fraction")
    if last < 0:
        raise ParseError("the duration is empty")
    return total


def read_sixty(cursor):
    digits = cursor.take_while(DIGITS)
    if len(digits) != 2 or int(digits) > 59:
        raise ParseError("minutes and seconds go from 00 to 59")
    return int(digits)


def read_clock(text):
    cursor = Cursor(text)
    hours = cursor.take_while(DIGITS)
    if not hours or not cursor.accept(":"):
        raise ParseError("the hours are missing")
    total = (int(hours) * 60 + read_sixty(cursor)) * 60 * 1000
    if cursor.accept(":"):
        seconds = read_sixty(cursor)
        total += scaled(str(seconds), read_fraction(cursor), 1000)
    if not cursor.at_end:
        raise ParseError("the clock time goes on after its end")
    return total


def parse_duration(text):
    body = text.strip(" ")
    negative = body.startswith("-")
    if body[:1] in ("-", "+"):
        body = body[1:]
    if body == "0":
        return 0
    value = read_clock(body) if ":" in body else read_parts(body)
    return -value if negative else value


def format_duration(milliseconds):
    if milliseconds == 0:
        return "0s"
    rest = abs(milliseconds)
    text = "-" if milliseconds < 0 else ""
    for name, size in UNITS[1:]:
        number, rest = divmod(rest, size)
        if number:
            text += f"{number}{name}"
    return text
