#!/usr/bin/env python3
"""From a boiling test and three family totals to carbon numbers. The second calculation of RC-33.49. Without an option it writes
tests/fixtures/plant/carbon_numbers_reference.tsv, the shares of four naphthas.

    python3 scripts/plant/carbon_numbers_reference.py [--check] [--score] [--after] [--records chemicals-1.5.2.tar.gz]

`--check` calculates that table again, and the forecast carbon_numbers_forecast.tsv as it was posted. `--score` compares both with the analyses.
`--after` shows what was looked at once the answers were known: tiles that end some kelvin higher. `--records` derives carbon_tiles.tsv from the package's
archive and compares.

The law: each carbon number of a family owns the temperatures between the highest-boiling member of the group below it and its own. The families are rows
and equal slices of the true boiling curve are columns. No naphthene lies below pentane and no aromatic below hexane. Rows and columns are scaled in turn
until both sums are right. FORL's library has a closed formula instead. The rival spreads every family as the normal paraffins boil.
"""
import csv
import io
import re
import sys
import tarfile
from collections import defaultdict
from pathlib import Path

import numpy as np

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
ZERO = 273.15
LETTER = {"paraffin": "P", "naphthene": "N", "aromatic": "A"}
FIRST = {"P": 5, "N": 5, "A": 6}
LAST = 13  # holds everything heavier
CLASSES = ("normal paraffins", "isoparaffins", "cycloparaffins", "unidentified paraffins", "aromatics")
LEFT_OUT = ("CP19", "CP27", "CP28", "CP34", "CP38", "CP40", "CP41", "CP44")  # xylenes, a blend with toluene, a synthetic one, and one that the report does not name
AROMATIC = ("CP7", "CP8", "CP13", "CP17", "CP21", "CP22", "CP31", "CP32", "CP36", "CP37", "CP42")
CHOOSING = ("typical", "asia-pacific", "tehran")
# rings of three, four, seven and more carbon atoms, and two substances that are no benzenes
ALIEN = ("cycloprop", "cyclobut", "Cycloheptan", "cyclohept", "Cyclooct", "cyclooct", "Cyclonon", "Cyclodec", "Cyclododec", "Cycloundec", "adiene", "Cycloheptatriene")


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


# The rule gives the ends with one decimal in degC (benzene with two), so they do not move with the table's last digit.
ENDS = {f: {} for f in "PNA"}
for row in table("carbon_tiles.tsv"):
    c = float(row["boiling_k"]) - ZERO
    ENDS[LETTER[row["family"]]][int(row["carbon"])] = 80.08 if row["substance"] == "Benzene" else round(c, 1)
OPEN = {"P": -ZERO, "N": ENDS["P"][5], "A": ENDS["P"][6]}


def true_boiling(d86):
    """The API's conversion of 1994, degC in and out. d86: {vol%: degC}; a range alone is a straight line between its ends."""
    if set(d86) == {0, 100}:
        d86 = {k: d86[0] + (d86[100] - d86[0]) * k / 100 for k in (0, 10, 30, 50, 70, 90, 100)}
    f = {k: v * 1.8 + 32 for k, v in d86.items()}
    law = {(0, 10): (7.4012, 0.60244), (10, 30): (4.9004, 0.71644), (30, 50): (3.0305, 0.80076), (50, 70): (2.5282, 0.82002), (70, 90): (3.0419, 0.75497), (90, 100): (0.11798, 1.6606)}
    out = {50: 0.87180 * f[50] ** 1.0258}
    for a, b in ((30, 50), (10, 30), (0, 10)):
        out[a] = out[b] - law[a, b][0] * (f[b] - f[a]) ** law[a, b][1]
    for a, b in ((50, 70), (70, 90), (90, 100)):
        out[b] = out[a] + law[a, b][0] * (f[b] - f[a]) ** law[a, b][1]
    return {k: (v - 32) / 1.8 for k, v in sorted(out.items())}


def slices(d86, count):
    true = true_boiling(d86)
    return np.interp((np.arange(count) + 0.5) / count, np.array(list(true)) / 100, np.array(list(true.values())))


def groups(family, higher=0.0):
    low = -1e9
    for n in range(FIRST[family], LAST + 1):
        high = 1e9 if n == LAST else ENDS[family][n] + higher
        yield n, low, high
        low = high


