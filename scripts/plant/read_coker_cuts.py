#!/usr/bin/env python3
"""Read weight and density of the five cuts of Chevron's coker liquids and compare them with tests/fixtures/plant/coker_cuts.tsv.

    python3 scripts/plant/read_coker_cuts.py --papers DIR [--write]

The final report of the University of Tulsa's coking project (OSTI 889503) draws both for its pilot coker at 15 psig: the weights on page 121 (the upper
chart, points over the bottom temperature) and the densities on page 143 (Figure 97, bars in perspective). Both are line art with exact coordinates.
DIR is that of `check_figures.py`. `--write` writes the table. Exits 1 when a value differs or a check fails. Needs mutool, NumPy and SciPy.

The bars need the drawing's camera. Its eleven numbers are fitted to points of the walls and of the floor whose place in the chart is known: the ends of
the ten gridlines from 0 to 90 °API and the ticks of the floor. Then every bar's front gives its height, and its foot must stand on the floor. The first of
the seven runs of the legend has no bars.
"""
import argparse
import sys
from pathlib import Path
from statistics import fmean

import numpy as np
from scipy.optimize import least_squares

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from read_coker_charts import SOURCE, frames, middle, shapes

TABLE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/coker_cuts.tsv"
CUTS = ("ibp-113", "113-400", "400-430", "430-650", "650+")  # degF
POINTS = dict(zip(CUTS, ("0 0 .5", "1 0 1", ".6 .2 0", "0 0 1", ".2 .8 .8")))
FRONTS = dict(zip(CUTS, (".6 .6 1", ".6 .2 .4", "1 1 .8", ".8 1 1", ".4 0 .4")))
RUNS = ("2", "2a", "13", "1", "4", "5", "14")  # as the legend lists them
NEAR = 0.7  # points of the drawing. Its own grid is 0.8 wide and 0.6 high


def camera(numbers, places):
    """Places (n, 3) to the drawing (n, 2)."""
    m = np.append(numbers, 1.0).reshape(3, 4)
    seen = np.c_[places, np.ones(len(places))] @ m.T
    return seen[:, :2] / seen[:, 2:]


def fit(places, drawn):
    """The camera by the linear equations of its eleven numbers, then by the distances themselves. Heights count in tens of °API."""
    rows, right = [], []
    for (x, y, z), (u, v) in zip(places, drawn):
        rows += [[x, y, z, 1, 0, 0, 0, 0, -u * x, -u * y, -u * z], [0, 0, 0, 0, x, y, z, 1, -v * x, -v * y, -v * z]]
        right += [u, v]
    start = np.linalg.lstsq(np.array(rows), np.array(right), rcond=None)[0]
    return least_squares(lambda n: (camera(n, places) - drawn).ravel(), start, x_scale=np.maximum(abs(start), 1e-6)).x


