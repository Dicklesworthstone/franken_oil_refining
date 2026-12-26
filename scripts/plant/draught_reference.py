#!/usr/bin/env python3
"""A cooling tower that draws its own air, and the water that two great towers at Opole lost, calculated a second time without FORL (RC-33.79).

    python3 scripts/plant/draught_reference.py --check [--table TABLE]   the numbers that were foretold, as in tests/fixtures/plant/draught_foretold.tsv

What differs from FORL's way (`crates/forl-flowsheet/src/draught.rs`):
- FORL tries one flow of air after another, and for each it searches the cooled water, and for each of these the evaporated water. Here Newton's method finds
  all three together, for all states at once.
- FORL's area and number of the fill stand in its test as numbers. Here they are found again on the designers' formula by least squares.
- Poppe's equations are integrated along the height of the fill, and FORL integrates over the water's temperature.
- Heats of the gases are NASA's nine-term records, and FORL has GRI-Mech's.

What is the same: Poppe's equations, the exponent of Almeria's fill, and water at saturation (IAPWS SR1-86). Every setting comes from the figures' table.
The foretold numbers were stamped before a measured one was read. Writes nothing. Exits 1 if a number is too far away.
"""
import argparse
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cooling_tower_reference as ct
from heaters_reference import plain

PATH = ct.PLANT / "draught_foretold.tsv"
ZERO, GRAVITY = ct.ZERO, 9.80665
EXPONENT = ct.CONSTANTS["tower"][1]
OPOLE = {}
for f in ct.table("figures.tsv"):
    if f["case"] == "opole/cooling":
        # `1e-4 K/(t/h)`: the paper prints 1.4929E-04. What it subtracts has `minus_` in its name.
        power = f["unit"].split()[0] if f["unit"].startswith("1e") else "1"
        sign = -1 if "_minus_" in f["quantity"] else 1
        OPOLE[f["quantity"].replace("_minus_", "_")] = sign * float(f"{plain(f['printed'])}e{power[2:] or 0}")
CLASSES = [{f["quantity"]: plain(f["printed"]) for f in ct.table("figures.tsv") if f["case"] == f"opole/class-{n}"} for n in range(1, 13)]
DRIFT = next(plain(f["printed"]) for f in ct.table("figures.tsv") if (f["case"], f["quantity"]) == ("tower/drift", "natural_draft")) / 100
HEIGHT = OPOLE["station_elevation"] / ct.FOOT / ct.FIGURES["air/nws", "pressure_altitude"]
PASCAL = ct.SEA_LEVEL * (1 - HEIGHT) ** (1 / ct.FIGURES["air/nws", "pressure_exponent"])
WATER_T = (OPOLE["water_low"] + OPOLE["water_high"]) / 2  # t/h through one tower
WATER = WATER_T / 3.6
# What the two calculations may part by: temperatures in K, everything else as a share.
KELVIN, SHARE = 0.01, 1e-3


def heavy(kelvin, water, pascal):
    """Kilograms in a cubic meter of moist air. Vapor counts up to what the air can hold, mist with its weight only."""
    vapor = np.minimum(water, ct.full(kelvin, pascal))
    return pascal * (1 + water) / (ct.R * kelvin * (1 / ct.AIR + vapor / ct.WATER))


