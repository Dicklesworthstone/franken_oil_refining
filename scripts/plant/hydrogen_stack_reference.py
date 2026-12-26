#!/usr/bin/env python3
"""Foretell what goes up the stack of a hydrogen plant from its hydrogen alone (RC-33.31), without FORL.

    python3 scripts/plant/hydrogen_stack_reference.py [--check | --forecast | --score]

An outside laboratory tested the stack of the hydrogen plant at a refinery in Detroit ten times in ten years. Its reports print the hydrogen
that was made and the oxygen in the dry gas. Everything else comes from other plants: the feed and the operating point from a design study by
NETL, the distance from equilibrium and the furnace's share from Petrokemija, the purifier's recovery from IEAGHG, the fuel gas from Detroit
itself (RC-33.30). The rule was written on the bead before the first calculation, and the forecast was posted there before the answers were read.

`--forecast` prints the forecast alone, `--score` holds it against the laboratory, `--check` compares with
tests/fixtures/plant/hydrogen_stack_reference.tsv, and without any of them that table is written.
"""
import csv
import math
import re
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_heater_reference as heater
import detroit_heaters_reference as detroit
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "hydrogen_stack_reference.tsv"
JUDGED = ["dry_flow", "water", "carbon_dioxide"]  # scf/min at 68 °F, % of the wet gas, % of the dry gas
ZERO, R = heater.ZERO, heater.R
STANDARD = 298.15
SHORT = 20.0  # K short of equilibrium, as measured at Petrokemija's plant


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {
    (r["case"], r["quantity"]): float(re.match(r"-?[\d.]+", r["printed"].replace(",", ""))[0]) for r in table("figures.tsv")
    if r["case"].startswith(("stack/hydrogen", "stack/acid", "hydrogen-plant/netl", "hydrogen-purifier/ieaghg", "smr/petrokemija", "air/vapor"))
}
netl = lambda q: FIGURES["hydrogen-plant/netl", q]
kutina = lambda q: FIGURES["smr/petrokemija", q]
TESTS = sorted({case for case, _ in FIGURES if case.startswith("stack/hydrogen-")})
AGAIN = sorted({case for case, _ in FIGURES if case.startswith("stack/acid-")})  # sulfuric acid tests one to three days later, in eight of the ten reports

# Nine-term records of NASA's CEA (`nasa-cea` in sources.tsv): the six gases from their table, the heavier feeds from the same file, 300 to 1000 K.
RECORDS = {}
for r in table("reforming_records.tsv"):
    if r["property"] == "heat":
        RECORDS.setdefault(r["gas"], []).append((float(r["high_k"]), [float(x) for x in r["values"].split()]))
RECORDS |= {
    "C2H6": [(1000.0, (-1.862044161e05, 3.406191860e03, -1.951705092e01, 7.565835590e-02, -8.204173220e-05, 5.061135800e-08, -1.319281992e-11, -2.702932890e04, 1.298140496e02))],
    "C3H8": [(1000.0, (-2.433144337e05, 4.656270810e03, -2.939466091e01, 1.188952745e-01, -1.376308269e-04, 8.814823910e-08, -2.342987994e-11, -3.540335270e04, 1.841749277e02))],
    "C5H12": [(1000.0, (-2.768894625e05, 5.834283470e03, -3.617541480e01, 1.533339707e-01, -1.528395882e-04, 8.191092000e-08, -1.792327902e-11, -4.665375250e04, 2.265544053e02))],
}
ATOMS = {
    "CH4": (1, 4, 0, 0), "CO": (1, 0, 1, 0), "CO2": (1, 0, 2, 0), "H2": (0, 2, 0, 0), "H2O": (0, 2, 1, 0), "N2": (0, 0, 0, 2), "O2": (0, 0, 2, 0),
    "C2H6": (2, 6, 0, 0), "C3H8": (3, 8, 0, 0), "C4H10": (4, 10, 0, 0), "C5H12": (5, 12, 0, 0),
}


