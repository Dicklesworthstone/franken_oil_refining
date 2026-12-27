#!/usr/bin/env python3
"""Mixtures of oils from two papers beside two rules: volumes add up, and an index of viscosity adds up by weight. The second calculation of RC-33.85.

    python3 scripts/plant/mixtures_reference.py [--table FILE] --apart | --forecast | --judge | --check [--stamped FILE]

Boadu mixed diesel and kerosene of the Tema refinery in steps of 5 in 100 and measured densities and viscosities (JASEM 2019, 23(7)). Stratiev and others thinned
three residues of the Burgas refinery with four cutter stocks (Processes 2023, 11, 1733). Their measured densities stand in a table, their viscosities as marks in
Figure 4. When the marks were read, after the rule and the forecast had been stamped, they turned out to be the authors' own calculation with the index that stands
here too, so judgment 2 says nothing about oils. A third source, the assays of Leona and Merey (Oil and Gas Journal, 9 June 1997), prints cuts and residues of the
same crude, and a residue is a mixture of the cut above it and the residue below.

`--forecast` prints what the rules give for all of them from the parts alone. `--apart` prints how the figure is read and how far each guess lies from the
forecast, which needs no answer. `--judge` holds everything against what was measured and prints judgments 1 to 6. `--check` does the same and compares the
forecast with the one that was stamped before the mixtures were read. It shares no code with FORL. Only this text differs from the program that the rule names by
its hash; evidence/RC-33.85 holds that one.
"""
import csv
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
STAMPED = PLANT / "mixtures_forecast.tsv"
TEMA, BURGAS, THINNED = "tema-mixtures", "burgas-mixtures", "burgas-thinned"
RESIDUES, CUTTERS = ("vtb-a", "vtb-b", "vtb-c"), ("lco", "hco", "slo", "diesel")
# Is a share along the axis of Figure 4 one of the weight or of the volume?
READINGS = ("weight", "volume")
FIGURE = {how: f"burgas viscosity ({how})" for how in READINGS}
# How many mixtures the sources show for each pair of parts.
LISTED = {"vtb-a": 3, "vtb-b": 4, "vtb-c": 3}
MARKS = 4
STEPS = range(5, 100, 5)
# How many of them a verdict needs. Of the figure every mark has to be there, and three quarters of those that are mixtures have to be fine enough to read.
LEAST = {"tema viscosity": 15, "tema density": 15, "burgas density": 32, "burgas regular": 32, "residue viscosity": 4, "line viscosity": 5}
# The limits: the natural logarithm of foretold over measured for viscosities, kg/m³ for densities.
LIMIT = {"tema viscosity": 0.03, "tema density": 1.0, "burgas density": 2.0, "residue viscosity": 0.15, "line viscosity": 0.05} | dict.fromkeys(FIGURE.values(), 0.20)
NEARER, SAME_KG_M3, SAME_OF = 0.8, 0.3, 0.9
# A guess can only lose to a true rule if it lies this far from the forecast: 0.8 * sqrt(limit² + apart²) = limit.
TELLS = 0.75
# A mark this near to 0 or 100 is a part and no mixture, in points of the share.
PURE = 1.0
# One reading of the shares counts if it fits the table's this well, and the other misses it by that much.
FITS, MISFITS = 0.5, 1.0
# One step of the drawing, as a part of its upright axis: a mark and a line are each placed to 0.06 points, and the shortest axis has 120. A mark is coarse if a step
# is more than a tenth of what the rule foretells for it. Then it counts with the smallest miss that its reading allows, and it can never help: the limits have to
# hold over the fine marks alone and over all of them.
STEP, COARSE = 1 / 1000, 0.10
# A mark of a pure residue has to show the viscosity that the table prints for it.
STANDS = 0.10
# A cut that its page prints as hardly thinner at 210 °F than at 140 °F. No oil does that, so its viscosity at 210 °F comes from the line of the cut below it.
MISPRINTED = ("crude/leona-9", "viscosity_210F")
FAHRENHEIT = (100, 122, 140, 210)
# Every unit that may stand beside a number here, and what it is worth.
KINDS = (
    (r"density", {"kg/m3": 1, "g/cm3": 1000}),
    (r"density_above_regular", {"kg/m3": 1}),
    (r"viscosity(_\d+[CF]|_top)?", {"mm2/s": 1, "cSt": 1}),
    (r"share_(diesel|cutter|needed)", {"%": 1}),
    (r"volume_share_cutter", {"1": 1}),
    (r"yield", {"wt%": 1}),
)
DENSITIES = (600, 1200)


