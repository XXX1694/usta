import unittest

from textforms.common import ParseError
from textforms.table import read_table, write_table


class TableTest(unittest.TestCase):
    def test_bare_and_quoted_fields(self):
        self.assertEqual(read_table('a; b ;c\n;"";"x ""y"";"'), [["a", "b", "c"], [None, "", 'x "y";']])

    def test_skipped_lines(self):
        self.assertEqual(read_table("#x;y;z\r\n\r\n  \r\na;b\r\n"), [["a", "b"]])

    def test_line_ends_inside_quotes(self):
        self.assertEqual(read_table('"a\r\n#b";c'), [["a\r\n#b", "c"]])

    def test_lines_of_errors(self):
        for text, line in (('a;b\n"c;d\n', 2), ('"a\nb" x', 2), ('"a\nb";c\n\nd', 4)):
            with self.subTest(text=text):
                with self.assertRaises(ParseError) as caught:
                    read_table(text)
                self.assertEqual(caught.exception.line, line)

    def test_write(self):
        rows = [["a", None, ""], ["#1", "x y", " z"]]
        self.assertEqual(write_table(rows), 'a;;""\n"#1";x y;" z"\n')
        self.assertEqual(read_table(write_table(rows)), rows)

    def test_not_writable(self):
        for rows in ([[]], [[None]], [["a"], ["b", "c"]]):
            with self.subTest(rows=rows):
                with self.assertRaises(ParseError):
                    write_table(rows)


if __name__ == "__main__":
    unittest.main()
