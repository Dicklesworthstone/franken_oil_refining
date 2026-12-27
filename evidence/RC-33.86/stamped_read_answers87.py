"""Reads the plant's drum pressure out of the figures of the 1987 report, five figures for each run, and the steam flow of the two fuel runs.

usage: read_answers87.py strips TICKS.tsv         for each figure the strip left of the upright axis, to read the printed numbers from (seen/strips_*.png)
       read_answers87.py read TICKS.tsv OUT.tsv   the answers, and for each run an overlay to look at (seen/answers_*.png)

TICKS.tsv: page, panel (pressure or steam), marks: the numbers printed at the marks of the upright axis from below, `-` for a mark without one.
Which pages belong together: pages 95 to 124 show five groups of models, each with the same six runs in the same order.
"""
import csv
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from steps2 import Panel  # noqa: E402
from votes import Sheet, read  # noqa: E402

PAPER = here.parent / "b56/t87_datalogs_lup/file"
ORDER = ("fuel-low", "feed-low", "valve-low", "fuel-high", "feed-high", "valve-high")
STEAM = {"fuel-low": (89, (60, 1204, 1625, 1465)), "fuel-high": (92, (60, 1184, 1625, 1450))}
ANSWERS = [run for run in ORDER if run != "feed-low"]


def pages(run):
    return [95 + ORDER.index(run) + 6 * group for group in range(5)]


def picture(page):
    path = here / f"raw/page{page}-000.png"
    if not path.exists():
        subprocess.run(["pdfimages", "-png", "-f", str(page), "-l", str(page), str(PAPER), str(here / f"raw/page{page}")], check=True, timeout=30, stdin=subprocess.DEVNULL)
    return path


def tops():
    """Where the words above the pressure panel stand on each page, from the reading of words on the scan of 250 dots an inch, turned into 200."""
    found = {}
    for line in (here / "labels87b.txt").read_text(encoding="utf-8").splitlines():
        cells = line.split()
        if len(cells) == 6 and cells[0].isdigit():
            page, word, y = int(cells[0]), cells[1], int(cells[5])
            if word == "Drum" and y < 1300:
                found[page] = y
            elif word.startswith("Electric"):
                found.setdefault(page, y - 453)
    return {page: round(0.8 * y) for page, y in found.items()}


def box(page, where):
    return (60, where[page] - 17, 1640, where[page] + 293)


def ticks(path):
    told = {}
    with open(path, encoding="utf-8", newline="") as text:
        for row in csv.DictReader(text, delimiter="\t"):
            told[int(row["page"]), row["panel"]] = tuple(None if t == "-" else float(t) for t in row["marks"].split())
    return told


def strip(page, corner):
    """The part of the figure left of its upright axis, and nothing right of it."""
    left, top, right, bottom = corner
    black = np.array(Image.open(picture(page)).convert("L"))[top:bottom, left:right]
    dark = black < 100
    # The axis is the first column that is black over more than 60 rows in one piece, allowing for the scan's tilt of a few dots.
    high = dark.shape[0]
    for x in range(20, right - left):
        tall = dark[: high - 40, x: x + 3].any(axis=1)
        longest = max(len(piece) for piece in "".join("x" if t else " " for t in tall).split(" "))
        if longest > 60:
            return black[:, :x + 2]
    raise ValueError(f"page {page}: no axis found")


def strips(path):
    where = tops()
    for run in ANSWERS:
        shown = [(page, "pressure", box(page, where)) for page in pages(run)]
        if run in STEAM:
            shown.append((STEAM[run][0], "steam", STEAM[run][1]))
        parts = [strip(page, corner) for page, _, corner in shown]
        high, wide = max(p.shape[0] for p in parts), max(p.shape[1] for p in parts)
        whole = np.concatenate([np.pad(p, ((0, high - p.shape[0]), (0, wide + 12 - p.shape[1])), constant_values=255) for p in parts], axis=1)
        Image.fromarray(whole).save(here / f"seen/strips_{run}.png")
        print(run, "from left:", ", ".join(f"page {page} {panel}" for page, panel, _ in shown))
    if not Path(path).exists():
        print("now write", path)


def overlay(sheets, values, path, several=()):
    """Red: the values. Blue: places of a sample that has several, of which none was taken."""
    parts = []
    for s in sheets:
        grid = s.grid[::2, 20:20 + int(s.times[-1]) + 4]
        shown = np.full((*grid.shape, 3), 255, np.uint8)
        shown[grid] = (150, 150, 150)
        marks = [(i, v, (220, 0, 0)) for i, v in enumerate(values) if not np.isnan(v)]
        marks += [(i, v, (0, 0, 230)) for i, found in enumerate(several) for v in found]
        for i, v, color in marks:
            h = int(round((v - s.at_zero) / s.per))
            if 0 <= h < grid.shape[0]:
                shown[h, int(s.along(10 * i)):int(s.along(10 * i + 10))] = color
        parts.append(shown[:235][::-1])
    wide = max(p.shape[1] for p in parts)
    Image.fromarray(np.concatenate([np.pad(p, ((0, 10), (0, wide - p.shape[1]), (0, 0)), constant_values=255) for p in parts])).save(path)


def read_all(path, out):
    told, where = ticks(path), tops()
    lines = ["run\tsecond\tpressure_kg_cm2\tplaces_kg_cm2\tsteam_kg_s"]
    for run in ANSWERS:
        sheets = [Sheet(picture(page), box(page, where), told[page, "pressure"]) for page in pages(run)]
        for page, s in zip(pages(run), sheets):
            print(f"{run} page {page}: a dot is {s.per:.4f} kg/cm2, from {s.value(0):.3f} to {s.value(s.top()):.3f}; marks off by {max(abs(m - (v - s.at_zero) / s.per) for m, t, _ in s.marks if t is not None for v in [t]):.2f} dots")
        values, several, agreed = read(sheets)
        overlay(sheets, values, here / f"seen/answers_{run}.png", several)
        steam = [None] * 300
        if run in STEAM:
            page, corner = STEAM[run]
            panel = Panel(picture(page), corner, told[page, "steam"])
            flows, outside = panel.means()
            for a in outside:
                flows[min(299, int(a // 10))] = np.nan
            steam = [None if np.isnan(f) else float(f) for f in flows]
            overlay([panel], flows, here / f"seen/answers_{run}_steam.png")
            print(f"{run} steam, page {page}: a dot is {panel.per:.4f} kg/s; outside the panel {len(outside)} columns")
        print(f"{run}: {int((~np.isnan(values)).sum())} of 300 read, {sum(map(bool, several))} with places apart at " + " ".join(str(10 * i) for i, s in enumerate(several) if s) + "; figures that agree " + " ".join(f"{n}:{c}" for n, c in enumerate(np.bincount(agreed, minlength=6))) + "; no value at " + " ".join(str(10 * i) for i in np.flatnonzero(np.isnan(values))))
        lines += [f"{run}\t{10 * i}\t{'' if np.isnan(v) else format(v, '.4f')}\t{';'.join(format(p, '.4f') for p in several[i])}\t{'' if s is None else format(s, '.4f')}" for i, (v, s) in enumerate(zip(values, steam))]
    with open(out, "x", encoding="utf-8", newline="\n") as text:
        text.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    if sys.argv[1] == "strips":
        strips(sys.argv[2])
    elif sys.argv[1] == "read":
        read_all(sys.argv[2], sys.argv[3])
    else:
        sys.exit(__doc__)
