#!/usr/bin/env python3
"""Foretell every run of the cracker in Burgas from every other one, and write tests/fixtures/plant/cracker_runs_reference.tsv.

    python3 scripts/plant/cracker_runs_reference.py [--check | --score]

A second implementation of the coupled solve in `crates/forl-unitops/src/fcc.rs`, without FORL. All pairs of runs are solved at once by
Newton's method on arrays. The riser takes 40 steps of fourth order where the card takes 20. The enthalpies of the gases are NASA's
nine-term records, where the card takes FrankenSim's GRI-Mech polynomials. The runs stand in cracker_runs.tsv, all constants and two runs
of another paper in figures.tsv. The heat loss and the carbon monoxide are the card's own assumptions. Unlike the card it has no upper
limit for the bed.

Each run sets the activity and the extra coke, so that conversion and coke are its own. Then it foretells the others (RC-33.21). The table
has a row for each pair, for each run foretold by itself (`set_by` equals `run`), and for each run's regenerator `alone`: there coke,
its hydrogen, air and catalyst to oil are the plant's, and `heat_factor` is what the heats of cracking must be multiplied by for a riser
that agrees with them.
`--check` compares with the table, `--score` prints the verdicts, and without either the table is written.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R = 8.314462618
REACTIONS = ("gas_oil_to_gasoline", "gas_oil_to_gas", "gas_oil_to_coke", "gasoline_to_gas", "gasoline_to_coke")
COLUMNS = ("row", "set_by", "run", "activity", "extra_coke", "heat_factor", "dry_o2", "catalyst_to_oil", "bed_k", "conversion", "gasoline", "gas", "coke")
# The card's own assumptions: heat lost by the regenerator (kW) and carbon monoxide per carbon dioxide in full burn.
LOSS, CO_TO_CO2 = 1500.0, 0.005
# Heats of combustion in kJ/kg, and oxygen's part of the air by weight, as in the card.
TO_CO2, TO_CO, TO_WATER, OXYGEN = 32760.0, 9200.0, 119900.0, 0.232
NITROGEN = 31.998 * (1 / OXYGEN - 1) / 28.014  # mol for each mol of oxygen in the air
STEPS = 40

with open(PLANT / "figures.tsv", encoding="utf-8") as f:
    FIGURES = {(r["case"], r["quantity"]): r["printed"].replace(",", "") for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["case"].startswith("cracker/")}
FIRST = lambda quantity: float(FIGURES["cracker/ali-rohani", quantity])
CATALYST, OIL_VAPOR, OIL_LIQUID = FIRST("catalyst_heat_capacity"), FIRST("oil_vapor_heat_capacity"), FIRST("oil_liquid_heat_capacity")
STEAM, COKE, BOIL, TO_VAPOR = FIRST("steam_heat_capacity"), FIRST("coke_heat_capacity"), FIRST("vaporization_temperature"), FIRST("vaporization_heat")
A, E, HEAT = (np.array([float(FIGURES["cracker/han-chung", f"{r}_{q}"]) for r in REACTIONS]) for q in ("frequency", "activation", "heat"))
# As hot as at the second plant. This one does not print them.
AIR_K, STEAM_K = (float(FIGURES["cracker/pashikanti", q]) + 273.15 for q in ("air_temperature", "steam_temperature"))

RECORDS = {
    # NASA's thermo.inp, record O2 (source nasa-cea). The other gases stand in reforming_records.tsv.
    "O2": [
        (1000.0, [-3.425563420e4, 4.847000970e2, 1.119010961, 4.293889240e-3, -6.836300520e-7, -2.023372700e-9, 1.039040018e-12, -3.391454870e3]),
        (6000.0, [-1.037939022e6, 2.344830282e3, 1.819732036, 1.267847582e-3, -2.188067988e-7, 2.053719572e-11, -8.193467050e-16, -1.689010929e4]),
    ]
}
with open(PLANT / "reforming_records.tsv", encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        if r["property"] == "heat":
            RECORDS.setdefault(r["gas"], []).append((float(r["high_k"]), [float(v) for v in r["values"].split()[:8]]))


def warmth(gas, kelvin):
    """Heat of a gas above 300 K in kJ/mol."""

    def enthalpy(t):
        t = np.asarray(t, dtype=float)
        powers = np.stack([-1 / t, np.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, np.ones_like(t)])
        (split, low), (_, high) = RECORDS[gas][:2]
        return R * np.where(t <= split, np.tensordot(low, powers, 1), np.tensordot(high, powers, 1))

    return (enthalpy(kelvin) - enthalpy(300.0)) / 1000


with open(PLANT / "cracker_runs.tsv", encoding="utf-8") as f:
    RUNS = list(csv.DictReader(f, delimiter="\t"))
INSIDE = len(RUNS)
OTHERS = ("2018-09", "2022-09")  # the same cracker in the other paper, before and after its rebuild


def column(name, in_figures=None):
    """A column of the 35 runs, and the same quantity of the two others."""
    others = [float(FIGURES[f"cracker/burgas-{when}", in_figures or name]) for when in OTHERS]
    return np.array([float(r[name]) for r in RUNS] + others)


T_H = column("feed_t_h", "feed_flow")
FEED = T_H / 3.6  # kg/s
steam = [(float(r["stripping_steam_kg_h"]) + float(r["lift_steam_kg_h"])) / 1000 / float(r["feed_t_h"]) for r in RUNS]
STEAMS = np.array(steam + [sum(steam) / INSIDE] * 2)  # per kg of oil. The other paper prints none
OUTLET, OIL_K, BED = (column(name, figure) + 273.15 for name, figure in (("outlet_c", "outlet_temperature"), ("feed_c", "feed_temperature"), ("bed_c", "bed_temperature")))
AIR = column("air_nm3_h", "air_flow")
SHARE = column("hydrocracked_share") / 100
SECONDS = float(FIGURES["cracker/burgas-2022-09", "contact_time"]) * float(FIGURES["cracker/burgas-2022-09", "feed_flow"]) / T_H
SECONDS[INSIDE] = float(FIGURES["cracker/burgas-2018-09", "contact_time"])
HYDROGEN, RATIO = column("coke_hydrogen") / 100, column("catalyst_to_oil")
TRUTH = {"conversion": column("conversion"), "gasoline": column("naphtha", "gasoline"), "gas": column("dry_gas") + column("c3") + column("c4"), "coke": column("coke"), "bed": BED}


def burn(hydrogen):
    """Carbon dioxide, carbon monoxide and water from a kilogram of coke, and the oxygen they need, in mol."""
    carbon, water = (1 - hydrogen) / 0.012011, hydrogen / 0.002016
    co = carbon * CO_TO_CO2 / (1 + CO_TO_CO2)
    return carbon - co, co, water, carbon - co / 2 + water / 2


def oxygen_left():
    """Oxygen's share of the dry flue gas that the plant's own air leaves after its coke has burned."""
    co2, co, _, burned = burn(HYDROGEN)
    oxygen = AIR / 0.022414 / (1 + NITROGEN) / (T_H * 10 * TRUTH["coke"])  # mol for each kg of coke
    left = oxygen - burned
    return left / (co2 + co + left + NITROGEN * oxygen)


DRY = oxygen_left()


def left_for_catalyst(bed, outlet, hydrogen, dry):
    """What a kilogram of coke leaves after it has warmed its own air to flue gas, in kJ."""
    co2, co, water, burned = burn(hydrogen)
    left = dry * (co2 + co + NITROGEN * burned) / (1 - dry * (1 + NITROGEN))
    air = burned + left
    released = (co2 * TO_CO2 + co * TO_CO) * 0.012011 + hydrogen * TO_WATER
    flue = co2 * warmth("CO2", bed) + co * warmth("CO", bed) + water * warmth("H2O", bed) + left * warmth("O2", bed) + NITROGEN * air * warmth("N2", bed)
    return released + COKE * (outlet - 300) - flue + air * (warmth("O2", AIR_K) + NITROGEN * warmth("N2", AIR_K))


def riser(run, ratio, bed, activity, coke, heat=1.0, gas=1.0):
    """Gas oil, gasoline, gas and coke per kg of oil and the outlet's temperature. `run` picks the operator's settings."""
    capacity = ratio * CATALYST + STEAMS[run] * STEAM + OIL_VAPOR
    cold = OIL_LIQUID * (BOIL - OIL_K[run]) + TO_VAPOR
    foot = (ratio * CATALYST * bed + STEAMS[run] * STEAM * STEAM_K + OIL_VAPOR * BOIL - cold) / capacity
    dose = ratio * SECONDS[run] * activity / STEPS
    one = np.ones_like(foot)
    extra = np.stack([one, gas * one, coke * one, one, one])

    def slope(y):
        k = A[:, None] * extra * np.exp(-E[:, None] / (R * y[4])) * dose
        r = np.stack([k[0] * y[0] ** 2, k[1] * y[0] ** 2, k[2] * y[0] ** 2, k[3] * y[1], k[4] * y[1]])
        return np.stack([-r[0] - r[1] - r[2], r[0] - r[3] - r[4], r[1] + r[3], r[2] + r[4], -heat * (HEAT @ r) / capacity])

    y = np.stack([one, *[np.zeros_like(foot)] * 3, foot])
    for _ in range(STEPS):
        a = slope(y)
        b = slope(y + a / 2)
        c = slope(y + b / 2)
        y = y + (a + 2 * b + 2 * c + slope(y + c)) / 6
    return y


def cracking(run, ratio, bed):
    """Heat that catalyst and steam bring to the outlet's temperature beyond what warms and boils the oil, in kJ per kg of oil."""
    oil = OIL_LIQUID * (BOIL - OIL_K[run]) + TO_VAPOR + OIL_VAPOR * (OUTLET[run] - BOIL)
    return ratio * CATALYST * (bed - OUTLET[run]) + STEAMS[run] * STEAM * (STEAM_K - OUTLET[run]) - oil


