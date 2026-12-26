#!/usr/bin/env python3
"""Does a naphtha's composition follow from its density and boiling range? The second calculation of RC-33.48. It writes nothing.

    python3 scripts/plant/naphtha_reference.py [--choose] [--check] [--score] [--after] [--records chemicals-1.5.2.tar.gz]

`--choose` scores the two laws of the rule, and four that are none, on the seven naphthas that choose between them. `--check` calculates
tests/fixtures/plant/naphtha_forecast.tsv again. `--score` compares that forecast with the Kurdish analyses that were opened after it was posted.
`--after` repeats the score with the shape that FORL measured for a crude's Watson factor. That was looked at once the answers were known.
`--records` derives naphtha_hydrocarbons.tsv from the package's archive and compares. What a wrong naphtha does to a reformer shows
`reformer_reference.py --naphtha`.

Law A is that of Riazi and Daubert for light fractions (1980) as US patent 8,332,162 B2 prints it in equations 27 to 32, with one constant set right, and
with their law of 1987 for the refractive index as Palichev and others print it (Processes 2023, 11, 2328, equation 2). Law B takes the densities of
paraffins, naphthenes and aromatics at the cut's boiling point and one number for the aromatics' part of the rings. The forecast is law B's.
"""
import csv
import io
import re
import sys
import tarfile
from math import exp, log, sqrt
from pathlib import Path

import numpy as np
from gaps import greatest

ROOT = Path(__file__).resolve().parents[2]
PLANT = ROOT / "tests/fixtures/plant"
FAMILIES = ("paraffin", "naphthene", "aromatic")
SHARES = ("paraffins", "naphthenes", "aromatics")
ZERO = 273.15
WATER_60F = 0.99902  # g/cm3
BENZENE_C = 80.08  # no aromatic boils below it
PART = 0.386  # the aromatics' part of the rings that boil above benzene, set on the seven naphthas
LOW_C, HIGH_C = 93.0, 225.0  # the middles of the two wide cuts whose densities the Kurdish paper prints, the first from pentane's 36 degC
PENTANE_C, LIGHT_C = 36.0, 58.0  # where a cut "C5 to 80 degC" begins, and its middle
CHOOSING = ("leona-1", "leona-2", "leona-3", "merey-1", "merey-2", "merey-3", "pashikanti-typical")
JUDGING = ("taq-taq", "kirkuk", "tawke")
POSTED_AS = {"taq-taq": "TQ1", "kirkuk": "Kirkuk", "tawke": "Tawke"}


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {(r["case"], r["quantity"]): r for r in table("figures.tsv") if r["case"].startswith("naphtha/")}


def printed(case, quantity):
    return float(FIGURES[f"naphtha/{case}", quantity]["printed"].lstrip("<").replace("\N{MINUS SIGN}", "-"))


def kelvin(case, quantity):
    value = printed(case, quantity)
    return (value - 32) / 1.8 + ZERO if FIGURES[f"naphtha/{case}", quantity]["unit"] == "degF" else value + ZERO


OILS = table("naphtha_hydrocarbons.tsv")


def curve(family, column):
    own = [r for r in OILS if r["family"] == family]
    return np.polyfit([float(r["boiling_k"]) - 400 for r in own], [float(r[column]) for r in own], 2)


GRAVITY = {f: curve(f, "gravity_60f") for f in FAMILIES}
MASS = {f: curve(f, "kg_kmol") for f in FAMILIES}
FLOWING = [(float(r["boiling_k"]), float(r["cst_100f"])) for r in OILS if r["cst_100f"] != "-"]
VISCOSITY = np.polyfit([t - 400 for t, _ in FLOWING], [log(v) for _, v in FLOWING], 2)


def at(curves, k):
    return [float(np.polyval(curves[f], k - 400)) for f in FAMILIES]


def constants(rows, columns):
    return [[printed("riazi-daubert-1980", f"{row}_{column}") for column in columns] for row in rows]


