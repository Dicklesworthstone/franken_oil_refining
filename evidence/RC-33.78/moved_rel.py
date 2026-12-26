"""Two days of the refinery, number by number: python3 moved_rel.py OLD NEW [LIMIT]

Rows that came, went or changed their unit, level or source, and how far the greatest move is, as a part of the number. Exit 0 only if no row went or
changed its words and no move is above LIMIT (1e-12). A NaN counts as a move without end.
"""
import collections
import gzip
import math
import sys


def read(path):
    rows, names = {}, []
    with (gzip.open if path.endswith(".gz") else open)(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            cells = line.rstrip("\n").split("\t")
            if not cells[0].isdigit():
                continue
            key = tuple(cells[:3])
            if key in rows:
                sys.exit(f"{key} stands twice in {path}")
            rows[key] = cells[3:]
    return rows


old, new = read(sys.argv[1]), read(sys.argv[2])
limit = float(sys.argv[3]) if len(sys.argv) > 3 else 1e-12
gone, came = old.keys() - new.keys(), new.keys() - old.keys()
moved, words, sizes = collections.Counter(), [], []
for key in old.keys() & new.keys():
    one, two = old[key], new[key]
    if one[1:] != two[1:] or (one[0] == "") != (two[0] == ""):
        words.append(key)
    elif one[0] != two[0]:
        a, b = float(one[0]), float(two[0])
        size = 0.0 if a == b else abs(a - b) / max(abs(a), abs(b))
        sizes.append((size if size >= 0.0 else math.inf, *key, one[0], two[0]))
        moved[key[1], key[2]] += 1
sizes.sort(reverse=True)
print(f"old {len(old)} new {len(new)} gone {len(gone)} came {len(came)} other words {len(words)} moved {len(sizes)} hours {len({row[1] for row in sizes})}")
if sizes:
    print(f"greatest move {sizes[0][0]:.2e} of the number, at {' '.join(sizes[0][2:4])} in second {sizes[0][1]}: {sizes[0][4]} {sizes[0][5]}")
for (place, quantity), count in sorted(moved.items()):
    print(f"  {place} {quantity}: {count}")
good = bool(old) and not gone and not words and not (sizes and not sizes[0][0] <= limit)
print(f"every older number is there and moved by no more than {limit:g} of itself" if good else "more moved than that")
sys.exit(int(not good))