def newton(residual, start, count, strict=True):
    """Solve `residual(x, columns) = 0` for each column by itself, with derivatives by differences. `start` also gives each unknown's size.
    Without `strict`, a column without an answer is not a number."""
    scale = np.asarray(start, dtype=float)[:, None]
    x, unsolved = np.repeat(scale, count, axis=1), np.arange(count)
    for _ in range(40):
        here = x[:, unsolved]
        r = residual(here, unsolved)
        jacobian = np.empty((len(x), len(x), len(unsolved)))
        for i in range(len(x)):
            step = np.zeros((len(x), 1))
            step[i] = 1e-6 * scale[i]
            jacobian[:, i] = (residual(here + step, unsolved) - r) / (1e-6 * scale[i])
        move = np.linalg.solve(jacobian.transpose(2, 0, 1), r.T[:, :, None])[:, :, 0].T
        x[:, unsolved] = here - np.clip(move, -0.2 * scale, 0.2 * scale)
        unsolved = unsolved[~(np.max(np.abs(move) / scale, axis=0) < 1e-10)]
        if len(unsolved) == 0:
            return x
    if strict:
        sys.exit(f"no answer for columns {unsolved}")
    x[:, unsolved] = np.nan
    return x


def heat(run, ratio, bed, coke, hydrogen, dry, loss=LOSS):
    """Heat that the regenerator lacks, as a share of what the coke leaves for the catalyst."""
    taken = ratio * CATALYST * (bed - OUTLET[run]) + loss / FEED[run]
    return taken / (coke * left_for_catalyst(bed, OUTLET[run], hydrogen, dry)) - 1


