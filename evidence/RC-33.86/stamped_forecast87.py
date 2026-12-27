"""How the drum pressure of a 160 MW oil-fired boiler moves over 3,000 s, foretold for five runs of the 1987 report from the flows of fuel and feed water.

usage: forecast87.py OUT.tsv            sets the one number on the sacrificed run and writes every run's forecast
       forecast87.py --told             variants, printed only: what each setting does to the forecast

The law: two balances of everything that boils. A fixed volume (drum, risers, downcomers) holds M kilograms and U joules:
    dM/dt = feed - steam        dU/dt = heat + feed * h(feed) - steam * h(dry steam)
At each instant one pressure fits both: water and steam fill the volume, and water, steam and steel stand at the boiling temperature.
Steam leaves through the turbine's valve: in proportion to the pressure and to the valve's opening.
Heat comes in proportion to the fuel. The plant stood still at the run's mean flows; from that follows the heat per kg of fuel.

Settings printed by the reports: 37 + 37 + 11 m3, 300 t of steel at 650 J/(kg K), 40 t of water, the starting pressures of table 1.
One number is set here: the temperature of the feed water, on the pressure of the sacrificed run (feed water varied, low load).
Saturated water: IAPWS SR1-86(1992).
"""
import csv
import math
import sys
from pathlib import Path

here = Path(__file__).resolve().parent

TECHNICAL = 98_066.5  # Pa in 1 kg/cm2
VOLUME_M3 = 37.0 + 37.0 + 11.0
STEEL_KG, STEEL_J_KG_K = 300e3, 650.0
WATER_KG = 40e3
START = {"fuel-low": 110, "feed-low": 110, "valve-low": 110, "fuel-high": 125, "feed-high": 125, "valve-high": 135}  # kg/cm2
SACRIFICED = "feed-low"
STEP_S, PARTS = 10.0, 2

TC, PC, RC = 647.096, 22.064e6, 322.0
A = ((-7.85951783, 1), (1.84408259, 1.5), (-11.7866497, 3), (22.6807411, 3.5), (-15.9618719, 4), (1.80122502, 7.5))
DENSE = ((1.99274064, 1), (1.09965342, 2), (-0.510839303, 5), (-1.75493479, 16), (-45.5170352, 43), (-6.74694450e5, 110))
THIN = ((-2.03150240, 2), (-2.68302940, 4), (-5.38626492, 8), (-17.2991605, 18), (-44.7586581, 37), (-63.9201063, 71))


def saturated(t):
    """Pa, kg/m3 of water and of steam, J/kg of water and of steam at a boiling temperature (K)."""
    y = t / TC
    x = 1 - y
    p = PC * math.exp(sum(c * x**n for c, n in A) / y)
    slope = -p / t * (math.log(p / PC) + sum(c * n * x ** (n - 1) for c, n in A))
    water = RC * (1 + sum(c * x ** (n / 3) for c, n in DENSE))
    steam = RC * math.exp(sum(c * x ** (n / 6) for c, n in THIN))
    alpha = 1000 * (-1135.905627715 - 5.65134998e-8 * y**-19 + 2690.66631 * y + 127.287297 * y**4.5 - 135.003439 * y**5 + 0.981825814 * y**54.5)
    return p, water, steam, alpha + t / water * slope, alpha + t / steam * slope


def boiling(pascal):
    low, high = 300.0, 646.0
    for _ in range(80):
        middle = (low + high) / 2
        low, high = (middle, high) if saturated(middle)[0] < pascal else (low, middle)
    return (low + high) / 2


class Boiler:
    def __init__(self, volume_m3=VOLUME_M3, steel_j_k=STEEL_KG * STEEL_J_KG_K):
        self.volume, self.steel = volume_m3, steel_j_k

    def holds(self, t, kg):
        """Joules held at a boiling temperature with so many kg of water and steam; then pressure, heat of dry steam, m3 of water."""
        p, liquid, vapor, h_liquid, h_vapor = saturated(t)
        water = (kg - vapor * self.volume) / (liquid - vapor)
        return liquid * water * h_liquid + vapor * (self.volume - water) * h_vapor - p * self.volume + self.steel * t, p, h_vapor, water

    def stands(self, kg, joules, near):
        """The boiling temperature at which kg and joules fit."""
        t = near
        value = self.holds(t, kg)[0] - joules
        slope = (self.holds(t + 0.01, kg)[0] - self.holds(t, kg)[0]) / 0.01
        for _ in range(40):
            if abs(value) < 1e-3:
                return t
            t -= value / slope
            value = self.holds(t, kg)[0] - joules
        raise ArithmeticError(f"no temperature fits {kg} kg and {joules} J")