LAW = constants(SHARES, ("constant", "intercept", "viscosity_gravity"))
LAW[1][2] = 0.627  # The patent prints 0.672. Only with these two digits exchanged do the three shares add up to 1 whatever goes in.
if any(abs(sum(row[i] for row in LAW) - (i == 0)) > 1e-9 for i in range(3)):
    sys.exit("the constants of law A do not add up")
THICK = constants(("viscosity_gravity",), ("constant", "gravity", "viscosity"))[0]
FACTOR, OF_BOILING, OF_GRAVITY = (printed("riazi-daubert-1987", q) for q in ("factor", "boiling_point_exponent", "gravity_exponent"))


def law_a(k, gravity):
    i = FACTOR * (1.8 * k) ** OF_BOILING * gravity**OF_GRAVITY
    intercept = sqrt((1 + 2 * i) / (1 - i)) - (gravity * WATER_60F - 0.0042) / 2  # the density at 20 degC is 0.0042 lower
    thick = THICK[0] + THICK[1] * gravity + THICK[2] * exp(float(np.polyval(VISCOSITY, k - 400)))
    moles = [a + b * intercept + c * thick for a, b, c in LAW]
    volumes = [max(m, 0) * w / g for m, w, g in zip(moles, at(MASS, k), at(GRAVITY, k))]
    return [100 * v / sum(volumes) for v in volumes]


def law_b(k, gravity, above, part=PART):
    """`above`: the part of the cut that boils above benzene."""
    p, n, a = at(GRAVITY, k)
    part *= above
    rings = (gravity - p) / (part * a + (1 - part) * n - p)
    return [100 * (1 - rings), 100 * rings * (1 - part), 100 * rings * part]


def clipped_b(k, gravity, above, part):
    share = law_b(k, gravity, above, part)
    rings = min(max(100 - share[0], 0.0), 100.0)
    return [100 - rings, rings * (1 - part * above), rings * part * above]


def choosing(case):
    """Boiling point, gravity, part above benzene and the analysis in volume percent."""
    marks = [kelvin(case, f"d86_{share}") for share in (10, 30, 50, 70, 90)]
    k = sum(marks) / 5
    ends = [marks[0] - (marks[1] - marks[0]) / 2, *marks, marks[4] + (marks[4] - marks[3]) / 2]
    above = 1 - float(np.interp(BENZENE_C + ZERO, ends, [0, 10, 30, 50, 70, 90, 100])) / 100
    volumes = [printed(case, share) / g for share, g in zip(SHARES, at(GRAVITY, k))]
    return k, printed(case, "specific_gravity"), above, [100 * v / sum(volumes) for v in volumes]


SEVEN = {case: choosing(case) for case in CHOOSING}


def rms(pairs):
    return sqrt(sum((x - y) ** 2 for a, b in pairs for x, y in zip(a, b)) / sum(len(b) for _, b in pairs))


def best_part(cases, steps=1000):
    def miss(part):
        return rms([(clipped_b(k, g, above, part), found) for k, g, above, found in (SEVEN[c] for c in cases)])

    return min((i / steps for i in range(steps + 1)), key=miss)


def straight(cases, terms):
    x = np.array([terms(*SEVEN[c][:2]) for c in cases])
    beta = np.linalg.lstsq(x, np.array([SEVEN[c][3] for c in cases]), rcond=None)[0]
    return lambda k, gravity, above: list(np.array(terms(k, gravity)) @ beta)


def made_b(cases):
    part = best_part(cases, 200)
    return lambda k, gravity, above: clipped_b(k, gravity, above, part)


def half(cases):
    b, line = made_b(cases), straight(cases, lambda k, g: (1, k - 400))
    return lambda *cut: [(x + y) / 2 for x, y in zip(b(*cut), line(*cut))]


CANDIDATES = {
    "law A": lambda cases: lambda k, gravity, above: law_a(k, gravity),
    "law B": made_b,
    "one mean": lambda cases: straight(cases, lambda k, g: (1,)),
    "line in boiling point": lambda cases: straight(cases, lambda k, g: (1, k - 400)),
    "line in density": lambda cases: straight(cases, lambda k, g: (1, g - 0.75)),
    "half B, half line": half,
}


