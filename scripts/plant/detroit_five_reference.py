#!/usr/bin/env python3
"""Foretell the flue gas of five heater tests whose fuel nobody analyzed (RC-33.33), without FORL.

    python3 scripts/plant/detroit_five_reference.py [--check | --forecast | --score]

Outside laboratories measured flow, water and carbon dioxide in the stacks of four heaters of a refinery in Detroit in August 2020, and of one
of them again in November 2022. The reports print the heat input and the oxygen of each run, and those of 2020 the fuel's volume too. Heat over
volume is the fuel's heating value, and that decides how much hydrogen stands in the fuel; everything else in it keeps the proportions of the gas
that was analyzed there in June 2022 (RC-33.30). The rule was written on the bead before a number was read, and the forecast was posted there
before the answers were.

`--forecast` prints the forecast alone, `--score` holds it against the laboratories, `--check` compares with
tests/fixtures/plant/detroit_five_reference.tsv, and without any of them that table is written.
"""
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import detroit_heaters_reference as detroit
from gaps import greatest  # noqa: E402

heater = detroit.heater
PLANT, JUDGED = detroit.PLANT, detroit.JUDGED  # dry flow in scf/min at 68 °F, % of the wet gas, % of the dry gas
PATH = PLANT / "detroit_five_reference.tsv"
TESTS = {"coker-2020": 4, "gas-oil-2020": 4, "charge-2020": 4, "inter-2020": 4, "coker-2022": 3}  # runs of each
VAPOR = heater.enthalpy("H2O", 298.15) - heater.enthalpy("liquid water", 298.15)  # J/mol


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {(r["case"], r["quantity"]): (float(r["printed"].replace(",", "")), r["unit"]) for r in table("figures.tsv") if r["case"].removeprefix("stack/") in TESTS}
per_foot3 = heater.per_foot3(60)  # moles of fuel
btu = lambda joules: joules * per_foot3 / heater.BTU  # Btu/scf from J/mol
gross = lambda gas: btu(gas.gross)
net = lambda gas: btu(gas.gross - gas.atoms["H"] / 2 * VAPOR)
REST = {k: v for k, v in detroit.SAMPLE.items() if k != "hydrogen"}


def enriched(share):
    """The gas of June 2022 with this share of hydrogen."""
    whole = sum(REST.values())
    return detroit.Gas({"hydrogen": 100 * share} | {k: 100 * (1 - share) * v / whole for k, v in REST.items()})


def share_for(heat, of=gross):
    """The share of hydrogen that gives a cubic foot this heat. The heat of a mixture is linear in it."""
    hydrogen, rest = of(enriched(1.0)), of(enriched(0.0))
    return (rest - heat) / (rest - hydrogen)


def factor_of(gas):
    """Dry flue gas without spare air for the gross heat, in scf at 68 °F for 1e6 Btu."""
    return heater.Flue(gas.atoms, 0.0).dry / heater.per_foot3(68) / (gas.gross / heater.BTU) * 1e6


def share_by_factor(factor):
    """The share of hydrogen that gives this flue gas factor, by halving: the factor falls as hydrogen rises."""
    low, high = 0.0, 1.0
    if not factor_of(enriched(high)) <= factor <= factor_of(enriched(low)):
        return None
    for _ in range(60):
        middle = (low + high) / 2
        low, high = (middle, high) if factor_of(enriched(middle)) > factor else (low, middle)
    return low


