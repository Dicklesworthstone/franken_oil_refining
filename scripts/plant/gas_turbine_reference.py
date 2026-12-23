#!/usr/bin/env python3
"""The second calculation of the gas turbine (RC-33.39). It gave the forecast that was posted before the answers of 2014 and 2015 were read. It writes nothing.

    python3 scripts/plant/gas_turbine_reference.py [--fit] [--forecast] [--check] [--score] [--after] [--same-records] [--all FOLDER]

`--fit` finds the two numbers of the machine and those of its rivals on every tenth hour of 2011 to 2013. `--forecast` prints what they give for 2014 and
2015, and `--check` holds that against the posted file. `--score` compares the posted file with the measured hours. `--after` shows when
the machine changed, which was looked at after the answers were known. `--same-records` puts FrankenSim's gas records in place of NASA's and prints
every 25th of the later hours, the score and a fit with them, also looked at afterwards. `--all` does the fit and the score once
more on every hour, from a folder with the five files of the dataset.

The law is that of Morris, NASA TM 78653: the entropy function (equations 1 to 4), adiabatic efficiencies, the balance of the burner (15), a choked first
nozzle (16). The compressor's efficiency is a published one, for a fit of three numbers finds a compressor without losses (`three_numbers`). Heats are NASA's nine-term records here and FrankenSim's gas data in FORL. Newton's rule works on all hours at once.
"""
import argparse
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water as saturated
from crude_heater_reference import GASES

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, ZERO, STANDARD, FREEZING = 8.314462618, 273.15, 298.15, 273.16
INPUTS = ["AT", "AP", "AH", "AFDP", "GTEP", "TIT", "CDP"]
ANSWERS = ["TAT", "TEY"]
FIT, LATER = (2011, 2012, 2013), (2014, 2015)
AIR, WATER, METHANE = 28.9651159e-3, 18.0152800e-3, 16.0424600e-3  # kg/mol, NASA CEA
SHARES = {"N2": 0.78084, "O2": 0.209476, "Ar": 0.009365, "CO2": 0.000319}
# Nine-term records of NASA's CEA (`nasa-cea` in sources.tsv): up to 1000 K from the crude heater's script, and 1000 to 6000 K.
LOW = GASES | {"Ar": (0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, -745.375)}
HIGH = {
    "N2": (5.877124060e05, -2.239249073e03, 6.066949220, -6.139685500e-04, 1.491806679e-07, -1.923105485e-11, 1.061954386e-15, 1.283210415e04),
    "O2": (-1.037939022e06, 2.344830282e03, 1.819732036, 1.267847582e-03, -2.188067988e-07, 2.053719572e-11, -8.193467050e-16, -1.689010929e04),
    "Ar": (2.010538475e01, -5.992661070e-02, 2.500069401, -3.992141160e-08, 1.205272140e-11, -1.819015576e-15, 1.078576636e-19, -7.449939610e02),
    "CO2": (1.176962419e05, -1.788791477e03, 8.291523190, -9.223156780e-05, 4.863676880e-09, -1.891053312e-12, 6.330036590e-16, -3.908350590e04),
    "H2O": (1.034972096e06, -2.412698562e03, 4.646110780, 2.291998307e-03, -6.836830480e-07, 9.426468930e-11, -4.822380530e-15, -1.384286509e04),
}
# Kotowicz and others 2016 (`kotowicz-2016`), read off figures 5 and 3 at a pressure ratio of 12, cautious case: adiabatic and polytropic.
COMPRESSOR, COMPRESSOR_POLYTROPIC = 0.89, 0.92
TURKEY = (COMPRESSOR, 0.89172, 1.252453e-02)  # as posted: compressor, turbine, nozzle
WARM, COLD = 15.0, 5.0  # °C, for the harder question
METHANE_FORMS = -74600.0  # J/mol, at 298.15 K
# GRI-Mech 3.0's seven-term records as FrankenSim carries them (fs-thermochem, kinetics/gri30/data.rs): where each begins, then a1 to a6 up to 1000 K and above.
FRANKENSIM = {
    "N2": (300.0, (3.298677, 0.0014082404, -3.963222e-06, 5.641515e-09, -2.444854e-12, -1020.8999), (2.92664, 0.0014879768, -5.68476e-07, 1.0097038e-10, -6.753351e-15, -922.7977)),
    "O2": (200.0, (3.78245636, -0.00299673416, 9.84730201e-06, -9.68129509e-09, 3.24372837e-12, -1063.94356), (3.28253784, 0.00148308754, -7.57966669e-07, 2.09470555e-10, -2.16717794e-14, -1088.45772)),
    "Ar": (300.0, (2.5, 0.0, 0.0, 0.0, 0.0, -745.375), (2.5, 0.0, 0.0, 0.0, 0.0, -745.375)),
    "CO2": (200.0, (2.35677352, 0.00898459677, -7.12356269e-06, 2.45919022e-09, -1.43699548e-13, -48371.9697), (3.85746029, 0.00441437026, -2.21481404e-06, 5.23490188e-10, -4.72084164e-14, -48759.166)),
    "H2O": (200.0, (4.19864056, -0.0020364341, 6.52040211e-06, -5.48797062e-09, 1.77197817e-12, -30293.7267), (3.03399249, 0.00217691804, -1.64072518e-07, -9.7041987e-11, 1.68200992e-14, -30004.2971)),
}
FRANKENSIM_METHANE = (5.14987613, -0.0136709788, 4.91800599e-05, -4.84743026e-08, 1.66693956e-11, -10246.6476)
BEGINS = {}  # for records that begin above 200 K, where
JOIN = 1000.0


