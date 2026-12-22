"""Turns NASA Glenn's thermodynamic tables into gases.txt: the gases of a Claus furnace, digit for digit.

The tables are public: thermo.inp of https://github.com/nasa/cea, described in NASA/TP-2002-211556 (McBride, Zehe and
Gordon, 2002). Download it, then:
    python3 -I web/data/gases.py <thermo.inp>
"""
import hashlib
import math
import sys
from pathlib import Path

GASES = ["H2S", "SO2", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S", "SH", "SO", "COS", "CS2", "CO", "CO2", "CH4",
         "H2", "H2O", "O2", "N2", "NH3", "H", "O", "OH"]


def number(field):
    return float(field.replace("D", "E").replace(" ", ""))


path = Path(sys.argv[1])
raw = path.read_bytes()
lines = raw.decode("ascii", "replace").splitlines()
gases = {}
for at, line in enumerate(lines):
    name = line[:18].split(" ")[0]
    if name not in GASES or name in gases or line.startswith((" ", "-", "!")):
        continue
    head = lines[at + 1]
    ranges = int(head[:2])
    if not ranges or int(head[50:52]):
        continue  # a reactant with one temperature only, or a solid or liquid
    atoms = {}
    for i in range(5):
        symbol, many = head[10 + 8 * i:12 + 8 * i].strip(), head[12 + 8 * i:18 + 8 * i].strip()
        if symbol and float(many):
            atoms[symbol.capitalize()] = int(float(many))
    pieces = []
    for r in range(ranges):
        span, one, two = lines[at + 2 + 3 * r:at + 5 + 3 * r]
        pieces.append({
            "from": number(span[:11]), "to": number(span[11:22]),
            "a": [number(one[16 * i:16 * i + 16]) for i in range(5)] + [number(two[16 * i:16 * i + 16]) for i in range(2)],
            "b": [number(two[48:64]), number(two[64:80])],
        })
    gases[name] = {"about": line[18:].strip(), "atoms": atoms, "molar_mass": number(head[52:65]), "formation": number(head[65:80]), "ranges": pieces}

missing = [g for g in GASES if g not in gases]
if missing:
    sys.exit(f"not in the tables: {missing}")
# Each entry has to give back the heat of formation it is printed with.
for name, gas in gases.items():
    piece, t = gas["ranges"][0], 298.15
    a, b = piece["a"], piece["b"]
    if piece["from"] <= 300.0:
        powers = [-1 / t**2, 0.0, 1.0, t / 2, t**2 / 3, t**3 / 4, t**4 / 5]
        h = 8.31451 * t * (sum(x * p for x, p in zip(a, powers)) + a[1] * math.log(t) / t + b[0] / t)
        if abs(h - gas["formation"]) > 1.0:
            sys.exit(f"{name}: {h:.1f} J/mol at 298.15 K, printed as {gas['formation']}")

out = Path(__file__).with_name("gases.txt")
text = [
    "# NASA Glenn thermodynamic tables, NASA/TP-2002-211556, from https://github.com/nasa/cea/blob/main/data/thermo.inp",
    f"# sha256 {hashlib.sha256(raw).hexdigest()}",
    "# gas: name, atoms, g/mol, J/mol of formation at 298.15 K, then where NASA took it from",
    "# range: from K, to K, a1 to a7 of Cp/R = a1/T^2 + a2/T + a3 + a4 T + a5 T^2 + a6 T^3 + a7 T^4, b1 of enthalpy, b2 of entropy",
]
for name in GASES:
    gas = gases[name]
    atoms = ",".join(f"{k}{v}" for k, v in gas["atoms"].items())
    text.append(f"gas {name} {atoms} {gas['molar_mass']!r} {gas['formation']!r} {gas['about']}")
    for r in gas["ranges"]:
        text.append(" ".join(["range"] + [repr(v) for v in [r["from"], r["to"], *r["a"], *r["b"]]]))
out.write_text("\n".join(text) + "\n")
print(f"{out.name}: {len(gases)} gases")
