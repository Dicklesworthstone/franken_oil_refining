#!/usr/bin/env python3
"""Read the drawn curves of the three tests at Mongstad (Montanes and others, Energies 2017, 10, 1527) from the paper's PDF with mutool.

    python3 scripts/plant/read_amine_moves.py PAPER.pdf settings OUT.tsv
    python3 scripts/plant/read_amine_moves.py PAPER.pdf answers OUT.tsv
    python3 scripts/plant/read_amine_moves.py PAPER.pdf places

`settings` are gas, solvent and reboiler heat, `answers` the CO2 driven out and taken up as the plant measured them (the black curves; the red ones
are the authors' model and stay unread), and before them the product of the ten settings at rest from Table 3. `places` prints how many places each
curve yields, and no height; and, as a trial of the reader of Table 3, the reboiler's heat of the ten settings.

A curve is the filled outline of a pen's stroke, cut into tiles that run on beyond the frame. Only what stands inside the frame counts. Its height at
a place is the middle between the outline's highest and lowest crossing there. The axes come from the places of their numbers: time and height are
straight lines through all of them, and none may stand more than half a point off.
"""
import re
import subprocess
import sys

import numpy as np

COLOURS = {"0 0 0": "black", "0 .4392 .7529": "blue", "0 .6901 .3137": "green", "1 0 0": "red"}
STEP = 0.25  # minutes
APART = 1.0  # points; where the pieces of a curve disagree by more, an answer's place counts as not read
# Page 16 prints its figure twice, the second copy 2.3 points lower. The axes' numbers belong to the upper one: its axis line lies 0.3 points under
# the lowest number, and on the other two pages it is 0.1 and 0.2.
LOWER = {16: 2.3}
# test: page, then for each panel the frame (time 0 to the last number, highest to lowest number) and the box that holds its axes' numbers
PANELS = {
    "gas_down": (14, {"settings": ((131.0, 226.7, 463.0, 329.3), (100, 205, 500, 350)),
                      "driven": ((132.8, 364.5, 461.9, 470.1), (108, 356, 480, 484)),
                      "taken": ((144.2, 508.1, 473.2, 613.7), (108, 500, 490, 628))}),
    "gas_up": (15, {"settings": ((126.8, 93.3, 460.3, 195.9), (95, 70, 500, 216)),
                    "driven": ((133.1, 232.2, 479.5, 339.7), (108, 224, 495, 354)),
                    "taken": ((135.1, 376.6, 476.3, 482.4), (108, 368, 495, 497))}),
    "solvent_down": (16, {"settings": ((127.0, 92.6, 464.7, 211.5), (90, 70, 505, 233)),
                          "driven": ((136.6, 265.9, 480.7, 372.5), (108, 257, 495, 387)),
                          "taken": ((138.8, 411.3, 478.0, 533.6), (108, 403, 495, 549))}),
}


def mutool(*words):
    return subprocess.run(["mutool", *words], capture_output=True, timeout=50, stdin=subprocess.DEVNULL).stdout.decode("utf-8", "replace")


def outlines(pdf, page):
    """Each long filled path as (colour, points in page coordinates). Curved pieces count by their end point."""
    out = []
    for head, body in re.findall(r"<fill_path([^>]*)>(.*?)</fill_path>", mutool("trace", pdf, str(page)), re.S):
        marks = re.findall(r"<(moveto|lineto|curveto|closepath)([^>]*)/>", body)
        if len(marks) < 800:
            continue
        colour = COLOURS.get(re.search(r'color="([^"]*)"', head).group(1))
        m = [float(v) for v in re.search(r'transform="([^"]*)"', head).group(1).split()]
        points = []
        for kind, rest in marks:
            if kind == "closepath":
                continue
            v = {k: float(q) for k, q in re.findall(r'(\w+)="([-\d.]+)"', rest)}
            x, y = (v["x3"], v["y3"]) if "x3" in v else (v["x"], v["y"])
            points.append((m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]))
        out.append((colour, np.array(points)))
    return out


def ticks(pdf, page):
    """The page's bare numbers as (x0, y0, x1, y1, value)."""
    out = []
    for place, body in re.findall(r'<line bbox="([^"]*)"[^>]*>(.*?)</line>', mutool("draw", "-F", "stext", "-o", "-", pdf, str(page)), re.S):
        words = "".join(re.findall(r'<char [^>]*?c="([^"]*)"', body)).strip()
        if re.fullmatch(r"\d+(\.\d+)?", words):
            out.append((*(float(v) for v in place.split()), float(words)))
    return out


def axis(pairs):
    """Straight line through (place, value) pairs."""
    place, value = (np.array(v) for v in zip(*pairs))
    slope, start = np.polyfit(place, value, 1)
    off = np.abs((value - start) / slope - place).max()
    if not off < 0.5:
        raise SystemExit(f"a number of an axis stands {off:.2f} points off its line")
    return slope, start


