"""Judges the forecasts of the drum's water level by the plant's record.

usage: judge92.py FORECAST.tsv ANSWERS.tsv INPUTS.tsv
ANSWERS.tsv: run, second, level_mm, places_mm; an empty cell where the figures give no value. `places` holds, with `;` between them, the levels of a sample at
which the figures show several lines and nothing says which is the plant's. INPUTS.tsv: run, second, fuel, feed, steam (RC-33.86).

From every level, foretold or read, its best straight line over the values read is taken off: two meters that differ by a constant tilt a level by a line.
Each judgment is made three times: over the clear samples, and with every unclear one filled by its place nearest to FORL's forecast, and by the farthest.
Only what comes out the same three times counts. Otherwise it is undecided.
"""
import csv
import math
import sys

FUEL, FEED, VALVE = ("fuel-low", "fuel-high"), ("feed-high",), ("valve-low", "valve-high")
LAWS = {"forl": "forl_mm", "as printed": "as_printed_mm", "drum and gauge": "drum_gauge_mm", "own pressure": "own_pressure_mm", "balance": "balance_mm", "warm water": "warm_mm",
        "warm water and gauge": "warm_gauge_mm"}
RIVALS = ("balance", "warm water", "warm water and gauge", "stays")
SAMPLES, ENOUGH, CLEAR = 300, 240, 150  # of 300 samples: clear and unclear together, and clear alone
MISS_FUEL, MISS_VALVE = 35.0, 40.0  # in 100 of the plant's own movement
SIZE = (0.75, 1.33)
LATE, FAR = 3, 18  # stretches of 10 s: allowed, and looked at
NEARER = 5.0  # in 100 of the plant's own movement
SWELL = (0.5, 2.0)  # the plant's bend over the foretold one
MINUTE = 6  # stretches of 10 s
SWELLS_FROM = 100  # minutes with all three levels read that the swell needs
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
    if not math.isfinite(value):
        raise ValueError(f"{text!r} is no number")
    return value


def series(rows, cells):
    """run -> 300 lists of the named cells, in order; a run that repeats or lacks a time is refused."""
    found = {}
    for row in rows:
        at = found.setdefault(row["run"], {})
        assert int(row["second"]) not in at, (row["run"], row["second"], "stands twice")
        at[int(row["second"])] = [row[cell] for cell in cells]
    for run, at in found.items():
        assert sorted(at) == [10 * i for i in range(SAMPLES)], (run, "is not 300 rows")
    return {run: [at[10 * i] for i in range(SAMPLES)] for run, at in found.items()}


def forecasts(path):
    told = {}
    for run, rows in series(table(path, ("run", "second", *LAWS.values())), LAWS.values()).items():
        for k, law in enumerate(LAWS):
            told[run, law] = [number(row[k]) for row in rows]
            assert None not in told[run, law], (run, law, "has a hole")
        told[run, "stays"] = [0.0] * SAMPLES
    return told


def answers(path):
    seen = {}
    for run, rows in series(table(path, ("run", "second", "level_mm", "places_mm")), ("level_mm", "places_mm")).items():
        seen[run] = []
        for i, (value, several) in enumerate(rows):
            places = [number(cell) for cell in several.split(";")] if several.strip() else []
            assert None not in places and len(places) != 1 and not (places and value.strip()), (run, 10 * i, "a value and places, or one place")
            seen[run].append((number(value), places))
    return seen


def fires(path):
    return {run: [number(row[0]) for row in rows] for run, rows in series(table(path, ("run", "second", "fuel")), ("fuel",)).items()}


def off_line(rows):
    """[(place, value)] without their best straight line, and the line's rise for each place."""
    n = len(rows)
    x, y = sum(i for i, _ in rows) / n, sum(v for _, v in rows) / n
    slope = sum((i - x) * (v - y) for i, v in rows) / sum((i - x) ** 2 for i, _ in rows)
    return [v - y - slope * (i - x) for i, v in rows], slope


