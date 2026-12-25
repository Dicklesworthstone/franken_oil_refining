"""Which old numbers of the day file moved, by what the rule of RC-33.73 names (the steam of the seven reboilers and what is left over) and the rest.

    moved_steam.py OLD NEW
"""
import collections
import sys


def rows(path):
    found = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            cells = line.rstrip("\n").split("\t")
            if len(cells) == 7 and cells[0].isdigit():
                found[cells[0], cells[1], cells[2]] = cells[3:]
    return found


def named(key):
    _, thing, quantity = key
    return key[1:] == ("STEAM", "left_over") or (thing.startswith("STEAM/to.") and thing.endswith("-reboiler") and quantity == "steam")


old, new = rows(sys.argv[1]), rows(sys.argv[2])
gone = [key for key in old if key not in new]
moved = [key for key, cells in old.items() if key in new and new[key][0] != cells[0]]
inside = collections.Counter(key[1:] for key in moved if named(key))
outside = collections.Counter(key[1:] for key in moved if not named(key))
labels = collections.Counter(key[1:] for key, cells in old.items() if key in new and new[key][1:] != cells[1:])
print(f"{len(old)} old numbers, {len(moved)} moved: {sum(inside.values())} in what the rule names, {sum(outside.values())} elsewhere")
print("named:", {" ".join(key): count for key, count in sorted(inside.items())})
print("elsewhere:", {" ".join(key): count for key, count in sorted(outside.items())})
print(f"{len(gone)} old numbers are gone, {len(new) - len(old) + len(gone)} are new; unit, level or source changed at {sum(labels.values())}")
print("gone:", {" ".join(key): count for key, count in sorted(collections.Counter(key[1:] for key in gone).items())})
print("other source:", {" ".join(key): count for key, count in sorted(labels.items())})
