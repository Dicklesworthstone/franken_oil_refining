#!/usr/bin/env python3
"""Foretell the flue gas of a refinery's heaters from their fuel and its analysis (RC-33.30), without FORL.

    python3 scripts/plant/detroit_heaters_reference.py [--check | --forecast | --score]

An outside laboratory measured flow, water and carbon dioxide in two stacks of a refinery in Detroit in June 2022. Known are the analysis of
the fuel gas, the plant's fuel meters, the oxygen in the dry flue gas and the weather at the airport. The rule was written on the bead before
a number was read, and the forecast was posted there before the answers were. Only the charge heater is judged: the interheater was tested six
days later and prints no fuel flow, so its fuel follows from its heat.

`--forecast` prints the forecast alone, `--score` holds it against the laboratory, `--check` compares with
tests/fixtures/plant/detroit_heaters_reference.tsv, and without any of them that table is written.
"""
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_heater_reference as heater
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "detroit_heaters_reference.tsv"
JUDGED = ["dry_flow", "water", "carbon_dioxide"]  # scf/h at 68 °F, % of the wet gas, % of the dry gas
RUNS = (1, 2, 3)
AIR_IN_METHOD = 20.9  # percent of oxygen in dry air, as method 19 has it
# Atoms of carbon, hydrogen, oxygen and nitrogen, and NASA's heat of formation in J/mol, for what the crude heater's laboratory did not list.
MORE = {
    "carbon_dioxide": (1, 0, 2, 0, heater.CARBON_DIOXIDE), "oxygen": (0, 0, 2, 0, 0.0), "nitrogen": (0, 0, 0, 2, 0.0), "butene_1": (4, 8, 0, 0, -540.0),
    "trans_butene": (4, 8, 0, 0, -11000.0), "cis_butene": (4, 8, 0, 0, -7400.0), "isobutylene": (4, 8, 0, 0, -17100.0),
}

with open(PLANT / "figures.tsv", encoding="utf-8", newline="") as f:
    FIGURES = {
        (r["case"], r["quantity"]): float(r["printed"].replace(",", "")) for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
        if r["case"].startswith(("stack/detroit", "air/vapor")) or (r["case"] == "fuel/method-19")
    }
SHEET = {q: v for (case, q), v in FIGURES.items() if case == "stack/detroit-fuel"}
factor = lambda what: FIGURES["fuel/method-19", what]


class Gas:
    """A mole of a fuel gas: its atoms, and its gross heat in J by NASA's heats of formation."""

    def __init__(self, percent, heaviest=None):
        molecules = {k: (c, h, k == "carbon_monoxide", 0, heat) for k, (c, h, heat) in heater.MOLECULES.items()} | MORE
        if heaviest:
            molecules["hexanes_and_heavier"] = heaviest
        table = np.array([molecules[k] for k in percent], float)
        share = np.array(list(percent.values())) / sum(percent.values())
        c, h, o, n, formation = share @ table
        self.atoms = {"C": c, "H": h, "S": 0.0, "O": o, "N": n}
        self.gross = formation - c * heater.CARBON_DIOXIDE - h / 2 * heater.WATER


SAMPLE = {k[4:]: v for k, v in SHEET.items() if k.startswith("gas_")}
FUEL, HEPTANE, METHANE = Gas(SAMPLE), Gas(SAMPLE, (7, 16, 0, 0, -187780.0)), Gas({"methane": 100.0})


class Run:
    def __init__(self, stack, run):
        g = {q: v for (case, q), v in FIGURES.items() if case == f"stack/detroit-{stack}-{run}"}
        mean = lambda what: sum(g[f"{what}_{k}"] for k in RUNS) / 3
        self.name, self.printed = f"{stack}-{run}", {q: g[q] for q in JUDGED}
        self.oxygen = g["oxygen"] / 100
        dew, pressure = g["dew_point"] / 10, g["air_pressure"] / 10
        law = {k: FIGURES["air/vapor-pressure", k] for k in ("factor", "slope", "offset")}
        vapor = law["factor"] * 10 ** (law["slope"] * dew / (law["offset"] + dew))  # hPa
        self.damp = vapor / (pressure - vapor)  # moles of water with a mole of dry air
        self.metered = stack == "charge"
        by_heat = lambda net: net * 1e6 / SHEET["net_heat"]  # scf/h at 60 °F
        if self.metered:
            self.net, self.plant_oxygen = mean("heat_input"), mean("plant_oxygen") / 100
            self.scf = mean("fuel") * 1e3 / 24
            self.scf_by_heat = by_heat(self.net)
        else:
            self.net, self.scf = g["firing_rate"], by_heat(g["firing_rate"])
        self.gross = self.scf * SHEET["gross_heat"] / 1e6  # 1e6 Btu/h

    def law(self, gas=FUEL, scf=None, oxygen=None, damp=None):
        """Complete combustion in as much air as leaves this oxygen."""
        flue = heater.Flue(gas.atoms, self.oxygen if oxygen is None else oxygen)
        moles = (self.scf if scf is None else scf) * heater.per_foot3(60)
        water = flue.moles["H2O"] + flue.air / heater.AIR_O2 * (self.damp if damp is None else damp)
        return dict(zip(JUDGED, (moles * flue.dry / heater.per_foot3(68), 100 * water / (flue.dry + water), 100 * flue.co2)))

    def methane(self):
        """Methane that brings the same gross heat."""
        return self.law(METHANE, self.scf * FUEL.gross / METHANE.gross)

    def factors(self, heat):
        """EPA's method 19: dry gas, wet gas and carbon dioxide of natural gas for its gross heat, and the air's water with them."""
        dry = factor("gas_dry_flue_gas") * heat * AIR_IN_METHOD / (AIR_IN_METHOD - 100 * self.oxygen)
        dioxide = factor("gas_carbon_dioxide") * heat / dry
        air = dry * (1 - self.oxygen - dioxide) / (1 - heater.AIR_O2)  # all nitrogen in the gas came with the air
        water = (factor("gas_wet_flue_gas") - factor("gas_dry_flue_gas")) * heat + air * self.damp
        return dict(zip(JUDGED, (dry, 100 * water / (dry + water), 100 * dioxide)))

    def water_by_dry_gas(self):
        """The water that the laboratory's own oxygen and carbon dioxide ask for, if carbon and hydrogen burned: no analysis of the fuel enters."""
        dioxide = self.printed["carbon_dioxide"] / 100
        air = (1 - self.oxygen - dioxide) / (1 - heater.AIR_O2)
        water = 2 * (air * heater.AIR_O2 - self.oxygen - dioxide) + air * self.damp
        return 100 * water / (1 + water)

    def cases(self):
        out = {"law": self.law(), "factors": self.factors(self.gross), "factors_net": self.factors(self.net), "methane": self.methane()}
        if self.metered:
            out |= {"dry_air": self.law(damp=0.0), "heat_input": self.law(scf=self.scf_by_heat), "heptane": self.law(HEPTANE), "plant_oxygen": self.law(oxygen=self.plant_oxygen)}
        return out


