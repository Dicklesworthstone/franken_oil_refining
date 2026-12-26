#!/usr/bin/env python3
"""Foretell what a refinery's crude became in a year, from the crude alone (RC-33.27). Writes tests/fixtures/plant/refinery_year_reference.tsv.

    python3 scripts/plant/refinery_year_reference.py [--check | --score]

The crude of a year is a blend by mass of the 37 crudes of RC-33.20. A cumulated yield is read along a straight line between two measured
borders. The percent that a crude's cuts lack counts as gas. Past 550 °C the last closed cut goes on at its slope. This is the second
calculation: the test plant_refinery_year of forl-unitops does the same sums without it.

`--check` compares with the table, `--score` holds the numbers against the refineries, and without either the table is written.
"""
import csv
import re
import sys
from pathlib import Path

import numpy as np
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "refinery_year_reference.tsv"
GROUPS = ["gas_and_naphtha", "kerosene", "gas_oil", "atmospheric_residue", "vacuum_gas_oil", "vacuum_residue"]
BORDERS = np.array([165.0, 250.0, 380.0, 560.0])  # °C, the cuts of another refinery's towers (Sarroch)
FROM = {
    "from_west_africa": ["Bonga", "Okwuib", "Aseng"],
    "from_north_africa": ["El Sharara", "El Bouri", "Rhem."],
    "from_north_sea": ["Forties"],
    "from_soviet_union": ["Urals"],
    "from_middle_east": ["Arab L", "Arab M", "Arab H", "Basrah L", "Iranian H", "Kirkuk", "KEB", "Forouzan"],
    "from_elsewhere": None,
}
SOVIET = ["Urals", "Kazakh1", "Kazakh2", "CPC1", "CPC2", "LSCO", "Azeri L", "Varandey", "Cheleken", "Caspian H", "Kumkol", "Bozachi"]
HABIT = np.array([1 / 3, 1 / 9, 2 / 9, 1 / 3, 1 / 6, 1 / 6]) * 100


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def number(printed):
    """1450530594 of 1.450.530.594, 4779.7 of 4779,7, 95 of 95-175, 24 of 24% and -30.2 of -30,2."""
    text = re.match(r"-?[\d.,]+", printed)[0]
    return float(text.replace(".", "") if text.count(".") > 1 else text.replace(",", "."))


FIGURES = {(f["case"].removeprefix("refinery/"), f["quantity"]): number(f["printed"]) for f in table("figures.tsv") if f["case"].startswith("refinery/")}
CRUDES = table("crude_cuts.tsv")
ENDS = {r["quantity"]: [[float(t or "inf") for t in c.split("-")] for c in r["printed"].split()] for r in CRUDES if r["nr"] == "0"}


def cells(quantity):
    return {r["crude"]: [float(c.replace(",", ".")) if c != "-" else np.nan for c in r["printed"].split()] for r in CRUDES if r["quantity"] == quantity and r["nr"] != "0"}


WHOLE = cells("whole")
NAMES = list(WHOLE)
YIELDS = np.array([cells("yield")[n] for n in NAMES])


def sulfur():
    """wt% of sulfur in each cut that has a yield. Its table is cut more finely, lacks 360 to 380 °C, and has empty cells where a cut was too small."""
    found = cells("sulfur")
    found["Caspian H"] = [np.nan, *found["Caspian H"][:-1]]  # printed one column too far to the left
    fine = np.array([found[n] for n in NAMES])
    made = np.full(YIELDS.shape, np.nan)
    for i, (a, b) in enumerate(ENDS["yield"]):
        inside = [k for k, (c, d) in enumerate(ENDS["sulfur"]) if a <= c and d <= b]
        if inside:
            width = np.array([1.0 if np.isinf(b) else ENDS["sulfur"][k][1] - ENDS["sulfur"][k][0] for k in inside])
            known = ~np.isnan(fine[:, inside])
            made[:, i] = (np.nan_to_num(fine[:, inside]) * width).sum(1) / np.where(known.any(1), (known * width).sum(1), np.nan)
    gap = ENDS["yield"].index([360.0, 380.0])
    made[:, gap] = (made[:, gap - 1] + made[:, gap + 1]) / 2
    # What is empty now lies below 130 °C and holds next to no sulfur, but for one crude whose table ends at 490 °C. What its other cuts lack
    # of the whole crude's sulfur is spread over the rest of it.
    empty = np.isnan(made)
    made = np.nan_to_num(made)
    heavy = empty.copy()
    heavy[:, :4] = False
    assert [NAMES[i] for i in np.flatnonzero(heavy.any(1))] == ["Kuwait L"]
    i = NAMES.index("Kuwait L")
    made[i, heavy[i]] = (100 * WHOLE["Kuwait L"][1] - YIELDS[i] @ made[i]) / YIELDS[i, heavy[i]].sum()
    return made


