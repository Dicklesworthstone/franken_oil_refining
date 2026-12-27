"""Reads the plant's water level out of the 1987 report, five figures for each run, with the voting reader of RC-33.86 (votes.py, steps2.py, unchanged but for the
unit: places count as one value if they lie within TOGETHER mm or four dots beyond the thickest).

usage: read89.py strips RUN...              the strips left of the upright axes (seen/strips_RUN.png), to read the printed marks from
       read89.py read TICKS.tsv OUT.tsv RUN...   the values, with an overlay for each run (seen/level_RUN.png)

TICKS.tsv: page, marks from below (`-` for a mark without a number). A page is read only if opened.log names it.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from PIL import Image

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "b87"))
import read_answers87 as before  # noqa: E402
import votes  # noqa: E402

TOGETHER = 6.0  # mm
votes.TOGETHER = TOGETHER


def tops():
    """Where the words above the level panel stand on each page (200 dots an inch): the lower of the two that begin with Drum."""
    found = {}
    for line in (here.parent / "b87/labels87b.txt").read_text(encoding="utf-8").splitlines():
        cells = line.split()
        if len(cells) == 6 and cells[0].isdigit() and cells[1] == "Drum" and int(cells[5]) > 1800:
            found[int(cells[0])] = round(0.8 * int(cells[5]))
    return found


def box(page, where):
    return (60, where[page] - 17, 1624, where[page] + 293)  # the scans have a black border from about 1,628 on


def opened(pages):
    log = (here / "opened.log").read_text(encoding="utf-8")
    for page in pages:
        if str(page) not in log:
            sys.exit(f"page {page} is not named in opened.log")


def strips(run):
    where, pages = tops(), before.pages(run)
    opened(pages)
    parts = [before.strip(page, box(page, where)) for page in pages]
    high, wide = max(p.shape[0] for p in parts), max(p.shape[1] for p in parts)
    whole = np.concatenate([np.pad(p, ((0, high - p.shape[0]), (0, wide + 12 - p.shape[1])), constant_values=255) for p in parts], axis=1)
    Image.fromarray(whole).save(here / f"seen/strips_{run}.png")
    print(run, "from left: pages", *pages)


def level(run, ticks):
    where, pages = tops(), before.pages(run)
    opened(pages)
    sheets = [votes.Sheet(before.picture(page), box(page, where), ticks[page]) for page in pages]
    for page, s in zip(pages, sheets):
        off = max(abs(m - (t - s.at_zero) / s.per) for m, t, _ in s.marks if t is not None)
        print(f"{run} page {page}: a dot is {s.per:.3f} mm, from {s.value(0):.1f} to {s.value(s.top()):.1f}; marks off by {off:.2f} dots")
    values, several, agreed = votes.read(sheets)
    before.overlay(sheets, values, here / f"seen/level_{run}.png", several)
    print(f"{run}: {int((~np.isnan(values)).sum())} of 300 read, {sum(map(bool, several))} with places apart at", *(10 * i for i, s in enumerate(several) if s))
    print("  figures that agree", *(f"{n}:{c}" for n, c in enumerate(np.bincount(agreed, minlength=6))), "; no value at", *(10 * i for i in np.flatnonzero(np.isnan(values))))
    return values, several


def main():
    if sys.argv[1] == "strips":
        for run in sys.argv[2:]:
            strips(run)
        return
    ticks = {}
    with open(sys.argv[2], encoding="utf-8", newline="") as text:
        for row in csv.DictReader(text, delimiter="\t"):
            ticks[int(row["page"])] = tuple(None if t == "-" else float(t) for t in row["marks"].split())
    lines = ["run\tsecond\tlevel_mm\tplaces_mm"]
    for run in sys.argv[4:]:
        values, several = level(run, ticks)
        lines += [f"{run}\t{10 * i}\t{'' if np.isnan(v) else format(v, '.2f')}\t{';'.join(format(p, '.2f') for p in several[i])}" for i, v in enumerate(values)]
    with open(sys.argv[3], "x", encoding="utf-8", newline="\n") as text:
        text.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
