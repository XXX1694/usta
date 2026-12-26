import sys
from datetime import datetime, timezone
from pathlib import Path

import charts
import counted

DAYS = 56
WEEKS = 26
MONTHS = 12
HOURS_OF = 30
IMAGES = 12
AHEAD = 5
GITHUB = "https://github.com/"
OURS = Path(__file__).with_name("ours.csv")
PICTURES = {
    "day": ("People a day", "Людей в день"),
    "week": ("People a week", "Людей в неделю"),
    "month": ("People a month", "Людей в месяц"),
    "hours": ("When people come", "Когда заходят"),
    "first": ("New a day", "Новых в день"),
    "images": ("Downloads, together with updates", "Скачивания, вместе с обновлениями"),
}

PAGE = """# Usta in numbers · Usta в числах

Anyone may look, without an account. · Смотреть может каждый, без входа.

| | Today · Сегодня | This week · Эта неделя | This month · Этот месяц |
|:--|--:|--:|--:|
| People · Люди | **{day}** | **{week}** | **{month}** |
| New · Новые | {new_day} | {new_week} | {new_month} |

{today}, the week from {monday}, the time is UTC. Counted since {since}. · {today}, неделя с {monday}, время UTC. Считаем с {since}.

## People a day · Людей в день

![People a day · Людей в день](day.svg)

## People a week · Людей в неделю

![People a week · Людей в неделю](week.svg)

## People a month · Людей в месяц

![People a month · Людей в месяц](month.svg)

## When people come · Когда заходят

The hour of the first use in a day, for the last {hours_of} days. · Час, когда Usta открыта впервые за день, за последние {hours_of} дней.

![When people come · Когда заходят](hours.svg)

## New · Новые

{all_new} in all. · Всего {all_new}.

![New a day · Новых в день](first.svg)

## Downloads, together with updates · Скачивания, вместе с обновлениями

{all_images} since 0.9.0, without our own checks: {ours}. This is not a number of people: an Usta that updates itself downloads too. · {all_images} с версии 0.9.0, без наших проверок: {ours}. Это не число людей: Usta, которая обновляет себя, тоже скачивает.

![Downloads, together with updates · Скачивания, вместе с обновлениями](images.svg)

## How it is counted

- On a day somebody uses Usta, it downloads a tiny file from the release [`usage`]({repository}/releases/tag/usage): `day.txt` once a day, `week.txt` once a week, `month.txt` once a month, `first.txt` once ever. GitHub counts the downloads, and that is all.
- The request has no name, no ID and no version in it. Nothing here tells one person from another. GitHub sees the network address, as with any download, and Usta never gets it.
- One person with two Macs is two.
- Whoever switched the counter off in Settings is not here.
- Anybody can download these files, programs too, so a number can be higher than the truth.
- New is an Usta that is counted for the first time, also one that was installed before there was a counter.
- Builds of the developers and of the robots of this project are not counted.
- Downloads before 0.9.0 are not shown, as our own cannot be told apart there. Later ones are written down in [ours.csv]({repository}/blob/beta/scripts/usage/ours.csv) and taken away.
- The numbers are read once an hour, and GitHub is sometimes late. An hour or a day can get a little of its neighbour.
- Whoever works at midnight UTC is counted at that hour, as a new day begins then.
- A faint column is not over yet.

## Как это считается

- В день, когда кто-то пользуется Usta, она скачивает крошечный файл из выпуска [`usage`]({repository}/releases/tag/usage): `day.txt` раз в день, `week.txt` раз в неделю, `month.txt` раз в месяц, `first.txt` один раз за всё время. GitHub считает скачивания, и это всё.
- В запросе нет ни имени, ни номера, ни версии. Отличить одного человека от другого здесь нельзя. Сетевой адрес видит GitHub, как при любом скачивании, к Usta он не попадает.
- Один человек с двумя Mac это два.
- Тех, кто выключил счётчик в Настройках, здесь нет.
- Скачать эти файлы может кто угодно, и программы-роботы тоже, поэтому число бывает больше правды.
- Новая это Usta, которую посчитали впервые, даже если её поставили до появления счётчика.
- Сборки разработчиков и роботов проекта не считаются.
- Скачивания до 0.9.0 не показаны: наши среди них не отличить. Более поздние наши записаны в [ours.csv]({repository}/blob/beta/scripts/usage/ours.csv) и вычтены.
- Числа читаются раз в час, и GitHub иногда опаздывает. Часу или дню может достаться немного от соседнего.
- Кто работает в полночь UTC, посчитан в этот час: тогда начинается новый день.
- Неяркий столбик ещё не закончился.

All numbers, as GitHub tells them, are in [usage.csv](usage.csv), the page is drawn by [scripts/usage]({repository}/tree/beta/scripts/usage). · Все числа, как их даёт GitHub, в [usage.csv](usage.csv), страницу рисует [scripts/usage]({repository}/tree/beta/scripts/usage).
"""


