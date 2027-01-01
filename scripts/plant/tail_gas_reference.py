#!/usr/bin/env python3
"""Work out without FORL what the unit behind its refinery's sulfur plant does with the tail gas (RC-68).

    python3 scripts/plant/tail_gas_reference.py --write     write tail_gas_reference.tsv: a sulfur plant of the refinery's size with that unit
    python3 scripts/plant/tail_gas_reference.py [--check]   the same numbers again, compared with that table

`own_gas_reference.py` takes the same functions for every hour of a day.

What differs from FORL's way (`crates/forl-archetype/src/site/tail_gas.rs`):
- The bed's equilibrium is `sulfur_reference.py`'s, which climbs a hill where FORL solves for the potentials of the elements.
- The protons of the solvent are found alone, where FORL looks for the free amine and for the protons inside that. All balances of all stages of a column go
  to a root finder together, where FORL sweeps from stage to stage.
- Before that the two columns are solved without carbon dioxide, and its way through them is marched once.

What is the same: the records of heat, the amine's law with the constants that `amine_reference.py` fits, and boiling water by IAPWS SR1-86.
"""
import argparse
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq, root

sys.path.insert(0, str(Path(__file__).resolve().parent))
import amine_reference as amine
import sulfur_reference as claus
from gaps import greatest

PATH = claus.PLANT / "tail_gas_reference.tsv"
LAW = (2.9718, 2851.7, 1.2676, -0.0864, -0.715)  # of MDEA, as `amine_reference.py` prints them and FORL has them
BOUND, RATE = 0.0272, 2.26e-4  # bound acid of the Signalta plant's solvent, and how fast carbon dioxide goes in, m3/(mol s)
STAGES, TRAYS, DROP = 4, 3.0, 2.5e4  # of the absorber, the trays in each of them, and Pa between the ends of the regenerator
MOST = 1e-6  # share of the sulfur that the bed may leave as anything but hydrogen sulfide
AMONG = ["H2S", "SO2", "H2O", "H2", "CO", "CO2", "COS", "CS2", *claus.SULFUR]
MOLAR = amine.MOLAR["MDEA"]


def signalta():
    """The plant's test that the solvent, its steam and its temperatures come from."""
    with open(claus.PLANT / "figures.tsv", encoding="utf-8", newline="") as text:
        rows = csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE)
        said = {row["quantity"]: float(row["printed"].replace(",", "")) for row in rows if row["case"] == "amine-circuit/signalta-a" and row["printed"][:1].isdigit()}
    kelvin = lambda name: (said[name] + 459.67) / 1.8
    bottom = said["reboiler_pressure"] * 6894.757
    _, liquid, steam = amine.water(brentq(lambda t: float(amine.water(t)[0]) - bottom, 350, 420, xtol=1e-10))
    return {
        "w": said["amine"] / 100, "bottom": bottom, "heat": said["steam"] * 0.45359237 / (0.003785411784 * amine.DENSITY) * float(steam - liquid),
        "feed_k": kelvin("stripper_feed_temperature"), "condenser_k": kelvin("condenser_temperature"), "seconds": TRAYS * said["residence_trays_1_6"],
    }