def choose():
    print("naphtha                 K  density, the same from the analysis   volume percent of paraffins, naphthenes, aromatics")
    for case, (k, gravity, _, found) in SEVEN.items():
        back = sum(v * g for v, g in zip(found, at(GRAVITY, k))) / 100
        print(f"{case:20s}{k:6.1f}   {gravity:.4f} {back:.4f}   " + " ".join(f"{x:5.1f}" for x in found))
    print(f"aromatic part of the rings above benzene: {best_part(CHOOSING):.3f}")
    print("root mean square miss, volume points      all seven   one source left out   the two crudes, each without itself")
    for name, make in CANDIDATES.items():
        inside = make(CHOOSING)
        pairs = {}
        for source in ("leona", "merey", "pashikanti"):
            law = make([c for c in CHOOSING if not c.startswith(source)])
            pairs[source] = [(law(*SEVEN[c][:3]), SEVEN[c][3]) for c in CHOOSING if c.startswith(source)]
        print(f"{name:40s}{rms([(inside(*v[:3]), v[3]) for v in SEVEN.values()]):9.2f}{rms(sum(pairs.values(), [])):18.2f}{rms(pairs['leona'] + pairs['merey']):22.2f}")


def watson(celsius, gravity):
    return (1.8 * (celsius + ZERO)) ** (1 / 3) / gravity


def cuts(crude):
    """Number, first and last degC of each cut; None for pentane."""
    for i in (1, 2, 3):
        first = printed(f"{crude}-{i}", "cut_from") if i > 1 else None
        yield i, first, printed(f"{crude}-{i}", "cut_to")


def forecast():
    line = straight(CHOOSING, lambda k, g: (1, k - 400))
    for crude in JUDGING:
        low = watson(LOW_C, printed(crude, "gravity_to_150"))
        high = watson(HIGH_C, printed(crude, "gravity_150_to_300"))
        for i, first, last in cuts(crude):
            celsius = LIGHT_C if first is None else (first + last) / 2
            factor = low + (high - low) * max(0.0, celsius - LOW_C) / (HIGH_C - LOW_C)
            k = celsius + ZERO
            gravity = (1.8 * k) ** (1 / 3) / factor
            above = min(1.0, max(0.0, (last - BENZENE_C) / (last - (first or PENTANE_C))))
            near = [min((c for c in CHOOSING if c.startswith(s)), key=lambda c: abs(SEVEN[c][0] - k)) for s in ("leona", "merey")]
            b, simple = law_b(k, gravity, above), line(k, gravity, above)
            laws = {"B": b, "rival": [sum(x) / 2 for x in zip(*(SEVEN[c][3] for c in near))], "A": law_a(k, gravity), "line": simple,
                    "half": [(x + y) / 2 for x, y in zip(b, simple)]}
            for law, values in laws.items():
                yield (POSTED_AS[crude], f"{'C5' if first is None else round(first)}-{round(last)}", law), [k, gravity, *values]


COLUMNS = ("kelvin", "density", *SHARES)
POSTED = {(r["crude"], r["cut"], r["law"]): [float(r[c]) for c in COLUMNS] for r in table("naphtha_forecast.tsv")}


def check():
    again = dict(forecast())
    if again.keys() != POSTED.keys():
        sys.exit("the forecast has other cuts")
    apart = [greatest(abs(again[key][i] - POSTED[key][i]) for key in POSTED) for i in range(5)]
    print(f"{len(POSTED)} rows calculated again; largest differences: {apart[0]:.1e} K, {apart[1]:.1e} in density, {max(apart[2:]):.1e} volume points")
    if apart[0] > 0.006 or apart[1] > 1e-6 or max(apart[2:]) > 1e-3:
        sys.exit("the forecast does not come out again")