class Run:
    def __init__(self, test, run):
        case = f"stack/{test}"
        of = lambda q: FIGURES.get((case, f"{q}_{run}"), FIGURES.get((case, q), (None, None)))[0]
        self.test, self.name = test, f"{test}:{run}"
        self.oxygen, self.heat, self.printed_factor = of("oxygen") / 100, of("heat_input"), of("flue_gas_factor")
        self.own_rate = of("firing_rate")  # read from the page's picture after the forecast was posted, so the forecast has the first run's for all
        self.scf = None if of("fuel") is None else of("fuel") * 1e3 / 1440  # a minute
        self.by_volume = None if self.scf is None else self.heat * 1e6 / 60 / self.scf  # Btu/scf
        by_hour = FIGURES.get((case, f"dry_flow_{run}"), (0, ""))[1] == "scf/h"
        self.printed = {q: of(q) / (60 if by_hour and q == "dry_flow" else 1) for q in JUDGED if of(q) is not None}
        law = {k: detroit.FIGURES["air/vapor-pressure", k] for k in ("factor", "slope", "offset")}
        damp = []
        for r in table("detroit_weather.tsv"):
            if r["test"] == case:
                dew, pressure = float(r["dew_point"]) / 10, float(r["air_pressure"]) / 10
                vapor = law["factor"] * 10 ** (law["slope"] * dew / (law["offset"] + dew))  # hPa
                damp.append(vapor / (pressure - vapor))
        self.damp = float(np.mean(damp))  # moles of water with a mole of dry air

    def law(self, gas, scf, damp=None):
        flue = heater.Flue(gas.atoms, self.oxygen)
        water = flue.moles["H2O"] + flue.air / heater.AIR_O2 * (self.damp if damp is None else damp)
        return dict(zip(JUDGED, (scf * per_foot3 * flue.dry / heater.per_foot3(68), 100 * water / (flue.dry + water), 100 * flue.co2)))

    def by_heat(self, gas, of=gross, damp=None):
        return self.law(gas, self.heat * 1e6 / 60 / of(gas), damp)

    def fuel(self, of=gross):
        """The fuel by the rule, and its cubic feet a minute."""
        share = None if self.scf is None else share_for(self.by_volume, of)
        if share is None or not 0 <= share <= 1:
            return detroit.FUEL, self.heat * 1e6 / 60 / of(detroit.FUEL)
        return enriched(share), self.scf

    def rival(self):
        """EPA's method 19, which knows as much: the printed factor for the flow, and the shares of natural gas."""
        f, left = detroit.factor, detroit.AIR_IN_METHOD - 100 * self.oxygen
        dry = f("gas_dry_flue_gas") * detroit.AIR_IN_METHOD / left  # for 1e6 Btu of natural gas
        dioxide = f("gas_carbon_dioxide") / dry
        water = f("gas_wet_flue_gas") - f("gas_dry_flue_gas") + dry * (1 - self.oxygen - dioxide) / (1 - heater.AIR_O2) * self.damp
        flow = (self.printed_factor or f("gas_dry_flue_gas")) * self.heat / 60 * detroit.AIR_IN_METHOD / left
        return dict(zip(JUDGED, (flow, 100 * water / (dry + water), 100 * dioxide)))

    def copy(self):
        """The charge heater as measured in June 2022, for this heat input and brought to this oxygen."""
        runs = detroit.ALL[:3]
        left = [(heater.AIR_O2 - self.oxygen) / (heater.AIR_O2 - r.oxygen) for r in runs]
        flow = [r.printed["dry_flow"] / 60 / r.gross * self.heat / by for r, by in zip(runs, left)]
        return dict(zip(JUDGED, (float(np.mean(v)) for v in (flow, *([r.printed[q] * by for r, by in zip(runs, left)] for q in JUDGED[1:])))))

    def cases(self):
        gas, scf = self.fuel()
        out = {"law": self.law(gas, scf), "rival": self.rival(), "copy": self.copy(), "net": self.law(*self.fuel(net)), "as_analyzed": self.by_heat(detroit.FUEL)}
        out |= {"methane": self.by_heat(detroit.METHANE), "dry_air": self.law(gas, scf, 0.0)}
        share = None if self.printed_factor is None else share_by_factor(self.printed_factor)
        out["by_factor"] = self.by_heat(detroit.FUEL if share is None else enriched(share))
        return out


ALL = [Run(test, run) for test, runs in TESTS.items() for run in range(1, runs + 1)]