def terms(gas, t):
    rows = RECORDS[gas]
    return next((v for high, v in rows if t <= high), rows[-1][1])


def enthalpy(gas, t):
    a = terms(gas, t)
    return R * math.fsum(x * y for x, y in zip(a[:8], (-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, 1)))


def gibbs(gas, t):
    a = terms(gas, t)
    entropy = R * math.fsum(x * y for x, y in zip((*a[:7], a[8]), (-1 / (2 * t * t), -1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, 1)))
    return enthalpy(gas, t) - t * entropy


def constant(reaction, t):
    """Equilibrium constant, pressures in bar."""
    return math.exp(-sum(n * gibbs(gas, t) for gas, n in reaction.items()) / R / t)


REFORMING, SHIFT = {"CH4": -1, "H2O": -1, "CO": 1, "H2": 3}, {"CO": -1, "H2O": -1, "CO2": 1, "H2": 1}
heat = lambda gas, t: sum(n * enthalpy(g, t) for g, n in gas.items())
add = lambda *gases: {g: sum(gas.get(g, 0.0) for gas in gases) for g in dict.fromkeys(g for gas in gases for g in gas)}
scaled = lambda gas, by: {g: n * by for g, n in gas.items()}


def atoms(gas):
    c, h, o, n = np.array([[k * n for k in ATOMS[g]] for g, n in gas.items()]).sum(axis=0)
    return {"C": c, "H": h, "O": o, "N": n, "S": 0.0}


FORMATION = {"H2O": heater.enthalpy("H2O", STANDARD), "CO2": heater.CARBON_DIOXIDE, "N2": 0.0, "O2": 0.0, "H2": 0.0, "CO": -110535.196, "CH4": -74600.0, "C2H6": -83851.544,
             "C3H8": -104680.0, "C4H10": -125790.0, "C5H12": -146760.0}


def net(gas):
    """Net heat of combustion at 25 °C, J."""
    own = atoms(gas)
    return sum(n * FORMATION[g] for g, n in gas.items()) - own["C"] * FORMATION["CO2"] - own["H"] / 2 * FORMATION["H2O"]


def gross(gas):
    return net(gas) + atoms(gas)["H"] / 2 * (FORMATION["H2O"] - heater.WATER)


NATURAL_GAS = {"CH4": netl("feed_methane"), "C2H6": netl("feed_ethane"), "C3H8": netl("feed_propane") + netl("feed_butane") * 4 / 3, "CO2": netl("feed_carbon_dioxide"), "N2": netl("feed_nitrogen")}
STEAM = netl("steam_flow") / netl("feed_flow")
CARBON = sum(n * ATOMS[g][0] for g, n in NATURAL_GAS.items() if g not in ("CO2", "N2"))
OUTLET_K, PRESSURE = netl("reformed_temperature") + ZERO, netl("reformed_pressure") * 10
SHIFTED = 1 - netl("shifted_flow") * netl("shifted_carbon_monoxide") / (netl("reformed_flow") * netl("reformed_carbon_monoxide"))
DAMP = netl("shifted_water") / (1 - netl("shifted_water"))
refinery_gas = detroit.FUEL
REFINERY_NET = refinery_gas.gross - refinery_gas.atoms["H"] / 2 * (FORMATION["H2O"] - heater.WATER)