ALL = [Run(stack, run) for stack in ("charge", "inter") for run in RUNS]


def copies(run, first=ALL[0]):
    """What the first run's answers say about a later run: as they are, and for its fuel and oxygen. Looked at after the answers were known."""
    left = (heater.AIR_O2 - run.oxygen) / (heater.AIR_O2 - first.oxygen)
    flow, water, dioxide = (first.printed[q] for q in JUDGED)
    return {"copy": first.printed, "copy_scaled": dict(zip(JUDGED, (flow * run.scf / first.scf / left, water * left, dioxide * left)))}


def rows():
    out = [(case, f"{run.name}:{q}", v) for run in ALL for case, found in run.cases().items() for q, v in found.items()]
    flue = heater.Flue(FUEL.atoms, 0.0)
    out += [("fuel", "gross_heat", FUEL.gross * heater.per_foot3(60) / heater.BTU), ("fuel", "molar_mass", sum(FUEL.atoms[k] * heater.ATOM[k] for k in "CHON"))]
    out.append(("fuel", "dry_flue_gas", flue.dry / heater.per_foot3(68) / (FUEL.gross / heater.BTU) * 1e6))
    # How much oxygen a mole of carbon dioxide took from the air: a measure of the fuel alone, whatever the flow and the spare air.
    out.append(("taken", "law", 100 * heater.AIR_O2 / (100 * flue.co2)))
    out += [("taken", run.name, (100 * heater.AIR_O2 - 100 * run.oxygen) / run.printed["carbon_dioxide"]) for run in ALL]
    out += [("water_by_dry_gas", run.name, run.water_by_dry_gas()) for run in ALL]
    out += [("damp", run.name, 100 * run.damp) for run in ALL]
    out += [(case, f"{run.name}:{q}", v) for run in ALL[1:3] for case, found in copies(run).items() for q, v in found.items()]
    return out


def score():
    rms = lambda v: 100 * float(np.sqrt(np.mean(np.square(v))))
    for stack in ("charge", "inter"):
        runs = [r for r in ALL if r.name.startswith(stack)]
        miss = {case: np.array([[r.cases()[case][q] / r.printed[q] - 1 for q in JUDGED] for r in runs]) for case in runs[0].cases()}
        print(f"{stack:24}{'printed':>11}" + "".join(f"{case:>13}" for case in miss))
        for i, r in enumerate(runs):
            for j, q in enumerate(JUDGED):
                print(f"{r.name + ' ' + q:24}{r.printed[q]:11.6g}" + "".join(f"{100 * m[i, j]:+12.1f}%" for m in miss.values()))
        print(f"{'rms':35}" + "".join(f"{rms(m):12.2f}%" for m in miss.values()))
        for j, q in enumerate(JUDGED):
            print(f"{'rms ' + q:35}" + "".join(f"{rms(m[:, j]):12.2f}%" for m in miss.values()))
        if stack == "charge":
            law, rival = rms(miss["law"]), min(rms(miss[c]) for c in ("factors", "factors_net", "methane"))
            print(f"verdict: {law:.2f} percent of at most 10, the better rival {rival:.2f}; level {3 if law <= 10 and law < rival else 2 if law <= 10 else 1}")
            two = {"law": miss["law"][1:]} | {c: np.array([[copies(r)[c][q] / r.printed[q] - 1 for q in JUDGED] for r in runs[1:]]) for c in ("copy", "copy_scaled")}
            print("runs 2 and 3 alone: " + ", ".join(f"{case} {rms(m):.2f}%" for case, m in two.items()))


def main():
    if "--forecast" in sys.argv[1:]:
        for case, q, v in rows():
            print(f"{case:14} {q:26} {v:14.6g}")
        return 0
    if "--score" in sys.argv[1:]:
        score()
        return 0
    found = rows()
    if "--check" in sys.argv[1:]:
        kept = [tuple(line.split("\t")) for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:2] for k in kept] == [f[:2] for f in found], "other rows than in the file"
        worst = greatest(abs(float(k[2]) / f[2] - 1) for k, f in zip(kept, found))
        print(f"{len(found)} numbers, largest difference {worst:.1e}")
        return int(worst > 1e-8)
    PATH.write_text("case\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{v:.12g}\n" for a, b, v in found), encoding="utf-8")
    print(f"wrote {len(found)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
