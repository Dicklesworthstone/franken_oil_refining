#!/usr/bin/env python3
"""The refinery that Leona built, run on mixtures of Leona and Merey. The second calculation of RC-33.84.

    python3 scripts/plant/crude_choice_reference.py [--check [--table FILE] | --told | --judge CHOICES]

Writes tests/fixtures/plant/crude_choice_reference.tsv: for each mixture what every stream between the crude, the products of the reformer's two columns
and the vacuum tower's three oils holds, the temperatures of stages and reactors, and what the hydrotreater leaves of the sulfur. `--check` calculates all
of it again and compares. `--told` prints how the numbers of the mixtures lie beside Leona's. All that shares no code with FORL and reads
nothing that FORL has calculated. `--judge` reads what `examples/crude_choice.rs` printed and makes the bead's judgments 5 and 6: the books of every mixture
at every setting of the month, and that a crude beyond the range is refused with a code. Exit 0 if both hold, 8 if not.

Two crudes mix as in one tank: weights, volumes and what the cuts hold add up (`mixed` in leona_reference.py). Both beds of catalyst stay as large as
Leona needs them, and both recycles follow their oil. The reformer's inlets go down until its liquid holds as much aromatics as hers.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import leona_reference as leona
import reformer_reference as reformer
from crude_refinery_reference import GRI, LUMPS, Bed, Naphtha, Reformer, Tower
from crude_vacuum_reference import Refinery
from gaps import greatest  # noqa: E402

PATH = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/crude_choice_reference.tsv"
SHARES = (200, 350)  # thousandths of the weight that are Merey
APART = 1e-6  # of the aromatics, in 100 of the liquid
ZERO = 273.15
USUAL, WITHIN, BEYOND = "1000/1000/1000", range(0, 351, 50), range(400, 1001, 100)
AROMATICS = 0.01  # how far the liquid of a mixture may lie from Leona's, in 100


def blend(merey):
    if merey == 0:
        return leona.leona()
    return leona.mixed([(leona.leona(), 1 - merey / 1000), (leona.measured("merey"), merey / 1000)])


def aromatics(plant):
    """In 100 of what leaves the beds with five carbon atoms and more."""
    kilograms = dict(zip(LUMPS, plant.effluent * reformer.MASS))
    liquid = {k: kg for k, kg in kilograms.items() if reformer.atoms(k)[0] >= 5}
    return 100 * sum(kg for k, kg in liquid.items() if k.startswith("A")) / sum(liquid.values())


class Front:
    """The crude tower on a mixture, and its naphtha up to the reformer."""

    def __init__(self, merey):
        self.cuts = blend(merey)
        self.tower = tower = Tower(self.cuts)
        both = {k: tower.products["gas"][k] + tower.products["naphtha"][k] for k in tower.parts if k not in tower.cuts}
        self.naphtha = Naphtha(both, tower.tower.p[0])
        self.fresh = self.naphtha.kilograms(self.naphtha.bottoms)


def held(fresh, size, asked, near):
    """The reformer with its inlets so far down that its liquid holds these aromatics, and how far that is."""
    at = [near, near + 0.5]
    plants = [Reformer(fresh, size, k) for k in at]
    over = [aromatics(p) - asked for p in plants]
    for _ in range(20):
        if abs(over[-1]) < APART:
            return plants[-1], at[-1]
        at.append(at[-1] - over[-1] * (at[-1] - at[-2]) / (over[-1] - over[-2]))
        plants.append(Reformer(fresh, size, at[-1]))
        over.append(aromatics(plants[-1]) - asked)
    raise ArithmeticError("the aromatics did not settle")


def rows_of(merey, stands):
    """(place, name, unit, value) of one mixture in the refinery that stands."""
    rows, (size, bed, asked) = [], stands
    stream = lambda place, kilograms: rows.extend((place, k, "kg/h", kg) for k, kg in kilograms.items())
    front = Front(merey)
    tower, naphtha = front.tower, front.naphtha
    for i, name in enumerate(leona.PRODUCTS):
        stream(f"TOWER.{i}", tower.products[name])
    for place, moles in (("OVERHEAD.0", naphtha.liquid), ("OVERHEAD.1", naphtha.gas), ("DEHEXANIZER.0", naphtha.bottoms), ("DEHEXANIZER.1", naphtha.distillate)):
        stream(place, naphtha.kilograms(moles))
    rows.append(("DEHEXANIZER", "efficiency", "1", naphtha.part))
    plant, cooler = held(front.fresh, size, asked, 0.02 * merey)
    rows += [("REFORMER", "cooler", "K", cooler), ("REFORMER", "aromatics", "%", aromatics(plant))]
    rows.extend((f"REFORMER/bed.{i}", "outlet", "degC", t - ZERO) for i, t in enumerate(plant.outlets, 1))
    for place, flows in plant.streams.items():
        stream(place, dict(zip(LUMPS, flows * reformer.MASS)))
    for place, column in {"DEHEXANIZER": naphtha.tower, **plant.towers}.items():
        rows.append((f"{place}/condenser", "temperature", "degC", column.cooled[0] - ZERO))
        rows.extend((f"{place}/stage.{i}", "temperature", "degC", t - ZERO) for i, t in enumerate(column.T, 1))
    treated = Bed(tower, bed)
    rows += [("HYDROTREATER", "density", "kg/m3", treated.density), ("HYDROTREATER", "velocity", "1/h", treated.m3 / treated.volume)]
    rows += [("HYDROTREATER", "sulfur_in", "ppmw", treated.ppmw), ("HYDROTREATER", "sulfur_left_per_feed", "ppmw", treated.ppmw * treated.left)]
    rows += [("HYDROTREATER", "outlet", "degC", treated.outlet - ZERO), ("HYDROTREATER", "hydrogen_taken", "kmol/h", treated.taken)]
    vacuum = Refinery(cuts=front.cuts)
    for place, product in zip(("VACUUM.2", "VACUUM.3", "VACUUM.4"), vacuum.products().values(), strict=True):
        stream(place, product)
    rows.append(("VACUUM.4", "carbon_residue", "wt%", vacuum.held(vacuum.products()["residue"])["carbon_residue"]))
    return rows


def standing():
    """What Leona builds, and the aromatics that the plant's own inlets make of her."""
    front = Front(0)
    plant = Reformer(front.fresh)
    return plant.size, Bed(front.tower), aromatics(plant)


