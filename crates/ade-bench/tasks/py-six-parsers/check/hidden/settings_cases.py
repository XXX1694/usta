import unittest

from textforms.common import ParseError
from textforms.settings import read_settings

DOCUMENT = """retries = 3
[base]
path = /srv/data   ; the big disk
ports[] = 80
[web : base]
ports[] = 443
log = "${path}/web #1"
"""

VALUES = [
    ("a = b", "b"),
    ("a=b", "b"),
    ("  a\t=\tb  ", "b"),
    ("a =", ""),
    ("a = two words", "two words"),
    ("a = b = c", "b = c"),
    ("a = b#c", "b#c"),
    ("a = b #c", "b"),
    ("a = b\t;c", "b"),
    ("a = #c", ""),
    ("a =#c", "#c"),
    ("a = b;c ;d", "b;c"),
    ("a = true", True),
    ("a = false ; no", False),
    ("a = True", "True"),
    ("a = 5", 5),
    ("a = -12", -12),
    ("a = 0", 0),
    ("a = 007", "007"),
    ("a = -01", "-01"),
    ("a = +5", "+5"),
    ("a = 1.5", "1.5"),
    ("a = 1_000", "1_000"),
    ("a = \u0665", "\u0665"),
    ("a = -", "-"),
    ('a = "b"', "b"),
    ('a = ""', ""),
    ('a = "5"', "5"),
    ('a = "true"', "true"),
    ('a = "b #c" # d', "b #c"),
    ('a = "  b  "', "  b  "),
    ('a = "say \\"hi\\""', 'say "hi"'),
    ('a = "b\\\\"', "b\\"),
    ('a = "x\\ny\\tz"', "x\ny\tz"),
    ('a = b "c"', 'b "c"'),
    ("a = c:\\new", "c:\\new"),
    ("a = $5", "$5"),
    ("a = 5$", "5$"),
    ("a = $$5", "$5"),
    ("a = $$", "$"),
    ("a = $${x}", "${x}"),
    ("a = $$$", "$$"),
    ('a = "$${x}"', "${x}"),
    ("a = \u00a0b", "\u00a0b"),
]

FILES = [
    ("", {}),
    ("\n# x\n  ; y\n", {}),
    ("[a]", {"a": {}}),
    ("[ a ]\r\nx = 1\r\n", {"a": {"x": 1}}),
    ("[a] # c\n[b]\t;c", {"a": {}, "b": {}}),
    ("x = 1\n[a]\nx = 2", {"": {"x": 1}, "a": {"x": 2}}),
    ("[a-b.c_9]\nk-1.x_Y = 1", {"a-b.c_9": {"k-1.x_Y": 1}}),
    ("[a]\nx = 1\n[b]\ny = 2\n[a]\nz = 3", {"a": {"x": 1, "z": 3}, "b": {"y": 2}}),
    ("[a]\nx = 1\n[b:a]\n", {"a": {"x": 1}, "b": {"x": 1}}),
    ("[a]\nx = 1\n[ b : a ]\nx = 2\ny = 3", {"a": {"x": 1}, "b": {"x": 2, "y": 3}}),
    ("[a]\nx = 1\n[b : a]\n[a]\ny = 2", {"a": {"x": 1, "y": 2}, "b": {"x": 1}}),
    ("[a]\nx = 1\n[b : a]\ny = 2\n[c : b]", {"a": {"x": 1}, "b": {"x": 1, "y": 2}, "c": {"x": 1, "y": 2}}),
    ("[a]\nx[] = 1\n[b : a]\nx[] = 2\n[a]\nx[] = 3", {"a": {"x": [1, 3]}, "b": {"x": [1, 2]}}),
    ("[a]\nx = 1\n[b : a]\nx[] = 2\nx[] = 3", {"a": {"x": 1}, "b": {"x": [2, 3]}}),
    ("[a]\nx[] = 1\n[b : a]\nx = 2", {"a": {"x": [1]}, "b": {"x": 2}}),
    ("x[]=1\nx[] = true\nx[] = b ; c\nx[] =\nx[] = \"5\"", {"": {"x": [1, True, "b", "", "5"]}}),
    ("a = 5\nb = ${a}\nc = x${a}y${b}", {"": {"a": 5, "b": "5", "c": "x5y5"}}),
    ("a = true\nb = ${a}\nc = \"${a}\"", {"": {"a": True, "b": "true", "c": "true"}}),
    ("[s]\na = 1\n[t]\nb = ${s:a}0", {"s": {"a": 1}, "t": {"b": "10"}}),
    ("[s]\na = 1\nb = ${s:a}", {"s": {"a": 1, "b": "1"}}),
    ("[s]\na = 1\n[t : s]\nb = <${a}>", {"s": {"a": 1}, "t": {"a": 1, "b": "<1>"}}),
    ("[s]\na = 1\nb = <${a}>\n[t : s]\na = 2", {"s": {"a": 1, "b": "<1>"}, "t": {"a": 2, "b": "<1>"}}),
    ("[s]\na = 1\n[t : s]\nb = ${a}\na = 2\nc = ${a}", {"s": {"a": 1}, "t": {"a": 2, "b": "1", "c": "2"}}),
    ("a = $${b}\nb = 1\nc = ${a}", {"": {"a": "${b}", "b": 1, "c": "${b}"}}),
    ("a = \"x #y\"\nb = ${a} z #c", {"": {"a": "x #y", "b": "x #y z"}}),
    ("a = 1\nb[] = ${a}\nb[] = 2", {"": {"a": 1, "b": ["1", 2]}}),
    ("true = 1\n5 = 2", {"": {"true": 1, "5": 2}}),
]

