#!/usr/bin/env python3
"""Work out without FORL what steam gives in a turbine, for real machines and for the refinery's three mains (RC-33.73).

    python3 scripts/plant/steam_turbine_reference.py --write      write steam_turbine_reference.tsv: the four machines of the stamped forecast, and the paper's three
    python3 scripts/plant/steam_turbine_reference.py [--check]    the table still says the same

`own_gas_reference.py` takes `mains` from here for the 24 hours of a day.

What differs from FORL's way:
- Steam is IAPWS R7-97(2012), typed in from its print: region 2 for dry steam, the equation of section 8.2 for the boiling point. FORL has FrankenSim's.
- Wet steam is found from dry steam: at the boiling point the heat changes by the temperature times the entropy. FORL goes along the line between the
  standard's equations for water and for steam. The share of water follows here from the heat of boiling of IAPWS SR1-86(1992).
- The heats of the middle and the low main are the two unknowns of one equation solver, where FORL goes round until nothing moves.

What is the same: the law of Sun and Smith (2014) with its 32 coefficients, read from `figures.tsv`.
"""
import argparse
import csv
import math
import sys
from pathlib import Path
from typing import NamedTuple

from scipy.optimize import brentq, root

sys.path.insert(0, str(Path(__file__).resolve().parent))
import amine_reference as amine
from cracker_catalyst_reference import STEAM, steam_kj_kg
from heaters_reference import plain

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "steam_turbine_reference.tsv"
ZERO, AIR, TECHNICAL, R = 273.15, 101_325.0, 98_066.5, 461.526
HOTTEST = 1073.15  # K, where region 2 ends
# IAPWS R7-97(2012), table 34.
N = (0.11670521452767e4, -0.72421316703206e6, -0.17073846940092e2, 0.12020824702470e5, -0.32325550322333e7,
     0.14915108613530e2, -0.48232657361591e4, 0.40511340542057e6, -0.23855557567849, 0.65017534844798e3)
# What the same release prints for checking programs: MPa and K in table 36; K, MPa and kJ/(kg K) in table 15.
BOILS = ((0.1, 0.372755919e3), (1.0, 0.453035632e3), (10.0, 0.584149488e3))
ENTROPIES = ((300.0, 0.0035, 0.852238967e1), (700.0, 0.0035, 0.101749996e2), (700.0, 30.0, 0.517540298e1))

with open(PLANT / "figures.tsv", encoding="utf-8", newline="") as text:
    SAID = {(row["case"], row["quantity"]): row["printed"] for row in csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE)}
said = lambda case, quantity: plain(SAID[case, quantity])
gauge = lambda ate: ate * TECHNICAL + AIR
LAW = {name: [said(f"turbine-law/{name}", f"{which}{i}") for which in "ab" for i in range(1, 5)] for name in ("back-small", "back-large", "condensing-small", "condensing-large")}
BORDER = {end: said("turbine-law/borders", end) * 1e6 for end in ("back", "condensing")}


class State(NamedTuple):
    pascal: float
    kelvin: float
    heat: float  # J/kg, zero for the liquid at the triple point
    entropy: float  # J/(kg K)
    dry: float


class Fall(NamedTuple):
    through: float  # kg/s
    around: float
    full: float
    watt: float
    ideal: float  # W
    behind: State


def boils(pascal):
    beta = (pascal / 1e6) ** 0.25
    e, f, g = beta**2 + N[2] * beta + N[5], N[0] * beta**2 + N[3] * beta + N[6], N[1] * beta**2 + N[4] * beta + N[7]
    d = 2 * g / (-f - math.sqrt(f * f - 4 * e * g))
    return (N[9] + d - math.sqrt((N[9] + d) ** 2 - 4 * (N[8] + N[9] * d))) / 2