def rises(a, t):
    return a[0] / t**2 + a[1] / t + a[2] + a[3] * t + a[4] * t**2 + a[5] * t**3 + a[6] * t**4


def heat(a, t):
    return -a[0] / t + a[1] * np.log(t) + a[2] * t + a[3] * t**2 / 2 + a[4] * t**3 / 3 + a[5] * t**4 / 4 + a[6] * t**5 / 5 + a[7]


def order(a, t):
    return -a[0] / (2 * t**2) - a[1] / t + a[2] * np.log(t) + a[3] * t + a[4] * t**2 / 2 + a[5] * t**3 / 3 + a[6] * t**4 / 4


def low(form, g, t):
    """The record up to 1000 K. One that begins above 200 K keeps its first heat capacity below that, as in FORL."""
    if g not in BEGINS:
        return form(LOW[g], t)
    inside = np.maximum(t, BEGINS[g])
    more = {rises: 0.0, heat: t - inside, order: np.log(t / inside)}[form]
    return form(LOW[g], inside) + rises(LOW[g], inside) * more


def take_frankensims():
    global LOW, HIGH, METHANE_FORMS
    nine = lambda seven: (0.0, 0.0, *seven)
    LOW, HIGH = ({g: nine(records[side]) for g, records in FRANKENSIM.items()} for side in (1, 2))
    BEGINS.update((g, records[0]) for g, records in FRANKENSIM.items() if records[0] > 200.0)
    METHANE_FORMS = R * float(heat(nine(FRANKENSIM_METHANE), STANDARD))


class Gas:
    """So many moles of each gas, for every hour."""

    def __init__(self, mol):
        self.mol = mol

    def of(self, form, t):
        return R * sum(n * np.where(t <= JOIN, low(form, g, t), form(HIGH[g], t)) for g, n in self.mol.items())

    def capacity(self, t):
        return self.of(rises, t)

    def enthalpy(self, t):
        return self.of(heat, t)

    def entropy(self, t):
        """The integral of cp/T, where the two ranges of each record meet without a step."""
        step = R * sum(n * (order(LOW[g], JOIN) - order(HIGH[g], JOIN)) for g, n in self.mol.items())
        return self.of(order, t) + np.where(t <= JOIN, 0.0, step)

    def warm(self, joules, t):
        """The temperature at which the gas has this enthalpy, from a first guess."""
        for _ in range(12):
            t = np.clip(t - (self.enthalpy(t) - joules) / self.capacity(t), 210.0, 3000.0)
        return t

    def lossless(self, t, ratio):
        """Where a change of pressure by this ratio brings the gas without losses."""
        wanted = self.entropy(t) + R * sum(self.mol.values()) * np.log(ratio)
        return self.at(wanted, t * ratio ** (2 / 7))

    def at(self, wanted, t):
        for _ in range(12):
            t = np.clip(t - (self.entropy(t) - wanted) * t / self.capacity(t), 210.0, 3000.0)
        return t


