import argparse
import csv
import io
import sys
from dataclasses import dataclass
from datetime import datetime
from decimal import ROUND_HALF_EVEN, ROUND_HALF_UP, Decimal, InvalidOperation

COLUMNS = ["date", "region", "product", "customer", "quantity", "price", "status"]
STYLES = ("text", "csv")
CENT = Decimal("0.01")
TENTH = Decimal("0.1")


class ReportError(Exception):
    pass


@dataclass
class Entry:
    name: str
    orders: int = 0
    quantity: int = 0
    amount: Decimal = Decimal(0)

    def add(self, orders, quantity, amount):
        self.orders += orders
        self.quantity += quantity
        self.amount += amount


@dataclass(frozen=True)
class Layout:
    title: str
    labels: tuple
    underline: str = "="
    rounding: str = ROUND_HALF_UP
    no_share: str = "0.0%"


REGION = Layout("Sales by region", ("Region", "Orders", "Quantity", "Amount", "Share"))
PRODUCT = Layout(
    "Sales by product",
    ("Product", "Orders", "Quantity", "Amount", "Share"),
    rounding=ROUND_HALF_EVEN,
    no_share="-",
)
CUSTOMER = Layout(
    "Sales by customer", ("Customer", "Orders", "Items", "Spent", "Share"), underline="-"
)
MONTH = Layout("Sales by month", ("Month", "Orders", "Quantity", "Amount", "Share"))


def read_rows(text, limit, style):
    if style not in STYLES:
        raise ReportError(f"unknown style {style!r}")
    if limit is not None and limit < 0:
        raise ReportError("limit must not be negative")
    reader = csv.DictReader(io.StringIO(text))
    if reader.fieldnames != COLUMNS:
        raise ReportError("unexpected header")
    for row in reader:
        if None in row or None in row.values():
            raise ReportError(f"line {reader.line_num}: wrong number of columns")
        yield reader.line_num, row


def read_quantity(line, row):
    try:
        return int(row["quantity"])
    except ValueError:
        raise ReportError(f"line {line}: bad quantity {row['quantity']!r}")


def read_price(line, row):
    try:
        return Decimal(row["price"])
    except InvalidOperation:
        raise ReportError(f"line {line}: bad price {row['price']!r}")


def read_month(line, row):
    try:
        return datetime.strptime(row["date"], "%Y-%m-%d").strftime("%Y-%m")
    except ValueError:
        raise ReportError(f"line {line}: bad date {row['date']!r}")


def read_sale(line, row):
    quantity = read_quantity(line, row)
    price = read_price(line, row)
    if row["status"] == "returned":
        quantity = -quantity
    return quantity, quantity * price


def cut(entries, limit):
    if limit is None:
        return entries, []
    return entries[:limit], entries[limit:]


def summed(name, entries):
    total = Entry(name)
    for entry in entries:
        total.add(entry.orders, entry.quantity, entry.amount)
    return total


def share_of(layout, entry, total):
    if not total.amount:
        return layout.no_share
    return f"{(entry.amount * 100 / total.amount).quantize(TENTH, ROUND_HALF_UP)}%"


def cells_of(layout, entry, total):
    amount = entry.amount.quantize(CENT, layout.rounding)
    share = share_of(layout, entry, total)
    return [entry.name, str(entry.orders), str(entry.quantity), str(amount), share]


def as_csv(layout, rows):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow([label.lower() for label in layout.labels])
    writer.writerows(rows)
    return out.getvalue()


def as_text(layout, rows):
    table = [list(layout.labels)] + rows
    widths = [max(len(line[i]) for line in table) for i in range(len(layout.labels))]
    lines = [layout.title, layout.underline * len(layout.title)]
    for line in table:
        cells = [line[0].ljust(widths[0])]
        cells += [cell.rjust(width) for cell, width in zip(line[1:], widths[1:])]
        lines.append("  ".join(cells))
    return "\n".join(lines) + "\n"


