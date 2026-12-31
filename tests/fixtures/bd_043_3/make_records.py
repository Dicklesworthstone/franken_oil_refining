#!/usr/bin/env python3
"""Write `records.tsv`: the canonical bytes, the roundings, the costs and the probabilities of BD-043.3, worked out apart from forl-qty.

- `record NAME HEX`: a record's bytes (§62.3), built field by field.
- `round MODE STEP NUM DEN ROUNDED`: NUM/DEN minor units, rounded to multiples of STEP by Python's decimal module.
- `cost NAME NUM DEN`: minor units, in exact fractions.
- `steps TAKEN REFUSED C H S N O NI V OTHER`: an element ledger next to its limits after 100,000 random steps.
- `hazard H P`: 1 - exp(-H), to 25 digits.

`crates/forl-qty/tests/bd_043_3.rs` reads it on every host.
Usage: python3 -I tests/fixtures/bd_043_3/make_records.py > tests/fixtures/bd_043_3/records.tsv
"""
import decimal
import struct
from decimal import Decimal
from fractions import Fraction as F

decimal.getcontext().prec = 80
MODES = {
    "half_even": decimal.ROUND_HALF_EVEN,
    "half_up": decimal.ROUND_HALF_UP,
    "down": decimal.ROUND_DOWN,
    "up": decimal.ROUND_UP,
}
BBL_M3 = F(158_987_294_928, 10**12)
GAL_M3 = F(3_785_411_784, 10**12)


def field(data):
    """One field of the canonical codec: its length in base 128, low digits first, then its bytes."""
    length, head = len(data), bytearray()
    while True:
        length, low = length >> 7, length & 0x7F
        head.append(low | (0x80 if length else 0))
        if not length:
            return bytes(head) + data


def record(*parts):
    return b"".join(field(p.encode() if isinstance(p, str) else p) for p in parts)


def wide(value):
    return value.to_bytes(16, "little", signed=True)


def instant(ns):
    return struct.pack("<q", ns)


def splitmix(state):
    while True:
        state = (state + 0x9E37_79B9_7F4A_7C15) % 2**64
        z = state
        z = (z ^ (z >> 30)) * 0xBF58_476D_1CE4_E5B9 % 2**64
        z = (z ^ (z >> 27)) * 0x94D0_49BB_1331_11EB % 2**64
        yield z ^ (z >> 31)


def ledger_after(count):
    """A step whose sum fits 128 bits in every column is taken, and any other refused as a whole."""
    numbers, taken = splitmix(43), 0
    least, most = -(2**127), 2**127 - 1
    held = [least + (c // 2 << 62) if c % 2 else most - (c // 2 << 62) for c in range(8)]
    for _ in range(count):
        sums = [h + (n - 2**64 if n >= 2**63 else n) for h, n in zip(held, (next(numbers) for _ in range(8)), strict=True)]
        if all(least <= s <= most for s in sums):
            held, taken = sums, taken + 1
    return taken, count - taken, *held


def main():
    net = record("NSV", "std60f", "measured")
    # A UTC stamp: its version and axis, the valid span, no sample, when it was available and recorded, no vintage.
    stamp = record(b"\1", b"\1", instant(0), instant(1), b"\0", instant(1_000), instant(1_000), b"\0")
    half = wide(1) + wide(2)
    for name, data in {
        "rins": record("forl.qty.amount.v1", wide(-50_000), "rin_gal"),
        "barrels": record("forl.qty.volume.v1", wide(98_008_090_000), "ubbl", net),
        "money": record("forl.qty.money.v1", wide(-752_500), "USD"),
        "price-bbl": record("forl.qty.unit_price.v1", wide(7_525), struct.pack("<Q", 1), "USD", "bbl", net),
        "price-rin": record("forl.qty.unit_price.v1", wide(1_331), struct.pack("<Q", 10), "USD", "rin_gal", b""),
        "fx": record("forl.qty.fx_rate.v1", wide(27), struct.pack("<Q", 20), "USD", "CAD", stamp),
        "event": record(
            "forl.qty.rounding_event.v1", "half_even", struct.pack("<I", 1), "fa_slot",
            half[:16], half[16:], wide(0), "USD", half[:16], half[16:],
        ),
    }.items():
        print("record", name, data.hex(), sep="\t")

    sizes = [F(0), F(1, 2), F(3, 2), F(5, 2), F(7, 2), F(1, 3), F(2, 3), F(5), F(15), F(25), F(74, 10), F(75, 10), F(76, 10), F(249, 2),
             F(251, 2), F(150), F(250), F(10**30 + 1, 2), F(10**24 + 1, 7)]
    for mode, rounding in MODES.items():
        for step in (1, 5, 100):
            for value in sorted({s * sign for s in sizes for sign in (1, -1)}):
                # No fraction here is a tie unless its decimals end, so that 80 digits decide every one.
                steps = (Decimal(value.numerator) / Decimal(value.denominator * step)).to_integral_value(rounding)
                print("round", mode, step, value.numerator, value.denominator, int(steps) * step, sep="\t")

    print("steps", *ledger_after(100_000), sep="\t")
    ubbl = 1_234_567_891
    for name, value in {
        "crude": F(7_525) * ubbl / 10**6,
        # Gasoline at 214.55 cents a gallon, by the barrel of 42 gallons.
        "gasoline": F(21_455, 100) * ubbl / 10**6 * (BBL_M3 / GAL_M3),
        # A tonne at 612.50 dollars, weighed in grams.
        "coke": F(61_250) * 987_654_321 / 10**6,
        "rins": F(1_331, 10) * 7_777_777,
    }.items():
        print("cost", name, value.numerator, value.denominator, sep="\t")

    for hazard in ("0", "3e-9", "3e-5", "3e-2", "0.3", "1.5", "2", "4", "36.5", "40", "800"):
        # The value that a float of this name has.
        exact = 1 - (-Decimal(float(hazard))).exp()
        print("hazard", hazard, f"{exact:.25g}", sep="\t")


if __name__ == "__main__":
    main()
