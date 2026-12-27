"""How the water level in the drum of a 160 MW oil-fired boiler moves over 3,000 s, foretold for five runs of the 1987 report from fuel and feed water.

usage: forecast92.py OUT.tsv LEVEL_OF_THE_GIVEN_UP_RUN.tsv PRESSURES.tsv    writes every run's forecast
       forecast92.py --told RUN                                               variants of the law on one run's settings, printed only
PRESSURES.tsv are the plant's own, read and judged in RC-33.86. Only the column `own_pressure_mm` uses them.

Pressure and water follow the two balances of RC-33.86 with its one set number, the feed water's effective temperature. Under the surface stands steam:
- in the riser tubes, where the fire makes it. The cold of the feed water goes down with the circulating water, so the lowest part of the tubes only warms.
  Above it the steam moves with the water, and its flow grows evenly with height. The water comes round because the tubes are
  lighter than the downcomers: kg/s = sqrt(200 (water - steam) 37 m3 mean share of steam). The tubes' own store of heat, 100 t of steel among it, makes steam
  when the pressure falls;
- in the drum, where it rises through a wide pool of water by drift flux (Kataoka and Ishii 1986, equations 16 and 40). What leaves the tubes comes in, and
  a falling pressure makes more.
The surface stands in the middle of the drum at first. Level = (water in the drum + steam below the surface) / 23 m2.
Nothing is set on the level. That the cold goes down was chosen on the given-up run (feed water varied, low load). Told beside it: feed water at the printed 300 C; the cold condenses steam in
the drum, and a gauge follows the level with a time set on that run; a plain water balance; warm water, without and with such a gauge of its own, whose liquid grows and shrinks with its heat while the steam under it keeps
its volume; and FORL's level driven by the plant's own pressure, where the steam that leaves is what fire, feed water and the store of heat leave over.

Printed settings: drum 37 m3, risers 37 m3, downcomers 11 m3, 23 m2, 300 t of steel of which 100 t in the risers, the 200 of the circulation (1998 report).
Water: IAPWS SR1-86(1992); surface tension IAPWS R1-76(2014); viscosity IAPWS R12-08.
"""
import csv
import math
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "b87"))
import forecast87 as law  # noqa: E402

DRUM_M3, RISER_M3, DOWNCOMER_M3 = 37.0, 37.0, 11.0
AREA_M2, ROUND, RISER_STEEL_KG = 23.0, 200.0, 100e3
GRAVITY = 9.80665
FEED_K = 513.918803  # set in RC-33.86 on the pressure of the given-up run
PARTS = 10
PRINTED_K = 573.15  # the feed water's temperature as the report prints it
GIVEN_UP = "feed-low"

VISCOUS = {(0, 0): 0.520094, (1, 0): 0.0850895, (2, 0): -1.08374, (3, 0): -0.289555, (0, 1): 0.222531, (1, 1): 0.999115, (2, 1): 1.88797,
           (3, 1): 1.26613, (5, 1): 0.120573, (0, 2): -0.281378, (1, 2): -0.906851, (2, 2): -0.772479, (3, 2): -0.489837, (4, 2): -0.257040,
           (0, 3): 0.161913, (1, 3): 0.257399, (0, 4): -0.0325372, (3, 4): 0.0698452, (4, 5): 0.00872102, (3, 6): -0.00435673, (5, 6): -0.000593264}


def tension(t):
    """N/m."""
    tau = 1 - t / 647.096
    return 0.2358 * tau**1.256 * (1 - 0.625 * tau)


def viscosity(t, dense):
    """Pa s, without the part near the critical point."""
    x, r = t / 647.096, dense / 322.0
    thin = 100 * math.sqrt(x) / (1.67752 + 2.20462 / x + 0.6366564 / x**2 - 0.241605 / x**3)
    return 1e-6 * thin * math.exp(r * sum(h * (1 / x - 1) ** i * (r - 1) ** j for (i, j), h in VISCOUS.items()))


def rises(t, water, steam):
    """Drift flux in a wide pool: the distribution parameter, the drift velocity in m/s, and the viscosity number, which the law wants at 2.25e-3 or less."""
    lighter, sigma = water - steam, tension(t)
    thick = viscosity(t, water) / math.sqrt(water * sigma * math.sqrt(sigma / (GRAVITY * lighter)))
    speed = 0.030 * (steam / water) ** -0.157 * thick**-0.562 * (sigma * GRAVITY * lighter / water**2) ** 0.25
    return 1.2 - 0.2 * math.sqrt(steam / water), speed, thick


