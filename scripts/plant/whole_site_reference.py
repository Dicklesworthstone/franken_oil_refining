#!/usr/bin/env python3
"""Close a whole refinery's year as one network of lines (RC-33.29), without FORL.

    python3 scripts/plant/whole_site_reference.py [--check | --score]

tests/fixtures/plant/taranto_2005_lines.tsv holds the lines of Taranto's block diagram, and figures.tsv what the diagram prints on them. A line
carries at least nothing. A printed number holds within its rounding. Every box gives what it takes, except for a misfit that is paid for. The
smallest total misfit is sought, and then the least and the greatest flow that each line can have at that misfit. FORL does this in exact
fractions. Here HiGHS does it in floating point, by way of SciPy.

`--score` prints what the network says, `--check` compares with tests/fixtures/plant/whole_site_reference.tsv, and without either that table is
written.
"""
import csv
import re
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import linprog
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "whole_site_reference.tsv"
YEAR, PLAN = "refinery/taranto-2005", "refinery/taranto-plan"
READINGS = ["on_top", "inside"]
FOLLOWS = 0.5  # kt: a line whose least and greatest flow lie no further apart follows from the others
SLACK = 1e-7  # kt: how far above the smallest misfit the floating solver may go when it looks for a range


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def printed(text):
    """The number in kt and half of its last digit: 1295,4 is 1295.4 within 0.05, 527 is within 0.5, 71.120 (tonnes) is 71.12 within 0.0005."""
    decimals = re.fullmatch(r"\d+(?:[.,](\d+))?", text)[1]
    return float(text.replace(",", ".")), 0.5 * 10.0 ** -len(decimals or "")


FIGURES = {(f["case"], f["quantity"]): f["printed"] for f in table("figures.tsv")}


class Site:
    """The lines of one drawing under one reading of the recycle, with bounds from what is printed on them."""

    def __init__(self, case, reading):
        self.lines = [r for r in table("taranto_2005_lines.tsv") if r["recycle"] in ("both", reading)]
        inside = lambda name: name != "-" and "/" not in name
        self.boxes = sorted({r[end] for r in self.lines for end in ("from", "to") if inside(r[end])})
        n, m = len(self.lines), len(self.boxes)
        at = {box: i for i, box in enumerate(self.boxes)}
        # Variables: every line, then what appears in each box from nowhere, then what vanishes in it.
        self.balance = np.zeros((m, n + 2 * m))
        for j, line in enumerate(self.lines):
            if inside(line["from"]):
                self.balance[at[line["from"]], j] -= 1
            if inside(line["to"]):
                self.balance[at[line["to"]], j] += 1
        self.balance[:, n : n + m], self.balance[:, n + m :] = np.eye(m), -np.eye(m)
        self.misfit = np.r_[np.zeros(n), np.ones(2 * m)]
        self.bounds = [(0.0, None)] * (n + 2 * m)
        self.printed = {}
        for j, line in enumerate(self.lines):
            if line["figure"] != "-":
                value, half = printed(FIGURES[case, line["figure"]])
                self.bounds[j] = (max(value - half, 0.0), value + half)
                self.printed[j] = value, half

    def solve(self, cost, bounds=None, most=None):
        limit = {} if most is None else {"A_ub": self.misfit[None, :], "b_ub": [most]}
        found = linprog(cost, A_eq=self.balance, b_eq=np.zeros(len(self.boxes)), bounds=bounds or self.bounds, method="highs", **limit)
        if found.status == 3:
            return np.inf
        assert found.status == 0, found.message
        return found.fun

    def ranges(self, those, bounds=None, most=None):
        most = self.solve(self.misfit, bounds) if most is None else most
        for j in those:
            one = np.zeros(len(self.bounds))
            one[j] = 1.0
            yield j, self.solve(one, bounds, most + SLACK), -self.solve(-one, bounds, most + SLACK)

    def names(self):
        return [r["line"] for r in self.lines] + [f"from_nowhere.{b}" for b in self.boxes] + [f"vanishes.{b}" for b in self.boxes]


def rows():
    out = []
    for case in (YEAR, PLAN):
        for reading in READINGS:
            site = Site(case, reading)
            out.append((case.split("-")[1], reading, "least_misfit", site.solve(site.misfit), site.solve(site.misfit)))
    for case, reading in ((YEAR, "on_top"), (YEAR, "inside"), (PLAN, "on_top")):
        site = Site(case, reading)
        for j, least, most in site.ranges(range(len(site.bounds))):
            if j < len(site.lines) or most > 1e-4:
                out.append((case.split("-")[1], reading, site.names()[j], least, most))
    site = Site(YEAR, "on_top")
    for j in site.printed:
        bounds = list(site.bounds)
        bounds[j] = (0.0, None)
        for _, least, most in site.ranges([j], bounds):
            out.append(("without", "on_top", site.names()[j], least, most))
    return out


def score(found):
    of = {(case, reading, name): (least, most) for case, reading, name, least, most in found}
    for case in ("2005", "plan"):
        for reading in READINGS:
            print(f"{case} recycle {reading:7} least misfit {of[case, reading, 'least_misfit'][0]:9.2f} kt")
    site = Site(YEAR, "on_top")
    known = {site.names()[j]: v for j, v in site.printed.items()}
    for case, reading in (("2005", "on_top"), ("2005", "inside"), ("plan", "on_top")):
        print(f"\n{case}, recycle {reading}: misfits")
        for (c, r, name), (least, most) in of.items():
            if (c, r) == (case, reading) and "." in name:
                print(f"  {name:45} {least:8.2f} to {most:8.2f}")
    print("\nunprinted lines of 2005")
    for (c, r, name), (least, most) in of.items():
        if (c, r) == ("2005", "on_top") and "." not in name and name not in known and name != "least_misfit":
            print(f"  {name:45} {least:8.2f} to {most:8.2f}  {'follows' if most - least <= FOLLOWS else 'a range'}")
    print("\neach printed line left out in turn")
    kinds = {"within rounding": [], "a range that holds it": [], "contradicted": []}
    for (c, r, name), (least, most) in of.items():
        if c == "without":
            value, half = known[name]
            holds = least - half <= value <= most + half
            kind = "contradicted" if not holds else "within rounding" if most - least <= FOLLOWS + 2 * half else "a range that holds it"
            kinds[kind].append(f"{name} {value:g} ({least:.1f} to {most:.1f})")
    for kind, names in kinds.items():
        print(f"  {kind}: {len(names)}\n    " + "\n    ".join(names))


def main():
    found = rows()
    if "--score" in sys.argv[1:]:
        score(found)
        return 0
    if "--check" in sys.argv[1:]:
        kept = [line.split("\t") for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [tuple(k[:3]) for k in kept] == [f[:3] for f in found], "other rows than in the file"
        pairs = [(float(k[i]), f[i]) for k, f in zip(kept, found) for i in (3, 4)]
        worst = greatest(0.0 if a == b else abs(a - b) for a, b in pairs)
        print(f"{len(found)} ranges, largest difference {worst:.1e} kt")
        return int(worst > 1e-4)
    PATH.write_text("case\trecycle\tline\tleast\tmost\n" + "".join(f"{c}\t{r}\t{n}\t{a:.6f}\t{b:.6f}\n" for c, r, n, a, b in found), encoding="utf-8")
    print(f"wrote {len(found)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
