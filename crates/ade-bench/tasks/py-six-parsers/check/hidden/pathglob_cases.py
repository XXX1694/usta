import unittest

from textforms.common import ParseError
from textforms.pathglob import match

TABLE = [
    ("a.py", ["a.py"], ["b.py", "xa.py", "a.pyx", "A.py", "aXpy", "a.py/b"]),
    ("*.py", ["a.py", "a.b.py"], ["x/a.py", ".py", "a.pyc", ".a.py"]),
    ("src/**/*.{py,pyi}", ["src/a.py", "src/x/y/a.pyi"], ["a.py", "src/.x/a.py", "src/a.pyc", "src/x/.a.py"]),
    ("[!a-c]?", ["dx", "-c"], ["ax", "d", "dxx"]),
    ("**", ["a", "a/b", "a/b/c"], [".a", "a/.b", "a/.b/c"]),
    ("{,old/}notes", ["notes", "old/notes"], ["older/notes", "old"]),
    ("?", ["a", "\u00e9", "\n"], ["ab", ".", "a/b"]),
    ("a?c", ["abc", "a.c"], ["ac", "a/c"]),
    ("*", ["a", "abc", "a\nb"], ["a/b", ".a"]),
    ("a*", ["a", "abc", "a.b"], ["ba", "a/b"]),
    ("*a*b*", ["ab", "xaxbx", "aabb"], ["ba", "a/b"]),
    ("*ab", ["ab", "aab", "abab"], ["aba"]),
    ("a/**/b", ["a/b", "a/x/b", "a/x/y/b"], ["a", "a/x", "b", "a/.x/b", "xa/b", "a/x/yb"]),
    ("**/b", ["b", "x/b", "x/y/b"], [".x/b", "x/.y/b", "xb"]),
    ("a/**", ["a/x", "a/x/y"], ["a", "ab", "a/.x", "a/x/.y", "b/a/x"]),
    ("**/**", ["a", "a/b"], [".a"]),
    ("**/a/**", ["a/b", "x/a/b", "a/a"], ["a", "x/a"]),
    ("**/a/**/b", ["a/b", "x/a/y/b", "a/a/b/b"], ["b", "x/b"]),
    ("a/**/**/b", ["a/b", "a/x/b", "a/x/y/b"], ["a"]),
    ("a**", ["a", "abc"], ["a/b", "ab/c"]),
    ("**a", ["a", "ba"], ["b/a", ".a"]),
    ("***", ["a", "abc"], ["a/b", ".a"]),
    ("a/***/b", ["a/x/b"], ["a/b", "a/x/y/b"]),
    (".*", [".a", ".", ".gitignore"], ["a", ".a/b"]),
    ("\\.a*", [".a", ".ab"], ["a"]),
    ("[.]a", [], [".a", "a"]),
    ("[!x]a", ["ya"], [".a", "xa"]),
    ("?a", ["ba"], [".a"]),
    ("*/.*", ["a/.b"], ["a/b", ".a/.b"]),
    ("a.*", ["a.b", "a..b", "a."], ["a"]),
    ("a[.]b", ["a.b"], ["axb"]),
    ("x[abc]", ["xa", "xb", "xc"], ["xd", "x", "xab"]),
    ("x[a-c0-2]", ["xa", "xc", "x0", "x2"], ["xd", "x3", "x-"]),
    ("x[]a]", ["x]", "xa"], ["x[", "x"]),
    ("x[!]a]", ["xb", "x["], ["x]", "xa"]),
    ("x[-a]", ["x-", "xa"], ["xb"]),
    ("x[a-]", ["x-", "xa"], ["xb"]),
    ("x[!-a]", ["xb"], ["x-", "xa"]),
    ("x[a-c-e]", ["xa", "xb", "xc", "x-", "xe"], ["xd"]),
    ("x[^a]", ["x^", "xa"], ["xb"]),
    ("x[a!]", ["xa", "x!"], ["xb"]),
    ("x[*?]", ["x*", "x?"], ["xa"]),
    ("x[{,}]", ["x{", "x,", "x}"], ["x"]),
    ("x[\\]", ["x\\"], ["x]"]),
    ("x[[]", ["x["], ["x]"]),
    ("x[a-a]", ["xa"], ["xb"]),
    ("a\\*b", ["a*b"], ["axb", "a\\*b"]),
    ("a\\\\b", ["a\\b"], ["a\\\\b", "ab"]),
    ("\\[a]", ["[a]"], ["a"]),
    ("\\ab", ["ab"], ["\\ab"]),
    ("a]b,c", ["a]b,c"], ["ab"]),
    ("{a,b}c", ["ac", "bc"], ["c", "abc", "{a,b}c"]),
    ("a{b,c{d,e}}f", ["abf", "acdf", "acef"], ["acf", "adf"]),
    ("{a,b}{1,2}", ["a1", "a2", "b1", "b2"], ["ab", "12"]),
    ("{a}b", ["ab"], ["{a}b"]),
    ("a{}b", ["ab"], ["a{}b"]),
    ("a{,.bak}", ["a", "a.bak"], ["a."]),
    ("{a/b,c}/d", ["a/b/d", "c/d"], ["a/d", "b/d"]),
    ("a{/b,}", ["a", "a/b"], ["b"]),
    ("{**/x,y}", ["x", "a/b/x", "y"], ["a/y"]),
    ("{a,**}/b", ["a/b", "b", "x/y/b"], [".x/b"]),
    ("{*,x}*", ["a", "a/b", "xyz"], [".a"]),
    ("{.,}a", [".a", "a"], ["xa"]),
    ("{[,],a}b", [",b", "ab"], ["[b", "b"]),
    ("a\\{b,c\\}", ["a{b,c}"], ["ab"]),
    ("{a\\,b,c}", ["a,b", "c"], ["a", "b"]),
    ("a+(b)$^|", ["a+(b)$^|"], ["aab"]),
    ("a b", ["a b"], ["ab"]),
]

BAD = [
    "", "/", "/a", "a/", "a//b", "[", "[]", "[!]", "[abc", "a[b/c]d", "[z-a]", "a\\", "a\\/b", "{a", "a}", "{a,b}}",
    "{a,{b}", "{a,}", "{}", "a/{}", "a/{}/b", "{a,/b}", "{a,[}", "{[a,b}", "x{a,b[}", "{a,b}/", "{a,[z-a]}", "\\",
]


class PathGlob(unittest.TestCase):
    def test_fits(self):
        for pattern, inside, outside in TABLE:
            for expected, paths in ((True, inside), (False, outside)):
                for path in paths:
                    with self.subTest(pattern=pattern, path=path):
                        self.assertIs(match(pattern, path), expected)

    def test_errors(self):
        for pattern in BAD:
            for path in ("a", "x/y"):
                with self.subTest(pattern=pattern, path=path):
                    with self.assertRaises(ParseError):
                        match(pattern, path)