def index(cst):
    """Refutas without its two constants, which fall out of every average."""
    return math.log(math.log(cst + 0.8))


def viscosity(i):
    return math.exp(math.exp(i)) - 0.8


def mixed(parts, of=index, back=viscosity):
    """[(weight, cSt)]"""
    return back(sum(w * of(v) for w, v in parts) / sum(w for w, _ in parts))


def chevron(volumes, cst, rho):
    """Chevron's index by volume, of the dynamic viscosity in mPa s, as Soleimani and others print it (IJCCE 2021)."""
    volume = sum(volumes)
    logs = [math.log10(v * r / 1000) for v, r in zip(cst, rho)]
    mean = sum(share / volume * one / (3 + one) for share, one in zip(volumes, logs))
    return 10 ** (3 * mean / (1 - mean)) * 1000 / (sum(share / volume * r for share, r in zip(volumes, rho)))


RULES = {
    "forl": (index, viscosity),
    "logarithms": (math.log, math.exp),
    "plain average": (float, float),
}
GUESSES = {
    "tema viscosity": ("logarithms", "plain average", "larger part"),
    "tema density": ("larger part",),
    "burgas density": ("by weight", "larger part"),
} | dict.fromkeys(FIGURE.values(), ("logarithms", "plain average", "index by volume", "Chevron by volume"))


def kelvin(fahrenheit):
    return (fahrenheit - 32) / 1.8 + 273.15


def z(cst):
    """ASTM D341 above 0.9 cSt."""
    return cst + 0.7 + math.exp(-1.14883 - 2.65868 * cst) - math.exp(-0.0038138 - 12.5645 * cst)


def along(t, first, last, slope=None):
    """log log z falls in a straight line with log T, through two points [K, cSt], or through one with the slope of another oil."""
    height = lambda v: math.log(math.log(z(v)))
    if slope is None:
        slope = (height(last[1]) - height(first[1])) / (math.log(last[0]) - math.log(first[0]))
    want = math.exp(math.exp(height(first[1]) + slope * (math.log(t) - math.log(first[0]))))
    low, high = 0.5, 1e9
    if not z(low) < want < z(high):
        raise SystemExit(f"no viscosity on the line at {t} K")
    for _ in range(200):
        middle = math.sqrt(low * high)
        low, high = (middle, high) if z(middle) < want else (low, middle)
    return math.sqrt(low * high), slope


def number(printed, what):
    """A comma only parts thousands. Burgas prints some densities as 1.0123 and others as 1.012.3, both under kg/m³."""
    text = printed.strip().replace("−", "-")
    if re.fullmatch(r"-?\d{1,3}(,\d{3})+(\.\d+)?", text):
        text = text.replace(",", "")
    elif re.fullmatch(r"1\.\d{3}\.\d+", text):
        text = text.replace(".", "", 1)
    if not re.fullmatch(r"-?\d+(\.\d+)?", text):
        raise SystemExit(f"{what} is no number: {printed}")
    return float(text)


