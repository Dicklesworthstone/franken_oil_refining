"""The farthest share of Merey at each setting of the month, and what refuses behind it. Usage: farthest84.py TABLE, as `crude_choice 10` prints it.

A setting's farthest share is the last one before its first refusal. Exit 1 if a share behind it settles again below 400 thousandths, or if a refusal has
no code."""
import re
import sys
from collections import defaultdict

runs = defaultdict(dict)
for line in open(sys.argv[1], encoding="utf-8").read().splitlines()[1:]:
    cells = line.split("\t")
    runs["/".join(cells[1:4])].setdefault(int(cells[0]), {})[cells[4]] = (cells[5], cells[6])
wrong, moved = 0, []
for setting, shares in runs.items():
    ended = [share for share in sorted(shares) if "refused" in shares[share]]
    settled = [share for share in sorted(shares) if "refused" not in shares[share]]
    first = ended[0]
    code, words = shares[first]["refused"]
    named = re.search(r'unit: UnitId\("refinery/([^"]+)"\).*variable: "([^"]+)", value: ([^,]+), supported: (\[[^\]]+\])', words)
    told = f"{named[1]}: {named[2]} {float(named[3]):.4f} outside {named[4]}" if named else words[:160]
    late = [share for share in settled if share > first]
    moved += [f"{share} at {setting}" for share in settled if float(shares[share]["beside"][0]) > 0]
    wrong += len(late) + sum(float(shares[share]["refused"][0]) == 0 for share in ended)
    print(f"farthest {setting}: {max(share for share in settled if share < first)} thousandths; {first} ends with code {float(code):.0f}, {told}" + (f"; SETTLES AGAIN at {late}" if late else ""))
print(f"{sum(len(shares) for shares in runs.values())} runs, the splitter moved in {len(moved)}: {', '.join(moved) or 'nowhere'}")
sys.exit(int(wrong > 0))