def misses(at, y):
    """How far a riser is from the run's conversion, coke and outlet."""
    return [y[0] - 1 + TRUTH["conversion"][at] / 100, y[3] * 10 - TRUTH["coke"][at] / 10, (y[4] - OUTLET[at]) / 100]


def set_on(run):
    """Activity, extra coke, catalyst to oil and bed that give a run its own conversion and coke."""

    def residual(x, c):
        at = run[c]
        return np.stack([*misses(at, riser(at, x[2], x[3], x[0], x[1])), heat(at, x[2], x[3], TRUTH["coke"][at] / 100, HYDROGEN[at], DRY[at])])

    return newton(residual, [0.3, 1.5, 5.0, 1100.0], len(run))


def result(y, bed, ratio):
    return {"conversion": 100 * (1 - y[0]), "gasoline": 100 * y[1], "gas": 100 * y[2], "coke": 100 * y[3], "bed": bed, "ratio": ratio}


def foretell(run, activity, coke, hydrogen, dry):
    """The five foretold quantities of `run`, and its catalyst to oil, with factors from elsewhere."""

    def residual(x, c):
        at = run[c]
        y = riser(at, x[0], x[1], activity[c], coke[c])
        return np.stack([(y[4] - OUTLET[at]) / 100, heat(at, x[0], x[1], y[3], hydrogen[c], dry[c])])

    ratio, bed = newton(residual, [5.0, 1100.0], len(run))
    return result(riser(run, ratio, bed, activity, coke), bed, ratio)


