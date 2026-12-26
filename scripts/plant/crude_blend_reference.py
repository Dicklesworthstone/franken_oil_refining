#!/usr/bin/env python3
"""Foretell the sulfur of a refinery's vacuum gas oil from its daily crude blend (RC-33.24). Writes
tests/fixtures/plant/crude_blend_reference.tsv.

    python3 scripts/plant/crude_blend_reference.py [--check | --score]

The gas oil of a day is the sum over the day's feeds of share times yield, from 360 to 540 °C, by mass. Part 1 takes the sulfur of each cut from
the laboratory. Part 2 knows only the sulfur of each whole crude and spreads it like the typical one of the 37 crudes of RC-33.20, relatives left
out. The plant measured 24 days. The rivals are a copy of the last measurement, and the sulfur of the whole blend times the ratio of the
first measured day.

`--check` compares with the table, `--score` prints the verdict and the variants, and without either the table is written.
"""
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_cuts_reference as typical_crudes
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "crude_blend_reference.tsv"
TOLERANCE = 2.59 / 16.4713  # wt% of sulfur: the standard error of the authors' equation 9 over its slope
# Which of the 37 crudes are relatives of a feed. The others have none among them.
RELATIVE = {"Urals": "Urals", "KEBCO": "Urals", "LSCO": "LSCO", "CPC": "CPC1", "Helm": "Helm", "Basrah Med": "Basrah H", "Arab Light": "Arab L", "Kirkuk AR": "Kirkuk"}


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


ROWS = {(r["quantity"], r["cut"]): r for r in table("crude_blend_cuts.tsv")}
FEEDS = list(next(iter(ROWS.values())))[2:]
SHARES = np.array([[float(r[f]) for f in FEEDS] for r in table("crude_blend.tsv")])
MEASURED = {int(r["day"]): float(r["measured"]) for r in table("gas_oil_sulfur.tsv")}
DAYS = np.array(sorted(MEASURED))
TRUTH = np.array([MEASURED[d] for d in DAYS])
WHOLE = np.array([float(ROWS["sulfur", "whole"][f]) for f in FEEDS])
CUTS = [(0, 70)] + [tuple(int(v) if v else None for v in cut.split("-")) for quantity, cut in ROWS if quantity == "yield up to the end"][1:] + [(550, None)]


def yields():
    """wt% of each cut in each feed. The table prints what has boiled up to the end of a cut."""
    up_to = np.array([[0.0 if ROWS["yield up to the end", f"{a}-{b}"][f] == "-" else float(ROWS["yield up to the end", f"{a}-{b}"][f]) for f in FEEDS] for a, b in CUTS[:-1]])
    return np.vstack([np.diff(up_to, axis=0, prepend=0.0), [float(ROWS["yield", "550-"][f]) for f in FEEDS]])


def between_neighbors(cells):
    """No sulfur is printed for 360 to 380 °C. It is the mean of both neighbors, or the next one's if there is no other."""
    at = CUTS.index((360, 380))
    cells[at] = [np.nanmean([a, b]) for a, b in zip(cells[at - 1], cells[at + 1])]
    return cells


def laboratory():
    cells = [[np.nan if (r := ROWS.get(("sulfur", f"{a}-{b or ''}"))) is None or r[f] == "-" else float(r[f]) for f in FEEDS] for a, b in CUTS]
    return between_neighbors(np.array(cells))


def typical():
    crudes = typical_crudes.table()
    cells = np.full((len(CUTS), len(FEEDS)), np.nan)
    for i, cut in enumerate(CUTS):
        if cut == (360, 380) or cut[0] < 100:  # naphtha is no part of a gas oil
            continue
        for k, feed in enumerate(FEEDS):
            cells[i, k] = WHOLE[k] * typical_crudes.sulfur_ratio(RELATIVE.get(feed, feed), cut, crudes)
    cells = between_neighbors(cells)
    # The residue is no whole crude: its cuts are scaled until they add up to its printed sulfur.
    k = FEEDS.index("Kirkuk AR")
    own = YIELDS[:, k] > 0
    cells[own, k] *= WHOLE[k] * YIELDS[own, k].sum() / (YIELDS[own, k] @ cells[own, k])
    return cells


YIELDS = yields()


def gas_oil(shares, sulfur, low=360, high=540):
    """Sulfur of the gas oil for each row of shares, wt%. A cut that a border divides counts in proportion."""
    part = np.array([max(0.0, min(b or 900, high) - max(a, low)) / ((b or 900) - a) for a, b in CUTS])
    kg = YIELDS * part[:, None]
    return shares @ np.nansum(kg * sulfur, axis=0) / (shares @ kg.sum(axis=0))


def rms(v):
    return float(np.sqrt(np.mean(np.square(v))))


def on(days):
    """The shares on some days; before the first day, those of the first."""
    return SHARES[np.maximum(np.asarray(days), 1) - 1]


def rivals():
    whole = SHARES @ WHOLE / SHARES.sum(axis=1)
    ratio = TRUTH[0] / whole[DAYS[0] - 1]
    return np.concatenate([[np.nan], TRUTH[:-1]]), ratio * whole