def means(case):
    """The mean of all runs of a test, which is what the rule judges."""
    out = {}
    for test in TESTS:
        found = [r.printed if case == "printed" else r.cases()[case] for r in ALL if r.test == test]
        out[test] = {q: float(np.mean([f[q] for f in found])) for q in JUDGED}
    return out


def rows():
    out = [(case, f"{run.name}:{q}", v) for run in ALL for case, found in run.cases().items() for q, v in found.items()]
    for run in ALL:
        out += [("damp", run.name, 100 * run.damp), ("water_by_dry_gas", run.name, detroit.Run.water_by_dry_gas(run))]
        if run.own_rate:
            out.append(("own_rate", f"{run.name}:dry_flow", run.cases()["law"]["dry_flow"] * run.own_rate / run.heat))
        if run.scf is not None:
            out += [("heat_by_volume", run.name, run.by_volume), ("hydrogen", run.name, 100 * share_for(run.by_volume)), ("factor", run.name, factor_of(run.fuel()[0]))]
    return out + [("heat", name, of(enriched(s))) for name, of, s in (("hydrogen", gross, 1.0), ("rest", gross, 0.0), ("net:hydrogen", net, 1.0), ("net:rest", net, 0.0))]


def forecast():
    for run in ALL:
        extra = "" if run.scf is None else f"  {run.by_volume:7.1f} Btu/scf, hydrogen {100 * share_for(run.by_volume):5.1f}%, factor {factor_of(run.fuel()[0]):6.0f} beside {run.printed_factor:.0f} printed"
        print(f"{run.name:14}" + "".join(f"{run.cases()['law'][q]:10.5g}" for q in JUDGED) + extra)
    for case in ALL[0].cases():
        for test, found in means(case).items():
            print(f"mean {case:12} {test:13}" + "".join(f"{found[q]:10.5g}" for q in JUDGED))


def score():
    rms = lambda v: 100 * float(np.sqrt(np.mean(np.square(v))))
    printed, cases = means("printed"), list(ALL[0].cases())
    miss = {case: np.array([[found[test][q] / printed[test][q] - 1 for q in JUDGED] for test in TESTS]) for case, found in ((c, means(c)) for c in cases)}
    print(f"{'mean of the runs':30}{'printed':>10}" + "".join(f"{case:>13}" for case in cases))
    for i, test in enumerate(TESTS):
        for j, q in enumerate(JUDGED):
            print(f"{test + ' ' + q:30}{printed[test][q]:10.5g}" + "".join(f"{100 * miss[case][i, j]:+12.1f}%" for case in cases))
    print(f"{'all fifteen':40}" + "".join(f"{rms(miss[case]):12.2f}%" for case in cases))
    for j, q in enumerate(JUDGED):
        print(f"{q:40}" + "".join(f"{rms(miss[case][:, j]):12.2f}%" for case in cases))
    for i, test in enumerate(TESTS):
        print(f"{test:40}" + "".join(f"{rms(miss[case][i]):12.2f}%" for case in cases))
    single = {case: np.array([[r.cases()[case][q] / r.printed[q] - 1 for q in JUDGED] for r in ALL]) for case in cases}
    print(f"{'all 57 of single runs':40}" + "".join(f"{rms(single[case]):12.2f}%" for case in cases))
    print("water that the laboratory's own oxygen and carbon dioxide ask for, beside the measured one:")
    for test in TESTS:
        runs = [r for r in ALL if r.test == test]
        print(f"    {test:13}{np.mean([detroit.Run.water_by_dry_gas(r) for r in runs]):6.2f}%{np.mean([r.printed['water'] for r in runs]):7.2f}%")
    law, rival = rms(miss["law"]), rms(miss["rival"])
    print(f"verdict: {law:.2f}% of at most 10, the rival {rival:.2f}%: level {3 if law <= 10 and law < rival else 2}")


def main():
    if "--forecast" in sys.argv[1:]:
        forecast()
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
