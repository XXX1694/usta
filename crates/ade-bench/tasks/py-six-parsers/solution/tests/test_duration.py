import unittest

from textforms.common import ParseError
from textforms.duration import format_duration, parse_duration


class ParseTest(unittest.TestCase):
    def test_parts(self):
        self.assertEqual(parse_duration("1h30m"), 5400000)
        self.assertEqual(parse_duration(" 2w 1d "), 1296000000)

    def test_fraction_is_exact_and_cut_off(self):
        self.assertEqual(parse_duration("0.29s"), 290)
        self.assertEqual(parse_duration("-0.0019s"), -1)

    def test_clock_time(self):
        self.assertEqual(parse_duration("1:30"), 5400000)
        self.assertEqual(parse_duration("0:00:01.5"), 1500)

    def test_zero(self):
        for text in ("0", "-0", "0s", "0:00"):
            with self.subTest(text=text):
                self.assertEqual(parse_duration(text), 0)

    def test_errors(self):
        for text in ("", "5", "00", "1.5h30m", "30m1h", "1h1h", "1 h", "- 1h", "1:60", "1:5", "1h\n"):
            with self.subTest(text=text):
                with self.assertRaises(ParseError):
                    parse_duration(text)


class FormatTest(unittest.TestCase):
    def test_parts(self):
        self.assertEqual(format_duration(1296000001), "15d1ms")
        self.assertEqual(format_duration(-60250), "-1m250ms")
        self.assertEqual(format_duration(0), "0s")

    def test_there_and_back(self):
        for value in range(-10**8, 10**8, 7654321):
            with self.subTest(value=value):
                self.assertEqual(parse_duration(format_duration(value)), value)


if __name__ == "__main__":
    unittest.main()
