#!/usr/bin/env python3
"""Copy the records of a sulfur plant's gases out of NASA's file into crates/forl-thermo-bridge/src/sulfur_records.tsv.

    python3 -I scripts/plant/sulfur_records.py thermo.inp [--check]

`thermo.inp` is the data file of CEA (source `nasa-cea` in sources.tsv). Each row is one temperature range of one substance: its atoms of hydrogen, sulfur,
oxygen, carbon and nitrogen, the range, and the nine terms, whose last gives the entropy. `--check` compares instead of writing.
"""
import pathlib
import sys

OUT = pathlib.Path(__file__).resolve().parents[2] / "crates/forl-thermo-bridge/src/sulfur_records.tsv"
ELEMENTS = ["H", "S", "O", "C", "N"]
GASES = ["H2S", "SO2", "H2O", "H2", "CO", "CO2", "COS", "CS2", "N2", "O2", "NH3", "CH4", "SO", "SH", "S", "H", "OH", "S2", "S3", "S4", "S5", "S6", "S7", "S8"]
LIQUID = "S(L)"
# The liquid is used up to its boiling point, the gases up to the end of their second range.
RANGES = {LIQUID: 4}


def rows(lines):
    yield "\t".join(["name", *ELEMENTS, "low", "high", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1", "b2"])
    for name in [*GASES, LIQUID]:
        start = next(i for i, line in enumerate(lines) if line[:18].split("  ")[0].strip() == name)
        head = lines[start + 1]
        atoms = {head[10 + 8 * i : 12 + 8 * i].strip().upper(): float(head[12 + 8 * i : 18 + 8 * i] or 0) for i in range(5)}
        counts = [str(int(atoms.pop(element, 0))) for element in ELEMENTS]
        assert not any(atoms.values()), (name, atoms)
        for k in range(RANGES.get(name, 2)):
            span, first, second = lines[start + 2 + 3 * k : start + 5 + 3 * k]
            fields = [first[i : i + 16] for i in range(0, 80, 16)] + [second[i : i + 16] for i in (0, 16, 48, 64)]
            terms = [repr(float(field.replace("D", "e"))) for field in fields]
            yield "\t".join([name, *counts, repr(float(span[:11])), repr(float(span[11:22])), *terms])


def main():
    paths = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(paths) != 1:
        sys.exit(__doc__)
    text = "\n".join(rows(pathlib.Path(paths[0]).read_text(encoding="utf-8", errors="replace").splitlines())) + "\n"
    if "--check" not in sys.argv:
        OUT.write_text(text, encoding="utf-8")
    elif OUT.read_text(encoding="utf-8") != text:
        sys.exit(f"{OUT.name} differs from NASA's file")
    print(f"{OUT.name}: {len(text.splitlines()) - 1} ranges")


if __name__ == "__main__":
    main()