BAD = [
    ("a", 1),
    ("= 5", 1),
    ("a b = 5", 1),
    ("a [] = 5", 1),
    ("a\u00e9 = 5", 1),
    ("a[0] = 5", 1),
    ("[]", 1),
    ("[a", 1),
    ("[a]#c", 1),
    ("[a] b", 1),
    ("[a b]", 1),
    ("[a : ]", 1),
    ("[a : b : c]", 1),
    ("\n[b : a]", 2),
    ("[a : a]", 1),
    ("[b : a]\n[a]", 1),
    ("[a]\n[b]\n[b : a]", 3),
    ("a = 1\n\na = 1", 3),
    ("[s]\na = 1\n[t]\n[s]\na = 2", 5),
    ("a = 1\r\na[] = 2", 2),
    ("a[] = 1\na = 2", 2),
    ("[s]\na = 1\n[t : s]\na[] = 1\na = 2", 5),
    ("[s]\na = 1\n[t : s]\na = 1\na[] = 2", 5),
    ('a = "b', 1),
    ('a = "b\nc"', 1),
    ('a = "b\\"', 1),
    ('a = "b" c', 1),
    ('a = "b"#c', 1),
    ('a = "\\x"', 1),
    ('a = "\\$"', 1),
    ("# x\na = ${b}", 2),
    ("a = ${a}", 1),
    ("a = ${b}\nb = 1", 1),
    ("a = 1\n[s]\nb = ${a}", 3),
    ("a = ${s:b}", 1),
    ("[s]\n[t]\na = ${s:b}", 3),
    ("a[] = 1\nb = ${a}", 2),
    ("a = 1\nb = ${a", 2),
    ("a = 1\nb = ${ a }", 2),
    ("a = 1\nb = ${}", 2),
    ("a = 1\nb = ${:a}", 2),
    ("a = 1\nb = ${a #}", 2),
    ('a = 1\nb = "${a"', 2),
]


def typed(value):
    if isinstance(value, dict):
        return {key: typed(entry) for key, entry in value.items()}
    if isinstance(value, list):
        return [typed(entry) for entry in value]
    return type(value).__name__, value


class Settings(unittest.TestCase):
    maxDiff = None

    def test_document(self):
        expected = {
            "": {"retries": 3},
            "base": {"path": "/srv/data", "ports": [80]},
            "web": {"path": "/srv/data", "ports": [80, 443], "log": "/srv/data/web #1"},
        }
        self.assertEqual(read_settings(DOCUMENT), expected)

    def test_values(self):
        for line, expected in VALUES:
            with self.subTest(line=line):
                self.assertEqual(typed(read_settings(line)), typed({"": {"a": expected}}))

    def test_files(self):
        for text, expected in FILES:
            with self.subTest(text=text):
                self.assertEqual(typed(read_settings(text)), typed(expected))

    def test_errors_and_their_lines(self):
        for text, line in BAD:
            with self.subTest(text=text):
                with self.assertRaises(ParseError) as caught:
                    read_settings(text)
                self.assertEqual(caught.exception.line, line)
