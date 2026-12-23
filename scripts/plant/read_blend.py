#!/usr/bin/env python3
"""Read the daily crude blend and the measured gas oil sulfurs of a refinery from two drawings again (RC-33.24).

    python3 -I scripts/plant/read_blend.py --papers DIR [--write]

Stratiev and others (Resources 2024, 13, 86) print the blend of 76 days only as the bars of figure 1, and 24 measured sulfurs of the
hydrotreater's feed only as the marks of figure S4. Both are line art, so a bar and a mark have exact coordinates. This script scales them
between the grid lines and compares them with `crude_blend.tsv` and `gas_oil_sulfur.tsv`; `--write` writes the two. DIR is that of
`check_figures.py`. Exits 1 when something differs. Needs pdftocairo.

Three checks of the method, which use nothing but the paper. The largest share of each feed is printed in table 2. The crudes of each day must
add up to 100%; the imported residue comes on top. And the marks have no days, but their other coordinate is the sulfur that the authors
calculated from the blend. The same sum over tables 1 and 11 finds the day of each mark, without a look at the measured value.
"""
import argparse
import csv
import io
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PAPER, SUPPLEMENT = "stratiev-2024-crudes", "stratiev-2024-crudes-supplement"
BLEND_PAGE, SULFUR_PAGE = 4, 27
GREEN = "rgb(10.980225%"  # the marks
# Three samples a week, on the same weekdays. The authors' sum leaves the residue out on day 48. Later it takes a part of it.
DAYS = (1, 4, 6, 8, 11, 13, 15, 18, 20, 22, 25, 27, 29, 32, 34, 36, 43, 46, 48, 50, 53, 55, 57, 60)
LARGEST = (92.0, 38.2, 57.8, 43.6, 31.4, 17.1, 17.1, 12.5, 55.0, 49.5, 23.7, 26.6)  # table 2, in the order of the legend
NUMBER = re.compile(r"-?\d+(?:\.\d+)?(?:e-?\d+)?")


def numbers(text):
    return [float(n) for n in NUMBER.findall(text or "")]


def paths(node, at=(1, 0, 0, 1, 0, 0)):
    """Every painted path: its fill, its stroke, and the points of its parts on the page."""
    if node.tag.endswith("}defs"):
        return
    a, b, c, d, e, f = at
    if node.get("transform"):
        p, q, r, s, t, u = numbers(node.get("transform"))
        a, b, c, d, e, f = a * p + c * q, b * p + d * q, a * r + c * s, b * r + d * s, a * t + c * u + e, b * t + d * u + f
    if node.get("d"):
        for part in node.get("d").split("Z"):
            n = numbers(part)
            if len(n) >= 4:
                yield node.get("fill"), node.get("stroke"), [(a * x + c * y + e, b * x + d * y + f) for x, y in zip(n[::2], n[1::2])]
    for child in node:
        yield from paths(child, (a, b, c, d, e, f))


def drawn(pdf, page):
    svg = subprocess.run(["pdftocairo", "-svg", "-f", str(page), "-l", str(page), "-", "-"], input=pdf, capture_output=True, check=True).stdout
    return list(paths(ET.fromstring(svg)))


def box(points):
    xs, ys = zip(*points)
    return min(xs), max(xs), min(ys), max(ys)


def grid(page, across, least):
    """Where the grey lines of a chart stand: heights of the level ones, or places of the upright ones."""
    found = set()
    for fill, stroke, points in page:
        x0, x1, y0, y1 = box(points)
        if fill == "none" and (stroke or "").startswith(("rgb(85.49", "rgb(75.29")) and ((x1 - x0) if across else (y1 - y0)) > least:
            found.add(round(y0 if across else x0, 3))
    return sorted(found)


def blend(page, feeds):
    lines = grid(page, True, 300)
    assert len(lines) == 11, lines
    axis, step = lines[-1], (lines[-1] - lines[0]) / 100
    ends = [box(p) for fill, _, p in page if fill == "none" and abs(box(p)[2] - axis) < 0.01 and box(p)[1] - box(p)[0] > 300]
    left, right = ends[0][:2]
    bars, legend = {}, {}
    for fill, _, points in page:
        x0, x1, y0, y1 = box(points)
        if fill == "none" or len(points) < 4:
            continue
        if abs(y1 - axis) < 0.1 and x1 - x0 < 1:
            bars.setdefault(fill, []).append(((x0 + x1) / 2, (y1 - y0) / step))
        elif y0 > axis + 20 and abs(x1 - x0 - 5.1) < 0.2:
            legend[fill] = (round(y0), x0)
    order = sorted(legend, key=legend.get)
    assert len(order) == len(feeds) == 12, order
    days = [[0.0] * 12 for _ in range(76)]
    for k, fill in enumerate(order):
        for x, share in bars[fill]:
            day = int((x - left) / (right - left) * 76)
            assert days[day][k] == 0, (feeds[k], day + 1)
            days[day][k] = share
    return days


