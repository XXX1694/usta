import unittest

from textforms.common import ParseError
from textforms.duration import format_duration, parse_duration

SECOND = 1000
MINUTE = 60 * SECOND
HOUR = 60 * MINUTE
DAY = 24 * HOUR

READ = [
    ("1h30m", 90 * MINUTE),
    (" 2w 1d ", 15 * DAY),
    ("1.5h", 90 * MINUTE),
    ("-1m 0.25s", -60250),
    ("1.9999ms", 1),
    ("-0.0019s", -1),
    ("0:00:01.5", 1500),
    ("+100:00", 100 * HOUR),
    ("5ms", 5),
    ("5m", 5 * MINUTE),
    ("5m5ms", 5 * MINUTE + 5),
    ("1w2d3h4m5s6ms", 9 * DAY + 3 * HOUR + 4 * MINUTE + 5 * SECOND + 6),
    ("1w   2h", 7 * DAY + 2 * HOUR),
    ("007s", 7 * SECOND),
    ("0", 0),
    ("-0", 0),
    ("+0", 0),
    (" 0 ", 0),
    ("0s", 0),
    ("100h", 100 * HOUR),
    ("90m", 90 * MINUTE),
    ("0.1d", 2 * HOUR + 24 * MINUTE),
    ("1.001s", 1001),
    ("0.29s", 290),
    ("4.35s", 4350),
    ("1.005s", 1005),
    ("0.57w", 344736000),
    ("1h 0.5m", HOUR + 30 * SECOND),
    ("1:30", 90 * MINUTE),
    ("0:05", 5 * MINUTE),
    ("12:34:56", 12 * HOUR + 34 * MINUTE + 56 * SECOND),
    ("-1:30", -90 * MINUTE),
    ("-0:00:00.0009", 0),
    ("0:00:59.9999", 59999),
    (" 25:00 ", 25 * HOUR),
    ("1.00000000000000000000001s", 1000),
    ("123456789012345678901d", 123456789012345678901 * DAY),
]

BAD = [
    "", " ", "-", "+", "1.5h30m", "30m1h", "1h1h", "5", "1 h", "- 1h", "+ 1h", ".5s", "5.s", "1H",
    "1:60", "1:5", "1:30h", "1:30.5", ":30", "00", "0.0", "1h30", "h", "1h,30m", "--1h", "+-1h",
    "1h -30m", "1:00:60", "1:00:5", "1:00:", "1:00:00.", "1:", "1:00:00:00", "1h 1:30", "- 1:30",
    "1\u00a0h", "\t1h", "1h\t30m", "1h\n", "1ms1s", "1.5.5s", "1y", "1min", "\u0661h", "1e3s", "1_0s",
    "-00", "1h 0",
]

WRITTEN = [
    (90 * MINUTE, "1h30m"),
    (15 * DAY + 1, "15d1ms"),
    (-60250, "-1m250ms"),
    (0, "0s"),
    (999, "999ms"),
    (1000, "1s"),
    (DAY, "1d"),
    (14 * DAY, "14d"),
    (DAY - 1, "23h59m59s999ms"),
    (-1, "-1ms"),
    (-DAY - HOUR, "-1d1h"),
    (1000 * DAY + SECOND, "1000d1s"),
]


class Duration(unittest.TestCase):
    def test_read(self):
        for text, expected in READ:
            with self.subTest(text=text):
                value = parse_duration(text)
                self.assertEqual(value, expected)
                self.assertIs(type(value), int)

    def test_errors(self):
        for text in BAD:
            with self.subTest(text=text):
                with self.assertRaises(ParseError):
                    parse_duration(text)

    def test_write(self):
        for value, expected in WRITTEN:
            with self.subTest(value=value):
                self.assertEqual(format_duration(value), expected)

    def test_there_and_back(self):
        for value in list(range(-2500, 2500, 7)) + [n * 86399999 for n in range(-40, 40)]:
            with self.subTest(value=value):
                self.assertEqual(parse_duration(format_duration(value)), value)
