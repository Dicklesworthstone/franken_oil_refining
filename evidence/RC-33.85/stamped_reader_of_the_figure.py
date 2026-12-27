#!/usr/bin/env python3
"""The marks of Figure 4 of Stratiev and others (Processes 2023, 11, 1733, PDF page 14), read from the page's drawing and not from a picture of it.

    python3 -B read_marks.py TRACE --count            how many marks there are, and which chart and color stands for what; no place of any mark
    python3 -B read_marks.py TRACE --straight         how well the numbers along the axes lie on a line, and no number
    python3 -B read_marks.py TRACE --ticks            the numbers along the axes, how well they lie on a line, and what one step of the drawing is worth
    python3 -B read_marks.py TRACE --shares           the share of cutter of each mark: a setting
    python3 -B read_marks.py TRACE --viscosities      the viscosity of each mark: the answers

TRACE is what `mutool trace FILE 14` writes. The page itself names the cutter of a chart (the title below it) and the residue of a color (its legend). The program
stops if a name, a mark or a line is missing, or if the numbers along an axis do not lie on a straight line through the grid to one in 200 of its length.
"""
import collections
import re
import statistics
import sys

RESIDUES, CUTTERS = ("vtb-a", "vtb-b", "vtb-c"), ("lco", "hco", "slo", "diesel")
GRID, AXIS = ".8509 .8509 .8509", ".749 .749 .749"
MARKS = 4
# A mark is 3 to 9 points wide and as high as it is wide, and has a color.
WIDE = (3, 9)
STRAIGHT = 1 / 200
# The drawing places a grid line to 0.06 points: lines at one distance from each other are drawn 26.04 or 26.10 apart. A mark and the line below it make two of that.
STEP_PT = 0.12
# Where a number stands beside its line, in points: its last digit begins 13 left of the axis, its foot is 2.6 below the line, and the middle between the
# beginnings of its two digits is 2.3 left of the line.
LEFT_PT, BASE_PT, HALF_PT = 13.0, 2.6, 2.3


def stop(words):
    raise SystemExit(f"the figure cannot be read: {words}")


def numbers(text):
    return [float(v) for v in text.split()]


def paths(text):
    """(kind, color, [page points]) of every filled or stroked path."""
    for m in re.finditer(r"<(fill_path|stroke_path)\b([^>]*)>(.*?)</\1>", text, re.S):
        kind, head, body = m.groups()
        color = re.search(r'color="([^"]*)"', head)
        a, b, c, d, e, f = numbers(re.search(r'transform="([^"]*)"', head).group(1))
        points = []
        for x, y in re.findall(r'\bx[0-9]?="([-0-9.e]+)" y[0-9]?="([-0-9.e]+)"', body):
            x, y = float(x), float(y)
            points.append((a * x + c * y + e, b * x + d * y + f))
        if color and points:
            yield kind, color.group(1), points


def box(points):
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    return min(xs), min(ys), max(xs), max(ys)


def lines_of_text(text, gap):
    """(string, left, right, base) of the page's level text. Letters farther apart than `gap` points belong to two strings."""
    rows = []
    for m in re.finditer(r"<fill_text\b([^>]*)>(.*?)</fill_text>", text, re.S):
        a, b, c, d, e, f = numbers(re.search(r'transform="([^"]*)"', m.group(1)).group(1))
        for g in re.finditer(r'<g unicode="([^"]*)"[^>]*? x="([-0-9.e]+)" y="([-0-9.e]+)"', m.group(2)):
            x, y = float(g.group(2)), float(g.group(3))
            rows.append((b * x + d * y + f, a * x + c * y + e, g.group(1)))
    out = []
    for base, x, letter in sorted(rows, key=lambda r: (round(r[0]), r[1])):
        if out and abs(out[-1]["base"] - base) < 1 and 0 <= x - out[-1]["right"] <= gap:
            out[-1]["said"] += letter
            out[-1]["right"] = x
        else:
            out.append({"said": letter, "left": x, "right": x, "base": base})
    return [(o["said"].strip(), o["left"], o["right"], o["base"]) for o in out]