def densities(found):
    """°API of each cut in each run, how far the known points lie from the fitted camera, and how far the bars' feet lie from the floor."""
    lines = [s for kind, _, strokes in found if kind == "stroke" for s in strokes if len(s) == 2]
    walls = [s for s in lines if s[0][0] < 212 and 256 < s[1][0] < 260]
    backs = [s for s in lines if 256 < s[0][0] < 260 and s[1][0] > 398]
    ticks = sorted(s[0] for s in lines if abs(s[0][0] - s[1][0]) < 0.05 and 1 < s[0][1] - s[1][1] < 3)
    depth = sorted(s[0] for s in lines if abs(s[0][1] - s[1][1]) < 0.05 and 2 < s[1][0] - s[0][0] < 3 and s[0][0] > 365)
    assert (len(walls), len(backs), len(ticks), len(depth)) == (10, 10, 8, 6), (len(walls), len(backs), len(ticks), len(depth))
    known = [((x, 0, 0), p) for x, p in enumerate(ticks)] + [((7, y, 0), p) for y, p in enumerate(depth)]
    for z, (wall, back) in enumerate(zip(sorted(walls, key=lambda s: s[0][1]), sorted(backs, key=lambda s: s[0][1]))):
        known += [((0, 0, z), wall[0]), ((0, 5, z), wall[1]), ((7, 5, z), back[1])]
    places, drawn = (np.array(v, float) for v in zip(*known))
    numbers = fit(places, drawn)
    off = np.abs(camera(numbers, places) - drawn).max()

    bars = {}
    for cut, colour in FRONTS.items():
        fronts = sorted((s for kind, c, strokes in found if kind == "fill" and c == colour for s in strokes), key=lambda s: s[0][0])
        # Foot left, top left, top right, foot right, and the first again.
        bars[cut] = [np.array(s[:4]) for s in fronts if len(s) == 5]
        assert len(bars[cut]) == 6, (cut, len(bars[cut]))

    def corners(run, row, side, front, height):
        return np.array([(run + side, row + front, 0), (run + side, row + front, height), (run + 1 - side, row + front, height), (run + 1 - side, row + front, 0)], float)

    def miss(values):
        side, front, heights = values[0], values[1], iter(values[2:])
        return np.concatenate([(camera(numbers, corners(n + 1, row, side, front, next(heights))) - seen).ravel()
                               for row, cut in enumerate(reversed(CUTS)) for n, seen in enumerate(bars[cut])])

    best = least_squares(miss, np.array([0.3, 0.3] + [3.0] * 30))
    apart = np.abs(best.fun).max()
    heights = iter(10 * best.x[2:])
    return {(cut, RUNS[n + 1]): next(heights) for cut in reversed(CUTS) for n in range(6)}, off, apart, best.x[:2]


def weights(found):
    """Wt% of the feed in each cut, with the bottom temperature, from the upper chart: 0 to 40 % over 890 to 960 °F."""
    left, right, bottom, top = max(frames(found), key=lambda f: f[3])
    read = {}
    for cut, colour in POINTS.items():
        for kind, c, strokes in found:
            if kind != "fill" or c != colour:
                continue
            for x, y in (middle(s) for s in strokes):
                fahrenheit = 890 + 70 * (x - left) / (right - left)
                if left <= x <= right and bottom <= y <= top and fahrenheit < 940:
                    read.setdefault(cut, []).append((fahrenheit, 40 * (y - bottom) / (top - bottom)))
    return read


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--papers", type=Path, required=True)
    ask.add_argument("--write", action="store_true")
    told = ask.parse_args()
    read, off, apart, sides = densities(shapes(told.papers / SOURCE, 143))
    wrong = off > NEAR or apart > NEAR
    print(f"{'BAD' if wrong else 'ok '} page 143: walls and floor at most {off:.2f} points off the camera, the bars' corners {apart:.2f}; a bar leaves {sides[0]:.2f} and {sides[1]:.2f} of its field free")
    rows = [f"143\t{cut}\tgravity\t{run}\t{value:.1f}" for (cut, run), value in read.items()]
    for cut, points in weights(shapes(told.papers / SOURCE, 121)).items():
        at = [round(f) for f, _ in points]
        good = all(min(abs(f - 900), abs(f - 930)) < 1 for f, _ in points)
        wrong |= not good
        print(f"{'ok ' if good else 'BAD'} page 121, {cut}: {at.count(900)} runs at 900 F, {at.count(930)} at 930 F")
        rows += [f"121\t{cut}\tweight\t{f}\t{value:.2f}" for f, (_, value) in zip(at, points)]
    text = "page\tcut\tquantity\trun\tvalue\n" + "".join(row + "\n" for row in rows)
    if told.write:
        TABLE.write_text(text, encoding="utf-8")
    elif not TABLE.exists():
        print(text)
    elif text != TABLE.read_text(encoding="utf-8"):
        print("BAD the table differs from the charts")
        wrong = True
    print(f"{len(rows)} values, {'something is wrong' if wrong else 'all as in the charts'}")
    sys.exit(int(wrong))


if __name__ == "__main__":
    main()