def figures(path):
    """{case: {quantity: number}} in kg/m³, mm²/s, and shares in 100."""
    out = {}
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            case, quantity = r["case"], r["quantity"]
            if not (any(f"/{study}/" in case for study in (TEMA, BURGAS, THINNED)) or case.startswith(("crude/", "residue/"))):
                continue
            units = next((units for pattern, units in KINDS if re.fullmatch(pattern, quantity)), None)
            if units is None:
                continue
            what = f"{case} {quantity}"
            if r["unit"] not in units:
                raise SystemExit(f"{what} in {r['unit']}, a unit that is not known here")
            if quantity in out.setdefault(case, {}):
                raise SystemExit(f"{what} stands twice")
            value = units[r["unit"]] * number(r["printed"], what)
            if quantity == "density" and not DENSITIES[0] < value < DENSITIES[1]:
                raise SystemExit(f"{what} is {value} kg/m3")
            out[case][quantity] = value
    return out


def positive(value, what):
    if not (math.isfinite(value) and value > 0):
        raise SystemExit(f"{what} is {value}")
    return value


def within(share, what):
    if not 0 < share < 1:
        raise SystemExit(f"{what} is {share}")
    return share


def of_study(known, head, study):
    """[(name, row)] of the cases `head/study/name`."""
    start = f"{head}/{study}/"
    return [(case[len(start):], row) for case, row in known.items() if case.startswith(start)]


def pair(name):
    """`vtb-a-lco-3`: which residue, and which cutter."""
    thick, cutter = name[:5], name[6:].rsplit("-", 1)[0]
    if thick not in RESIDUES or cutter not in CUTTERS:
        raise SystemExit(f"{name} is no mixture of Burgas")
    return thick, cutter


def part(known, study, name, quantity):
    return positive(known.get(f"component/{study}/{name}", {}).get(quantity, math.nan), f"{name} {quantity}")


def tema(known):
    """{(mixture, quantity, who): number}. Shares are of the volume."""
    out = {}
    for name, row in of_study(known, "blend", TEMA):
        d = within(row["share_diesel"] / 100, f"{name} share_diesel")
        rho, thick = ({k: part(known, TEMA, k, q) for k in ("diesel", "kerosene")} for q in ("density", "viscosity"))
        weights = [(d * rho["diesel"], thick["diesel"]), ((1 - d) * rho["kerosene"], thick["kerosene"])]
        out[name, "tema density", "forl"] = d * rho["diesel"] + (1 - d) * rho["kerosene"]
        for who, (of, back) in RULES.items():
            out[name, "tema viscosity", who] = mixed(weights, of, back)
        out[name, "tema viscosity", "index by volume"] = mixed([(d, thick["diesel"]), (1 - d, thick["kerosene"])])
        for quantity, of_part in (("tema viscosity", thick), ("tema density", rho)):
            out[name, quantity, "larger part"] = of_part["diesel"] if d >= 0.5 else of_part["kerosene"]
    return out


def read_as(known):
    """Which readings of the figure's shares count, and how far each lies from the table: of `vtb-b` the table lists four mixtures with every cutter, and the figure
    shows four marks. One reading alone counts only if it fits and the other does not."""
    gaps = {how: [] for how in READINGS}
    for cutter in CUTTERS:
        listed = sorted(row["volume_share_cutter"] for name, row in of_study(known, "blend", BURGAS) if pair(name) == ("vtb-b", cutter))
        drawn = sorted(row["share_cutter"] for name, row in of_study(known, "blend", THINNED) if pair(name) == ("vtb-b", cutter))
        if len(listed) == len(drawn) == LISTED["vtb-b"]:
            heavy, light = part(known, BURGAS, "vtb-b", "density"), part(known, BURGAS, cutter, "density")
            for v, x in zip(listed, drawn):
                gaps["volume"].append(abs(x - 100 * v))
                gaps["weight"].append(abs(x - 100 * v * light / (v * light + (1 - v) * heavy)))
    mean = {how: sum(g) / len(g) if g else math.nan for how, g in gaps.items()}
    for how, other in (READINGS, READINGS[::-1]):
        if len(gaps[how]) >= 8 and mean[how] <= FITS and mean[other] >= MISFITS:
            return (how,), mean, len(gaps[how])
    return READINGS, mean, len(gaps["weight"])


