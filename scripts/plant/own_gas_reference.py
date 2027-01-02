#!/usr/bin/env python3
"""Work out without FORL what its refinery does with its own gas, and compare with the state of a day (RC-33.70).

    python3 scripts/plant/own_gas_reference.py --day DAY.tsv[.gz]     every hour of the day: the bead's second judgment
    python3 scripts/plant/own_gas_reference.py --write DAY.tsv[.gz]   write own_gas_reference.tsv from the day's first hour
    python3 scripts/plant/own_gas_reference.py [--check]              the numbers that came in, in that table, give those that came out again

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints. From it come the three gases that the refinery has left (`GASPLANT.0`, `STABILIZER.2`,
`PSA.1`), the heats of the six older fires and of the naphtha hydrotreater's two, the streams at the hydrotreater, the coker, the cracker and the hydrogen plant's furnace, and what the reboilers
take. Everything behind that is worked out here: the amine wash, the mixed gas, the fires and the boilers, the hydrotreater's exchanger, the heats of
the three new fires, the steam, its three mains and the turbine between them (RC-33.73). Since RC-33.89 also: what the crude heater and the hydrogen plant's
furnace give to coils, what steam adds where hot products cannot warm a feed enough, and the deaerator. Since RC-60 also the sulfur plant, from the acid
gases of both regenerators (`sulfur_reference.py`), and since RC-68 the unit that cleans its tail gas (`tail_gas_reference.py`). The turbine's last part and its condenser stand in
`condensing_reference.py`, the exchangers for the feeds in `site_balance_reference.py`.

What differs from FORL's way:
- The equilibrium of the amine is a quadratic equation, where FORL bisects. All equations of a column go to a root finder together, where FORL sweeps.
- What the regenerator and its coolers take together follows from the gases alone.
- Sulfur dioxide has a heat of its own in the chimneys. FORL's fire takes that of carbon dioxide.
- Superheated steam is IAPWS R7-97(2012), region 2, and boiling water IAPWS SR1-86(1992), both typed in from their prints. What is done otherwise with the
  mains and the turbine stands in `steam_turbine_reference.py`. The liquid that pumps lift is IF97, region 1, from `pumps_reference.py`.
- Fires and mains hang on each other by the steam that the crude heater superheats. A root finder asks for that heat, where FORL goes round until it stands.
  So it does for the deaerator's steam.

What is the same: the tables. Hydrogen, methane, ethane, ethylene, propane and the gases of a chimney have GRI-Mech 3.0's records in both, all others NASA's.
So are two conventions of the ledger, because streams come with their enthalpies: below 300 K a gas keeps the heat capacity of the first kelvin, and an
oil's zero hangs on the record of liquid water.
`--day` also tells how far the numbers move when NASA's records stand in for GRI-Mech's. The amine's law has the constants that `amine_reference.py` fits.
"""
import argparse
import csv
import gzip
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq, root

sys.path.insert(0, str(Path(__file__).resolve().parent))
import amine_reference as amine
import crude_tower_reference as tower
import reformer_reference as reformer
import sulfur_reference as claus
import steam_turbine_reference as turbine
import tail_gas_reference as behind_it
from cracker_catalyst_reference import steam_kj_kg
from cracker_chimney_reference import GRI as SMOKE, enthalpy as smoke_mol
from crude_refinery_reference import GRI, WATER as DENSE, oil_heat
from heaters_reference import plain
from gaps import sized  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "own_gas_reference.tsv"
R, ZERO, STANDARD, START, ATMOSPHERE = 8.314462618, 273.15, 298.15, 300.0, 101325.0
CLOSE, CLOSE_K = 1e-4, 0.01  # as the bead's second judgment has it
WEIGHTS = {"C": 12.011, "H": 1.008, "S": 32.06, "N": 14.007, "O": 15.999, "Ni": 58.6934, "V": 50.9415}  # g/mol
STEAM = 2 * WEIGHTS["H"] + WEIGHTS["O"]
AIR_O2, AIR_K, WALLS = 0.209476, 293.15, 0.02
COLD = 311.0  # K, at which the refinery's units pass their streams on
LEAN_K, TRAINS, BOUND = 316.0, 5.02, 0.0272
APPROACH, INLET_K, COOLS_K, WARMER = 80.0, 307.5 + ZERO, 100 / 1.8, 15.0
FIRED, MAKE_UP_K, NEAREST = 301.0, 288.15, 15.0  # K: gas before the furnace, water from outside, and the least between two streams that exchange heat
MORE = 440e3  # J/kg that the cracked oils hold beyond the law for their elements
FIRES = (
    ("TOWERFIRE", "TOWER/heater"), ("VACUUMFIRE", "VACUUM/heater"), ("REFORMERFIRE1", "REFORMER/heater.1"), ("REFORMERFIRE2", "REFORMER/heater.2"),
    ("REFORMERFIRE3", "REFORMER/heater.3"), ("REFORMERFIRE4", "REFORMER/heater.4"), ("TREATERFIRE", "HYDROTREATER/heater"), ("COKERFIRE", "COKER/heater"),
    ("CRACKERFIRE", "CRACKER/heater"), ("BOILERS", "BOILERS/tubes"), ("NAPHTHAFIRE", "NAPHTHATREATER/heater"), ("STRIPPERFIRE", "NAPHTHATREATER/reboiler"),
    ("SULFUR", "SULFUR/burner"),
)
BOILERS = 9  # in this list. They get what all others leave
SULFUR = 12  # the burner under what is left of the sulfur plant's tail gas. The unit of that name is the whole plant
FULL = (52.115226, 40.839945, 20.625008)  # kg/s, the size of the turbine's parts: what came to each in the usual hour until RC-33.89


def table(name):
    # A path of its own stays as it is.
    with open(PLANT / name, encoding="utf-8", newline="") as text:
        return list(csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE))


SAID = {(row["case"], row["quantity"]): row["printed"] for row in table("figures.tsv")}
said = lambda case, quantity: plain(SAID[case, quantity])
kelvin = lambda fahrenheit: (fahrenheit + 459.67) / 1.8


def stack(*cases, runs=None):
    """Oxygen in the dry gas and K: the mean of a test's runs, or of the means that its report prints."""
    mean = lambda what: float(np.mean([said(f"stack/{case}", f"{what}_{run}") for case in cases for run in runs or ("mean",)]))
    return mean("oxygen") / 100, kelvin(mean("stack_temperature"))


def tests(name):
    """The same over all tests of a heater. A test without a temperature takes the others', as in `heaters_reference.py`."""
    import heaters_reference as heaters

    found = [heaters.stack(case) for case in heaters.STACKS[name]]
    return tuple(float(np.mean(one)) for one in zip(*found))


FOUR = (1, 2, 3, 4)
STACKS = [tests(name) for _, name in FIRES[:6]] + [
    stack("gas-oil-2020", runs=FOUR), stack("coker-2020", runs=FOUR), stack("cracker-charge-2017"), stack(*(f"boiler-{year}" for year in (2016, 2017, 2020, 2021))),
] + [(said(case, "oxygen") / 100, kelvin(said(case, "stack_temperature"))) for case in ("stack/naphtha-charge-2017", "stack/naphtha-stripper-2017")]
TAIL = lambda quantity: said("tail-gas-unit/industrial", quantity)
STACKS += [(TAIL("stack_o2") / (1 - TAIL("stack_h2o")), TAIL("stack_temperature") + ZERO)]