# ---------------------------------------------------------------------------------------------------------------------------
# The solvent
# ---------------------------------------------------------------------------------------------------------------------------
def solvent(t, w, s, c):
    """Pa of hydrogen sulfide and of carbon dioxide over it, free amine in mol/m3, and the heat that both gave off, J/mol of amine."""
    total = w * amine.DENSITY / MOLAR / 1000
    first = LAW[0] + LAW[1] * (1 / t - 1 / 350) + LAW[2] * (s + c) + LAW[3] * (total - 3)
    ratio, slope = amine.acid_ratio(t)
    ks, kb = np.exp(first), np.exp(first + ratio + LAW[4])
    ns, nc, ions = s * total, c * total, BOUND * total
    low, high = np.zeros_like(ks * total), total * np.ones_like(ks)
    for _ in range(60):
        h = (low + high) / 2
        free = total - h
        short = ions + ns * ks * free / (h + ks * free) + nc * kb * free / (h + kb * free) > h
        low, high = np.where(short, h, low), np.where(short, high, h)
    free = total - h
    split = lambda n, k: (n * h / (h + k * free), n * k * free / (h + k * free))
    (acid_s, made_s), (acid_c, made_c) = split(ns, ks), split(nc, kb)
    over = lambda n, law: 1000 * n / (law[0] * np.exp(law[1] * (1 / t - 1 / 298.15)))
    heat = amine.R * ((made_s * LAW[1] + made_c * (LAW[1] + slope)) / total + s * amine.H2S[1] + c * amine.CO2[1])
    return over(acid_s, amine.H2S), over(acid_c, amine.CO2), 1000 * free, heat


def level(t, w, held):
    """J/kg of the loaded solvent, for a kilogram without its gases."""
    return amine.solution("MDEA", w, t) - w / MOLAR * held


def settle(equations, start, what):
    found = root(equations, start, method="hybr", options={"xtol": 1e-13, "maxfev": 40000})
    assert np.abs(found.fun).max() < 1e-9, (what, np.abs(found.fun).max(), found.message)
    return found.x


def absorber(of, kg_s, lean, lean_k, mol_s, sour, gas_k, pascal, capacity):
    """Mole fractions of both acids in the gas that leaves, loadings of the solvent that leaves, K of both. `sour`: both mole fractions before."""
    w, n, per_kg = of["w"], STAGES, of["w"] / MOLAR
    volume = kg_s * of["seconds"] / amine.DENSITY
    inert = 1 - sum(sour)
    carrier, comes = mol_s * inert, [y / inert for y in sour]
    enters = level(lean_k, w, solvent(np.array([lean_k]), w, *(np.array([x]) for x in lean))[3][0])
    amines = kg_s * per_kg

    def stages(t, s, c, ys, yc):
        ps, pc, free, held = solvent(t, w, s, c)
        ideal = pascal / (1 + ys + yc)
        henry = amine.CO2[0] * np.exp(amine.CO2[1] * (1 / t - 1 / 298.15))
        taken = RATE * free * volume * henry * (yc * ideal - pc)
        per = level(t, w, held)
        warmed = kg_s * (per - np.r_[enters, per[:-1]]) - mol_s * capacity * (np.r_[t[1:], gas_k] - t)
        return np.r_[
            np.log(ps / (ys * ideal)),
            (carrier * (np.r_[ys[1:], comes[0]] - ys) - amines * (s - np.r_[lean[0], s[:-1]])) / (carrier * comes[0]),
            warmed / (kg_s * 37000),
            (carrier * (np.r_[yc[1:], comes[1]] - yc) - taken) / (carrier * comes[1]),
            (amines * (c - np.r_[lean[1], c[:-1]]) - taken) / (carrier * comes[1]),
        ]

    # First without carbon dioxide, which is a thousandth of the gas at the most.
    none, down = np.full(n, 1e-30), np.linspace(0, 1, n)
    alone = lambda x: stages(100 * x[:n], np.exp(x[n : 2 * n]), none, np.exp(x[2 * n :]), none)[: 3 * n]
    for share in (0.95, 0.8, 0.6, 0.4):  # of the sulfide in the solvent, at the start. Warm and scarce solvent takes less.
        rich = min(0.6, lean[0] + share * carrier * comes[0] / amines)
        s = np.geomspace(min(1.2 * lean[0], 0.9 * rich), rich, n)
        y = np.clip(solvent(np.full(n, 317.0), w, s, none)[0] / pascal, None, 0.9 * comes[0])
        try:
            x = settle(alone, np.r_[np.full(n, 3.17), np.log(s), np.log(y)], "absorber without carbon dioxide")
            break
        except AssertionError:
            if share == 0.4:
                raise
    gone = 0.1 * comes[1]
    start = np.r_[x, np.log(comes[1] - gone * (1 - down)), np.log(lean[1] + (0.2 + 0.8 * down) * gone * carrier / amines)]
    whole = lambda x: stages(100 * x[:n], np.exp(x[n : 2 * n]), np.exp(x[4 * n :]), np.exp(x[2 * n : 3 * n]), np.exp(x[3 * n : 4 * n]))
    x = settle(whole, start, "absorber")
    t, s, ys, yc, c = 100 * x[:n], *(np.exp(x[i * n : (i + 1) * n]) for i in range(1, 5))
    all_ = 1 + ys[0] + yc[0]
    return (ys[0] / all_, yc[0] / all_), (s[-1], c[-1]), t[0], t[-1]


