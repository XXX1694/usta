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
VERSIONS = 12
AHEAD = 5
GITHUB = "https://github.com/"
OURS = Path(__file__).with_name("ours.csv")
PICTURES = {
    "day": ("People a day", "Людей в день"),
    "week": ("People a week", "Людей в неделю"),
    "month": ("People a month", "Людей в месяц"),
    "hours": ("When people come", "Когда заходят"),
    "first": ("New a day", "Новых в день"),
    "stars": ("Stars a day", "Звёзд в день"),
    "versions": ("Versions counted", "Посчитанные версии"),
    "images": ("Downloads, together with updates", "Скачивания, вместе с обновлениями"),
}

PAGE = """# Usta in numbers · Usta в числах

Anyone may look, without an account. · Смотреть может каждый, без входа.

| | Today · Сегодня | This week · Эта неделя | This month · Этот месяц |
|:--|--:|--:|--:|
| People counted · Посчитанные | **{day}** | **{week}** | **{month}** |
| New counted · Новые посчитанные | {new_day} | {new_week} | {new_month} |

{today}, the week from {monday}, the time is UTC. Counted since {since}. · {today}, неделя с {monday}, время UTC. Считаем с {since}.

These people numbers are only what the open counter received. They are not an estimate of everyone who opened Usta: whoever never saw the notice, switched the counter off, or runs a build that is not a signed release is missing. Downloads below are a separate signal. · Числа людей здесь только то, что получил открытый счётчик. Это не оценка всех, кто открыл Usta: кто не видел строку о счётчике, выключил его или держит не подписанный выпуск, здесь отсутствует. Скачивания ниже — отдельный сигнал.

## People a day · Людей в день

![People a day · Людей в день](day.svg)

## People a week · Людей в неделю

![People a week · Людей в неделю](week.svg)

## People a month · Людей в месяц

![People a month · Людей в месяц](month.svg)

## Do people come back · Возвращаются ли люди

- {day_in_a_week}
- {week_in_a_month}

100% would be everybody every day. Everybody once in every week comes close: 100%, or 80% in a month of five Mondays when their day of its last week lies in the next month. One day in a week is 14%; one week in a month is 25%, or 20% when the month has five Mondays. With few people both numbers jump. · 100% значило бы: все и каждый день. Все по разу в каждую неделю это почти то же: 100%, а в месяце с пятью понедельниками 80%, если их день последней недели выпал на следующий месяц. Один день в неделю это 14%; одна неделя в месяц это 25%, а в месяце с пятью понедельниками 20%. Когда людей мало, оба числа скачут.

## When people come · Когда заходят

The hour of the first use in a day, for the last {hours_of} days. · Час, когда Usta открыта впервые за день, за последние {hours_of} дней.

![When people come · Когда заходят](hours.svg)

## New · Новые

{all_new} in all. · Всего {all_new}.

![New a day · Новых в день](first.svg)

## Stars · Звёзды

{all_stars} in all. · Всего {all_stars}.

![Stars a day · Звёзд в день](stars.svg)

## Versions counted · Посчитанные версии

{versions_line}

A signed Usta downloads `v<tag>.txt` once per version it runs. No name and no install ID. · Подписанная Usta скачивает `v<tag>.txt` один раз на каждую версию, которой она пользуется. Без имени и без номера установки.

![Versions counted · Посчитанные версии](versions.svg)

## Downloads, together with updates · Скачивания, вместе с обновлениями

{all_images} since 0.9.0, without our own checks: {ours}. This is not a number of people: an Usta that updates itself downloads too. It can rise while the people counts stay flat.

{all_images} с версии 0.9.0, без наших проверок: {ours}. Это не число людей: Usta, которая обновляет себя, тоже скачивает. Оно может расти, пока числа людей стоят.

![Downloads, together with updates · Скачивания, вместе с обновлениями](images.svg)

## How it is counted

- On a day somebody uses Usta, it downloads a tiny file from the release [`usage`]({repository}/releases/tag/usage): `day.txt` once a day, `week.txt` once a week, `month.txt` once a month, `first.txt` once ever, and `v<tag>.txt` once per version. GitHub counts the downloads, and that is all.
- The request has no name and no ID. The version file names the release only. Nothing here tells one person from another. GitHub sees the network address, as with any download, and Usta never gets it.
- Nobody is counted before the notice was on the screen (Welcome, Home, or What is new). One person with two Macs is two.
- Whoever switched the counter off in Settings is not here.
- Anybody can download these files, programs too, so a number can be higher than the truth.
- New is an Usta that is counted for the first time, also one that was installed before there was a counter.
- Stars are the number GitHub shows on the page of the repository, read once an hour. It names nobody. A day shows the stars that came less the ones taken back, never less than nothing, and the days before the first reading are empty.
- Builds of the developers and of the robots of this project are not counted.
- Downloads before 0.9.0 are not shown, as our own cannot be told apart there. Later ones are written down in [ours.csv]({repository}/blob/beta/scripts/usage/ours.csv) and taken away.
- The numbers are read once an hour, and GitHub is sometimes late. An hour or a day can get a little of its neighbour.
- Whether people come back is worked out from the same three numbers, for the last week and the last month that are over. A day in its week: the people counted on its seven days, by seven, by the people of the week. A week in its month: the people a week counted anew within the month, by the weeks that begin in it, by the people of the month. A week that lies across two months is counted where its people first came, so the second number is the coarser one. It names nobody and says nothing about one person.
- Whoever works at midnight UTC is counted at that hour, as a new day begins then.
- A faint column is not over yet.

## Как это считается

- В день, когда кто-то пользуется Usta, она скачивает крошечный файл из выпуска [`usage`]({repository}/releases/tag/usage): `day.txt` раз в день, `week.txt` раз в неделю, `month.txt` раз в месяц, `first.txt` один раз за всё время и `v<tag>.txt` один раз на версию. GitHub считает скачивания, и это всё.
- В запросе нет ни имени, ни номера человека. Файл версии называет только выпуск. Отличить одного человека от другого здесь нельзя. Сетевой адрес видит GitHub, как при любом скачивании, к Usta он не попадает.
- Никого не считают, пока строка о счётчике не была на экране (Welcome, Home или What is new). Один человек с двумя Mac это два.
- Тех, кто выключил счётчик в Настройках, здесь нет.
- Скачать эти файлы может кто угодно, и программы-роботы тоже, поэтому число бывает больше правды.
- Новая это Usta, которую посчитали впервые, даже если её поставили до появления счётчика.
- Звёзды это число, которое GitHub показывает на странице репозитория, его читают раз в час. Оно никого не называет. День показывает, сколько звёзд пришло за вычетом снятых, не меньше нуля, а дни до первого чтения пустые.
- Сборки разработчиков и роботов проекта не считаются.
- Скачивания до 0.9.0 не показаны: наши среди них не отличить. Более поздние наши записаны в [ours.csv]({repository}/blob/beta/scripts/usage/ours.csv) и вычтены.
- Числа читаются раз в час, и GitHub иногда опаздывает. Часу или дню может достаться немного от соседнего.
- Возвращаются ли люди, видно по тем же трём числам, за последние законченные неделю и месяц. День в неделе: люди, посчитанные за семь её дней, делятся на семь и на людей недели. Неделя в месяце: люди, которых неделя посчитала заново внутри месяца, делятся на число недель, начавшихся в нём, и на людей месяца. Неделя на стыке двух месяцев считается там, где её люди зашли впервые, поэтому второе число грубее. Никого в отдельности это не называет.
- Кто работает в полночь UTC, посчитан в этот час: тогда начинается новый день.
- Неяркий столбик ещё не закончился.

All numbers, as GitHub tells them, are in [usage.csv](usage.csv), the page is drawn by [scripts/usage]({repository}/tree/beta/scripts/usage). · Все числа, как их даёт GitHub, в [usage.csv](usage.csv), страницу рисует [scripts/usage]({repository}/tree/beta/scripts/usage).
"""