def reformed(feed, short=SHORT, frozen=None):
    """What the tubes make of a wet feed: both reactions at rest at a temperature a little below that of the gas. NETL lets no shift happen in the tubes: then the carbon dioxide stays at what came in."""
    t, own = OUTLET_K - short, atoms(feed)
    first, second = constant(REFORMING, t), constant(SHIFT, t)
    spare = own["H"] / 2 - own["O"] + own["C"]  # free hydrogen if all carbon became monoxide

    def gas(methane, dioxide):
        monoxide = own["C"] - methane - dioxide
        water = own["O"] - monoxide - 2 * dioxide
        return {"CH4": methane, "CO": monoxide, "CO2": dioxide, "H2": own["H"] / 2 - 2 * methane - water, "H2O": water, "N2": own["N"] / 2}

    def settled(methane):
        if frozen is not None:
            return gas(methane, frozen)
        carbon = own["C"] - methane

        def off(dioxide):
            g = gas(methane, dioxide)
            return g["CO2"] * g["H2"] - second * g["CO"] * g["H2O"]

        return gas(methane, brentq(off, max(0.0, 3 * methane - spare), min(carbon, own["O"] - carbon), xtol=1e-15, rtol=1e-14))

    def miss(methane):
        g = settled(methane)
        whole = sum(g.values())
        return math.log(g["CO"] * g["H2"] ** 3 / (methane * g["H2O"]) * (PRESSURE / whole) ** 2 / first)

    most = min(own["C"], (spare + own["C"]) / 4) if frozen is None else min(own["C"] - frozen, (spare + frozen) / 3)  # no atom may be missing
    return settled(brentq(miss, 1e-6 * most, most * (1 - 1e-6), xtol=1e-15, rtol=1e-14))


def furnace_share():
    """The share of its fuel's net heat that the tubes of Petrokemija's plant took up, from the plant's feed, temperatures, gas analysis and fuel meter."""
    flow, percent = kutina("feed_flow"), lambda q: kutina(q) / 100
    inert = percent("feed_nitrogen") + percent("feed_argon_helium")
    methane = 1 - percent("feed_hydrogen") - percent("feed_carbon_dioxide") - inert
    fed = {"CH4": methane, "CO": 0.0, "CO2": percent("feed_carbon_dioxide"), "H2": percent("feed_hydrogen"), "H2O": methane * kutina("steam_to_carbon"), "N2": inert}
    # Hydrogen is the one that does not fit the atoms, so the three carbon gases say how far the reactions went.
    printed = [percent(f"outlet_{gas}") for gas in ("methane", "carbon_monoxide", "carbon_dioxide")]
    left, monoxide, dioxide = (share * (fed["CH4"] + fed["CO2"]) / sum(printed) for share in printed)
    gone, turned = fed["CH4"] - left, dioxide - fed["CO2"]
    out = {"CH4": left, "CO": monoxide, "CO2": dioxide, "H2": fed["H2"] + 3 * gone + turned, "H2O": fed["H2O"] - gone - turned, "N2": inert}
    duty = heat(out, kutina("outlet_temperature") + ZERO) - heat(fed, kutina("inlet_temperature"))
    inert = percent("fuel_nitrogen") + percent("fuel_argon_helium")
    fuel = {"C2H6": percent("fuel_ethane"), "H2": percent("fuel_hydrogen"), "CO2": percent("fuel_carbon_dioxide"), "N2": inert}
    fuel["CH4"] = 1 - sum(fuel.values())
    return duty * flow / (net(fuel) * kutina("fuel_flow")), duty * flow / 3.6e6


FURNACE, KUTINA_MW = furnace_share()
RECOVERY = FIGURES["hydrogen-purifier/ieaghg", "recovery"] / 100


