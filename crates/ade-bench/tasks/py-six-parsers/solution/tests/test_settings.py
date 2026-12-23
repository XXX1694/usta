import unittest

from textforms.common import ParseError
from textforms.settings import read_settings


class SettingsTest(unittest.TestCase):
    def test_kinds_of_values(self):
        text = 'a = true\nb = -5\nc = 007\nd =\ne = "5" # x\nf = x#y'
        self.assertEqual(
            read_settings(text), {"": {"a": True, "b": -5, "c": "007", "d": "", "e": "5", "f": "x#y"}}
        )

    def test_a_child_has_its_own_copy(self):
        text = "[a]\nx[] = 1\n[b : a]\nx[] = 2\n[a]\nx[] = 3"
        self.assertEqual(read_settings(text), {"a": {"x": [1, 3]}, "b": {"x": [1, 2]}})

    def test_references(self):
        text = "[a]\nx = 5\n[b : a]\ny = ${x}\nz = \"$${x} ${a:x}\""
        self.assertEqual(read_settings(text)["b"], {"x": 5, "y": "5", "z": "${x} 5"})

    def test_sections_without_keys(self):
        self.assertEqual(read_settings("[a] ; x\n[b:a]"), {"a": {}, "b": {}})

    def test_lines_of_errors(self):
        cases = [("a", 1), ("a = 1\n\na = 2", 3), ("[a]\n[b : c]", 2), ('a = "\\x"', 1), ("\na = ${b}", 2)]
        for text, line in cases:
            with self.subTest(text=text):
                with self.assertRaises(ParseError) as caught:
                    read_settings(text)
                self.assertEqual(caught.exception.line, line)


if __name__ == "__main__":
    unittest.main()