# ---------------------------------------------------------------------------------------------------------------------------
# Heats
# ---------------------------------------------------------------------------------------------------------------------------
NASA = {(row["name"], float(row["high"])): [float(row[k]) for k in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")] for row in table("heat_records.tsv")}
GRI_ETHYLENE = (3.95920148, -0.00757052247, 5.70990292e-05, -6.91588753e-08, 2.69884373e-11, 5089.77593)  # GRI-Mech 3.0, 200 to 1000 K
OF_GRI = {"H2": GRI["H2"], "CH4": GRI["P1"], "C2H6": GRI["P2"], "C3H8": GRI["P3"], "ethylene": GRI_ETHYLENE} | {gas: terms[0] for gas, terms in SMOKE.items()}
OF_NASA = {
    "H2S": "H2S", "SO2": "SO2", "propylene": "C3H6,propylene", "isobutane": "C4H10,isobutane", "isobutene": "C4H8,isobutene",
    "cis-2-butene": "C4H8,cis2-buten", "trans-2-butene": "C4H8,tr2-butene", "1-pentene": "C5H10,1-pentene",
}
RECORDS = {name: NASA[there, 1000.0] for name, there in OF_NASA.items()} | {name: [0.0, 0.0, *terms] for name, terms in OF_GRI.items()}
OTHERS = {"H2": "H2", "CH4": "CH4", "C2H6": "C2H6", "C3H8": "C3H8", "ethylene": "C2H4", "CO2": "CO2", "H2O": "H2O", "N2": "N2", "O2": "O2"}
ALL_NASA = RECORDS | {name: NASA[there, 1000.0] for name, there in OTHERS.items()}


def of_record(terms, t):
    basis = (-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, 1)
    return R * math.fsum(a * b for a, b in zip(terms, basis))


def liquid_water(t):
    return of_record(NASA["H2O(L)", 373.15], t)


def graphite(t):
    return of_record(NASA["C(gr)", 600.0 if t <= 600 else 2000.0], t)


def bound(atoms):
    """J that an oil's elements bring to it: what it gives off when it burns, by Channiwala and Parikh, over what it burns to.

    Streams come from the day with their enthalpies, so the zero has to be the day's: liquid water by its record, 1.5 J/mol above the tabulated number.
    """
    water = liquid_water(STANDARD) / 2
    per = {"C": (34.91e6, -393510.0), "H": (117.83e6, water), "S": (10.05e6, -296810.0), "N": (-1.51e6, 0.0), "O": (-10.34e6, 0.0)}
    return sum(mol * (per[e][0] * WEIGHTS[e] / 1000 + per[e][1]) for e, mol in atoms.items() if e in per)


class Heat:
    """Enthalpies of the day's components, with their heats of formation."""

    def __init__(self, atoms, oils, records):
        self.atoms, self.records, self.kept = atoms, records, {}
        self.lump = {}
        for name, held in atoms.items():
            c, h = held.get("C", 0), held.get("H", 0)
            if name not in records and set(held) == {"C", "H"}:
                self.lump[name] = reformer.AT[{2 * c + 2: "P", 2 * c: "N", 2 * c - 6: "A"}[h] + str(c)]
        if not oils:  # a stream of molecules only
            return
        self.gravity = {name: kg_m3 / DENSE for name, (kg_m3, _, _) in oils.items() if kg_m3}
        boils = {name: (low + high) / 2 - ZERO for name, (_, low, high) in oils.items() if low}
        boils |= {"coker-naphtha": 125.0, "coker-gas-oil": 371.0}
        self.oil = {name: oil_heat(self.gravity[name], at) for name, at in boils.items()}
        for name in ("cracked-gasoline", "cycle-oils"):
            self.oil[name] = lambda t, g=self.gravity[name]: MORE + float(tower.heats(t, g)[0] - tower.heats(STANDARD, g)[0])

    def mol(self, name, t):
        """J/mol of a gas. The day's ledger starts at 300 K, and below that a gas keeps the heat capacity of the first kelvin."""
        if t < START:
            first = self.mol(name, START)
            return first + (self.mol(name, START + 1) - first) * (t - START)
        if name not in self.lump:
            return of_record(self.records[name], t)
        if t not in self.kept:
            self.kept[t] = reformer.heats(t)[:, 1]
        return float(self.kept[t][self.lump[name]])

    def gas(self, gas, t):
        return math.fsum(mol * self.mol(name, t) for name, mol in gas.items())

    def kg(self, gas):
        return math.fsum(mol * sum(WEIGHTS[e] * n for e, n in self.atoms[name].items()) for name, mol in gas.items()) / 1000

    def count(self, gas):
        """Moles of each element."""
        found = dict.fromkeys(WEIGHTS, 0.0)
        for name, mol in gas.items():
            for e, n in self.atoms[name].items():
                found[e] += n * mol
        return found


# ---------------------------------------------------------------------------------------------------------------------------
# The wash. Only hydrogen sulfide is taken up, because these gases hold no carbon dioxide.
# ---------------------------------------------------------------------------------------------------------------------------
class Wash:
    def __init__(self):
        self.k = amine.fit()["MDEA"][1]
        test = lambda quantity: said("amine-circuit/signalta-a", quantity)
        self.w = test("amine") / 100
        self.kg = test("amine_flow") * 0.003785411784 * 60 * amine.DENSITY * TRAINS  # an hour
        self.per_kg = self.w / amine.MOLAR["MDEA"]
        shares = {tray: test(f"share_to_tray_{tray}") / 100 for tray in (1, 7, 13)}
        self.shares = np.array([shares[1], 0, shares[7], 0, shares[13], 0, 0])  # 6, 6 and 8 trays are 2, 2 and 3 stages
        self.bottom = test("reboiler_pressure") * 6894.757
        boils = brentq(lambda t: float(amine.water(t)[0]) - self.bottom, 350, 420, xtol=1e-10)
        _, liquid, steam = amine.water(boils)
        self.heat = test("steam") * 0.45359237 / (0.003785411784 * amine.DENSITY) * float(steam - liquid)
        self.feed_k, self.condenser = kelvin(test("stripper_feed_temperature")), kelvin(test("condenser_temperature"))

    def equilibrium(self, t, w, s):
        """Pa of hydrogen sulfide over the solvent, and the heat that it gave off, J/mol of amine."""
        k0, k1, k2, k3, _ = self.k
        total = w * amine.DENSITY / amine.MOLAR["MDEA"] / 1000
        ks = np.exp(k0 + k1 * (1 / t - 1 / 350) + k2 * s + k3 * (total - 3))
        held, ions = s * total, BOUND * total
        # Free amine and protons share the amine, and the protons balance both acids: a quadratic equation in the protons.
        b, c = ks * (total + ions + held) - ions, ks * total * (ions + held)
        protons = 2 * c / (b + np.sqrt(b * b - 4 * (ks - 1) * c))
        q = ks * (total - protons)
        henry = amine.H2S[0] * np.exp(amine.H2S[1] * (1 / t - 1 / 298.15))
        return 1000 * held * protons / (protons + q) / henry, R * (held * q / (protons + q) / total * k1 + s * amine.H2S[1])

    def level(self, t, w, s):
        """J/kg of the loaded solvent, for a kilogram without its gas."""
        return amine.solution("MDEA", w, t) - w / amine.MOLAR["MDEA"] * self.equilibrium(t, w, s)[1]

    def absorber(self, mol, sulfide, enters_k, capacity, pascal, lean):
        """Every stage from the top: K, moles of sulfide for each mole of the other gases, loading."""
        n, passing, carrier = 7, np.cumsum(self.shares) * self.kg, mol - sulfide
        start = self.level(LEAN_K, self.w, lean)

        def gained(v, first):
            return v * passing - np.r_[0, v[:-1] * passing[:-1]] - self.shares * self.kg * first

        def equations(x):
            t, s, y = x[:n] * 100, np.exp(x[n : 2 * n]), np.exp(x[2 * n :])
            over, _ = self.equilibrium(t, self.w, s)
            warmed = gained(self.level(t, self.w, s), start) - mol * capacity * (np.r_[t[1:], enters_k] - t)
            up = np.r_[y[1:], sulfide / carrier]
            # Each stage and all above it: what the gas lost is in the solvent.
            taken = carrier * (up - y[0]) - self.per_kg * (s * passing - lean * passing)
            return np.r_[np.log(over * (1 + y) / (y * pascal)), taken / (carrier * up), warmed / (self.kg * 37000)]

        rich = lean + sulfide / (self.per_kg * self.kg)
        down = np.linspace(0, 1, n) ** 3
        top = float(self.equilibrium(LEAN_K, self.w, lean)[0]) / pascal
        guess = np.r_[np.linspace(3.16, 3.24, n), np.log(lean) + down * np.log(rich / lean), np.log(top) + down * np.log(0.2 * sulfide / carrier / top)]
        found = root(equations, guess, method="hybr", options={"xtol": 1e-13, "maxfev": 40000})
        assert np.abs(found.fun).max() < 1e-9, ("absorber", np.abs(found.fun).max(), found.message)
        return found.x[:n] * 100, np.exp(found.x[2 * n :]), np.exp(found.x[n : 2 * n])

    def regenerator(self, rich):
        """Every stage from the reboiler up: K, Pa, mole fraction of sulfide in the vapor, loading. Then the reflux, kg for each kg of solvent."""
        n, molar = 11, amine.WATER
        pressure, water = np.linspace(self.bottom, self.bottom - 2.5e4, n), (1 - self.w) / molar
        feed = self.level(self.feed_k, self.w, rich)
        fall_k = float(amine.water(self.condenser)[1])

        def equations(x, full=False):
            t, s, steam = x[:n] * 100, np.exp(x[n : 2 * n]), np.exp(x[2 * n :])
            reflux = np.r_[0, steam[:-1]]
            w = self.w / (1 + reflux * molar)
            over, held = self.equilibrium(t, w, s)
            boils, liquid, vapor = amine.water(t)
            of_water = boils * (water + reflux) / (water + reflux + self.per_kg)
            level = amine.solution("MDEA", self.w, t) - self.per_kg * held
            up = steam * over / of_water / self.per_kg
            out = np.r_[
                (of_water + over) / pressure - 1,
                np.log((s[0] + up) / np.r_[s[1:], rich]),
                (self.heat + np.r_[level[1:], feed] - level[0]) / (steam * molar * (vapor - np.r_[liquid[1:], fall_k])) - 1,
            ]
            return (t, over / (of_water + over), s, steam[-1] * molar) if full else out

        lean, up = 0.0017, np.linspace(0, 1, n)
        guess = np.r_[np.linspace(3.87, 3.79, n), np.log(lean) + up * np.log(0.5 * rich / lean), np.log(0.115 / molar * (1.3 - 0.3 * up))]
        found = root(equations, guess, method="hybr", options={"xtol": 1e-13, "maxfev": 40000})
        assert np.abs(found.fun).max() < 1e-9, ("regenerator", np.abs(found.fun).max(), found.message)
        t, share, s, reflux = equations(found.x, True)
        return t, pressure, share, s, reflux

    def circuit(self, mol, sulfide, enters_k, capacity, pascal):
        """The same solvent goes around until neither column moves it."""
        lean = 0.0017
        for _ in range(60):
            washed = self.absorber(mol, sulfide, enters_k, capacity, pascal, lean)
            stripped = self.regenerator(float(washed[2][-1]))
            before, lean = lean, float(stripped[3][0])
            if abs(lean / before - 1) < 1e-12:
                return washed, stripped
        raise AssertionError("the solvent does not settle")


# ---------------------------------------------------------------------------------------------------------------------------
# One hour
# ---------------------------------------------------------------------------------------------------------------------------
class Hour:
    """What the day says of one hour. It remembers what was asked of it."""

    def __init__(self, rows):
        self.rows, self.asked = rows, {}

    def __call__(self, place, quantity):
        value = self.rows[place, quantity]
        self.asked[place, quantity] = value
        return value

    def some(self, place, start):
        """All that a stream holds more than nothing of."""
        found = {q[len(start) :]: v for (p, q), v in self.rows.items() if p == place and q.startswith(start) and v != 0}
        self.asked |= {(place, start + name): v for name, v in found.items()}
        return found


def fire(heat, atoms, gross, oxygen, stack_k):
    """For each joule of gross heat: the smoke in mol, the oxygen in its air, and the share that the chimney takes."""
    c, h, s, o, n = (atoms[e] / gross for e in "CHSON")
    inert = (1 - AIR_O2) / AIR_O2
    needed = c + h / 4 + s - o / 2
    dry = c + s + n / 2 + needed * inert
    spare = oxygen * dry / (1 - oxygen / AIR_O2)
    drawn = needed + spare
    smoke = {"CO2": c, "SO2": s, "H2O": h / 2, "N2": n / 2 + drawn * inert, "O2": spare}
    air = {"O2": drawn, "N2": drawn * inert}
    cold = heat.gas({k: v for k, v in smoke.items() if k != "H2O"}, START) + smoke["H2O"] * liquid_water(START)
    warm = heat.gas(air, AIR_K) - heat.gas(air, START)
    return smoke, air, heat.gas(smoke, stack_k) - cold - warm


def gross(heat, gas, oil, oils):
    """J that a gas gives when it burns at 300 K and all water ends as a liquid, and its atoms. The vapor of an oil counts as a liquid."""
    atoms = heat.count(gas)
    for e, mol in oil.items():
        atoms[e] += mol
    came = heat.gas(gas, START) + bound(oil) + sum(kg * heat.oil[name](START) for name, kg in oils.items())
    needed = atoms["C"] + atoms["H"] / 4 + atoms["S"] - atoms["O"] / 2
    left = heat.gas({"CO2": atoms["C"], "SO2": atoms["S"], "N2": atoms["N"] / 2}, START) + atoms["H"] / 2 * liquid_water(START)
    return came + needed * heat.mol("O2", START) - left, atoms, came


def law(t, gravity, vapor=False):
    """J/kg of an oil above 0 °C by the Bureau of Standards' law."""
    return float(tower.heats(t, gravity)[2 if vapor else 0])


def exchanger(day, heat):
    """The hydrotreater's outlet warms its feed, and what the heater still gives. Naphtha in the diesel is a gas from the start."""
    def stream(*names):
        gas, oils, elements = {}, {}, {}
        for name in names:
            for into, start in ((gas, "amount."), (oils, "oil_mass."), (elements, "oil.")):
                for k, v in day.some(name, start).items():
                    into[k] = into.get(k, 0.0) + v
        fixed = bound(elements)
        return lambda t: heat.gas(gas, t) + fixed + math.fsum(kg * heat.oil[k](t) for k, kg in oils.items())

    feed, outlet = stream("DIESELS.0", "HTGAS.0"), stream("HYDROTREATER.0")
    comes = day("DIESELS.0", "enthalpy") + day("HTGAS.0", "enthalpy")
    top = day("HYDROTREATER.0", "temperature")
    leaves = top - APPROACH
    passed = feed(leaves) - comes
    cools = lambda joules: brentq(lambda t: outlet(top) - outlet(t) - joules, 280, top, xtol=1e-9)
    warm = np.linspace(brentq(lambda t: feed(t) - comes, 280, 400, xtol=1e-9), leaves, 60)
    closest = min(cools(feed(leaves) - feed(t)) - t for t in warm)
    found = {
        "heat_passed": passed, "feed_in_temperature": warm[0], "feed_out_temperature": leaves, "outlet_in_temperature": top,
        "outlet_out_temperature": cools(passed), "closest_approach": closest,
    }
    return found, feed(day("HYDROTREATER/bed@0", "temperature")) - comes - passed


def coker(day, heat):
    """J of the coker's heater: what the books ask, what all products hold more in the drum, the oil that goes around, less what the feed brings along."""
    drum = day("COKER/drum", "temperature")
    kg = lambda place: 3600 * day(place, "mass_flow")
    fresh, coke, naphtha, gas_oil = (kg(place) for place in ("VACUUM.4", "COKER.0", "COKER.2", "COKER.3"))
    residue = day.some("VACUUM.4", "oil_mass.")
    dense = sum(residue.values()) / sum(mass / heat.gravity[name] for name, mass in residue.items())
    gas = day.some("COKER.1", "amount.")
    around = said("coker/atyrau-21-10-6", "secondary_feed") / said("coker/atyrau-21-10-6", "primary_feed") * fresh
    light, heavy = heat.gravity["coker-naphtha"], heat.gravity["coker-gas-oil"]
    return math.fsum((
        day("COKER", "heat"), coke * (graphite(drum) - graphite(COLD)) / 0.012011, heat.gas(gas, drum) - heat.gas(gas, COLD),
        naphtha * (law(drum, light, True) - law(COLD, light)), gas_oil * (law(drum, heavy, True) - law(COLD, heavy)),
        around * (law(drum, heavy, True) - law(INLET_K, heavy)), -fresh * (law(INLET_K, dense) - law(COLD, dense)),
    ))


def cracker(day):
    """J that both vacuum gas oils take from where the preheat train leaves them. By the Bureau's law the heat of every liquid oil grows alike."""
    wanted = day("CRACKER/preheater", "temperature")
    warm = [(day(f"VACUUM/{name}.warm", "heat_content"), day(f"VACUUM/{name}.warm", "temperature")) for name in ("light_gas_oil", "heavy_gas_oil")]
    return sum(joules * (law(wanted, 0.9) / law(t, 0.9) - 1) for joules, t in warm)


def furnace(day, heat, pascal, main):
    """J that the hydrogen plant's furnace leaves for its boiler, and the rows of the coil before that. The coil warms the furnace's own feed: steam from the
    high main, and natural gas."""
    burned = {}
    for name in ("feed.furnace-gas", "PURIFIER.1", "PURGE.1"):
        for gas, mol in day.some(name, "amount.").items():
            burned[gas] = burned.get(gas, 0.0) + mol
    brings = -day("FURNACE/steam-and-walls", "heat") - WALLS * gross(heat, burned, {}, {})[0]
    feed, hot = day.some("feed.natural-gas-and-steam", "amount."), day("feed.natural-gas-and-steam", "temperature")
    kg = feed.pop("H2O") * STEAM / 1000
    takes = kg * (1000 * steam_kj_kg(pascal, hot) - main.heat) + heat.gas(feed, hot) - heat.gas(feed, FIRED)
    # What leaves the tubes is hotter than 1000 K, where the records have a second part. Traces that did not burn hold no heat worth a name.
    flue = {gas: mol for gas, mol in day.some("FURNACE.0", "amount.").items() if mol > 1e-3}
    chimney = day("FURNACE.0", "temperature")
    above = lambda t: math.fsum(mol * (smoke_mol(gas, t) - smoke_mol(gas, chimney)) for gas, mol in flue.items())
    before, behind = (brentq(lambda t: above(t) - joules, chimney, 2000, xtol=1e-9) for joules in (brings, brings - takes))
    assert before >= hot + NEAREST and behind >= main.kelvin + NEAREST, (before, behind)
    coil = {"heat_passed": takes, "flue_gas_before": before, "flue_gas_behind": behind, "temperature_before": main.kelvin, "temperature_warmed": hot}
    return brings - takes, {("FURNACE/feed-coil", q): v for q, v in coil.items()}


def crude_heater(day, above, joules, cold, hot):
    """The rows of the coil for steam in the crude heater, and of the crude's last tubes behind it. `above`: J that its flue gas holds above its air."""
    before = hot + NEAREST
    left = above(before) - joules
    behind = brentq(lambda t: above(t) - left, 300, before, xtol=1e-9)
    # An oil's heat grows alike at every gravity, and that of the water that the desalter left in it grows evenly.
    comes, holds = day("PREHEAT/crude.11", "temperature"), day("PREHEAT/crude.11", "heat_content")
    water = 4200.0 * day("PREHEAT/crude.11", "water")
    oil = holds - water * (comes - 273.15)
    warms = left - above(comes + NEAREST)
    leaves = brentq(lambda t: oil * (law(t, 0.9) / law(comes, 0.9) - 1) + water * (t - comes) - warms, comes, 700, xtol=1e-9)
    assert behind >= cold + NEAREST and behind >= leaves + NEAREST and warms > 0, (behind, leaves)
    coil = {"heat_passed": joules, "flue_gas_before": before, "flue_gas_behind": behind, "temperature_before": cold, "temperature_warmed": hot}
    tubes = {"heat_passed": warms, "flue_gas_before": behind, "flue_gas_behind": comes + NEAREST, "temperature_before": comes, "temperature_warmed": leaves}
    return {("TOWER/steam-coil", q): v for q, v in coil.items()} | {("TOWER/last-tubes", q): v for q, v in tubes.items()}


def liquid_j_kg(kelvin):
    """Boiling water by IAPWS SR1-86."""
    return float(amine.water(kelvin)[1])


def tank_k(feed, pascal, fed_k):
    """How hot the deaerator boils, K, when `feed` kg/s leave it for boilers at `pascal` that want them at `fed_k`: the pump warms the water by the rest."""
    import pumps_reference as pumps  # that script reads a day with this one

    behind = lambda t: pumps.lifted(feed, pumps.water_kg_m3(t), pumps.pressure(t), pascal)["shaft_power"] / feed
    return brentq(lambda t: liquid_j_kg(t) + behind(t) - liquid_j_kg(fed_k), fed_k - 10, fed_k + 1, xtol=1e-10)


def draws(feed, boils, left, make_up, returned_w, main_heat, shell):
    """The steam that the deaerator takes, kg/s. `left`: what the turbine's last part would get without it, `shell`: the Pa behind that part."""
    import pumps_reference as pumps

    cool = turbine.boils(shell)
    cold, dense, tank = pumps.water_j_kg(cool), pumps.water_kg_m3(cool), pumps.pressure(boils)
    lifts = lambda kg: pumps.lifted(kg, dense, shell, tank)["shaft_power"]
    comes = lambda kg: returned_w + make_up * liquid_j_kg(MAKE_UP_K) + (left - kg) * cold + lifts(left - kg) + kg * main_heat
    # Without the work of the condensate's pump it would take a little more steam.
    most = (feed * liquid_j_kg(boils) - returned_w - make_up * liquid_j_kg(MAKE_UP_K) - left * cold) / (main_heat - cold)
    assert 0 < most < left, (most, left)
    return brentq(lambda kg: comes(kg) / (feed * liquid_j_kg(boils)) - 1, 0.9 * most, most, xtol=1e-12)


def deaerator(day, made, used, out, back, main, pascal, fed_k):
    """The rows of the deaerator. Flows in kg/s, `back` the pairs of a reboiler's condensate and the K at which it condensed, `main` the low one."""
    feed = made / (1 - out)
    boils = tank_k(feed, pascal, fed_k)
    returned = math.fsum(kg for kg, _ in back)
    returned_w = math.fsum(kg * liquid_j_kg(t) for kg, t in back)
    make_up, left = used + out * feed, made - used - returned
    # The turbine's last part and its condenser hang on the steam that is left for them: condensing_reference.py finds their pressure.
    takes = draws(feed, boils, left, make_up, returned_w, main.heat, day("TURBINE/condenser", "pressure"))
    rows = {
        "temperature": boils, "steam": takes * 3600, "mass_flow": feed, "condensate_of_the_reboilers": returned, "condensate_of_the_reboilers_heat": returned_w * 3600,
        "condensate_of_the_turbine": left - takes, "make_up": make_up, "let_out_by_the_boilers": out * feed, "make_up_temperature": MAKE_UP_K,
    }
    return {("DEAERATOR", q): v for q, v in rows.items()} | {("STEAM", "left_over"): (left - takes) * 3600}


# What hot products warm: the heat that it takes, how warm it gets, and who gives.
WARMED = {
    "STABILIZER-feed": (("STABILIZER/feed", "heat"), ("STABILIZER/feed", "temperature"), ("heavy-reformate", "diesel")),
    "DEHEXANIZER-feed": (("DEHEXANIZER/feed", "heat"), ("DEHEXANIZER/feed", "temperature"), ("diesel",)),
    "PSA-gas": (("PSA", "heat"), None, ("kerosene",)),
}


def sulfur_plant(day, heat, second):
    """The rows of the sulfur plant, the smoke and the air that its burner's own do not hold, and what that burner has to give. `second`: the acid gas of the own
    gas circuit and its heat."""
    acid = day.some("REGENERATOR.1", "amount.")
    acid_j = day("REGENERATOR.1", "enthalpy") + second[1]
    for name, mol in second[0].items():
        acid[name] = acid.get(name, 0.0) + mol
    blown = {"O2": AIR_O2, "N2": 1 - AIR_O2}
    beds_k = [day(f"SULFUR/bed.{i}", "inlet_temperature") for i in (1, 2)]
    condenser_k = day("SULFUR/condenser.1", "temperature")
    before = [("furnace", "condenser.1"), ("bed.1", "condenser.2"), ("bed.2", "condenser.3")]
    pascal = [day(f"SULFUR/{place}", "pressure") for pair in before for place in pair]
    unit = [day(f"SULFUR/{place}", quantity) for place, quantity in (("reactor", "inlet_temperature"), ("quench", "temperature"))] + [LEAN_K]
    unit += [day(f"SULFUR/{place}", "pressure") for place in ("reactor", "quench", "absorber")] + [day("SULFUR/absorber", "solvent")]
    of, cleaned, tail, clean = behind_it.closed(acid, acid_j, heat.gas(blown, AIR_K) / AIR_O2, beds_k, condenser_k, pascal, liquid_water(unit[1]), unit)

    # The burner turns all that is left into sulfur dioxide, water and carbon dioxide, and leaves the chimney's oxygen.
    h, s, o, c, n = claus.count(clean)
    oxygen, stack_k = STACKS[SULFUR]
    inert = (1 - AIR_O2) / AIR_O2
    needed = c + s + h / 4 - o / 2
    spare = oxygen * (c + s + n / 2 + needed * inert) / (1 - oxygen / AIR_O2)
    smoke = {"CO2": c, "SO2": s, "H2O": h / 2, "N2": n / 2 + (needed + spare) * inert, "O2": spare}
    air = [of["train", "oxygen"] / AIR_O2, (needed + spare) / AIR_O2]
    asks = heat.gas(smoke, stack_k) - claus.heat(clean, cleaned["absorber", "treated_gas_temperature"]) - air[1] * heat.gas(blown, AIR_K)
    gives = math.fsum(of[f"condenser.{i}", "heat"] for i in (1, 2, 3))
    warmed = [of[f"heater.{i}", "heat"] for i in (1, 2)]
    rows = {
        ("SULFUR/furnace", "temperature"): of["furnace", "temperature"], ("SULFUR/furnace", "air"): air[0], ("SULFUR/burner", "air_for_the_tail_gas"): air[1],
        ("SULFUR", "recovered_by_the_beds"): of["train", "recovered"], ("SULFUR", "heat_into_steam"): gives,
    }
    rows |= {(f"SULFUR/bed.{i}", "outlet_temperature"): of[f"bed.{i}", "outlet_temperature"] for i in (1, 2)}
    for i in (1, 2, 3):
        rows[f"SULFUR/condenser.{i}", "heat"] = of[f"condenser.{i}", "heat"]
        rows[f"SULFUR/condenser.{i}", "sulfur"] = of[f"condenser.{i}", "atoms"] * WEIGHTS["S"] / 1000
    # What there is less of than a millionth of the tail gas, no chimney tells apart.
    least = 1e-6 * sum(tail.values())
    rows |= {("SULFUR", f"tail_gas.{name}"): mol for name, mol in tail.items() if mol > least}
    liquid = math.fsum(of[f"condenser.{i}", "atoms"] for i in (1, 2, 3))
    rows |= {("SULFUR.1", "amount.S8"): liquid / 8, ("SULFUR.1", "mass_flow"): liquid * WEIGHTS["S"] / 1000 / 3600, ("SULFUR.1", "temperature"): condenser_k}
    rows["SULFUR.1", "enthalpy"] = liquid * claus.heat_of(claus.LIQUID, condenser_k)
    rows["SULFUR", "recovered"] = liquid / (liquid + s)
    # Of the two gases behind the beds the chimney tells as little apart. Next to no carbon dioxide stays in the lean solvent.
    apart = lambda place, quantity, v: ("_gas." in quantity and not place and v <= least) or (place, quantity) == ("regenerator", "loading.CO2") or place == "heater.3"
    rows |= {(f"SULFUR/{place}" if place else "SULFUR", quantity): v for (place, quantity), v in cleaned.items() if not apart(place, quantity, v)}
    water = cleaned["quench", "condensed_water"]
    rows |= {("SULFUR.2", "amount.H2O"): water, ("SULFUR.2", "mass_flow"): water * STEAM / 1000 / 3600, ("SULFUR.2", "temperature"): unit[1]}
    rows["SULFUR.2", "enthalpy"] = water * liquid_water(unit[1])
    takes = {f"SULFUR-heater.{i}": one for i, one in enumerate(zip(warmed, beds_k), 1)} | {"SULFUR-heater.3": (cleaned["heater.3", "heat"], unit[0])}
    takes["SULFUR-regenerator-reboiler"] = cleaned["regenerator", "heat"], cleaned["regenerator", "temperature"]
    return rows, smoke, sum(air), asks, gives, takes


def steam(day, heat, boilers, reboiler, sulfur, heaters):
    """`boilers`: J that the boilers get when the crude heater gives so many to steam. `sulfur`: J that the sulfur plant gives, and `heaters` what it takes
    back, each with its name and the K. Returns the rows, that heat of the crude heater's, and between which K the steam takes it."""
    pascal, hot = said("cracker/trecate", "steam_pressure") * 1e5 + ATMOSPHERE, said("cracker/trecate", "steam_temperature") + ZERO
    fed_k = said("cogeneration/trecate-frost", "feed_water_temperature") + ZERO
    high = turbine.at(pascal, hot)
    liquid = lambda t: float(amine.water(t)[1])
    boils = brentq(lambda t: float(amine.water(t)[0]) - pascal, 400, 600, xtol=1e-10)
    out = said("cogeneration/trecate-frost", "blowdown") / said("cogeneration/trecate-frost", "feed_water")
    takes = high.heat - liquid(fed_k) + out / (1 - out) * (liquid(boils) - liquid(fed_k))

    flue = day.some("CRACKER.3", "amount.")
    given = heat.gas(flue, day("CRACKER.3", "temperature")) - heat.gas(flue, said("cracker/trecate", "boiler_outlet_temperature") + ZERO)
    left, always = furnace(day, heat, pascal, high)
    blown = {"TOWER": "feed.tower-steam", "VACUUM": "feed.vacuum-steam", "CRACKER": "feed.cracker-steam", "SMR": "feed.natural-gas-and-steam"}
    fed = {unit: day(name, "amount.H2O") * STEAM / 1000 for unit, name in blown.items()}
    places = {name: f"{name}/reboiler" for name in ("DEHEXANIZER", "STABILIZER", "SPLITTER")}
    places |= {"GASPLANT-desorber": "GASPLANT/desorber.20", "GASPLANT-stabilizer": "GASPLANT/stabilizer.20", "REGENERATOR": "REGENERATOR/reboiler"}
    takers = {f"{name}-reboiler": (day(place, "heat"), day(place, "temperature")) for name, place in places.items()} | {"GASREGENERATOR-reboiler": reboiler}
    takers |= heaters
    for name, (wants, warm, givers) in WARMED.items():
        wanted = day(*wants)
        rest = wanted - math.fsum(day(f"WARMTH/{giver}-to-{name}", "heat_passed") for giver in givers)
        assert rest > -1e-9 * wanted, (name, rest)
        takers[name] = (rest if rest > 1e-9 * wanted else 0.0, day(*warm) if warm else COLD)
    # The hydrogen plant takes the high main and what strips the low one. A reboiler takes the lowest that is warm enough.
    behind = [said("steam/taranto", f"{name}_pressure") * 1e5 for name in ("middle", "low")] + [said("turbine/taranto-tap", "condenser_pressure") * 100]
    asked = (fed["SMR"] / 3600, 0.0, (fed["TOWER"] + fed["VACUUM"] + fed["CRACKER"]) / 3600)
    main_of = {"TOWER": 2, "VACUUM": 2, "CRACKER": 2, "SMR": 0}
    unit_k = {unit: day(name, "temperature") for unit, name in blown.items()}

    def hour(hotter):
        """All rows when the crude heater gives so many joules to the low main's steam, and how many that steam then takes."""
        found = {("STEAM/from.cracker", "steam"): given / takes, ("STEAM/from.furnace", "steam"): left / takes, ("STEAM/from.boilers", "steam"): boilers(hotter) / takes}
        found["STEAM/from.sulfur-plant", "steam"] = sulfur / takes
        made = sum(found.values())
        levels, taken, parts = turbine.mains(high, behind, made / 3600, asked, [(joules / 3600, t) for joules, t in takers.values()], WARMER, FULL)
        for (name, (joules, t)), (main, flow) in zip(takers.items(), taken):
            numbers = {"steam": flow * 3600, "heat": joules, "reboiler_temperature": t, "main_pressure": levels[main].pascal}
            found |= {(f"STEAM/to.{name}", q): v for q, v in numbers.items()}
        for unit, main in main_of.items():
            superheat = fed[unit] * (1000 * steam_kj_kg(levels[main].pascal, unit_k[unit]) - levels[main].heat)
            found |= {(f"STEAM/to.{unit}", q): v for q, v in (("steam", fed[unit]), ("main_pressure", levels[main].pascal), ("superheat", superheat))}
        return found, sum(found[f"STEAM/to.{unit}", "superheat"] for unit, main in main_of.items() if main == 2), made, levels, taken, parts

    first = hour(0.0)[1]
    hotter = brentq(lambda joules: hour(joules)[1] / joules - 1, first / 2, 2 * first, xtol=1e-4)
    found, _, made, levels, taken, parts = hour(hotter)
    back = [(flow, t + WARMER) for (_, flow), (_, t) in zip(taken, takers.values())]
    found |= always | deaerator(day, made / 3600, sum(fed.values()) / 3600, out, back, levels[2], pascal, fed_k)
    found |= {("STEAM", "pressure"): pascal, ("STEAM", "temperature"): hot, ("STEAM", "feed_water_temperature"): fed_k, ("STEAM", "specific_enthalpy"): high.heat}
    # The last part and its condenser are the business of condensing_reference.py.
    for i, (place, part) in enumerate(zip(("STEAM/middle", "STEAM/low"), parts), 1):
        state = part.behind
        found |= {(place, q): v for q, v in (("pressure", state.pascal), ("temperature", state.kelvin), ("dryness", state.dry), ("specific_enthalpy", state.heat))}
        steam_kg = {"steam": part.through * 3600, "steam_around": part.around * 3600, "greatest_steam": part.full}
        found |= {(f"TURBINE/part.{i}", q): v for q, v in (steam_kg | {"power": part.watt, "ideal_power": part.ideal}).items()}
    return found, hotter, (levels[2].kelvin, max(unit_k[unit] for unit, main in main_of.items() if main == 2))


def work_out(day, atoms, oils, wash, records=RECORDS):
    """Every number of the hour, by the place and the name that the day gives it."""
    heat = Heat(atoms, oils, records)
    found = {}

    def stream(name, gas, joules=None, t=None, oil_kg=0.0):
        for k, mol in gas.items():
            found[name, f"amount.{k}"] = mol
        found[name, "mass_flow"] = (heat.kg(gas) + oil_kg) / 3600
        if joules is not None:
            found[name, "enthalpy"] = joules
        if t is not None:
            found[name, "temperature"] = t

    # The wash. The vapor of cracked oils goes around it, with all heat that the molecules do not hold.
    dry, oil, vapor = (day.some("GASPLANT.0", start) for start in ("amount.", "oil.", "oil_mass."))
    assert not {"CO2", "CO", "H2O"} & set(dry)
    came_k, pascal = day("GASPLANT.0", "temperature"), day("GASPLANT.0", "pressure")
    molecules = heat.gas(dry, came_k)
    around = day("GASPLANT.0", "enthalpy") - molecules
    stream("OILVAPOR.0", dry, molecules, came_k)
    stream("OILVAPOR.1", {}, around, came_k, sum(vapor.values()))
    mol, sulfide = sum(dry.values()), dry["H2S"]
    capacity = (heat.gas(dry, came_k + 0.01) - heat.gas(dry, came_k - 0.01)) / 0.02 / mol
    (t, y, load), (hot, pressure, share, held, reflux) = wash.circuit(mol, sulfide, came_k, capacity, pascal)
    for i in range(7):
        found |= {(f"GASABSORBER/stage.{i + 1}", q): v for q, v in (("temperature", t[i]), ("mole_fraction.H2S", y[i] / (1 + y[i])), ("loading.H2S", load[i]))}
    for i in range(11):
        place = f"GASREGENERATOR/stage.{11 - i}" if i else "GASREGENERATOR/reboiler"
        found |= {(place, q): v for q, v in (("temperature", hot[i]), ("pressure", pressure[i]), ("mole_fraction.H2S", share[i]), ("loading.H2S", held[i]))}
    left = y[0] * (mol - sulfide)
    clean = dry | {"H2S": left}
    clean_j = heat.gas(clean, t[0])
    acid = {"H2S": sulfide - left}
    lean = {"C5H13NO2": wash.per_kg * wash.kg, "H2O": (1 - wash.w) * wash.kg / STEAM * 1000}
    stream("GASABSORBER.0", clean, clean_j, t[0])
    stream("GASABSORBER.1", lean | {"H2S": lean["C5H13NO2"] * load[-1]}, t=t[-1])
    stream("GASREGENERATOR.0", lean | {"H2S": lean["C5H13NO2"] * held[0]}, t=LEAN_K)
    stream("GASREGENERATOR.1", acid, heat.gas(acid, wash.condenser), wash.condenser)
    boiled = wash.heat * wash.kg
    net = heat.gas(acid, wash.condenser) + clean_j - molecules
    found |= {("GASREGENERATOR", "heat"): net, ("GASREGENERATOR/reboiler", "heat"): boiled, ("GASREGENERATOR/coolers", "heat"): net - boiled}
    found |= {("GASREGENERATOR", "reflux"): reflux, ("GASABSORBER", "loading.H2S"): load[-1]}

    # The gas that every burner gets.
    mixed, joules = dict(clean), clean_j + around
    for name in ("STABILIZER.2", "PSA.1"):
        joules += day(name, "enthalpy")
        for k, more in day.some(name, "amount.").items():
            mixed[k] = mixed.get(k, 0.0) + more
    taken = lambda t: sum(kg * (law(t, heat.gravity[name], True) - law(came_k, heat.gravity[name], True)) for name, kg in vapor.items())
    mixed_k = brentq(lambda t: heat.gas(mixed, t) + taken(t) + around - joules, 280, 420, xtol=1e-10)
    stream("FUELGAS.0", mixed, joules, mixed_k, sum(vapor.values()))
    whole, held_atoms, at_start = gross(heat, mixed, oil, vapor)
    kg = 3600 * found["FUELGAS.0", "mass_flow"]
    warmth = joules - at_start

    # The heaters, and the boilers with what is left.
    of_sulfur, more_smoke, more_air, asks, gives, heaters_of_beds = sulfur_plant(day, heat, (acid, heat.gas(acid, wash.condenser)))
    found |= of_sulfur
    passed, treated = exchanger(day, heat)
    found |= {("HYDROTREATER/exchanger", q): v for q, v in passed.items()}
    wanted = [day(place, "heat") for _, place in FIRES[:6]] + [treated, coker(day, heat), cracker(day), None]
    wanted += [day(place, "heat") for _, place in FIRES[BOILERS + 1 : SULFUR]] + [asks]
    each = [fire(heat, held_atoms, whole, oxygen, stack_k) for oxygen, stack_k in STACKS]
    reaches = [1 - loss - WALLS for _, _, loss in each]
    heaters = [i for i in range(len(FIRES)) if i != BOILERS]
    boilers = lambda hotter: (whole - math.fsum((wanted[i] + (hotter if i == 0 else 0.0)) / reaches[i] for i in heaters)) * reaches[BOILERS]
    of_steam, hotter, warmed_k = steam(day, heat, boilers, (boiled, hot[0]), gives, heaters_of_beds)
    found |= of_steam
    wanted[0] += hotter  # the crude's heater warms steam as well
    asked = 0.0
    for i in [*heaters, BOILERS]:
        (unit, place), (_, stack_k), (smoke, air, loss) = FIRES[i], STACKS[i], each[i]
        burns = whole - asked if i == BOILERS else wanted[i] / reaches[i]
        asked += burns
        given, part = burns * (1 - loss - WALLS), burns / whole
        found |= {(place, q): v for q, v in {
            "heat": given - (hotter if i == 0 else 0.0), "gross_heat": burns, "stack_loss": burns * loss, "wall_loss": burns * WALLS, "stack_temperature": stack_k, "fuel_share": part,
            "fuel": part * kg, "fuel_warmth": part * warmth, "air": burns * sum(air.values()),
        }.items()}
        smoke, air = ({k: burns * v for k, v in of.items()} for of in (smoke, air))
        found |= {(place, f"flue_gas.{k}"): v for k, v in smoke.items()}
        if i == SULFUR:
            given = gives + of_sulfur["SULFUR", "heat_into_cooling_water"] - math.fsum(joules for joules, _ in heaters_of_beds.values())
            smoke = {k: v + more_smoke[k] for k, v in smoke.items()}
            air = {k: v + more_air * share for (k, v), share in zip(air.items(), (AIR_O2, 1 - AIR_O2))}
        found[unit, "heat"] = -given - burns * WALLS - part * warmth
        stream(f"{unit}.0", smoke, heat.gas(smoke, stack_k), stack_k)
        stream(f"feed.{unit}-air", air, heat.gas(air, AIR_K), AIR_K)
        stream(f"BURNERS.{i}", {k: part * v for k, v in mixed.items()}, part * joules, mixed_k, part * sum(vapor.values()))
    assert asked <= whole * (1 + 1e-12) and wanted[8] > 0
    burns = found["TOWER/heater", "gross_heat"]
    above = lambda t: burns * fire(heat, held_atoms, whole, STACKS[0][0], t)[2]
    return found | crude_heater(day, above, hotter, *warmed_k)


# ---------------------------------------------------------------------------------------------------------------------------
# The day and the table
# ---------------------------------------------------------------------------------------------------------------------------
def read(path, last=math.inf):
    """The components, the oils, and the hours of a state file as far as wanted."""
    atoms, oils, hours, now = {}, {}, [], None
    with gzip.open(path, "rt", encoding="utf-8") if path.suffix == ".gz" else open(path, encoding="utf-8") as text:
        for line in text:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# component":
                atoms[cells[1]] = {a.split(":")[0]: int(a.split(":")[1]) for a in cells[2].split()}
            elif cells[0] == "# oil":
                oils[cells[1]] = tuple(float(c) if c else None for c in cells[2:5])
            elif cells[0].isdigit():
                if cells[0] != now:
                    if len(hours) >= last:
                        break
                    now = cells[0]
                    hours.append({})
                if cells[3]:
                    hours[-1][cells[1], cells[2]] = float(cells[3])
    return atoms, oils, hours


def apart(name, mine, theirs):
    """How far two numbers are apart, as a share of what is allowed. Temperatures count in K, all else relative to the file's number."""
    quantity = name[1]
    if "temperature" in quantity or quantity == "closest_approach":
        return "K", abs(mine - theirs)
    # The file has moles to the micromole. What is there in traces only is as good as that.
    if quantity.startswith("amount.") and abs(mine - theirs) <= 2e-6:
        return "share", 0.0
    return "share", abs(mine - theirs) / abs(theirs) if theirs else math.inf if mine else 0.0


def around(rows):
    """The same numbers with the steam that goes around a part of the turbine as a share of all that comes to it: it is what two great flows leave."""
    comes = {place: rows[place, "steam"] + n for (place, quantity), n in rows.items() if quantity == "steam_around"}
    return {(place, q): 1 + n / comes[place] if q == "steam_around" else n for (place, q), n in rows.items()}


def compare(found, rows):
    """The largest difference of each kind and where it is, and what the file does not have."""
    found, rows = around(found), around(rows)
    most, missing, count = {"K": (0.0, None), "share": (0.0, None)}, [], 0
    for name, mine in found.items():
        if name not in rows:
            missing.append(name)
            continue
        kind, gap = apart(name, mine, rows[name])
        count += 1
        most[kind] = max(most[kind], (sized(gap), name), key=lambda one: one[0])
    return most, missing, count


def whole_day(path):
    atoms, oils, hours = read(path)
    wash, bad = Wash(), 0
    worst, total = {"K": (0.0, None), "share": (0.0, None)}, 0
    for i, rows in enumerate(hours):
        found = work_out(Hour(rows), atoms, oils, wash)
        most, missing, count = compare(found, rows)
        assert not missing, missing[:5]
        total += count
        for kind, one in most.items():
            worst[kind] = max(worst[kind], (*one, i), key=lambda k: k[0])
        mine_all, theirs_all = around(found), around(rows)
        beyond = [name for name, mine in mine_all.items() if (lambda kind, gap: not gap <= (CLOSE_K if kind == "K" else CLOSE))(*apart(name, mine, theirs_all[name]))]
        bad += len(beyond)
        for name in beyond[:12]:
            print(f"hour {i}: {' '.join(name)}: here {found[name]:.9g}, FORL {rows[name]:.9g}")
        if i == 0:
            other, first = work_out(Hour(rows), atoms, oils, wash, ALL_NASA), found
            other, first = around(other), around(first)
            moved = {name: apart(name, v, first[name]) for name, v in other.items()}
            for kind, unit in (("share", ""), ("K", " K")):
                name = max((n for n in moved if moved[n][0] == kind), key=lambda n: moved[n][1])
                print(f"with NASA's records in place of GRI-Mech's the first hour moves by at most {moved[name][1]:.1e}{unit}, at {' '.join(name)}")
    print(f"{len(hours)} hours, {total} numbers: at most {worst['share'][0]:.1e} of a number (allowed {CLOSE:.0e}), at {' '.join(worst['share'][1])} in hour {worst['share'][2]}")
    print(f"and at most {worst['K'][0]:.1e} K (allowed {CLOSE_K}), at {' '.join(worst['K'][1])} in hour {worst['K'][2]}")
    print(f"second calculation: {'holds' if not bad else f'fails in {bad} numbers'}")
    return int(bad > 0 or not hours)


def write(path):
    atoms, oils, hours = read(path, 1)
    day = Hour(hours[0])
    found = work_out(day, atoms, oils, Wash())
    lines = ["role\tplace\tquantity\tvalue"]
    lines += [f"component\t{name}\t{' '.join(f'{e}:{n}' for e, n in held.items())}\t" for name, held in atoms.items()]
    lines += [f"oil\t{name}\t{' '.join('-' if v is None else repr(v) for v in held)}\t" for name, held in oils.items()]
    lines += [f"came\t{place}\t{quantity}\t{value!r}" for (place, quantity), value in day.asked.items()]
    lines += [f"found\t{place}\t{quantity}\t{float(value):.10g}" for (place, quantity), value in found.items()]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(day.asked)} numbers came in and {len(found)} came out")
    return 0


def check(path):
    atoms, oils, came, kept = {}, {}, {}, {}
    for row in table(path.absolute()):
        role, place, quantity = row["role"], row["place"], row["quantity"]
        if role == "component":
            atoms[place] = {a.split(":")[0]: int(a.split(":")[1]) for a in quantity.split()}
        elif role == "oil":
            oils[place] = tuple(None if v == "-" else float(v) for v in quantity.split())
        else:
            (came if role == "came" else kept)[place, quantity] = float(row["value"])
    found = work_out(Hour(came), atoms, oils, Wash())
    most, missing, count = compare(found, kept)
    print(f"{count} numbers, at most {most['share'][0]:.1e} of a number and {most['K'][0]:.1e} K from the table's")
    for name in missing:
        print(f"the table lacks {' '.join(name)}")
    return int(bool(missing) or count != len(kept) or most["share"][0] > 1e-7 or most["K"][0] > 1e-5)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--day", type=Path, metavar="DAY")
    choice.add_argument("--write", type=Path, metavar="DAY")
    choice.add_argument("--check", action="store_true")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if asked.day:
        return whole_day(asked.day)
    return write(asked.write) if asked.write else check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
