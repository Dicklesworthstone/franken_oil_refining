#!/usr/bin/env python3
"""Read the measured points of the University of Tulsa's coker charts and compare them with tests/fixtures/plant/coker_charts.tsv.

    python3 -I scripts/plant/read_coker_charts.py --papers DIR [--write]

The final report of the coking project (OSTI 889503) prints no table of three things that it measured on its pilot coker: where the feed's sulfur went
(pages 250 to 256), what the gas was made of (pages 267 to 275), and carbon, hydrogen and nitrogen in the coke (page 278). It shows them as charts of
calculated against measured values. The charts are line art, so a mark has exact coordinates. Only the measured one, the horizontal, is used.
DIR is that of `check_figures.py`. `--write` writes the table. Exits 1 when a value differs or a check fails. Needs mutool.

A chart's axis runs from its left gridline to its right one. A mark's middle is its value, and the last mark of a series stands in the legend. Every
series draws its runs in the same order, so the shares of a run must add up to 100. That is the first check. It also finds a mark that is not drawn
because its value lies beyond the axis or another mark covers it: if a run lacks one mark, its value is what is left to 100 (`rest`). If it lacks more,
they are left out. The second check is printed on the sulfur charts: which part of the points lies within 5 of the line.
"""
import argparse
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path

TABLE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/coker_charts.tsv"
SOURCE = "osti-889503"
DARK, GREEN, BLUE, LIGHT, PINK, YELLOW, CYAN = "0 0 .5", "0 .5 0", "0 0 1", ".2 .4 1", "1 0 1", "1 1 0", "0 1 1"
SULFUR = {250: ("chevron",), 251: ("citgo",), 252: ("equilon",), 253: ("marathon",), 254: ("petrobras", "suncor"), 255: ("cerro-negro",), 256: ("heavy-canadian",)}
GAS = dict(zip(range(267, 276), ("chevron", "citgo", "equilon", "marathon", "petrobras", "suncor", "cerro-negro", "heavy-canadian", "mrp")))
COKE = {278: ("chevron", "citgo", "equilon", "marathon", "petrobras", "suncor", "cerro-negro", "heavy-canadian")}
# The three charts of a gas page: each series with its colour, and where the axis ends.
GAS_CHARTS = (({"hydrogen": DARK, "methane": GREEN, "olefins": BLUE}, 60), ({"ethane": DARK, "propane": GREEN, "c5": LIGHT}, 15), ({"c4": DARK, "c6_and_more": GREEN, "hydrogen_sulfide": LIGHT}, 15))
SUNCOR_LAST_AXIS = 25


def shapes(paper, page):
    """Every drawn path of a page: fill or stroke, colour, and its strokes as lists of points from the lower left corner."""
    trace = subprocess.run(["mutool", "trace", str(paper), str(page)], capture_output=True, check=True).stdout
    found = []
    for e in ET.fromstring(trace).iter():
        if e.tag not in ("fill_path", "stroke_path"):
            continue
        a, b, c, d, right, down = (float(v) for v in e.get("transform").split())
        strokes = []
        for step in e:
            if step.tag == "closepath":
                continue
            x, y = (float(step.get(n)) for n in (("x3", "y3") if step.tag == "curveto" else ("x", "y")))
            if step.tag == "moveto":
                strokes.append([])
            strokes[-1].append((a * x + c * y + right, 792 - (b * x + d * y + down)))
        colour = " ".join(f"{round(float(v), 2):g}".removeprefix("0") or "0" for v in e.get("color").split())
        found.append((e.tag[:-5], colour, strokes))
    return found