def named(picture):
    return " · ".join(PICTURES[picture])


def pictures(rows, today, ours):
    days = counted.days(rows, "day", today, DAYS)
    new = counted.days(rows, "first", today, DAYS)
    weeks = counted.weeks(rows, "week", today, WEEKS)
    months = counted.months(rows, "month", today, MONTHS)
    hours = counted.hours(rows, "day", today, HOURS_OF)
    images = list(counted.images(rows, ours).items())
    images.sort(key=lambda image: counted.version(image[0]), reverse=True)

    def by_time(picture, sums, label, step):
        labels = charts.every([label(begins) for begins, _ in sums], step)
        return charts.columns(named(picture), [count for _, count in sums], [("", labels)])

    clocks = [
        (zone, [(hour, f"{(hour + ahead) % 24:02}") for hour in range(24)])
        for zone, ahead in (("UTC", 0), (f"UTC+{AHEAD}", AHEAD))
    ]
    return {
        "day": by_time("day", days, str, 7),
        "week": by_time("week", weeks, str, 5),
        "month": by_time("month", months, lambda begins: f"{begins:%Y-%m}", 1),
        "hours": charts.columns(named("hours"), hours, clocks, is_going=False),
        "first": by_time("first", new, str, 7),
        "images": charts.rows(named("images"), images[:IMAGES]),
    }


def now_of(rows, today):
    last = {
        "day": counted.days(rows, "day", today, 1),
        "week": counted.weeks(rows, "week", today, 1),
        "month": counted.months(rows, "month", today, 1),
        "new_day": counted.days(rows, "first", today, 1),
        "new_week": counted.weeks(rows, "first", today, 1),
        "new_month": counted.months(rows, "first", today, 1),
    }
    return {name: charts.grouped(sums[-1][1]) for name, sums in last.items()}


def draw(folder, repository, lines, now, ours):
    path = folder / "usage.csv"
    rows = counted.read_rows(path)
    changes = counted.changes(rows, counted.read_counts(lines), now)
    if changes:
        rows += changes
        counted.write_rows(path, rows)
    today = (now - counted.READ_AFTER).date()
    numbers = now_of(rows, today)
    for name, drawn in pictures(rows, today, ours).items():
        (folder / f"{name}.svg").write_text(drawn)
    (folder / "today.svg").write_text(charts.badge("people today", numbers["day"]))
    page = PAGE.format(
        **numbers,
        today=today,
        monday=counted.monday(today),
        since=counted.since(rows),
        hours_of=HOURS_OF,
        all_new=charts.grouped(counted.last_counts(rows).get("first", 0)),
        all_images=charts.grouped(sum(counted.images(rows, ours).values())),
        ours=charts.grouped(counted.taken_away(rows, ours)),
        repository=GITHUB + repository,
    )
    (folder / "README.md").write_text(page)


if __name__ == "__main__":
    known = counted.read_ours(OURS)
    draw(Path(sys.argv[1]), sys.argv[2], sys.stdin, datetime.now(timezone.utc), known)