def entropy(pascal, kelvin):
    p, tau = pascal / 1e6, 540 / kelvin
    ideal = [(j, n) for part, _, j, n in STEAM if part == "ideal"]
    rest = [(i, j, n) for part, i, j, n in STEAM if part == "residual"]
    slope = sum(n * j * tau ** (j - 1) for j, n in ideal) + sum(n * p**i * j * (tau - 0.5) ** (j - 1) for i, j, n in rest if j)
    gibbs = math.log(p) + sum(n * tau**j for j, n in ideal) + sum(n * p**i * (tau - 0.5) ** j for i, j, n in rest)
    return R * (tau * slope - gibbs)


heat = lambda pascal, kelvin: 1000 * steam_kj_kg(pascal, kelvin)


def at(pascal, kelvin):
    assert kelvin >= boils(pascal)
    return State(pascal, kelvin, heat(pascal, kelvin), entropy(pascal, kelvin), 1.0)


def found(pascal, **known):
    """Steam of this pressure with this `heat` or this `entropy`."""
    (name, value), = known.items()
    t = boils(pascal)
    edge = at(pascal, t)
    short = edge.heat - value if name == "heat" else t * (edge.entropy - value)
    if short > 0:
        _, water, vapor = (float(x) for x in amine.water(t))
        return State(pascal, t, edge.heat - short, edge.entropy - short / t, 1 - short / (vapor - water))
    law = heat if name == "heat" else entropy
    return at(pascal, brentq(lambda x: law(pascal, x) - value, t, HOTTEST, xtol=1e-11, rtol=1e-15))


def part(end, before, behind, flow, full=None, power=None, share=None, valve=False):
    """One part of a turbine from the state `before` to the pressure `behind`. `full` is its greatest flow, or `power` its nominal power.
    With `share` it gives that much of the ideal power whatever its size, as the rival has it. A `valve` beside it takes what is above its greatest flow."""
    ideal = before.heat - found(behind, entropy=before.entropy).heat
    if share is not None:
        return Fall(flow, 0.0, flow, share * ideal * flow, ideal * flow, found(behind, heat=before.heat - share * ideal))
    x, y = before.pascal / 1e5, behind / 1e5
    for size in ("small", "large"):
        a1, a2, a3, a4, b1, b2, b3, b4 = LAW[f"{end}-{size}"]
        a, b = a1 + a2 * x + a3 * y + a4 * x * y, b1 + b2 * x + b3 * y + b4 * x * y
        greatest = power or b * ideal * full
        if greatest < BORDER[end]:
            break
    most = greatest / (b * ideal)
    through = min(flow, most) if valve else flow
    watt = max(0.0, b * ideal * ((1 + a) * through - a * most))
    return Fall(through, flow - through, most, watt, ideal * through, found(behind, heat=before.heat - watt / flow))


def mains(high, behind, made, fed, reboilers, warmer, full):
    """The three mains in J/kg and kg/s. `reboilers` are pairs of W and K. Returns the mains, each reboiler's main and steam, and the turbine's parts."""
    warmth = [boils(p) for p in (high.pascal, *behind[:2])]
    condensed = lambda kelvin: float(amine.water(kelvin + warmer)[1])
    chosen = [max(i for i in range(3) if kelvin + warmer <= warmth[i]) for _, kelvin in reboilers]

    def hour(heats):
        each = [watt / ((high.heat, *heats)[i] - condensed(kelvin)) for i, (watt, kelvin) in zip(chosen, reboilers)]
        left, state, parts = made, high, []
        for i in range(3):
            left -= fed[i] + sum(kg for kg, main in zip(each, chosen) if main == i)
            parts.append(part("condensing" if i == 2 else "back", state, behind[i], left, full=full[i], valve=True))
            state = parts[-1].behind
        return each, parts

    miss = lambda heats: [parts.behind.heat - guess for parts, guess in zip(hour(heats)[1], heats)]
    solved = root(lambda x: [m / 1e6 for m in miss([v * 1e6 for v in x])], [high.heat / 1e6 - 0.15, high.heat / 1e6 - 0.35], tol=1e-13)
    heats = [v * 1e6 for v in solved.x]
    assert max(map(abs, miss(heats))) < 1e-3, solved
    each, parts = hour(heats)
    return [high, parts[0].behind, parts[1].behind], list(zip(chosen, each)), parts