def run(boiler, pascal, fuel, feed, feed_k, opening=None, water_kg=WATER_KG, share=1.0, parts=PARTS):
    """Mean pressure (Pa) of each stretch of 10 s and the steam through the valve (kg/s), and the heat per kg of fuel."""
    many = len(fuel)
    opening = opening or [1.0] * many
    t = boiling(pascal)
    _, liquid, vapor, _, h_vapor = saturated(t)
    h_feed = saturated(feed_k)[3]
    mean_fuel, mean_feed = sum(fuel) / many, sum(feed) / many
    heat_mean = mean_feed * (h_vapor - h_feed)
    kg = water_kg + vapor * (boiler.volume - water_kg / liquid)
    joules, p, h, _ = boiler.holds(t, kg)
    dt, found = STEP_S / parts, []
    for f, w, o in zip(fuel, feed, opening):
        heat = heat_mean * (1 + share * (f / mean_fuel - 1))
        seen = []
        for _ in range(parts):
            out = o * mean_feed * p / pascal
            kg_half = kg + dt / 2 * (w - out)
            half = boiler.stands(kg_half, joules + dt / 2 * (heat + w * h_feed - out * h), t)
            _, p_half, h_half, _ = boiler.holds(half, kg_half)
            out = o * mean_feed * p_half / pascal
            kg, joules = kg + dt * (w - out), joules + dt * (heat + w * h_feed - out * h_half)
            t = boiler.stands(kg, joules, half)
            _, p, h, _ = boiler.holds(t, kg)
            seen.append(p_half)
        mean = sum(seen) / parts
        found.append((mean, o * mean_feed * mean / pascal))
    return found, heat_mean / mean_fuel


def at_once(pascal, fuel, feed, feed_k, opening=None):
    """The rival without storage: what the heat boils off leaves at once, and the pressure is the one that drives it through the valve."""
    many = len(fuel)
    opening = opening or [1.0] * many
    _, _, _, h_liquid, h_vapor = saturated(boiling(pascal))
    h_feed = saturated(feed_k)[3]
    mean_fuel, mean_feed = sum(fuel) / many, sum(feed) / many
    heat = mean_feed * (h_vapor - h_feed)
    made = [(heat * f / mean_fuel - w * (h_liquid - h_feed)) / (h_vapor - h_liquid) for f, w in zip(fuel, feed)]
    return [(pascal * m / mean_feed / o, m) for m, o in zip(made, opening)]


def settings():
    """fuel, feed water and steam of the six runs as read from the report's figures 7 to 12 of appendix D."""
    runs = {}
    with open(here / "inputs.tsv", encoding="utf-8", newline="") as text:
        for row in csv.DictReader(text, delimiter="\t"):
            runs.setdefault(row["run"], []).append([float(row[n]) if row[n] else math.nan for n in ("fuel", "feed", "steam")])
    return {name: list(zip(*rows)) for name, rows in runs.items()}


