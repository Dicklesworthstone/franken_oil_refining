#!/usr/bin/env python3
"""Foretell where eight residues leave their sulfur in a pilot coker, score it, and write tests/fixtures/plant/coker_residues_reference.tsv.

    python3 scripts/plant/coker_residues_reference.py [--check | --show]

A second calculation for `crates/forl-flowsheet/tests/coker_residues.rs` (RC-33.56). The candidate is a straight line in the feed's carbon residue through
the shares of sulfur that the University of Tulsa's lines of 2002 give for two residues. It is held against what the same project measured on its pilot coker
for eight (tests/fixtures/plant/coker_charts.tsv, read from the charts of its final report by read_coker_charts.py). Every other number comes from
figures.tsv, none from FORL's code. `--check` compares with the file, `--show` prints the table and writes nothing.
"""
import csv
import sys
from collections import defaultdict
from statistics import fmean, pstdev

from coker_runs_reference import FIXTURES, PRODUCTS, figures, shares, yields
from gaps import greatest

PATH = FIXTURES / "coker_residues_reference.tsv"
NEW = ("chevron", "citgo", "petrobras", "suncor")
KNOWN = {"marathon": "5", "equilon": "1"}
WITHOUT_CARBON_RESIDUE = ("cerro-negro", "heavy-canadian")
EIGHT = (*NEW, *KNOWN, *WITHOUT_CARBON_RESIDUE)
HYDROGEN, CARBON = 1.008, 12.011
YIELDS_END = 29.0  # wt% of carbon residue, the end of the yields' law (2002 report, page 116). Equilon has 29.4
ALL = figures()
number = lambda case, quantity: float(ALL[case][quantity])


def charts():
    """{(chapter, residue, quantity): marks}, as drawn and with the values that only a run's sum gives."""
    drawn, filled = defaultdict(list), defaultdict(list)
    with open(FIXTURES / "coker_charts.tsv", encoding="utf-8", newline="") as table:
        for row in csv.DictReader(table, delimiter="\t"):
            key = row["chapter"], row["residue"], row["quantity"]
            filled[key].append(float(row["percent"]))
            if row["how"] != "rest":
                drawn[key].append(float(row["percent"]))
    return drawn, filled


def matched():
    """Which feed of the 2002 report a residue is: the one with its density and its carbon residue."""
    found = {}
    for residue in (*NEW, *KNOWN):
        same = [f for f in "123456" if all(number(f"tulsa-fluid-{f}", q) == number(f"tulsa-final-{residue}", q) for q in ("gravity", "carbon_residue"))]
        (found[residue],) = same
    return found


def rms(misses):
    return fmean(m * m for m in misses) ** 0.5