def analyses():
    """The Kurdish analyses whose four numbers add up to between 97 and 103."""
    out = {}
    for crude in JUDGING:
        for i, first, last in cuts(crude):
            case = f"{crude}-{i}"
            first_row = "iso_paraffins" if crude == "tawke" else "paraffins"
            values = [printed(case, q) for q in (first_row, "naphthenes", "aromatics")]
            whole = sum(values) + (printed(case, "olefins") if (f"naphtha/{case}", "olefins") in FIGURES else 0)
            if 97 <= whole <= 103:
                out[POSTED_AS[crude], f"{'C5' if first is None else round(first)}-{round(last)}"] = values
    return out


def report(laws):
    found = analyses()
    print("root mean square miss, volume points   all    to 80 degC   above 80 degC   paraffins naphthenes aromatics")
    for name, law in laws.items():
        pairs = {cut: (law[cut], found[cut]) for cut in found}
        light = [p for cut, p in pairs.items() if cut[1].startswith("C5")]
        rest = [p for cut, p in pairs.items() if not cut[1].startswith("C5")]
        each = [rms([([a[i]], [b[i]]) for a, b in pairs.values()]) for i in range(3)]
        print(f"{name:36s}{rms(list(pairs.values())):6.2f}{rms(light):12.2f}{rms(rest):16.2f}" + "".join(f"{x:11.2f}" for x in each))


def score():
    found = analyses()
    print(f"{len(found)} of 9 cuts are whole: " + ", ".join(" ".join(cut) for cut in found))
    names = {"B": "law B, the forecast", "rival": "rival: nearest Venezuelan cuts", "A": "law A", "line": "line in boiling point", "half": "half B, half line"}
    report({title: {key[:2]: v[2:] for key, v in POSTED.items() if key[2] == law} for law, title in names.items()})


def shape():
    """The table WATSON_SHAPE of forl-unitops: the upper end of a cut in degC and its factor over that of the crude."""
    text = (ROOT / "crates/forl-unitops/src/crude/cuts.rs").read_text(encoding="utf-8").split("pub const WATSON_SHAPE", 1)[1].split("\n];", 1)[0]
    pairs = [(float(a), float(b)) for a, b in re.findall(r"\[([\d.]+), ([\d.]+)\]", text)]
    return lambda celsius: next(ratio for end, ratio in pairs if celsius <= end)


def after():
    ratio = shape()
    middles = lambda first, last, n: [first + (last - first) * (i + 0.5) / n for i in range(n)]
    laws = {"law B": {}, "law A": {}}
    for crude in JUDGING:
        own = {}
        for first, last, name in ((PENTANE_C, 150.0, "gravity_to_150"), (150.0, 300.0, "gravity_150_to_300")):
            steps = middles(first, last, 200)
            own[name] = sum(watson(t, 1) / ratio(t) for t in steps) / 200 / printed(crude, name)
        for i, first, last in cuts(crude):
            steps = middles(first or PENTANE_C, last, 100)
            gravity = sum(watson(t, 1) / ratio(t) / own["gravity_to_150" if t <= 150 else "gravity_150_to_300"] for t in steps) / 100
            k = (LIGHT_C if first is None else (first + last) / 2) + ZERO
            above = min(1.0, max(0.0, (last - BENZENE_C) / (last - (first or PENTANE_C))))
            cut = POSTED_AS[crude], f"{'C5' if first is None else round(first)}-{round(last)}"
            laws["law B"][cut], laws["law A"][cut] = law_b(k, gravity, above), law_a(k, gravity)
            if cut in analyses():
                found = analyses()[cut]
                back = sum(v * g for v, g in zip(found, at(GRAVITY, k))) / sum(found)
                print(f"{cut[0]:7s}{cut[1]:8s} density {gravity:.4f}, from the analysis {back:.4f}")
    print("with FORL's own shape of the Watson factor, looked at after the answers were known:")
    report(laws)
    kept = dict(GRAVITY)
    GRAVITY.update({f: curve(f, "gravity_60f_right") for f in FAMILIES})
    again = {key[:2]: v[2:] for key, v in forecast() if key[2] == "B"}
    print("the forecast with the four misread densities set right:")
    report({"law B": again})
    GRAVITY.update(kept)


