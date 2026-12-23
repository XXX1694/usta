from decimal import ROUND_HALF_UP, Decimal, InvalidOperation

CENT = Decimal("0.01")
VAT_PERCENT = 25


def to_money(text):
    try:
        value = Decimal(text)
    except (InvalidOperation, TypeError):
        raise ValueError(f"not an amount: {text!r}")
    if value < 0:
        raise ValueError(f"negative amount: {text!r}")
    return value


def rounded(value):
    return value.quantize(CENT, ROUND_HALF_UP)


def vat_inside(total):
    return rounded(total * VAT_PERCENT / (100 + VAT_PERCENT))


def shown(value):
    return f"{rounded(value):,.2f}"
