#!/usr/bin/env python3
"""Recompute the plant points that `figures.tsv` takes from the drawings of Daneshvar and Fatemi (2011).

    python3 -I scripts/plant/read_drawing.py --papers DIR

The paper prints its measured points only as marks in figures 1 to 3. The figures are line art, so a mark has exact
coordinates. For each point this script finds the mark and two ticks of its axis in the page, scales between them, and
compares the result with the table. A curve's start is its highest point on the axis. DIR is that of `check_figures.py`.
Exits 1 when a mark or tick is not where it was found, or a value differs. Needs pdftocairo.

The paper allows one check of this method: its table 3 prints how far each curve of figure 1 ends from the measured point, and
the drawing must show the same distances. The marks of figure 1 are squares. In figures 2 and 3 every second mark is a
triangle, which in the legends stands 0.7 to 1.2 points higher than evenly spaced rows would put it. So the value of a
triangle may be up to 0.05 lower than its middle says.
"""
import argparse
import csv
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

TABLE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/figures.tsv"
SOURCE = "daneshvar-2011"
CASE = "hydrotreater/bandar-abbas"
SULFUR = "1e-5 mol/cm3 as printed"
# Page, left end of the axis, and two ticks as (height on the page, value), in points from the top left.
AXES = {
    "1a": (5, 151.441, (462.238, 0), (356.641, 4)), "1b": (5, 328.559, (460.680, 345), (356.039, 370)),
    "2a": (5, 151.441, (633.602, 0), (539.762, 4)), "2b": (5, 328.199, (633.602, 0), (539.281, 4)),
    "3a": (6, 151.441, (267.719, 0), (162.961, 4)), "3b": (6, 328.559, (267.719, 0), (174.840, 4))}
# Quantity, figure, middle of the mark on the page. No mark: where the curves start.
POINTS = [
    ("sulfur_start", "1a", None), ("sulfur_end", "1a", (277.199, 447.779)), ("temperature_end", "1b", (454.320, 372.240)),
    ("sulfur_start_temperature_pair", "2a", None), ("sulfur_end_340_degC", "2a", (277.199, 624.420)), ("sulfur_end_334_degC", "2a", (277.201, 620.641)),
    ("sulfur_start_pressure_pair", "2b", None), ("sulfur_end_5.17_MPa", "2b", (451.559, 613.861)), ("sulfur_end_6.1_MPa", "2b", (451.561, 615.180)),
    ("sulfur_start_gas_pair", "3a", None), ("sulfur_end_gas_184", "3a", (277.199, 260.100)), ("sulfur_end_gas_156", "3a", (277.201, 256.740)),
    ("sulfur_start_flow_pair", "3b", None), ("sulfur_end_lhsv_2.34", "3b", (454.320, 259.979)), ("sulfur_end_lhsv_2.1", "3b", (454.318, 261.359))]
NUMBER = re.compile(r"-?\d+(?:\.\d+)?(?:e-?\d+)?")
NEAR = 0.02


def numbers(text):
    return [float(n) for n in NUMBER.findall(text or "")]


def paths(node, at=(1, 0, 0, 1, 0, 0)):
    """Every drawn path as its stroke width and its points on the page."""
    if node.tag.endswith("}defs"):
        return
    a, b, c, d, e, f = at
    if node.get("transform"):
        p, q, r, s, t, u = numbers(node.get("transform"))
        a, b, c, d, e, f = a * p + c * q, b * p + d * q, a * r + c * s, b * r + d * s, a * t + c * u + e, b * t + d * u + f
    if node.get("d"):
        n = numbers(node.get("d"))
        yield float(node.get("stroke-width") or 0), [(a * x + c * y + e, b * x + d * y + f) for x, y in zip(n[::2], n[1::2])]
    for child in node:
        yield from paths(child, (a, b, c, d, e, f))


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--papers", type=Path, required=True)
    paper = ask.parse_args().papers / SOURCE
    with open(TABLE, encoding="utf-8", newline="") as f:
        table = {r["quantity"]: r for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["case"] == CASE}
    drawn = {}
    for page in {axis[0] for axis in AXES.values()}:
        svg = subprocess.run(["pdftocairo", "-svg", "-f", str(page), "-l", str(page), str(paper), "-"], capture_output=True, check=True).stdout
        drawn[page] = list(paths(ET.fromstring(svg)))
    wrong = 0

    def scaled(figure, y):
        _, _, (low, low_value), (high, high_value) = AXES[figure]
        return low_value + (low - y) / (low - high) * (high_value - low_value)

    for quantity, figure, mark in POINTS:
        page, left, (low, _), (high, _) = AXES[figure]
        ticks = [p for _, p in drawn[page] if len(p) == 2 and abs(p[0][0] - left) < NEAR and abs(p[0][1] - p[1][1]) < NEAR and 0.5 < p[1][0] - p[0][0] < 3]
        found = all(any(abs(p[0][1] - y) < NEAR for p in ticks) for y in (low, high))
        if mark:
            middles = [((min(x) + max(x)) / 2, (min(y) + max(y)) / 2) for x, y in (zip(*p) for _, p in drawn[page] if len(p) in (4, 5))]
            found &= any(abs(x - mark[0]) < NEAR and abs(y - mark[1]) < NEAR for x, y in middles)
            y = mark[1]
        else:
            # The curves are the thick lines; nothing else that thick touches the axis.
            y = min((y for width, p in drawn[page] if width > 5 for x, y in p if abs(x - left) < NEAR and high - 12 < y < low), default=float("nan"))
        value = scaled(figure, y)
        printed = f"{value:.1f}" if figure == "1b" else f"{value:.3f}"
        row = table.get(quantity)
        good = found and row is not None and row["printed"] == printed and row["page"] == f"image {page}"
        wrong += not good
        print(f"{'ok ' if good else 'BAD'} {quantity}\t{printed}\t{'degC' if figure == '1b' else SULFUR}\timage {page}")
    for quantity, tenfold, most in (("sulfur", 10, 0.05), ("temperature", 1, 0.08)):
        _, figure, (x, y) = next(p for p in POINTS if p[0] == f"{quantity}_end")
        ends = [abs(scaled(figure, b) - scaled(figure, y)) * tenfold for width, p in drawn[5] if width > 5 for a, b in p if abs(a - x) < 0.7]
        for n in (1, 2, 3):
            row = table[f"{quantity}_off_kinetic_{n}"]
            seen = min(ends, key=lambda e: abs(e - float(row["printed"])), default=float("nan"))
            good = abs(seen - float(row["printed"])) < most
            wrong += not good
            print(f"{'ok ' if good else 'BAD'} table 3, {quantity}, kinetic {n}: printed {row['printed']}, drawn {seen:.2f}")
    print(f"{len(POINTS)} points and 6 distances, {wrong} failures")
    return bool(wrong)


sys.exit(main())