def regenerator_alone(loss=LOSS):
    """The bed from the plant's own coke, hydrogen, air and catalyst to oil."""
    return newton(lambda x, c: heat(c, RATIO[c], x[0], TRUTH["coke"][c] / 100, HYDROGEN[c], DRY[c], loss)[None], [960.0], len(BED))[0]


def alone():
    """Activity, extra coke and heat factor of a riser that agrees with the plant's catalyst to oil and with that bed."""
    run, bed = np.arange(INSIDE), regenerator_alone()[:INSIDE]
    factors = newton(lambda x, c: np.stack(misses(c, riser(c, RATIO[c], bed[c], x[0], x[1], x[2]))), [0.3, 1.5, 1.5], INSIDE)
    return factors, result(riser(run, RATIO[:INSIDE], bed, *factors), bed, RATIO[:INSIDE])


def rows():
    run = np.arange(INSIDE)
    factors, found = alone()
    for i in run:
        yield "alone", i + 1, i + 1, *factors[:, i], DRY[i], *(found[q][i] for q in ("ratio", "bed", "conversion", "gasoline", "gas", "coke"))
    activity, coke, *_ = set_on(run)
    setting, told = (v.ravel() for v in np.meshgrid(run, run, indexing="ij"))
    found = foretell(told, activity[setting], coke[setting], HYDROGEN[setting], DRY[setting])
    for i, (s, t) in enumerate(zip(setting, told)):
        yield "foretold", s + 1, t + 1, activity[s], coke[s], 1.0, DRY[s], *(found[q][i] for q in ("ratio", "bed", "conversion", "gasoline", "gas", "coke"))


def odds():
    """The authors' laboratory conversion of each run's feed (their equation 2), as converted over unconverted."""
    kw = {side: sum(float(FIGURES[f"cracker/burgas-{when}", f"{side}_watson"]) for when in ("2022-09", "2022-10")) / 2 for side in ("hydrotreated", "hydrocracked")}
    converted = 0.001787 * np.exp(0.5013 * (kw["hydrotreated"] * (1 - SHARE) + kw["hydrocracked"] * SHARE))
    return converted / (1 - converted)


def rms(v):
    return float(np.sqrt(np.mean(np.square(v))))


def verdict(name, found, setting, told, keep):
    line = [f"{q} {rms((found[q] - TRUTH[q][told])[keep]):.3f} / {rms((TRUTH[q][setting] - TRUTH[q][told])[keep]):.3f}" for q in TRUTH]
    print(f"   {name} ({keep.sum()}): " + ", ".join(line))


