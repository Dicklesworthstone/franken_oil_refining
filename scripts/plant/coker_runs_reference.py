#!/usr/bin/env python3
"""Foretell two runs of a pilot coker and write tests/fixtures/plant/coker_runs_reference.tsv.

    python3 scripts/plant/coker_runs_reference.py [--check | --show]

A second calculation for `crates/forl-flowsheet/tests/coker_runs.rs` (RC-33.55). Two correlations of the University of Tulsa's coking project, 2002:
yields from carbon residue, furnace outlet and drum pressure (Table 30 with the factors of pages 113 and 114), and the shares of the feed's sulfur in coke,
liquid and gas (Table 32, for two feeds, averaged). Every number comes from tests/fixtures/plant/figures.tsv, none from FORL's code. Under Table 32
the report calls its letter S the feed's sulfur. It is the space velocity of the laboratory reactor, as docs/twin.md explains.

Ways of reading the patent: `gauge` takes its drum pressure as a gauge pressure, as the bead's rule says, `absolute` as counted from vacuum.
`--check` compares with the file, `--show` prints the table and writes nothing.
"""
import csv
import sys
from pathlib import Path
from gaps import greatest

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "coker_runs_reference.tsv"
PSI, ATMOSPHERE = 0.006894757293168, 0.101325  # MPa
PRODUCTS = ("coke", "liquid", "gas")


def figures():
    cases = {}
    with open(FIXTURES / "figures.tsv", encoding="utf-8", newline="") as table:
        for row in csv.DictReader(table, delimiter="\t"):
            if row["case"].startswith("coker/"):
                cases.setdefault(row["case"].removeprefix("coker/"), {})[row["quantity"]] = row["printed"]
    return cases


ALL = figures()
number = lambda case, quantity: float(ALL[case][quantity])


def yields(residue, fahrenheit, psig):
    """wt% of the feed. Coke and gas carry the report's factors for plants, and the liquid is the rest. Gasoline is its share of the liquid."""
    law = lambda product: sum(
        number("tulsa-yields", f"{product}_{name}") * value
        for name, value in (("residue", residue), ("outlet", fahrenheit), ("pressure", psig), ("velocity", number("tulsa-yields", "velocity")), ("constant", 1.0))
    )
    found = {product: number("tulsa-yields", f"{product}_factor") * law(product) for product in ("coke", "gas")}
    found["liquid"] = 100 - found["coke"] - found["gas"]
    return found | {"gasoline": number("tulsa-yields", "gasoline_factor") * law("gasoline") * found["liquid"] / law("liquid")}


def shares(fluid, fahrenheit, psig):
    """The sulfur of one of the report's feeds in 100 of what it brings. Outside the printed range the nearest end counts."""
    case = f"tulsa-sulfur-{fluid}"
    within = lambda value, name: min(max(value, number(case, f"{name}_from")), number(case, f"{name}_to"))
    at = {"outlet": within(fahrenheit, "outlet"), "pressure": within(psig, "pressure"), "velocity": number("tulsa-yields", "velocity"), "constant": 1.0}
    found = {product: sum(number(case, f"{product}_{name}") * value for name, value in at.items()) for product in PRODUCTS}
    return {product: 100 * share / sum(found.values()) for product, share in found.items()}


def runs():
    lines = []
    for residue in ("a", "b"):
        case = f"us-6673234-{residue}"
        fahrenheit, printed = 1.8 * number(case, "outlet") + 32, number(case, "drum_pressure")
        for way, megapascal in (("gauge", printed), ("absolute", printed - ATMOSPHERE)):
            psig = megapascal / PSI
            product = yields(number(case, "carbon_residue"), fahrenheit, psig)
            feeds = {fluid: shares(fluid, fahrenheit, psig) for fluid in ("5", "1")}
            likely = {p: (feeds["5"][p] + feeds["1"][p]) / 2 for p in PRODUCTS}
            found = {f"{p}_yield": product[p] for p in (*PRODUCTS, "gasoline")}
            for name, share in (("", likely), ("_fluid_5", feeds["5"]), ("_fluid_1", feeds["1"])):
                found |= {f"{p}_share{name}": share[p] for p in PRODUCTS}
                found |= {f"{p}_sulfur{name}": share[p] * number(case, "sulfur") / product[p] for p in PRODUCTS}
            lines += [f"{residue}\t{way}\t{quantity}\t{value:.6f}" for quantity, value in found.items()]
    return "run\tpressure\tquantity\tvalue\n" + "\n".join(lines) + "\n"


def main():
    text = runs()
    if "--show" in sys.argv[1:]:
        print(text, end="")
    elif "--check" in sys.argv[1:]:
        rows = lambda table: {tuple(line.split("\t")[:3]): float(line.split("\t")[3]) for line in table.splitlines()[1:]}
        kept, found = rows(PATH.read_text(encoding="utf-8")), rows(text)
        apart = greatest(abs(kept[k] - found[k]) for k in kept) if kept.keys() == found.keys() else float("inf")
        print(f"{len(kept)} numbers, at most {apart:.1e} apart")
        sys.exit(int(not apart < 1e-6))
    else:
        PATH.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
