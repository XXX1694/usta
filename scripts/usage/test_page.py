import sys
import tempfile
import unittest
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from random import Random
from xml.etree import ElementTree

import counted
import page

REPOSITORY = "harbor/app"
SATURDAY = datetime(2026, 12, 26, 14, 7, tzinfo=timezone.utc)
OURS = {"v0.9.0-beta.36": 2, "v0.10.0-beta.38": 1}
MORNING = [0, 0, 1, 3, 7, 9, 8, 6, 5, 4, 4, 3, 3, 4, 5, 4, 3, 3, 2, 2, 1, 1, 0, 0]


def lines(day=0, week=0, month=0, first=0, images=(), versions=(), stars=None):
    counters = {"day": day, "week": week, "month": month, "first": first}
    told = [f"usage\t{name}.txt\t{count}\n" for name, count in counters.items()]
    if stars is not None:
        told.append(f"repository\tstars\t{stars}\n")
    told += [f"usage\t{tag}.txt\t{count}\n" for tag, count in versions]
    return told + [f"{tag}\tUsta.dmg\t{count}\n" for tag, count in images]


def invented(folder, until=SATURDAY, length=75):
    chance = Random(7)
    counts = dict.fromkeys(("day", "week", "month", "first"), 0)
    images = {}
    people = {}
    for hour in range(length * 24, -1, -1):
        now = until - timedelta(hours=hour)
        used = now - timedelta(hours=1)
        share = 1 - hour / (length * 24)
        if used.hour == 0 and used.day % 9 == 1:
            images[f"v0.{9 + len(images)}.0-beta.{36 + 2 * len(images)}"] = 0
        weekend = 0.5 if used.weekday() > 4 else 1
        for _ in range(chance.choices(range(9), weights=range(9, 0, -1))[0]):
            if chance.random() * 9 > MORNING[used.hour] * share * weekend:
                continue
            who = chance.randrange(int(12 + 150 * share))
            seen = people.setdefault(who, {"first": True})
            marks = {
                "day": used.date(),
                "week": counted.monday(used.date()),
                "month": counted.month(used.date()),
                "first": True,
            }
            fresh = {name for name, mark in marks.items() if seen.get(name) != mark}
            if len(seen) == 1:
                fresh.add("first")
            seen.update(marks)
            for name in fresh:
                counts[name] += 1
            if images and chance.random() < 0.5:
                images[list(images)[-1]] += 1
        page.draw(folder, REPOSITORY, lines(**counts, images=images.items()), now, OURS)


class Reading(unittest.TestCase):
    def test_only_the_counters_and_the_images_are_read(self):
        told = lines(4, 3, 2, 1, [("v0.9.0-beta.36", 7)], [("v0.12.0-beta.39", 5)], 12)
        told += ["v0.9.0-beta.36\tnotes.md\t99\n", "usage\tother.txt\t5\n"]
        told += ["repository\tforks\t3\n", "usage\tstars\t8\n"]
        wanted = {
            "day": 4,
            "week": 3,
            "month": 2,
            "first": 1,
            "stars": 12,
            "v0.9.0-beta.36": 7,
            "on-v0.12.0-beta.39": 5,
        }
        self.assertEqual(counted.read_counts(told), wanted)
        self.assertEqual(counted.versions([("2026-12-26T14:07Z", "on-v0.12.0-beta.39", 5)]), {"v0.12.0-beta.39": 5})

    def test_a_download_before_the_counter_is_not_read(self):
        old = [("v0.8.0-beta.35", 3), ("v0.1.0-beta", 7), ("v0.9.0-beta.35", 1)]
        new = [("v0.9.0-beta.36", 4), ("v0.10.0-beta.37", 5), ("v1.0.0", 6)]
        read = counted.read_counts(lines(images=old + new))
        self.assertEqual([tag for tag in read if tag.startswith("v")], [tag for tag, _ in new])

    def test_a_row_is_written_only_for_what_changed(self):
        rows = counted.changes([], {"day": 1, "week": 1}, SATURDAY)
        self.assertEqual(len(rows), 2)
        self.assertEqual(counted.changes(rows, {"day": 1, "week": 1}, SATURDAY), [])
        later = counted.changes(rows, {"day": 2, "week": 1}, SATURDAY)
        self.assertEqual(later, [("2026-12-26T14:07Z", "day", 2)])