class Chain:
    """A mole of dry feed on its way from the desulfurizer to the burners."""

    def __init__(self, gas=None, steam=STEAM, recovery=RECOVERY, share=FURNACE, short=SHORT, frozen=None, rest="refinery", rest_moles=None):
        self.feed = NATURAL_GAS if gas is None else gas
        steam = {"H2O": steam}
        self.reformed = reformed(add(self.feed, steam), short, frozen)
        self.duty = heat(self.reformed, OUTLET_K) - heat(self.feed, netl("feed_temperature") + ZERO) - heat(steam, netl("steam_temperature") + ZERO)
        turned = SHIFTED * self.reformed["CO"]
        self.shifted = add(self.reformed, {"CO": -turned, "H2O": -turned, "CO2": turned, "H2": turned})
        self.shifted["H2O"] = DAMP * (sum(self.shifted.values()) - self.shifted["H2O"])  # the rest of the water is drained
        self.product = recovery * self.shifted["H2"]
        self.off_gas = add(self.shifted, {"H2": -self.product})
        self.fired = self.duty / share
        wanted = self.fired - net(self.off_gas)
        if rest == "refinery":
            self.rest = wanted / REFINERY_NET
            self.fuel = {k: v + self.rest * refinery_gas.atoms[k] for k, v in atoms(self.off_gas).items()}
            self.gross = gross(self.off_gas) + self.rest * refinery_gas.gross
        else:
            self.rest = wanted / net(NATURAL_GAS) if rest_moles is None else rest_moles
            burned = add(self.off_gas, scaled(NATURAL_GAS, self.rest))
            self.fuel, self.gross, self.fired = atoms(burned), gross(burned), net(burned)

    def stack(self, oxygen, damp):
        """Moles of dry gas, water and carbon dioxide."""
        flue = heater.Flue(self.fuel, oxygen)
        return flue.dry, flue.moles["H2O"] + flue.air / heater.AIR_O2 * damp, flue.moles["CO2"]


netl_heat = lambda name: scaled({s: netl(f"{name}_{q}") for s, q in {"CH4": "methane", "C2H6": "ethane", "C3H8": "propane", "C4H10": "butane", "CO": "carbon_monoxide", "CO2": "carbon_dioxide",
                                 "H2": "hydrogen", "H2O": "water", "N2": "nitrogen"}.items() if ("hydrogen-plant/netl", f"{name}_{q}") in FIGURES}, netl(f"{name}_flow") / netl("feed_flow"))
NETL_BURNED, NETL_REFORMED = netl_heat("burned"), netl_heat("reformed")
NETL_PRODUCT = netl("product_flow") * netl("product_hydrogen") / netl("feed_flow")
NETL_RECOVERY = NETL_PRODUCT / netl_heat("shifted")["H2"]
NETL_REST = (netl("burned_flow") - netl("off_gas_flow")) / netl("feed_flow")
NETL_DUTY = heat(NETL_REFORMED, OUTLET_K) - heat(NATURAL_GAS, netl("feed_temperature") + ZERO) - heat({"H2O": STEAM}, netl("steam_temperature") + ZERO)
NETL_SHARE = NETL_DUTY / net(NETL_BURNED)
NETL_DAMP = netl("air_water") / (1 - netl("air_water"))

LAW = Chain()
NETL_DIOXIDE = netl("prereformed_flow") * netl("prereformed_carbon_dioxide") / netl("feed_flow")  # made in the vessel before the tubes
AS_NETL = Chain(recovery=NETL_RECOVERY, short=0.0, frozen=NETL_DIOXIDE, rest="natural", rest_moles=NETL_REST)
VARIANTS = {
    "equilibrium": Chain(short=0.0), "recovery_85": Chain(recovery=0.85), "recovery_87": Chain(recovery=0.87), "recovery_91.5": Chain(recovery=0.915), "netl_share": Chain(share=NETL_SHARE),
    "natural_gas": Chain(rest="natural"), "pentane": Chain(gas={"C5H12": 1.0}, steam=STEAM / CARBON * 5),
}


