import unittest
from datetime import datetime
from decimal import Decimal

from hirebook import charge
from hirebook.rates import Rate

RATE = Rate("Drill", Decimal("20.00"), Decimal("80.00"), Decimal("2.00"))


class ChargedDays(unittest.TestCase):
    def days(self, out, back):
        return charge.charged_days(datetime.fromisoformat(out), datetime.fromisoformat(back))

    def test_short_hire_is_one_day(self):
        self.assertEqual(self.days("2026-02-03T09:00", "2026-02-03T11:30"), 1)

    def test_full_days(self):
        self.assertEqual(self.days("2026-02-03T09:00", "2026-02-06T09:00"), 3)

    def test_a_started_day_counts(self):
        self.assertEqual(self.days("2026-02-03T09:00", "2026-02-06T15:00"), 4)


class HirePrice(unittest.TestCase):
    def test_days(self):
        self.assertEqual(charge.hire_price(RATE, 3), Decimal("60.00"))

    def test_never_more_than_a_week(self):
        self.assertEqual(charge.hire_price(RATE, 6), Decimal("80.00"))

    def test_weeks_and_days(self):
        self.assertEqual(charge.hire_price(RATE, 16), Decimal("200.00"))


if __name__ == "__main__":
    unittest.main()