class Summing(unittest.TestCase):
    rows = [
        ("2026-12-26T05:07Z", "day", 3),
        ("2026-12-27T00:07Z", "day", 5),
        ("2026-12-27T01:07Z", "day", 6),
        ("2026-12-28T10:07Z", "day", 7),
    ]

    def test_a_reading_belongs_to_the_hour_before_it(self):
        days = counted.days(self.rows, "day", date(2026, 12, 28), 4)
        self.assertEqual([count for _, count in days], [0, 5, 1, 1])
        hours = counted.hours(self.rows, "day", date(2026, 12, 28), 30)
        self.assertEqual({hour: count for hour, count in enumerate(hours) if count}, {0: 1, 4: 3, 9: 1, 23: 2})

    def test_a_week_begins_on_monday_and_a_month_on_its_first_day(self):
        weeks = counted.weeks(self.rows, "day", date(2026, 12, 28), 2)
        self.assertEqual(weeks, [(date(2026, 12, 21), 6), (date(2026, 12, 28), 1)])
        months = counted.months(self.rows, "day", date(2027, 1, 3), 2)
        self.assertEqual(months, [(date(2026, 12, 1), 7), (date(2027, 1, 1), 0)])

    def test_a_file_that_was_put_there_anew_takes_nobody_away(self):
        rows = self.rows + [("2026-12-28T11:07Z", "day", 2)]
        days = counted.days(rows, "day", date(2026, 12, 28), 1)
        self.assertEqual(days, [(date(2026, 12, 28), 3)])


class Stars(unittest.TestCase):
    rows = [
        ("2026-12-26T05:07Z", "stars", 40),
        ("2026-12-26T09:07Z", "stars", 43),
        ("2026-12-27T00:07Z", "stars", 44),
        ("2026-12-27T12:07Z", "stars", 42),
        ("2026-12-28T10:07Z", "stars", 47),
        ("2026-12-28T10:07Z", "v0.9.0-beta.36", 9),
    ]

    def test_the_first_reading_is_where_the_count_begins_and_a_star_taken_back_is_taken_away(self):
        days = counted.days(self.rows, "stars", date(2026, 12, 28), 4, counted.grew)
        self.assertEqual([count for _, count in days], [0, 4, -2, 5])

    def test_the_stars_are_no_download(self):
        self.assertEqual(counted.images(self.rows, {}), {"v0.9.0-beta.36": 9})

    def test_the_page_tells_the_stars_and_a_day_never_shows_less_than_nothing(self):
        with tempfile.TemporaryDirectory() as room:
            folder = Path(room)
            page.draw(folder, REPOSITORY, lines(stars=40), SATURDAY - timedelta(days=2), {})
            page.draw(folder, REPOSITORY, lines(stars=38), SATURDAY - timedelta(days=1), {})
            page.draw(folder, REPOSITORY, lines(stars=45), SATURDAY, {})
            told = (folder / "README.md").read_text()
            drawn = (folder / "stars.svg").read_text()
        self.assertIn("45 in all. · Всего 45.", told)
        self.assertIn("Stars are the number GitHub shows on the page of the repository", told)
        self.assertIn("It names nobody.", told)
        self.assertIn("Оно никого не называет.", told)
        self.assertIn(">7</text>", drawn)
        self.assertNotIn(">40</text>", drawn)
        self.assertNotIn(">-2</text>", drawn)
        self.assertEqual(drawn.count("<path fill="), 1, "only the last day has a column")