class Test:
    def __init__(self, case):
        self.day, self.oxygen = case.removeprefix("stack/hydrogen-").removeprefix("stack/"), FIGURES[case, "oxygen"] / 100
        self.scf = FIGURES[case, "hydrogen"] * 1e6 / 1440  # a minute
        self.printed = {q: FIGURES[case, q] for q in (*JUDGED, "flue_gas_factor", "heat_input") if (case, q) in FIGURES}
        law = {k: FIGURES["air/vapor-pressure", k] for k in ("factor", "slope", "offset")}
        damp = []
        for r in table("detroit_weather.tsv"):
            if r["test"] == case:
                dew, pressure = float(r["dew_point"]) / 10, float(r["air_pressure"]) / 10
                vapor = law["factor"] * 10 ** (law["slope"] * dew / (law["offset"] + dew))
                damp.append(vapor / (pressure - vapor))
        self.damp = float(np.mean(damp))

    def of(self, stack, product, base=60):
        """The three judged numbers, from moles of dry gas, water and carbon dioxide that go with so much hydrogen."""
        dry, water, dioxide = stack
        by = self.scf * heater.per_foot3(base) / product
        return dict(zip(JUDGED, (dry * by / heater.per_foot3(68), 100 * water / (dry + water), 100 * dioxide / dry)))

    def chain(self, chain, damp=None, base=60):
        return self.of(chain.stack(self.oxygen, self.damp if damp is None else damp), chain.product, base)

    def netl(self):
        """NETL's simulated stack for this hydrogen, with as much air as leaves this oxygen, and this day's water in the air."""
        whole = netl("stack_flow") / netl("feed_flow")
        water, dioxide, oxygen = (whole * netl(f"stack_{q}") for q in ("water", "carbon_dioxide", "oxygen"))
        dry = whole - water
        inert = dry - dioxide - oxygen  # nitrogen and argon, all but the fuel's own came with the air
        own = atoms(NETL_BURNED)["N"] / 2
        air = (inert - own) / (1 - heater.AIR_O2)
        steam = water - air * NETL_DAMP
        bare = dry - oxygen / heater.AIR_O2
        spare = bare * self.oxygen / (heater.AIR_O2 - self.oxygen)
        return self.of((bare + spare, steam + (air - oxygen / heater.AIR_O2 + spare) * self.damp, dioxide), NETL_PRODUCT)

    def factors(self):
        """EPA's method 19 for natural gas with the gross heat that NETL's furnace fires for this hydrogen."""
        pounds = gross(NETL_BURNED) * self.scf * heater.per_foot3(60) / NETL_PRODUCT / heater.BTU / 1e6  # 1e6 Btu a minute
        factor = detroit.factor
        dry = factor("gas_dry_flue_gas") * pounds * detroit.AIR_IN_METHOD / (detroit.AIR_IN_METHOD - 100 * self.oxygen)
        dioxide = factor("gas_carbon_dioxide") * pounds
        air = (dry * (1 - self.oxygen) - dioxide) / (1 - heater.AIR_O2)
        water = (factor("gas_wet_flue_gas") - factor("gas_dry_flue_gas")) * pounds + air * self.damp
        return dict(zip(JUDGED, (dry, 100 * water / (dry + water), 100 * dioxide / dry)))

    def cases(self):
        out = {"law": self.chain(LAW), "netl": self.netl(), "factors": self.factors()}
        out |= {name: self.chain(chain) for name, chain in VARIANTS.items()}
        return out | {"dry_air": self.chain(LAW, damp=0.0), "foot3_70": self.chain(LAW, base=70)}


def bookkeeping():
    """The chain with all of NETL's assumptions against NETL's streams, for a mole of natural gas: every flow, and every share above 1%."""
    names = {"CH4": "methane", "CO": "carbon_monoxide", "CO2": "carbon_dioxide", "H2": "hydrogen", "H2O": "water", "N2": "nitrogen"}
    out = []
    for stream, gas in (("reformed", AS_NETL.reformed), ("off_gas", AS_NETL.off_gas)):
        whole = sum(gas.values())
        out.append((f"{stream}_flow", whole * netl("feed_flow"), netl(f"{stream}_flow")))
        out += [(f"{stream}_{names[g]}", n / whole, netl(f"{stream}_{names[g]}")) for g, n in gas.items() if netl(f"{stream}_{names[g]}") > 0.01]
    oxygen = netl("stack_oxygen") / (1 - netl("stack_water"))
    dry, water, dioxide = AS_NETL.stack(oxygen, NETL_DAMP)
    whole = dry + water
    inert = dry * (1 - oxygen) - dioxide
    out += [("stack_flow", whole * netl("feed_flow"), netl("stack_flow")), ("stack_carbon_dioxide", dioxide / whole, netl("stack_carbon_dioxide")), ("stack_water", water / whole, netl("stack_water")),
            ("stack_inert", inert / whole, netl("stack_nitrogen") + netl("stack_argon")), ("stack_oxygen", dry * oxygen / whole, netl("stack_oxygen"))]
    return out


