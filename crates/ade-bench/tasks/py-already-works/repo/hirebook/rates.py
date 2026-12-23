import json
from dataclasses import dataclass
from decimal import Decimal
from pathlib import Path

from hirebook.money import to_money

RATES_FILE = Path(__file__).resolve().parent.parent / "rates.json"


class RateError(Exception):
    pass


@dataclass(frozen=True)
class Rate:
    name: str
    day: Decimal
    week: Decimal
    insurance: Decimal


@dataclass(frozen=True)
class RateCard:
    cleaning: Decimal
    tools: dict

    def find(self, tool):
        if tool not in self.tools:
            raise RateError(f"no price for {tool!r}")
        return self.tools[tool]


def parse_rates(data):
    tools = {}
    for key, entry in data["tools"].items():
        try:
            tools[key] = Rate(
                name=entry["name"],
                day=to_money(entry["day"]),
                week=to_money(entry["week"]),
                insurance=to_money(entry["insurance"]),
            )
        except KeyError as error:
            raise RateError(f"{key}: {error.args[0]} is missing")
        except ValueError as error:
            raise RateError(f"{key}: {error}")
    return RateCard(cleaning=to_money(data["cleaning"]), tools=tools)


def load_rates(path=RATES_FILE):
    return parse_rates(json.loads(Path(path).read_text(encoding="utf-8")))