class Ours(unittest.TestCase):
    rows = [
        ("2026-12-27T05:07Z", "day", 3),
        ("2026-12-27T05:07Z", "v0.9.0-beta.36", 9),
        ("2026-12-28T05:07Z", "v0.10.0-beta.38", 1),
    ]

    def test_our_own_checks_are_taken_away_and_never_below_nothing(self):
        ours = {"v0.9.0-beta.36": 2, "v0.10.0-beta.38": 4, "v0.11.0-beta.40": 5}
        shown = counted.images(self.rows, ours)
        self.assertEqual(shown, {"v0.9.0-beta.36": 7, "v0.10.0-beta.38": 0})
        self.assertEqual(counted.taken_away(self.rows, ours), 3)

    def test_the_file_of_our_checks_can_be_read(self):
        for tag, count in counted.read_ours(page.OURS).items():
            self.assertTrue(counted.is_shown(tag), tag)
            self.assertGreater(count, 0, tag)


def habit(begins, length, people, comes):
    counts = dict.fromkeys(("day", "week", "month"), 0)
    rows = [(f"{begins}T12:07Z", name, 0) for name in counts]
    weeks, months = set(), set()
    for back in range(1, length + 1):
        day = begins + timedelta(days=back)
        if not comes(day):
            continue
        counts["day"] += people
        for name, period, seen in (
            ("week", counted.monday(day), weeks),
            ("month", counted.month(day), months),
        ):
            counts[name] += 0 if period in seen else people
            seen.add(period)
        rows += [(f"{day}T12:07Z", name, count) for name, count in counts.items()]
    return rows


def on_the_fifteenth(day):
    return day.day == 15