def frames(drawn):
    """The four plots, from their grey grid lines."""
    level, plots = [], []
    for kind, color, points in drawn:
        if kind == "stroke_path" and color == GRID and len(points) == 2:
            x0, y0, x1, y1 = box(points)
            if y1 - y0 < 0.2 < x1 - x0:
                level.append((x0, x1, (y0 + y1) / 2))
    for x0, x1, y in sorted(level, key=lambda line: line[2]):
        for plot in plots:
            if abs(plot["left"] - x0) < 1.5 and abs(plot["right"] - x1) < 1.5 and y - plot["level"][-1] < 60:
                plot["level"].append(y)
                break
        else:
            plots.append({"left": x0, "right": x1, "level": [y]})
    axis = [box(p) for k, c, p in drawn if k == "stroke_path" and len(p) == 2 and c == AXIS]
    for plot in plots:
        lowest, step = plot["level"][-1], (plot["level"][-1] - plot["level"][0]) / (len(plot["level"]) - 1)
        below = [(y0 + y1) / 2 for x0, y0, x1, y1 in axis if y1 - y0 < 0.2 and abs(x0 - plot["left"]) < 1.5 and lowest - 1 < (y0 + y1) / 2 < lowest + 1.5 * step]
        plot["bottom"] = min(below, default=lowest)
        # The heights of all lines from the lowest up. The lowest is the axis itself, if it has no grey line.
        plot["grid"] = sorted(plot["level"] + ([plot["bottom"]] if plot["bottom"] - lowest > 1 else []), reverse=True)
    if len(plots) != len(CUTTERS):
        stop(f"{len(plots)} plots")
    height = statistics.median(p["level"][0] for p in plots)
    return sorted(plots, key=lambda p: (p["level"][0] > height, p["left"]))


def colored(drawn):
    """(color, across, down) of every mark on the page."""
    for kind, color, points in drawn:
        x0, y0, x1, y1 = box(points)
        shades = numbers(color)
        plain = len(shades) == 1 or len(set(shades)) == 1 and shades[0] in (0, 1)
        if kind == "fill_path" and not plain and WIDE[0] < x1 - x0 < WIDE[1] and abs((x1 - x0) - (y1 - y0)) < 0.2:
            yield color, (x0 + x1) / 2, (y0 + y1) / 2


def which_residue(said):
    """Urals with LSCO, the same with a little Basrah Heavy (one digit), or with more of it (a decimal comma)."""
    said = said.replace(" ", "")
    if not re.match(r"[\d,]+%Ur\./[\d,]+%LSCO", said):
        return None
    if "BH" not in said:
        return "vtb-a"
    return "vtb-c" if re.search(r"/\d+,\d+%BH", said) else "vtb-b" if re.search(r"/\d%BH", said) else None


def read(text):
    """The plots with their cutters, and {(cutter, residue): [(across, down)]}."""
    drawn = list(paths(text))
    plots, said = frames(drawn), lines_of_text(text, 14)
    for plot in plots:
        below = [s for s, left, right, base in said if plot["bottom"] < base < plot["bottom"] + 40 and plot["left"] - 9 < (left + right) / 2 < plot["right"] + 9]
        named = {name for s in below for name in CUTTERS if re.match(rf"% ?FCC(PT)? ?{name}\b", s, re.I)}
        if len(named) != 1:
            stop(f"a chart's title names {sorted(named)}")
        plot["cutter"] = named.pop()
    if sorted(p["cutter"] for p in plots) != sorted(CUTTERS):
        stop("two charts of one cutter")
    # A legend mark stands less than 25 points left of its words. Everything else has to lie inside a chart.
    legend, inside, lost = collections.defaultdict(dict), collections.defaultdict(list), 0
    for color, x, y in colored(drawn):
        beside = [which_residue(s) for s, left, _, base in said if 0 < left - x < 25 and abs(base - y) < 6 and which_residue(s)]
        plot = next((p for p in plots if p["left"] - 3 < x < p["right"] + 3 and p["grid"][-1] - 6 < y < p["bottom"] + 3), None)
        if beside:
            above = min((p for p in plots if p["left"] - 60 < x < p["right"] + 60 and y > p["bottom"]), key=lambda p: y - p["bottom"])
            if legend[above["cutter"]].setdefault(color, beside[0]) != beside[0]:
                stop("one color stands for two residues")
        elif plot:
            inside[plot["cutter"], color].append((x, y))
        else:
            lost += 1
    if lost:
        stop(f"{lost} marks lie in no chart and no legend")
    marks = {}
    for cutter in CUTTERS:
        if sorted(legend[cutter].values()) != list(RESIDUES):
            stop(f"the legend of {cutter} names {sorted(legend[cutter].values())}")
        for color, residue in legend[cutter].items():
            marks[cutter, residue] = sorted(inside.pop((cutter, color), []))
            if len(marks[cutter, residue]) != MARKS:
                stop(f"{len(marks[cutter, residue])} marks of {residue} with {cutter}")
    if inside:
        stop("a color without a legend")
    return plots, marks, legend


