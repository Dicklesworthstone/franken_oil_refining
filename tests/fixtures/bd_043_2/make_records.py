#!/usr/bin/env python3
"""Write `records.tsv`: the canonical bytes and the settled readings of BD-043.2, worked out apart from forl-qty.

- `basis NAME HEX`, `medium NAME HEX`, `capacity NAME HEX`: the record's bytes (§62.3), built field by field.
- `reconcile NAME AMOUNT SIGMA` and `total NAME AMOUNT SIGMA`: micro-barrels. The amount is exact (half to even), the
  standard deviation is the exact variance's root to 20 digits.

`crates/forl-qty/tests/bd_043_2.rs` reads it on every host.
Usage: python3 -I tests/fixtures/bd_043_2/make_records.py > tests/fixtures/bd_043_2/records.tsv
"""
import struct
from decimal import Decimal, getcontext
from fractions import Fraction as F

getcontext().prec = 60
DAY = 86_400_000_000_000


def field(data):
    """One field of the canonical codec: its length in base 128, low digits first, then its bytes."""
    length, head = len(data), bytearray()
    while True:
        length, low = length >> 7, length & 0x7F
        head.append(low | (0x80 if length else 0))
        if not length:
            return bytes(head) + data


def record(*parts):
    return b"".join(field(p.encode() if isinstance(p, str) else p) for p in parts).hex()


def root(variance):
    return f"{(Decimal(variance.numerator) / Decimal(variance.denominator)).sqrt():.20g}"


def reconcile(one, two, shared):
    """Least variance for two readings (amount, random, bias) of one volume, in exact fractions, with no negative weight."""
    (x, r, b), (y, s, c) = one, two
    v, w = F(r * r + b * b), F(s * s + c * c)
    together = F(b * c) if shared else F(0)
    apart = v + w - 2 * together
    weight = min(max((v - together) / apart, F(0)), F(1))
    return round(x + weight * (y - x)), root((1 - weight) ** 2 * v + weight**2 * w + 2 * weight * (1 - weight) * together)


def total(readings):
    """(amount, random, bias, group) added up; the biases of one group add before they are squared."""
    groups, variance = {}, F(0)
    for number, (_, random, bias, group) in enumerate(readings):
        variance += random * random
        groups[group or number] = groups.get(group or number, 0) + bias
    return sum(r[0] for r in readings), root(variance + sum(b * b for b in groups.values()))


def main():
    warm = struct.pack("<q", 305_372)  # 90 degF, to the nearest millikelvin
    for name, stage in {
        "tov": ("TOV", "obs_mk", warm),
        "gov": ("GOV", "obs_mk", warm),
        "gsv": ("GSV", "std60f"),
        "nsv": ("NSV", "std60f"),
        "nsv-15c": ("NSV", "std15c"),
    }.items():
        print("basis", name, record(*stage, "measured"), sep="\t")
    print("basis", "gsv-ideal", record("GSV", "std60f", "ideal_vol_60"), sep="\t")
    print("basis", "gsv-shrunk", record("GSV", "std60f", "shrinkage_corrected", "shrink:mpms-12-3"), sep="\t")
    # Whole records of states in which no volume can be.
    print("basis", "tov-standard", record("TOV", "std60f", "measured"), sep="\t")
    print("basis", "nsv-observed", record("NSV", "obs_mk", warm, "measured"), sep="\t")
    print("medium", "vacuum", record("vacuum"), sep="\t")
    print("medium", "air", record("in_air", struct.pack("<d", 1.2), struct.pack("<d", 8000.0)), sep="\t")
    amount = (50_000 * 10**6).to_bytes(16, "little", signed=True)
    head = ("forl.qty.capacity.v1", amount, "ubbl/d")
    month = struct.pack("<qq", 0, 30 * DAY)
    print("capacity", "permitted-bsd", record(*head, "stream_day", "permitted", "permit:tceq-46534", b""), sep="\t")
    print("capacity", "demonstrated-bcd", record(*head, "calendar_day", "demonstrated", "", month), sep="\t")

    bbl = 10**6
    turbine, coriolis = (98_008_090_000, 40 * bbl, 120 * bbl), (97_950_000_001, 30 * bbl, 80 * bbl)
    again = (97_990_000_000, 40 * bbl, 120 * bbl)
    noisy = (97_990_000_000, 90 * bbl, 200 * bbl)
    for name, one, two, shared in (
        ("turbine-coriolis", turbine, coriolis, False),
        ("turbine-twice", turbine, again, True),
        ("turbine-twice-apart", turbine, again, False),
        ("turbine-noisy", turbine, noisy, True),
        ("one-amount", turbine, (turbine[0], 50 * bbl, 120 * bbl), True),
        ("bias-dwarfs", (turbine[0], 1, 120 * bbl), (turbine[0] + 10, 3, 120 * bbl), True),
        ("bias-dwarfs-both", (turbine[0], 1, 120 * bbl), (turbine[0] + 10, 1, 120 * bbl), True),
        ("biases-nearly-alike", (turbine[0], 1, 3_504_512_655), (turbine[0] + 1_000, 1, 3_504_512_721), True),
    ):
        print("reconcile", name, *reconcile(one, two, shared), sep="\t")
    month = [(98_000 * bbl + day, 40 * bbl, 120 * bbl) for day in range(30)]
    print("total", "one-meter", *total([(*r, "meter:t-101") for r in month]), sep="\t")
    print("total", "two-meters", *total([(*r, "meter:t-101" if d < 10 else "meter:t-102") for d, r in enumerate(month)]), sep="\t")
    print("total", "thirty-meters", *total([(*r, None) for r in month]), sep="\t")


if __name__ == "__main__":
    main()
