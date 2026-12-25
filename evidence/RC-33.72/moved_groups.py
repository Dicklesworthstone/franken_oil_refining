"""Which old numbers of the day file moved, by what the rule of RC-33.72 names and what it does not name.

    moved_groups.py OLD NEW
"""
import collections
import sys


def rows(path):
    found = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            cells = line.rstrip("\n").split("\t")
            if len(cells) == 7 and cells[0].isdigit():
                found[cells[0], cells[1], cells[2]] = cells[3]
    return found


old, new = rows(sys.argv[1]), rows(sys.argv[2])
moved = [key for key, value in old.items() if new.get(key) != value]
objects = collections.Counter(key[1] for key in moved)
named = ("BOILERS", "BURNERS.9", "feed.BOILERS", "STEAM", "HEADER", "feed.HEADER")
inside = {name: count for name, count in objects.items() if name.startswith(named)}
outside = {name: count for name, count in objects.items() if name not in inside}
print(f"{len(old)} old numbers, {len(moved)} moved: {sum(inside.values())} in what the rule names, {sum(outside.values())} elsewhere")
print("named:", dict(sorted(inside.items())))
print("elsewhere:", dict(sorted(outside.items())))
worst = collections.defaultdict(float)
for key in moved:
    if key[1] in outside:
        a, b = float(old[key]), float(new[key])
        worst[key[2]] = max(worst[key[2]], abs(a - b) / max(abs(a), abs(b)))
print("largest relative step elsewhere:", sorted(((value, name) for name, value in worst.items()), reverse=True)[:6])
