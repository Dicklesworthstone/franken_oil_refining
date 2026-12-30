#!/usr/bin/env python3
"""Judges rule3.md: python3 -I judge3.py covered.tsv covered_width.tsv. Prints misses and no freezing point of a crude."""
import csv
import math
import sys

SLOPE, UPPER = 0.4606, 0.65
JUDGES = ["Liza", "Grane Blend", "Medanito", "Oseberg Blend", "Hebron", "Mondo", "Peregrino", "Troll Blend", "Njord Blend"]


def read(path):
    crudes = {}
    with open(path, encoding="utf-8") as lines:
        for row in csv.DictReader(lines, delimiter="\t"):
            celsius = lambda key, unit: (float(row[key].replace("−", "-")) - 32) / 1.8 if row[unit] == "F" else float(row[key].replace("−", "-"))
            crudes.setdefault(row["crude"], []).append((celsius("cut_from", "unit"), celsius("cut_to", "unit"), celsius("freezes", "freezes_unit")))
    return crudes


def foretold(cut, a, b, upper=UPPER):
    return cut[2] + SLOPE * (upper * (b - cut[1]) + (1 - upper) * (a - cut[0]))


def rms(misses):
    return math.sqrt(sum(m * m for m in misses) / len(misses))


crudes = read(sys.argv[1])
assert set(crudes) == {*JUDGES, "Mariner Blend"} and all(len(cuts) == 3 for cuts in crudes.values()), sorted(crudes)
light = {name: sorted(cuts)[0] for name, cuts in crudes.items()}
misses, steps, own = {}, {}, {}
for name, cuts in crudes.items():
    one, two, three = sorted(cuts)
    misses[name] = one[2] - foretold(two, *one[:2])
    steps[name] = two[2] - foretold(three, *two[:2])
    middle = [(cut[0] + cut[1]) / 2 for cut in (one, two, three)]
    own[name] = one[2] - (two[2] + (three[2] - two[2]) / (middle[2] - middle[1]) * (middle[0] - middle[1]))
flat = {name: light[name][2] - sum(light[other][2] for other in JUDGES if other != name) / (len(JUDGES) - 1) for name in JUDGES}
print("printed less foretold, K: the lightest cut from the middle one | told only: the middle one from the heaviest; with the crude's own slope; the flat number")
for name in [*JUDGES, "Mariner Blend"]:
    print(f"  {name}: {misses[name]:+.1f} | {steps[name]:+.1f}; {own[name]:+.1f}; " + (f"{flat[name]:+.1f}" if name in flat else "-"))
found, rival = rms([misses[n] for n in JUDGES]), rms(list(flat.values()))
print(f"1. root mean square {found:.2f} K, at most 4.4:", "holds" if found <= 4.4 else "fails")
print(f"2. flat number that knows the answers {rival:.2f} K:", "holds" if found < rival else "fails")
print(f"   told: middle from heaviest {rms([steps[n] for n in JUDGES]):.2f} K, own slope {rms([own[n] for n in JUDGES]):.2f} K, mean miss {sum(misses[n] for n in JUDGES) / len(JUDGES):+.2f} K")
kutubu = {(round(a), round(b)): (a, b, t) for a, b, t in read(sys.argv[2])["Kutubu"]}
assert set(kutubu) == {(140, 190), (140, 230), (190, 230)}, sorted(kutubu)
by = {}
for label, upper in [("the rule", UPPER), ("only the middle", 0.5), ("only the upper end", 1.0)]:
    pairs = [((190, 230), (140, 230)), ((140, 230), (140, 190))]
    two = [kutubu[to][2] - foretold(kutubu[of], *kutubu[to][:2], upper) for of, to in pairs]
    by[label] = rms(two)
    print(f"   Kutubu, {label}:", " ".join(f"{m:+.1f}" for m in two), f"root mean square {by[label]:.2f} K")
print("3. the width:", "holds" if by["the rule"] <= 4.4 and by["the rule"] < min(by["only the middle"], by["only the upper end"]) else "fails")
print(f"M, the largest miss to the warm side: {max(0.0, *(misses[n] for n in JUDGES)):.1f} K")
