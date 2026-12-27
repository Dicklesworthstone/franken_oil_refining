"""weigh.py FILE...: which cause weighs most between plan and actual, from the lines of `refinery_month [sealed] closes`. One table for each file."""
import json
import statistics
import sys

CAUSES = ("price", "yield", "volume", "timing")
for name in sys.argv[1:]:
    rows = {}
    for line in open(name):
        if line.startswith('{"month"'):
            r = json.loads(line)
            if "planned_usd" in r:
                rows[r["month"], r["closes"]] = r
    for who in dict.fromkeys(who for _, who in rows):
        mine = [r for (_, w), r in rows.items() if w == who]
        gap = [r["earned_usd"] - r["planned_usd"] for r in mine]
        print(f"{name.rsplit('/', 1)[-1]}: {who}, {len(mine)} months, planned {statistics.fmean(r['planned_usd'] for r in mine)/1e6:.2f}, earned {statistics.fmean(r['earned_usd'] for r in mine)/1e6:.2f}, "
              f"apart {statistics.fmean(gap)/1e6:+.2f}, by size {statistics.fmean(map(abs, gap))/1e6:.2f} (million USD a month)")
        parts = {c: [r[f"{c}_usd"] for r in mine] for c in CAUSES} | {"wear": [-r["wear_usd"] for r in mine]}
        first = [max(parts, key=lambda c: abs(parts[c][k])) for k in range(len(mine))]
        for c, v in parts.items():
            wide = [r[f"{c}_range_usd"][1] - r[f"{c}_range_usd"][0] for r in mine] if c != "wear" else [0]
            print(f"  {c:7s} mean {statistics.fmean(v)/1e6:+7.3f}  by size {statistics.fmean(map(abs, v))/1e6:6.3f}  weighs most in {first.count(c):3d} months  range over the orders {statistics.fmean(wide)/1e6:.3f}, widest {max(wide)/1e6:.3f}")