def named(picture):
    return " · ".join(PICTURES[picture])


def versions_line(versions):
    if not versions:
        return "None yet. · Пока нет."
    shown = ", ".join(f"{tag} · {charts.grouped(count)}" for tag, count in versions)
    return f"{shown}."


def day_in_a_week(rows, today):
    begins, share = counted.day_in_a_week(rows, today)
    if share is None:
        return "A day in its week: not known until a whole week with people in it is counted. · День в неделе: неизвестно, пока не посчитана целая неделя, в которую кто-то заходил."
    return (
        f"A day in its week: **{share}%**. That part of the people of the week from {begins} came on a usual day of it. · "
        f"День в неделе: **{share}%**. Такая часть людей недели с {begins} заходила в обычный её день."
    )


def week_in_a_month(rows, today):
    begins, share = counted.week_in_a_month(rows, today)
    if share is None:
        return "A week in its month: not known until a whole month with people in it is counted. · Неделя в месяце: неизвестно, пока не посчитан целый месяц, в который кто-то заходил."
    return (
        f"A week in its month: **{share}%**. That part of the people of {begins:%Y-%m} came in a usual week of it. · "
        f"Неделя в месяце: **{share}%**. Такая часть людей за {begins:%Y-%m} заходила в обычную его неделю."
    )


def pictures(rows, today, ours):
    days = counted.days(rows, "day", today, DAYS)
    new = counted.days(rows, "first", today, DAYS)
    stars = counted.days(rows, counted.STARS, today, DAYS, counted.grew)
    stars = [(day, max(0, got)) for day, got in stars]
    weeks = counted.weeks(rows, "week", today, WEEKS)
    months = counted.months(rows, "month", today, MONTHS)
    hours = counted.hours(rows, "day", today, HOURS_OF)
    images = list(counted.images(rows, ours).items())
    images.sort(key=lambda image: counted.version(image[0]), reverse=True)
    versions = list(counted.versions(rows).items())
    versions.sort(key=lambda item: counted.version(item[0]), reverse=True)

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
        "stars": by_time("stars", stars, str, 7),
        "versions": charts.rows(named("versions"), versions[:VERSIONS]),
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
    versions = list(counted.versions(rows).items())
    versions.sort(key=lambda item: counted.version(item[0]), reverse=True)
    page = PAGE.format(
        **numbers,
        today=today,
        monday=counted.monday(today),
        since=counted.since(rows),
        hours_of=HOURS_OF,
        day_in_a_week=day_in_a_week(rows, today),
        week_in_a_month=week_in_a_month(rows, today),
        all_new=charts.grouped(counted.last_counts(rows).get("first", 0)),
        all_stars=charts.grouped(counted.last_counts(rows).get(counted.STARS, 0)),
        all_images=charts.grouped(sum(counted.images(rows, ours).values())),
        ours=charts.grouped(counted.taken_away(rows, ours)),
        versions_line=versions_line(versions[:VERSIONS]),
        repository=GITHUB + repository,
    )
    (folder / "README.md").write_text(page)


if __name__ == "__main__":
    known = counted.read_ours(OURS)
    draw(Path(sys.argv[1]), sys.argv[2], sys.stdin, datetime.now(timezone.utc), known)
