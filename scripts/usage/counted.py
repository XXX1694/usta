import csv
from datetime import date, datetime, timedelta, timezone

RELEASE = "usage"
REPOSITORY = "repository"
STARS = "stars"
FILES = {"day.txt": "day", "week.txt": "week", "month.txt": "month", "first.txt": "first"}
IMAGE = ".dmg"
VERSION = ".txt"
FIRST_IMAGE = "v0.9.0-beta.36"
HEAD = ["time", "name", "count"]
SHAPE = "%Y-%m-%dT%H:%MZ"
READ_AFTER = timedelta(hours=1)
WEEK = 7


def is_a_version(name):
    return name.startswith("v") and name.endswith(VERSION) and name not in FILES


def version(tag):
    parts = "".join(letter if letter.isdigit() else " " for letter in tag).split()
    return [int(part) for part in parts]


def is_shown(tag):
    return version(tag) >= version(FIRST_IMAGE)


def on_version(name):
    return "on-" + name[: -len(VERSION)]


def read_counts(lines):
    counts = {}
    for line in lines:
        tag, name, count = line.rstrip("\n").split("\t")
        if tag == RELEASE and name in FILES:
            counts[FILES[name]] = int(count)
        elif tag == RELEASE and is_a_version(name):
            counts[on_version(name)] = int(count)
        elif tag == REPOSITORY and name == STARS:
            counts[STARS] = int(count)
        elif tag != RELEASE and name.endswith(IMAGE) and is_shown(tag):
            counts[tag] = counts.get(tag, 0) + int(count)
    return counts


def versions(rows):
    counts = last_counts(rows)
    return {
        name[len("on-") :]: count
        for name, count in counts.items()
        if name.startswith("on-v")
    }


def read_rows(path):
    if not path.exists():
        return []
    with path.open(newline="") as file:
        return [(row["time"], row["name"], int(row["count"])) for row in csv.DictReader(file)]


def read_ours(path):
    with path.open(newline="") as file:
        return {row["tag"]: int(row["count"]) for row in csv.DictReader(file)}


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


def grew(rows, wanted):
    before = None
    for time, name, count in rows:
        if name != wanted:
            continue
        if before is not None:
            read = datetime.strptime(time, SHAPE).replace(tzinfo=timezone.utc)
            yield read - READ_AFTER, count - before
        before = count


def since(rows):
    return min(time for time, _, _ in rows).split("T")[0]


def monday(day):
    return day - timedelta(days=day.weekday())


def month(day):
    return day.replace(day=1)


def summed(rows, name, period, came=came):
    sums = {}
    for when, count in came(rows, name):
        begins = period(when.date())
        sums[begins] = sums.get(begins, 0) + count
    return sums


def days(rows, name, today, count, came=came):
    sums = summed(rows, name, lambda day: day, came)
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


def is_whole(rows, name, begins):
    first = next(came(rows, name), None)
    return first is not None and first[0].date() < begins


def share(rows, part, whole, begins, ends, parts):
    if not (is_whole(rows, part, begins) and is_whole(rows, whole, begins)):
        return None
    sums = {part: 0, whole: 0}
    for name in sums:
        for when, count in came(rows, name):
            if begins <= when.date() < ends:
                sums[name] += count
    if not sums[whole]:
        return None
    return min(100, round(100 * sums[part] / parts / sums[whole]))


def day_in_a_week(rows, today):
    ends = monday(today)
    begins = ends - timedelta(days=WEEK)
    return begins, share(rows, "day", "week", begins, ends, WEEK)


def mondays(begins, ends):
    first = begins + timedelta(days=-begins.weekday() % WEEK)
    return len(range(first.toordinal(), ends.toordinal(), WEEK))


def week_in_a_month(rows, today):
    ends = month(today)
    begins = month(ends - timedelta(days=1))
    return begins, share(rows, "week", "month", begins, ends, mondays(begins, ends))


def hours(rows, name, today, count):
    since = today - timedelta(days=count - 1)
    sums = [0] * 24
    for when, added in came(rows, name):
        if since <= when.date() <= today:
            sums[when.hour] += added
    return sums


def images(rows, ours):
    counts = last_counts(rows)
    tags = [
        name
        for name in counts
        if name not in FILES.values() and name != STARS and not name.startswith("on-")
    ]
    return {tag: max(0, counts[tag] - ours.get(tag, 0)) for tag in tags}


def taken_away(rows, ours):
    counts = last_counts(rows)
    return sum(min(counts[tag], count) for tag, count in ours.items() if tag in counts)