class Tower:
    """height, m; resistance as a multiple of the pressure of the air's speed; load: water over the shell's area, kg/(s m2)."""

    def __init__(self, height, resistance, load, number):
        self.height, self.resistance, self.load, self.number = height, resistance, load, number

    def miss(self, x, joule, air_k, humid):
        cold, lost, ratio = x
        number = self.number * ratio**EXPONENT
        water, _, top = ct.climb(cold, lost, np.ones_like(cold), air_k, humid, ratio, number / ratio, PASCAL, True, False, 8)
        gone = ratio * (water - humid)
        # The condenser warms all of the water, also what replaces the lost.
        warm = ct.liquid(cold) + joule
        rises = ct.moist(air_k, humid, PASCAL) + (warm - (1 - gone) * ct.liquid(cold)) / ratio
        leaves_k = ct.warmth(rises, water, PASCAL, air_k + 12)
        outside, above = heavy(air_k, humid, PASCAL), heavy(leaves_k, water, PASCAL)
        mean = (outside + above) / 2
        speed = ratio * self.load * (1 + humid) / mean
        pull = self.height * GRAVITY * (outside - above)
        held = self.resistance / 2 * mean * speed**2
        # Not over the pull, because in hot damp air there is next to none.
        return np.stack([(top - warm) / joule, gone - lost, (pull - held) / 50.0])

    def run(self, joule, air_k, relative, start=None):
        """joule: what every kilogram brings back from the condenser. Gives cooled water in K, the lost share of the water, and air over water. start: the same of a
        tower near this one."""
        steam = relative * ct.saturated(air_k)[0]
        humid = ct.RATIO * steam / (PASCAL - steam)
        bulb = ct.wet_bulb(air_k, humid, PASCAL)
        n = len(air_k)
        plain = lambda approach: np.stack([bulb + approach, 0.8 * joule / 2.42e6, np.full(n, 0.65)])
        approach = np.full(n, 12.0 if start is None else 36.0)
        x = best = plain(approach) if start is None else np.array(start)
        least, step, share = np.full(n, np.inf), np.zeros_like(x), np.ones(n)
        move = np.array([1e-3, 1e-7, 1e-4])
        # Every state four times, as it is and with each of its three unknowns moved a little: one call for all.
        moved = np.concatenate([np.zeros((3, 1)), np.diag(move)], axis=1).repeat(n, axis=1)
        four = [np.tile(a, 4) for a in (joule, air_k, humid)]
        for _ in range(200):
            f = self.miss(np.tile(x, 4) + moved, *four).reshape(3, 4, n)
            sound = np.isfinite(f).all(axis=(0, 1))
            f = np.where(sound, f, 0.0)
            here = f[:, 0]
            far = np.where(sound, np.abs(here).max(axis=0), np.inf)
            # Only a step that makes the misses smaller is taken. Another one is halved, and so is one into air that no law can describe.
            nearer = (far < least) | (far < 1e-8)
            best, least = np.where(nearer, x, best), np.where(nearer, far, least)
            if least.max() < 1e-8:  # the search for the air's temperature inside ends at about 1e-9
                return best
            slope = np.stack([(f[:, j + 1] - here) / move[j] for j in range(3)], axis=1)
            slope[:, :, ~nearer] = np.eye(3)[:, :, None]
            newton = np.linalg.solve(slope.transpose(2, 0, 1), here.T[:, :, None])[:, :, 0].T
            cut = np.minimum(1.0, np.array([4.0, 0.01, 0.2])[:, None] / np.maximum(np.abs(newton), 1e-300)).min(axis=0)
            step, share = np.where(nearer, cut * newton, step), np.where(nearer, 1.0, share / 2)
            ahead = best - share * step
            x = np.stack([np.maximum(ahead[0], bulb + 1e-3), np.clip(ahead[1], 0, 0.1), np.clip(ahead[2], 0.05, 5)])
            # Water that starts too far above the wet bulb makes hot damp air run away on its climb. A state that is stuck begins again three times nearer to it.
            stuck = (share < 1e-3) & (least >= 1e-8)
            approach = np.where(stuck, approach / 3, approach)
            x, best = (np.where(stuck, plain(approach), now) for now in (x, best))
            least, step, share = np.where(stuck, np.inf, least), np.where(stuck, 0.0, step), np.where(stuck, 1.0, share)
        raise ValueError("not settled")


def at_opole(area, number):
    load = WATER / area
    height = OPOLE["height_factor"] * (area / np.pi) ** OPOLE["height_exponent"]
    # The paper gives water in tonnes an hour everywhere, and this formula names no unit.
    resistance = OPOLE["resistance_constant"] + OPOLE["resistance_factor"] * (OPOLE["resistance_base"] + OPOLE["resistance_per_load"] * 3.6 * load)
    return Tower(height, resistance, load, number)


def designers(relative, air_c, zone, reading):
    """The cooled water by the designers' formula, C. As it is printed it holds the square of the humidity twice. `mended` takes the second for the square of
    the air's temperature."""
    c, twice = (lambda name: OPOLE[f"cooled_{name}"]), relative if reading == "printed" else air_c
    return (c("constant") + c("water") * WATER_T + c("water_squared") * WATER_T**2 + c("humidity") * relative + c("humidity_squared") * relative**2
            + c("air") * air_c + c("squared_again") * twice**2 + c("zone") * zone + c("zone_squared") * zone**2 + c("water_humidity") * WATER_T * relative
            + c("water_air") * WATER_T * air_c + c("water_zone") * WATER_T * zone + c("humidity_air") * relative * air_c + c("humidity_zone") * relative * zone
            + c("air_zone") * air_c * zone)


def grid():
    least, most = OPOLE["zone_low"], OPOLE["zone_high"]
    states = [(h, a, z) for a in (5.0, 10.0, 20.0, 30.0) for h in (50.0, 70.0, 90.0) for z in (least, 8.0, min(12.0, most))]
    return (np.array(column) for column in zip(*states))


def sizes(x):
    """Area in m2 and the number of the fill, in logarithms far from zero, because the search's small steps are shares of these."""
    return np.exp(x[0]), np.exp(x[1]) / 1000