class Hours:
    """The same hours for every law: weather, pressures and the turbine's inlet, in kelvin and pascal."""

    def __init__(self, x, gauge=False):
        self.raw = x
        t, weather, humid, filters, behind, inlet, discharge = x.T
        self.t1, self.t3 = t + ZERO, inlet + ZERO
        self.p1 = 100 * (weather - filters)
        self.p2 = 1e5 * discharge + (100 * weather if gauge else 0)
        self.p4 = 100 * (weather + behind)
        vapor = np.where(self.t1 >= FREEZING, humid / 100 * saturated(np.maximum(self.t1, FREEZING))[0], 0.0)
        self.water = WATER / AIR * vapor / (100 * weather - vapor)  # kg in a kilogram of dry air
        self.air = Gas({g: s / AIR + (self.water / WATER if g == "H2O" else 0) for g, s in (SHARES | {"H2O": 0.0}).items()})
        self.h1 = self.air.enthalpy(self.t1)
        self.ideal = self.air.lossless(self.t1, self.p2 / self.p1)

    def compress(self, efficiency, polytropic=False):
        if polytropic:
            wanted = self.air.entropy(self.t1) + R * sum(self.air.mol.values()) * np.log(self.p2 / self.p1) / efficiency
            return self.air.enthalpy(self.air.at(wanted, self.ideal)) - self.h1
        return (self.air.enthalpy(self.ideal) - self.h1) / efficiency

    def burn(self, work):
        """Moles of methane for each kilogram of dry air, and the gas behind the burner."""
        change = {"CO2": 1.0, "H2O": 2.0, "O2": -2.0}
        released = METHANE_FORMS - Gas(change).enthalpy(self.t3)
        fuel = (self.air.enthalpy(self.t3) - self.h1 - work) / released
        return fuel, Gas({g: n + fuel * change.get(g, 0.0) for g, n in self.air.mol.items()})

    def run(self, compressor, turbine, polytropic=False):
        """Work of the compressor and the turbine in J for a kilogram of dry air, the exhaust in kelvin, and what flows out in kg."""
        work = self.compress(compressor, polytropic)
        fuel, gas = self.burn(work)
        h3 = gas.enthalpy(self.t3)
        if polytropic:
            wanted = gas.entropy(self.t3) + turbine * R * sum(gas.mol.values()) * np.log(self.p4 / self.p2)
            t4 = gas.at(wanted, self.t3 * (self.p4 / self.p2) ** (2 / 9))
            return work, h3 - gas.enthalpy(t4), t4, 1 + self.water + fuel * METHANE, fuel
        gained = turbine * (h3 - gas.enthalpy(gas.lossless(self.t3, self.p4 / self.p2)))
        return work, gained, gas.warm(h3 - gained, self.t3 * 0.6), 1 + self.water + fuel * METHANE, fuel

    def yields(self, numbers, polytropic=False):
        """Exhaust in °C and megawatt hours of the hour."""
        compressor, turbine, flow = numbers
        work, gained, t4, out, _ = self.run(compressor, turbine, polytropic)
        return np.array([t4 - ZERO, flow * self.p2 / np.sqrt(self.t3) / out * (gained - work) / 1e6])


def least(f, low, high):
    """Golden section."""
    golden = (5**0.5 - 1) / 2
    a, b = high - golden * (high - low), low + golden * (high - low)
    fa, fb = f(a), f(b)
    while high - low > 1e-7:
        if fa < fb:
            high, b, fb = b, a, fa
            a = high - golden * (high - low)
            fa = f(a)
        else:
            low, a, fa = a, b, fb
            b = low + golden * (high - low)
            fb = f(b)
    return (low + high) / 2


def rms(miss):
    return float(np.sqrt(np.mean(np.square(miss))))


