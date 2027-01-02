#!/usr/bin/env python3
"""Write `values.tsv`: correction factors and shrinkage of BD-044 by the public equations of plan §14.9 and §20.5, worked out to 50 digits apart from
forl-qty. No number comes from a licensed table.

- `ctpl K0 K1 K2 SHIFT_F PER_PSI STD DEGF DENSITY PSI FACTOR`: STD is 60F or 15C. An equation without PER_PSI has no pressure either.
- `shrink LIGHT_PERCENT API_GAP PERCENT`: volume percent lost.

`crates/forl-qty/tests/bd_044.rs` reads it on every host.
Usage: python3 -I tests/fixtures/bd_044/make_values.py > tests/fixtures/bd_044/values.tsv
"""
import decimal
from decimal import Decimal as D

decimal.getcontext().prec = 50
CRUDE = ("341.0957", "0", "0", "0", "0")
FUEL_OIL = ("103.8720", "0.2701", "0", "0", "0")
SQUEEZED = ("341.0957", "0", "0", "0", "0.0000045")
# Made up, so that every constant of the equation counts.
MADE_UP = ("190", "0.25", "0.000001", "0.0125", "0.000006")


def at_sixty(form, degf, density):
    k0, k1, k2, shift = map(D, form[:4])
    rho = D(density)
    alpha = k0 / rho**2 + k1 / rho + k2
    d = D(degf) - 60
    return (-alpha * d * (1 + D("0.8") * alpha * (d + shift))).exp()


def ctpl(form, std, degf, density, psi):
    ctl = at_sixty(form, degf, density) / at_sixty(form, {"60F": "60", "15C": "59"}[std], density)
    return ctl / (1 - D(form[4]) * D(psi))


for form in (CRUDE, SQUEEZED, MADE_UP, FUEL_OIL):
    for std in ("60F", "15C"):
        for degf, density, psi in [
            ("60", "850", "0"), ("59", "850", "0"), ("80", "850", "0"), ("90", "850", "250"),
            ("11.93", "700.5", "0"), ("249.53", "1010", "1200"), ("140.33", "790", "14.7"),
        ]:
            psi = psi if D(form[4]) else "0"
            print("ctpl", *form, std, degf, density, psi, f"{ctpl(form, std, degf, density, psi):.20f}", sep="\t")
for light, gap in [("5", "55.8"), ("20", "48"), ("0.5", "30"), ("50", "80"), ("0", "55.8"), ("5", "0"), ("100", "10")]:
    c, g = D(light), D(gap)
    lost = D("4.86e-8") * c * (100 - c) ** D("0.819") * g ** D("2.28") if g else D(0)
    print("shrink", light, gap, f"{lost:.20f}", sep="\t")
