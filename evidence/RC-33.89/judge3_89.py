"""Judgment 3 of RC-33.89: only what may move moves.

Usage: judge3_89.py OLD_DAY NEW_DAY, from the root of the repository, two state files (.tsv). The lists are the rule's own, word for word. Exit 0 only if
compare_runs.py lets the pair pass and the gross heat of all fires stays the same within 1e-9 in each of the 24 hours.
"""

import collections
import json
import math
import subprocess
import sys

FREE = ["BOILERS*", "BURNERS.0", "BURNERS.9", "COLD*", "COOLING*", "PUMPS*", "STEAM*", "TURBINE*", "TOWER/heater", "TOWERFIRE", "TOWERFIRE.0",
        "feed.BOILERS-air", "feed.TOWERFIRE-air"]
HAIR = ["BURNERS.*", "*FIRE", "*FIRE.0", "REFORMERFIRE*", "*/heater*", "NAPHTHATREATER/reboiler"]


def fires(path):
    """The gross heat of all fires in J, by hour, and how many there are."""
    heats = collections.defaultdict(list)
    with open(path, encoding="utf-8") as day:
        for line in day:
            cells = line.rstrip("\n").split("\t")
            if len(cells) == 7 and cells[0].isdigit() and cells[2] == "gross_heat" and "/" in cells[1] and not cells[1].startswith("BORDER"):
                heats[int(cells[0]) // 3600].append((cells[1], float(cells[3])))
    return heats


def main(old, new):
    done = subprocess.run([sys.executable, "-I", "-B", "scripts/plant/compare_runs.py", old, new, "--shared", "--complete", "--but", *FREE, "--hair", *HAIR],
                          capture_output=True, text=True)
    lines = done.stdout.splitlines()
    refused = [line for line in lines[:-1] if '"ok": false' in line]
    print(f"compare_runs.py ended with {done.returncode}, {len(refused)} numbers refused")
    print("\n".join(line[:300] for line in refused[:10]))
    print(lines[-1][:1500] if lines else done.stderr[-800:])
    before, now = fires(old), fires(new)
    names = {tuple(sorted(name for name, _ in row)) for row in [*before.values(), *now.values()]}
    apart = [abs(math.fsum(j for _, j in now[hour]) / math.fsum(j for _, j in before[hour]) - 1) for hour in sorted(before)]
    sound = len(names) == 1 and len(before) == len(now) == 24 and len(next(iter(names))) == 12
    print(f"{len(before)} hours, {len(next(iter(names)))} fires: {', '.join(next(iter(names)))}")
    print(f"gross heat of all fires: at most {max(apart):.2e} of itself apart, 1e-9 allowed")
    holds = done.returncode == 0 and sound and max(apart) <= 1e-9
    print(json.dumps({"judgment": 3, "holds": holds}))
    return 0 if holds else 1


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
