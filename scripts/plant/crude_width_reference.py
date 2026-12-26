#!/usr/bin/env python3
"""Do ten printed flooding figures give a crude tower's width? Writes tests/fixtures/plant/crude_width_reference.tsv.

    python3 scripts/plant/crude_width_reference.py [--check | --score]

A second calculation for `crates/forl-unitops/tests/plant_crude_width.rs`, without FORL: the tower is the one that
`crude_tower_reference.py` solves with SciPy, and the laws are typed in again from their prints. Those are Fair's flooding chart as an equation (Ujile and
Iminabo 2014, eqs. 10 to 12), the density of hot oil after Standing and Katz, and the surface tension after Macleod, Sugden,
Weinaug and Katz. The ten figures and the authors' own flows stand under `crude-column/radu-simulated` in figures.tsv.

A tray floods to the share (area it needs at flood) / (area it has), with one area for the whole tower. Each tray is foretold from an area
set on the other nine. The rival is the average flooding of those nine. `--check` compares with the file, `--score` prints the result.
"""
import sys

import numpy as np

from crude_tower_reference import FIXTURES, PUMPS, SIDES, WATER, R, Tower, figures
from gaps import greatest

PATH = FIXTURES / "crude_width_reference.tsv"
SPACINGS = (150, 225, 300, 450, 600, 900)  # mm, the chart's lines
SIMULATED = figures("crude-column/radu-simulated")
FLOODED = {int(k.split("_")[1]): 1 - v / 100 for k, v in SIMULATED.items() if k.endswith("_capacity_left")}


def capacity(spacing, flow):
    """m/s, at 20 mN/m."""
    if not 150 <= spacing <= 900 or np.any(flow < 0.01) or np.any(flow > 2.0):
        raise SystemExit("outside the chart")
    return 0.0105 + 8.127e-4 * spacing**0.755 * np.exp(-1.463 * flow**0.842)


def hot(kelvin, cold):
    """kg/m3 of oil at one atmosphere, from its density at 60 °F."""
    lb = 0.45359237 / 0.3048**3
    rho, warmer = cold / lb, 1.8 * kelvin - 520
    return lb * (rho - (0.0133 + 152.4 * rho**-2.45) * warmer + (8.1e-6 - 0.0622 * 10 ** (-0.764 * rho)) * warmer**2)


def parachor(m):
    return -4.6148734 + 2.558855 * m + 3.404065e-4 * m**2 + 3.767396e3 / m


def bases():
    """The largest vapor and liquid flows of the authors' chart, t/h, from what leaves above each tray."""
    g = figures("crude-column/radu")
    steam = {k: SIMULATED.get(f"{k}_steam", 0.0) for k in SIDES}
    top = SIMULATED["naphtha_flow"] + SIMULATED["light_ends_flow"] + g["steam"] + sum(steam.values())
    lower = top + SIMULATED["kerosene_flow"] - steam["kerosene"]
    gone = {k: top for k in range(6, 10)} | {k: lower for k in range(14, 20)}
    left = np.array([[SIMULATED[f"tray_{k}_vapor_share"], -SIMULATED[f"tray_{k - 1}_liquid_share"]] for k in gone])
    return np.linalg.lstsq(left, np.array(list(gone.values())), rcond=None)[0]


def trays():
    """For each of the ten: densities, surface tension, and kg/s of vapor, falling liquid and all liquid, in both towers."""
    w = Tower()
    w.solve()
    largest_vapor, largest_liquid = bases()
    drawn = {}
    for share, (tray, _) in zip(w.split[1:], list(SIDES.values()) + list(PUMPS.values())):
        drawn[tray] = drawn.get(tray, 0.0) + share
    rows = []
    for k in FLOODED:
        liquid, vapor, steam = w.l[k] * w.molar, w.v[k] * w.molar, w.steam[k] * WATER  # kg/h
        volume = (w.v[k].sum() + w.steam[k]) * 1000 * R * w.t[k] / w.p[k]  # m3/h
        rho_v = (vapor.sum() + steam) / volume
        rho_l = hot(w.t[k], liquid.sum() / np.sum(liquid / (w.gravity * 999.019)))
        # mol/cm3 of each cut in the liquid less that in the vapor. The steam's own part is left out.
        more = rho_l / 1000 * w.l[k] / liquid.sum() - rho_v / 1000 * w.v[k] / (vapor.sum() + steam)
        tension = np.sum(parachor(w.molar) * more) ** 4
        falls = liquid.sum() * (1 - drawn.get(k, 0.0)) / 3600
        ours = ((vapor.sum() + steam) / 3600, falls, liquid.sum() / 3600)
        up, down = SIMULATED[f"tray_{k}_vapor_share"] * largest_vapor / 3.6, SIMULATED[f"tray_{k}_liquid_share"] * largest_liquid / 3.6
        # What the authors draw from a tray is not printed. Ours is added.
        theirs = (up, down, down + liquid.sum() * drawn.get(k, 0.0) / 3600)
        rows.append((rho_v, rho_l, tension, ours, theirs))
    return rows