def score():
    lab, spread = laboratory(), typical()
    one, two = gas_oil(on(DAYS), lab), gas_oil(on(DAYS), spread)
    copy, ratio = rivals()
    ratio = ratio[DAYS - 1]
    late = SHARES[DAYS - 1, -1] > 0
    say = lambda name, v, extra="": print(f"   {name:<58}{rms((v - TRUTH)[1:]):.3f}   mean {np.mean((v - TRUTH)[1:]):+.3f}   before the residue {rms((v - TRUTH)[1:][~late[1:]]):.3f}, with it {rms((v - TRUTH)[1:][late[1:]]):.3f}{extra}")
    print(f"measured from {TRUTH.min():.3f} to {TRUTH.max():.3f} wt% on {len(TRUTH)} days, {late.sum()} of them with the residue; judged on the {len(TRUTH) - 1} that have one before them; tolerance {TOLERANCE:.3f}")
    print("parts 1 to 3, typical miss in wt%")
    say("1: with the laboratory's cuts", one)
    say("2: with the crude's own sulfur, spread as in a typical crude", two)
    say("rival: copy of the last measurement", copy)
    say("rival: the whole blend times the first day's ratio", ratio)
    held = [rms((one - TRUTH)[1:]) <= TOLERANCE and rms((one - TRUTH)[1:]) < min(rms((copy - TRUTH)[1:]), rms((ratio - TRUTH)[1:])), rms((two - TRUTH)[1:]) < rms((ratio - TRUTH)[1:])]
    print(f"part 4: part 1 {'holds' if held[0] else 'fails'}, part 2 {'holds' if held[1] else 'fails'}")
    print("   day measured  lab  typical  copy  ratio")
    for row in zip(DAYS, TRUTH, one, two, copy, ratio):
        print("   {:>3} {:>8.3f} {:>6.3f} {:>6.3f} {:>6.3f} {:>6.3f}".format(*row))
    print("part 6: variants of part 1, and of part 2")
    without = SHARES.copy()
    without[:, -1] = 0
    say("the residue left out", gas_oil(without[DAYS - 1], lab))
    say("   part 2", gas_oil(without[DAYS - 1], spread))
    weight = SHARES * np.array([float(ROWS["yield", "360-540"][f]) for f in FEEDS])
    say("tables 1 and 11 instead of S8 and S10", (weight @ np.array([float(ROWS["sulfur", "360-540"][f]) for f in FEEDS]) / weight.sum(axis=1))[DAYS - 1])
    say("the authors' own calculation", np.array([float(r["calculated_by_the_authors"]) for r in table("gas_oil_sulfur.tsv")]))
    say("one factor set on the first measurement", one * TRUTH[0] / one[0], f"   factor {TRUTH[0] / one[0]:.3f}")
    say("   part 2", two * TRUTH[0] / two[0], f"   factor {TRUTH[0] / two[0]:.3f}")
    for lag in (1, 2, 3):
        say(f"the feed of {lag} days before", gas_oil(on(DAYS - lag), lab))
    for span in (2, 3, 5, 7):
        say(f"the mean feed of {span} days", gas_oil(np.mean([on(DAYS - i) for i in range(span)], axis=0), lab))
    whole = lambda shares: shares @ WHOLE / shares.sum(axis=1)
    for span in (2, 3, 5, 7):
        feed = np.mean([on(DAYS - i) for i in range(span)], axis=0)
        say(f"rival: the ratio with the mean feed of {span} days", whole(feed) * TRUTH[0] / whole(feed)[0])
    without = SHARES[DAYS - 1] * (np.arange(len(FEEDS)) < len(FEEDS) - 1)
    say("rival: the ratio with the residue left out", whole(without) * TRUTH[0] / whole(without)[0])
    for low, high in ((350, 540), (370, 540), (360, 520), (360, 550)):
        say(f"gas oil from {low} to {high} °C", gas_oil(on(DAYS), lab, low, high))
    print("each feed's gas oil, wt% sulfur: laboratory, typical spread, table 11")
    for k, f in enumerate(FEEDS):
        alone = np.eye(len(FEEDS))[k : k + 1]
        print(f"   {f:<11}{gas_oil(alone, lab)[0]:6.3f} {gas_oil(alone, spread)[0]:6.3f} {float(ROWS['sulfur', '360-540'][f]):6.3f}")


def rows():
    one, two = gas_oil(SHARES, laboratory()), gas_oil(SHARES, typical())
    ratio = rivals()[1]
    return [(day + 1, one[day], two[day], ratio[day]) for day in range(len(SHARES))]


if __name__ == "__main__":
    if "--score" in sys.argv[1:]:
        score()
        sys.exit()
    found = rows()
    if "--check" in sys.argv[1:]:
        kept = [line.split("\t") for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [int(k[0]) for k in kept] == [r[0] for r in found]
        worst = greatest(abs(a - float(b)) for new, old in zip(found, kept) for a, b in zip(new[1:], old[1:]))
        print(f"{len(found)} rows, largest difference {worst:.1e}")
        sys.exit(1 if not worst <= 1e-6 else 0)
    lines = ["day\twith_the_cuts\twith_the_whole\tratio"] + ["\t".join([str(r[0]), *(f"{v:.6f}" for v in r[1:])]) for r in found]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(found)} rows")
