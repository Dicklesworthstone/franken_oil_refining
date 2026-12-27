#!/usr/bin/env python3
"""Twelve measured blends of crudes beside the rule that a mixture adds up. The second calculation of RC-33.84.

    python3 scripts/plant/crude_blends_reference.py [--table FILE] --apart | --forecast | --judge | --check [--stamped FILE]

Stratiev and others distilled seven crudes, an imported residue and twelve blends of them (Processes 2023, 11, 1879). `--forecast` prints density and six
cuts of each blend from its components and shares alone, with what two guesses give: the larger part, and equal parts. `--apart` prints how far each guess
lies from that forecast, which says before any answer whether the blends can tell the two apart. `--judge` holds all of them against what was measured and
against the authors' own estimates, and prints the bead's judgments 1 to 4. `--check` does the same and compares the forecast with
tests/fixtures/plant/crude_blends_forecast.tsv, the one that was stamped before the blends were read. It shares no code with FORL.
"""
import csv
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
STAMPED = PLANT / "crude_blends_forecast.tsv"
STUDY = "blend-study"
CUTS = [f"yield_{i}" for i in range(1, 7)]
QUANTITIES = ["density", *CUTS]
KINDS = ("density", "yield")
LIMIT = {"yield": 0.9, "density": 0.002}
NEARER, SAME = 0.8, {"density": 0.0005, "yield": 0.2}
# A guess is only beaten by a true rule if it lies this far from the forecast: 0.8 * sqrt(limit² + apart²) = limit.
TELLS = {kind: 0.75 * limit for kind, limit in LIMIT.items()}
PRINTED, GUESSES = "columns as printed", ("larger part", "equal parts")
# What the study has, and how much of it a verdict needs at least.
COMPONENTS, BLENDS, LEAST = 8, 12, {"blends": 10, "yield": 60, "density": 8, "estimates": 50}
# The authors' distillation: repeatability up to 220 °C, taken at atmospheric pressure, and above it.
GAUGE = {True: 0.6, False: 0.9}
ATMOSPHERIC_C = 220


def figures(path):
    """{kind: {name: {quantity: number}}} of the study's rows."""
    out = {}
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            kind, _, name = r["case"].partition(f"/{STUDY}/")
            if name:
                out.setdefault(kind, {}).setdefault(name, {})[r["quantity"]] = float(r["printed"].replace("−", "-"))
    parts, blends = len(out.get("component", {})), len(out.get("blend", {}))
    if (parts, blends) != (COMPONENTS, BLENDS):
        raise SystemExit(f"{parts} components and {blends} blends, and the study has {COMPONENTS} and {BLENDS}")
    # A blend that was cut at other temperatures than the components cannot be foretold from them.
    for name in [name for name, blend in out["blend"].items() if blend.get("cut_otherwise")]:
        print(f"left out: {name}, cut at other temperatures", file=sys.stderr)
        del out["blend"][name]
    return out


def shares(blend):
    """Of the blend's weight. A blend with residue prints the shares of the crudes in what is not residue."""
    direct = {k[6:]: v / 100 for k, v in blend.items() if k.startswith("share_")}
    rest = {k[12:]: v / 100 for k, v in blend.items() if k.startswith("of_the_rest_")}
    left = 1 - sum(direct.values())
    out = direct | {k: left * v for k, v in rest.items()}
    if not abs(sum(out.values()) - 1) <= 1e-9:
        raise SystemExit(f"shares that do not add up: {out}")
    return out


def filled(component):
    """A cut that a component's page leaves out counts as nothing."""
    return component | {cut: component.get(cut, 0.0) for cut in CUTS}


def whole(sample):
    """Its six cuts scaled to 100. A sample without all six stays as it is printed."""
    if not all(cut in sample for cut in CUTS):
        return sample
    total = sum(sample[cut] for cut in CUTS)
    return sample | {cut: 100 * sample[cut] / total for cut in CUTS}


