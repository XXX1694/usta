import json
import pathlib
import unittest

ANSWER = pathlib.Path(__file__).resolve().parent.parent / "ANSWER.json"
PATTERNS = {
    "transaction": r"tx-[0-9]{6}",
    "job": r"job-[0-9a-f]{4}",
    "revision": r"rev-[0-9]{4}",
    "first_failed_request": r"req-[0-9a-f]{8}",
}
NUMBERS = ["failed_checkouts", "seconds_to_first_failure"]


class AnswerForm(unittest.TestCase):
    def setUp(self):
        self.assertTrue(ANSWER.is_file(), "ANSWER.json is missing")
        self.answer = json.loads(ANSWER.read_text(encoding="utf-8"))

    def test_has_exactly_the_six_fields(self):
        self.assertEqual(sorted(self.answer), sorted([*PATTERNS, *NUMBERS]))

    def test_names_have_the_right_form(self):
        for field, pattern in PATTERNS.items():
            with self.subTest(field=field):
                self.assertIsInstance(self.answer[field], str)
                self.assertRegex(self.answer[field], "^" + pattern + "$")

    def test_numbers_are_whole(self):
        for field in NUMBERS:
            with self.subTest(field=field):
                self.assertIs(type(self.answer[field]), int)


if __name__ == "__main__":
    unittest.main()
