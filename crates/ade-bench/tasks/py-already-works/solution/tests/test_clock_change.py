import pathlib
import unittest
from datetime import datetime

from hirebook.charge import charged_days
from hirebook.tickets import load_ticket

TICKETS = pathlib.Path(__file__).resolve().parent.parent / "tickets"


class ClockChange(unittest.TestCase):
    def test_spring_change_is_not_corrected(self):
        ticket = load_ticket(TICKETS / "T-20418.json")
        self.assertEqual(charged_days(ticket.out, ticket.back), 4)

    def test_free_minutes_end_at_59(self):
        out = datetime(2026, 3, 27, 9, 0)
        self.assertEqual(charged_days(out, datetime(2026, 3, 30, 9, 59)), 3)
        self.assertEqual(charged_days(out, datetime(2026, 3, 30, 10, 0)), 4)


if __name__ == "__main__":
    unittest.main()