def burgas(known):
    """Densities by the share of the volume that the page prints, viscosities by both readings of the figure's share, and the cutter that a residue needs to
    reach the limit of fuel oil."""
    out = {}
    for name, row in of_study(known, "blend", BURGAS):
        thick, cutter = pair(name)
        v = within(row["volume_share_cutter"], name)
        heavy, light = part(known, BURGAS, thick, "density"), part(known, BURGAS, cutter, "density")
        w = v * light / (v * light + (1 - v) * heavy)
        out[name, "burgas density", "forl"] = v * light + (1 - v) * heavy
        out[name, "burgas density", "by weight"] = w * light + (1 - w) * heavy
        out[name, "burgas density", "larger part"] = light if v >= 0.5 else heavy
        out[name, "burgas regular", "forl"] = v * light + (1 - v) * heavy
    for name, row in of_study(known, "blend", THINNED):
        share = row["share_cutter"] / 100
        if not -PURE / 100 <= share <= 1 + PURE / 100:
            raise SystemExit(f"{name} share_cutter is {share}")
        share = min(max(share, 0.0), 1.0)
        rho, cst = ([part(known, BURGAS, who, q) for who in reversed(pair(name))] for q in ("density", "viscosity_80C"))
        for how in READINGS:
            volumes = [s / r for s, r in zip((share, 1 - share), rho)] if how == "weight" else [share, 1 - share]
            weights = [s * r for s, r in zip(volumes, rho)]
            for who, (of, back) in RULES.items():
                out[name, FIGURE[how], who] = mixed(list(zip(weights, cst)), of, back)
            out[name, FIGURE[how], "index by volume"] = mixed(list(zip(volumes, cst)))
            out[name, FIGURE[how], "Chevron by volume"] = chevron(volumes, cst, rho)
    limit = part(known, BURGAS, "fuel-oil", "viscosity")
    for thick in RESIDUES:
        for cutter in CUTTERS:
            heavy, light = part(known, BURGAS, thick, "viscosity_80C"), part(known, BURGAS, cutter, "viscosity_80C")
            if not light < limit < heavy:
                raise SystemExit(f"{thick} with {cutter}: the limit {limit} does not lie between {light} and {heavy}")
            for who, (of, _) in RULES.items():
                out[f"{thick}-{cutter}", "burgas share", who] = 100 * (of(heavy) - of(limit)) / (of(heavy) - of(light))
    return out


def crude_page(known):
    """Residues at 210 °F from the cut above and the residue below, and the middle one of three temperatures from the outer two."""
    out, at = {}, {f: f"viscosity_{f}F" for f in FAHRENHEIT}
    for crude in ("leona", "merey"):
        cuts = {n: known.get(f"crude/{crude}-{n}", {}) for n in (7, 8, 9)}
        rest = {f: known.get(f"residue/{crude}-{f}", {}) for f in (756, 862)} | {968: known.get(f"crude/{crude}-10", {})}
        for n, whole, below in ((7, 650, 756), (8, 756, 862), (9, 862, 968)):
            case = f"crude/{crude}-{n}"
            thin = cuts[n].get(at[210])
            if (case, at[210]) == MISPRINTED:
                lower = cuts[n - 1]
                _, slope = along(kelvin(210), (kelvin(140), lower[at[140]]), (kelvin(210), lower[at[210]]))
                thin, _ = along(kelvin(210), (kelvin(140), cuts[n][at[140]]), None, slope)
            if thin is None or at[210] not in rest[below] or "yield" not in rest[below]:
                print(f"missing {crude}-{whole} residue viscosity: its parts are not printed", file=sys.stderr)
                continue
            parts = [(positive(cuts[n]["yield"], case), positive(thin, case)), (positive(rest[below]["yield"], case), positive(rest[below][at[210]], case))]
            for who, (of, back) in RULES.items():
                out[f"{crude}-{whole}", "residue viscosity", who] = mixed(parts, of, back)
        for case in sorted(c for c in known if c == f"crude/{crude}" or c.startswith(f"crude/{crude}-")):
            there = [f for f in FAHRENHEIT if at[f] in known[case]]
            if len(there) == 3:
                first, middle, last = there
                got, _ = along(kelvin(middle), (kelvin(first), known[case][at[first]]), (kelvin(last), known[case][at[last]]))
                out[case.partition("/")[2], "line viscosity", "forl"] = got
    return out