def middle(points, at):
    """Middle between the highest and the lowest crossing of the closed outline with each vertical line."""
    x, y = points[:, 0], points[:, 1]
    x2, y2 = np.roll(x, -1), np.roll(y, -1)
    out = np.full(len(at), np.nan)
    for i, v in enumerate(at):
        cross = (x <= v) != (x2 <= v)
        if cross.any():
            h = y[cross] + (v - x[cross]) / (x2[cross] - x[cross]) * (y2[cross] - y[cross])
            out[i] = 0.5 * (h.min() + h.max())
    return out


def read(drawn, numbers, frame, box, two_sides, lower):
    """Minutes, for each colour the heights on the page, the axes of the left and the right side, and by how many points the pieces of one
    colour disagree at each place. `lower` is how far a second copy lies under the first; a height is then the middle of both, less half of that."""
    marks = [((a + c) / 2, (b + d) / 2, v) for a, b, c, d, v in numbers if a >= box[0] and c <= box[2] and b >= box[1] and d <= box[3]]
    below = max(m[1] for m in marks)
    time = axis([(m[0], m[2]) for m in marks if m[1] > below - 2])
    left = axis([(m[1], m[2]) for m in marks if m[1] <= below - 2 and m[0] < frame[0]])
    right = axis([(m[1], m[2]) for m in marks if m[1] <= below - 2 and m[0] > frame[2]]) if two_sides else None
    minutes = np.arange(0.0, time[0] * frame[2] + time[1], STEP)
    at = (minutes - time[1]) / time[0]
    inside = (at >= frame[0]) & (at <= frame[2])
    minutes, at = minutes[inside], at[inside]
    heights = {}
    for colour, points in drawn:
        h = middle(points, at)
        seen = ~np.isnan(h) & (h >= frame[1]) & (h <= frame[3])
        if seen.any():
            column = heights.setdefault(colour, [[] for _ in at])
            for i in np.flatnonzero(seen):
                column[i].append(h[i])
    apart = {c: np.array([abs(max(v) - min(v) - lower) if v else 0.0 for v in column]) for c, column in heights.items()}
    middles = {c: np.array([0.5 * (max(v) + min(v) - lower) if v else np.nan for v in column]) for c, column in heights.items()}
    return minutes, middles, left, right, apart


def value(heights, line):
    return heights * line[0] + line[1]


def ten(pdf, words):
    """The ten numbers of one line of Table 3, as printed."""
    text = subprocess.run(["pdftotext", "-layout", pdf, "-"], capture_output=True, timeout=50, stdin=subprocess.DEVNULL).stdout.decode("utf-8")
    ends = [line.split(words)[1].split() for line in text.splitlines() if words in line]
    found = [cells for cells in ends if len(cells) == 10]
    if len(found) != 1:
        raise SystemExit(f"{len(found)} lines of ten numbers begin with {words!r}")
    return found[0]


def main():
    pdf, what = sys.argv[1:3]
    rows = []
    for test, (page, panels) in PANELS.items():
        drawn, numbers = outlines(pdf, page), ticks(pdf, page)
        found = {name: read(drawn, numbers, frame, box, name == "settings", LOWER.get(page, 0.0)) for name, (frame, box) in panels.items()}
        if what == "places":
            for name, (minutes, heights, _, _, apart) in found.items():
                counts = ", ".join(f"{c} {np.isfinite(h).sum()} ({(apart[c] > APART).sum()} of them unclear)" for c, h in sorted(heights.items(), key=str))
                print(f"{test} {name}: {len(minutes)} places from {minutes[0]:g} to {minutes[-1]:g} min; read: {counts}")
        elif what == "settings":
            minutes, h, left, right, _ = found["settings"]
            columns = value(h["black"], left), value(h["blue"], left), value(h["green"], right)
            rows += [(test, f"{m:.0f}", f"{g:.3f}", f"{s:.3f}", f"{q:.1f}") for m, g, s, q in zip(minutes, *columns) if m == round(m) and np.isfinite(g + s + q)]
        elif what == "answers":
            read_at = {}
            for name in ("driven", "taken"):
                minutes, h, left, _, apart = found[name]
                read_at[name] = dict(zip(minutes, np.where(apart["black"] > APART, np.nan, value(h["black"], left))))
            for m in sorted(set(read_at["driven"]) | set(read_at["taken"])):
                cells = [read_at[name].get(m, np.nan) for name in ("driven", "taken")]
                rows.append((test, f"{m:g}", *(f"{c:.4f}" if np.isfinite(c) else "-" for c in cells)))
        else:
            raise SystemExit(__doc__)
    if what == "places":
        print("reboiler of the ten settings, kW:", *ten(pdf, "Reboiler duty (kW)"))
    if what == "answers":
        rows = [(f"case-{i}", "-", printed, "-") for i, printed in enumerate(ten(pdf, "product flow (kg/s)"), 1)] + rows
    if rows:
        names = ("test", "minute", "gas_kg_s", "solvent_kg_s", "reboiler_kw") if what == "settings" else ("test", "minute", "driven_kg_s", "taken_kg_s")
        with open(sys.argv[3], "x", encoding="utf-8") as f:
            f.write("\n".join("\t".join(r) for r in [names, *rows]) + "\n")
        print(len(rows), "rows")


if __name__ == "__main__":
    main()