def valve(steam):
    """The valve's opening over its mean, from the jumps of the steam flow, during which the pressure stands still; and the ratio of its two positions."""
    order = sorted(steam)
    middle = (order[int(0.05 * len(order))] + order[int(0.95 * len(order)) - 1]) / 2
    below, above = sorted(s for s in steam if s < middle), sorted(s for s in steam if s > middle)
    low, high = below[len(below) // 2], above[len(above) // 2]
    middle = (low + high) / 2
    up = [s > middle for s in steam]
    ratios = []
    for j in range(4, len(steam) - 6):
        # A jump with a rest of four values before and after it. The two values beside it are left out: the valve travels in them.
        if up[j] != up[j + 1] and len(set(up[j - 3:j + 1])) == 1 and len(set(up[j + 1:j + 5])) == 1:
            before, after = sum(steam[j - 2:j]) / 2, sum(steam[j + 2:j + 4]) / 2
            ratios.append(max(before, after) / min(before, after))
    ratios.sort()
    ratio = (ratios[(len(ratios) - 1) // 2] + ratios[len(ratios) // 2]) / 2
    places = []
    for s, u in zip(steam, up):
        share = min(1.0, max(0.0, (s - low) / (high - low)))
        places.append(1 + (ratio - 1) * (share if 0.25 < share < 0.75 else float(u)))
    mean = sum(places) / len(places)
    return [p / mean for p in places], ratio, ratios


def sacrificed():
    """Pa of the one run whose answer was opened before the rule was stamped; None where the figures give none."""
    rows = [line.split("\t") for line in (here / "feedlow_pressure.tsv").read_text(encoding="utf-8").splitlines()]
    return [None if v == "nan" else float(v) * TECHNICAL for _, v in rows]


def miss(told, seen):
    """Root mean square of (told - seen), both taken about their own means over the values that were read; and that of the plant's own movement."""
    pairs = [(a, b) for a, b in zip(told, seen) if b is not None]
    mean_a, mean_b = sum(a for a, _ in pairs) / len(pairs), sum(b for _, b in pairs) / len(pairs)
    gap = math.sqrt(sum(((a - mean_a) - (b - mean_b)) ** 2 for a, b in pairs) / len(pairs))
    return gap, math.sqrt(sum((b - mean_b) ** 2 for _, b in pairs) / len(pairs))


def set_feed(boiler, runs, seen, low=423.15, high=573.15):
    """The feed water's temperature with the smallest miss on the sacrificed run, by halving with the golden section, to 0.01 K."""
    fuel, feed, _ = runs[SACRIFICED]
    pascal = START[SACRIFICED] * TECHNICAL
    def off(feed_k):
        return miss([p for p, _ in run(boiler, pascal, fuel, feed, feed_k)[0]], seen)[0]
    golden = (math.sqrt(5) - 1) / 2
    a, b = high - golden * (high - low), low + golden * (high - low)
    at_a, at_b = off(a), off(b)
    while high - low > 0.01:
        if at_a < at_b:
            high, b, at_b = b, a, at_a
            a = high - golden * (high - low)
            at_a = off(a)
        else:
            low, a, at_a = a, b, at_b
            b = low + golden * (high - low)
            at_b = off(b)
    return (low + high) / 2


def forecasts(feed_k, runs, boiler=None, **other):
    """run -> name of the law -> list of (Pa, kg/s)."""
    boiler = boiler or Boiler()
    told = {}
    for name, (fuel, feed, steam) in runs.items():
        pascal, opening = START[name] * TECHNICAL, valve(steam)[0] if name.startswith("valve") else None
        mean = sum(feed) / len(feed)
        told[name] = {
            "forl": run(boiler, pascal, fuel, feed, feed_k, opening, **other)[0],
            "as-printed": run(boiler, pascal, fuel, feed, 573.15, opening, **other)[0],
            "no-steel": run(Boiler(boiler.volume, 0.0), pascal, fuel, feed, feed_k, opening, **other)[0],
            "at-once": at_once(pascal, fuel, feed, feed_k, opening),
            "stays": [(pascal, o * mean) for o in opening or [1.0] * len(fuel)],
        }
    return told


def moves(values):
    mean = sum(values) / len(values)
    return math.sqrt(sum((v - mean) ** 2 for v in values) / len(values))


def main():
    runs, seen = settings(), sacrificed()
    feed_k = set_feed(Boiler(), runs, seen)
    if sys.argv[1:] == ["--told"]:
        for kind, boiler, other in (("as stamped", Boiler(), {}), ("half the step", Boiler(), {"parts": 4}), ("89 m3", Boiler(89.0), {}), ("36 t of water", Boiler(), {"water_kg": 36e3}), ("steel at 590 J/(kg K)", Boiler(steel_j_k=STEEL_KG * 590.0), {})):
            k = set_feed(boiler, runs, seen)
            told = forecasts(k, runs, boiler, **other)
            print(f"{kind:22} feed {k - 273.15:6.2f} C; rms movement, bar:", ", ".join(f"{n} {moves([p for p, _ in t['forl']]) / 1e5:.4f}" for n, t in told.items()))
        return 0
    told = forecasts(feed_k, runs)
    with open(sys.argv[1], "x", encoding="utf-8", newline="\n") as out:
        out.write(f"# feed water {feed_k:.6f} K, set on {SACRIFICED}\n")
        out.write("run\tsecond\tlaw\tpressure_kg_cm2\tsteam_kg_s\n")
        for name, laws in told.items():
            for law, rows in laws.items():
                for i, (p, s) in enumerate(rows):
                    out.write(f"{name}\t{int(i * STEP_S)}\t{law}\t{p / TECHNICAL:.5f}\t{s:.5f}\n")
    print(f"feed water {feed_k - 273.15:.2f} C, set on {SACRIFICED}")
    for name, laws in told.items():
        fuel, feed, steam = runs[name]
        extra = f"; valve's two positions 1 : {valve(steam)[1]:.4f} from {len(valve(steam)[2])} jumps" if name.startswith("valve") else ""
        print(f"{name:10}", "; ".join(f"{law} {min(p for p, _ in rows) / TECHNICAL:.2f} to {max(p for p, _ in rows) / TECHNICAL:.2f}, moves {moves([p for p, _ in rows]) / TECHNICAL:.3f}" for law, rows in laws.items() if law != "stays") + extra)
    gap, own = miss([p for p, _ in told[SACRIFICED]["forl"]], seen)
    print(f"on the sacrificed run itself: miss {gap / TECHNICAL:.3f} of a movement of {own / TECHNICAL:.3f} kg/cm2 = {100 * gap / own:.1f} in 100")
    return 0


if __name__ == "__main__":
    sys.exit(main())