def score():
    print(f"part 1: with full burn the plant's air leaves {100 * DRY[:INSIDE].min():.2f} to {100 * DRY[:INSIDE].max():.2f}% oxygen in the dry flue gas of the {INSIDE} runs")
    for loss in (LOSS, 0.0, 5000.0):
        miss = (regenerator_alone(loss) - BED)[:INSIDE]
        print(f"part 2: the regenerator alone, {loss / 1000:.1f} MW lost: the bed is missed by {rms(miss):.1f} K, {miss.min():+.1f} to {miss.max():+.1f}, mean {miss.mean():+.1f}")
    run = np.arange(INSIDE)
    activity, coke, *_ = set_on(run)
    own = foretell(run, activity, coke, HYDROGEN[run], DRY[run])
    print(f"part 3: activity {activity.min():.3f} to {activity.max():.3f}, extra coke {coke.min():.2f} to {coke.max():.2f}. The run that set them:")
    for q in ("bed", "gasoline", "gas"):
        miss = own[q] - TRUTH[q][run]
        print(f"   {q}: foretold minus plant {miss.mean():+.2f} on average, {miss.min():+.2f} to {miss.max():+.2f}")
    print(f"   catalyst to oil {own['ratio'].min():.2f} to {own['ratio'].max():.2f}, by the plant {RATIO[run].min():.1f} to {RATIO[run].max():.1f}")
    setting, told = (v.ravel() for v in np.meshgrid(run, run, indexing="ij"))
    setting, told = setting[setting != told], told[setting != told]
    lab = odds()
    everything = np.ones(len(told), bool)
    print("parts 4 to 7: typical miss of the model / of a copy of the run that set it; conversion, gasoline, gas and coke in wt%, bed in K")
    judged = foretell(told, activity[setting], coke[setting], HYDROGEN[setting], DRY[setting])
    verdict("judged, all pairs", judged, setting, told, everything)
    verdict("the same catalyst", judged, setting, told, (setting < 9) == (told < 9))
    verdict("set by the run before", judged, setting, told, told == setting + 1)
    verdict("coke's hydrogen of the day", foretell(told, activity[setting], coke[setting], HYDROGEN[told], DRY[setting]), setting, told, everything)
    fed = foretell(told, activity[setting] * lab[told] / lab[setting], coke[setting], HYDROGEN[setting], DRY[setting])
    verdict("the feed's quality, judged by itself", fed, setting, told, everything)
    print("part 8: the runs of the other paper, foretold by each of the 35")
    for target, when in enumerate(OTHERS, INSIDE):
        told = np.full(INSIDE, target)
        verdict(when, foretell(told, activity, coke, HYDROGEN[run], DRY[run]), run, told, np.ones(INSIDE, bool))
        verdict(f"{when}, the feed's quality", foretell(told, activity * lab[told] / lab[run], coke, HYDROGEN[run], DRY[run]), run, told, np.ones(INSIDE, bool))
    factors, found = alone()
    print("seen after the verdict: a riser that agrees with the plant's catalyst and with part 2 takes up as much heat as")
    print(f"   {factors[2].min():.2f} to {factors[2].max():.2f} times the published heats (mean {factors[2].mean():.2f}), activity {factors[0].min():.3f} to {factors[0].max():.3f}, extra coke {factors[1].min():.2f} to {factors[1].max():.2f}")
    for q in ("gasoline", "gas"):
        miss = found[q] - TRUTH[q][run]
        print(f"   {q}: {miss.mean():+.2f} on average, {miss.min():+.2f} to {miss.max():+.2f}")
    printed = np.array([float(r["heat_of_reaction_kj_kg"]) for r in RUNS])
    for name, taken in (("the published heats", cracking(run, *set_on(run)[2:])), ("agreeing with the plant's catalyst", cracking(run, found["ratio"], found["bed"]))):
        print(f"   heat that cracking takes, {name}: {taken.mean():.0f} kJ/kg of oil, {taken.min():.0f} to {taken.max():.0f}; the plant's own balance {printed.mean():.0f}, {printed.min():.0f} to {printed.max():.0f}; they go together by {np.corrcoef(taken, printed)[0, 1]:.2f}")
    made = {q: TRUTH[q][:INSIDE] / 100 for q in ("gasoline", "gas", "coke")}
    direct = HEAT[0] * made["gasoline"] + HEAT[1] * made["gas"] + HEAT[2] * made["coke"]
    through = direct + (HEAT[0] + HEAT[3] - HEAT[1]) * made["gas"]
    print(f"   the published heats with the plant's own yields: {direct.mean():.0f}, or {through.mean():.0f} if all gas comes from gasoline")
    bed = regenerator_alone()
    for target, when in enumerate(OTHERS, INSIDE):
        at_plant, at_ours = (cracking(target, RATIO[target], b[target]) for b in (BED, bed))
        print(f"   {when}: {at_ours:.0f} with the bed of part 2 ({bed[target] - BED[target]:+.1f} K), {at_plant:.0f} with the plant's bed; the plant's own balance {FIGURES[f'cracker/burgas-{when}', 'heat_of_reaction']}")


if __name__ == "__main__":
    path = PLANT / "cracker_runs_reference.tsv"
    if "--score" in sys.argv[1:]:
        score()
        sys.exit()
    found = list(rows())
    if "--check" in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            kept = [line.split("\t") for line in f.read().splitlines()[1:]]
        assert [k[:3] for k in kept] == [[str(v) for v in r[:3]] for r in found]
        worst = greatest(abs(a - float(b)) for new, old in zip(found, kept) for a, b in zip(new[3:], old[3:]))
        print(f"{len(found)} rows, largest difference {worst:.1e}")
        sys.exit(1 if worst > 2e-5 else 0)
    lines = ["\t".join(COLUMNS)] + ["\t".join([str(v) for v in r[:3]] + [f"{v:.5f}" for v in r[3:]]) for r in found]
    path.write_text("\n".join(lines) + "\n")
    print(f"wrote {len(found)} rows")
