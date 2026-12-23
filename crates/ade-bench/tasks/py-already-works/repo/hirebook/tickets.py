import json
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

DEPOTS = {"lund": "Lund", "malmo": "Malmö"}
FLAGS = ("member", "insurance", "cleaning")
FIELDS = ("ticket", "depot", "customer", "tool", "out", "back") + FLAGS


class TicketError(Exception):
    pass


@dataclass(frozen=True)
class Ticket:
    number: str
    depot: str
    customer: str
    tool: str
    out: datetime
    back: datetime
    member: bool
    insurance: bool
    cleaning: bool


def read_moment(data, field):
    try:
        moment = datetime.fromisoformat(data[field])
    except (TypeError, ValueError):
        raise TicketError(f"{field}: not a date and time: {data[field]!r}")
    if moment.tzinfo is None:
        raise TicketError(f"{field}: the UTC offset is missing")
    return moment.replace(second=0, microsecond=0, tzinfo=None)


def parse_ticket(data):
    for field in FIELDS:
        if field not in data:
            raise TicketError(f"{field}: missing")
    for field in FLAGS:
        if not isinstance(data[field], bool):
            raise TicketError(f"{field}: neither true nor false")
    if data["depot"] not in DEPOTS:
        raise TicketError(f"depot: unknown depot {data['depot']!r}")
    out = read_moment(data, "out")
    back = read_moment(data, "back")
    if back < out:
        raise TicketError("back: before the hand-over")
    return Ticket(
        number=data["ticket"],
        depot=data["depot"],
        customer=data["customer"],
        tool=data["tool"],
        out=out,
        back=back,
        member=data["member"],
        insurance=data["insurance"],
        cleaning=data["cleaning"],
    )


def load_ticket(path):
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
    except OSError as error:
        raise TicketError(f"{path}: {error.strerror}")
    except ValueError:
        raise TicketError(f"{path}: not a JSON file")
    if not isinstance(data, dict):
        raise TicketError(f"{path}: not a ticket")
    return parse_ticket(data)


def load_folder(folder):
    tickets = [load_ticket(path) for path in sorted(Path(folder).glob("*.json"))]
    if not tickets:
        raise TicketError(f"{folder}: no tickets")
    return tickets
