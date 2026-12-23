import unittest

from textforms.common import ParseError
from textforms.pathglob import match


class PathGlobTest(unittest.TestCase):
    def check(self, pattern, inside, outside):
        for path in inside:
            with self.subTest(pattern=pattern, path=path):
                self.assertIs(match(pattern, path), True)
        for path in outside:
            with self.subTest(pattern=pattern, path=path):
                self.assertIs(match(pattern, path), False)

    def test_wildcards(self):
        self.check("*.py", ["a.py"], ["x/a.py", ".py", "a.pyc"])
        self.check("a?c", ["abc"], ["ac", "a/c"])

    def test_classes(self):
        self.check("x[!]a-c]", ["xd", "x["], ["x]", "xb"])
        self.check("x[a-c-e]", ["xb", "x-", "xe"], ["xd"])

    def test_hidden_names(self):
        self.check("**/b", ["b", "x/b"], [".x/b"])
        self.check(".*", [".a"], ["a"])

    def test_double_star(self):
        self.check("a/**/b", ["a/b", "a/x/y/b"], ["a/x"])
        self.check("a/**", ["a/x", "a/x/y"], ["a"])

    def test_braces(self):
        self.check("a{b,c{d,/e}}f", ["abf", "acdf", "ac/ef"], ["acf"])
        self.check("{[,],a}b", [",b", "ab"], ["b"])

    def test_errors(self):
        for pattern in ("", "a//b", "[]", "[z-a]", "a\\", "{a", "a}", "{a,}", "a[/]"):
            with self.subTest(pattern=pattern):
                with self.assertRaises(ParseError):
                    match(pattern, "x")


if __name__ == "__main__":
    unittest.main()