def spread(d86, totals, closed=True, higher=0.0, count=2000):
    """{family: {carbon: weight}}. closed=False opens every family everywhere: the plain tile rule."""
    at = slices(d86, count)
    families = [f for f in totals if totals[f] > 0]
    row = np.array([totals[f] for f in families], dtype=float)
    cells = np.array([[1.0 if not closed or t >= OPEN[f] else 0.0 for t in at] for f in families])
    if "P" not in families:  # what boils below the first ring still has to be something
        cells[:, cells.sum(0) == 0] = 1.0
    column = np.full(count, row.sum() / count)
    for _ in range(5000):
        before = cells.copy()
        cells *= (row / cells.sum(1))[:, None]
        cells *= column / cells.sum(0)
        if np.abs(cells - before).max() < 1e-13 * row.sum():
            break
    cells *= (row / cells.sum(1))[:, None]
    return {f: {n: float(cells[i][(at > low) & (at <= high)].sum()) for n, low, high in groups(f, higher)} for i, f in enumerate(families)}


def ruler(d86, totals):
    at = slices(d86, 2000)
    return {f: {n: float(totals[f] * ((at > low) & (at <= high)).mean()) for n, low, high in groups("P")} for f in totals if totals[f] > 0}


WAYS = {"law": spread, "tile": lambda d86, totals: spread(d86, totals, closed=False), "ruler": ruler}
FIGURES = {(r["case"], r["quantity"]): float(r["printed"]) for r in table("figures.tsv") if re.match(r"naphtha/(csir|pashikanti)|reformer/(pashikanti|mohaddecy|arani-day-\d+)$", r["case"]) and re.match(r"d86|feed_|[pna]\d|normal|iso|naph|arom|para", r["quantity"]) and re.fullmatch(r"[\d.]+", r["printed"])}
TEST = (0, 10, 30, 50, 70, 90, 100)


def naphthas():
    """{name: (d86, totals, measured)}. Tehran's is measured in moles, and only its paraffins and naphthenes."""
    at = lambda case, quantity: FIGURES.get((case, quantity), 0.0)
    out = {}
    csir = {f: {n: sum(at("naphtha/csir", f"{q}_c{n}{'+' if n == 9 else ''}") for q in qs) for n in range(5, 10)} for f, qs in (("P", ("normal_paraffins", "isoparaffins")), ("N", ("naphthenes",)), ("A", ("aromatics",)))}
    out["csir"] = {t: at("naphtha/csir", f"d86_{t}") for t in TEST}, {f: at("naphtha/csir", q) + at("naphtha/csir", r) for f, q, r in (("P", "normal_paraffins", "isoparaffins"), ("N", "naphthenes", ""), ("A", "aromatics", ""))}, csir
    typical = {f: {n: at("naphtha/pashikanti-typical", f"{f.lower()}{n}") for n in range(5, 11)} for f in "PNA"}
    del typical["A"][5], typical["A"][10]
    out["typical"] = {t: at("naphtha/pashikanti-typical", f"d86_{t}") for t in TEST}, {f: sum(v.values()) for f, v in typical.items()}, typical
    plant = {f: {n: at("reformer/pashikanti", f"feed_{f.lower()}{n}") for n in range(5, 11)} for f in "PNA"}
    plant["A"][8] = sum(at("reformer/pashikanti", f"feed_a8_{i}") for i in (1, 2, 3, 4))
    del plant["A"][5], plant["A"][10]
    out["asia-pacific"] = {t: at("reformer/pashikanti", f"feed_d86_{t}") for t in TEST}, {f: sum(v.values()) for f, v in plant.items()}, plant
    ends = {0: "feed_boils_from", 50: "feed_half_boiled", 100: "feed_boils_up_to"}
    d86 = {t: at("reformer/mohaddecy", ends.get(t, f"feed_d86_{t}")) for t in TEST}
    days = [f"reformer/arani-day-{d}" for d in (77, 160, 317)]
    mean = lambda *quantities: sum(at(day, q) for day in days for q in quantities) / 3
    # The last rows of Arani's feed table stand under the wrong labels: N6, N7 and N8 are printed beside N6-10, A6 and A7 (plant_reformer.rs says why).
    moles = {"P": {n: mean(f"feed_np{n}{'+' if n == 8 else ''}", f"feed_ip{n}{'+' if n == 8 else ''}") for n in (6, 7, 8)}, "N": {n: mean(f"feed_row_printed_{q}") for n, q in ((6, "N6-10"), (7, "A6"), (8, "A7"))}}
    # Its totals are printed in volumes. Densities of 0.70, 0.78 and 0.875 make weights of them.
    out["tehran"] = d86, {f: at("reformer/mohaddecy", f"feed_{q}") * rho for f, q, rho in (("P", "paraffins", 0.70), ("N", "naphthenes", 0.78), ("A", "aromatics", 0.875))}, moles
    return out


