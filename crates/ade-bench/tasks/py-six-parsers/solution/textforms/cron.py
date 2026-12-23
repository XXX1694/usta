import calendar
import re
from dataclasses import dataclass
from datetime import datetime, timedelta

from textforms.common import ParseError

MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split()
WEEKDAYS = "sun mon tue wed thu fri sat".split()
SHORT_FORMS = {
    "@hourly": "0 * * * *",
    "@daily": "0 0 * * *",
    "@weekly": "0 0 * * 0",
    "@monthly": "0 0 1 * *",
    "@yearly": "0 0 1 1 *",
}
SEARCH_DAYS = 50 * 366


@dataclass(frozen=True)
class Field:
    low: int
    high: int
    names: dict


MINUTE = Field(0, 59, {})
HOUR = Field(0, 23, {})
MONTH_DAY = Field(1, 31, {})
MONTH = Field(1, 12, {name: number for number, name in enumerate(MONTHS, 1)})
WEEKDAY = Field(0, 6, {name: number for number, name in enumerate(WEEKDAYS)})


def read_digits(text):
    if not re.fullmatch(r"[0-9]{1,2}", text):
        raise ParseError(f"not a number: {text!r}")
    return int(text)


def read_value(field, text, seven=False):
    if text.lower() in field.names:
        return field.names[text.lower()]
    value = read_digits(text)
    high = 7 if seven and field is WEEKDAY else field.high
    if not field.low <= value <= high:
        raise ParseError(f"out of range: {text!r}")
    return value


def read_step(text):
    step = read_digits(text)
    if step == 0:
        raise ParseError("a step of 0")
    return step


def read_item(field, item):
    base, slash, step_text = item.partition("/")
    step = read_step(step_text) if slash else 1
    if base == "*":
        return range(field.low, field.high + 1, step)
    start, hyphen, end = base.partition("-")
    if hyphen:
        first, last = read_value(field, start), read_value(field, end, seven=True)
        if first > last:
            raise ParseError(f"the range runs backwards: {base!r}")
        return range(first, last + 1, step)
    if slash:
        return range(read_value(field, base), field.high + 1, step)
    return [read_value(field, base, seven=True)]


def read_field(field, text):
    values = set()
    for item in text.split(","):
        values.update(read_item(field, item))
    return values


def read_month_days(text):
    items = text.split(",")
    values = set()
    for item in items:
        if item != "L":
            values.update(read_item(MONTH_DAY, item))
    return values, "L" in items


def read_weekdays(text):
    values = set()
    counted = set()
    for item in text.split(","):
        base, sign, count = item.partition("#")
        if not sign:
            values.update(day % 7 for day in read_item(WEEKDAY, item))
            continue
        number = read_digits(count)
        if not 1 <= number <= 5:
            raise ParseError(f"no such week: {item!r}")
        counted.add((read_value(WEEKDAY, base, seven=True) % 7, number))
    return values, counted


class Schedule:
    def __init__(self, expression):
        text = expression.strip(" \t")
        fields = re.split(r"[ \t]+", SHORT_FORMS.get(text, text))
        if len(fields) != 5:
            raise ParseError("five fields are needed")
        self.minutes = sorted(read_field(MINUTE, fields[0]))
        self.hours = sorted(read_field(HOUR, fields[1]))
        self.month_days, self.last_day = read_month_days(fields[2])
        self.months = read_field(MONTH, fields[3])
        self.weekdays, self.counted = read_weekdays(fields[4])
        self.any_month_day = fields[2] == "*"
        self.any_weekday = fields[4] == "*"

    def fits_month_day(self, day):
        last = calendar.monthrange(day.year, day.month)[1]
        return day.day in self.month_days or (self.last_day and day.day == last)

    def fits_weekday(self, day):
        weekday = day.isoweekday() % 7
        return weekday in self.weekdays or (weekday, (day.day + 6) // 7) in self.counted

    def fits_day(self, day):
        if day.month not in self.months:
            return False
        if self.any_month_day:
            return self.any_weekday or self.fits_weekday(day)
        if self.any_weekday:
            return self.fits_month_day(day)
        return self.fits_month_day(day) or self.fits_weekday(day)


def next_run(expression, after):
    schedule = Schedule(expression)
    day = datetime(after.year, after.month, after.day)
    for _ in range(SEARCH_DAYS):
        if schedule.fits_day(day):
            for hour in schedule.hours:
                for minute in schedule.minutes:
                    moment = day.replace(hour=hour, minute=minute)
                    if moment > after:
                        return moment
        day += timedelta(days=1)
    raise ParseError("the expression never matches")
