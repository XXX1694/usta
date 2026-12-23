import re
from dataclasses import dataclass

from textforms.common import ParseError

NUMBER = r"(?:0|[1-9][0-9]*)"
NAME = r"[0-9A-Za-z-]+"
NAMES = rf"{NAME}(?:\.{NAME})*"
VERSION = re.compile(rf"({NUMBER})\.({NUMBER})\.({NUMBER})(?:-({NAMES}))?(\+{NAMES})?")
PLACE = rf"(?:{NUMBER}|[xX*])"
PARTIAL = re.compile(rf"{PLACE}(?:\.{PLACE}){{0,2}}")
CONDITION = re.compile(r"(>=|<=|[=<>~^]?)(.*)", re.DOTALL)


@dataclass(frozen=True)
class Version:
    places: tuple
    prerelease: tuple = ()

    @property
    def key(self):
        names = tuple(
            (0, int(name), "") if name.isdigit() else (1, 0, name) for name in self.prerelease
        )
        return self.places, not self.prerelease, names


def read_prerelease(text):
    if not text:
        return ()
    names = tuple(text.split("."))
    for name in names:
        if name.isdigit() and len(name) > 1 and name[0] == "0":
            raise ParseError(f"leading zero in {name!r}")
    return names


def read_version(text, build_allowed):
    found = VERSION.fullmatch(text)
    if not found or (found[5] and not build_allowed):
        raise ParseError(f"not a version: {text!r}")
    places = tuple(int(found[i]) for i in (1, 2, 3))
    return Version(places, read_prerelease(found[4]))


def read_places(text):
    if not PARTIAL.fullmatch(text):
        return None
    written = text.split(".")
    numbers = []
    for place in written:
        if place in "xX*":
            break
        numbers.append(int(place))
    if any(place not in "xX*" for place in written[len(numbers) :]):
        raise ParseError(f"a number after an open place: {text!r}")
    return numbers


def raised(numbers, place):
    return numbers[:place] + [numbers[place] + 1]


def filled(numbers):
    return Version(tuple(numbers + [0] * (3 - len(numbers))))


@dataclass(frozen=True)
class Bounds:
    low: object = None
    low_open: bool = False
    high: object = None
    high_open: bool = True
    nothing: bool = False
    named: object = None

    def contains(self, version):
        if self.nothing:
            return False
        if self.low and not self.low.key <= version.key:
            return False
        if self.low and self.low_open and self.low.key == version.key:
            return False
        if self.high and not version.key <= self.high.key:
            return False
        return not (self.high and self.high_open and self.high.key == version.key)


def full_bounds(operator, version):
    if operator in ("", "="):
        return Bounds(low=version, high=version, high_open=False, named=version)
    if operator in (">", ">="):
        return Bounds(low=version, low_open=operator == ">", named=version)
    if operator in ("<", "<="):
        return Bounds(high=version, high_open=operator == "<", named=version)
    return Bounds(low=version, high=tilde_or_caret(operator, list(version.places)), named=version)


def tilde_or_caret(operator, numbers):
    if operator == "~":
        return filled(raised(numbers, min(1, len(numbers) - 1)))
    changing = next((i for i, number in enumerate(numbers) if number), len(numbers) - 1)
    return filled(raised(numbers, changing))


def partial_bounds(operator, numbers):
    if not numbers:
        if operator in ("~", "^"):
            raise ParseError(f"{operator} needs a major number")
        return Bounds(nothing=operator in ("<", ">"))
    start, end = filled(numbers), filled(raised(numbers, len(numbers) - 1))
    if operator in ("", "="):
        return Bounds(low=start, high=end)
    if operator in (">", ">="):
        return Bounds(low=end if operator == ">" else start)
    if operator in ("<", "<="):
        return Bounds(high=start if operator == "<" else end)
    return Bounds(low=start, high=tilde_or_caret(operator, numbers))


def read_condition(text, forced=None):
    operator, rest = CONDITION.fullmatch(text).groups()
    if forced:
        operator, rest = forced, text
    numbers = read_places(rest)
    if numbers is None or len(numbers) == 3:
        return full_bounds(operator, read_version(rest, build_allowed=False))
    return partial_bounds(operator, numbers)


def read_alternative(text):
    words = [word for word in text.split(" ") if word]
    if not words:
        raise ParseError("an empty alternative")
    if len(words) == 3 and words[1] == "-":
        return [read_condition(words[0], ">="), read_condition(words[2], "<=")]
    return [read_condition(word) for word in words]


def fits(conditions, version):
    if not all(condition.contains(version) for condition in conditions):
        return False
    if not version.prerelease:
        return True
    named = [condition.named for condition in conditions if condition.named]
    return any(one.prerelease and one.places == version.places for one in named)


def matches(range_text, version_text):
    alternatives = [read_alternative(part) for part in range_text.split("||")]
    version = read_version(version_text, build_allowed=True)
    return any(fits(conditions, version) for conditions in alternatives)
