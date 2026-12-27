"""pairs.py READINGS.tsv: 126 pairs of price and campaign. How much dearer than the best day is the rule's day? If it never speaks, it is the last day."""
import sys
sys.path.insert(0, sys.path[0]); import second as s
spoke, silent, worst = 0, 0, (0, None)
for p in ("E05-P1", "E05-P3", "E02-P2"):
    read = s.rows(sys.argv[1], p); ua = s.coefficient(read[0]); clean = [s.would(r, ua) for r in read]
    s.would = lambda r, _, known={r["day"]: c for r, c in zip(read, clean)}: known[r["day"]]  # the same for every price
    for wash in (20e3, 40e3, 55.3e3, 80e3, 120e3, 200e3, 300e3):
        for fuel in (1, 2, 4, 6, 9, 12):
            r, _ = s.study(sys.argv[1], p, wash, fuel, 0.85, 1.0, 5)
            cost = r["said_cost"] if r["said"] else r["end_cost"]
            spoke, silent = spoke + bool(r["said"]), silent + (not r["said"])
            worst = max(worst, (cost / r["best_cost"] - 1, (p, wash, fuel, r["said"], r["best"])), key=lambda x: x[0])
    import importlib; importlib.reload(s)
print(spoke, "days named,", silent, "times no wash; at worst %.2f in 100 dearer than the best day" % (100 * worst[0]), worst[1])
