"""Judgment 8 of RC-33.83: which rows of the day moved, came or went. Usage: moved83.py OLD NEW (.tsv or .tsv.gz). Exit 0 if only the named ones moved and none went."""
import gzip
import sys
from collections import Counter

MAY = {("PUMPS", "power"), ("TURBINE", "power_after_pumps"), ("TURBINE", "power_after_fans")}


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


def allowed(place, quantity):
    return (place, quantity) in MAY or place in ("COOLING", "PUMPS/cooling-water") or place.startswith("COOLING/")


(old, old_heads), (new, new_heads) = read(sys.argv[1]), read(sys.argv[2])
assert len(old) > 200_000 and len(new) > 200_000, (len(old), len(new))
shared = old.keys() & new.keys()
moved = [name for name in shared if old[name] != new[name]]
wrong = sorted({name[1:] for name in moved if not allowed(*name[1:])})
gone, come = Counter(name[1:] for name in old.keys() - new.keys()), Counter(name[1:] for name in new.keys() - old.keys())
print(f"{len(old)} rows before, {len(new)} now, {len(shared)} shared; {len(moved)} moved, in {len({name[1] for name in moved})} places")
for place, count in sorted(Counter(name[1] for name in moved).items()):
    print(f"  moved {place}: {count} rows in {sorted({name[2] for name in moved if name[1] == place})}")
print("gone:", dict(gone))
print(f"come: {sum(come.values())} rows, {len(come)} names:", " ".join(f"{place}|{quantity}" for place, quantity in sorted(come)))
print("other header lines:", sorted(set(old_heads) ^ set(new_heads))[:12])
print("moved without leave:", wrong[:12])
print("MOVED_OK" if not wrong and not gone else "MOVED_BAD")
sys.exit(int(bool(wrong or gone)))
