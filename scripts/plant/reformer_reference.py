#!/usr/bin/env python3
"""Solve the catalytic reformers with SciPy and write tests/fixtures/plant/reformer_reference.tsv.

    python3 scripts/plant/reformer_reference.py [--check]
    python3 scripts/plant/reformer_reference.py --light | --naphtha | --spread
    python3 scripts/plant/reformer_reference.py --records thermo.inp

This is a second implementation of `crates/forl-unitops/src/reformer/train.rs` and of the heats in
`crates/forl-thermo-bridge/src/naphtha.rs`. It takes temperature as a differential equation and an implicit variable-step
method, where the Rust closes the heat balance at each of 200 fixed steps. Its heats are NASA's for every gas, where the Rust
takes FrankenSim's for hydrogen and C1 to C3. Plant figures and Krane's constants come from figures.tsv. `--check` compares
with the file. `--light` writes no file: it prints how much methane to pentane each unit made and how much the steps make with the
factors of the example refinery. `--naphtha` and `--spread` write none either. They show what a reformer does with a feed whose families are wrong by some
points, and with one whose carbon numbers are as wrong as RC-33.49's law tells them. `--records` copies NASA's nine-term records out of CEA's data file into naphtha_records.tsv, with the
enthalpies they give.
"""
import csv
import math
import re
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import least_squares
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
GAS_CONSTANT = 8.314462618
CALORIE = 4.184
ATMOSPHERE = 101.325
BASE_K, BASE_KPA = 766.0, 300 * 6.894757293 + ATMOSPHERE
RECORDS = {"H2": "H2", "P1": "CH4", "P2": "C2H6", "P3": "C3H8", "P4": "C4H10,n-butane", "P5": "C5H12,n-pentane", "P6": "C6H14,n-hexane", "P7": "C7H16,n-heptane",
           "P8": "C8H18,n-octane", "N6": "C6H12,cyclo-", "A6": "C6H6", "A7": "C7H8", "A8": "C8H10,ethylbenz"}
LUMPS = ["H2"] + [f"P{n}" for n in range(1, 11)] + [f"N{n}" for n in range(6, 11)] + [f"A{n}" for n in range(6, 11)]
AT = {lump: i for i, lump in enumerate(LUMPS)}
PRINTED = (1.0, 1.0, 1.0)


def heat(record, t):
    """Heat capacity and enthalpy, J/(mol K) and J/mol."""
    a, b = record[:7], record[7]
    powers = [t**-2, 1 / t, 1, t, t**2, t**3, t**4]
    integrals = [-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5]
    return GAS_CONSTANT * np.array([np.dot(a, powers), np.dot(a, integrals) + b])


def write_records(source):
    lines = Path(source).read_text(encoding="utf-8", errors="replace").splitlines()
    out = ["lump\tname\ta1\ta2\ta3\ta4\ta5\ta6\ta7\tb1\th_300\th_500\th_770\th_1000"]
    for lump, name in RECORDS.items():
        start = next(i for i, line in enumerate(lines) if line[:16].strip() == name)
        block = start + 2
        while float(lines[block][11:22]) != 1000:
            block += 3
        first, second = lines[block + 1], lines[block + 2]
        fields = [first[i : i + 16] for i in range(0, 80, 16)] + [second[0:16], second[16:32], second[48:64]]
        record = [float(f.replace("D", "e")) for f in fields]
        out.append("\t".join([lump, name, *(repr(v) for v in record), *(f"{heat(record, t)[1]:.6f}" for t in (300.0, 500.0, 770.0, 1000.0))]))
    (PLANT / "naphtha_records.tsv").write_text("\n".join(out) + "\n")


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


if "--records" in sys.argv[1:]:
    write_records(sys.argv[sys.argv.index("--records") + 1])
    sys.exit()