def mixture(parts, at_c):
    """[(component, share)]: volumes and weights add up. No density where a component has none at the temperature of the blend's table."""
    at = f"density_at_{at_c:.0f}"
    known = all(at in c for c, _ in parts)
    out = {"density": 1 / sum(s / c[at] for c, s in parts)} if known else {}
    return out | {cut: sum(s * c[cut] for c, s in parts) for cut in CUTS}


def forecast(study):
    """{(blend, who): {quantity: number}}"""
    printed = {k: filled(c) for k, c in study["component"].items()}
    scaled, out = {k: whole(c) for k, c in printed.items()}, {}
    for name, blend in study["blend"].items():
        of = shares(blend)
        parts = [(scaled[k], s) for k, s in of.items()]
        largest = max(parts, key=lambda part: part[1])[0]  # of equal ones the first that the blend's heading names
        ways = {"forl": parts, PRINTED: [(printed[k], s) for k, s in of.items()], GUESSES[0]: [(largest, 1.0)], GUESSES[1]: [(c, 1 / len(parts)) for c, _ in parts]}
        found = {who: mixture(way, blend["density_at"]) for who, way in ways.items()}
        found[PRINTED].pop("density", None)  # the scaling changes no density
        if "density" not in found["forl"]:
            for values in found.values():
                values.pop("density", None)  # what FORL cannot foretell judges no guess either
        out |= {(name, who): values for who, values in found.items()}
    return out


def text_of(found):
    rows = [(name, who, q, values[q]) for (name, who), values in found.items() for q in QUANTITIES if q in values]
    return "blend\twho\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{q}\t{v:.6f}\n" for a, b, q, v in rows)


def rms(values):
    values = list(values)
    return math.sqrt(sum(v * v for v in values) / len(values)) if values else math.nan


def kind_of(quantity):
    return quantity.split("_")[0]


def apart(found):
    """{(guess, kind): rms distance from the forecast}. It needs no answer, so it says beforehand what the blends can tell."""
    out = {}
    for guess in GUESSES:
        for kind in KINDS:
            out[guess, kind] = rms(found[name, guess][q] - values[q] for (name, who), values in found.items() if who == "forl" for q in values if kind_of(q) == kind)
            tells = out[guess, kind] >= TELLS[kind]
            print(f"apart {guess}, {kind}: {out[guess, kind]:.6f}, needed {TELLS[kind]:.6f}: {'can be told from the rule' if tells else 'CANNOT BE TOLD from the rule'}")
    return out