def judge(needed, flooded):
    """Root of the mean squared miss, and the rival's, in points of flooding; and the area from all ten, m2."""
    n = len(flooded)
    law, rival = [], []
    for i in range(n):
        rest = np.arange(n) != i
        law.append(needed[i] * (needed[rest] @ flooded[rest]) / (needed[rest] @ needed[rest]) - flooded[i])
        rival.append(flooded[rest].mean() - flooded[i])
    rms = lambda x: 100 * float(np.sqrt(np.mean(np.square(x))))
    return rms(law), rms(rival), float(needed @ needed / (needed @ flooded))


def results():
    rows, flooded = trays(), np.array(list(FLOODED.values()))
    rho_v, rho_l, tension = (np.array([r[i] for r in rows]) for i in range(3))
    out = [("tension", "-", k, s) for k, s in zip(FLOODED, tension)]
    example = figures("trays/ujile-example")
    net = example["net_area"] / example["cross_section"]
    for whose, column in (("ours", 3), ("authors", 4)):
        up, falls, whole = np.array([r[column] for r in rows]).T
        for which, liquid in (("falls", falls), ("whole", whole)):
            for passes in (1, 2):
                flow = liquid / up * np.sqrt(rho_v / rho_l) / passes
                # By the law, and as if it were 20 mN/m on every tray.
                for name, pull in (("law", tension), ("even", np.full(len(tension), 20.0))):
                    for spacing in SPACINGS:
                        speed = capacity(spacing, flow) * (pull / 20) ** 0.2 * np.sqrt((rho_l - rho_v) / rho_v)
                        miss, rival, area = judge(up / rho_v / speed, flooded)
                        case = f"{whose}_{which}_{passes}_{name}"
                        out.append((case, "miss", spacing, miss))
                        out.append((case, "width", spacing, np.sqrt(4 * area / net / np.pi)))
    return out + [("rival", "miss", 0, rival)]


def main():
    found = results()
    if "--score" in sys.argv[1:]:
        rival = found[-1][3]
        print(f"average of the other nine: misses by {rival:.2f} points of flooding; the law has to miss by less than {rival / 2:.2f} with both sets of flows")
        for whose in ("ours", "authors"):
            for name in ("law", "even"):
                part = [r for r in found if r[0].startswith(whose) and r[0].endswith(name)]
                miss, width = ([r[3] for r in part if r[1] == what] for what in ("miss", "width"))
                print(f"flows {whose:8} tension {name:5} misses {min(miss):.2f} to {max(miss):.2f}, widths {min(width):.1f} to {max(width):.1f} m")
        tension = [r[3] for r in found if r[0] == "tension"]
        return print(f"surface tension {min(tension):.1f} to {max(tension):.1f} mN/m")
    text = "case\tquantity\tat\tvalue\n" + "".join(f"{a}\t{b}\t{c}\t{d:.8g}\n" for a, b, c, d in found)
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text)
        return print(f"{PATH.name}: {len(found)} rows")
    old, new = ([line.split("\t") for line in t.splitlines()] for t in (PATH.read_text(), text))
    if [r[:3] for r in old] != [r[:3] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[3]) / float(b[3]) - 1) for a, b in zip(old[1:], new[1:]))
    print(f"{len(found)} rows, largest difference {worst:.1e} of the value")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