def compare(told, seen, late=0):
    """(miss, the plant's movement, size) over the values read, all without their lines. `late` moves the forecast to later times by so many stretches."""
    at = [i for i, y in enumerate(seen) if y is not None and 0 <= i - late < len(told)]
    ours, _ = off_line([(i, told[i - late]) for i in at])
    plant, _ = off_line([(i, seen[i]) for i in at])
    miss = math.sqrt(sum((x - y) ** 2 for x, y in zip(ours, plant)) / len(at))
    squares = sum(y * y for y in plant)
    return miss, math.sqrt(squares / len(at)), sum(x * y for x, y in zip(ours, plant)) / squares


def lateness(told, seen):
    """By how many stretches the forecast would have to be moved to later times to miss least. Every shift is judged over the same stretches of the record."""
    inner = [y if FAR <= i < SAMPLES - FAR else None for i, y in enumerate(seen)]
    return min(range(-FAR, FAR + 1), key=lambda late: (compare(told, inner, late)[0], abs(late)))


def swell(level, fire, seen):
    """Millimeters by which the level bends up in the minute after the fire grows by 1 kg/s: least squares of (rise in this minute - rise in the last) on
    (mean fire of this minute - mean fire of the last), over all minutes whose three levels were read. Steam under the water does that, mostly the steam in the tubes. Water that only warms bends it by about 0.3 of that."""
    pairs = []
    for i in range(MINUTE + 1, SAMPLES - MINUTE + 1):
        ends = (i - 1 - MINUTE, i - 1, i - 1 + MINUTE)
        if all(seen[k] is not None for k in ends):
            a, b, c = (level[k] for k in ends)
            pairs.append((sum(fire[i:i + MINUTE]) / MINUTE - sum(fire[i - MINUTE:i]) / MINUTE, a - 2 * b + c))
    if len(pairs) < SWELLS_FROM:
        return None
    x, y = sum(p for p, _ in pairs) / len(pairs), sum(q for _, q in pairs) / len(pairs)
    return sum((p - x) * (q - y) for p, q in pairs) / sum((p - x) ** 2 for p, _ in pairs)


def filled(told, rows, which):
    """The levels with each unclear sample at its place nearest to the forecast (`which` = min) or farthest from it (max), the line of the difference taken off."""
    clear = [(i, value - told[i]) for i, (value, _) in enumerate(rows) if value is not None]
    if not clear:
        return [None] * len(rows)
    _, slope = off_line(clear)
    x, y = sum(i for i, _ in clear) / len(clear), sum(v for _, v in clear) / len(clear)
    return [which(places, key=lambda q: abs(q - told[i] - y - slope * (i - x))) if places else value for i, (value, places) in enumerate(rows)]


