import argparse
import csv
import io
import sys
from datetime import datetime
from decimal import ROUND_HALF_EVEN, ROUND_HALF_UP, Decimal, InvalidOperation

COLUMNS = ["date", "region", "product", "customer", "quantity", "price", "status"]
CENT = Decimal("0.01")
TENTH = Decimal("0.1")


class ReportError(Exception):
    pass


def region_report(text, limit=None, style="text"):
    if style not in ("text", "csv"):
        raise ReportError(f"unknown style {style!r}")
    if limit is not None and limit < 0:
        raise ReportError("limit must not be negative")
    reader = csv.DictReader(io.StringIO(text))
    if reader.fieldnames != COLUMNS:
        raise ReportError("unexpected header")
    groups = {}
    for row in reader:
        if None in row or None in row.values():
            raise ReportError(f"line {reader.line_num}: wrong number of columns")
        if row["status"] == "cancelled":
            continue
        name = row["region"].strip()
        if not name:
            continue
        try:
            quantity = int(row["quantity"])
        except ValueError:
            raise ReportError(f"line {reader.line_num}: bad quantity {row['quantity']!r}")
        try:
            price = Decimal(row["price"])
        except InvalidOperation:
            raise ReportError(f"line {reader.line_num}: bad price {row['price']!r}")
        if row["status"] == "returned":
            quantity = -quantity
        group = groups.setdefault(name, {"orders": 0, "quantity": 0, "amount": Decimal(0)})
        group["orders"] += 1
        group["quantity"] += quantity
        group["amount"] += quantity * price
    names = sorted(groups, key=lambda name: (-groups[name]["amount"], name))
    total_orders = 0
    total_quantity = 0
    total_amount = Decimal(0)
    for name in names:
        total_orders += groups[name]["orders"]
        total_quantity += groups[name]["quantity"]
        total_amount += groups[name]["amount"]
    if limit is not None and len(names) > limit:
        other = {"orders": 0, "quantity": 0, "amount": Decimal(0)}
        for name in names[limit:]:
            other["orders"] += groups[name]["orders"]
            other["quantity"] += groups[name]["quantity"]
            other["amount"] += groups[name]["amount"]
        shown = [(name, groups[name]) for name in names[:limit]]
        shown.append(("Other", other))
    else:
        shown = [(name, groups[name]) for name in names]
    rows = []
    for name, group in shown:
        share = Decimal("0.0")
        if total_amount:
            share = (group["amount"] * 100 / total_amount).quantize(TENTH, ROUND_HALF_UP)
        amount = group["amount"].quantize(CENT, ROUND_HALF_UP)
        rows.append(
            [name, str(group["orders"]), str(group["quantity"]), str(amount), f"{share}%"]
        )
    if style == "csv":
        out = io.StringIO()
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["region", "orders", "quantity", "amount", "share"])
        writer.writerows(rows)
        return out.getvalue()
    if not rows:
        return "No sales.\n"
    amount = total_amount.quantize(CENT, ROUND_HALF_UP)
    share = "100.0%" if total_amount else "0.0%"
    header = ["Region", "Orders", "Quantity", "Amount", "Share"]
    footer = ["Total", str(total_orders), str(total_quantity), str(amount), share]
    table = [header] + rows + [footer]
    widths = [max(len(line[i]) for line in table) for i in range(5)]
    lines = ["Sales by region", "=" * len("Sales by region")]
    for line in table:
        cells = [line[0].ljust(widths[0])]
        cells += [line[i].rjust(widths[i]) for i in range(1, 5)]
        lines.append("  ".join(cells))
    return "\n".join(lines) + "\n"


