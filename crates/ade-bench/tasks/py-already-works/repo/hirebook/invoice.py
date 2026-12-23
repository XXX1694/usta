from dataclasses import dataclass
from decimal import Decimal

from hirebook import charge
from hirebook.money import rounded, shown, vat_inside
from hirebook.tickets import DEPOTS

WIDTH = 52


@dataclass(frozen=True)
class Line:
    text: str
    amount: Decimal


@dataclass(frozen=True)
class Invoice:
    ticket: object
    tool: str
    days: int
    lines: tuple

    @property
    def total(self):
        return sum((line.amount for line in self.lines), Decimal("0.00"))

    @property
    def vat(self):
        return vat_inside(self.total)


def counted(number, one, many):
    return f"{number} {one if number == 1 else many}"


def describe_days(days):
    weeks, rest = charge.split_weeks(days)
    parts = []
    if weeks:
        parts.append(counted(weeks, "week", "weeks"))
    if rest:
        parts.append(counted(rest, "day", "days"))
    return ", ".join(parts)


def make_invoice(ticket, rates):
    rate = rates.find(ticket.tool)
    days = charge.charged_days(ticket.out, ticket.back)
    hire = rounded(charge.hire_price(rate, days))
    lines = [Line(f"Hire, {describe_days(days)}", hire)]
    if ticket.member:
        lines.append(Line("Member discount", -rounded(charge.member_discount(hire))))
    if ticket.insurance:
        price = rounded(charge.insurance_price(rate, days))
        lines.append(Line(f"Insurance, {counted(days, 'day', 'days')}", price))
    if ticket.cleaning:
        lines.append(Line("Cleaning", rounded(rates.cleaning)))
    return Invoice(ticket=ticket, tool=rate.name, days=days, lines=tuple(lines))


def row(text, amount):
    return text + shown(amount).rjust(WIDTH - len(text))


def render(invoice):
    ticket = invoice.ticket
    form = "%d.%m.%Y %H:%M"
    out = [
        f"Ticket {ticket.number}, depot {DEPOTS[ticket.depot]}",
        f"Customer: {ticket.customer}",
        f"Tool: {invoice.tool}",
        f"Out:  {ticket.out.strftime(form)}",
        f"Back: {ticket.back.strftime(form)}",
        "-" * WIDTH,
    ]
    out += [row(line.text, line.amount) for line in invoice.lines]
    out.append("-" * WIDTH)
    out.append(row("Total", invoice.total))
    out.append(row("VAT inside", invoice.vat))
    return "\n".join(out) + "\n"


def render_summary(invoices):
    out = []
    for invoice in invoices:
        text = f"{invoice.ticket.number}  {invoice.days:>3} d  {invoice.tool}"
        out.append(row(text, invoice.total))
    out.append("-" * WIDTH)
    out.append(row("Total", sum((invoice.total for invoice in invoices), Decimal("0.00"))))
    return "\n".join(out) + "\n"
