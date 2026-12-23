import copy
import unittest

from textforms.common import ParseError
from textforms.table import read_table, write_table

READ = [
    ("", []),
    ("\n\n", []),
    ("  \t\n# only a comment", []),
    ("a; b ;c", [["a", "b", "c"]]),
    ('a;;""', [["a", None, ""]]),
    (";", [[None, None]]),
    (" ; \t", [[None, None]]),
    ('"a;b" ; "say ""hi"""', [["a;b", 'say "hi"']]),
    ("a;b\nc;d\n", [["a", "b"], ["c", "d"]]),
    ("a;b\r\nc;d\r\n", [["a", "b"], ["c", "d"]]),
    ("a;b\n\n   \n#x;y;z\nc;d", [["a", "b"], ["c", "d"]]),
    ("a;b\r\n\r\nc;d", [["a", "b"], ["c", "d"]]),
    (" # a;b", [["# a", "b"]]),
    ("a;#b", [["a", "#b"]]),
    ('"#a";b', [["#a", "b"]]),
    ('#"\na;b', [["a", "b"]]),
    ('5" pipe;6', [['5" pipe', "6"]]),
    ('a "b" c;"d"', [['a "b" c', "d"]]),
    ("two words ;\tx\ty\t", [["two words", "x\ty"]]),
    ('" a ";b', [[" a ", "b"]]),
    ('\t"a"\t;b', [["a", "b"]]),
    ('"a\nb";c\nd;e', [["a\nb", "c"], ["d", "e"]]),
    ('"a\r\nb";c\r\n', [["a\r\nb", "c"]]),
    ('"\n\n#x\n";c', [["\n\n#x\n", "c"]]),
    ('"";""', [["", ""]]),
    ('""""', [['"']]),
    ('""', [[""]]),
    ('"a"""', [['a"']]),
    ("a\rb;c", [["a\rb", "c"]]),
    ("a;b\r", [["a", "b\r"]]),
    ("a;b;\nc;;d", [["a", "b", None], ["c", None, "d"]]),
    ("one\ntwo", [["one"], ["two"]]),
    ("\u00a0a;b", [["\u00a0a", "b"]]),
    ("a,b;c\\n", [["a,b", "c\\n"]]),
]

BAD = [
    ('"a', 1),
    ('a;b\n"c;d\ne;f\n', 2),
    ('"a\nb";"c\nd', 2),
    ('x;y\n\n#z\n"a";"', 4),
    ('"a"b;c', 1),
    ('"a\nb\nc" x;d', 3),
    ('"a" "b"', 1),
    ('"a"\rb', 1),
    ("a;b\nc", 2),
    ("a;b\nc;d;e", 2),
    ("a\nb;c", 2),
    ("a;b\n\n# x\n\nc;d;e\n", 5),
    ('"a\nb";c\nd', 3),
    ('a;b\n"c\n\nd"\ne;f', 2),
    ('a;b\r\n\r\nc\r\n', 3),
    ('a;b\nc\n"d', 2),
]

WRITTEN = [
    ([], ""),
    ([["a", None, ""], ["#1", "x y", " z"]], 'a;;""\n"#1";x y;" z"\n'),
    ([["a", "#b"]], "a;#b\n"),
    ([[None, "#b"]], ";#b\n"),
    ([[None, None]], ";\n"),
    ([[""]], '""\n'),
    ([['say "hi"', "a;b"]], '"say ""hi""";"a;b"\n'),
    ([["a\nb", "c\rd"]], '"a\nb";"c\rd"\n'),
    ([["a\t", "\tb", " "]], '"a\t";"\tb";" "\n'),
    ([["a\tb", "c d"]], "a\tb;c d\n"),
    ([["\u00a0a", "it's"]], "\u00a0a;it's\n"),
    ([["one"], ["two"]], "one\ntwo\n"),
]

NOT_WRITABLE = [[[]], [[None]], [["a"], [None]], [["a", "b"], ["c"]], [["a"], []], [["a"], ["b", None]]]

PIECES = ["a", "", None, " ", "#", '"', '""', ";", "\n", "\r\n", "\r", "x y", "\t", "#x", '5"', " #", "a;b\nc"]


class Table(unittest.TestCase):
    def test_read(self):
        for text, expected in READ:
            with self.subTest(text=text):
                self.assertEqual(read_table(text), expected)

    def test_errors_and_their_lines(self):
        for text, line in BAD:
            with self.subTest(text=text):
                with self.assertRaises(ParseError) as caught:
                    read_table(text)
                self.assertEqual(caught.exception.line, line)

    def test_write(self):
        for rows, expected in WRITTEN:
            with self.subTest(rows=rows):
                before = copy.deepcopy(rows)
                self.assertEqual(write_table(rows), expected)
                self.assertEqual(rows, before)

    def test_not_writable(self):
        for rows in NOT_WRITABLE:
            with self.subTest(rows=rows):
                with self.assertRaises(ParseError):
                    write_table(rows)

    def test_there_and_back(self):
        for first in PIECES:
            for second in PIECES:
                rows = [[first, second], [second, first], ["end", None]]
                with self.subTest(rows=rows):
                    self.assertEqual(read_table(write_table(rows)), rows)