def product_report(text, limit=None, style="text"):
    if style not in ("text", "csv"):
        raise ReportError(f"unknown style {style!r}")
    if limit is not None and limit < 0:
        raise ReportError("limit must not be negative")
    reader = csv.DictReader(io.StringIO(text))
    if reader.fieldnames != COLUMNS:
        raise ReportError("unexpected header")
    groups = {}
    for row in reader:
        if None in row or None in row.values():
            raise ReportError(f"line {reader.line_num}: wrong number of columns")
        name = row["product"].strip() or "(no name)"
        try:
            quantity = int(row["quantity"])
        except ValueError:
            raise ReportError(f"line {reader.line_num}: bad quantity {row['quantity']!r}")
        try:
            price = Decimal(row["price"])
        except InvalidOperation:
            raise ReportError(f"line {reader.line_num}: bad price {row['price']!r}")
        if row["status"] == "cancelled":
            continue
        group = groups.setdefault(name, {"orders": 0, "quantity": 0, "amount": Decimal(0)})
        if row["status"] == "returned":
            quantity = -quantity
        else:
            group["orders"] += 1
        group["quantity"] += quantity
        group["amount"] += quantity * price
    names = sorted(groups, key=lambda name: -groups[name]["quantity"])
    total_orders = 0
    total_quantity = 0
    total_amount = Decimal(0)
    for name in names:
        total_orders += groups[name]["orders"]
        total_quantity += groups[name]["quantity"]
        total_amount += groups[name]["amount"]
    hidden = 0
    if limit is not None and len(names) > limit:
        hidden = len(names) - limit
        names = names[:limit]
    rows = []
    for name in names:
        group = groups[name]
        share = "-"
        if total_amount:
            share = (group["amount"] * 100 / total_amount).quantize(TENTH, ROUND_HALF_UP)
            share = f"{share}%"
        amount = group["amount"].quantize(CENT, ROUND_HALF_EVEN)
        rows.append([name, str(group["orders"]), str(group["quantity"]), str(amount), share])
    if style == "csv":
        out = io.StringIO()
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["product", "orders", "quantity", "amount", "share"])
        writer.writerows(rows)
        return out.getvalue()
    amount = total_amount.quantize(CENT, ROUND_HALF_EVEN)
    share = "100.0%" if total_amount else "-"
    header = ["Product", "Orders", "Quantity", "Amount", "Share"]
    footer = ["Total", str(total_orders), str(total_quantity), str(amount), share]
    table = [header] + rows + [footer]
    widths = [max(len(line[i]) for line in table) for i in range(5)]
    lines = ["Sales by product", "=" * len("Sales by product")]
    for line in table:
        cells = [line[0].ljust(widths[0])]
        cells += [line[i].rjust(widths[i]) for i in range(1, 5)]
        lines.append("  ".join(cells))
    if hidden:
        lines.append(f"({hidden} more)")
    return "\n".join(lines) + "\n"


def customer_report(text, limit=None, style="text"):
    if style not in ("text", "csv"):
        raise ReportError(f"unknown style {style!r}")
    if limit is not None and limit < 0:
        raise ReportError("limit must not be negative")
    reader = csv.DictReader(io.StringIO(text))
    if reader.fieldnames != COLUMNS:
        raise ReportError("unexpected header")
    groups = {}
    for row in reader:
        if None in row or None in row.values():
            raise ReportError(f"line {reader.line_num}: wrong number of columns")
        if row["status"] in ("cancelled", "returned"):
            continue
        name = row["customer"].strip().lower() or "guest"
        try:
            quantity = int(row["quantity"])
        except ValueError:
            raise ReportError(f"line {reader.line_num}: bad quantity {row['quantity']!r}")
        try:
            price = Decimal(row["price"])
        except InvalidOperation:
            raise ReportError(f"line {reader.line_num}: bad price {row['price']!r}")
        group = groups.setdefault(name, {"orders": 0, "quantity": 0, "amount": Decimal(0)})
        group["orders"] += 1
        group["quantity"] += quantity
        group["amount"] += (quantity * price).quantize(CENT, ROUND_HALF_UP)
    if not groups:
        return ""
    names = sorted(groups)
    if limit is not None and len(names) > limit:
        names = names[:limit]
    total_orders = 0
    total_quantity = 0
    total_amount = Decimal(0)
    for name in names:
        total_orders += groups[name]["orders"]
        total_quantity += groups[name]["quantity"]
        total_amount += groups[name]["amount"]
    rows = []
    for name in names:
        group = groups[name]
        share = Decimal("0.0")
        if total_amount:
            share = (group["amount"] * 100 / total_amount).quantize(TENTH, ROUND_HALF_UP)
        amount = group["amount"].quantize(CENT, ROUND_HALF_UP)
        rows.append(
            [name, str(group["orders"]), str(group["quantity"]), str(amount), f"{share}%"]
        )
    if style == "csv":
        out = io.StringIO()
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["customer", "orders", "items", "spent", "share"])
        writer.writerows(rows)
        return out.getvalue()
    amount = total_amount.quantize(CENT, ROUND_HALF_UP)
    share = "100.0%" if total_amount else "0.0%"
    header = ["Customer", "Orders", "Items", "Spent", "Share"]
    footer = ["Total", str(total_orders), str(total_quantity), str(amount), share]
    table = [header] + rows + [footer]
    widths = [max(len(line[i]) for line in table) for i in range(5)]
    lines = ["Sales by customer", "-" * len("Sales by customer")]
    for line in table:
        cells = [line[0].ljust(widths[0])]
        cells += [line[i].rjust(widths[i]) for i in range(1, 5)]
        lines.append("  ".join(cells))
    return "\n".join(lines) + "\n"


