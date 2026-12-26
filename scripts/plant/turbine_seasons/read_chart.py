"""Reads one month of one chart of t81_ajer (RC-33.81) from the drawing's own numbers.

Usage: read_chart.py PAGE FIGURE MONTH LABELS OUT
       read_chart.py PAGE --count

PAGE is the file that `mutool trace` wrote for the page, MONTH is january or july. LABELS are the labels of the chart's axis, the lowest first and with commas
between them, `0,5,10`, or `auto`: then they are taken from the chart's own text. There must be one for each grid line. OUT gets one line for each mark: its number in drawing order and its value.
Only counts are printed, the labels and how evenly the marks stand, never a mark's place or value. With --count nothing is written at all.

The marks are taken in the order in which they are drawn. Each chart draws its grid, one month after the other, and then its legend, which adds one mark of
each colour. So a mark belongs to the chart whose grid lines were drawn last before it.
"""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

COLOURS = {"0 0 .502": "january", "1 0 1": "july"}
HOURS = {"january": 638, "july": 744}
FIGURES = {"page4": (8, 9, 10, 11, 12, 13), "page5": (14, 15, 16)}


def box(node):
    a, b, c, d, e, f = (float(v) for v in node.get("transform").split())
    at = [(float(p.get("x")), float(p.get("y"))) for p in node.iter() if p.get("x") is not None]
    xs, ys = [a * x + c * y + e for x, y in at], [b * x + d * y + f for x, y in at]
    return (min(xs), min(ys), max(xs), max(ys)) if at else None


def words(node):
    """A text's letters with their places, or nothing if it holds more than numbers."""
    a, b, c, d, e, f = (float(v) for v in node.get("transform").split())
    glyphs = [(g.get("unicode"), float(g.get("x")), float(g.get("y"))) for g in node.iter("g") if g.get("unicode")]
    if not glyphs or any(letter not in "0123456789.,- " for letter, *_ in glyphs) or not any(letter.isdigit() for letter, *_ in glyphs):
        return None
    return [(letter, a * x + c * y + e, b * x + d * y + f) for letter, x, y in glyphs]


def labels_of(chart):
    """The numbers beside the chart's level lines, the lowest first."""
    rows = {}
    for letter, x, y in chart["axis"]:
        rows.setdefault(round(y, 1), []).append((x, letter))
    # From the foot of the page upwards. The page's own places grow downwards.
    return [float("".join(letter for _, letter in sorted(rows[y])).strip().replace(",", ".")) for y in sorted(rows, reverse=True)]


def charts(path):
    """All charts of the page in drawing order: their level grid lines and their marks by month."""
    found, last = [], None
    for node in ET.parse(path).getroot().iter():
        if node.tag == "fill_text" and last == "mark" and "axis" not in found[-1]:
            axis = words(node)
            if axis:
                found[-1]["axis"] = axis
        if node.tag not in ("stroke_path", "fill_path"):
            continue
        place = box(node)
        if place is None:
            continue
        x0, y0, x1, y1 = place
        wide, tall, colour = x1 - x0, y1 - y0, node.get("color")
        if node.tag == "stroke_path" and colour == "0":
            level, upright = wide > 100 and tall < 1.5, tall > 60 and wide < 1.5
            if level or upright:
                if last != "grid":
                    found.append({"level": [], "january": [], "july": []})
                if level:
                    found[-1]["level"].append((y0 + y1) / 2)
                last = "grid"
        elif node.tag == "fill_path" and colour in COLOURS and wide < 3 and tall < 3 and found:
            found[-1][COLOURS[colour]].append(((x0 + x1) / 2, (y0 + y1) / 2))
            last = "mark"
    return [chart for chart in found if chart["january"] or chart["july"]]


def main():
    path = Path(sys.argv[1])
    drawn = charts(path)
    if sys.argv[2] == "--count":
        for n, chart in enumerate(drawn):
            print(n, {k: len({round(y, 1) for *_, y in v}) if k == "axis" else len(v) for k, v in chart.items()})
        return
    figure, month, labels, out = int(sys.argv[2]), sys.argv[3], sys.argv[4], Path(sys.argv[5])
    chart = drawn[FIGURES[path.stem].index(figure)]
    labels = labels_of(chart) if labels == "auto" else [float(x) for x in labels.split(",")]
    marks, lines = chart[month][:HOURS[month]], sorted(chart["level"], reverse=True)
    assert len(chart[month]) == HOURS[month] + 1, (figure, month, len(chart[month]))
    assert len(labels) == len(lines) and labels == sorted(labels), f"{len(labels)} labels for {len(lines)} grid lines"
    # Every label must stand where the straight line through the first and the last one puts it.
    foot, head = lines[0], lines[-1]
    value = lambda y: labels[0] + (foot - y) / (foot - head) * (labels[-1] - labels[0])
    bent = max(abs(value(y) - label) for y, label in zip(lines, labels, strict=True)) / (labels[-1] - labels[0])
    assert bent < 0.005, f"the grid lines do not fit the labels: {bent:.3f} of the axis"
    # The marks of a month stand one hour apart from the first to the last.
    step = (marks[-1][0] - marks[0][0]) / (len(marks) - 1)
    uneven = max(abs((x - marks[0][0]) / step - n) for n, (x, _) in enumerate(marks))
    outside = sum(not head - 1 <= y <= foot + 1 for _, y in marks)
    with open(out, "x", encoding="utf-8") as f:
        f.write("mark\tvalue\n")
        for n, (_, y) in enumerate(marks, 1):
            f.write(f"{n}\t{value(y):.7g}\n")
    print(f"figure {figure} {month}: labels {' '.join(f'{label:g}' for label in labels)}; {len(marks)} marks written, at most {uneven:.2f} of a step out of line, {outside} outside the grid, "
          f"one part of the axis' {(foot - head) / 0.0775:.0f} is the finest step")


if __name__ == "__main__":
    main()
