"""Judges the forecasts of RC-33.86 by the plant's record.

usage: judge87.py FORECAST.tsv ANSWERS.tsv
ANSWERS.tsv: run, second, pressure_kg_cm2, places_kg_cm2, steam_kg_s; an empty cell where the figures give no value. `places` holds, with `;` between them,
the pressures of a sample at which the figures show several lines and nothing says which is the plant's.

Every pressure is taken about its own mean over the values that were read: the rule asks how the pressure moves, not where it stands.
Each judgment is made three times: over the clear samples, and with every unclear one filled by its place nearest to FORL's forecast, and by the farthest.
Only what comes out the same three times counts. Otherwise it is undecided.
"""
import csv
import math
import sys

FUEL, FEED, VALVE = ("fuel-low", "fuel-high"), ("feed-high",), ("valve-low", "valve-high")
RIVALS = ("at-once", "no-steel", "stays")
SAMPLES, ENOUGH, CLEAR = 300, 240, 150  # of 300 samples: clear and unclear together, and clear alone
MISS_FUEL, MISS_FEED, MISS_VALVE = 25.0, 60.0, 35.0  # in 100 of the plant's own movement
SIZE = (0.8, 1.25)
LATE, FAR = 3, 18  # stretches of 10 s: allowed, and looked at
NEARER = 5.0  # in 100 of the plant's own movement
MISS_AT_ALL = 50.0  # the same; a law that misses more is no better than a guess, whatever the guesses miss
POWER = (0.8, 1.2)
HOLDS, FAILS, UNDECIDED = "HOLDS", "FAILS", "UNDECIDED"


def table(path, columns):
    with open(path, encoding="utf-8", newline="") as text:
        rows = list(csv.DictReader((line for line in text if not line.startswith("#")), delimiter="\t"))
    assert rows and set(columns) <= set(rows[0]), (path, "columns", sorted(rows[0]) if rows else "none")
    return rows


def number(text):
    """A cell as a finite number, None if it is empty."""
    if text is None or text.strip() == "":
        return None
    value = float(text)
    if not math.isfinite(value) or value <= 0:
        raise ValueError(f"{text!r} is no pressure and no flow")
    return value


def forecasts(path):
    told = {}
    for row in table(path, ("run", "second", "law", "pressure_kg_cm2", "steam_kg_s")):
        told.setdefault((row["run"], row["law"]), {})[int(row["second"])] = number(row["pressure_kg_cm2"])
    for key, series in told.items():
        assert sorted(series) == [10 * i for i in range(SAMPLES)] and None not in series.values(), (key, "is not 300 values")
    return {key: [series[10 * i] for i in range(SAMPLES)] for key, series in told.items()}


def answers(path):
    seen = {}
    for row in table(path, ("run", "second", "pressure_kg_cm2", "places_kg_cm2", "steam_kg_s")):
        at = seen.setdefault(row["run"], {})
        assert int(row["second"]) not in at, (row["run"], row["second"], "stands twice")
        places = [number(cell) for cell in row["places_kg_cm2"].split(";")] if row["places_kg_cm2"].strip() else []
        assert None not in places and len(places) != 1 and not (places and row["pressure_kg_cm2"].strip()), (row["run"], row["second"], "a value and places, or one place")
        at[int(row["second"])] = (number(row["pressure_kg_cm2"]), number(row["steam_kg_s"]), places)
    for run, series in seen.items():
        assert sorted(series) == [10 * i for i in range(SAMPLES)], (run, "is not 300 rows")
    return {run: [series[10 * i] for i in range(SAMPLES)] for run, series in seen.items()}


def about(pairs):
    a, b = sum(x for x, _ in pairs) / len(pairs), sum(y for _, y in pairs) / len(pairs)
    return [(x - a, y - b) for x, y in pairs]


def compare(told, seen, late=0):
    """(miss, the plant's movement, size) over the values read. `late` moves the forecast to later times by so many stretches."""
    pairs = [(told[i - late], y) for i, y in enumerate(seen) if y is not None and 0 <= i - late < len(told)]
    pairs = about(pairs)
    miss = math.sqrt(sum((x - y) ** 2 for x, y in pairs) / len(pairs))
    own = math.sqrt(sum(y * y for _, y in pairs) / len(pairs))
    return miss, own, sum(x * y for x, y in pairs) / sum(y * y for _, y in pairs)


def lateness(told, seen):
    """By how many stretches the forecast would have to be moved to later times to miss least. Every shift is judged over the same stretches of the record."""
    inner = [y if FAR <= i < SAMPLES - FAR else None for i, y in enumerate(seen)]
    return min(range(-FAR, FAR + 1), key=lambda late: (compare(told, inner, late)[0], abs(late)))


def power(series):
    """The exponent n of steam = constant * pressure^n, by least squares of the logarithms, and the correlation."""
    pairs = about([(math.log(p), math.log(s)) for p, s in series if p is not None and s is not None])
    xx, yy, xy = sum(x * x for x, _ in pairs), sum(y * y for _, y in pairs), sum(x * y for x, y in pairs)
    return xy / xx, xy / math.sqrt(xx * yy)


def filled(told, series, which):
    """The pressures with each unclear sample at its place nearest to the forecast (`which` = min) or farthest from it (max), both about their means."""
    clear = [(told[i], p) for i, (p, _, _) in enumerate(series) if p is not None]
    if not clear:
        return [None] * len(series)
    apart = sum(p - t for t, p in clear) / len(clear)
    return [which(places, key=lambda q: abs(q - apart - told[i])) if places else p for i, (p, _, places) in enumerate(series)]


