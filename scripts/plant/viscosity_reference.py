#!/usr/bin/env python3
"""How thick the oils from the refinery's two towers run, calculated a second time from what each stream holds. RC-33.85.

    python3 scripts/plant/viscosity_reference.py [--check [--table FILE] | --day DAY | --write DAY]

`--day` takes a state file of `examples/crude_state.rs`. For every stream of the crude tower, the vacuum tower and their mixers in every hour it weighs the parts,
takes each part's viscosity from the page that prints the crude, and mixes them. A part that nobody measured at that temperature counts twice: as thin as the
measured cut below it, and as thick as the one above it. Molecules lie below every cut: with nine carbon atoms and more they count as thin as decane if it were
as dense as water, with up to eight as thin as the mixing rule allows. FORL has to give the same two ends and the same middle to 1 part in 10⁶, and to be silent
where an end lies more than 5 in 100 from the middle or too much is thinner than the rule allows, and only there. The two divide the residue by curves that each
of them fits on its own, and that alone parts them by some 1 in 10⁸. `--write` keeps the first hour in tests/fixtures/plant/viscosity_reference.tsv, and
`--check` calculates that table again.

The rules are those of `mixtures_reference.py`, and the weights of the residue's pieces those of `leona_reference.py`. No code is shared with FORL.
"""
import csv
import gzip
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import leona_reference as page  # noqa: E402
import light_column_reference as light  # noqa: E402
from gaps import greatest  # noqa: E402
from mixtures_reference import along, index, kelvin, mixed, viscosity  # noqa: E402

PATH = page.PLANT / "viscosity_reference.tsv"
# What the state calls the two temperatures, and what the page does.
AT = {"333K": "viscosity_140F", "372K": "viscosity_210F"}
MISPRINTED = ("leona", 9)
HEAVY, RESIDUE = range(4, 13), 10
STREAMS = re.compile(r"(TOWER|DIESELS|VACUUM|GASOILS)\.\d+")
SPREAD, LIMIT = 0.05, 1e-6
# Thicker than anything that was measured, mm²/s, and the density of water with which decane's viscosity becomes the thinnest of all.
THICKEST, WATER = 1e12, 999.019
# The thinnest liquid that the mixing rule takes, mm²/s. Molecules with up to eight carbon atoms count as that. Pentane is thinner at 60 °C, and at 98.9 °C some
# hexanes are. An oil of which more than 1 in 1,000 has at most so many carbon atoms gets no viscosity there.
THINNEST, SMALL, THINNER, TOO_THIN = 0.3, 8, {"333K": 5, "372K": 6}, 1e-3
ENDS = ("", ".least", ".most")
MASS = {"C": 12.011, "H": 1.008, "N": 14.007, "O": 15.999, "S": 32.06}


