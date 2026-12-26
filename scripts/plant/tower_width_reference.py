#!/usr/bin/env python3
"""How wide is a crude tower? Calculates tests/fixtures/plant/tower_width_reference.tsv again, without FORL (RC-33.64).

    python3 scripts/plant/tower_width_reference.py --check [--day DAY] [--table TABLE]
    python3 scripts/plant/tower_width_reference.py --write --day DAY

A second calculation for `crates/forl-flowsheet/tests/tower_width.rs`. The tower of RC-33.5 is the one that `crude_tower_reference.py` solves with
SciPy, and the flooding law is the one that `crude_width_reference.py` typed in again from its prints. Its result for each tray is the width that lets
the vapor pass at 85 in 100 of the speed at flood, with trays 30 inches apart.

DAY is the file that `examples/crude_state.rs` writes (.tsv or .tsv.gz). From it come the trays of FORL's own tower on Leona crude in the first hour, and the size that
its header names, which must be the one calculated here. Without DAY those rows are not checked, and the output says so.

`--check` passes if every width is within 1 mm of the table's. Exit 0 if so, 1 if not.
"""
import argparse
import gzip
import math
import pathlib
import sys

import numpy as np

from crude_tower_reference import FIXTURES, WATER, R, Tower, figures
from crude_width_reference import capacity, hot, parachor
from gaps import sized

PATH = FIXTURES / "tower_width_reference.tsv"
INCH, FOOT, BARREL = 25.4, 0.3048, 0.158987294928  # mm, m, m3
CLOSE = 1e-3  # m
PRACTICE = figures("trays/design-practice")
EXAMPLE = figures("trays/ujile-example")
NET = EXAMPLE["net_area"] / EXAMPLE["cross_section"]
FLOOD = PRACTICE["largest_flood"] / 100
NEAR, FAR = PRACTICE["two_passes_to_20_ft"] * INCH, PRACTICE["two_passes_from_20_ft"] * INCH
ONE_PASS = PRACTICE["one_pass_from_10_ft"] * INCH


def solved():
    """Each tray of the tower of RC-33.5: kg/s of vapor with its steam and of all liquid, both densities, and the surface tension in mN/m."""
    w = Tower()
    w.solve()
    rows = []
    for k in range(1, 43):
        liquid, vapor, steam = w.l[k] * w.molar, w.v[k] * w.molar, w.steam[k] * WATER  # kg/h
        up = vapor.sum() + steam
        light = up / ((w.v[k].sum() + w.steam[k]) * 1000 * R * w.t[k] / w.p[k])
        heavy = hot(w.t[k], liquid.sum() / np.sum(liquid / (w.gravity * 999.019)))
        more = heavy / 1000 * w.l[k] / liquid.sum() - light / 1000 * w.v[k] / up  # mol/cm3
        rows.append((up / 3600, liquid.sum() / 3600, light, heavy, np.sum(parachor(w.molar) * more) ** 4))
    return np.array(rows).T


def read(day):
    """The same of FORL's own tower, as the day's first hour prints them, and the sizes that the header names."""
    text = gzip.open(day, "rt", encoding="utf-8") if day.suffix == ".gz" else open(day, encoding="utf-8")
    trays, sizes = {}, {}
    with text:
        for line in text:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# size":
                sizes[cells[1], cells[2]] = float(cells[3])
            elif cells[0] == "0" and cells[1].startswith("TOWER/tray."):
                trays.setdefault(int(cells[1].rsplit(".", 1)[1]), {})[cells[2]] = float(cells[3])
            elif cells[0].isdigit() and cells[0] != "0":
                break
    if sorted(trays) != list(range(1, len(trays) + 1)) or not trays:
        raise SystemExit("the day has no crude tower")
    of = lambda name: np.array([trays[k][name] for k in sorted(trays)])
    up = of("vapor_flow") + of("steam_flow")
    return (up, of("liquid_flow"), of("vapor_density"), of("liquid_density"), 1e3 * of("surface_tension")), sizes


def widths(rows, spacing, flood=FLOOD):
    """m, for each tray."""
    up, down, light, heavy, tension = rows
    speed = capacity(spacing, down / up * np.sqrt(light / heavy)) * (tension / 20) ** 0.2 * np.sqrt((heavy - light) / light)
    return np.sqrt(4 * up / light / (speed * flood * NET) / math.pi)