def marks(page):
    """Measured and calculated sulfur of each mark, in the order in which they were drawn."""
    level, upright = grid(page, True, 200), grid(page, False, 100)
    assert (len(level), len(upright)) == (11, 11), (level, upright)
    found = []
    for fill, _, points in page:
        if (fill or "").startswith(GREEN):
            x0, x1, y0, y1 = box(points)
            found.append((1 + 2 * ((x0 + x1) / 2 - upright[0]) / (upright[-1] - upright[0]), 1 + 2 * (level[-1] - (y0 + y1) / 2) / (level[-1] - level[0])))
    return found


def table(name):
    with open(HERE / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--papers", type=Path, required=True)
    ask.add_argument("--write", action="store_true")
    args = ask.parse_args()
    cuts = {(r["quantity"], r["cut"]): r for r in table("crude_blend_cuts.tsv")}
    feeds = list(next(iter(cuts.values())))[2:]
    with zipfile.ZipFile(args.papers / SUPPLEMENT) as archive:
        supplement = archive.read(next(n for n in archive.namelist() if n.endswith(".pdf")))
    days = blend(drawn((args.papers / PAPER).read_bytes(), BLEND_PAGE), feeds)
    points = marks(drawn(supplement, SULFUR_PAGE))
    wrong = []

    off = max(abs(max(d[k] for d in days) - most) for k, most in enumerate(LARGEST))
    sums = [sum(d[:11]) for d in days]
    if off > 0.07 or min(sums) < 99.7 or max(sums) > 100.3:
        wrong.append(f"the blend: largest shares off by {off:.3f}, sums {min(sums):.2f} to {max(sums):.2f}")

    def made(day, residue):
        """The authors' sum over tables 1 and 11."""
        weight = [s * float(cuts["yield", "360-540"][f]) for s, f in zip(days[day - 1], feeds)]
        weight[11] *= residue
        return sum(w * float(cuts["sulfur", "360-540"][f]) for w, f in zip(weight, feeds)) / sum(weight)

    gaps = [made(day, 0) - calculated for day, (_, calculated) in zip(DAYS[:19], points)]
    if len(points) != 24 or max(map(abs, gaps)) > 0.004:
        wrong.append(f"{len(points)} marks, gaps to their days {[round(g, 4) for g in gaps]}")
    between = [made(day, 0) < calculated < made(day, 1) for day, (_, calculated) in zip(DAYS[19:], points[19:])]

    texts = {
        "crude_blend.tsv": ["\t".join(["day", *feeds])] + ["\t".join([str(i), *(f"{s:.2f}" for s in d)]) for i, d in enumerate(days, 1)],
        "gas_oil_sulfur.tsv": ["day\tmeasured\tcalculated_by_the_authors"] + [f"{day}\t{m:.3f}\t{c:.3f}" for day, (m, c) in zip(DAYS, points)]}
    for name, lines in texts.items():
        if args.write:
            (HERE / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
            continue
        kept = (HERE / name).read_text(encoding="utf-8").splitlines()
        if len(kept) != len(lines) or kept[0] != lines[0]:
            wrong.append(f"{name}: another shape")
            continue
        for a, b in zip(kept[1:], lines[1:]):
            if any(abs(float(x) - float(y)) > 0.0011 + 0.01 * (name == "crude_blend.tsv") for x, y in zip(a.split("\t"), b.split("\t"))):
                wrong.append(f"{name}: {a} is drawn as {b}")
    for line in wrong:
        print(line)
    print(f"{sum(1 for d in days for s in d if s)} bars of 76 days, largest shares within {off:.3f} of table 2, crudes add up to {min(sums):.2f} to {max(sums):.2f}%; "
          f"{len(points)} marks, the first 19 within {max(map(abs, gaps)):.4f} wt% of their days, {sum(between)} of the last 5 between the sums without and with the residue; {len(wrong)} failures")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
