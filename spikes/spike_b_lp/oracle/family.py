"""family.py: the 365 planning problems of Spike B (BD-096) in exact integers, a second time beside the spike's own generator in Rust.
It prints them one after the other, as `spike-b-lp text` does.

One case is a plan of ten periods for one refinery on one day's prices, availabilities and outages: 500 rows and 1,500 columns.
Every number is an integer: volumes in thousandths of a unit of 1,000 bbl, coefficients in ten-thousandths, prices in cents a barrel.

    minimise c x,  row_lo <= A x <= row_hi,  0 <= x <= hi
"""
import sys

PERIODS, ROWS, COLS, CASES = 10, 500, 1500, 365
ONE = 10_000  # a coefficient of one
INF = None
SEED = 20260906

POOLS = ["c4", "lsr", "hn", "kero", "dies", "vgo", "vr", "ref", "iso", "alk", "catg", "lco", "slurry", "olef", "hcn", "hcd", "ckn", "ckgo",
         "htk", "htd", "h2", "fg"]
UNITS = ["cdu", "vdu", "crf", "fcc", "hcu", "coker", "kht", "dht", "alky", "isom"]
PRODUCTS = ["reg", "prem", "jet", "ulsd", "fuel", "lpg"]
QUALITIES = ["reg_ron", "reg_rvp", "reg_s", "prem_ron", "prem_rvp", "prem_s", "jet_s", "jet_smoke", "ulsd_s", "ulsd_cet", "fuel_s", "fuel_visc"]
FAMILIES = [("balance", POOLS), ("capacity", UNITS), ("product", PRODUCTS), ("quality", QUALITIES)]
ROW = {}
for _family, _names in FAMILIES:
    for _name in _names:
        ROW[_name] = len(ROW)
assert len(ROW) * PERIODS == ROWS

# Sixteen crudes: shares of the cuts (c4, lsr, hn, kero, dies, vgo, vr) in ten-thousandths of the volume, and the price against the marker.
CRUDES = [
    ((180, 720, 1640, 1380, 2440, 2560, 960), 310), ((150, 650, 1580, 1420, 2510, 2650, 910), 260), ((210, 880, 1850, 1460, 2280, 2230, 960), 420),
    ((120, 540, 1320, 1240, 2300, 2840, 1530), -80), ((110, 500, 1260, 1180, 2220, 2930, 1690), -190), ((90, 430, 1100, 1090, 2130, 3010, 2030), -420),
    ((70, 360, 940, 980, 1990, 3090, 2450), -760), ((60, 310, 850, 910, 1880, 3120, 2750), -990), ((40, 210, 620, 760, 1700, 3200, 3350), -1480),
    ((30, 160, 520, 690, 1620, 3240, 3610), -1720), ((260, 1050, 2060, 1520, 2180, 1960, 730), 560), ((170, 690, 1600, 1500, 2620, 2510, 810), 330),
    ((100, 470, 1190, 1150, 2260, 2960, 1770), -260), ((130, 590, 1420, 1300, 2410, 2760, 1290), 40), ((80, 390, 1010, 1030, 2060, 3050, 2280), -590),
    ((240, 960, 1950, 1490, 2230, 2090, 850), 500),
]
CUTS = ["c4", "lsr", "hn", "kero", "dies", "vgo", "vr"]
# In the second mode the cut points move: this much of the crude goes from one cut to the next.
SHIFT = {"hn": -90, "kero": -140, "dies": 330, "vgo": -100}

# What a unit does with one barrel of feed: (unit, feed, what one gets from it).
RUNS = []
for _feed, _octane_loss in (("hn", 0), ("hcn", 60), ("ckn", 220)):
    for _step in range(3):
        RUNS.append(("crf", _feed, {"ref": 8620 - 260 * _step - _octane_loss, "h2": 780 + 90 * _step, "c4": 380 + 110 * _step, "fg": 420 + 80 * _step}))
