"""Read the plant's curve out of five figures that print it five times, each time beside another model's curve.

Each figure is laid on one common sheet of time and value by its own axes. For every 10 s and every height it is counted in how many of the five sheets the
paper is black there. The plant's curve is black in all of them; a model's only where that model was drawn. No eye tells the two curves apart.
"""
import numpy as np

from steps2 import SAMPLES, STEP_S, Panel

NEED = 4        # of the five figures
NEAR = 1.0      # dots: how far a black dot may lie from the height asked for
TOGETHER, TOGETHER_DOTS = 0.2, 4  # kg/cm2, or dots if that is more: so far apart, beyond the thickest of them, places still count as one value
MOST_PLACES = 4  # more than these are no curves but an axis or a letter


class Sheet(Panel):
    """One figure. `ticks` = values at the marks of the upright axis from below, None for a mark without a number."""


def columns(sheet, i):
    """The columns of the grid that belong to the middle of the i-th 10 s."""
    a, b = sheet.along(STEP_S * i), sheet.along(STEP_S * (i + 1))
    return range(int(np.ceil(a + 1.0)), int(np.floor(b - 1.0)) + 1)


def votes(sheets, step):
    """(values asked, array of samples x values with the number of figures that are black there)."""
    low = min(s.value(1.0) for s in sheets)
    high = max(s.value(s.top()) for s in sheets)
    asked = np.arange(low, high, step)
    count = np.zeros((SAMPLES, len(asked)), int)
    for s in sheets:
        heights = (asked - s.at_zero) / s.per
        inside = (heights > 1.5) & (heights < s.top() + 0.5)
        for i in range(SAMPLES):
            cols = [c + 20 for c in columns(s, i)]
            black = np.zeros(len(asked), int)
            for c in cols:
                rows = np.flatnonzero(s.grid[:, c]) / 2
                if len(rows):
                    at = np.searchsorted(rows, heights)
                    gap = np.minimum(np.abs(heights - rows[np.clip(at, 0, len(rows) - 1)]), np.abs(heights - rows[np.clip(at - 1, 0, len(rows) - 1)]))
                    black += gap <= NEAR
            # Level for most of the 10 s: an upright stroke of a step, one or two dots wide, does not count.
            count[i] += inside & (2 * black > len(cols))
    return asked, count


def places(row, asked):
    """Every stretch of heights that at least NEED figures show black, from below: (lowest, highest, votes)."""
    rows = np.flatnonzero(row >= NEED)
    if not len(rows):
        return []
    cuts = np.flatnonzero(np.diff(rows) > 1)
    return [(float(asked[rows[a]]), float(asked[rows[b]]), int(row[rows[a]:rows[b] + 1].max())) for a, b in zip(np.r_[0, cuts + 1], np.r_[cuts, len(rows) - 1])]


def read(sheets):
    """For each 10 s its value, or NaN; the middles of all its places where it has several that lie apart; and how many figures agreed at most.

    Models of one plant can run on top of each other. Then their common line has as many votes as the plant's, and nothing in the paper tells which is which.
    So a sample has a value only if all its places lie together. Which value came before is not asked: a wrong line would be followed for ever.
    """
    asked, count = votes(sheets, min(s.per for s in sheets) / 4)
    together = max(TOGETHER, TOGETHER_DOTS * max(s.per for s in sheets))
    values, several = np.full(SAMPLES, np.nan), [[] for _ in range(SAMPLES)]
    for i, row in enumerate(count):
        found = places(row, asked)
        if not found:
            continue
        if found[-1][1] - found[0][0] - max(b - a for a, b, _ in found) <= together:
            most = [(a, b) for a, b, n in found if n == max(n for _, _, n in found)]
            values[i] = (most[0][0] + most[-1][1]) / 2
        elif len(found) <= MOST_PLACES:
            several[i] = [(a + b) / 2 for a, b, _ in found]
    return values, several, count.max(axis=1)