class Returning(unittest.TestCase):
    def rows(self, begins, length, people, every):
        return habit(begins, length, people, lambda day: not day.toordinal() % every)

    def test_who_comes_every_day_is_everybody(self):
        rows = self.rows(date(2026, 11, 29), 60, 20, every=1)
        week = counted.day_in_a_week(rows, date(2027, 1, 13))
        self.assertEqual(week, (date(2027, 1, 4), 100))
        month = counted.week_in_a_month(rows, date(2027, 1, 13))
        self.assertEqual(month, (date(2026, 12, 1), 100), "31 days, four Mondays")

    def test_who_comes_once_a_week_is_a_seventh_of_it(self):
        rows = self.rows(date(2026, 11, 29), 60, 20, every=7)
        self.assertEqual(counted.day_in_a_week(rows, date(2027, 1, 13))[1], 14)

    def test_a_month_is_as_many_weeks_as_begin_in_it(self):
        self.assertEqual(counted.mondays(date(2026, 11, 1), date(2026, 12, 1)), 5)
        self.assertEqual(counted.mondays(date(2026, 12, 1), date(2027, 1, 1)), 4)
        self.assertEqual(counted.mondays(date(2027, 2, 1), date(2027, 3, 1)), 4)
        self.assertEqual(counted.mondays(date(2027, 3, 1), date(2027, 4, 1)), 5)

    def test_who_comes_one_day_a_month_is_one_of_its_weeks(self):
        rows = habit(date(2026, 10, 25), 80, 20, on_the_fifteenth)
        november = counted.week_in_a_month(rows, date(2026, 12, 9))
        self.assertEqual(november, (date(2026, 11, 1), 20), "five Mondays")
        december = counted.week_in_a_month(rows, date(2027, 1, 13))
        self.assertEqual(december, (date(2026, 12, 1), 25), "four Mondays")

    def test_who_comes_one_day_of_every_week_is_everybody_or_four_weeks_of_five(self):
        rows = habit(date(2026, 1, 25), 400, 20, lambda day: day.weekday() == 2)
        november = counted.week_in_a_month(rows, date(2026, 12, 9))
        self.assertEqual(november, (date(2026, 11, 1), 80), "its fifth Wednesday is the second of December")
        december = counted.week_in_a_month(rows, date(2027, 1, 13))
        self.assertEqual(december, (date(2026, 12, 1), 100), "four Mondays")
        told = Path(page.__file__).read_text(encoding="utf-8")
        self.assertIn("100%, or 80% in a month of five Mondays", told)
        self.assertIn("а в месяце с пятью понедельниками 80%", told)
        self.assertNotIn("everybody in every week that begins in the month", told)

    def test_three_days_of_one_week_are_one_week_of_the_month(self):
        rows = habit(date(2026, 11, 29), 60, 20, lambda day: day.day in (15, 16, 17))
        self.assertEqual(counted.week_in_a_month(rows, date(2027, 1, 13))[1], 25)
        self.assertEqual(counted.day_in_a_week(rows, date(2026, 12, 23))[1], 43)

    def test_a_week_and_a_month_that_were_not_counted_whole_say_nothing(self):
        rows = self.rows(date(2026, 12, 26), 60, 20, every=1)
        self.assertEqual(counted.day_in_a_week(rows, date(2027, 1, 3)), (date(2026, 12, 21), None))
        self.assertEqual(counted.day_in_a_week(rows, date(2027, 1, 4)), (date(2026, 12, 28), 100))
        self.assertIsNone(counted.week_in_a_month(rows, date(2027, 1, 31))[1])
        self.assertIsNotNone(counted.week_in_a_month(rows, date(2027, 2, 1))[1])
        self.assertIsNone(counted.day_in_a_week([], date(2027, 1, 4))[1])
        on_its_monday = self.rows(date(2026, 12, 28), 60, 20, every=1)
        self.assertIsNone(counted.day_in_a_week(on_its_monday, date(2027, 1, 4))[1])
        for late in ("day", "week"):
            rows_of_one = [row for row in rows if row[1] != late or row[0] > "2026-12-29"]
            self.assertIsNone(counted.day_in_a_week(rows_of_one, date(2027, 1, 4))[1], late)

    def test_a_week_with_nobody_and_a_robot_break_nothing(self):
        nobody = self.rows(date(2026, 12, 26), 60, 0, every=1)
        self.assertIsNone(counted.day_in_a_week(nobody, date(2027, 1, 13))[1])
        robot = [("2026-12-26T12:07Z", "day", 0), ("2026-12-26T12:07Z", "week", 0)]
        robot += [("2026-12-29T12:07Z", "day", 900), ("2026-12-29T12:07Z", "week", 1)]
        self.assertEqual(counted.day_in_a_week(robot, date(2027, 1, 4))[1], 100)


