from decimal import Decimal

MINUTES_PER_DAY = 24 * 60
DAYS_PER_WEEK = 7
FREE_MINUTES = 59
MEMBER_PERCENT = 10


def charged_days(out, back):
    minutes = int((back - out).total_seconds()) // 60
    days, rest = divmod(minutes, MINUTES_PER_DAY)
    if rest > FREE_MINUTES:
        days += 1
    return max(days, 1)


def split_weeks(days):
    return divmod(days, DAYS_PER_WEEK)


def hire_price(rate, days):
    weeks, rest = split_weeks(days)
    return weeks * rate.week + min(rest * rate.day, rate.week)


def member_discount(price):
    return price * MEMBER_PERCENT / Decimal(100)


def insurance_price(rate, days):
    return days * rate.insurance