for _feed, _poor in (("vgo", 0), ("ckgo", 420), ("vr", 1500)):
    for _step in range(3):
        RUNS.append(("fcc", _feed, {"catg": 4700 + 330 * _step - _poor, "lco": 2380 - 370 * _step + _poor // 3, "slurry": 960 - 190 * _step + _poor // 2,
                                    "olef": 1390 + 210 * _step - _poor // 4, "c4": 280 + 40 * _step, "fg": 520 + 60 * _step}))
for _feed, _hard in (("vgo", 0), ("lco", 260), ("ckgo", 390)):
    for _step in range(2):
        RUNS.append(("hcu", _feed, {"hcn": 2650 + 900 * _step, "hcd": 7300 - 1050 * _step, "c4": 340 + 130 * _step, "fg": 260 + 90 * _step,
                                    "h2": -(1650 + 260 * _step + _hard)}))
for _feed in ("vr", "slurry"):
    for _step in range(2):
        RUNS.append(("coker", _feed, {"ckn": 1480 + 140 * _step, "ckgo": 4720 - 310 * _step, "olef": 410 + 60 * _step, "fg": 880 + 110 * _step}))
for _step in range(2):
    RUNS.append(("kht", "kero", {"htk": 9930 - 30 * _step, "h2": -(170 + 110 * _step), "fg": 40 + 20 * _step}))
for _feed, _hard in (("dies", 0), ("lco", 480), ("ckgo", 610)):
    for _step in range(2):
        RUNS.append(("dht", _feed, {"htd": 9890 - 60 * _step, "h2": -(330 + 210 * _step + _hard), "fg": 70 + 30 * _step}))
for _step in range(2):
    RUNS.append(("alky", "olef", {"alk": 17300 - 900 * _step, "c4": -(6900 - 700 * _step)}))
    RUNS.append(("isom", "lsr", {"iso": 9760 - 180 * _step, "h2": -(40 + 30 * _step), "fg": 160 + 60 * _step}))
assert len(RUNS) == 40

# Components of each product, and by how much one barrel of each is better (+) or worse (-) than the limit, in ten-thousandths of the limit's unit.
GASOLINE = {"c4": (930, 520, 0), "lsr": (690, 120, 90), "ref": (965, 40, 1), "iso": (870, 130, 1), "alk": (950, 50, 5), "catg": (925, 70, 45),
            "hcn": (760, 60, 2), "ckn": (660, 90, 400)}
BLENDS = []
for _product, _ron, _rvp in (("reg", 910, 90), ("prem", 950, 85)):
    for _part, (_o, _v, _s) in GASOLINE.items():
        BLENDS.append((_product, _part, {f"{_product}_ron": (_o - _ron) * 1000, f"{_product}_rvp": (_rvp - _v) * 1000, f"{_product}_s": (10 - _s) * 1000}))
for _part, _s, _smoke in (("kero", 900, 22), ("htk", 5, 23), ("hcd", 2, 27)):
    BLENDS.append(("jet", _part, {"jet_s": (300 - _s) * 100, "jet_smoke": (_smoke - 21) * 10000}))
for _part, _s, _cet in (("htd", 8, 49), ("htk", 5, 45), ("hcd", 2, 58), ("kero", 900, 44), ("lco", 700, 22)):
    BLENDS.append(("ulsd", _part, {"ulsd_s": (12 - _s) * 1000, "ulsd_cet": (_cet - 46) * 10000}))
for _part, _s, _visc in (("vr", 310, 600), ("slurry", 180, 330), ("lco", 60, 120), ("vgo", 160, 280), ("ckgo", 190, 260), ("dies", 70, 90)):
    BLENDS.append(("fuel", _part, {"fuel_s": (250 - _s) * 100, "fuel_visc": (380 - _visc) * 100}))
BLENDS += [("lpg", "c4", {}), ("lpg", "olef", {})]
assert len(BLENDS) == 32

STORED = [p for p in POOLS if p not in ("h2", "fg")]
BUYS = [("vgo", 1040), ("c4", 560), ("ref", 1310), ("htd", 1230), ("h2", 330), ("vr", 640), ("kero", 1090), ("olef", 610)]  # share of the marker's price in thousandths
PRICES = {"reg": 1190, "prem": 1290, "jet": 1180, "ulsd": 1240, "fuel": 760, "lpg": 520}
CAPACITY = {"cdu": 2000, "vdu": 1100, "crf": 420, "fcc": 640, "hcu": 330, "coker": 300, "kht": 260, "dht": 560, "alky": 90, "isom": 130}


class Rng:
    """SplitMix64."""

    def __init__(self, seed):
        self.state = seed & (2**64 - 1)

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & (2**64 - 1)
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & (2**64 - 1)
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & (2**64 - 1)
        return z ^ (z >> 31)

    def about(self, base, permille):
        """`base` moved by at most so many thousandths, downwards rounded. `base` is not negative."""
        return base * (1000 - permille + self.next() % (2 * permille + 1)) // 1000


def case(number):
    """Columns as (cost, upper bound or None, [(row, coefficient)]), and rows as (low or None, high or None)."""
    rng = Rng(SEED + number)
    marker = rng.about(7400, 180)  # cents a barrel
    crude_price = [max(marker + off, 100) for _, off in CRUDES]
    crude_price = [rng.about(p, 25) for p in crude_price]
    crude_most = [0 if rng.next() % 8 == 0 else rng.about(420_000, 450) for _ in CRUDES]
    product_price = {p: rng.about(marker * share // 1000, 90) for p, share in PRICES.items()}
    buy_price = {p: rng.about(marker * share // 1000, 40) for p, share in BUYS}
    lost = {u: (rng.next() % PERIODS, 300 + rng.next() % 500) if rng.next() % 4 == 0 else None for u in UNITS}
    columns, rows = [], []
    for period in range(PERIODS):
        def at(name, when=period):
            return when * len(ROW) + ROW[name]

        later = 1000 - 3 * period  # what comes later is worth a little less
        add = columns.append
        for (shares, _), price, most in zip(CRUDES, crude_price, crude_most, strict=True):
            for mode in range(2):
                parts = [(at(cut), share + (SHIFT.get(cut, 0) if mode else 0)) for cut, share in zip(CUTS, shares, strict=True)]
                heavy = shares[5] + shares[6] + (SHIFT["vgo"] if mode else 0)
                add(((price * later) // 1000 + 45 + 6 * mode, most, parts + [(at("fg"), 120), (at("cdu"), ONE), (at("vdu"), heavy)]))
        for unit, feed, made in RUNS:
            parts = [(at(feed), -ONE)] + [(at(what), much) for what, much in made.items()] + [(at(unit), ONE)]
            add((25 + 7 * UNITS.index(unit), INF, parts))
        for product, part, against in BLENDS:
            add((3, INF, [(at(part), -ONE), (at(product), ONE)] + [(at(q), much) for q, much in against.items() if much != 0]))
        for name in STORED + PRODUCTS:
            onward = [(at(name, period + 1), ONE)] if period + 1 < PERIODS else []
            add((4 if onward else -(marker * 6 // 10), 120_000 if name in STORED else 200_000, [(at(name), -ONE)] + onward))
        for product in PRODUCTS:
            price = (product_price[product] * later) // 1000
            demand = rng.about({"reg": 520, "prem": 160, "jet": 260, "ulsd": 640, "fuel": 140, "lpg": 110}[product] * 1000, 200)
            add((-price, demand, [(at(product), -ONE)]))
            add((-(price * 93 // 100), demand // 2, [(at(product), -ONE)]))
        for what, _ in BUYS:
            add(((buy_price[what] * later) // 1000, 60_000, [(at(what), ONE)]))
        for name in POOLS:
            opening = rng.about(40_000, 500) if period == 0 and name in STORED else 0
            # Fuel gas and hydrogen may be burnt, and nothing else is thrown away.
            rows.append((-opening * ONE, INF if name in ("fg", "h2") else -opening * ONE))
        for unit in UNITS:
            most = CAPACITY[unit] * 1000
            if lost[unit] is not None and lost[unit][0] == period:
                most = most * (1000 - lost[unit][1]) // 1000
            rows.append((INF, most * ONE))
        for _ in PRODUCTS:
            rows.append((-(rng.about(60_000, 400) if period == 0 else 0) * ONE,) * 2)
        rows.extend((0, INF) for _ in QUALITIES)
    assert (len(rows), len(columns)) == (ROWS, COLS), (len(rows), len(columns))
    return columns, rows


def text(number):
    """The case as the digest sees it: one line for each column and each row."""
    def say(value):
        return "-" if value is None else str(value)

    columns, rows = case(number)
    lines = [f"case {number}"]
    lines += [f"c {cost} {say(most)} " + " ".join(f"{r}:{v}" for r, v in sorted(parts)) for cost, most, parts in columns]
    lines += [f"r {say(low)} {say(high)}" for low, high in rows]
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    for n in range(CASES):
        sys.stdout.write(text(n))