def once(told, seen, law, fill):
    """[(number, verdict, words)] of judgments 1 to 6, and the facts behind them, for one way to fill the unclear samples."""
    found, facts = [], {}
    for run in FUEL + FEED + VALVE:
        series = seen.get(run, [])
        clear, unclear = sum(p is not None for p, _, _ in series), sum(bool(places) for _, _, places in series)
        if clear < CLEAR or clear + unclear < ENOUGH:
            facts[run] = None
            continue
        pressure = filled(told[run, "forl"], series, fill) if fill else [p for p, _, _ in series]
        laws = {name: compare(told[run, name], pressure) for name in dict.fromkeys((law, "forl", "as-printed", *RIVALS))}
        facts[run] = {"read": clear, "unclear": unclear, "own": laws[law][1], "miss": 100 * laws[law][0] / laws[law][1], "size": laws[law][2], "late": lateness(told[run, law], pressure),
                      "share": {name: 100 * m / own for name, (m, own, _) in laws.items()}}

    def judge(number, runs, holds, words):
        if any(facts[run] is None for run in runs):
            found.append((number, UNDECIDED, "too few of the 300 values read in " + ", ".join(run for run in runs if facts[run] is None)))
        else:
            found.append((number, HOLDS if all(holds(facts[run]) for run in runs) else FAILS, "; ".join(f"{run} {words(facts[run])}" for run in runs)))

    judge(1, FUEL, lambda f: f["miss"] <= MISS_FUEL, lambda f: f"misses {f['miss']:.1f} in 100 of a movement of {f['own']:.3f} kg/cm2 (limit {MISS_FUEL:.0f})")
    judge(2, FUEL, lambda f: SIZE[0] <= f["size"] <= SIZE[1] and abs(f["late"]) <= LATE, lambda f: f"foretold {f['size']:.3f} times as large as measured ({SIZE[0]} to {SIZE[1]}), best when moved by {10 * f['late']:+d} s (30)")
    judge(3, FUEL, lambda f: f["miss"] <= MISS_AT_ALL and all(f["miss"] + NEARER <= f["share"][r] for r in RIVALS), lambda f: f"misses {f['miss']:.1f} (limit {MISS_AT_ALL:.0f}) against " + ", ".join(f"{r} {f['share'][r]:.1f}" for r in RIVALS))
    judge(4, FEED, lambda f: f["miss"] <= MISS_FEED, lambda f: f"misses {f['miss']:.1f} in 100 of {f['own']:.3f} kg/cm2 (limit {MISS_FEED:.0f})")
    judge(5, VALVE, lambda f: f["miss"] <= MISS_VALVE, lambda f: f"misses {f['miss']:.1f} in 100 of {f['own']:.3f} kg/cm2 (limit {MISS_VALVE:.0f})")
    # The record alone. Steam and pressure of the clear samples; a filling cannot make this fairer.
    laws = {}
    for run in FUEL:
        both = [(p, s) for p, s, _ in seen.get(run, []) if p is not None and s is not None]
        laws[run] = power(both) if len(both) >= CLEAR else None
    if None in laws.values():
        found.append((6, UNDECIDED, f"fewer than {CLEAR} pairs of pressure and steam"))
    else:
        found.append((6, HOLDS if all(POWER[0] <= n <= POWER[1] for n, _ in laws.values()) else FAILS, "; ".join(f"{run} steam goes with the pressure to the power {n:.3f} (0.8 to 1.2), correlation {r:.3f}" for run, (n, r) in laws.items())))
    return found, facts


WAYS = {"clear samples": None, "nearest places": min, "farthest places": max}


def verdicts(told, seen, law="forl"):
    """[(number, verdict, words)]: what comes out the same whichever way the unclear samples are filled; the words are those of the clear samples."""
    ways = {name: once(told, seen, law, fill) for name, fill in WAYS.items()}
    found = []
    for k, (number, verdict, words) in enumerate(ways["clear samples"][0]):
        others = {name: way[0][k] for name, way in ways.items()}
        if len({v for _, v, _ in others.values()}) > 1:
            verdict, words = UNDECIDED, " | ".join(f"{name}: {v}, {w}" for name, (_, v, w) in others.items())
        found.append((number, verdict, words))
    return found, {name: facts for name, (_, facts) in ways.items()}


def level(found):
    held = {n for n, verdict, _ in found if verdict == HOLDS}
    return 4 if {1, 2, 3, 5} <= held else 3 if 3 in held else 2


def main():
    told, seen = forecasts(sys.argv[1]), answers(sys.argv[2])
    found, facts = verdicts(told, seen)
    for way, runs in facts.items():
        for run, f in runs.items():
            if f and (way == "clear samples" or f["unclear"]):
                print(f"{run:10} {way}: clear {f['read']}, unclear {f['unclear']} of 300; the plant moves {f['own']:.3f} kg/cm2; misses in 100 of it: " + ", ".join(f"{law} {share:.1f}" for law, share in f["share"].items()) + f"; size {f['size']:.3f}, moved by {10 * f['late']:+d} s")
    for n, verdict, words in found:
        print(f"judgment {n}: {verdict}: {words}")
    print(f"level {level(found)}")
    print("told, not judged: the same limits for FORL with feed water at the printed 300 C, where nothing is set on this plant")
    for n, verdict, words in verdicts(told, seen, "as-printed")[0][:5]:
        print(f"  as printed {n}: {verdict}: {words}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
