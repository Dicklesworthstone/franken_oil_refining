"""again.py first.jsonl first_again.jsonl: the same hundred months with the long list, before and after the planner told near settings apart. Student's t, 95%."""
import json
import statistics
import sys

first, again = ({m["month"]: m for m in map(json.loads, (line for line in open(f, encoding="utf-8") if '"month":' in line))} for f in sys.argv[1:])
assert sorted(first) == sorted(again) and len(first) == 100
assert all(first[m]["menu"][k] == again[m]["menu"][k] for m in first for k in ("earned_usd", "most_usd")), "the menu's months differ"
apart = [again[m]["list"]["earned_usd"] - first[m]["list"]["earned_usd"] for m in first]
half = 1.98422 * statistics.stdev(apart) / len(apart) ** 0.5
print("with the menu every month is the same")
print(f"with the list the later planner earns {statistics.mean(apart):,.0f} +- {half:,.0f} more a month, {min(apart):,} to {max(apart):,}, more in {sum(a > 0 for a in apart)} months")
print(f"ceilings with the list: {sum(first[m]['list']['most_usd'] == again[m]['list']['most_usd'] for m in first)} the same")