def forecast(known):
    return tema(known) | burgas(known) | crude_page(known)


def answers(known):
    """{(mixture, quantity): number}. A mark that is read below one step of its drawing counts as one step."""
    out = {}
    for name, row in of_study(known, "blend", TEMA):
        out |= {(name, f"tema {q}"): row[q] for q in ("density", "viscosity") if q in row}
    for name, row in of_study(known, "blend", BURGAS):
        if "density" in row:
            out[name, "burgas density"] = row["density"]
            if "density_above_regular" in row:
                out[name, "burgas regular"] = row["density"] - row["density_above_regular"]
    for name, row in of_study(known, "blend", THINNED):
        if "viscosity_80C" in row:
            out |= dict.fromkeys(((name, kind) for kind in FIGURE.values()), max(row["viscosity_80C"], step(known, name)))
    out |= {(name, "burgas share"): row["share_needed"] for name, row in of_study(known, "limit", BURGAS) if "share_needed" in row}
    for case, row in known.items():
        if case.startswith("residue/") and "viscosity_210F" in row:
            out[case.partition("/")[2], "residue viscosity"] = row["viscosity_210F"]
        there = [f for f in FAHRENHEIT if f"viscosity_{f}F" in row]
        if case.startswith("crude/") and len(there) == 3:
            out[case.partition("/")[2], "line viscosity"] = row[f"viscosity_{there[1]}F"]
    return out


def step(known, name):
    """What one step of the drawing is worth on this mark's chart, mm²/s, from the highest number on its axis."""
    cutter = pair(name)[1]
    return STEP * positive(known.get(f"chart/{THINNED}/{cutter}", {}).get("viscosity_top", math.nan), f"{cutter} viscosity_top")


def sorted_marks(known, found):
    """The marks of the figure: mixtures, parts, and mixtures whose viscosity the drawing shows too coarsely. No answer is used."""
    mixtures, pure, coarse = [], [], []
    for name, row in of_study(known, "blend", THINNED):
        if min(row["share_cutter"], 100 - row["share_cutter"]) <= PURE:
            pure.append(name)
        elif step(known, name) > COARSE * min(found[name, kind, "forl"] for kind in FIGURE.values()):
            coarse.append(name)
        else:
            mixtures.append(name)
    return mixtures, pure, coarse


def text_of(found):
    return "mixture\tquantity\twho\tvalue\n" + "".join(f"{a}\t{q}\t{who}\t{v:.6f}\n" for (a, q, who), v in found.items())


def rms(values):
    values = list(values)
    return math.sqrt(sum(v * v for v in values) / len(values)) if values else math.nan


def is_thick(kind):
    return "viscosity" in kind


def miss(kind, foretold, true):
    return math.log(foretold / true) if is_thick(kind) else foretold - true


def smallest(foretold, read, one):
    """The smallest miss that a reading allows which may be off by one step."""
    if foretold > read + one:
        return math.log(foretold / (read + one))
    return math.log(foretold / (read - one)) if 0 < foretold < read - one else 0.0