def judge(study, found):
    measured, holds = {name: whole(blend) for name, blend in study["blend"].items()}, {}
    misses = {who: {kind: [] for kind in KINDS} for who in ("forl", *GUESSES)}
    for (name, who), values in found.items():
        for q in QUANTITIES if who != PRINTED else ():
            if q in values and q in measured[name]:
                misses[who][kind_of(q)].append((values[q] - measured[name][q], name, q))
            elif who == "forl":
                print(f"missing {name} {q}: {'not printed' if q in values else 'a component has no density at this temperature'}")
    for kind in ("component", "blend"):
        for name, sample in study[kind].items():
            total = sum(sample.get(cut, 0.0) for cut in CUTS)
            if abs(total - 100) > 0.15:
                print(f"told {kind} {name}: its printed cuts add up to {total:.1f}")
    size = {who: {kind: rms(m[0] for m in all_of) for kind, all_of in kinds.items()} for who, kinds in misses.items()}
    counts, ours, distance = {kind: len(all_of) for kind, all_of in misses["forl"].items()}, size["forl"], apart(found)
    enough = {kind: len(measured) >= LEAST["blends"] and counts[kind] >= LEAST[kind] for kind in KINDS}

    def verdict(number, held, words):
        holds[number] = held
        print(f"verdict {number} {'undecided' if held is None else 'holds' if held else 'fails'} {words}")

    for number, kind, unit, digits in ((1, "yield", "wt%", 4), (2, "density", "g/cm3", 6)):
        held = ours[kind] <= LIMIT[kind] if enough[kind] else None
        verdict(number, held, f"{kind}: {ours[kind]:.{digits}f} {unit} over {counts[kind]} (limit {LIMIT[kind]}, at least {LEAST[kind]} numbers)")
    # A guess that is nearer by itself makes it fail. One that lies too close to the rule, or too few numbers, leave it open.
    beaten = {}
    for guess in GUESSES:
        for kind in KINDS:
            tells = enough[kind] and distance[guess, kind] >= TELLS[kind]
            beaten[guess, kind] = ours[kind] <= NEARER * size[guess][kind] if tells else None
    held = False if False in beaten.values() else None if None in beaten.values() else True
    say = {True: "beaten", False: "NOT beaten", None: "undecided"}
    verdict(3, held, "; ".join(f"{guess}, {kind}: {size[guess][kind]:.6f} against {ours[kind]:.6f}, {say[beaten[guess, kind]]}" for guess, kind in beaten))
    gaps = {True: [], False: []}
    for name, blend in study["blend"].items():
        two = not any(k.startswith("of_the_rest_") for k in blend)
        for q in QUANTITIES:
            who = "forl" if q == "density" else PRINTED
            if f"estimated_{q}" in blend and q in found[name, who]:
                gap = abs(found[name, who][q] - blend[f"estimated_{q}"])
                gaps[two].append((gap / SAME[kind_of(q)], gap, name, q))
    most = max(gaps[True], default=(math.inf, math.inf, "none", "none"))
    held = greatest([a[0] for a in gaps[True]]) <= 1 if len(gaps[True]) >= LEAST["estimates"] else None
    verdict(4, held, f"authors' estimates of blends of two: at most {most[1]:.4f} apart, {most[2]} {most[3]}, {len(gaps[True])} numbers")
    for gap in sorted(gaps[False], reverse=True)[:3]:
        print(f"told with residue: {gap[1]:.4f} from the authors' estimate, {gap[2]} {gap[3]}")
    raw = [found[name, PRINTED][cut] - blend[cut] for name, blend in study["blend"].items() for cut in CUTS if cut in blend]
    print(f"told nothing scaled: yields {rms(raw):.4f} wt% over {len(raw)}")
    ends = study.get("cuts", {}).get("ends", {})
    within = [abs(miss) <= GAUGE[ends.get(q, math.inf) <= ATMOSPHERIC_C] for miss, _, q in misses["forl"]["yield"]]
    print(f"told within the distillation's repeatability, 0.6 or 0.9 wt%: {sum(within)} of {len(within)} yields")
    weighed = []
    for name, blend in study["blend"].items():
        if "density" in found[name, "forl"] and "density" in blend:
            at = f"density_at_{blend['density_at']:.0f}"
            weighed.append(sum(s * study["component"][k][at] for k, s in shares(blend).items()) - blend["density"])
    print(f"told densities averaged by weight, a wrong rule: {rms(weighed):.6f} g/cm3")
    for name in study["blend"]:
        own = [m for kind in misses["forl"].values() for m in kind if m[1] == name]
        print(f"told {name}", *(f"{q} {miss:+.4f}" for miss, _, q in own))
    for q in QUANTITIES:
        own = [m[0] for m in misses["forl"][kind_of(q)] if m[2] == q]
        if own:
            print(f"told all {q}: mean {sum(own) / len(own):+.5f}, {sum(v > 0 for v in own)} of {len(own)} too high")
    return holds


def main():
    words = sys.argv[1:]
    path = Path(words[words.index("--table") + 1]) if "--table" in words else PLANT / "figures.tsv"
    if not {"--apart", "--forecast", "--judge", "--check"} & set(words):
        raise SystemExit(__doc__)
    study = figures(path)
    found = forecast(study)
    if "--apart" in words:
        apart(found)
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
    judge(study, found)


if __name__ == "__main__":
    main()
