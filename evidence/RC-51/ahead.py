"""ahead.py SCRIPTS_PLANT: would a forecast have named a better day for the wash than the rule that forecasts nothing? Part of RC-51's evidence, no part of FORL.
Asked on day 0, 50 and 100 of the two later campaigns. From then on the inlets stay as they are, and the deposit grows
  law    by its own law, with the constant that the first campaign gave (scripts/plant/slow_reference.py), or
  first  as it did in the first campaign.
The day so foretold is judged on what the deposit really did (the paper's own readings of it, straight lines between them)."""
import json, sys
import numpy as np
sys.path.insert(0, sys.argv[1])
import slow_reference as s
rows = [l.split("\t") for l in open(s.PLANT / "slow_reference.tsv", encoding="utf-8").read().splitlines()[1:]]
t = {r[2]: float(r[3]) for r in rows if r[0] == "preheat"}
area, alpha, density = t["area_m2"], t["alpha"], t["density_kg_m3"]
seen = {}
for row in s.table("preheat_resistance.tsv"):
    seen.setdefault(row["period"], {})[int(row["days_after_start"])] = float(row["m2_k_kw"]) / 1e3
first, SPAN, worst = seen["E05-P1"], 420, {"law": [], "first": [], "rule": []}
for wash, price in ((55_300, 4.0), (55_300, 8.0), (150_000, 4.0), (150_000, 8.0)):
    k = 86.4 * price / .85
    for p in ("E05-P3", "E02-P2"):
        held = s.windows(p); last = int(max(held[-1][0], 0) + 25); start = seen[p][0]
        at = lambda d: [v for b, v in held if max(b, 0) <= d][-1]
        duty = lambda v, r: s.exchange(v, area / (1 / s.CLEAN + r))[0] / 1e6
        loss = lambda v, r: k * (duty(v, start) - duty(v, r))
        true = np.array([loss(at(d), np.interp(d + .5, list(seen[p]), list(seen[p].values()))) for d in range(last)])
        out = 5 * k * duty(at(0), start)
        average = lambda daily: (wash + out + np.cumsum(daily)) / (np.arange(1, len(daily) + 1) + 5)
        real = average(true); best = int(real.argmin()) + 1
        dearer = lambda day: 100 * (real[min(day, last) - 1] / real[best - 1] - 1)
        # the rule, on the same losses, asked at each 25 days
        ask = [d for d in range(25, last, 25) if true[d] >= real[d - 1]]
        rule = ask[0] if ask else last
        worst["rule"].append(dearer(rule)); line = {"wash": wash, "fuel": price, "campaign": p, "best": best, "rule": [rule, round(dearer(rule), 1)]}
        for asked in (0, 50, 100):
            v, r0 = at(asked), seen[p][asked]
            keep, s.windows = s.windows, lambda _: [(0, v)]
            marks = list(range(10, SPAN - asked + 1, 10)); grown = s.run(p, area, alpha, density, r0, marks); s.windows = keep
            days, r1 = list(first), list(first.values()); slope = (r1[-1] - r1[-3]) / 100
            like = lambda d: np.interp(d, days, r1) if d < 300 else r1[-1] + slope * (d - 300)
            paths = {"law": np.interp(np.arange(SPAN - asked) + .5, [0, *marks], [r0, *(grown[m] for m in marks)]), "first": [r0 + like(d + .5) - like(asked) for d in range(asked, SPAN)]}
            for name, path in paths.items():
                full = average(np.concatenate([true[:asked], [loss(v, r) for r in path]]))
                day = int(full[max(asked, 1) - 1:].argmin()) + max(asked, 1)
                worst[name].append(dearer(day)); line[f"{name} asked on {asked}"] = [day, round(dearer(day), 1)]
        print(json.dumps(line))
print(json.dumps({name: {"mean": round(float(np.mean(x)), 1), "worst": round(max(x), 1), "asked": len(x)} for name, x in worst.items()}))