def region_report(text, limit=None, style="text"):
    groups = {}
    for line, row in read_rows(text, limit, style):
        name = row["region"].strip()
        if row["status"] != "cancelled" and name:
            groups.setdefault(name, Entry(name)).add(1, *read_sale(line, row))
    entries = sorted(groups.values(), key=lambda entry: (-entry.amount, entry.name))
    total = summed("Total", entries)
    shown, rest = cut(entries, limit)
    if rest:
        shown.append(summed("Other", rest))
    rows = [cells_of(REGION, entry, total) for entry in shown]
    if style == "csv":
        return as_csv(REGION, rows)
    if not rows:
        return "No sales.\n"
    return as_text(REGION, rows + [cells_of(REGION, total, total)])


def product_report(text, limit=None, style="text"):
    groups = {}
    for line, row in read_rows(text, limit, style):
        name = row["product"].strip() or "(no name)"
        quantity, amount = read_sale(line, row)
        if row["status"] != "cancelled":
            orders = 0 if row["status"] == "returned" else 1
            groups.setdefault(name, Entry(name)).add(orders, quantity, amount)
    entries = sorted(groups.values(), key=lambda entry: -entry.quantity)
    total = summed("Total", entries)
    shown, rest = cut(entries, limit)
    rows = [cells_of(PRODUCT, entry, total) for entry in shown]
    if style == "csv":
        return as_csv(PRODUCT, rows)
    more = f"({len(rest)} more)\n" if rest else ""
    return as_text(PRODUCT, rows + [cells_of(PRODUCT, total, total)]) + more


def customer_report(text, limit=None, style="text"):
    groups = {}
    for line, row in read_rows(text, limit, style):
        name = row["customer"].strip().lower() or "guest"
        if row["status"] not in ("cancelled", "returned"):
            quantity, amount = read_sale(line, row)
            rounded = amount.quantize(CENT, ROUND_HALF_UP)
            groups.setdefault(name, Entry(name)).add(1, quantity, rounded)
    if not groups:
        return ""
    shown, _ = cut([groups[name] for name in sorted(groups)], limit)
    total = summed("Total", shown)
    rows = [cells_of(CUSTOMER, entry, total) for entry in shown]
    if style == "csv":
        return as_csv(CUSTOMER, rows)
    return as_text(CUSTOMER, rows + [cells_of(CUSTOMER, total, total)])


def month_report(text, limit=None, style="text"):
    groups = {}
    for line, row in read_rows(text, limit, style):
        if row["status"] != "cancelled":
            name = read_month(line, row)
            groups.setdefault(name, Entry(name)).add(1, *read_sale(line, row))
    entries = [groups[name] for name in sorted(groups)]
    for entry in entries:
        entry.amount = entry.amount.quantize(CENT, ROUND_HALF_UP)
    total = summed("Total", entries)
    shown = entries[-limit:] if limit else entries
    rows = [cells_of(MONTH, entry, total) for entry in shown + [total]]
    if style == "csv":
        return as_csv(MONTH, rows)
    if not entries:
        return f"{MONTH.title}\n{MONTH.underline * len(MONTH.title)}\nNo sales.\n"
    return as_text(MONTH, rows)


REPORTS = {
    "region": region_report,
    "product": product_report,
    "customer": customer_report,
    "month": month_report,
}


def parse_options(argv):
    parser = argparse.ArgumentParser(
        prog="reports.py", description="Sales reports from an order file."
    )
    parser.add_argument("kind", choices=list(REPORTS))
    parser.add_argument("file", help="an order file, or - for the standard input")
    parser.add_argument("--limit", type=int, help="how many lines to show")
    parser.add_argument("--style", default="text", help="text or csv")
    parser.add_argument("--output", help="write the report to this file")
    return parser.parse_args(argv)


def read_file(path):
    if path == "-":
        return sys.stdin.read()
    with open(path, encoding="utf-8", newline="") as source:
        return source.read()


def main(argv=None):
    options = parse_options(argv)
    try:
        text = read_file(options.file)
    except OSError as error:
        print(f"cannot read {options.file}: {error.strerror}", file=sys.stderr)
        return 2
    try:
        report = REPORTS[options.kind](text, options.limit, options.style)
    except ReportError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    if options.output:
        with open(options.output, "w", encoding="utf-8", newline="") as target:
            target.write(report)
    else:
        sys.stdout.write(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())