def mean_share(x, water, steam):
    """Mean share of steam in tubes at whose end the mixture holds x kg of steam per kg."""
    y = x * (water - steam) / steam
    return water / (water - steam) * (1 - math.log1p(y) / y)


def at_the_end(share, water, steam):
    low, high = 1e-9, 1.0
    for _ in range(50):
        middle = (low + high) / 2
        low, high = (middle, high) if mean_share(middle, water, steam) < share else (low, middle)
    return (low + high) / 2


def comes_round(share, water, steam, times=1.0):
    return times * math.sqrt(ROUND * (water - steam) * RISER_M3 * share)


def run(name, settings, parts=PARTS, drift_times=1.0, round_times=1.0, power=1.0, feed_k=FEED_K, down=1.0, pressures=None):
    """For each stretch of 10 s in mm above the first: its mean level, and what the water balance alone would give; the steady start; and what warm water gives.
    With `pressures` (kg/cm2, one for each beginning of a stretch) the boiler follows them, and the steam that leaves fits."""
    fuel, feed, steam_seen = settings[name]
    many, pascal = len(fuel), (pressures[0] if pressures else law.START[name]) * law.TECHNICAL
    opening = law.valve(steam_seen)[0] if name.startswith("valve") else [1.0] * many
    boiler, t = law.Boiler(), law.boiling(pascal)
    _, liquid, vapor, h_liquid, h_vapor = law.saturated(t)
    latent, h_feed = h_vapor - h_liquid, law.saturated(feed_k)[3]
    mean_fuel, mean_feed = sum(fuel) / many, sum(feed) / many
    heat_mean = mean_feed * (h_vapor - h_feed)
    # The steady start: the tubes give off the steam that the fire makes, the pool lets through what the cold feed water leaves over.
    low, high = 1e-4, 0.9
    cold = down * mean_feed * (h_liquid - h_feed)  # W that the water from the drum lacks to boil
    late = cold / heat_mean
    for _ in range(50):
        share = (low + high) / 2
        made = at_the_end(share / (1 - late), liquid, vapor) * comes_round(share, liquid, vapor, round_times)
        low, high = (share, high) if made < (heat_mean - cold) / latent else (low, share)
    spread, drift, thick = rises(t, liquid, vapor)
    speed = mean_feed / vapor / AREA_M2  # all the steam that leaves the boiler goes through the surface
    held = speed / (spread * speed + drift_times * drift)
    below, in_drum = vapor * DRUM_M3 / 2 * held, DRUM_M3 / 2 * (1 - held)  # kg of steam and m3 of water under the surface
    water = in_drum + DOWNCOMER_M3 + (1 - share) * RISER_M3
    kg = kg_first = liquid * water + vapor * (boiler.volume - water)
    water_first = water
    joules, p, h, _ = boiler.holds(t, kg)
    start = dict(water_t=water * liquid / 1e3, tubes=share, pool=held, round_kg_s=comes_round(share, liquid, vapor, round_times), end=at_the_end(share / (1 - late), liquid, vapor), drift_m_s=drift, viscosity_number=thick)
    first, dt, told = DRUM_M3 / 2 / AREA_M2, law.STEP_S / parts, []
    for i, (f, w, o) in enumerate(zip(fuel, feed, opening)):
        heat, levels, balances, warm = heat_mean * f / mean_fuel, [], [], []
        for part in range(parts):
            # RC-33.86's step: the middle from the start, then the whole step with the middle's pressure.
            before, was = law.saturated(t), t
            if pressures is None:
                out = o * mean_feed * (p / pascal) ** power
                kg_half = kg + dt / 2 * (w - out)
                half = boiler.stands(kg_half, joules + dt / 2 * (heat + w * h_feed - out * h), t)
                _, p_half, h_half, _ = boiler.holds(half, kg_half)
                out = o * mean_feed * (p_half / pascal) ** power
                kg, joules = kg + dt * (w - out), joules + dt * (heat + w * h_feed - out * h_half)
                t = boiler.stands(kg, joules, half)
                _, p, h, water = boiler.holds(t, kg)
            else:
                at = i + (part + 1) / parts
                left = min(int(at), many - 1)
                right = min(left + 1, many - 1)
                t = law.boiling((pressures[left] + (at - left) * (pressures[right] - pressures[left])) * law.TECHNICAL)
                none, _, h_end, _ = boiler.holds(t, 0.0)
                each = boiler.holds(t, 1.0)[0] - none  # J that one more kilogram holds at this temperature
                gone = (dt * (heat + w * h_feed) + joules - none - each * (kg + dt * w)) / ((h + h_end) / 2 - each)  # kg of steam
                kg += dt * w - gone
                joules, p, h, water = boiler.holds(t, kg)
            now = law.saturated(t)
            dp, dl, dv, dhl, dhv = ((b - a) / dt for a, b in zip(before, now))
            _, liquid, vapor, h_liquid, h_vapor = now
            latent, warms = h_vapor - h_liquid, (t - was) / dt
            # The tubes: what the fire gives and their own store does not take makes steam.
            stored = RISER_M3 * ((1 - share) * liquid * dhl + share * vapor * dhv - dp) + RISER_STEEL_KG * law.STEEL_J_KG_K * warms
            goes = comes_round(share, liquid, vapor, round_times)
            cold += (down * w * (h_liquid - h_feed) - cold) * dt * goes / (liquid * (in_drum + DOWNCOMER_M3))
            late = min(max(cold / heat, 0.0), 0.9)
            made = (heat - cold - stored) / latent
            x, goes = at_the_end(share / (1 - late), liquid, vapor), comes_round(share, liquid, vapor, round_times)
            lighter = share * dv + (1 - share) * dl
            grows = (made - x * goes + x * RISER_M3 * lighter - share * RISER_M3 * dv) / (RISER_M3 * (vapor + x * (liquid - vapor)))
            leaves = goes - RISER_M3 * (lighter - (liquid - vapor) * grows)
            share += dt * grows
            # The pool, with the downcomers' water and the rest of the steel.
            in_drum, bubbles = water - DOWNCOMER_M3 - (1 - share) * RISER_M3, below / vapor
            stored = in_drum * liquid * dhl + below * dhv - (in_drum + bubbles) * dp + DOWNCOMER_M3 * (liquid * dhl - dp)
            stored += (law.STEEL_KG - RISER_STEEL_KG) * law.STEEL_J_KG_K * warms
            spread, drift, _ = rises(t, liquid, vapor)
            held = bubbles / (bubbles + in_drum)
            passes = vapor * AREA_M2 * held * drift_times * drift / (1 - spread * held)
            below = max(below + dt * (x * leaves - (stored + (1 - down) * w * (h_liquid - h_feed)) / latent - passes), 0.0)
            levels.append((in_drum + below / vapor) / AREA_M2 - first)
            balances.append((kg - kg_first) / liquid / AREA_M2)
            warm.append((water - water_first) / AREA_M2)
        told.append([1e3 * sum(values) / parts for values in (levels, balances, warm)])
    return [a for a, _, _ in told], [b for _, b, _ in told], start, [c for _, _, c in told]