ALL, SECOND = [Test(case) for case in TESTS], [Test(case) for case in AGAIN]


def copy(test, first=ALL[0]):
    """What the first test's answers say about a later one, for its hydrogen and its oxygen."""
    left = (heater.AIR_O2 - test.oxygen) / (heater.AIR_O2 - first.oxygen)
    flow, water, dioxide = (first.printed[q] for q in JUDGED)
    return dict(zip(JUDGED, (flow * test.scf / first.scf / left, water * left, dioxide * left)))


def repeated():
    """How far the second test of a report is from the first, once hydrogen and oxygen are made equal: the laboratory against itself."""
    pairs = [(b, next(a for a in ALL if b.day == f"acid-{a.day}")) for b in SECOND]
    return {b.day: {q: b.printed[q] / copy(b, a)[q] - 1 for q in JUDGED} for b, a in pairs}


def rows():
    out = [(case, f"{t.day}:{q}", v) for t in ALL for case, found in t.cases().items() for q, v in found.items()]
    out += [("bookkeeping", q, v) for q, v, _ in bookkeeping()]
    for name, chain in {"law": LAW, "as_netl": AS_NETL, **VARIANTS}.items():
        flue = heater.Flue(chain.fuel, 0.0)
        out += [(f"chain/{name}", q, v) for q, v in {
            "product": chain.product, "duty_kj": chain.duty / 1e3, "fired_net_kj": chain.fired / 1e3, "rest_share": 1 - net(chain.off_gas) / chain.fired, "stack_carbon": chain.fuel["C"] / chain.product,
            "dry_factor": flue.dry / heater.per_foot3(68) / (chain.gross / heater.BTU) * 1e6}.items()]
        whole = sum(chain.reformed.values())
        out += [(f"chain/{name}", f"reformed_{g}", n / whole) for g, n in chain.reformed.items()]
    out += [("gas_data", f"log_k_{name}", math.log(constant(reaction, OUTLET_K - SHORT))) for name, reaction in (("reforming", REFORMING), ("shift", SHIFT))]
    out += [("furnace", "share", FURNACE), ("furnace", "duty_mw", KUTINA_MW), ("furnace", "netl_share", NETL_SHARE), ("shift", "converted", SHIFTED), ("purifier", "netl_recovery", NETL_RECOVERY)]
    out += [("damp", t.day, 100 * t.damp) for t in ALL + SECOND]
    out += [("heat_input", f"{t.day}:{kind}", v * t.scf * 60 * heater.per_foot3(60) / LAW.product / heater.BTU / 1e6) for t in ALL + SECOND for kind, v in (("gross", LAW.gross), ("net", LAW.fired))]
    # From here on, looked at after the answers were known.
    out += [(case, f"{t.day}:{q}", v) for t in SECOND for case, found in t.cases().items() if case in ("law", "netl", "factors") for q, v in found.items()]
    out += [("copy", f"{t.day}:{q}", v) for t in ALL[1:] for q, v in copy(t).items()]
    out += [("repeated", f"{day}:{q}", 100 * v) for day, found in repeated().items() for q, v in found.items()]
    return out