def gap(a, b):
    return sum(abs(a.get(n, 0.0) - b.get(n, 0.0)) for n in set(a) | set(b)) / 2


def misplaced(name, told, measured):
    """Weight at the wrong carbon number, in points of the sample; for Tehran moles in 100."""
    if name != "tehran":
        out = 0.0
        for f, v in measured.items():
            own = defaultdict(float)
            for n, w in told[f].items():
                own[min(n, max(v))] += w
            out += gap(own, v)
        return out
    out, whole = 0.0, sum(sum(v.values()) for v in measured.values())
    for f, v in measured.items():
        own = defaultdict(float)
        for n, w in told[f].items():
            if n >= 6:
                own[min(n, 8)] += w / (12.011 * n + 1.008 * (2 * n + 2 * (f == "P")))
        scale = sum(v.values()) / sum(own.values())
        out += gap({n: w * scale for n, w in own.items()}, v)
    return 100 * out / whole


def solvents():
    """{sample: (d86, totals, {class: {carbon: weight}})}, all in points of the sample"""
    out = {}
    for row in table("solvents.tsv"):
        ends = {0: (float(row["from_f"]) - 32) / 1.8, 100: (float(row["to_f"]) - 32) / 1.8}
        out.setdefault(row["sample"], (ends, {}, {}))
        out[row["sample"]][1][row["class"]] = float(row["total"])
        out[row["sample"]][2][row["class"]] = {n: float(row[f"c{n}"]) for n in range(6, 14) if row[f"c{n}"] != "-"}
    return out


def families(totals):
    """The unidentified paraffins go to paraffins and naphthenes in the ratio of the sample's iso and cyclic totals."""
    normal, iso, cyclic, rest, aromatic = (totals.get(c, 0.0) for c in CLASSES)
    part = iso / (iso + cyclic) if iso + cyclic else 1.0
    whole = normal + iso + cyclic + rest + aromatic
    return {f: 100 * w / whole for f, w in (("P", normal + iso + rest * part), ("N", cyclic + rest * (1 - part)), ("A", aromatic))}


def two(told):
    """Saturates and aromatics. That is all the report lets one compare, because it does not say what the unidentified ones are."""
    return {"S": {n: told.get("P", {}).get(n, 0.0) + told.get("N", {}).get(n, 0.0) for n in range(5, LAST + 1)}, "A": told.get("A", {})}


def forecast():
    lines, samples = ["judge\tsample\tway\tfamily\tcarbon\twt"], solvents()
    for sample in [s for s in samples if s not in LEFT_OUT + AROMATIC] + list(AROMATIC):
        d86, totals, _ = samples[sample]
        for way, law in WAYS.items():
            for f, v in two(law(d86, families(totals))).items():
                lines += [f"solvents\t{sample}\t{way}\t{f}\t{n}\t{w:.3f}" for n, w in v.items() if w >= 0.005]
    return "\n".join(lines) + "\n"


def reference():
    lines = ["naphtha\tfamily\tcarbon\twt"]
    for name, (d86, totals, _) in naphthas().items():
        lines += [f"{name}\t{f}\t{n}\t{w:.4f}" for f, v in spread(d86, totals, count=20000).items() for n, w in v.items()]
    return "\n".join(lines) + "\n"


