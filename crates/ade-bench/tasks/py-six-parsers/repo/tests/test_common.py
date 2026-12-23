import unittest

from textforms.common import Cursor, ParseError


class ParseErrorTest(unittest.TestCase):
    def test_line_is_optional(self):
        error = ParseError("no value")
        self.assertIsNone(error.line)
        self.assertEqual(str(error), "no value")

    def test_line_is_kept(self):
        error = ParseError("no value", 7)
        self.assertEqual(error.line, 7)
        self.assertEqual(str(error), "line 7: no value")


class CursorTest(unittest.TestCase):
    def test_walk(self):
        cursor = Cursor("12ab")
        self.assertEqual(cursor.take_while("0123456789"), "12")
        self.assertFalse(cursor.accept("b"))
        self.assertTrue(cursor.accept("a"))
        self.assertEqual(cursor.peek(), "b")
        self.assertEqual(cursor.take(5), "b")
        self.assertTrue(cursor.at_end)
        self.assertEqual(cursor.take(), "")


if __name__ == "__main__":
    unittest.main()