def regenerator(of, rich):
    """Loadings of the solvent that leaves, K of the reboiler and of the top."""
    w, n, per_kg = of["w"], 11, of["w"] / MOLAR
    pressure, water = np.linspace(of["bottom"], of["bottom"] - DROP, n), (1 - w) / amine.WATER
    feed = level(of["feed_k"], w, solvent(np.array([of["feed_k"]]), w, *(np.array([x]) for x in rich))[3][0])
    falls = float(amine.water(of["condenser_k"])[1])

    def stages(t, s, c, steam):
        reflux = np.r_[0, steam[:-1]]
        ps, pc, _, held = solvent(t, w / (1 + reflux * amine.WATER), s, c)
        boils, liquid, vapor = amine.water(t)
        of_water = boils * (water + reflux) / (water + reflux + per_kg)
        up_s, up_c = (steam * p / of_water / per_kg for p in (ps, pc))
        per = level(t, w, held)
        fall = np.r_[liquid[1:], falls] * amine.WATER
        return up_c / c, np.r_[
            (of_water + ps + pc) / pressure - 1,
            np.log((s[0] + up_s) / np.r_[s[1:], rich[0]]),
            (of["heat"] + np.r_[per[1:], feed] - per[0]) / (steam * (vapor * amine.WATER - fall)) - 1,
            np.log((c[0] + up_c) / np.r_[c[1:], rich[1]]),
        ]

    up = np.linspace(0, 1, n)
    none = np.full(n, 1e-30)
    alone = lambda x: stages(100 * x[:n], np.exp(x[n : 2 * n]), none, np.exp(x[2 * n :]))[1][: 3 * n]
    start = np.r_[np.linspace(3.92, 3.84, n), np.log(2e-3) + up * np.log(0.95 * rich[0] / 2e-3), np.log(0.1 / amine.WATER * (1.3 - 0.3 * up))]
    x = settle(alone, start, "regenerator without carbon dioxide")
    # So little carbon dioxide rises in proportion to what a stage holds: from the bottom up, each stage holds what falls out of the one above.
    rises = stages(100 * x[:n], np.exp(x[n : 2 * n]), none, np.exp(x[2 * n :]))[0]
    c = [1.0]
    for k in rises:
        c.append(c[0] + k * c[-1])
    c = np.array(c[:-1]) * rich[1] / c[-1]
    whole = lambda x: stages(100 * x[:n], np.exp(x[n : 2 * n]), np.exp(x[3 * n :]), np.exp(x[2 * n : 3 * n]))[1]
    x = settle(whole, np.r_[x, np.log(c)], "regenerator")
    return (math.exp(x[n]), math.exp(x[3 * n])), 100 * x[0], 100 * x[n - 1]


