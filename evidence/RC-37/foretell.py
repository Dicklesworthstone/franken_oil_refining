"""foretell.py [CATALYSTS]: what each planner should earn in a sealed month beside the one that is told, from the measured tables only.

CATALYSTS holds the lines of `refinery_month sealed check N` for the months to be played. Without it each of the nine counts the same.
"""
import json, math, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
S = json.load
CENTS = {"lpg": 450, "gasoline": 700, "kerosene": 740, "diesel": 710, "coker-naphtha": 520, "heavy-oil": 430, "coke": 90}
T, E, LIMIT, HOURS = 618.15, 11144.4, 2000.0, 24
NINE = [1.0, 1.39, 1.35, 0.75, 0.79, 1.46, 1.19, 1.34, 1.33]
# How much hotter than usual the book's refinery still runs under a setting, K: read off active.tsv, where more activity stands for heat.
# The three gentler ones still run 11 K hotter, the most that can be asked for.
UPPER = {"1000/1000/1000": 7.0, "850/1000/1000": 11.0, "1000/920/1000": 11.0, "1000/1000/850": 11.0, "1000/1030/1000": 2.5, "1100/1000/1000": 1.6,
         "1150/960/1000": 4.5, "1200/950/1000": 1.6}
MOST = 11


def find(*names):
    return next(p for p in (HERE / n for n in names) if p.exists())


def shift(activity):
    """Kelvins by which this catalyst behaves hotter than the book's."""
    return 1 / (1 / T - math.log(activity) / E) - T


def wear(k):
    return 1_295_434 / (30 / 1.1 * 730.5) * ((5.6 / 1.1) ** (k / (14 / 1.8)) - 1)


makes = {}
for line in open(find("settings.jsonl", "../month/from-b/settings.jsonl")):
    if line.startswith("{"):
        row = json.loads(line)
        if "tons_an_hour" in row:
            makes[row["setting"]] = row["tons_an_hour"]


# What the diesel of each setting holds with the book's catalyst at the usual inlet, ppm.
BOOK = {row[1]: float(row[2]) for row in (line.split("\t") for line in open(find("active.tsv", "evidence/active.tsv"))) if row[0] == "100"}


# How that changes with a catalyst that behaves like the book's so many kelvins hotter, as a logarithm: measured at several inlets with
# 75% and 100% of the book's activity. The two are up to 2% apart. A weak catalyst goes by the first, the others by the second. (With 135% this
# setting ran at one inlet only: 1,828 ppm, where the second curve says 1,820.)
CURVES = {75: [], 100: []}
for row in (line.split("\t") for line in open(find("heat.tsv", "evidence/heat.tsv"))):
    if row[0] in ("75", "100") and row[2] == "1200/950/1000" and not row[3].startswith("REFUSED"):
        x = shift(float(row[0]) / 100) + float(row[1])
        CURVES[int(row[0])].append((x, math.log(float(row[3]) / BOOK[row[2]])))


def bends(activity, x):
    """That logarithm, straight between two points and beyond the last."""
    curve = sorted(CURVES[75 if activity < 0.9 else 100])
    k = next((k for k in range(1, len(curve) - 1) if x < curve[k][0]), len(curve) - 1)
    (a, low), (b, high) = curve[k - 1], curve[k]
    return low + (high - low) * (x - a) / (b - a)


def sulfur(setting, activity, k):
    """ppm in the diesel at an inlet k kelvins hotter than usual."""
    return BOOK[setting] * math.exp(bends(activity, shift(activity) + k))


def worth(setting, good):
    tons = dict(makes[setting])
    if not good:
        tons["heavy-oil"] += tons.pop("diesel")
    return sum(CENTS[name] * t for name, t in tons.items())


# The planner that learns reckons with one slope, that of the book between the month's opening and the usual inlet.
slope = bends(1, -7) / 7


def hour(setting, activity, k):
    """Dollars an hour at an inlet k kelvins hotter than usual. None if the refinery refuses."""
    if shift(activity) + k > UPPER[setting]:
        return None
    return worth(setting, sulfur(setting, activity, k) <= LIMIT) - wear(k)


def month(activity, choose, days=30):
    """`choose` gets yesterday's inlet and sulfur and gives today's. Every day it asks for the best setting that was not refused yet at this inlet."""
    total = 0.0
    now, k, ppm = "1000/1000/1000", -7, None
    ask, barred = 0, set()
    for _ in range(days):
        ask = choose(ask, k, ppm, BOOK[now])
        open_ = [(name, ask) for name in UPPER if (name, ask) not in barred]
        if not open_ or (len(open_) < len(UPPER) and (ppm is None or ppm <= LIMIT)):
            open_.append((now, k))
        want = max(open_, key=lambda one: worth(one[0], True))
        if hour(want[0], activity, want[1]) is None:
            barred.add(want)
        else:
            now, k = want
        total += HOURS * hour(now, activity, k)
        ppm = sulfur(now, activity, k)
    return total


def book(ask, k, ppm, usual):
    return 0


def steps(ask, k, ppm, usual):
    if ppm is None:
        return 0
    if k != ask:
        return max(min(ask, k) - 3, -MOST)
    return min(k + 3, MOST) if ppm > LIMIT else max(k - 3, -MOST) if ppm < 1700 else k


def fits(ask, k, ppm, usual):
    return 0 if ppm is None else max(-MOST, min(MOST, round(k + math.log(ppm / usual) / slope)))


catalysts = [json.loads(line)["catalyst"] for line in open(sys.argv[1]) if line.startswith("{")] if len(sys.argv) > 1 else NINE
sums = {"believes": [], "steps": [], "learns": [], "told": []}
for a in catalysts:
    ideal = max(-MOST, min(MOST, round(-shift(a))))
    for name, choose in [("believes", book), ("steps", steps), ("learns", fits), ("told", lambda *_: ideal)]:
        sums[name].append(month(a, choose))
if len(sys.argv) == 1:
    for i, a in enumerate(catalysts):
        print(f"{a:.2f}: like the book's {shift(a):+5.1f} K hotter; below the told one, thousand USD a month:", {n: round((sums['told'][i] - v[i]) / 1e3) for n, v in sums.items()})
n = len(catalysts)
for one, other in [("learns", "believes"), ("learns", "steps"), ("told", "learns")]:
    d = [(a - b) / 1e6 for a, b in zip(sums[one], sums[other])]
    m = sum(d) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(n - 1, 1))
    print(f"{one} over {other}: {m:.2f} million USD a month, standard error {sd / math.sqrt(n):.2f} over {n}")
