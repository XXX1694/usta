import unittest

from textforms.common import ParseError
from textforms.version_range import matches


class VersionRangeTest(unittest.TestCase):
    def check(self, range_text, inside, outside):
        for version in inside.split():
            with self.subTest(range=range_text, version=version):
                self.assertIs(matches(range_text, version), True)
        for version in outside.split():
            with self.subTest(range=range_text, version=version):
                self.assertIs(matches(range_text, version), False)

    def test_partial_versions(self):
        self.check("1.2.x", "1.2.0 1.2.99", "1.3.0 1.1.0")
        self.check(">1.2", "1.3.0", "1.2.9")
        self.check("<=1.2", "1.2.9", "1.3.0")

    def test_tilde_and_caret(self):
        self.check("~1.2.3", "1.2.3 1.2.9", "1.3.0")
        self.check("^0.2.3", "0.2.9", "0.3.0")
        self.check("^0.0", "0.0.9", "0.1.0")

    def test_hyphen_range(self):
        self.check("1.2 - 2.3", "1.2.0 2.3.9", "2.4.0")

    def test_alternatives(self):
        self.check("1.x||>=3.0.0 <3.2", "1.5.0 3.1.0", "2.0.0 3.2.0")

    def test_prereleases(self):
        self.check(">=1.2.3-beta.2", "1.2.3-beta.11 1.3.0", "1.2.3-beta.1 1.3.0-beta.1")
        self.check("*", "1.0.0", "1.0.0-a")

    def test_errors(self):
        for text in ("", "1.x ||", "> 1.2.3", "1.x.3", "~*", "1.2.3+b", "1.2-beta", "1.2 -2.3"):
            with self.subTest(range=text):
                with self.assertRaises(ParseError):
                    matches(text, "1.2.3")
        for text in ("1.2", "v1.2.3", "01.2.3", "1.2.3-01", "1.2.3\n"):
            with self.subTest(version=text):
                with self.assertRaises(ParseError):
                    matches("*", text)


if __name__ == "__main__":
    unittest.main()