def line(pairs):
    """The straight line value = a + b * place, and its worst miss as a share of the axis' length."""
    n = len(pairs)
    mv, mp = sum(v for v, _ in pairs) / n, sum(p for _, p in pairs) / n
    b = sum((v - mv) * (p - mp) for v, p in pairs) / sum((p - mp) ** 2 for _, p in pairs)
    a = mv - b * mp
    return a, b, max(abs(a + b * p - v) for v, p in pairs) / (max(v for v, _ in pairs) - min(v for v, _ in pairs))


def axes(text, plot):
    """Both axes of a plot: [(number, place)] across, and the same up. Every number has to stand where its line is, and the line gives the place."""
    said = [(float(s.replace(" ", "")), (left + right) / 2, right, base) for s, left, right, base in lines_of_text(text, 7) if re.fullmatch(r"\d[\d ]*", s)]
    across = sorted((x, v) for v, x, _, y in said if plot["bottom"] < y < plot["bottom"] + 16 and plot["left"] - 9 < x < plot["right"] + 9)
    up = sorted(((y, v) for v, _, right, y in said if abs(plot["left"] - right - LEFT_PT) < 1.5 and plot["grid"][-1] - 6 < y < plot["bottom"] + 8), reverse=True)
    if len(across) < 4 or len(up) != len(plot["grid"]):
        stop(f"{plot['cutter']}: {len(across)} numbers across, {len(up)} up at {len(plot['grid'])} lines")
    even = [plot["left"] + k * (plot["right"] - plot["left"]) / (len(across) - 1) for k in range(len(across))]
    if max(abs(x + HALF_PT - place) for (x, _), place in zip(across, even)) > 0.5 or max(abs(y - BASE_PT - place) for (y, _), place in zip(up, plot["grid"])) > 0.5:
        stop(f"{plot['cutter']}: a number does not stand at its line")
    return [(v, place) for (_, v), place in zip(across, even)], [(v, place) for (_, v), place in zip(up, plot["grid"])]


def main():
    text, mode = open(sys.argv[1], encoding="utf-8", errors="replace").read(), sys.argv[2]
    plots, marks, legend = read(text)
    if mode == "--count":
        for plot in plots:
            cutter = plot["cutter"]
            print(cutter, "lines", len(plot["grid"]), "legend", dict(legend[cutter]), "marks", {r: len(marks[cutter, r]) for r in RESIDUES})
        print("marks in all:", sum(map(len, marks.values())))
        return
    for plot in plots:
        cutter, (across, up) = plot["cutter"], axes(text, plot)
        (a, b, bent), (c, d, off) = line(across), line(up)
        if mode == "--ticks":
            print(cutter, "across", [v for v, _ in across], f"off a line by {bent:.5f} of its length;", "up", [v for v, _ in up], f"off by {off:.5f}; one step is worth {STEP_PT * abs(d):.3f}")
        if mode == "--straight":
            print(f"{cutter} across off a line by {bent:.5f} of its length, up by {off:.5f}")
        if not (bent <= STRAIGHT and off <= STRAIGHT):
            stop(f"the axes of {cutter} are no straight lines")
        for residue in RESIDUES if mode in ("--shares", "--viscosities") else ():
            for n, (x, y) in enumerate(marks[cutter, residue], 1):
                print(f"{residue}-{cutter}-{n}", f"{a + b * x:.2f}", *([f"{c + d * y:.2f}"] if mode == "--viscosities" else []))


if __name__ == "__main__":
    main()
