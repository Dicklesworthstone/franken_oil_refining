"""second37.py FIRST.jsonl SECOND.jsonl: the same hundred sealed months, first with the stamped forecast's program and then with the stronger rival.
Prints what the notes need: who changed, the differences with their intervals, and the lead over the rival by catalyst."""
import json, math, statistics, sys

def t95(f):
    z = 1.959963984540054
    g = [(z**3 + z) / 4, (5 * z**5 + 16 * z**3 + 3 * z) / 96, (3 * z**7 + 19 * z**5 + 17 * z**3 - 15 * z) / 384]
    return z + sum(g[i] / f ** (i + 1) for i in range(3))

def load(name):
    rows, kind = {}, {}
    for line in open(name):
        if line.startswith("{"):
            r = json.loads(line)
            if "manager" in r:
                rows[r["month"], r["manager"]] = r
            elif "catalyst" in r:
                kind[r["month"]] = r["catalyst"]
    return rows, kind

(a, ka), (b, kb) = load(sys.argv[1]), load(sys.argv[2])
assert ka == kb and a.keys() == b.keys() and len(a) == 600
assert all(r["missing_nmol"] == r["missing_j"] == r["unplanned"] == 0 and r["earned_usd"] <= r["most_usd"] for r in b.values())
months = sorted(ka)
for who in dict.fromkeys(w for _, w in a):
    moved = [m for m in months if a[m, who]["earned_usd"] != b[m, who]["earned_usd"]]
    print(f"{who}: earned something else in {len(moved)} months; mean {statistics.fmean(a[m, who]['earned_usd'] for m in months)/1e6:.3f} -> {statistics.fmean(b[m, who]['earned_usd'] for m in months)/1e6:.3f}, "
          f"share {100*sum(b[m, who]['earned_usd'] for m in months)/sum(b[m, who]['most_usd'] for m in months):.1f}%, refused {sum(b[m, who]['refused'] for m in months)}")
L, F, B, T = "learns the catalyst", "feels its way", "plans ahead", "is told the catalyst"
def less(rows, one, other, only=None):
    d = [(rows[m, one]["earned_usd"] - rows[m, other]["earned_usd"]) / 1e6 for m in months if only is None or ka[m] == only]
    half = t95(len(d) - 1) * statistics.stdev(d) / math.sqrt(len(d)) if len(d) > 1 else float("nan")
    return f"{statistics.fmean(d):+.3f} [{statistics.fmean(d)-half:+.3f}, {statistics.fmean(d)+half:+.3f}] ahead {sum(x > 0 for x in d)} behind {sum(x < 0 for x in d)} of {len(d)}"
for one, other in ((L, F), (L, B), (T, L), (F, B)):
    print(f"{one} less {other}: first {less(a, one, other)}; second {less(b, one, other)}")
for k in sorted(set(ka.values())):
    print(f"catalyst {k}: learns less feels, second {less(b, L, F, k)}")