class Drawing(unittest.TestCase):
    def setUp(self):
        room = tempfile.TemporaryDirectory()
        self.addCleanup(room.cleanup)
        self.folder = Path(room.name)

    def drawn(self):
        return {path.name: path.read_text() for path in self.folder.iterdir()}

    def test_the_first_hour_with_nobody_is_a_page_too(self):
        page.draw(self.folder, REPOSITORY, lines(), SATURDAY, {})
        for name, drawn in self.drawn().items():
            if name.endswith(".svg"):
                ElementTree.fromstring(drawn)
        self.assertIn("| People counted · Посчитанные | **0** | **0** | **0** |", self.drawn()["README.md"])

    def test_the_page_says_whether_people_come_back(self):
        page.draw(self.folder, REPOSITORY, lines(4, 3, 2, 1), SATURDAY, {})
        early = self.drawn()["README.md"]
        self.assertIn("неизвестно, пока не посчитана целая неделя", early)
        self.assertIn("неизвестно, пока не посчитан целый месяц", early)
        told = lines(day=4 + 21, week=3 + 6, month=8, first=6)
        page.draw(self.folder, REPOSITORY, told, SATURDAY + timedelta(days=4), {})
        page.draw(self.folder, REPOSITORY, told, SATURDAY + timedelta(days=10), {})
        later = self.drawn()["README.md"]
        self.assertIn("A day in its week: **50%**. That part of the people of the week from 2026-12-28", later)
        self.assertIn("День в неделе: **50%**.", later)

    def test_the_page_says_the_week_in_its_month_with_its_own_number(self):
        rows = habit(date(2026, 11, 29), 52, 20, on_the_fifteenth)
        counted.write_rows(self.folder / "usage.csv", rows)
        last = counted.last_counts(rows)
        told = lines(day=last["day"], week=last["week"], month=last["month"])
        wednesday = datetime(2027, 1, 20, 14, 7, tzinfo=timezone.utc)
        page.draw(self.folder, REPOSITORY, told, wednesday, {})
        drawn = self.drawn()["README.md"]
        self.assertIn("A day in its week: **14%**. That part of the people of the week from 2027-01-11", drawn)
        self.assertIn("A week in its month: **25%**. That part of the people of 2026-12 came", drawn)
        self.assertIn("Неделя в месяце: **25%**. Такая часть людей за 2026-12", drawn)
        self.assertIn("one week in a month is 25%, or 20% when the month has five Mondays", drawn)

    def test_the_same_numbers_change_nothing(self):
        told = lines(4, 3, 2, 1, [("v0.9.0-beta.36", 7)])
        page.draw(self.folder, REPOSITORY, told, SATURDAY, OURS)
        before = self.drawn()
        page.draw(self.folder, REPOSITORY, told, SATURDAY + timedelta(hours=3), OURS)
        self.assertEqual(self.drawn(), before)

    def test_the_page_says_how_many_of_the_downloads_were_ours(self):
        told = lines(4, 3, 2, 1, [("v0.9.0-beta.36", 7), ("v0.8.0-beta.35", 50)])
        page.draw(self.folder, REPOSITORY, told, SATURDAY, OURS)
        drawn = self.drawn()
        self.assertIn("5 с версии 0.9.0, без наших проверок: 2.", drawn["README.md"])
        self.assertIn("Сборки разработчиков и роботов проекта не считаются.", drawn["README.md"])
        self.assertIn("только то, что получил открытый счётчик", drawn["README.md"])
        self.assertIn(">5</text>", drawn["images.svg"])
        self.assertNotIn("0.8.0", drawn["images.svg"] + drawn["usage.csv"])

    def test_a_version_file_is_shown_apart_from_downloads(self):
        told = lines(
            4,
            3,
            2,
            1,
            [("v0.12.0-beta.39", 16)],
            [("v0.12.0-beta.39", 5), ("v0.11.0-beta.38", 3)],
        )
        page.draw(self.folder, REPOSITORY, told, SATURDAY, {})
        drawn = self.drawn()
        self.assertIn("v0.12.0-beta.39 · 5", drawn["README.md"])
        self.assertIn("v0.11.0-beta.38 · 3", drawn["README.md"])
        self.assertIn("on-v0.12.0-beta.39", drawn["usage.csv"])
        self.assertIn(">5</text>", drawn["versions.svg"])
        self.assertIn(">16</text>", drawn["images.svg"])

    def test_the_page_says_the_numbers_and_shows_every_picture(self):
        invented(self.folder, length=9)
        drawn = self.drawn()
        rows = counted.read_rows(self.folder / "usage.csv")
        people = counted.days(rows, "day", SATURDAY.date(), 1)[0][1]
        self.assertGreater(people, 0)
        self.assertIn(f"| People counted · Посчитанные | **{people}** |", drawn["README.md"])
        self.assertIn(f">{people}</text>", drawn["today.svg"])
        for name in page.PICTURES:
            self.assertIn(f"({name}.svg)", drawn["README.md"])
            ElementTree.fromstring(drawn[f"{name}.svg"])


if __name__ == "__main__":
    if len(sys.argv) > 1:
        invented(Path(sys.argv[1]))
    else:
        unittest.main()