# ---------------------------------------------------------------------------------------------------------------------------
# The unit
# ---------------------------------------------------------------------------------------------------------------------------
def cleaned(hill, tail, tail_k, water_j, unit, of):
    """An hour's tail gas in, all in moles, K and J. `water_j`: the heat of a mole of water that leaves the quench. `unit`: K before the bed, behind the
    quench and of the lean solvent, Pa in the bed, the quench and the absorber, kg/s of solvent. Returns the numbers, the clean gas, and what goes back with
    its heat."""
    bed_k, cold_k, lean_k, in_bed, in_quench, in_absorber, kg_s = unit
    warm, drops = claus.condensed(tail, bed_k, in_bed)
    assert drops == 0, drops
    brings, comes = claus.heat(tail, tail_k), claus.heat(warm, bed_k)
    hot, gas = hill.flame(AMONG, warm, comes, in_bed, (bed_k, bed_k + 300))
    assert gas["SO2"] + claus.free_sulfur(gas) <= MOST * claus.count(gas)[1], gas
    dry = sum(gas.values()) - gas["H2O"]
    over = float(amine.water(cold_k)[0])
    cold = gas | {"H2O": dry * over / (in_quench - over)}
    water, whole = gas["H2O"] - cold["H2O"], sum(cold.values())
    capacity = (claus.heat(cold, cold_k + 10) - claus.heat(cold, cold_k)) / 10 / whole
    sour = cold["H2S"] / whole, cold["CO2"] / whole

    lean = (2e-3, 1e-12)
    for _ in range(60):
        left, rich, gas_k, rich_k = absorber(of, kg_s, lean, lean_k, whole / 3600, sour, cold_k, in_absorber, capacity)
        new, reboiler_k, top_k = regenerator(of, rich)
        moved, lean = abs(new[0] - lean[0]), new
        if moved < 1e-11:
            break
    else:
        raise AssertionError("the circuit does not settle")
    stays = whole * (1 - sum(sour)) / (1 - sum(left))
    clean = cold | {"H2S": stays * left[0], "CO2": stays * left[1]}
    back = {name: cold[name] - clean[name] for name in ("H2S", "CO2")}
    back_j = claus.heat(back, of["condenser_k"])
    warmed, boiled = comes - brings, of["heat"] * kg_s * 3600
    found = {
        ("reactor", "outlet_temperature"): hot, ("quench", "condensed_water"): water,
        ("absorber", "treated_gas.H2S"): left[0], ("absorber", "treated_gas.CO2"): left[1], ("absorber", "loading.H2S"): rich[0], ("absorber", "loading.CO2"): rich[1],
        ("absorber", "treated_gas_temperature"): gas_k, ("absorber", "rich_temperature"): rich_k,
        ("regenerator", "loading.H2S"): lean[0], ("regenerator", "loading.CO2"): lean[1], ("regenerator", "temperature"): reboiler_k,
        ("regenerator", "top_temperature"): top_k, ("regenerator", "heat"): boiled, ("heater.3", "heat"): warmed,
        ("", "heat_into_cooling_water"): brings + warmed + boiled - claus.heat(clean, gas_k) - back_j - water * water_j,
    }
    found |= {("", f"reduced_gas.{name}"): mol for name, mol in gas.items()} | {("", f"clean_gas.{name}"): mol for name, mol in clean.items()}
    return found, clean, back, back_j


def closed(acid, acid_j, air_j, beds_k, condenser_k, pascal, water_j, unit, of=None):
    """The sulfur plant with that unit behind it, whose gas goes back into the furnace: the numbers of both, the tail gas and the clean gas."""
    of, hill, back, back_j = of or signalta(), claus.Hill(), {}, 0.0
    for _ in range(30):
        fresh = {name: acid.get(name, 0.0) + back.get(name, 0.0) for name in claus.GASES}
        found, tail = claus.balanced(fresh, acid_j + back_j, air_j, beds_k, condenser_k, pascal, hill)
        behind, clean, new, new_j = cleaned(hill, tail, condenser_k, water_j, unit, of)
        moved = sum(abs(mol - back.get(name, 0.0)) for name, mol in new.items())
        if moved < 1e-9 * acid["H2S"]:
            return found, behind, tail, clean
        back, back_j = new, new_j
    raise AssertionError("the gas that goes back does not settle")


