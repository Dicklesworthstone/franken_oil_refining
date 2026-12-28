"""count.py TRIAL SEED: counts again, without FORL, how many worths of a trial of RC-47 lie inside their range.

Each parcel from 1 to 200 has to be there once, each slice has to name the seed and its own parcels, and a parcel without a worth or a range counts as outside.
Beside it, how many each of the two widths would have held: 1.645 spreads to each side in the first trial, 1.871 in the second."""
import json
import statistics
import sys

PARCELS, WIDTHS = 200, (1.645, 1.871)
path, seed = sys.argv[1], int(sys.argv[2])
width = WIDTHS["second" in path]
found, drawn, told = {}, [], 0
for line in open(path, encoding="utf-8"):
    if not line.startswith("{"):
        continue
    one = json.loads(line)
    if "judged" not in one:
        if one["parcel"] in found:
            sys.exit(f"parcel {one['parcel']} stands twice")
        found[one["parcel"]] = one
        drawn.append(one["parcel"])
        continue
    if (one["seed"], one["parcels"]) != (seed, PARCELS) or one["judged"] != [drawn[0], drawn[-1]]:
        sys.exit("a slice of another trial")
    told, drawn = told + one["inside"], []
if sorted(found) != list(range(1, PARCELS + 1)) or drawn:
    sys.exit(f"{PARCELS - len(found)} parcels are missing, or a slice has no end")

below = above = none = 0
held, halves, wrong, ways, parts = [0, 0], [], [], {}, {}
for number, one in sorted(found.items()):
    ways[one["ways"]] = ways.get(one["ways"], 0) + 1
    parts[one["parts"]] = parts.get(one["parts"], 0) + 1
    if isinstance(one["range"], str) or isinstance(one["worth"], str):
        none += 1
        print(f"parcel {number} has no worth or no range: {one['worth'] if isinstance(one['worth'], str) else one['range']}")
        inside = False
    else:
        low, high = one["range"]
        halves.append((high - low) / 2)
        below += one["worth"] < low
        above += one["worth"] > high
        inside = low <= one["worth"] <= high
        for at, other in enumerate(WIDTHS):
            held[at] += abs(one["worth"] - (low + high) / 2) <= (high - low) / 2 * other / width
    if inside != one["inside"]:
        wrong.append(number)
inside = PARCELS - below - above - none
print(f"{inside} of {PARCELS} inside their range; {below} below, {above} above, {none} without a worth or a range")
print(f"a width of {WIDTHS[0]} holds {held[0]}, a width of {WIDTHS[1]} holds {held[1]}")
print(f"half widths: {min(halves):.2f} to {max(halves):.2f} USD a barrel, median {statistics.median(halves):.2f}")
offs = [one["worth"] - one["paper"] for one in found.values() if not isinstance(one["worth"], str) and not isinstance(one["paper"], str)]
print(f"worth less what the papers say: mean {statistics.mean(offs):+.2f}, spread {statistics.pstdev(offs):.2f}, {min(offs):+.2f} to {max(offs):+.2f}")
print("ways that a cargo leaves:", ", ".join(f"{count} in {times}" for count, times in sorted(ways.items())))
print("yields in parts of:", ", ".join(f"{count} in {times}" for count, times in sorted(parts.items(), reverse=True)))
if wrong or told != inside:
    sys.exit(f"FORL counted otherwise: {told}, parcels {wrong}")
print("FORL counted the same")
print("the rule asks for 170 to 190:", "PASSED" if 170 <= inside <= 190 else "FAILED")
