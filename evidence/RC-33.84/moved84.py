"""Which rows of a day moved, and how far. Usage: moved84.py OLD NEW [N]. Hour 0 has to stay as it was, to the last digit."""
import gzip
import sys
from collections import defaultdict


def read(path):
    opener = gzip.open if path.endswith(".gz") else open
    rows, heads = {}, []
    with opener(path, "rt", encoding="utf-8") as file:
        for line in file:
            cells = line.rstrip("\n").split("\t")
            if cells[0].isdigit():
                rows[cells[0], cells[1], cells[2]] = tuple(cells[3:])
            else:
                heads.append(line.rstrip("\n"))
    return rows, heads


(old, old_heads), (new, new_heads) = read(sys.argv[1]), read(sys.argv[2])
shown = int(sys.argv[3]) if len(sys.argv) > 3 else 40
print(len(old), "rows before,", len(new), "now; gone", len(old.keys() - new.keys()), "new", len(new.keys() - old.keys()), "header lines that differ", len(set(old_heads) ^ set(new_heads)))
largest = defaultdict(float)
for (_, _, quantity), cells in old.items():
    try:
        largest[quantity] = max(largest[quantity], abs(float(cells[0])))
    except ValueError:
        pass
moved, by, first = 0, defaultdict(lambda: [0.0, 0, None]), 0
for name in old.keys() & new.keys():
    if old[name] == new[name]:
        continue
    moved += 1
    first += name[0] == "0"
    try:
        a, b = float(old[name][0]), float(new[name][0])
        gap = abs(a - b) / max(abs(a), 1e-6 * largest[name[2]], 1e-300)
    except ValueError:
        gap, a, b = float("inf"), old[name][0], new[name][0]
    unit = name[1].split("/")[0]
    entry = by[unit]
    entry[1] += 1
    if gap >= entry[0]:
        by[unit] = [gap, entry[1], (name, a, b)]
print(moved, "rows moved,", first, "of them in hour 0")
for unit, (gap, count, what) in sorted(by.items(), key=lambda e: -e[1][0])[:shown]:
    print(f"{unit:22} {count:7} rows, at most {gap:.2e}: {what}")