def month_report(text, limit=None, style="text"):
    if style not in ("text", "csv"):
        raise ReportError(f"unknown style {style!r}")
    if limit is not None and limit < 0:
        raise ReportError("limit must not be negative")
    reader = csv.DictReader(io.StringIO(text))
    if reader.fieldnames != COLUMNS:
        raise ReportError("unexpected header")
    groups = {}
    for row in reader:
        if None in row or None in row.values():
            raise ReportError(f"line {reader.line_num}: wrong number of columns")
        if row["status"] == "cancelled":
            continue
        try:
            name = datetime.strptime(row["date"], "%Y-%m-%d").strftime("%Y-%m")
        except ValueError:
            raise ReportError(f"line {reader.line_num}: bad date {row['date']!r}")
        try:
            quantity = int(row["quantity"])
        except ValueError:
            raise ReportError(f"line {reader.line_num}: bad quantity {row['quantity']!r}")
        try:
            price = Decimal(row["price"])
        except InvalidOperation:
            raise ReportError(f"line {reader.line_num}: bad price {row['price']!r}")
        if row["status"] == "returned":
            quantity = -quantity
        group = groups.setdefault(name, {"orders": 0, "quantity": 0, "amount": Decimal(0)})
        group["orders"] += 1
        group["quantity"] += quantity
        group["amount"] += quantity * price
    for group in groups.values():
        group["amount"] = group["amount"].quantize(CENT, ROUND_HALF_UP)
    names = sorted(groups)
    total_orders = 0
    total_quantity = 0
    total_amount = Decimal(0)
    for name in names:
        total_orders += groups[name]["orders"]
        total_quantity += groups[name]["quantity"]
        total_amount += groups[name]["amount"]
    if limit:
        names = names[-limit:]
    rows = []
    for name in names:
        group = groups[name]
        share = Decimal("0.0")
        if total_amount:
            share = (group["amount"] * 100 / total_amount).quantize(TENTH, ROUND_HALF_UP)
        rows.append(
            [name, str(group["orders"]), str(group["quantity"]), str(group["amount"]), f"{share}%"]
        )
    amount = total_amount.quantize(CENT, ROUND_HALF_UP)
    share = "100.0%" if total_amount else "0.0%"
    footer = ["Total", str(total_orders), str(total_quantity), str(amount), share]
    if style == "csv":
        out = io.StringIO()
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["month", "orders", "quantity", "amount", "share"])
        writer.writerows(rows)
        writer.writerow(footer)
        return out.getvalue()
    lines = ["Sales by month", "=" * len("Sales by month")]
    if not rows:
        lines.append("No sales.")
        return "\n".join(lines) + "\n"
    header = ["Month", "Orders", "Quantity", "Amount", "Share"]
    table = [header] + rows + [footer]
    widths = [max(len(line[i]) for line in table) for i in range(5)]
    for line in table:
        cells = [line[0].ljust(widths[0])]
        cells += [line[i].rjust(widths[i]) for i in range(1, 5)]
        lines.append("  ".join(cells))
    return "\n".join(lines) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(
        prog="reports.py", description="Sales reports from an order file."
    )
    parser.add_argument("kind", choices=["region", "product", "customer", "month"])
    parser.add_argument("file", help="an order file, or - for the standard input")
    parser.add_argument("--limit", type=int, help="how many lines to show")
    parser.add_argument("--style", default="text", help="text or csv")
    parser.add_argument("--output", help="write the report to this file")
    options = parser.parse_args(argv)
    try:
        if options.file == "-":
            text = sys.stdin.read()
        else:
            with open(options.file, encoding="utf-8", newline="") as source:
                text = source.read()
    except OSError as error:
        print(f"cannot read {options.file}: {error.strerror}", file=sys.stderr)
        return 2
    try:
        if options.kind == "region":
            report = region_report(text, options.limit, options.style)
        elif options.kind == "product":
            report = product_report(text, options.limit, options.style)
        elif options.kind == "customer":
            report = customer_report(text, options.limit, options.style)
        else:
            report = month_report(text, options.limit, options.style)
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