def frames(found):
    """The charts' areas as left, right, bottom, top: gridlines that share both ends. The lowest is the axis."""
    lines = {}
    for kind, _, strokes in found:
        for s in strokes if kind == "stroke" else []:
            for (x1, y1), (x2, y2) in zip(s, s[1:]):
                if abs(y1 - y2) < 0.05 and abs(x1 - x2) > 60:
                    lines.setdefault((round(min(x1, x2), 1), round(max(x1, x2), 1)), set()).add(round(y1, 2))
    areas = []
    for ends, heights in lines.items():
        ys = sorted(heights)
        if len(ys) < 5:
            continue
        gaps = [b - a for a, b in zip(ys, ys[1:])]
        grid, part = sorted(gaps)[len(gaps) // 2], [ys[0]]
        for gap, y in zip(gaps, ys[1:]):
            if gap > 1.6 * grid:  # another chart begins above
                areas.append((*ends, part[0], part[-1]))
                part = []
            part.append(y)
        areas.append((*ends, part[0], part[-1]))
    return areas


def middle(points):
    xs, ys = zip(*points)
    return (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2


def marks(found, colour, cross):
    """The middles of a series' marks as drawn. A cross is four strokes from its middle, and two runs may share a place."""
    if not cross:
        return [middle(s) for kind, c, strokes in found if c == colour and kind == "fill" for s in strokes]
    groups = []
    for start in (s[0] for kind, c, strokes in found if c == colour and kind == "stroke" for s in strokes if len(s) == 2):
        if groups and max(abs(start[0] - groups[-1][0][0]), abs(start[1] - groups[-1][0][1])) < 0.05:
            groups[-1].append(start)
        else:
            groups.append([start])
    return [g[0] for g in groups for _ in range(max(1, round(len(g) / 4)))]


def series(found, frame, colour, end, cross=False):
    """A series' points as measured and calculated value, without the one in the legend."""
    left, right, bottom, top = frame
    width, height = right - left, top - bottom
    near = [p for p in marks(found, colour, cross) if left - 3 <= p[0] <= right + 0.35 * width and bottom - 0.2 * height <= p[1] <= top + 3]
    points = [(end * (x - left) / width, end * (y - bottom) / height) for x, y in near]
    # The neighbouring chart begins beyond the legend.
    while len(points) > 1 and points[-1][0] > 1.2 * end:
        points.pop()
    points = [p for p in points if p[0] < 1.2 * end]
    legend = points.pop()
    assert 0.7 * end < legend[0], ("a legend's mark", colour, legend)
    return points


def assign(points, ends, forced=None):
    """Which runs lack which of the short series' marks, at the least cost: a whole run costs what it misses 100 by, one with gaps costs 1.
    `forced` is a run and a pattern that it may not take."""
    count = max(map(len, points.values()))
    full, short = [q for q in points if len(points[q]) == count], [q for q in points if len(points[q]) < count]
    best = {tuple(0 for _ in short): (0.0, [])}
    for run in range(count):
        base, following = sum(points[q][run][0] for q in full), {}
        for at, (cost, chosen) in best.items():
            for here in product((True, False), repeat=len(short)):
                then = tuple(n + h for n, h in zip(at, here))
                if forced == (run, here) or any(not 0 <= len(points[q]) - n < count - run for n, q in zip(then, short)):
                    continue
                rest = 100 - base - sum(points[q][n][0] for q, n, h in zip(short, at, here) if h)
                more = cost + abs(rest)
                if not all(here):
                    # What is left should lie beyond an axis, or it would have been drawn.
                    more = cost + 1 + max(0.0, 0.98 * min(ends[q] for q, h in zip(short, here) if not h) - rest) / 10
                if then not in following or more < following[then][0]:
                    following[then] = (more, [*chosen, here])
        best = following
    return short, *best.get(tuple(len(points[q]) for q in short), (float("inf"), None))


def complete(points, ends):
    """The runs as {quantity: (value, how)}. `points` maps a quantity to its marks. A short series gets its gaps where the runs' sums ask for them.
    Where another assignment is as good, its marks are `unsure`: drawn, but of a run that cannot be told, and nothing is calculated as the rest."""
    short, least, chosen = assign(points, ends)
    runs, at = [], dict.fromkeys(short, 0)
    for run, here in enumerate(chosen):
        unsure = bool(short) and assign(points, ends, (run, here))[1] < least + 0.3
        found = {q: (points[q][run][0], "drawn") for q in points if q not in short}
        for q, h in zip(short, here):
            if h:
                found[q] = (points[q][at[q]][0], "unsure" if unsure else "drawn")
                at[q] += 1
        gaps = [q for q in points if q not in found]
        if len(gaps) == 1 and not unsure:
            found[gaps[0]] = (100 - sum(v for v, _ in found.values()), "rest")
        runs.append({q: found[q] for q in points if q in found})
    return runs


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--papers", type=Path, required=True)
    ask.add_argument("--write", action="store_true")
    told = ask.parse_args()
    paper = told.papers / SOURCE
    pages = [*SULFUR, *GAS, *COKE]
    with ThreadPoolExecutor(4) as pool:
        drawn = dict(zip(pages, pool.map(lambda page: shapes(paper, page), pages)))
    rows, wrong = [], 0

    def keep(page, residue, chapter, runs):
        whole = [sum(v for v, _ in run.values()) for run in runs if all(how == "drawn" for _, how in run.values())]
        gaps = [f"{q} {v:.1f}" for run in runs for q, (v, how) in run.items() if how == "rest"]
        rows.extend(f"{page}\t{residue}\t{chapter}\t{n}\t{q}\t{v:.2f}\t{how}" for n, run in enumerate(runs, 1) for q, (v, how) in run.items())
        return whole, gaps

    for page, residues in SULFUR.items():
        text = subprocess.run(["pdftotext", "-f", str(page), "-l", str(page), str(paper), "-"], capture_output=True, check=True).stdout.decode()
        printed = re.findall(r"(\d+)% of\s+sulfur in\s+(\w+)", text, re.I)
        areas = sorted(frames(drawn[page]), key=lambda f: -f[3])
        assert len(areas) == len(residues), page
        for i, (residue, area) in enumerate(zip(residues, areas)):
            colours = {"liquid": DARK, "coke": BLUE if residue == "cerro-negro" else PINK, "gas": YELLOW, "water": CYAN}
            points = {q: series(drawn[page], area, colour, 60, q == "water") for q, colour in colours.items()}
            runs = complete(points, dict.fromkeys(points, 60))
            whole, gaps = keep(page, residue, "sulfur", runs)
            whole = [w for w, run in zip(map(lambda r: sum(v for v, _ in r.values()), runs), runs) if len(run) == 4]
            off = max(abs(w - 100) for w in whole)
            differs = []
            for (said, name), (q, marked) in zip(printed[4 * i :], points.items()):
                assert name.lower().startswith(q[:3]), (page, name, q)
                # A point may lie on the limit: the drawing's own grid is a tenth of a percent.
                low, high = (sum(abs(x - y) <= 5 + grid for x, y in marked) for grid in (-0.1, 0.1))
                if not any(round(100 * n / len(runs)) == int(said) for n in range(low, high + 1)):
                    differs.append(f"{q} printed {said}%, read {low} of {len(runs)}")
            wrong += off > 2.1
            print(f"{'ok ' if off <= 2.1 else 'BAD'} page {page}, sulfur, {residue}: {len(runs)} runs, sums at most {off:.1f} from 100; not drawn: {gaps or 'none'}; "
                  f"parts within 5: {'; '.join(differs) or 'as printed'}")
    for page, residue in GAS.items():
        areas = sorted(frames(drawn[page]), key=lambda f: (f[2] < 500, f[0]))
        assert len(areas) == 3, page
        points, ends = {}, {}
        for (names, end), area in zip(GAS_CHARTS, areas):
            end = SUNCOR_LAST_AXIS if residue == "suncor" and "c4" in names else end
            for q, colour in names.items():
                points[q], ends[q] = series(drawn[page], area, colour, end), end
        runs = complete(points, ends)
        whole, gaps = keep(page, residue, "gas", runs)
        off = max((abs(w - 100) for w, run in ((sum(v for v, h in r.values()), r) for r in runs) if len(run) == 9), default=0.0)
        lacking = sum(len(run) < 9 for run in runs)
        wrong += off > 2.1
        print(f"{'ok ' if off <= 2.1 else 'BAD'} page {page}, gas, {residue}: {len(runs)} runs, sums at most {off:.1f} from 100; not drawn: {gaps or 'none'}; runs that lack more than one: {lacking}")
    for page, residues in COKE.items():
        areas = sorted(frames(drawn[page]), key=lambda f: (-round(f[3] / 20), f[0]))
        assert len(areas) == len(residues), page
        for residue, area in zip(residues, areas):
            points = {q: series(drawn[page], area, colour, 100) for q, colour in (("carbon", GREEN), ("hydrogen", PINK), ("nitrogen", DARK))}
            count = {len(p) for p in points.values()}
            wrong += len(count) != 1
            keep(page, residue, "coke", [{q: (p[n][0], "drawn") for q, p in points.items()} for n in range(min(count))])
            print(f"{'ok ' if len(count) == 1 else 'BAD'} page {page}, coke, {residue}: {min(count)} runs")
    text = "page\tresidue\tchapter\trun\tquantity\tpercent\thow\n" + "\n".join(rows) + "\n"
    if told.write:
        TABLE.write_text(text, encoding="utf-8")
    kept = TABLE.read_text(encoding="utf-8")
    wrong += kept != text
    print(f"{len(rows)} points, the table {'agrees' if kept == text else 'DIFFERS'}, {wrong} failures")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
