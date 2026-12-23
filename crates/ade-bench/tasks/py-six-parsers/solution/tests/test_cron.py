import unittest
from datetime import datetime

from textforms.common import ParseError
from textforms.cron import next_run


class CronTest(unittest.TestCase):
    def check(self, expression, after, expected):
        found = next_run(expression, datetime.fromisoformat(after))
        self.assertEqual(found, datetime.fromisoformat(expected))

    def test_examples(self):
        self.check("*/15 9-17 * * mon-fri", "2024-05-03 17:45", "2024-05-06 09:00")
        self.check("30 6 L * *", "2024-02-10 12:00", "2024-02-29 06:30")
        self.check("0 12 * * fri#2", "2024-05-01 00:00", "2024-05-10 12:00")
        self.check("50/4 0 * * *", "2024-05-01 00:54", "2024-05-01 00:58")

    def test_seconds_are_rounded_up_to_the_next_minute(self):
        self.check("* * * * *", "2024-05-01 10:00:30", "2024-05-01 10:01")

    def test_either_day_field_is_enough(self):
        self.check("0 0 13 * 5", "2024-05-10 00:00", "2024-05-13 00:00")
        self.check("0 0 1-31 * mon", "2024-05-07 00:00", "2024-05-08 00:00")

    def test_seven_is_sunday(self):
        self.check("0 0 * * 5-7", "2024-05-04 00:00", "2024-05-05 00:00")

    def test_leap_day(self):
        self.check("0 0 29 2 *", "2096-02-29 00:00", "2104-02-29 00:00")

    def test_short_form(self):
        self.check(" @weekly ", "2024-05-01 10:00", "2024-05-05 00:00")

    def test_errors(self):
        lines = ["", "* * * *", "60 * * * *", "* * * * 7/2", "* * * * fri-sun", "005 * * * *", "0 0 30 2 *"]
        for expression in lines:
            with self.subTest(expression=expression):
                with self.assertRaises(ParseError):
                    next_run(expression, datetime(2024, 5, 1))


if __name__ == "__main__":
    unittest.main()