def table():
    found = {}
    middle = [(number("tulsa-final", f"{name}_low") + number("tulsa-final", f"{name}_high")) / 2 for name in ("outlet", "pressure")]
    corners = [(number("tulsa-final", f"outlet_{a}"), number("tulsa-final", f"pressure_{b}")) for a in ("low", "high") for b in ("low", "high")]
    residue = {name: number(f"tulsa-final-{name}", "carbon_residue") for name in (*NEW, *KNOWN)}
    low, high = residue["marathon"], residue["equilon"]

    def line(name, at):
        five, one = (shares(fluid, *at) for fluid in ("5", "1"))
        part = (residue[name] - low) / (high - low)
        return {p: (1 - part) * five[p] + part * one[p] for p in PRODUCTS}

    known = {name: shares(fluid, *middle) for name, fluid in KNOWN.items()}
    law = {p: fmean(k[p] for k in known.values()) for p in PRODUCTS}
    foretold = {name: line(name, middle) for name in residue}
    near = {name: known["marathon" if residue[name] - low < high - residue[name] else "equilon"] for name in NEW}
    for p in PRODUCTS:
        found["law", p] = law[p]
        for name in residue:
            found[name, f"foretold_{p}"] = foretold[name][p]
            at = [line(name, corner)[p] for corner in corners]
            found[name, f"foretold_{p}_least"], found[name, f"foretold_{p}_most"] = min(at), max(at)

    fluid, patent = matched(), [(stream, plant) for stream in "156" for plant in ("amoco", "parc")]
    for way, marks in zip(("drawn", "filled"), charts()):
        mean = lambda chapter, name, quantity: fmean(marks[chapter, name, quantity])
        seen = {name: {"coke": mean("sulfur", name, "coke"), "liquid": mean("sulfur", name, "liquid"), "gas": mean("sulfur", name, "gas") + mean("sulfur", name, "water")} for name in EIGHT}
        out = {(name, p): seen[name][p] for name in EIGHT for p in PRODUCTS}
        miss = lambda forecast, names: rms([forecast[name][p] - seen[name][p] for name in names for p in PRODUCTS])
        out["miss", "candidate"] = miss(foretold, NEW)
        out["miss", "law"] = miss(dict.fromkeys(NEW, law), NEW)
        out["miss", "nearer"] = miss(near, NEW)
        six = (*NEW, *WITHOUT_CARBON_RESIDUE)
        out["miss", "law_on_six"] = miss(dict.fromkeys(six, law), six)
        out["miss", "own_lines"] = miss(known, KNOWN)
        out["miss", "average_left_out"] = rms([fmean(seen[o][p] for o in EIGHT if o != name) - seen[name][p] for name in EIGHT for p in PRODUCTS])
        for p in PRODUCTS:
            of = [seen[name][p] for name in EIGHT]
            out["average", p], out["scatter", p] = fmean(of), pstdev(of)
        for group in ("hydrogen", "methane", "olefins", "ethane", "propane", "c4", "c5", "c6_and_more", "hydrogen_sulfide"):
            per = {name: mean("gas", name, group) for name in (*EIGHT, "mrp")}
            out |= {(name, f"gas_{group}"): v for name, v in per.items()}
            out["average", f"gas_{group}"] = fmean(per[name] for name in EIGHT)
        found |= {(case, f"{quantity}_{way}"): v for (case, quantity), v in out.items()}

    marks = charts()[0]
    ratio, share = {}, {}
    for name in EIGHT:
        carbon, hydrogen, nitrogen = (fmean(marks["coke", name, e]) for e in ("carbon", "hydrogen", "nitrogen"))
        ratio[name] = hydrogen / HYDROGEN / (carbon / CARBON)
        if name in fluid and residue[name] <= YIELDS_END:
            made = yields(residue[name], *middle)["coke"]
            share[name] = made * nitrogen / number(f"tulsa-fluid-{fluid[name]}", "nitrogen")
            if "nitrogen_second_laboratory" in ALL[f"tulsa-fluid-{fluid[name]}"]:
                found[name, "nitrogen_share_second_laboratory"] = made * nitrogen / number(f"tulsa-fluid-{fluid[name]}", "nitrogen_second_laboratory")
    found |= {(name, "hydrogen_per_carbon"): v for name, v in ratio.items()} | {(name, "nitrogen_share"): v for name, v in share.items()}
    found["average", "hydrogen_per_carbon"], found["average", "nitrogen_share"] = fmean(ratio.values()), fmean(share.values())
    own = lambda stream, plant, element: number(f"us-5286371-{stream}-{plant}", f"coke_{element}")
    for quantity, value in {
        "hydrogen_per_carbon": lambda s, p: own(s, p, "hydrogen") / HYDROGEN / (own(s, p, "carbon") / CARBON),
        "nitrogen_share": lambda s, p: number(f"us-5286371-{s}-{p}", "coke") * own(s, p, "nitrogen") / number(f"us-5286371-{s}", "nitrogen"),
        "sulfur_share": lambda s, p: number(f"us-5286371-{s}-{p}", "coke") * own(s, p, "sulfur") / number(f"us-5286371-{s}", "sulfur"),
    }.items():
        each = {(f"patent-{s}-{p}", quantity): value(s, p) for s, p in patent}
        found |= each
        found["patent", quantity] = fmean(each.values())
    return "case\tquantity\tvalue\n" + "".join(f"{case}\t{quantity}\t{value:.6f}\n" for (case, quantity), value in found.items())


def main():
    text = table()
    if "--show" in sys.argv[1:]:
        print(text, end="")
    elif "--check" in sys.argv[1:]:
        rows = lambda t: {tuple(line.split("\t")[:2]): float(line.split("\t")[2]) for line in t.splitlines()[1:]}
        kept, found = rows(PATH.read_text(encoding="utf-8")), rows(text)
        apart = greatest(abs(kept[k] - found[k]) for k in kept) if kept.keys() == found.keys() else float("inf")
        print(f"{len(kept)} numbers, at most {apart:.1e} apart")
        sys.exit(int(not apart < 1e-6))
    else:
        PATH.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