def set_on(reading, area, number):
    """Area and number of the tower that comes nearest to the designers' cooled water, and by how many K it misses it. The search begins at `area` and `number`."""
    relative, air_c, zone = grid()
    wanted = designers(relative, air_c, zone, reading)
    joule, near = ct.liquid(wanted + zone + ZERO) - ct.liquid(wanted + ZERO), [None]

    def far(x):
        try:
            near[0] = at_opole(*sizes(x)).run(joule, air_c + ZERO, relative / 100, near[0])
            return near[0][0] - ZERO - wanted
        except ValueError:
            return np.full(len(wanted), 50.0)

    found = least_squares(far, np.log((area, 1000 * number)), bounds=np.log(((2000, 250), (32000, 7400))), x_scale=0.1, diff_step=1e-4, xtol=1e-9, ftol=1e-11)
    return *sizes(found.x), np.sqrt(np.mean(found.fun**2))


def heat(half_mw, warm_c):
    """W from the condenser of one unit. The condensate leaves as warm as the steam."""
    steam = OPOLE["steam_per_power"] * half_mw + OPOLE["steam_constant"]
    steam_c = warm_c + (OPOLE["above_low"] + OPOLE["above_high"]) / 2
    enthalpy = OPOLE["enthalpy_constant"] - OPOLE["enthalpy_per_steam"] * steam + OPOLE["enthalpy_per_kelvin"] * steam_c
    return steam / 3.6 * (1e3 * enthalpy - ct.liquid(steam_c + ZERO))


def classes(area, number):
    """The numbers of the table, for all twelve classes at once."""
    air_c, power = (np.array([c[name] for c in CLASSES]) for name in ("air", "power"))
    relative = np.full(12, OPOLE["humidity"] / 100)
    tower, warm, near = at_opole(area, number), np.full(12, 30.0), None
    for _ in range(60):
        joule = heat(power / 2, warm) / WATER
        near = cold, lost, ratio = tower.run(joule, air_c + ZERO, relative, near)
        new = water_with(ct.liquid(cold) + joule, warm)
        if np.abs(new - warm).max() < 1e-7:
            break
        warm = new
    else:
        raise ValueError("the circle through the condenser does not settle")
    # The authors' balance: the air leaves saturated at the mean of the warm and the cooled water.
    steam = relative * ct.saturated(air_c + ZERO)[0]
    humid, leaves_k = ct.RATIO * steam / (PASCAL - steam), (warm + cold + ZERO) / 2
    full = ct.full(leaves_k, PASCAL)
    gains = ct.moist(leaves_k, full, PASCAL) - ct.moist(air_c + ZERO, humid, PASCAL) - (full - humid) * ct.liquid(cold)
    return {
        "lost_t_h": 2 * WATER_T * (lost + DRIFT), "cooled_c": cold - ZERO, "warm_c": warm, "heat_mw": 2e-6 * joule * WATER, "air_to_water": ratio,
        "rival_t_h": 2 * WATER_T * (joule / gains * (full - humid) + DRIFT),
    }


def water_with(joules, near_c):
    """The temperature of liquid water with this heat, C."""
    for _ in range(6):
        near_c = near_c - (ct.liquid(near_c + ZERO) - joules) / 4182.0
    return near_c


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    options = parser.parse_args()
    lines = options.table.read_text(encoding="utf-8").splitlines()
    said = dict(line[2:].split("\t") for line in lines if line.startswith("# ") and "\t" in line)
    rows = list(csv.DictReader([line for line in lines if not line.startswith("#")], delimiter="\t"))
    if [row["class"] for row in rows] != [str(n) for n in range(1, 13)]:
        sys.exit("the table does not hold the twelve classes")
    # The search begins 10 in 100 beside what the table says and has to find the tower by itself. The forecast looked from 2,000 to 32,000 m2.
    area, number, spread = set_on(said["reading"], 1.1 * float(said["area_m2"]), 0.9 * float(said["number"]))
    print(f"area {area:.1f} m2, number {number:.5f}; misses the designers' formula as {said['reading']} by {spread:.3f} K")
    worst, wrong, count = {"share": 0.0, "K": 0.0}, [], 0
    pairs = [("tower area_m2", float(said["area_m2"]), area, "share"), ("tower number", float(said["number"]), number, "share")]
    found = classes(float(said["area_m2"]), float(said["number"]))
    for name, values in found.items():
        kind = "K" if name.endswith("_c") else "share"
        pairs += [(f"class {row['class']} {name}", float(row[name]), value, kind) for row, value in zip(rows, values)]
    for name, told, mine, kind in pairs:
        gap = abs(told - mine) if kind == "K" else abs(told / mine - 1)
        gap = gap if gap == gap else float("inf")
        count += 1
        worst[kind] = max(worst[kind], gap)
        if not gap <= (KELVIN if kind == "K" else SHARE):
            wrong.append(f"{name}: {told} here {mine:.6g}")
    print("\n".join(wrong))
    verdict = "fails" if wrong else "holds"
    print(f"{count} numbers, at most {worst['share']:.1e} of a number (allowed {SHARE}) and {worst['K']:.1e} K (allowed {KELVIN}): second calculation {verdict}")
    return 1 if wrong or not count else 0


if __name__ == "__main__":
    sys.exit(main())