SULFUR = sulfur()


def cumulated(cuts):
    """Temperatures and what has boiled up to them, the gas included, one closed cut past the last measured border."""
    t = [0.0] + [b for _, b in ENDS["yield"][:-1]]
    y = np.cumsum([100 - cuts.sum(), *cuts[:-1]])
    return np.array([*t, 2 * t[-1] - t[-2]]), np.array([*y, 2 * y[-1] - y[-2]])


def boiled(cuts, at):
    t, y = cumulated(cuts)
    assert (np.asarray(at) <= t[-1]).all()
    return np.interp(at, t, y)


def groups(cuts, borders=BORDERS):
    a, b, c, d = boiled(cuts, borders)
    return np.array([a, b - a, c - b, 100 - c, d - c, 100 - d])


def mean(names):
    """Equal shares of the crudes named, as a share of each of the 37."""
    return np.eye(len(NAMES))[[NAMES.index(n) for n in names]].mean(0)


def slate(soviet=None):
    """The share of each of the 37 crudes in Taranto's year."""
    home, away = FIGURES["taranto-2005", "national_crude"], FIGURES["taranto-2005", "imported_crude"]
    parts = {k: FIGURES["taranto", k] for k in FROM}
    bought = sum(parts[k] * mean(soviet if soviet and k == "from_soviet_union" else FROM[k] or NAMES) for k in FROM) / sum(parts.values())
    return (home * mean(["Val'Dagri"]) + away * bought) / (home + away)


def groups_sulfur(weights):
    """wt% of the crude that is sulfur, in each group: by mass, cut by cut, each border going through its cut at a constant sulfur."""
    cuts = weights @ YIELDS
    mass = (weights[:, None] * YIELDS * SULFUR).sum(0) / 100
    t, y = cumulated(cuts)
    # The open cut above 550 °C is split by the mass that the extrapolation sends below the border.
    s = np.cumsum([0, *mass[:-1]])
    up_to = [np.interp(b, t[:-1], s) for b in BORDERS[:3]]
    a, b, c = up_to
    d = s[-1] + mass[-1] * (np.interp(BORDERS[3], t, y) - y[-2]) / cuts[-1]
    return np.array([a, b - a, c - b, mass.sum() - c, d - c, mass.sum() - d])


def calculated():
    blend, alike = slate() @ YIELDS, mean(NAMES) @ YIELDS
    of = {
        "law": groups(blend),
        "alike": groups(alike),
        "habit": HABIT,
        "lower": groups(blend, BORDERS - 10),
        "higher": groups(blend, BORDERS + 10),
        "soviet": groups(slate(SOVIET) @ YIELDS),
        "sulfur": groups_sulfur(slate()),
    }
    rows = [("taranto-2005", f"{way}:{g}", v) for way, values in of.items() for g, v in zip(GROUPS, values)]
    rows.append(("taranto-2005", "crude_sulfur", slate() @ [WHOLE[n][1] for n in NAMES]))
    for case, assays in (("taranto-new-cpc", ["CPC1", "CPC2"]), ("taranto-new-urals", ["Urals"])):
        cuts = ["heavy_naphtha", "kerosene", "gas_oil", "light_vacuum_gas_oil", "heavy_vacuum_gas_oil", "residue"]
        at = [FIGURES[case, f"{c}_from"] for c in cuts]
        for name in assays:
            y = np.array([0, *boiled(YIELDS[NAMES.index(name)], at), 100])
            rows += [(case, f"{name}:{c}", v) for c, v in zip(["light_naphtha", *cuts], np.diff(y))]
    density = np.array([WHOLE[n][0] for n in NAMES])
    left = np.array([groups(y)[3] for y in YIELDS])
    slope, level = np.polyfit(density, left, 1)
    api = 141.5 / (131.5 + FIGURES["sarroch-2003", "crude_gravity_of_2005"]) * 0.999019  # g/cm3 of water at 60 °F
    rows.append(("sarroch-2003", "by_density:atmospheric_residue", slope * api + level))
    return rows


