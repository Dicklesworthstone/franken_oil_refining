"""Read a panel of the 1987 report's step plots: one value every 10 s, drawn as a line 2 dots thick on a scan of 200 dots an inch.

The scan is turned by up to half a degree, so everything is measured along the panel's own two axes, which the program finds itself.
A value is the height of the level stretch in the middle of its 10 s. Where the curve leaves the panel the value is None.
"""
import numpy as np
from scipy.ndimage import binary_dilation, label
from PIL import Image

SAMPLES, STEP_S = 300, 10.0


def best_line(black, along, starts, tilts):
    """The straight line with the most black dots: (dots, start, tilt). `along` are columns (or rows) and the line gives the row (or column) of each."""
    best = (-1, 0, 0.0)
    for tilt in tilts:
        for start in starts:
            at = np.round(start + tilt * (along - along[0])).astype(int)
            ok = (at >= 0) & (at < black.shape[0])
            dots = int(black[at[ok], along[ok]].sum())
            if dots > best[0]:
                best = (dots, start, tilt)
    return best


class Panel:
    """`box` = left, top, right, bottom of a part of the page that holds this panel alone. `ticks` = values printed at the marks of the upright axis, from below, None for a mark without a number."""

    def __init__(self, path, box, ticks, words=(), last_s=3000.0):
        left, top, right, bottom = box
        self.black = np.array(Image.open(path).convert("L"))[top:bottom, left:right] < 100
        high, wide = self.black.shape
        # The level axis is the longest nearly level line in the lower half, the upright one the longest nearly upright line in the left quarter.
        columns = np.arange(int(wide * 0.2), int(wide * 0.95))
        dots, start, tilt = best_line(self.black, columns, range(high // 2, high - 14), np.arange(-0.014, 0.0141, 0.0005))
        assert dots > 0.9 * len(columns), ("no level axis", dots, len(columns))
        self.tilt = tilt
        self.base = start - tilt * columns[0]
        rows = np.arange(max(0, int(self.base) - 190), int(self.base) - 5)
        dots, start, lean = best_line(self.black.T, rows, range(0, wide // 4), -tilt + np.arange(-0.004, 0.0041, 0.001))
        assert dots > 0.9 * len(rows), ("no upright axis", dots, len(rows))
        self.lean, self.stand = lean, start + lean * (self.base - rows[0])
        self.zero = np.array([self.stand, self.base + tilt * self.stand])
        self.right = np.array([1.0, tilt]) / np.hypot(1.0, tilt)
        self.up = np.array([self.right[1], -self.right[0]])
        # The panel turned upright once: grid[2 * height, along + 20].
        a, h = np.meshgrid(np.arange(-20, wide), np.arange(0.0, 262.0, 0.5))
        x = np.round(self.zero[0] + a * self.right[0] + h * self.up[0]).astype(int)
        y = np.round(self.zero[1] + a * self.right[1] + h * self.up[1]).astype(int)
        inside = (x >= 0) & (x < wide) & (y >= 0) & (y < high)
        self.grid = inside & self.black[np.clip(y, 0, high - 1), np.clip(x, 0, wide - 1)]
        self.grid[2 * int(np.flatnonzero(self.grid[:, 20] | self.grid[:, 21])[-1] / 2) + 1:] = False
        # Words written into the panel: (from, to, above), in dots along and up.
        for start, stop, above in words:
            self.grid[2 * above:, start + 20:stop + 20] = False
        self.times = self._times(last_s)
        marks = self._marks()
        assert len(marks) == len(ticks), ("marks", marks, ticks)
        known = [(m, t) for m, t in zip(marks, ticks) if t is not None]
        self.per, self.at_zero = np.polyfit([m for m, _ in known], [t for _, t in known], 1)
        self.marks = [(m, t, self.at_zero + self.per * m) for m, t in zip(marks, ticks)]

    def dot(self, along, height):
        x, y = self.zero + along * self.right + height * self.up
        x, y = int(round(x)), int(round(y))
        return 0 <= y < self.black.shape[0] and 0 <= x < self.black.shape[1] and self.black[y, x]

    def _times(self, last_s):
        """Where the marks of 0, 1000, 2000 and 3000 s stand under the level axis. The scan stretches, so that they are not quite evenly spaced."""
        end = int(self.black.shape[1] - self.zero[0]) - 2
        under = [a for a in range(-4, end) if self.dot(a, -5) and self.dot(a, -9) and self.dot(a, -12)]
        groups = []
        for a in under:
            if groups and a - groups[-1][-1] < 4:
                groups[-1].append(a)
            else:
                groups.append([a])
        found = [sum(g) / len(g) for g in groups]
        assert len(found) == 1 + round(last_s / 1000), ("marks of time", found)
        return found

    def along(self, seconds):
        return float(np.interp(seconds, [1000.0 * i for i in range(len(self.times))], self.times))

    def _marks(self):
        rows = [h for h in np.arange(-3.0, 260.0, 0.5) if self.dot(-4, h) and self.dot(-7, h) and self.dot(-6, h)]
        groups = []
        for h in rows:
            if groups and h - groups[-1][-1] < 3:
                groups[-1].append(h)
            else:
                groups.append([h])
        return [sum(g) / len(g) for g in groups]

    def value(self, height):
        return self.at_zero + self.per * height

    def runs(self, along):
        """Black stretches of one column above the level axis: (lowest, highest)."""
        rows = np.flatnonzero(self.grid[5:, along + 20]) + 5
        if not len(rows):
            return []
        cuts = np.flatnonzero(np.diff(rows) > 1)
        return [(rows[i] / 2, rows[j] / 2) for i, j in zip(np.r_[0, cuts + 1], np.r_[cuts, len(rows) - 1])]

    def follow(self):
        """The curve's height in each column, and which columns show none (it runs on the axis or outside the panel).

        Specks are dropped first: spots with nothing else within 4 dots above and below or 1 beside them. What is left of a column is a level, thin, or an upright stroke, which the scan
        may have broken into pieces. Both count with the middle between their lowest and highest dot: for a stroke that is the mean of the two levels beside it.
        """
        end = int(self.times[-1]) - 1
        clean = self.grid[5:, 23:21 + end].copy()
        spots, many = label(binary_dilation(clean, np.ones((17, 3), bool)))
        size = np.bincount(spots.ravel(), minlength=many + 1)
        whole = int(clean.sum())
        clean &= size[spots] > 300
        self.dropped = whole - int(clean.sum())
        along = np.arange(3, 3 + clean.shape[1])
        seen = clean.any(axis=0)
        low = clean.argmax(axis=0) / 2 + 2.5
        high = (clean.shape[0] - 1 - clean[::-1].argmax(axis=0)) / 2 + 2.5
        heights = np.where(seen, (low + high) / 2, 0.0)
        for i in np.flatnonzero(~seen):
            # Gone past the edge that is nearer to the last place where it was seen.
            before = heights[i - 1] if i else 0.0
            heights[i] = 1.0 if before < self.top() / 2 else self.top()
        self.low, self.high = low, high
        return along, heights, [int(a) for a in along[~seen]]

    def top(self):
        return np.flatnonzero(self.grid[:, 20] | self.grid[:, 21])[-1] / 2

    def means(self):
        """Mean value in each of the 300 stretches of 10 s, and the seconds at which the curve is not inside the panel."""
        along, heights, outside = self.follow()
        fine = np.arange(0.25, 3000.0, 0.5)
        height = np.interp([self.along(s) for s in fine], along, heights)
        seconds = [float(np.interp(a, self.times, [1000.0 * i for i in range(len(self.times))])) for a in outside]
        return self.value(height.reshape(SAMPLES, -1).mean(axis=1)), seconds