def tiles(path):
    archive = tarfile.open(path)
    read = lambda name: archive.extractfile(f"chemicals-1.5.2/chemicals/{name}").read().decode("utf-8", "replace")
    known = {}
    for name in ("pubchem small", "pubchem large", "example user db"):
        for line in read(f"Identifiers/chemical identifiers {name}.tsv").split("\n"):
            cells = line.split("\t")
            if len(cells) > 5:
                known.setdefault(cells[1].replace("-", ""), (cells[2], cells[4]))
    top = {}
    for row in csv.DictReader(io.StringIO(read("Misc/Physical Constants of Organic Compounds.csv")), delimiter="\t"):
        formula, smiles = known.get(row["CAS"].replace("-", ""), ("", ""))
        m = re.fullmatch(r"C(\d+)H(\d+)", formula)
        if not m or not row["Tb"] or any(a in row["Name"] for a in ALIEN):
            continue
        c, h = int(m[1]), int(m[2])
        double = smiles.count("=") + smiles.count("#")
        ring = "c1" in smiles or double == 3 and "=C" in smiles and "C1" in smiles
        kind = "paraffin" if h == 2 * c + 2 else "naphthene" if h == 2 * c and not double else "aromatic" if h == 2 * c - 6 and ring else None
        if kind and 5 <= c < LAST and float(row["Tb"]) > float(top.get((kind, c), [0] * 5)[4]):
            top[kind, c] = [kind, str(c), row["Name"], row["CAS"], str(float(row["Tb"]))]
    order = {k: i for i, k in enumerate(LETTER)}
    return [top[k] for k in sorted(top, key=lambda k: (order[k[0]], k[1]))]


def main(asked):
    if not asked:
        (PLANT / "carbon_numbers_reference.tsv").write_text(reference())
        return 0
    bad = 0
    if "--check" in asked:
        for name, text in (("carbon_numbers_reference.tsv", reference()), ("carbon_numbers_forecast.tsv", forecast())):
            same = (PLANT / name).read_text() == text
            bad += not same
            print(f"{name}: {len(text.splitlines()) - 1} numbers, {'the same' if same else 'OTHERS'}")
    if "--score" in asked:
        told = defaultdict(lambda: defaultdict(dict))
        for r in table("carbon_numbers_forecast.tsv"):
            told[r["sample"], r["way"]][r["family"]][int(r["carbon"])] = float(r["wt"])
        misses = defaultdict(dict)
        for sample, (_, totals, classes) in solvents().items():
            if sample in LEFT_OUT:
                continue
            assert 97 <= sum(totals.values()) <= 103 and all(abs(sum(v.values()) - totals[c]) <= 0.5 for c, v in classes.items()), sample
            saturates = defaultdict(float)
            for c in CLASSES[:4]:
                for n, w in classes.get(c, {}).items():
                    saturates[n] += w
            for way in WAYS:
                misses[way][sample] = gap(told[sample, way]["S"], saturates) + gap(told[sample, way]["A"], classes.get("aromatics", {}))
        for label, chosen in (("24 aliphatic solvents", lambda s: s not in AROMATIC), ("11 aromatic solvents", lambda s: s in AROMATIC)):
            print(label + ":", ", ".join(f"{way} {np.mean([m for s, m in v.items() if chosen(s)]):.2f}" for way, v in misses.items()), "in 100 at the wrong carbon number")
        own = {s: m for s, m in misses["law"].items() if s not in AROMATIC}
        print("the law's best and worst:", *(f"{s} {own[s]:.1f}" for s in (min(own, key=own.get), max(own, key=own.get))))
        for name, (d86, totals, measured) in naphthas().items():
            print(f"{name}:", ", ".join(f"{way} {misplaced(name, law(d86, totals), measured):.2f}" for way, law in WAYS.items()), "(moles)" if name == "tehran" else "")
    if "--after" in asked:
        print("tiles that end some kelvin higher, looked at after the answers were known")
        known, names = naphthas(), ("csir", *CHOOSING)
        rows = {k: [misplaced(n, spread(known[n][0], known[n][1], higher=k, count=1000), known[n][2]) for n in names] for k in range(13)}
        for k, row in rows.items():
            print(f"{k:3d} K:", " ".join(f"{n} {m:.1f}" for n, m in zip(names, row)), f"mean {np.mean(row):.2f}")
        left = []
        for i, name in enumerate(names):
            best = min(rows, key=lambda k: np.mean([m for j, m in enumerate(rows[k]) if j != i]))
            left.append(rows[best][i])
            print(f"set without {name}: {best} K, and it misses by {rows[best][i]:.1f}, with none by {rows[0][i]:.1f}")
        print(f"mean of the four left out {np.mean(left):.2f}, with none {np.mean(rows[0]):.2f}")
    if "--records" in asked:
        found = tiles(asked[asked.index("--records") + 1])
        here = [list(r.values()) for r in table("carbon_tiles.tsv")]
        same = found == here
        bad += not same
        print(f"carbon_tiles.tsv: {len(here)} tiles, {'the same' if same else 'OTHERS'} as in the archive")
        if not same:
            print([r for r in found if r not in here])
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