def gauge(values, seconds):
    """What a gauge shows that follows the level with this time and stood still before."""
    if seconds <= 0:
        return list(values)
    shows, out, keeps = 0.0, [], math.exp(-law.STEP_S / seconds)
    for v in values:
        shows = v + (shows - v) * keeps
        out.append(shows)
    return out


def off_line(rows):
    """[(place, value)] without their best straight line."""
    n = len(rows)
    x, y = sum(i for i, _ in rows) / n, sum(v for _, v in rows) / n
    slope = sum((i - x) * (v - y) for i, v in rows) / sum((i - x) ** 2 for i, _ in rows)
    return [v - y - slope * (i - x) for i, v in rows]


def size(values):
    return math.sqrt(sum(v * v for v in values) / len(values))


def miss(told, seen):
    """Of the plant's own movement; a line is taken off the difference and off the plant."""
    rows = [(i, t, s) for i, (t, s) in enumerate(zip(told, seen)) if s is not None]
    return size(off_line([(i, t - s) for i, t, s in rows])) / size(off_line([(i, s) for i, _, s in rows]))


def set_gauge(told, seen):
    """The gauge's time with the least miss, to a tenth of a second."""
    low, high, golden = 0.0, 200.0, (math.sqrt(5) - 1) / 2
    a, b = high - golden * (high - low), low + golden * (high - low)
    at_a, at_b = miss(gauge(told, a), seen), miss(gauge(told, b), seen)
    while high - low > 0.02:
        if at_a < at_b:
            high, b, at_b = b, a, at_a
            a = high - golden * (high - low)
            at_a = miss(gauge(told, a), seen)
        else:
            low, a, at_a = a, b, at_b
            b = low + golden * (high - low)
            at_b = miss(gauge(told, b), seen)
    return round((low + high) / 2, 1)