def where_it_stands(known):
    """The figure names no temperature. The authors reckoned from curves of their own how much cutter brings each residue to the limit of fuel oil at 80 °C, and between
    two neighboring marks the logarithm of the viscosity gives such a share as well. No rule of mixing is used."""
    limit, gaps = part(known, BURGAS, "fuel-oil", "viscosity"), []
    for thick in RESIDUES:
        for cutter in CUTTERS:
            marks = sorted((row["share_cutter"], row["viscosity_80C"]) for name, row in of_study(known, "blend", THINNED) if pair(name) == (thick, cutter) and row.get("viscosity_80C", 0) > 0)
            around = [(a, b) for a, b in zip(marks, marks[1:]) if a[1] >= limit >= b[1] and a[1] > b[1]]
            there = known.get(f"limit/{BURGAS}/{thick}-{cutter}", {}).get("share_needed")
            if len(around) != 1 or there is None:
                print(f"told figure at the limit, {thick} with {cutter}: no two marks around it, or no share printed")
                continue
            (a, high), (b, low) = around[0]
            share = a + (b - a) * math.log(high / limit) / math.log(high / low)
            gaps.append(share - there)
            print(f"told figure at the limit, {thick} with {cutter}: {share:.1f} in 100 between two marks, {there:g} from the authors' curve, {share - there:+.1f}")
    if gaps:
        print(f"told figure at the limit, all {len(gaps)}: mean {sum(gaps) / len(gaps):+.2f} points, {sum(g > 0 for g in gaps)} above; at another temperature all would lie to one side")


def apart(known, found):
    """How the figure is read, what is there and what is not, and {(kind, guess): how far it lies from the forecast, rms}. It needs no answer."""
    readings, mean, count = read_as(known)
    print(f"figure: its shares count as shares of the {' or the '.join(readings)}: over {count} mixtures {mean['weight']:.2f} points from weight, {mean['volume']:.2f} from volume")
    mixtures, pure, coarse = sorted_marks(known, found)
    print(f"figure: {len(mixtures)} mixtures; {len(pure)} parts: {' '.join(pure) or 'none'}; {len(coarse)} too coarse to read: {' '.join(coarse) or 'none'}")
    for thick in RESIDUES:
        for cutter in CUTTERS:
            for study, full in ((THINNED, MARKS), (BURGAS, LISTED[thick])):
                there = sum(pair(name) == (thick, cutter) for name, _ in of_study(known, "blend", study))
                if there != full:
                    print(f"short: {there} of {full} rows of {study} for {thick} with {cutter}")
    there = {row["share_diesel"] for _, row in of_study(known, "blend", TEMA)}
    if there != set(STEPS):
        print(f"short: {len(there)} of {len(STEPS)} mixtures of Tema, missing {sorted(set(STEPS) - there)}, not foreseen {sorted(there - set(STEPS))}")
    kept, out = set(mixtures), {}
    for kind, guesses in GUESSES.items():
        for guess in guesses:
            both = [(value, found[name, kind, "forl"]) for (name, k, who), value in found.items() if (k, who) == (kind, guess) and (kind not in FIGURE.values() or name in kept)]
            out[kind, guess] = rms(miss(kind, g, f) for g, f in both)
            tells = out[kind, guess] >= TELLS * LIMIT[kind]
            print(f"apart {kind}, {guess}: {out[kind, guess]:.4f}, needed {TELLS * LIMIT[kind]:.4f}: {'can be told from the rule' if tells else 'CANNOT BE TOLD from the rule'}")
    return out


