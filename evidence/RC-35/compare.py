"""compare.py [--json OUT] FILE...: what the planner earns beside the simple managers and beside the ceiling, from the lines of `refinery_month MONTHS DAYS FIRST`.

Prints a Markdown table and the mean lead over the best simple manager with its 95% interval (paired by month, Student's t). The best simple manager is
the one with the highest mean over the same months, which is harder on the planner than any that was named beforehand."""
import json
import math
import statistics
import sys


def t95(freedom):
    """Student's t for a two-sided 95% interval: Cornish-Fisher from the normal, right to 0.001 from 10 on."""
    z = 1.959963984540054
    g = [(z**3 + z) / 4, (5 * z**5 + 16 * z**3 + 3 * z) / 96, (3 * z**7 + 19 * z**5 + 17 * z**3 - 15 * z) / 384]
    return z + sum(g[i] / freedom ** (i + 1) for i in range(3))


def interval(values):
    mean = statistics.fmean(values)
    return mean, t95(len(values) - 1) * statistics.stdev(values) / math.sqrt(len(values))


args = sys.argv[1:]
to = args[1] if args[0] == "--json" else None
rows = {}
for name in args[2:] if to else args:
    for line in open(name):
        if line.startswith('{"month"'):
            r = json.loads(line)
            key = (r["month"], r["manager"])
            assert key not in rows, f"{key} stands there twice"
            rows[key] = r
months = sorted({m for m, _ in rows})
managers = list(dict.fromkeys(k for _, k in rows))
assert len(rows) == len(months) * len(managers), "a month lacks a manager"
assert len(months) > 10, "too few months for an interval"
bad = [k for k, r in rows.items() if r["missing_nmol"] or r["missing_j"] or r["earned_usd"] > r["most_usd"]]
assert not bad, f"books or bound broken: {bad[:5]}"
earned = {k: [rows[m, k]["earned_usd"] / 1e6 for m in months] for k in managers}
most = {k: [rows[m, k]["most_usd"] / 1e6 for m in months] for k in managers}
print(f"{len(months)} months, {months[0]} to {months[-1]}, million made-up dollars")
print("| Manager | Earned, mean | Share of the ceiling | Worst month | Best month | Settings changed | Refused |")
print("|---|---|---|---|---|---|---|")
for k in managers:
    e = earned[k]
    share = sum(e) / sum(most[k])
    count = [sum(rows[m, k][f] for m in months) for f in ("changes", "refused")]
    print(f"| {k} | {statistics.fmean(e):.3f} | {100 * share:.1f}% | {min(e):.3f} | {max(e):.3f} | {count[0]} | {count[1]} |")
planner = "plans ahead"
cheat = "cheats and knows all"
simple = [k for k in managers if k not in (planner, cheat, "you")]
best = max(simple, key=lambda k: statistics.fmean(earned[k]))
for other in simple:
    mean, half = interval([a - b for a, b in zip(earned[planner], earned[other])])
    wins = sum(a > b for a, b in zip(earned[planner], earned[other]))
    print(f"{planner} less {other}{' (best simple manager)' if other == best else ''}: {mean:+.3f} [{mean - half:+.3f}, {mean + half:+.3f}], ahead in {wins} of {len(months)}")
for who, above, below in ((f"{cheat} less {planner}", earned[cheat], earned[planner]), (f"ceiling less {cheat}", most[cheat], earned[cheat])):
    mean, half = interval([a - b for a, b in zip(above, below)])
    print(f"{who}: {mean:+.3f} [{mean - half:+.3f}, {mean + half:+.3f}]")
near = sorted((a / b, m) for a, b, m in zip(earned[cheat], most[cheat], months))
print(f"{cheat}: share of the ceiling by month: median {100 * near[len(near) // 2][0]:.1f}%, most {100 * near[-1][0]:.1f}%, least {100 * near[0][0]:.1f}% in month {near[0][1]}")
if to:
    mean, half = interval([a - b for a, b in zip(earned[planner], earned[best])])
    numbers = {
        "months": len(months),
        "best": best,
        "earned": {k: statistics.fmean(earned[k]) for k in managers},
        "share": {k: 100 * sum(earned[k]) / sum(most[k]) for k in managers},
        "lead": [mean, mean - half, mean + half],
        "near": {"median": 100 * near[len(near) // 2][0], "least": 100 * near[0][0], "month": near[0][1], "loose": sum(share < 0.9 for share, _ in near)},
    }
    json.dump(numbers, open(to, "w"), indent=1)