# ---------------------------------------------------------------------------------------------------------------------------
# Real machines
# ---------------------------------------------------------------------------------------------------------------------------
def rival():
    """One share for all machines: the mean of the paper's three."""
    shares = []
    for case in PAPERS:
        before, behind, flow = opening(case)
        shares.append(said(case, "power") * 1e6 / part("back", before, behind, flow, share=1.0).watt)
    return sum(shares) / 3


PAPERS = tuple(f"turbine/varbanov-{i}" for i in (4, 5, 6))


def opening(case):
    return at(said(case, "steam_pressure") * 1e6, said(case, "steam_temperature") + ZERO), said(case, "pressure_behind") * 1e6, said(case, "steam")


def machines(share=None):
    """W of the four machines, each with its parts."""
    ton, results = 1000 / 3600, {}
    one, tap = "turbine/taranto-back-pressure", "turbine/taranto-tap"
    before = at(said(one, "steam_pressure") * 1e5, said(one, "steam_temperature") + ZERO)
    flow = said(one, "steam_in") * ton
    results[one] = [part("back", before, gauge(said(one, "pressure_behind")), flow, full=flow, share=share)]
    before = at(said(tap, "steam_pressure") * 1e5, said(tap, "steam_temperature") + ZERO)
    flow, last = said(tap, "steam_in") * ton, said(tap, "condenser_steam") * ton
    first = part("back", before, gauge(said(tap, "tap_pressure")), flow, full=flow, share=share)
    results[tap] = [first, part("condensing", first.behind, said(tap, "condenser_pressure") * 100, last, full=last, share=share)]
    for case, end in (("turbine/mill-back-pressure", "back"), ("turbine/mill-condensing", "condensing")):
        before = at(said(case, "steam_pressure") * 1e3, said(case, "steam_temperature") + ZERO)
        flow = said(case, "steam")
        size = {"power": said(case, "nominal_power") * 1e6} if end == "back" else {"full": flow}
        results[case] = [part(end, before, said(case, "pressure_behind") * 1e3, flow, share=share, **size)]
    electric = said("turbine/mill", "generator_efficiency") / 100
    return {case: (sum(p.watt for p in parts) * (electric if "mill" in case else 1.0), parts) for case, parts in results.items()}


def rows():
    out = [("rival", "share", rival())]
    for case, (watt, parts) in machines().items():
        out.append((case, "power", watt))
        for i, one in enumerate(parts, 1):
            out += [(f"{case}/{i}", name, value) for name, value in (
                ("power", one.watt), ("ideal_power", one.ideal), ("greatest_steam", one.full), ("temperature_behind", one.behind.kelvin), ("dryness_behind", one.behind.dry))]
    out += [(case, "power_of_the_rival", watt) for case, (watt, _) in machines(rival()).items()]
    for case in PAPERS:
        before, behind, flow = opening(case)
        out.append((case, "power", part("back", before, behind, flow, full=flow).watt))
    return out


def check(path):
    for mpa, kelvin in BOILS:
        assert abs(boils(mpa * 1e6) / kelvin - 1) < 1e-8, (mpa, boils(mpa * 1e6))
    for kelvin, mpa, printed in ENTROPIES:
        assert abs(entropy(mpa * 1e6, kelvin) / 1000 / printed - 1) < 1e-8, (kelvin, mpa)
    with open(path, encoding="utf-8", newline="") as table:
        kept = {(r["machine"], r["quantity"]): float(r["value"]) for r in csv.DictReader(table, delimiter="\t")}
    now = {(m, q): v for m, q, v in rows()}
    far = [name for name in now.keys() | kept.keys() if name not in now or name not in kept or not abs(now[name] / kept[name] - 1) <= 1e-8]
    print(f"{len(now)} numbers, {len(far)} are not as in the table")
    for name in sorted(far)[:10]:
        print(" ".join(name), now.get(name), kept.get(name))
    return int(bool(far) or not kept)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if not asked.write:
        return check(asked.table)
    lines = ["machine\tquantity\tvalue", *(f"{m}\t{q}\t{v:.10g}" for m, q, v in rows())]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines) - 1} numbers written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