def once(told, seen, fire, law, fill):
    """[(number, verdict, words)] of judgments 1 to 5 and of the feed water run (0, told only), and the facts behind them, for one way to fill the unclear samples."""
    found, facts = [], {}
    for run in FUEL + FEED + VALVE:
        rows = seen.get(run, [])
        clear, unclear = sum(value is not None for value, _ in rows), sum(bool(places) for _, places in rows)
        if clear < CLEAR or clear + unclear < ENOUGH:
            facts[run] = None
            continue
        plant = filled(told[run, "forl"], rows, fill) if fill else [value for value, _ in rows]
        laws = {name: compare(told[run, name], plant) for name in dict.fromkeys((law, *LAWS, *RIVALS))}
        facts[run] = {"read": clear, "unclear": unclear, "own": laws[law][1], "miss": 100 * laws[law][0] / laws[law][1], "size": laws[law][2], "late": lateness(told[run, law], plant),
                      "share": {name: 100 * m / own for name, (m, own, _) in laws.items()}, "swell": swell(plant, fire[run], plant), "told": swell(told[run, law], fire[run], plant)}

    def judge(number, runs, holds, words):
        if any(facts[run] is None for run in runs):
            found.append((number, UNDECIDED, "too few of the 300 values read in " + ", ".join(run for run in runs if facts[run] is None)))
        else:
            found.append((number, HOLDS if all(holds(facts[run]) for run in runs) else FAILS, "; ".join(f"{run} {words(facts[run])}" for run in runs)))

    def nearer(f):
        return all(f["miss"] + NEARER <= f["share"][rival] for rival in RIVALS)

    def rivals(f):
        return ", ".join(f"{rival} {f['share'][rival]:.1f}" for rival in RIVALS)

    judge(1, FUEL, lambda f: f["miss"] <= MISS_FUEL, lambda f: f"misses {f['miss']:.1f} in 100 of a movement of {f['own']:.1f} mm (limit {MISS_FUEL:.0f})")
    judge(2, FUEL, lambda f: SIZE[0] <= f["size"] <= SIZE[1] and abs(f["late"]) <= LATE, lambda f: f"foretold {f['size']:.3f} times as large as measured ({SIZE[0]} to {SIZE[1]}), best when moved by {10 * f['late']:+d} s (30)")
    judge(3, FUEL, nearer, lambda f: f"misses {f['miss']:.1f} against {rivals(f)}")
    if any(facts[run] is None or None in (facts[run]["swell"], facts[run]["told"]) for run in FUEL):
        found.append((4, UNDECIDED, "too few minutes read"))
    else:
        judge(4, FUEL, lambda f: SWELL[0] * f["told"] <= f["swell"] <= SWELL[1] * f["told"], lambda f: f"bends by {f['swell']:+.1f} mm in the minute after 1 kg/s more fuel, foretold {f['told']:+.1f} (half to double)")
    judge(5, VALVE, lambda f: f["miss"] <= MISS_VALVE and nearer(f), lambda f: f"misses {f['miss']:.1f} in 100 of {f['own']:.1f} mm (limit {MISS_VALVE:.0f}) against {rivals(f)}")
    judge(0, FEED, nearer, lambda f: f"misses {f['miss']:.1f} in 100 of {f['own']:.1f} mm against {rivals(f)}")
    return found, facts


WAYS = {"clear samples": None, "nearest places": min, "farthest places": max}


def verdicts(told, seen, fire, law="forl"):
    """[(number, verdict, words)]: what comes out the same whichever way the unclear samples are filled; the words are those of the clear samples."""
    ways = {name: once(told, seen, fire, law, fill) for name, fill in WAYS.items()}
    found = []
    for k, (number, verdict, words) in enumerate(ways["clear samples"][0]):
        others = {name: way[0][k] for name, way in ways.items()}
        if len({v for _, v, _ in others.values()}) > 1:
            verdict, words = UNDECIDED, " | ".join(f"{name}: {v}, {w}" for name, (_, v, w) in others.items())
        found.append((number, verdict, words))
    return found, {name: facts for name, (_, facts) in ways.items()}


def level(found):
    held = {n for n, verdict, _ in found if verdict == HOLDS}
    return 4 if {1, 2, 3, 4, 5} <= held else 3 if {3, 4} <= held else 2


def main():
    told, seen, fire = forecasts(sys.argv[1]), answers(sys.argv[2]), fires(sys.argv[3])
    found, facts = verdicts(told, seen, fire)
    for way, runs in facts.items():
        for run, f in runs.items():
            if f and (way == "clear samples" or f["unclear"]):
                print(f"{run:10} {way}: clear {f['read']}, unclear {f['unclear']} of 300; the plant moves {f['own']:.1f} mm; misses in 100 of it: " + ", ".join(f"{law} {share:.1f}" for law, share in f["share"].items()) + f"; size {f['size']:.3f}, moved by {10 * f['late']:+d} s")
    for n, verdict, words in found:
        print(f"judgment {n}: {verdict}: {words}" if n else f"feed water at high load, told and not judged: {words}")
    print(f"level {level(found)}")
    for law, meaning in (("as printed", "feed water at the printed 300 C"), ("drum and gauge", "the cold condenses steam in the drum, and a gauge is set on the given-up run"),
                         ("own pressure", "the plant's own pressure drives FORL's level, so that a miss of the flows is gone")):
        print(f"told, not judged: the same limits when {meaning}")
        for n, verdict, words in verdicts(told, seen, fire, law)[0]:
            print(f"  {law} {n}: {verdict}: {words}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