# ---------------------------------------------------------------------------------------------------------------------------
# The table
# ---------------------------------------------------------------------------------------------------------------------------
def work_out():
    """A plant of the refinery's size: what both of its regenerators drive out in the usual hour, to four digits, with every place as FORL's refinery has it."""
    acid, acid_k = {"H2S": 63610.0, "CO2": 17.0}, 304.0
    came = {("acid", name): mol for name, mol in acid.items()} | {("acid", "heat"): claus.heat(acid, acid_k)}
    came["air", "heat"] = claus.heat_of("O2", 300.0) + claus.INERT * claus.heat_of("N2", 300.0)
    beds_k, condenser_k, pascal = (507.15, 483.15), 428.15, (1.20e5, 1.17e5, 1.15e5, 1.12e5, 1.10e5, 1.07e5)
    came |= {(f"bed.{i}", "inlet_temperature"): t for i, t in enumerate(beds_k, 1)} | {("condenser", "temperature"): condenser_k}
    came |= {("train", f"pressure.{i}"): p for i, p in enumerate(pascal, 1)}
    unit = (507.15, 311.0, 316.0, 1.06e5, 1.04e5, 1.03e5, 2.5)
    came |= {("unit", name): v for name, v in zip(("bed_k", "cold_k", "lean_k", "bed_pa", "quench_pa", "absorber_pa", "solvent_kg_s"), unit)}
    came["water", "heat"] = -285_000.0  # J/mol, near the record's
    found, behind, tail, clean = closed(acid, came["acid", "heat"], came["air", "heat"], beds_k, condenser_k, pascal, came["water", "heat"], unit)
    found = {name: found[name] for name in (("furnace", "temperature"), ("train", "recovered"), ("train", "oxygen"))}
    least = 1e-9 * sum(tail.values())
    found |= {(place or "plant", quantity): v for (place, quantity), v in behind.items() if "_gas." not in quantity or place or v > least}
    left, liquid = claus.count(clean)[1], acid["H2S"] - claus.count(clean)[1]
    return came, found | {("plant", "recovered"): liquid / acid["H2S"], ("plant", "sulfur_left"): left}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    # The protons found alone are those that `amine_reference.py` finds with the free amine around them.
    states = np.array([[311.0, 330.0, 361.0, 387.0], [0.0015, 0.07, 0.3, 0.002], [1e-9, 6e-4, 0.01, 1e-6]])
    here, there = solvent(states[0], 0.362, *states[1:]), amine.equilibrium(("MDEA", LAW), states[0], 0.362, *states[1:], BOUND)
    apart = max(float(np.abs(a / b - 1).max()) for a, b in zip(here, there))
    assert apart < 1e-9, apart
    came, found = work_out()
    if asked.write:
        rows = [("came", *name, repr(float(v))) for name, v in came.items()] + [("found", *name, f"{float(v):.12g}") for name, v in found.items()]
        PATH.write_text("role\tplace\tquantity\tvalue\n" + "".join("\t".join(row) + "\n" for row in rows), encoding="utf-8")
        print(f"{len(came)} numbers came in and {len(found)} came out")
        return 0
    with open(asked.table, encoding="utf-8", newline="") as text:
        rows = list(csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE))
    kept = {role: {(r["place"], r["quantity"]): float(r["value"]) for r in rows if r["role"] == role} for role in ("came", "found")}
    same = kept["came"] == {name: float(v) for name, v in came.items()} and kept["found"].keys() == found.keys()
    worst = greatest(abs(v - kept["found"].get(name, math.inf)) / max(abs(v), 1e-12) for name, v in found.items())
    print(f"{len(found)} numbers, largest relative difference from the table: {worst:.1e}")
    return int(not same or worst > 1e-6)


if __name__ == "__main__":
    sys.exit(main())