def fit(hours, answers, compressor=None, polytropic=False):
    """The turbine on the exhaust, then the flow on the yield. A compressor that is not given is fitted on the yield too, in turn until neither moves."""
    exhaust, energy = answers.T
    given, compressor, turbine = compressor is not None, compressor or 0.85, 0.85

    def flow_of(efficiency):
        work, gained, _, out, _ = hours.run(efficiency, turbine, polytropic)
        one = hours.p2 / np.sqrt(hours.t3) / out * (gained - work) / 1e6
        return float(one @ energy / (one @ one)), one

    def missed(efficiency):
        flow, one = flow_of(efficiency)
        return rms(flow * one - energy)

    for _ in range(20):
        before = (compressor, turbine)
        turbine = least(lambda e: rms(hours.run(compressor, e, polytropic)[2] - ZERO - exhaust), 0.6, 1.0)
        if given:
            break
        compressor = least(missed, 0.6, 1.0)
        if max(abs(np.subtract(before, (compressor, turbine)))) < 1e-6:
            break
    return compressor, turbine, flow_of(compressor)[0]


class Rivals:
    """What knows the same hours without a law."""

    def __init__(self, x, answers):
        self.x, self.answers = x, answers
        self.middle, self.spread = x.mean(0), x.std(0)
        self.lines = []
        for y in answers.T:
            tries = [np.polyfit(x[:, i], y, 1) for i in range(x.shape[1])]
            best = min(range(x.shape[1]), key=lambda i: rms(np.polyval(tries[i], x[:, i]) - y))
            self.lines.append((best, tries[best]))
        self.plane = np.linalg.lstsq(np.c_[np.ones(len(x)), (x - self.middle) / self.spread], answers, rcond=None)[0]

    def guess(self, x):
        scaled, known = (x - self.middle) / self.spread, (self.x - self.middle) / self.spread
        length = (known**2).sum(1)
        nearest = np.concatenate([np.argmin(length - 2 * part @ known.T, 1) for part in np.array_split(scaled, len(x) // 200 + 1)])
        return {
            "mean": np.repeat(self.answers.mean(0)[:, None], len(x), 1),
            "line": np.array([np.polyval(line, x[:, i]) for i, line in self.lines]),
            "copy": self.answers[nearest].T,
            "plane": (np.c_[np.ones(len(x)), scaled] @ self.plane).T,
        }


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def columns(rows, names):
    return np.array([[float(r[n]) for n in names] for r in rows])


def every_tenth():
    rows = table("gas_turbine_hours.tsv")
    return [r for r in rows if int(r["year"]) in FIT], [r for r in rows if int(r["year"]) in LATER]


def two_numbers(x, answers):
    """The law's own fit for both readings of the discharge pressure, and which of them misses the yield less."""
    readings = {}
    for gauge in (False, True):
        hours = Hours(x, gauge)
        numbers = fit(hours, answers, COMPRESSOR)
        exhaust, energy = hours.yields(numbers) - answers.T
        readings[gauge] = (rms(energy), rms(exhaust), numbers)
    return min(readings, key=lambda g: readings[g][0]), readings


def learn(x, answers):
    """The law, and the two other sets of numbers with the same reading of the pressure."""
    gauge, readings = two_numbers(x, answers)
    hours = Hours(x, gauge)
    return gauge, readings, fit(hours, answers, COMPRESSOR_POLYTROPIC, polytropic=True), fit(hours, answers)


def tell(learned, rivals, asked):
    """What each says about the hours it is asked for."""
    gauge, readings, polytropic, free = learned
    hours = Hours(asked, gauge)
    said = {"law": hours.yields(readings[gauge][2])} | rivals.guess(asked)
    said["three_numbers"] = hours.yields(free)
    said["other_reading"] = Hours(asked, not gauge).yields(readings[not gauge][2])
    said["polytropic"] = hours.yields(polytropic, polytropic=True)
    return said


def harder(x, answers, asked):
    """What law and rivals say about frosty hours when they have only seen mild and warm ones."""
    warm = x[:, 0] >= WARM
    gauge, readings = two_numbers(x[warm], answers[warm])
    numbers = readings[gauge][2]
    said = {"law": Hours(asked, gauge).yields(numbers)} | Rivals(x[warm], answers[warm]).guess(asked)
    return numbers, {f"cold_{who}": what for who, what in said.items()}


def show(learned, rivals, numbers):
    gauge, readings, polytropic, free = learned
    for g, (energy, exhaust, own) in readings.items():
        print("gauge" if g else "absolute", "chosen:" if g == gauge else "      :", "compressor %.5f turbine %.5f flow %.6e" % own, f"misses {energy:.3f} MWh, {exhaust:.3f} K")
    print("three numbers: compressor %.5f turbine %.5f flow %.6e" % free)
    print("polytropic: compressor %.5f turbine %.5f flow %.6e" % polytropic)
    print(f"only hours at {WARM:g} °C or warmer: compressor %.5f turbine %.5f flow %.6e" % numbers)
    for name, (i, line) in zip(ANSWERS, rivals.lines):
        print(f"line for {name}: on {INPUTS[i]}, {line[0]:.6g} a unit, {line[1]:.6g} at zero")


NAMES = ["law", "mean", "line", "copy", "plane", "three_numbers", "other_reading", "polytropic"]
COLD_NAMES = ["cold_law", "cold_mean", "cold_line", "cold_copy", "cold_plane"]


def written(rows, said):
    """The lines of the posted file. A harder question is only asked of hours below 5 °C."""
    yield "\t".join(["year", "row", *(f"{who}_{what}" for who in NAMES + COLD_NAMES for what in ("exhaust_c", "yield_mwh"))])
    for n, r in enumerate(rows):
        cold = float(r["AT"]) < COLD
        yield "\t".join([r["year"], r["row"], *(f"{said[who][i][n]:.3f}" if cold or who in NAMES else "-" for who in NAMES + COLD_NAMES for i in (0, 1))])


def judge(rows, answers, said):
    """The rule on the bead: 3% of the year's mean yield, 5 K, and nearer than all four rivals. `said[who]` is exhaust and yield of every row."""
    years, cold = np.array([int(r["year"]) for r in rows]), np.array([float(r["AT"]) < COLD for r in rows])
    met, beaten, plane_only = True, True, True
    for year in LATER:
        own = years == year
        mean = answers[own, 1].mean()
        print(f"{year}: {own.sum()} hours, mean yield {mean:.2f} MWh, mean exhaust {answers[own, 0].mean():.2f} °C")
        misses = {}
        for who in NAMES:
            exhaust, energy = (said[who] - answers.T)[:, own]
            misses[who] = (rms(energy), rms(exhaust))
            print(f"  {who:14} yield {rms(energy):7.3f} MWh = {100 * rms(energy) / mean:5.2f}% (mean {energy.mean():+7.3f})   exhaust {rms(exhaust):6.3f} K (mean {exhaust.mean():+7.3f})")
        met &= misses["law"][0] <= 0.03 * mean and misses["law"][1] <= 5
        for rival in ("mean", "line", "copy", "plane"):
            ahead = all(a < b for a, b in zip(misses["law"], misses[rival]))
            beaten &= ahead
            plane_only &= ahead or rival == "plane"
    print(f"level {3 if met and beaten else 2 if met and plane_only else 1} by the rule")
    print(f"learned at {WARM:g} °C and warmer, asked below {COLD:g} °C: {cold.sum()} hours, mean yield {answers[cold, 1].mean():.2f} MWh")
    for who in COLD_NAMES:
        exhaust, energy = (said[who][:, cold] - answers[cold].T).astype(float)
        print(f"  {who:14} yield {rms(energy):7.3f} MWh   exhaust {rms(exhaust):6.3f} K")


def look_back(rows, numbers):
    """The law's mean misses in every quarter of each year's hours, and which one change after 2013 would explain both answers. Not foretold."""
    x, answers, years = columns(rows, INPUTS), columns(rows, ANSWERS), np.array([int(r["year"]) for r in rows])
    off = Hours(x).yields(numbers) - answers.T
    for year in FIT + LATER:
        quarters = np.array_split(np.flatnonzero(years == year), 4)
        print(f"{year}, mean miss by quarters of its hours: exhaust", *(f"{off[0, q].mean():+.2f}" for q in quarters), "K; yield", *(f"{off[1, q].mean():+.2f}" for q in quarters), "MWh")
    own = years >= LATER[0]
    inlet, (compressor, turbine, flow) = INPUTS.index("TIT"), numbers

    def hotter(kelvin):
        changed = x[own].copy()
        changed[:, inlet] += kelvin
        return Hours(changed).yields(numbers) - answers[own].T

    def worn(share):
        return Hours(x[own]).yields((compressor, turbine - share, flow)) - answers[own].T

    before = off[:, ~own].mean(1)
    for what, change, high in (("a turbine inlet hotter than recorded by {:.1f} K", hotter, 30.0), ("a turbine whose efficiency is lower by {:.4f}", worn, 0.05)):
        found = least(lambda size: abs(change(size)[0].mean() - before[0]), 0.0, high)
        left = change(found)
        print(what.format(found), f"brings the exhaust of 2014 and 2015 back: root mean square misses {rms(left[0]):.2f} K and {rms(left[1]):.2f} MWh, mean yield {left[1].mean():+.2f} MWh")


def same_records(early, later):
    """FORL's own calculation, for it has FrankenSim's records: every 25th hour with the posted numbers, their score, and a fit with these records."""
    take_frankensims()
    x, answers = columns(early, INPUTS), columns(early, ANSWERS)
    asked, measured = columns(later, INPUTS), columns(later, ANSWERS).T
    years = np.array([int(row["year"]) for row in later])
    for name, numbers in (("posted", TURKEY), ("fitted", fit(Hours(x), answers, COMPRESSOR))):
        said = Hours(asked).yields(numbers)
        if name == "posted":
            for n in range(0, len(later), 25):
                print(f"same {later[n]['year']}:{later[n]['row']} {said[0][n]:.4f} {said[1][n]:.4f}")
        misses = [rms(said[i][years == year] - measured[i][years == year]) for year in LATER for i in (0, 1)]
        print(f"{name} numbers, turbine {numbers[1]:.5f} nozzle {numbers[2]:.6e}:", *(f"{miss:.3f}" for miss in misses), "(K and MWh, 2014 and 2015)")


def every_hour(folder):
    """The five files of the dataset: the years of the fit, and the later ones."""
    parts = []
    for year in FIT + LATER:
        with open(Path(folder) / f"gt_{year}.csv", encoding="utf-8") as f:
            parts.append([r | {"year": str(year), "row": str(n)} for n, r in enumerate(csv.DictReader(f), 1)])
    return sum(parts[: len(FIT)], []), sum(parts[len(FIT) :], [])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--fit", action="store_true")
    parser.add_argument("--forecast", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--score", action="store_true")
    parser.add_argument("--after", action="store_true")
    parser.add_argument("--same-records", action="store_true")
    parser.add_argument("--all", metavar="FOLDER")
    options = parser.parse_args()
    early, later = every_hour(options.all) if options.all else every_tenth()
    if options.score:
        posted = table("gas_turbine_forecast.tsv")
        assert [(r["year"], r["row"]) for r in posted] == [(r["year"], r["row"]) for r in later]
        said = {who: np.array([[float("nan" if r[f"{who}_{what}"] == "-" else r[f"{who}_{what}"]) for r in posted] for what in ("exhaust_c", "yield_mwh")]) for who in NAMES + COLD_NAMES}
        judge(later, columns(later, ANSWERS), said)
    if options.after:
        gauge, readings = two_numbers(columns(early, INPUTS), columns(early, ANSWERS))
        assert not gauge
        look_back(early + later, readings[gauge][2])
    if options.same_records:
        same_records(early, later)
        return 0
    if not (options.fit or options.forecast or options.check or options.all):
        return 0
    x, answers = columns(early, INPUTS), columns(early, ANSWERS)
    learned, rivals = learn(x, answers), Rivals(x, answers)
    if options.fit or options.all:
        show(learned, rivals, harder(x, answers, x[:1])[0])
        own = rivals.guess(x)
        for name in ("mean", "line", "plane"):
            exhaust, energy = own[name] - answers.T
            print(f"fit years, {name}: {rms(energy):.3f} MWh, {rms(exhaust):.3f} K")
    if options.forecast or options.check or options.all:
        asked = columns(later, INPUTS)
        said = tell(learned, rivals, asked) | harder(x, answers, asked)[1]
        if options.forecast:
            print("\n".join(written(later, said)))
        if options.check:
            here = (PLANT / "gas_turbine_forecast.tsv").read_text(encoding="utf-8").splitlines()
            wrong = [n for n, (a, b) in enumerate(zip(here, written(later, said), strict=True)) if a != b]
            print(f"{len(here) - 1} posted hours calculated again, {len(wrong)} differ")
            return 1 if wrong else 0
        if options.all:
            judge(later, columns(later, ANSWERS), said)
    return 0


if __name__ == "__main__":
    sys.exit(main())
