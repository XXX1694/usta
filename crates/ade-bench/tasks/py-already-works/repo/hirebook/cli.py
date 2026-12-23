import argparse
import sys

from hirebook.invoice import make_invoice, render, render_summary
from hirebook.money import shown
from hirebook.rates import RateError, load_rates
from hirebook.tickets import TicketError, load_folder, load_ticket


def show_invoice(options, rates):
    return render(make_invoice(load_ticket(options.file), rates))


def show_summary(options, rates):
    return render_summary([make_invoice(ticket, rates) for ticket in load_folder(options.folder)])


def show_rates(options, rates):
    lines = [f"{'Tool':<20}{'Day':>10}{'Week':>10}{'Insurance':>12}"]
    for key in sorted(rates.tools):
        rate = rates.tools[key]
        lines.append(
            f"{rate.name:<20}{shown(rate.day):>10}{shown(rate.week):>10}{shown(rate.insurance):>12}"
        )
    return "\n".join(lines) + "\n"


def build_parser():
    parser = argparse.ArgumentParser(prog="hirebook", description="Invoices for tool hire.")
    commands = parser.add_subparsers(dest="command", required=True)
    invoice = commands.add_parser("invoice", help="the invoice of one ticket")
    invoice.add_argument("file")
    invoice.set_defaults(run=show_invoice)
    summary = commands.add_parser("summary", help="one line per ticket of a folder")
    summary.add_argument("folder")
    summary.set_defaults(run=show_summary)
    rates = commands.add_parser("rates", help="the price list")
    rates.set_defaults(run=show_rates)
    return parser


def main(argv=None):
    options = build_parser().parse_args(argv)
    try:
        sys.stdout.write(options.run(options, load_rates()))
    except (TicketError, RateError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0
