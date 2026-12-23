import unittest
from decimal import Decimal

from hirebook.invoice import make_invoice, render
from hirebook.rates import parse_rates
from hirebook.tickets import TicketError, parse_ticket

RATES = parse_rates(
    {
        "cleaning": "30.00",
        "tools": {"saw": {"name": "Saw", "day": "24.95", "week": "99.80", "insurance": "2.45"}},
    }
)


def ticket(**changes):
    data = {
        "ticket": "T-1",
        "depot": "lund",
        "customer": "Nils Berg",
        "member": False,
        "tool": "saw",
        "out": "2026-02-02T08:00+01:00",
        "back": "2026-02-04T08:00+01:00",
        "insurance": False,
        "cleaning": False,
    }
    data.update(changes)
    return parse_ticket(data)


class InvoiceTest(unittest.TestCase):
    def test_hire_only(self):
        invoice = make_invoice(ticket(), RATES)
        self.assertEqual(invoice.total, Decimal("49.90"))
        self.assertEqual(invoice.vat, Decimal("9.98"))

    def test_member_pays_full_insurance(self):
        invoice = make_invoice(ticket(member=True, insurance=True, cleaning=True), RATES)
        self.assertEqual(
            [line.amount for line in invoice.lines],
            [Decimal("49.90"), Decimal("-4.99"), Decimal("4.90"), Decimal("30.00")],
        )
        self.assertEqual(invoice.total, Decimal("79.81"))

    def test_render(self):
        text = render(make_invoice(ticket(), RATES))
        self.assertIn("Ticket T-1, depot Lund\n", text)
        self.assertIn("Hire, 2 days", text)


class TicketTest(unittest.TestCase):
    def test_offset_is_required(self):
        with self.assertRaises(TicketError):
            ticket(out="2026-02-02T08:00")

    def test_back_before_out(self):
        with self.assertRaises(TicketError):
            ticket(back="2026-02-01T08:00+01:00")

    def test_unknown_depot(self):
        with self.assertRaises(TicketError):
            ticket(depot="oslo")


if __name__ == "__main__":
    unittest.main()
