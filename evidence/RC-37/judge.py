"""judge.py HEAT.tsv SETTINGS.jsonl: the rule of rule.md, and a stricter question that it does not ask: against the best manager that knows nothing.

The other products of a setting are taken from the usual activity and temperature: heat.tsv has only the diesel's tons."""
import json, math, sys
USD = {"lpg": 450, "gasoline": 700, "kerosene": 740, "diesel": 710, "coker-naphtha": 520, "heavy-oil": 430, "coke": 90}
LIMIT, SHARE = 2000.0, 3
# One charge: 52 t (Bandar Abbas) at 11.3 USD/lb (PNNL-33622, table 4). A cycle is the 30 F between 680 and 710 F of the 2011 diesel unit.
charge = 52_000 / 0.45359237 * 11.3
month = charge * 1.1 / 30
per_k = math.log(5.6 / 1.1) / (14 / 1.8)
heat_usd = lambda dt: month / 720 * math.exp(per_k * dt)
print(f"a charge {charge / 1e6:.2f} M USD, {month / 720:.0f} USD/h as usual, times {math.exp(per_k):.3f} for each K;", {dt: round(heat_usd(dt)) for dt in (-10, -6, -3, 0, 3, 6, 9, 12)})
tons = {}
for line in open(sys.argv[2]):
    if line.startswith('{"setting"'):
        d = json.loads(line)
        if "refused" not in d: tons[d["setting"]] = d["tons_an_hour"]
rows = {}
for line in open(sys.argv[1]):
    f = line.rstrip("\n").split("\t")
    if len(f) < 4 or not f[0].isdigit(): continue
    a, dt, s = int(f[0]), int(f[1]), f[2]
    rows.setdefault(a, {})[(dt, s)] = None if f[3].startswith("REFUSED") else (float(f[3]), float(f[4]))
def worth(a, choice):
    """USD an hour beside the usual setting's products without diesel; None if the refinery refuses."""
    got = rows[a].get(choice)
    if got is None: return None
    dt, s = choice; ppm, diesel = got
    if s not in tons: return None
    rest = sum(USD[k] * v for k, v in tons[s].items() if k != "diesel")
    return rest + diesel * (USD["diesel"] if ppm <= LIMIT else USD["heavy-oil"]) - heat_usd(dt)
known = {a: max((w, c) for c in rows[a] if (w := worth(a, c)) is not None) for a in rows}
print("best if known:", {a: (c, round(w - known[100][0])) for a, (w, c) in known.items()})
believed = known[100][1]
def loss(a, choice, else_=(-6, "1000/1000/1000")):
    w = worth(a, choice)
    if w is None: w = worth(a, else_)  # refused: the refinery keeps what runs under each catalyst, 6 K cooler
    return known[a][0] - w
print("believes in 100%:", believed, {a: round(loss(a, believed)) for a in rows}, "mean", round(sum(loss(a, believed) for a in rows) / len(rows)))
blind = sorted((sum(loss(a, c) for a in rows) / len(rows), c) for c in rows[100])
print("best without knowing:", [(round(l), c, {a: round(loss(a, c)) for a in rows}) for l, c in blind[:3]])