def table():
    stands = standing()
    rows = [("0", "REFORMER", "aromatics", "%", stands[2])]
    for merey in SHARES:
        rows += [(str(merey), *row) for row in rows_of(merey, stands)]
    return "merey\tplace\tname\tunit\tvalue\n" + "".join(f"{m}\t{a}\t{b}\t{u}\t{v:.7f}\n" for m, a, b, u, v in rows)


def cells(text):
    return [line.split("\t") for line in text.splitlines()[1:]]


def told(rows):
    """Tonnes an hour of each stream, by mixture."""
    all_of = {}
    for merey, place, _, unit, value in rows:
        if unit == "kg/h":
            all_of.setdefault(place, {}).setdefault(merey, []).append(float(value))
        elif place in ("REFORMER", "HYDROTREATER") or unit == "wt%":
            print(f"told {merey} {place} {_} {float(value):.4f} {unit}")
    for place, by in all_of.items():
        print(f"told {place}", *(f"{merey}: {sum(kg) / 1000:.3f} t/h" for merey, kg in by.items()))


def judge(path):
    """The bead's judgments 5 and 6 on the table of examples/crude_choice.rs. Gives whether both hold."""
    runs = {}
    for merey, *setting, name, value, unit in cells(path.read_text(encoding="utf-8")):
        runs.setdefault((int(merey), "/".join(setting)), {})[name] = (float(value), unit)
    if "aromatics" not in runs.get((0, USUAL), {}):
        raise SystemExit("the table holds no run of Leona at the usual setting")
    asked = runs[0, USUAL]["aromatics"][0]
    settings = sorted({setting for _, setting in runs}, key=lambda s: (s != USUAL, s))
    ran, ends, bad = 0, [], []
    for merey in WITHIN:
        for setting in settings:
            run = runs.get((merey, setting))
            if run is None:
                bad.append(f"{merey} at {setting}: no run")
            elif "refused" in run:
                code, words = run["refused"]
                end = f"{merey} at {setting}: {words[:200]}"
                # A feed of nothing is no end of a law: its range ends at the smallest number there is.
                (ends if code == 106 and "supported" in words and "e-308" not in words else bad).append(end)
            else:
                ran += 1
                if not (run["atoms_lost"][0] == 0 and run["heat_lost"][0] == 0):
                    bad.append(f"{merey} at {setting}: {run['atoms_lost'][0]:.0f} nmol and {run['heat_lost'][0]:.0f} J lost")
                if setting == USUAL and not abs(run["aromatics"][0] - asked) <= AROMATICS:
                    bad.append(f"{merey}: {run['aromatics'][0]:.4f} in 100 aromatics where {asked:.4f} were asked")
    for end in ends:
        print("told a law ends:", end)
    for one in bad[:20]:
        print("failed", one)
    five = len(settings) == 8 and ran > 0 and not bad
    moved = [f"{m} at {s}" for (m, s), run in sorted(runs.items()) if run.get("beside", (0, ""))[0] > 0]
    print("told the splitter moved:", ", ".join(moved) or "nowhere")
    print(f"verdict 5 {'holds' if five else 'fails'} {ran} runs keep every atom and joule, {len(ends)} end at a law's own range, {len(bad)} are wrong")
    codes = {merey: {runs.get((merey, s), {}).get("refused", (0, ""))[0] for s in settings} for merey in BEYOND}
    six = len(settings) == 8 and all(0 not in found for found in codes.values())
    print(f"verdict 6 {'holds' if six else 'fails'} codes beyond the range:", *(f"{m}: {'/'.join(f'{c:.0f}' for c in sorted(found))}" for m, found in codes.items()))
    return five and six


def main():
    if "--judge" in sys.argv[1:]:
        return sys.exit(0 if judge(Path(sys.argv[sys.argv.index("--judge") + 1])) else 8)
    if "--told" in sys.argv[1:]:
        return told(cells(PATH.read_text(encoding="utf-8")))
    path = Path(sys.argv[sys.argv.index("--table") + 1]) if "--table" in sys.argv[1:] else PATH
    old = cells(path.read_text(encoding="utf-8")) if "--check" in sys.argv[1:] else []
    if not all(math.isfinite(float(row[4])) for row in old):
        raise SystemExit("the file holds something that is no number")
    reformer.RECORD.update({k: [0.0, 0.0, *terms] for k, terms in GRI.items()})
    text = table()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    new = cells(text)
    if [r[:4] for r in old] != [r[:4] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[4]) - float(b[4])) / max(1.0, abs(float(b[4]))) for a, b in zip(old, new))
    print(f"{len(new)} rows, largest difference {worst:.1e} of the value")
    if not worst <= 1e-5:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
