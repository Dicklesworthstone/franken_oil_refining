#!/usr/bin/env python3
"""Write `values.tsv`: what BD-043.1's units are worth, worked out apart from the table in forl-qty.

The factors come from the definitions below, in exact fractions. None is copied from `crates/forl-qty/src/units.rs`.
Columns:
- unit;
- a value in it;
- the same in the base unit of its dimension, as an exact fraction;
- the bits of the f64 that forl-qty gives for it: value * (num/den) + (num/den), each operation rounded once;
- the canonical bytes of the quantity (§62.3) without a basis, or `-` for a unit that is counted in integers.

`crates/forl-qty/tests/bd_043_1.rs` reads it on every host, so the bits and bytes are the same on all of them.
Usage: python3 -I tests/fixtures/bd_043_1/make_values.py > tests/fixtures/bd_043_1/values.tsv
"""
import struct
from fractions import Fraction as F

INCH = F("0.0254")  # m, exact since 1959
POUND = F("0.45359237")  # kg, exact since 1959
GRAVITY = F("9.80665")  # m/s2, the standard acceleration
GALLON = 231 * INCH**3
BARREL = 42 * GALLON
PSI = POUND * GRAVITY / INCH**2
BTU = F("2326") * POUND  # J, International Table
ZERO_C = F("273.15")

# unit: (dimension, value, scale, offset, held in a float)
UNITS = {
    "kg": ("mass", 1, F(1), 0, True),
    "t": ("mass", 1, F(1000), 0, True),
    "lb": ("mass", 1, POUND, 0, True),
    "mkg_vac": ("mass", 1, F(1, 1000), 0, False),
    "m3": ("volume", 1, F(1), 0, True),
    "bbl": ("volume", 1, BARREL, 0, True),
    "gal": ("volume", 1, GALLON, 0, True),
    "ubbl": ("volume", 1, BARREL / 10**6, 0, False),
    "m3/d": ("volume_flow", 1, F(1), 0, True),
    "bbl/d": ("volume_flow", 1, BARREL, 0, True),
    "ubbl/d": ("volume_flow", 1, BARREL / 10**6, 0, False),
    "mol": ("amount_of_substance", 1, F(1), 0, True),
    "kmol": ("amount_of_substance", 1, F(1000), 0, True),
    "umol": ("amount_of_substance", 1, F(1, 10**6), 0, False),
    "nmol": ("amount_of_substance", 1, F(1, 10**9), 0, False),
    "K": ("temperature", 1, F(1), 0, True),
    "degC": ("temperature", 15, F(1), ZERO_C, True),
    "degF": ("temperature", 59, F(5, 9), ZERO_C - 32 * F(5, 9), True),
    "Pa": ("pressure", 1, F(1), 0, True),
    "kPa": ("pressure", 1, F(1000), 0, True),
    "bar": ("pressure", 1, F(10**5), 0, True),
    "psia": ("pressure", 1, PSI, 0, True),
    "kg/m3": ("density", 1, F(1), 0, True),
    "g/cm3": ("density", 1, F(1, 1000) / F(1, 100) ** 3, 0, True),
    "kg/mol": ("molar_mass", 1, F(1), 0, True),
    "g/mol": ("molar_mass", 1, F(1, 1000), 0, True),
    "J": ("energy", 1, F(1), 0, True),
    "MJ": ("energy", 1, F(10**6), 0, True),
    "GJ": ("energy", 1, F(10**9), 0, True),
    "MMBtu": ("energy", 1, BTU * 10**6, 0, True),
    "J/kg": ("heating_value", 1, F(1), 0, True),
    "MJ/kg": ("heating_value", 1, F(10**6), 0, True),
    "Btu/lb": ("heating_value", 1, BTU / POUND, 0, True),
    "sg60": ("specific_gravity", 1, F(1), 0, True),
    "api60": ("api_gravity", 1, F(1), 0, True),
    "frac": ("dimensionless", 1, F(1), 0, True),
    "pct": ("dimensionless", 1, F(1, 100), 0, True),
    "rin_gal": ("rin", 1, F(1), 0, False),
}


def field(data):
    """One field of the canonical codec: its length in base 128, low digits first, then its bytes."""
    length, head = len(data), bytearray()
    while True:
        length, low = length >> 7, length & 0x7F
        head.append(low | (0x80 if length else 0))
        if not length:
            return bytes(head) + data


def main():
    for unit, (dimension, value, scale, offset, floats) in UNITS.items():
        offset = F(offset)
        base = value * scale + offset
        rounded = float(value) * (scale.numerator / scale.denominator) + offset.numerator / offset.denominator
        parts = [b"forl.qty.quantity.v1", dimension.encode(), struct.pack("<d", value), unit.encode(), b""]
        coded = b"".join(map(field, parts)).hex() if floats else "-"
        bits = struct.unpack("<Q", struct.pack("<d", rounded))[0]
        print(unit, value, f"{base.numerator}/{base.denominator}", f"{bits:016x}", coded, sep="\t")


if __name__ == "__main__":
    main()