def by_law(rows, scale, near=NEAR):
    """The widest tray's width with trays as far apart as that width asks for."""
    narrow = widths(rows, near).max() * math.sqrt(scale)
    return narrow if near == FAR or narrow <= 20 * FOOT else widths(rows, FAR).max() * math.sqrt(scale)


def towers():
    """t/h of crude and m of width, of the three that judge, and t/h of the one in Nigeria."""
    radu = figures("crude-column/radu")
    dense = radu["crude"] / 24 / radu["crude_volume"]
    found = {name: figures(f"crude-tower/{name}") for name in ("rijeka", "pengerang", "whitegate", "nigeria")}
    barrels = lambda name: found[name]["crude"] * BARREL / 24 * dense
    three = {
        "rijeka": (found["rijeka"]["crude"], found["rijeka"]["diameter"]),
        "pengerang": (barrels("pengerang"), found["pengerang"]["diameter"]),
        "whitegate": (found["whitegate"]["crude"] / 24, found["whitegate"]["diameter"]),
    }
    return three, barrels("nigeria"), radu["crude"] / 24, found["rijeka"]


def results(day):
    three, nigeria, ours, rijeka = towers()
    rows = solved()
    load = {name: crude / (math.pi / 4 * width**2) for name, (crude, width) in three.items()}
    across = lambda crude, on: math.sqrt(4 * crude / on / math.pi)
    out = [("radu", f"tray.{i}", width) for i, width in enumerate(widths(rows, FAR), 1)]
    for name, (crude, _) in three.items():
        others = [math.log(value) for other, value in load.items() if other != name]
        out.append((name, "law", by_law(rows, crude / ours, ONE_PASS if name == "whitegate" else NEAR)))
        out.append((name, "copy", across(crude, math.exp(sum(others) / 2))))
    out.append(("nigeria", "law", by_law(rows, nigeria / ours)))
    # FORL's own tower takes as much crude as the one of RC-33.5 and has as many trays.
    diameter = across(ours, math.exp(sum(map(math.log, load.values())) / 3))
    apart = (NEAR if diameter <= 20 * FOOT else FAR) / 1000
    height = 42 * apart + rijeka["height"] - rijeka["trays"] * NEAR / 1000
    out += [("forl", "diameter", diameter), ("forl", "height", height), ("forl", "tray_distance", apart)]
    if day is None:
        return out, {}
    trays, sizes = read(day)
    out += [("leona", f"tray.{i}", width) for i, width in enumerate(widths(trays, FAR), 1)]
    named = {("TOWER", "diameter"): diameter, ("TOWER", "height"): height, ("TOWER/tray", "distance"): apart}
    if set(sizes) != set(named):
        raise SystemExit(f"the day's header names {sorted(sizes)}")
    return out, {key: abs(sizes[key] - value) for key, value in named.items()}


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--check", action="store_true")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--day", type=pathlib.Path)
    ask.add_argument("--table", type=pathlib.Path, default=PATH, help="another table to compare with")
    asked = ask.parse_args()
    if asked.check == asked.write or asked.write and asked.day is None:
        ask.error("--check, or --write with --day")
    found, header = results(asked.day)
    if asked.write:
        PATH.write_text("case\tquantity\tm\n" + "".join(f"{case}\t{quantity}\t{value:.7g}\n" for case, quantity, value in found), encoding="utf-8")
        return 0
    lines = [line.split("\t") for line in asked.table.read_text(encoding="utf-8").splitlines()[1:]]
    table = {(case, quantity): float(value) for case, quantity, value in lines}
    if not all(map(math.isfinite, table.values())):
        print("the table holds something that is no number")
        return 1
    left = {key for key in table if key not in {row[:2] for row in found}}
    if asked.day is not None and left or any(case != "leona" for case, _ in left):
        print(f"not calculated: {sorted(left)[:3]}")
        return 1
    gaps = {(case, quantity): sized(abs(value - table.get((case, quantity), math.inf))) for case, quantity, value in found}
    worst = max(gaps, key=gaps.get)
    print(f"{len(gaps)} widths, the largest gap {gaps[worst]:.1e} m at {'/'.join(worst)}; {len(left)} rows need the day")
    if header:
        print(f"{len(header)} sizes in the day's header, the largest gap {max(header.values()):.1e} m")
    return int(not (gaps[worst] < CLOSE and all(gap < CLOSE for gap in header.values())))


if __name__ == "__main__":
    sys.exit(main())