RECORD = {r["lump"]: [float(r[c]) for c in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")] for r in table("naphtha_records.tsv")}
FIGURES = {(r["case"], r["quantity"]): float(re.match(r"[-−]?[\d.]+(?:e\d+)?", r["printed"])[0].replace("−", "-")) for r in table("figures.tsv") if r["case"].startswith("reformer/")}


def atoms(lump):
    n = int(lump[1:])
    return {"H": (0, 2), "P": (n, 2 * n + 2), "N": (n, 2 * n), "A": (n, 2 * n - 6)}[lump[0]]


def molar_mass(lump):
    carbon, hydrogen = atoms(lump)
    return 12.011 * carbon + 1.008 * hydrogen


MASS = np.array([molar_mass(lump) for lump in LUMPS])
OIL = np.array([atoms(lump)[0] >= 6 for lump in LUMPS])


def heats(t):
    known = {lump: heat(record, t) for lump, record in RECORD.items()}
    for n in (9, 10):
        known[f"P{n}"] = known["P7"] + (n - 7) * (known["P8"] - known["P7"])
        known[f"A{n}"] = known["A7"] + (n - 7) * (known["A8"] - known["A7"])
    for n in range(7, 11):
        known[f"N{n}"] = known[f"A{n}"] + known["N6"] - known["A6"]
    return np.array([known[lump] for lump in LUMPS])


CLASS = {"PN": "cyclization", "NA": "dehydrogenation", "NP": "ring_opening", "AP": "aromatic_opening", "AN": "hydrogenation"}
BROKEN = {"P": "paraffin_cracking", "N": "naphthene_cracking", "A": "dealkylation"}
# Table 3 gives naphthenes and aromatics one exponent for losing a side chain, and names no other than these.
EXPONENT = {"cyclization": "pressure_cyclization", "paraffin_cracking": "pressure_paraffin_cracking", "naphthene_cracking": "pressure_dealkylation", "dealkylation": "pressure_dealkylation"}
GROUP = {"dehydrogenation": 0, "hydrogenation": 0, "cyclization": 1, "paraffin_cracking": 2, "naphthene_cracking": 2}


def network():
    steps = []
    for (case, name), rate in FIGURES.items():
        if case != "reformer/krane" or ">" not in name:
            continue
        source, targets = name.split(">")
        targets = targets.split("+")
        kind = BROKEN[source[0]] if len(targets) == 2 else CLASS[source[0] + targets[0][0]]
        change = np.zeros(len(LUMPS))
        change[AT[source]] -= 1
        for target in targets:
            change[AT[target]] += 1
        change[0] = (atoms(source)[1] - sum(atoms(t)[1] for t in targets)) / 2
        activation = FIGURES["reformer/krane", f"activation_{kind}"] * 1000 * CALORIE
        exponent = FIGURES["reformer/krane", EXPONENT[kind]] if kind in EXPONENT else 0.0
        steps.append((AT[source], change, rate, activation, exponent, GROUP.get(kind)))
    return steps


STEPS = network()


def krane(factors, kpa, oil):
    source = np.array([s[0] for s in STEPS])
    change = np.array([s[1] for s in STEPS])
    rate = np.array([s[2] * (kpa / BASE_KPA) ** s[4] * (1 if s[5] is None else factors[s[5]]) for s in STEPS])
    activation = np.array([s[3] for s in STEPS])
    return lambda t, flows: (rate * np.exp(-activation / GAS_CONSTANT * (1 / t - 1 / BASE_K)) * flows[source] / oil) @ change


def smith(kpa):
    def made(t, flows):
        rankine, total = 1.8 * t, flows.sum()
        k1, equilibrium_1 = math.exp(23.21 - 34750 / rankine), math.exp(46.15 - 46045 / rankine)
        k2, equilibrium_2 = math.exp(35.98 - 59600 / rankine), math.exp(8000 / rankine - 7.12)
        k3 = math.exp(42.97 - 62300 / rankine)
        atm = flows / total * kpa / ATMOSPHERE
        out = np.zeros(len(LUMPS))
        for n in range(6, 11):
            p, r, a = (AT[f"{k}{n}"] for k in "PNA")
            aromatize = k1 * (atm[r] - atm[a] * atm[0] ** 3 / equilibrium_1)
            open_ring = k2 * (atm[r] * atm[0] - atm[p] / equilibrium_2)
            crack = k3 * flows[p] / total, k3 * flows[r] / total
            out[p] += open_ring - crack[0]
            out[r] -= aromatize + open_ring + crack[1]
            out[a] += aromatize
            out[1:6] += n / 15 * sum(crack)
            out[0] += 3 * aromatize - open_ring - (n - 3) / 3 * crack[0] - n / 3 * crack[1]
        return out

    return made


def run(unit, factors):
    """factors None: Smith's law."""
    flows, beds = unit
    oil = flows[OIL] @ MASS[OIL]
    outlets = []
    for catalyst, inlet, kpa in beds:
        made = smith(kpa) if factors is None else krane(factors, kpa, oil)

        def per_kg(_, state):
            change = made(state[-1], state[:-1])
            q = heats(state[-1])
            return np.append(change, -(change @ q[:, 1]) / (state[:-1] @ q[:, 0]))

        solved = solve_ivp(per_kg, (0, catalyst), np.append(flows, inlet), method="LSODA", rtol=1e-10, atol=1e-9)
        if not solved.success:
            sys.exit(solved.message)
        flows = solved.y[:-1, -1]
        outlets.append(solved.y[-1, -1])
    return np.array(outlets), flows


def iranian(day):
    at = lambda q: FIGURES[f"reformer/arani-day-{day}", q]
    flows = np.zeros(len(LUMPS))
    for lump, q in {"H2": "h2", "P1": "c1", "P2": "c2", "P3": "c3", "P4": "c4", "P5": "c5"}.items():
        flows[AT[lump]] = at(f"feed_{q}")
    # The labels of the last four rows are one step off: they hold N6, N7, N8+ and A6. Other aromatics come from the mean of
    # all runs, shared like the naphthenes. No paper prints the split of C8+. It is taken as three parts C8 and two parts C9;
    # plant_reformer.rs tries others.
    naphthenes = [at(f"feed_row_printed_{row}") for row in ("N6-10", "A6", "A7")]
    benzene = at("feed_row_printed_A8+")
    rest = FIGURES["reformer/arani", "average_aromatics"] - benzene
    toluene = rest * naphthenes[1] / (naphthenes[1] + naphthenes[2])
    heavy = {"P": [at(f"feed_np{n}") + at(f"feed_ip{n}") for n in ("6", "7", "8+")], "N": naphthenes, "A": [benzene, toluene, rest - toluene]}
    for kind, (six, seven, more) in heavy.items():
        for n, flow in ((6, six), (7, seven), (8, 0.6 * more), (9, 0.4 * more)):
            flows[AT[f"{kind}{n}"]] = flow
    return flows, [(FIGURES["reformer/arani", f"catalyst_{i}"], at(f"inlet_{i}"), at(f"pressure_{i}")) for i in (1, 2, 3)]


def continuous():
    at = lambda q: FIGURES["reformer/pashikanti", q]
    flows = np.zeros(len(LUMPS))
    kg = at("feed_rate") * 10
    for kind in "pna":
        for n in range(6, 11):
            share = sum(at(f"feed_a8_{i}") for i in (1, 2, 3, 4)) if (kind, n) == ("a", 8) else FIGURES.get(("reformer/pashikanti", f"feed_{kind}{n}"), 0)
            lump = f"{kind.upper()}{n}"
            flows[AT[lump]] = kg * share / molar_mass(lump)
    flows[AT["P5"]] = kg * (at("feed_p5") + at("feed_n5")) / molar_mass("P5")
    hydrogen = at("hydrogen_to_oil") * flows.sum()
    recycle = lambda *parts: hydrogen * sum(at(f"recycle_{p}") for p in parts) / at("recycle_h2")
    flows += np.concatenate([[hydrogen, recycle("c1"), recycle("c2"), recycle("c3", "propylene"), recycle("ic4", "nc4"), recycle("ic5", "nc5")], np.zeros(15)])
    return flows, [(at(f"catalyst_{i}"), at(f"inlet_{i}") + 273.15, at(f"pressure_{i}")) for i in (1, 2, 3, 4)]


UNITS = {"arani-day-77": iranian(77), "arani-day-160": iranian(160), "arani-day-317": iranian(317), "pashikanti": continuous()}


def misses(name, factors):
    """What the model misses, each in the unit that counts as one: 5 K, 0.3 mol% of a gas, 2 wt% of the reformate."""
    unit = UNITS[name]
    outlets, flows = run(unit, factors)
    at = lambda q: FIGURES[f"reformer/{name}", q]
    every = lambda kind, first, last: sum(flows[AT[f"{kind}{n}"]] for n in range(first, last + 1))
    if name == "pashikanti":
        warm = [t - b[1] + at(f"drop_{i}") for i, (t, b) in enumerate(zip(outlets, unit[1]), 1)]
        share = flows * MASS / (at("reformate_rate") * 10)
        every = lambda kind, first, last: sum(share[AT[f"{kind}{n}"]] for n in range(first, last + 1))
        eight = sum(at(f"reformate_a8_{i}") for i in (1, 2, 3, 4))
        pairs = [(every("P", 6, 10), at("reformate_paraffins")), (every("N", 6, 10), at("reformate_naphthenes") - at("reformate_n5")), (every("A", 6, 6), at("reformate_a6")),
                 (every("A", 7, 7), at("reformate_a7")), (every("A", 8, 8), eight), (every("A", 9, 9), at("reformate_a9")), (every("A", 10, 10), at("reformate_a10"))]
        one = 2.0
    else:
        warm = [t - at(f"outlet_{i}") for i, t in enumerate(outlets, 1)]
        scale = 100 / flows.sum()
        light = [(flows[i], at(f"out_{q}")) for i, q in enumerate(("h2", "c1", "c2", "c3", "c4", "c5"))]
        heavy = [(every("P", 6, 6), at("out_np6") + at("out_ip6")), (every("P", 7, 7), at("out_np7") + at("out_ip7")), (every("P", 8, 10), at("out_np8+") + at("out_ip8+")),
                 (every("N", 6, 10), at("out_n")), (every("A", 6, 6), at("out_a6")), (every("A", 7, 10), at("out_a7") + at("out_a8+"))]
        pairs = [(scale * got, printed) for got, printed in light + heavy]
        one = 0.3
    return np.array([w / 5 for w in warm] + [(got - printed) / one for got, printed in pairs])


def light(name, factors):
    """Net make of methane to pentane, kmol/h: calculated and measured."""
    flows, _ = unit = UNITS[name]
    at = lambda q: FIGURES[f"reformer/{name}", q]
    five = slice(1, 6)
    made = (run(unit, factors)[1] - flows)[five]
    if name == "pashikanti":
        parts = (("c1",), ("c2",), ("c3", "propylene"), ("ic4", "nc4", "butylene"), ("ic5", "nc5"))
        olefin = lambda q: FIGURES.get((f"reformer/{name}", q), 0.0) if q.endswith("ylene") else at(q)  # not every analysis has a row for them
        # What leaves as gas, vapor and LPG, and the pentanes left in the reformate, less the pentanes of the feed. The recycle gas goes round.
        there = np.zeros(5)
        for stream in ("rich_gas", "vapor", "lpg"):
            mol = np.array([at(f"{stream}_h2")] + [sum(olefin(f"{stream}_{p}") for p in names) for names in parts])
            there += at(f"{stream}_rate") * 1000 / (mol @ MASS[:6]) * mol[1:]
        kept = at("reformate_rate") * 10 * at("reformate_paraffin_row_printed_C6")  # the rows seem to stand one too low: this one would be C5
        there[4] += (kept - at("feed_rate") * 10 * (at("feed_p5") + at("feed_n5"))) / MASS[5]
        return made, there
    # The outlet is printed in mol% and not how much it is. Here it holds the feed's carbon, with C8+ at 8.4 atoms and all naphthenes at 7.5.
    heavy = 6 * (at("out_np6") + at("out_ip6") + at("out_a6")) + 7 * (at("out_np7") + at("out_ip7") + at("out_a7"))
    heavy += 8.4 * (at("out_np8+") + at("out_ip8+") + at("out_a8+")) + 7.5 * at("out_n")
    share = np.array([at(f"out_c{n}") for n in range(1, 6)])
    carbon = flows @ np.array([atoms(lump)[0] for lump in LUMPS])
    return made, share * carbon / (share @ np.arange(1, 6) + heavy) - flows[five]


def main():
    if "--light" in sys.argv[1:]:
        print("net make in kmol/h, calculated / measured = ratio, factors 3.10, 1.11 and 1.47")
        print(f"{'':<15}" + "".join(f"{gas:<25}" for gas in ("methane", "ethane", "propane", "butanes", "pentanes")))
        for name in UNITS:
            print(f"{name:<15}" + "".join(f"{f'{a:.1f} / {b:.1f} = {a / b:.2f}':<25}" for a, b in zip(*light(name, (3.10, 1.11, 1.47)))).rstrip())
        sys.exit()

    if "--naphtha" in sys.argv[1:]:
        print("the Asia-Pacific unit's feed with a part of its naphthenes printed as paraffins, by weight of its C6 and heavier; factors 3.10, 1.11 and 1.47")
        flows, beds = UNITS["pashikanti"]
        grams, oil = flows * MASS, flows[OIL] @ MASS[OIL]
        family = {kind: np.array([lump.startswith(kind) for lump in LUMPS]) & OIL for kind in "PN"}
        for points in (0, 6, 11, 16):
            fed = flows.copy()
            for kind, sign in (("P", 1), ("N", -1)):
                fed[family[kind]] *= 1 + sign * points / 100 * oil / grams[family[kind]].sum()
            outlets, out = run((fed, beds), (3.10, 1.11, 1.47))
            drop = sum(inlet - k for (_, inlet, _), k in zip(beds, outlets))
            print(f"{points:3d} points: the four drops add up to {drop:.1f} K, hydrogen made {(out[0] - fed[0]) * MASS[0] / oil * 100:.2f} kg per 100 kg")
        at = lambda q: FIGURES["reformer/pashikanti", q]
        print(f"measured: the four drops add up to {sum(at(f'drop_{i}') for i in (1, 2, 3, 4)):.1f} K")
        sys.exit()

    if "--spread" in sys.argv[1:]:
        print("the Asia-Pacific unit's feed, and the same with the carbon numbers that carbon_numbers_reference.tsv gets wrong at the naphtha csir; factors 3.10, 1.11 and 1.47")
        flows, beds = UNITS["pashikanti"]
        grams, oil = flows * MASS, flows[OIL] @ MASS[OIL]
        wrong = {}
        for row in table("carbon_numbers_reference.tsv"):
            if row["naphtha"] == "csir":
                key = row["family"], min(int(row["carbon"]), 9)
                wrong[key] = wrong.get(key, 0.0) + float(row["wt"])
        letter = {"normal_paraffins": "P", "isoparaffins": "P", "naphthenes": "N", "aromatics": "A"}
        for row in table("figures.tsv"):
            if row["case"] == "naphtha/csir" and "_c" in row["quantity"]:
                family, carbon = row["quantity"].rstrip("+").rsplit("_c", 1)
                wrong[letter[family], int(carbon)] -= float(row["printed"])
        fed = grams.copy()
        for (family, carbon), points in wrong.items():
            at = [i for i, lump in enumerate(LUMPS) if lump == f"{family}{carbon}" or carbon == 9 and lump == f"{family}10"]
            if at and carbon >= 6:
                fed[at] += points / 100 * oil * grams[at] / grams[at].sum()
        fed = np.maximum(fed, 0) / MASS  # its paraffins with seven carbon atoms would come out a little below zero
        aromatic = np.array([lump[0] == "A" for lump in LUMPS])
        for label, feed in (("as printed", flows), ("with those errors", fed)):
            outlets, out = run((feed, beds), (3.10, 1.11, 1.47))
            drop = sum(inlet - k for (_, inlet, _), k in zip(beds, outlets))
            moved = abs((feed - flows) * MASS).sum() / 2 / oil * 100
            print(f"{label:<18}{moved:5.1f} in 100 moved: the four drops add up to {drop:.1f} K, hydrogen made {(out[0] - feed[0]) * MASS[0] / oil * 100:.2f} and aromatics {(out * MASS)[aromatic].sum() / oil * 100:.1f} kg per 100 kg")
        sys.exit()

    rows = []
    for name, unit in UNITS.items():
        for law, factors in (("smith", None), ("krane", PRINTED), ("krane-2-1.2-1.7", (2.0, 1.2, 1.7))):
            outlets, flows = run(unit, factors)
            rows += [(name, law, f"outlet_{i}", t) for i, t in enumerate(outlets, 1)] + [(name, law, lump, f) for lump, f in zip(LUMPS, flows)]
    for name in ("arani-day-77", "pashikanti"):
        found = least_squares(lambda logs: misses(name, np.exp(logs)), np.zeros(3), xtol=1e-12, ftol=1e-12)
        rows += [(name, "set", q, v) for q, v in zip(("dehydrogenation", "cyclization", "cracking"), np.exp(found.x))]

    path = PLANT / "reformer_reference.tsv"
    if "--check" in sys.argv[1:]:
        kept = table(path.name)
        if [r[:3] for r in rows] != [(k["unit"], k["law"], k["quantity"]) for k in kept]:
            sys.exit("other rows than in the file")
        worst = greatest(abs(r[3] - float(k["value"])) / max(1.0, abs(r[3])) for r, k in zip(rows, kept))
        print(f"{len(rows)} rows, largest difference {worst:.1e} of the value")
        sys.exit(1 if worst > 1e-5 else 0)
    path.write_text("unit\tlaw\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{c}\t{v:.6f}\n" for a, b, c, v in rows))
    print(f"wrote {len(rows)} rows")


if __name__ == "__main__":
    main()
