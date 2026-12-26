import csv
from datetime import date, datetime, timedelta, timezone

RELEASE = "usage"
FILES = {"day.txt": "day", "week.txt": "week", "month.txt": "month", "first.txt": "first"}
IMAGE = ".dmg"
HEAD = ["time", "name", "count"]
SHAPE = "%Y-%m-%dT%H:%MZ"
READ_AFTER = timedelta(hours=1)


def read_counts(lines):
    counts = {}
    for line in lines:
        tag, name, count = line.rstrip("\n").split("\t")
        if tag == RELEASE and name in FILES:
            counts[FILES[name]] = int(count)
        elif tag != RELEASE and name.endswith(IMAGE):
            counts[tag] = counts.get(tag, 0) + int(count)
    return counts


def read_rows(path):
    if not path.exists():
        return []
    with path.open(newline="") as file:
        return [(row["time"], row["name"], int(row["count"])) for row in csv.DictReader(file)]


def write_rows(path, rows):
    with path.open("w", newline="") as file:
        table = csv.writer(file, lineterminator="\n")
        table.writerow(HEAD)
        table.writerows(rows)


def last_counts(rows):
    return {name: count for _, name, count in rows}


def changes(rows, counts, now):
    known = last_counts(rows)
    changed = [name for name in counts if known.get(name) != counts[name]]
    return [(now.strftime(SHAPE), name, counts[name]) for name in changed]


def came(rows, wanted):
    before = 0
    for time, name, count in rows:
        if name != wanted:
            continue
        read = datetime.strptime(time, SHAPE).replace(tzinfo=timezone.utc)
        yield read - READ_AFTER, count - before if count >= before else count
        before = count


def since(rows):
    return min(time for time, _, _ in rows).split("T")[0]


def monday(day):
    return day - timedelta(days=day.weekday())


def month(day):
    return day.replace(day=1)


def summed(rows, name, period):
    sums = {}
    for when, count in came(rows, name):
        begins = period(when.date())
        sums[begins] = sums.get(begins, 0) + count
    return sums


def days(rows, name, today, count):
    sums = summed(rows, name, lambda day: day)
    shown = [today - timedelta(days=back) for back in reversed(range(count))]
    return [(day, sums.get(day, 0)) for day in shown]


def weeks(rows, name, today, count):
    sums = summed(rows, name, monday)
    shown = [monday(today) - timedelta(weeks=back) for back in reversed(range(count))]
    return [(week, sums.get(week, 0)) for week in shown]


def months(rows, name, today, count):
    sums = summed(rows, name, month)
    place = today.year * 12 + today.month - 1
    numbers = range(place - count + 1, place + 1)
    shown = [date(number // 12, number % 12 + 1, 1) for number in numbers]
    return [(begins, sums.get(begins, 0)) for begins in shown]


def hours(rows, name, today, count):
    since = today - timedelta(days=count - 1)
    sums = [0] * 24
    for when, added in came(rows, name):
        if since <= when.date() <= today:
            sums[when.hour] += added
    return sums


def images(rows):
    counts = last_counts(rows)
    return {name: count for name, count in counts.items() if name not in FILES.values()}
