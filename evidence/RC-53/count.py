"""count.py wide100.jsonl: counts the hundred months again without FORL: mean, 95% interval (Student's t), settings that ran, ceilings, mornings without a plan."""
import json
import statistics
import sys

lines = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.startswith("{")]
*months, last = lines
assert [m["month"] for m in months] == list(range(months[0]["month"], months[0]["month"] + 100))
T = 1.98422  # Student's t, 97.5%, 99 degrees of freedom


def told(name, numbers):
    half = T * statistics.stdev(numbers) / len(numbers) ** 0.5
    print(f"{name}: {statistics.mean(numbers):,.0f} +- {half:,.0f}, {min(numbers):,} to {max(numbers):,}")
    return round(statistics.mean(numbers)), round(half)


menu, whole = ([m[side] for m in months] for side in ("menu", "list"))
more = told("the list earns more a month", [w["earned_usd"] - s["earned_usd"] for s, w in zip(menu, whole)])
higher = told("its ceiling is higher by", [w["most_usd"] - s["most_usd"] for s, w in zip(menu, whole)])
for name, side in (("menu", menu), ("list", whole)):
    told(f"earned with the {name}", [m["earned_usd"] for m in side])
    shares = [m["earned_usd"] / m["most_usd"] for m in side]
    print(f"  of its ceiling: {sum(m['earned_usd'] for m in side) / sum(m['most_usd'] for m in side):.4f}, best month {max(shares):.4f}, above it {sum(s > 1 for s in shares)} times")
    print(f"  mornings without a plan: {sum(m['unplanned'] for m in side)}; seconds for a month's plans: {statistics.mean(m['ms'] for m in side) / 1000:.1f}")
print("months with more:", sum(w["earned_usd"] > s["earned_usd"] for s, w in zip(menu, whole)))
hours, settings = {}, []
for month in months:
    settings.append(len(month["list_ran_hours"]))
    for setting, count in month["list_ran_hours"].items():
        hours[setting] = hours.get(setting, 0) + count
whole_hours = sum(hours.values())
for setting, count in sorted(hours.items(), key=lambda pair: -pair[1]):
    print(f"  {setting}: {count} hours, {count / whole_hours:.4f}, in {sum(setting in m['list_ran_hours'] for m in months)} months")
print("settings in one month:", min(settings), "to", max(settings))
told_there = (last["list_earns_more_usd"], last["give_or_take_usd"]), (last["ceiling_higher_usd"], last["ceiling_give_or_take_usd"])
print("FORL says", *told_there, "the same" if max(abs(a - b) for x, y in zip(told_there, (more, higher)) for a, b in zip(x, y)) <= 1 else "NOT the same")