def records(path):
    """Gravity at 60 degF from Perry's equation 105 where the package has it. Elsewhere from the one value of its CRC table, whose measuring temperature the
    package has glued to the density as two more digits (875.525 stands for 0.8755 g/cm3 at 25 degC). Those get 0.00085 g/cm3 per K; the others have 0.00070
    to 0.00100. Four densities have fewer decimals (687.21 stands for 0.687 at 21 degC) and were misread before the forecast was posted. The table keeps what
    the forecast was made with and has the right value beside it. Viscosities at 100 degF are Perry's too."""
    archive = tarfile.open(path)

    def read(name):
        text = archive.extractfile("chemicals-1.5.2/chemicals/" + name).read().decode("utf-8", "replace")
        return {r["CAS"]: r for r in csv.DictReader(io.StringIO(text), delimiter="\t")}

    single = read("Misc/Physical Constants of Organic Compounds.csv")
    equation = read("Density/Perry Parameters 105.tsv")
    flowing = read("Viscosity/Table 2-313 Viscosity of Inorganic and Organic Liquids.tsv")

    def density(cas, k, mass):
        c = [float(equation[cas][f"C{i}"]) for i in (1, 2, 3, 4)]
        return c[0] / c[1] ** (1 + (1 - k / c[2]) ** c[3]) * mass / 1e6

    worst = [0.0, 0.0, 0.0]
    for row in OILS:
        cas, mass = row["cas"], float(row["kg_kmol"])
        worst[0] = greatest(worst[0], abs(float(single[cas]["Tb"]) - float(row["boiling_k"])))
        if row["gravity_from"] == "equation":
            gravity = density(cas, 288.706, mass)
        else:
            digits = f"{float(single[cas]['rho']) / 1000:.6f}"[2:].rstrip("0")
            places = 4 if len(digits) == 6 or digits[4:] == "2" else len(digits) - 2
            celsius = int(digits[places:].ljust(2, "0"))
            gravity = (float("0." + digits[:places]) + 0.00085 * (celsius + ZERO - 288.706)) / WATER_60F
            worst[1] = greatest(worst[1], abs(gravity - float(row["gravity_60f_right"])))
            if (row["gravity_from"] == "misread") != (places < 4):
                sys.exit(f"{row['substance']}: {digits}")
            if places < 4:  # the forecast took four decimals and 25 degC for these
                gravity = (float("0." + digits[:4]) + 0.00085 * (298.15 - 288.706)) / WATER_60F
            gravity *= WATER_60F
        worst[1] = greatest(worst[1], abs(gravity / WATER_60F - float(row["gravity_60f"])))
        if row["cst_100f"] != "-":
            c, k = [float(flowing[cas][f"C{i}"]) for i in range(1, 6)], 310.928
            thick = exp(c[0] + c[1] / k + c[2] * log(k) + (c[3] * k ** c[4] if c[3] else 0.0))
            worst[2] = greatest(worst[2], abs(thick / density(cas, k, mass) * 1e3 - float(row["cst_100f"])))
    print(f"{len(OILS)} hydrocarbons; largest differences: {worst[0]:.1e} K, {worst[1]:.1e} in density, {worst[2]:.1e} cSt")
    if max(worst[:2]) > 1e-7 or worst[2] > 1e-4 or any((row["cas"] in equation) != (row["gravity_from"] == "equation") for row in OILS):
        sys.exit("the table does not come from this archive")


if __name__ == "__main__":
    options = {"--choose": choose, "--check": check, "--score": score, "--after": after}
    words = sys.argv[1:] or ["--check"]
    while words:
        word = words.pop(0)
        if word == "--records" and words:
            records(words.pop(0))
        elif word in options:
            options[word]()
        else:
            sys.exit(__doc__)