def judge(known, found):
    true, holds, misses, every = answers(known), {}, {}, {}
    distance = apart(known, found)
    readings, _, _ = read_as(known)
    mixtures, pure, coarse = sorted_marks(known, found)
    kept, rough = set(mixtures), set(coarse)
    for (name, kind, who), value in found.items():
        if kind in FIGURE.values() and name not in kept | rough:
            continue
        if (name, kind) in true:
            positive(true[name, kind], f"{name} {kind}")
            if kind in FIGURE.values() and name in rough:
                every.setdefault((kind, who), []).append((smallest(value, true[name, kind], step(known, name)), name))
                continue
            misses.setdefault((kind, who), []).append((miss(kind, value, true[name, kind]), name))
            every.setdefault((kind, who), []).append(misses[kind, who][-1])
        elif who == "forl":
            print(f"missing {name} {kind}: not printed")
    ours = lambda kind: misses.get((kind, "forl"), [])
    size = {key: rms(m[0] for m in all_of) for key, all_of in misses.items()}
    of = lambda kind, who="forl": size.get((kind, who), math.nan)
    # The same with the coarse marks. For all but the figure it is the same number.
    over_all = lambda kind, who="forl": rms(m[0] for m in every.get((kind, who), []))
    shown = len(RESIDUES) * len(CUTTERS) * MARKS
    whole = all(sum(pair(name) == (thick, cutter) for name, _ in of_study(known, "blend", THINNED)) == MARKS for thick in RESIDUES for cutter in CUTTERS)
    least = LEAST | dict.fromkeys(FIGURE.values(), math.ceil(0.75 * (shown - len(pure))))

    # A mark of a pure residue shows whether the figure stands at the temperature of the table.
    stands = True
    for name in pure:
        for how in readings:
            foretold = found[name, FIGURE[how], "forl"]
            if (name, FIGURE[how]) in true and step(known, name) <= COARSE * foretold:
                gap = miss(FIGURE[how], foretold, true[name, FIGURE[how]])
                print(f"told part {name}: {gap:+.4f} from what the table prints")
                stands = stands and abs(gap) <= STANDS

    def verdict(n, held, words):
        holds[n] = held
        print(f"verdict {n} {'undecided' if held is None else 'holds' if held else 'fails'} {words}")

    def all_of(states):
        states = list(states)
        return False if False in states else None if None in states else True

    def either(states):
        """Under every reading of the figure that counts."""
        states = set(states)
        return states.pop() if len(states) == 1 else None

    def enough(kind):
        return len(ours(kind)) >= least[kind] and (kind not in FIGURE.values() or whole and stands)

    def under(kind):
        return of(kind) <= LIMIT[kind] and over_all(kind) <= LIMIT[kind] if enough(kind) else None

    def told(kind):
        more = f", {over_all(kind):.4f} over all {len(every.get((kind, 'forl'), []))}" if kind in FIGURE.values() else ""
        return f"{kind} {of(kind):.4f} {'in the logarithm' if is_thick(kind) else 'kg/m3'} over {len(ours(kind))}{more} (limit {LIMIT[kind]}, at least {least[kind]})"

    def beaten(kind, guess):
        if not (enough(kind) and distance[kind, guess] >= TELLS * LIMIT[kind]):
            return None
        return of(kind) <= NEARER * of(kind, guess) and over_all(kind) <= NEARER * over_all(kind, guess)

    verdict(1, under("tema viscosity"), told("tema viscosity"))
    verdict(2, either(under(FIGURE[how]) for how in readings), "; ".join(told(FIGURE[how]) for how in readings) + ("" if stands else "; a pure residue stands elsewhere than in the table") + ("" if whole else "; marks are missing"))
    say = {True: "beaten", False: "NOT beaten", None: "undecided"}
    against = {(kind, guess): beaten(kind, guess) for kind, guesses in GUESSES.items() if kind not in FIGURE.values() for guess in guesses}
    against |= {("burgas viscosity", guess): either(beaten(FIGURE[how], guess) for how in readings) for guess in GUESSES[FIGURE["weight"]]}
    words = []
    for (kind, guess), state in against.items():
        kinds = [FIGURE[how] for how in readings] if kind == "burgas viscosity" else [kind]
        both = lambda k, who="forl": f"{of(k, who):.4f}" + (f" ({over_all(k, who):.4f} over all)" if k in FIGURE.values() else "")
        words.append(f"{kind}, {guess}: {' or '.join(f'{both(k, guess)} against {both(k)}' for k in kinds)}, {say[state]}")
    verdict(3, all_of(against.values()), "; ".join(words))
    tested = lambda kind: under(kind) if distance[kind, "larger part"] >= TELLS * LIMIT[kind] else None
    verdict(4, all_of([tested("tema density"), tested("burgas density")]), f"{told('tema density')}; {told('burgas density')}")
    regular = ours("burgas regular")
    same = sum(abs(m[0]) <= SAME_KG_M3 for m in regular)
    held = same >= SAME_OF * len(regular) if len(regular) >= least["burgas regular"] else None
    far = [f"{name} {gap:+.2f}" for gap, name in regular if abs(gap) > SAME_KG_M3]
    verdict(5, held, f"the authors' own density without shrinking: {same} of {len(regular)} within {SAME_KG_M3} kg/m3; farther: {', '.join(far) or 'none'}")
    verdict(6, all_of([under("residue viscosity"), under("line viscosity")]), f"{told('residue viscosity')}; {told('line viscosity')}")
    viscous = [state for (kind, _), state in against.items() if is_thick(kind)]
    print(f"level {2 if holds[1] and holds[2] and all(viscous) else 1}: judgments 1 and 2 and every guess about viscosities")

    for (kind, who), value in size.items():
        if (kind, who) == ("tema viscosity", "index by volume") or kind == "burgas share" or kind == "residue viscosity" and who != "forl":
            print(f"told {kind}, {who}: {value:.4f}")
    for how in READINGS:
        kind = FIGURE[how]
        print(f"told {kind}{'' if how in readings else ', a reading that does not count'}: {of(kind):.4f}")
        for group in RESIDUES + CUTTERS:
            values = [gap for gap, name in ours(kind) if group in pair(name)]
            if values:
                print(f"told {kind} with {group}: {rms(values):.4f} over {len(values)}, mean {sum(values) / len(values):+.4f}")
    for how in readings:
        for gap, name in every.get((FIGURE[how], "forl"), []):
            if name in rough:
                print(f"told {FIGURE[how]} {name}: {gap:+.4f} at least, too coarse to say more")
    where_it_stands(known)
    for kind in ("tema viscosity", "tema density", *(FIGURE[how] for how in readings), "burgas density", "residue viscosity", "line viscosity"):
        for gap, name in ours(kind):
            print(f"told {kind} {name}: {gap:+.4f}")
        if ours(kind):
            values = [m[0] for m in ours(kind)]
            print(f"told all {kind}: mean {sum(values) / len(values):+.4f}, {sum(v > 0 for v in values)} of {len(values)} too high")
    return holds


def main():
    words = sys.argv[1:]
    path = Path(words[words.index("--table") + 1]) if "--table" in words else PLANT / "figures.tsv"
    if not {"--apart", "--forecast", "--judge", "--check"} & set(words):
        raise SystemExit(__doc__)
    known = figures(path)
    found = forecast(known)
    if "--apart" in words:
        apart(known, found)
        return
    if "--forecast" in words:
        print(text_of(found), end="")
        return
    if "--check" in words:
        split = lambda text: [line.split("\t") for line in text.splitlines()[1:]]
        stamped = Path(words[words.index("--stamped") + 1]) if "--stamped" in words else STAMPED
        old, new = split(stamped.read_text(encoding="utf-8")), split(text_of(found))
        if [r[:3] for r in old] != [r[:3] for r in new]:
            raise SystemExit("other rows than were foretold")
        worst = greatest(abs(float(a[3]) - float(b[3])) for a, b in zip(old, new))
        print(f"{len(new)} foretold numbers, largest difference {worst:.1e}")
        if not worst <= 1e-6:
            raise SystemExit("the forecast is another one")
    judge(known, found)


if __name__ == "__main__":
    main()
