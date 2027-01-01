#!/usr/bin/env python3
"""Copy the heat records that a plant network needs out of NASA's file into tests/fixtures/plant/heat_records.tsv.

    python3 -I scripts/plant/heat_records.py thermo.inp [--check]

`thermo.inp` is the data file of CEA (source `nasa-cea` in sources.tsv). Each row is one temperature range of one substance with
its nine-term record, and the enthalpies it gives at both ends and in between, at 350 K where that is. `crates/forl-thermo-bridge/src/records.rs`
holds the same numbers, and `tests/records.rs` there compares the two. `--check` compares instead of writing.
"""
import math
import pathlib
import sys

OUT = pathlib.Path(__file__).resolve().parents[2] / "tests/fixtures/plant/heat_records.tsv"
GAS_CONSTANT = 8.314462618
WANTED = {
    "H2S": 2, "H2O(L)": 2, "C6H6(L)": 1, "C7H8(L)": 1, "C6H14(L),n-hexa": 1, "C7H16(L),n-hept": 1, "C8H18(L),n-octa": 1, "SO2": 2, "CO2": 1,
    "C3H6,propylene": 2, "C(gr)": 2, "H2": 1, "CH4": 1, "C2H6": 1, "C2H4": 1, "C3H8": 1, "C4H10,n-butane": 1, "C4H10,isobutane": 1,
    "C4H8,isobutene": 1, "C4H8,cis2-buten": 1, "C4H8,tr2-butene": 1, "C5H10,1-pentene": 1, "C6H12,1-hexene": 1, "C8H16,1-octene": 1, "C5H12,n-pentane": 1, "C5H12,i-pentane": 1, "C7H16,2-methylh": 1, "C8H18,isooctane": 1, "O2": 1, "N2": 1, "H2O": 1,
}


def enthalpy(terms, t):
    basis = [-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, 1]
    return GAS_CONSTANT * math.fsum(a * b for a, b in zip(terms, basis))


def rows(lines):
    yield "name\tformation\tlow\thigh\ta1\ta2\ta3\ta4\ta5\ta6\ta7\tb1\th_low\tmiddle\th_middle\th_high"
    for name, ranges in WANTED.items():
        start = next(i for i, line in enumerate(lines) if line[:18].split("  ")[0].strip() == name)
        formation = float(lines[start + 1][65:80])
        for k in range(ranges):
            head, first, second = lines[start + 2 + 3 * k : start + 5 + 3 * k]
            low, high = float(head[:11]), float(head[11:22])
            fields = [first[i : i + 16] for i in range(0, 80, 16)] + [second[:16], second[16:32], second[48:64]]
            terms = [float(f.replace("D", "e")) for f in fields]
            middle = 350.0 if low < 350 < high else (low + high) / 2
            shown = [name, repr(formation), repr(low), repr(high), *map(repr, terms)]
            yield "\t".join([*shown, f"{enthalpy(terms, low):.4f}", repr(middle), f"{enthalpy(terms, middle):.4f}", f"{enthalpy(terms, high):.4f}"])


def main():
    paths = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(paths) != 1:
        sys.exit(__doc__)
    text = "\n".join(rows(pathlib.Path(paths[0]).read_text(encoding="utf-8", errors="replace").splitlines())) + "\n"
    if "--check" not in sys.argv:
        OUT.write_text(text, encoding="utf-8")
    elif OUT.read_text(encoding="utf-8") != text:
        sys.exit(f"{OUT.name} differs from NASA's file")
    print(text, end="")


if __name__ == "__main__":
    main()