def seen_pressures(path, name):
    """The plant's own pressures of a run at the beginning of each stretch, kg/cm2. Between two clear values a straight line, beyond the last ones they stand still; then the mean of three."""
    with open(path, encoding="utf-8", newline="") as text:
        rows = [row for row in csv.DictReader(text, delimiter="\t") if row["run"] == name]
    clear = [(int(row["second"]) // 10, float(row["pressure_kg_cm2"])) for row in rows if row["pressure_kg_cm2"]]
    assert len(rows) == 300 and len(clear) >= 150, (name, len(rows), len(clear))
    found = []
    for i in range(300):
        before, after = [p for p in clear if p[0] <= i], [p for p in clear if p[0] >= i]
        a, b = (before or after[:1])[-1], (after or before[-1:])[0]
        found.append(a[1] if a[0] == b[0] else a[1] + (b[1] - a[1]) * (i - a[0]) / (b[0] - a[0]))
    smooth = [found[max(i - 1, 0) : i + 2] for i in range(300)]  # the reading goes in steps, and each step would look like a flash of steam
    return [sum(three) / len(three) for three in smooth]


def main():
    settings = law.settings()
    if sys.argv[1] == "--told":
        name = sys.argv[2]
        kinds = {"forl": {}, "half the step": {"parts": 20}, "bubbles half as fast": {"drift_times": 0.5}, "bubbles twice as fast": {"drift_times": 2.0},
                 "half the round": {"round_times": 0.5}, "twice the round": {"round_times": 2.0}, "steam by the root of the pressure": {"power": 0.5}, "feed water at 300 C": {"feed_k": 573.15}, "the cold in the drum": {"down": 0.0}}
        forl = None
        for kind, other in kinds.items():
            level, balance, start, warm = run(name, settings, **other)
            if forl is None:
                forl = level
                print(name, " ".join(f"{k} {v:.4g}" for k, v in start.items()))
                print(f"  only the water balance: {100 * miss(balance, forl):.1f} in 100 from FORL's level; warm water: {100 * miss(warm, forl):.1f}")
            print(f"  {kind}: {min(level):+.1f} to {max(level):+.1f} mm; {100 * miss(level, forl):.1f} in 100 from FORL's level")
        return
    with open(sys.argv[2], encoding="utf-8", newline="") as text:
        seen = [float(row["level_mm"]) if row["level_mm"] else None for row in csv.DictReader(text, delimiter="\t") if row["run"] == GIVEN_UP]
    assert len(seen) == 300
    told = {name: run(name, settings) for name in settings}
    other = {name: run(name, settings, down=0.0)[0] for name in settings}
    printed = {name: run(name, settings, feed_k=PRINTED_K)[0] for name in settings}
    own = {name: run(name, settings, pressures=seen_pressures(sys.argv[3], name))[0] for name in settings}
    level, balance, _, warm = told[GIVEN_UP]
    seconds, its_own, for_warm = (set_gauge(values, seen) for values in (other[GIVEN_UP], balance, warm))
    tried = {"FORL": level, "with feed water at the printed temperature": printed[GIVEN_UP], "with the cold in the drum": other[GIVEN_UP],
             f"the same through a gauge of {seconds} s": gauge(other[GIVEN_UP], seconds), "a water balance": balance, f"the same through a gauge of {its_own} s": gauge(balance, its_own),
             "warm water": warm, f"the same through a gauge of {for_warm} s": gauge(warm, for_warm), "FORL driven by the plant's own pressure": own[GIVEN_UP]}
    print(f"{GIVEN_UP}, misses in 100 of the plant's movement: " + "; ".join(f"{words} {100 * miss(values, seen):.1f}" for words, values in tried.items()))
    lines = ["run\tsecond\tforl_mm\tas_printed_mm\tdrum_gauge_mm\tbalance_mm\twarm_mm\twarm_gauge_mm\town_pressure_mm"]
    for name, (level, balance, start, warm) in told.items():
        print(name, " ".join(f"{k} {v:.4g}" for k, v in start.items()))
        for i, row in enumerate(zip(level, printed[name], gauge(other[name], seconds), balance, warm, gauge(warm, for_warm), own[name])):
            lines.append(f"{name}\t{10 * i}\t" + "\t".join(f"{v:.4f}" for v in row))
    with open(sys.argv[1], "x", encoding="utf-8", newline="\n") as text:
        text.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