def shares(case):
    f = lambda q: FIGURES[case, q]
    residue = f("vacuum_gas_oil") + f("vacuum_residue") - f("bought_residue")
    kt = [f("gas") + f("naphtha"), f("kerosene"), f("gas_oil"), residue, f("vacuum_gas_oil"), f("vacuum_residue") - f("bought_residue")]
    return np.array(kt) / f("crude") * 100


def rms(misses):
    return float(np.sqrt(np.mean(np.square(misses))))


def score(rows):
    made = {(c, q): v for c, q, v in rows}
    plant, plan = shares("taranto-2005"), shares("taranto-plan")
    print("Taranto 2005, wt% of the crude  " + "".join(f"{g:>21}" for g in GROUPS) + f"{'RMS miss':>10}")
    print(f"{'plant':32}" + "".join(f"{v:21.2f}" for v in plant))
    ways = ("law", "alike", "habit", "lower", "higher", "soviet")
    miss = {way: np.array([made["taranto-2005", f"{way}:{g}"] for g in GROUPS]) - plant for way in ways} | {"the plan at full capacity": plan - plant}
    for way, values in miss.items():
        print(f"{way + ', miss':32}" + "".join(f"{v:+21.2f}" for v in values) + f"{rms(values):10.2f}")
    print("sulfur, wt% of the crude        " + "".join(f"{made['taranto-2005', f'sulfur:{g}']:21.3f}" for g in GROUPS))
    law, rivals = rms(miss["law"]), min(rms(miss["alike"]), rms(miss["habit"]))
    print(f"verdict: {law:.2f} points, the better rival {rivals:.2f}; level", 3 if law <= 3 and law < rivals else 2 if law <= 5 else 1)
    f = lambda q: FIGURES["falconara-2004", q]
    tower = f("vacuum_tower_electricity") / f("vacuum_tower_electricity_per_t")
    print(f"Falconara 2004, residue: {100 * (tower - 1000 * f('bought_residue')) / f('crude'):.2f}, all crudes alike {made['taranto-2005', 'alike:atmospheric_residue']:.2f}")
    f = lambda q: FIGURES["rome-2004", q]
    low = f("visbreaker_charge") / f("crude") * 100
    print(f"Rome 2004, residue: from {low:.2f} to {low + 1e5 * f('vacuum_tower_charge') / f('crude'):.2f}")
    f = lambda q: FIGURES["sarroch-2003", q]
    charge = sum(v for (c, q), v in FIGURES.items() if c == "sarroch-2003" and "_charge_" in q)
    print(f"Sarroch 2003, residue: {100 * (f('residue_to_v1') + f('residue_to_v2') + f('residue_to_cracker')) / charge:.2f}, by its density {made['sarroch-2003', 'by_density:atmospheric_residue']:.2f}")
    for case, assays in (("taranto-new-cpc", ["CPC1", "CPC2"]), ("taranto-new-urals", ["Urals"])):
        cuts = [q.split(":")[1] for c, q, _ in rows if c == case and q.startswith(assays[0])]
        flows = np.array([FIGURES[case, c] for c in cuts])
        flows[0] += FIGURES[case, "propane"] + FIGURES[case, "butane"]
        design = flows / flows.sum() * 100
        for name in assays:
            off = np.array([made[case, f"{name}:{c}"] for c in cuts]) - design
            print(f"{case}, {name} minus the designer: " + " ".join(f"{v:+.2f}" for v in off) + f"  RMS {rms(off):.2f}")


def main():
    rows = calculated()
    if "--score" in sys.argv:
        score(rows)
    elif "--check" in sys.argv:
        there = {(r["case"], r["quantity"]): float(r["value"]) for r in table(PATH.name)}
        assert set(there) == {r[:2] for r in rows}, "other rows"
        worst = greatest(abs(there[c, q] - v) for c, q, v in rows)
        print(f"{len(rows)} numbers, the largest difference {worst:.1e}")
        sys.exit(int(worst > 1e-7))
    else:
        PATH.write_text("case\tquantity\tvalue\n" + "".join(f"{c}\t{q}\t{v:.9f}\n" for c, q, v in rows))
        print(f"{len(rows)} numbers written")


if __name__ == "__main__":
    main()