def printed_runs(crude):
    """{number of the cut: {temperature: mm²/s}} as the page prints them, the residue as one. A viscosity that cannot be right gets the slope of the cut below."""
    out = {}
    with open(page.PLANT / "figures.tsv", encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            if r["case"].startswith(f"crude/{crude}-") and r["quantity"] in AT.values():
                name = next(k for k, v in AT.items() if v == r["quantity"])
                out.setdefault(int(r["case"].rpartition("-")[2]), {})[name] = float(r["printed"].replace(",", ""))
    name, wrong = MISPRINTED
    if crude == name and wrong in out:
        cold, warm = kelvin(140), kelvin(210)
        _, slope = along(warm, (cold, out[wrong - 1]["333K"]), (warm, out[wrong - 1]["372K"]))
        out[wrong]["372K"], _ = along(warm, (cold, out[wrong]["333K"]), None, slope)
    return out


def runs(crude):
    """The same with the residue in three pieces: the index of viscosity lies on the straight line through the last two cuts, and the last piece has the rest."""
    out, cuts = printed_runs(crude), page.measured(crude)
    whole = out.pop(RESIDUE, {}).get("372K")
    known = [out.get(n, {}).get("372K") for n in (RESIDUE - 2, RESIDUE - 1)]
    if whole is None or None in known:
        return out
    middle = lambda cut: (cut["low"] + cut["high"]) / 2
    before, last = cuts[RESIDUE - 2], cuts[RESIDUE - 1]
    low, high = map(index, known)
    pieces = cuts[RESIDUE:]
    all_of, left = sum(p["yield"] for p in pieces), index(whole)
    for number, piece in enumerate(pieces[:-1], RESIDUE):
        inside = high + (high - low) * (middle(piece) - middle(last)) / (middle(last) - middle(before))
        left -= piece["yield"] / all_of * inside
        out[number] = {"372K": viscosity(inside)}
    out[RESIDUE + len(pieces) - 1] = {"372K": viscosity(left / (pieces[-1]["yield"] / all_of))}
    return out


def read(path):
    """{molecule: (its carbon atoms, kg/mol)}, and {(time, stream): {quantity: value}} of the towers' streams."""
    molecules, state = {}, {}
    opener = gzip.open if str(path).endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as f:
        for line in f:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# component":
                atoms = {atom: int(n) for atom, n in (pair.split(":") for pair in cells[2].split())}
                molecules[cells[1]] = atoms.get("C", 0), sum(MASS[atom] * n for atom, n in atoms.items()) / 1000
            elif cells[0].isdigit() and STREAMS.fullmatch(cells[1]):
                state.setdefault((int(cells[0]), cells[1]), {})[cells[2]] = cells[3]
    return molecules, state


def parts_of(row, molecules):
    """{number of the cut: kg}, the kg of all oil in the stream, and {carbon atoms: kg of the molecules that have at most so many}."""
    cuts = {int(q.rpartition("-")[2]): float(v) for q, v in row.items() if re.fullmatch(r"oil_mass\.[a-z]+-\d+", q)}
    each = [(*molecules[q[7:]], float(v)) for q, v in row.items() if q.startswith("amount.") and q != "amount.H2O"]
    small = {most: sum(kg * mol for carbon, kg, mol in each if carbon <= most) for most in (*THINNER.values(), SMALL)}
    others = sum(float(v) for q, v in row.items() if q.startswith("oil_mass."))
    return cuts, sum(kg * mol for _, kg, mol in each) + others, small


def floors():
    """{temperature: mm²/s} of normal decane as if it were as dense as water."""
    decane = light.Mixture(["n-decane"])
    return {name: 1e6 * float(decane.viscosity(kelvin(int(at[10:-1])), [1.0])) / WATER for name, at in AT.items()}


def oil(cuts, whole, small, known, name, floor):
    """Middle, thinnest and thickest viscosity in mm²/s, or None where they lie too far apart or too much is thinner than the rule allows."""
    if not whole > 0 or small[THINNER[name]] > TOO_THIN * whole:
        return None
    there = {n: runs[name] for n, runs in known.items() if name in runs}
    below = lambda n: next((there[i] for i in range(n, HEAVY[0] - 1, -1) if i in there), floor)
    above = lambda n: next((there[i] for i in range(n, HEAVY[-1] + 1) if i in there), THICKEST)
    parts = [(small[SMALL], THINNEST, above(HEAVY[0])), (max(whole - sum(cuts.values()) - small[SMALL], 0.0), floor, above(HEAVY[0]))]
    parts += [(kg, *sorted((below(n), above(n)))) for n, kg in cuts.items() if kg > 0]
    least, most = (mixed([(p[0], p[end]) for p in parts]) for end in (1, 2))
    middle = viscosity((index(least) + index(most)) / 2)
    return None if max(most - middle, middle - least) > SPREAD * middle else (middle, least, most)


def day(path):
    known, floor, (molecules, state) = runs("leona"), floors(), read(path)
    gaps, silent, wrong, spread = [], set(), [], {}
    for (time, stream), row in state.items():
        cuts, whole, small = parts_of(row, molecules)
        for name in AT:
            told = [row.get(f"viscosity_{name}{end}") for end in ENDS]
            want = oil(cuts, whole, small, known, name, floor[name])
            if None in told:
                wrong.append((time, stream, name, "no row"))
            elif want is None:
                silent.add(f"{stream}@{name}")
                if any(told):
                    wrong.append((time, stream, name, "tells what is not known well enough"))
            elif not all(told):
                wrong.append((time, stream, name, "is silent"))
            else:
                got = [1e6 * float(v) for v in told]
                gaps += [abs(a / b - 1) for a, b in zip(got, want)]
                if not got[1] <= got[0] <= got[2]:
                    wrong.append((time, stream, name, "not between its ends"))
                spread.setdefault(f"{stream}@{name}", []).append(want)
    for name, values in sorted(spread.items()):
        thick = [v[0] for v in values]
        off = max(max(most - middle, middle - least) / middle for middle, least, most in values)
        print(f"told {name}: {thick[0]:.4g} mm2/s in the first hour, {min(thick):.4g} to {max(thick):.4g} in {len(thick)} hours, the ends at most {100 * off:.2f} in 100 away")
    for name in sorted(silent):
        print(f"silent {name}")
    print(f"{len(gaps)} viscosities, largest difference {greatest(gaps):.1e} of the value; {len(wrong)} wrong {wrong[:2]}")
    return bool(gaps) and greatest(gaps) <= LIMIT and not wrong


def table(path):
    """The first hour: what each stream holds, and how thick it runs."""
    known, floor, (molecules, state) = runs("leona"), floors(), read(path)
    text = "stream\tquantity\tvalue\n"
    for (time, stream), row in state.items():
        if time:
            continue
        cuts, whole, small = parts_of(row, molecules)
        text += f"{stream}\tkg\t{whole!r}\n" + "".join(f"{stream}\tkg.{n}\t{kg!r}\n" for n, kg in sorted(cuts.items()) if kg)
        text += "".join(f"{stream}\tkg_up_to_carbon.{n}\t{kg!r}\n" for n, kg in small.items())
        for name in AT:
            for end, value in zip(ENDS, oil(cuts, whole, small, known, name, floor[name]) or ()):
                text += f"{stream}\tviscosity_{name}{end}\t{value!r}\n"
    return text


def check(path):
    kept = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines()[1:]:
        stream, quantity, value = line.split("\t")
        kept.setdefault(stream, {})[quantity] = float(value)
    known, floor, gaps, unlike = runs("leona"), floors(), [], 0
    for row in kept.values():
        cuts = {int(q[3:]): kg for q, kg in row.items() if q.startswith("kg.")}
        small = {n: row[f"kg_up_to_carbon.{n}"] for n in (*THINNER.values(), SMALL)}
        if not all(math.isfinite(kg) and kg >= 0 for kg in [row["kg"], *cuts.values(), *small.values()]):
            raise SystemExit("a weight is no weight")
        for name in AT:
            there = [row[f"viscosity_{name}{end}"] for end in ENDS if f"viscosity_{name}{end}" in row]
            want = oil(cuts, row["kg"], small, known, name, floor[name]) or ()
            unlike += len(there) != len(want)
            gaps += [abs(a / b - 1) for a, b in zip(there, want)]
    print(f"{len(kept)} streams, {len(gaps)} viscosities, largest difference {greatest(gaps):.1e}, {unlike} oils with too many or too few")
    return bool(gaps) and greatest(gaps) <= LIMIT and not unlike


def main():
    words = sys.argv[1:]
    if "--write" in words:
        PATH.write_text(table(words[words.index("--write") + 1]), encoding="utf-8")
    if "--day" in words:
        return 0 if day(words[words.index("--day") + 1]) else 1
    return 0 if check(words[words.index("--table") + 1] if "--table" in words else PATH) else 1


if __name__ == "__main__":
    sys.exit(main())
