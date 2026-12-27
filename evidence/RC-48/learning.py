"""learning.py SEALED: what is it still worth to look at the lab, and what to have a model of the catalyst? Reads the lines of `refinery_month sealed`."""
import json
import math
import statistics
import sys

# Student's t for 95%, two sides, by the number of months less one.
T = {19: 2.093}

lines = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.startswith("{")]
rows = {(r["month"], r["manager"]): r for r in lines if "manager" in r}
catalyst = {r["month"]: r["catalyst"] for r in lines if "catalyst" in r}
months, managers = sorted(catalyst), list(dict.fromkeys(name for _, name in rows))
assert len(rows) == len(months) * len(managers)


def ahead(some, one, other):
    return [rows[m, one]["earned_usd"] - rows[m, other]["earned_usd"] for m in some]


PAIRS = [("learns the catalyst", "plans ahead"), ("learns the catalyst", "feels its way"), ("is told the catalyst", "learns the catalyst"), ("is told the catalyst", "plans ahead")]
print(f"all {len(months)} months, dollars a month, 95% interval")
for one, other in PAIRS:
    d = ahead(months, one, other)
    print(f"  {one} - {other}: {statistics.fmean(d):,.0f} ± {T[len(d) - 1] * statistics.stdev(d) / math.sqrt(len(d)):,.0f}")
for name, some in (("weak catalysts", [m for m in months if catalyst[m] < 0.82]), ("all other catalysts", [m for m in months if catalyst[m] >= 0.82])):
    print(f"{name}: {len(some)} months, activities {', '.join(str(a) for a in sorted({catalyst[m] for m in some}))}")
    for who in managers:
        # Each manager against its own ceiling: a setting of its own can raise it.
        share = sum(rows[m, who]["earned_usd"] for m in some) / sum(rows[m, who]["most_usd"] for m in some)
        print(f"  {who:21} {share:6.1%} of the ceilings, {statistics.fmean(rows[m, who]['wear_usd'] for m in some):8,.0f} dollars of catalyst a month beyond the usual")
    for one, other in PAIRS:
        d = ahead(some, one, other)
        print(f"  {one} - {other}: from {min(d):,} to {max(d):,}, mean {statistics.fmean(d):,.0f}")