def score():
    rms = lambda v: 100 * float(np.sqrt(np.mean(np.square(v))))
    cases = list(ALL[0].cases())
    miss = {case: np.array([[t.cases()[case][q] / t.printed[q] - 1 for q in JUDGED] for t in ALL]) for case in cases}
    print(f"{'':28}{'printed':>9}" + "".join(f"{case:>14}" for case in cases))
    for i, t in enumerate(ALL):
        for j, q in enumerate(JUDGED):
            print(f"{t.day + ' ' + q:28}{t.printed[q]:9.6g}" + "".join(f"{100 * m[i, j]:+13.1f}%" for m in miss.values()))
    print(f"{'rms':37}" + "".join(f"{rms(m):13.2f}%" for m in miss.values()))
    for j, q in enumerate(JUDGED):
        print(f"{'rms ' + q:37}" + "".join(f"{rms(m[:, j]):13.2f}%" for m in miss.values()))
    worst = greatest(abs(found / printed - 1) for _, found, printed in bookkeeping())
    law, rival = rms(miss["law"]), min(rms(miss[c]) for c in ("netl", "factors"))
    level = 1 if worst > 0.05 else 3 if law <= 10 and law < rival else 2
    print(f"verdict: {law:.2f} percent of at most 10, the better rival {rival:.2f}; NETL's streams within {100 * worst:.2f} percent of at most 5; level {level}")
    parts = lambda m: f"{rms(m):.2f}% (flow {rms(m[:, 0]):.2f}, water {rms(m[:, 1]):.2f}, carbon dioxide {rms(m[:, 2]):.2f})"
    print("the nine later tests: law " + parts(miss["law"][1:]) + "; copy of the first test " + parts(np.array([[copy(t)[q] / t.printed[q] - 1 for q in JUDGED] for t in ALL[1:]])))
    second = {case: np.array([[t.cases()[case][q] / t.printed[q] - 1 for q in JUDGED] for t in SECOND]) for case in ("law", "netl", "factors")}
    print("the eight acid tests: " + "; ".join(f"{case} {parts(m)}" for case, m in second.items()))
    itself = np.array([[found[q] for q in JUDGED] for found in repeated().values()])
    print("the laboratory's two tests of one report against each other: " + parts(itself))
    paired = np.array([[t.cases()["law"][q] / t.printed[q] - 1 for q in JUDGED] for t in ALL if f"acid-{t.day}" in repeated()])
    print("the law at the first of those two: " + parts(paired))
    dry = heater.Flue(LAW.fuel, 0.0).dry / heater.per_foot3(68) / (LAW.gross / heater.BTU) * 1e6
    for t in ALL + SECOND:
        fired = LAW.gross * t.scf * 60 * heater.per_foot3(60) / LAW.product / heater.BTU / 1e6
        if "heat_input" in t.printed:
            print(f"{t.day:16} heat input {t.printed['heat_input']:7.1f}, foretold {fired:7.1f} ({100 * (fired / t.printed['heat_input'] - 1):+.1f}%)")
        if "flue_gas_factor" in t.printed:
            print(f"{t.day:16} flue gas factor {t.printed['flue_gas_factor']:7.0f}, foretold {dry:7.0f} ({100 * (dry / t.printed['flue_gas_factor'] - 1):+.1f}%)")


def main():
    if "--forecast" in sys.argv[1:]:
        for q, found, printed in bookkeeping():
            print(f"{q:28} {found:12.6g} {printed:12.6g} {100 * (found / printed - 1):+7.2f}%")
        for case, q, v in rows():
            if case.startswith(("chain", "furnace", "shift", "purifier", "damp", "heat")):
                print(f"{case:22} {q:26} {v:12.6g}")
        for t in ALL:
            for case, found in t.cases().items():
                print(f"{t.day} {case:14}" + "".join(f"{v:12.6g}" for v in found.values()))
        return 0
    if "--score" in sys.argv[1:]:
        score()
        return 0
    found = rows()
    if "--check" in sys.argv[1:]:
        kept = [tuple(line.split("\t")) for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:2] for k in kept] == [f[:2] for f in found], "other rows than in the file"
        worst = greatest(0.0 if float(k[2]) == f[2] else abs(float(k[2]) / f[2] - 1) for k, f in zip(kept, found))
        print(f"{len(found)} numbers, largest difference {worst:.1e}")
        return int(worst > 1e-8)
    PATH.write_text("case\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{v:.12g}\n" for a, b, v in found), encoding="utf-8")
    print(f"wrote {len(found)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
