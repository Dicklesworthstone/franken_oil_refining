"""FORL's numbers for the twelve classes of Opole, by the stamped rule of RC-33.79. Reads no covered column: the program stops if one is there.

settings80.tsv: name <tab> number, what the rule allows to be opened. classes80.tsv: air's temperature, power, wind class.
Usage: forecast80.py SCRIPTS SETTINGS CLASSES OUT.tsv"""
import csv
import sys
import time
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares

settings, classes, out = sys.argv[2:5]
sys.argv = sys.argv[:2]
from great80 import Tower, ct

START = time.time()
ZERO, NATURAL, INDUCED = 273.15, 0.00088e-2, 0.020e-2
EXPONENT = 0.7607  # Almeria's fill, RC-33.34
s = {row[0]: float(row[1]) for row in csv.reader(open(settings, encoding="utf-8"), delimiter="\t") if row and not row[0].startswith("#")}
rows = [row for row in csv.reader(open(classes, encoding="utf-8"), delimiter="\t") if row and not row[0].startswith("#")]
assert len(rows) == 12 and all(len(row) == 3 for row in rows), "twelve classes with air, power and wind, and nothing else"
air_c, power, wind = np.array([float(r[0]) for r in rows]), np.array([float(r[1]) for r in rows]), np.array([int(r[2]) for r in rows])
humid = np.full(12, s["humidity"] / 100)
P = ct.SEA_LEVEL * (1 - s["station_m"] / ct.FOOT / ct.FIGURES["air/nws", "pressure_altitude"]) ** (1 / ct.FIGURES["air/nws", "pressure_exponent"])
WATER_T = (s["water_low"] + s["water_high"]) / 2  # t/h through one tower
WATER = WATER_T / 3.6


def designers(water_t, phi, air, zone, reading):
    """The paper's formula (18) for the cooled water, C. reading: `printed` with humidity squared twice, `mended` with the air's temperature squared."""
    c = lambda n: s[f"f{n}"]
    twice = phi if reading == "printed" else air
    return (c(0) + c(1) * water_t**2 + c(2) * water_t + c(3) * phi + c(4) * phi**2 + c(5) * air + c(6) * twice**2 + c(7) * zone + c(8) * zone**2
            + c(9) * water_t * phi + c(10) * water_t * air + c(11) * water_t * zone + c(12) * phi * air + c(13) * phi * zone + c(14) * air * zone)


def tower(area, number, unit="t/h"):
    load = WATER / area
    heavy = load * 3.6 if unit == "t/h" else load
    height = s["he_a"] * (area / np.pi) ** s["he_n"]
    return Tower(height, s["z_a"] + s["z_b"] * (s["z_c"] + s["z_d"] * heavy), load, (number, EXPONENT), P)


def joule_of(zone, cold_c):
    """Heat for each kilogram that warms water from cold_c by zone."""
    return ct.liquid(cold_c + zone + ZERO) - ct.liquid(cold_c + ZERO)


least, most = s["zone_low"], s["zone_high"]
grid = [(a, h, z) for a in (5.0, 10.0, 20.0, 30.0) for h in (50.0, 70.0, 90.0) for z in (least, 8.0, min(12.0, most))]
ga, gh, gz = (np.array(c) for c in zip(*grid))
bulbs = ct.wet_bulb(ga + ZERO, ct.RATIO * gh / 100 * ct.saturated(ga + ZERO)[0] / (P - gh / 100 * ct.saturated(ga + ZERO)[0]), P) - ZERO
passes = {}
for reading in ("printed", "mended"):
    cold = designers(WATER_T, gh, ga, gz, reading)
    cube = cold.reshape(4, 3, 3)
    above, grows = bool((cold >= bulbs).all()), bool((np.diff(cube, axis=0) > 0).all())
    passes[reading] = above and grows
    print(f"designers' formula as {reading}: never colder than the wet bulb {above}, warmer with the air in every step {grows}; {cold.min():.2f} to {cold.max():.2f} C, "
          f"least above the wet bulb {np.min(cold - bulbs):+.2f} K")
READINGS = [name for name in passes if passes[name]] or list(passes)


def sizes(x):
    """Area in m2 and the number of the fill. In logarithms far from zero, because the search's small steps are shares of these."""
    return np.exp(x[0]), np.exp(x[1]) / 1000


def fitted(unit, reading):
    table, near = designers(WATER_T, gh, ga, gz, reading), [None]

    def far(x):
        try:
            found = tower(*sizes(x), unit).run(joule_of(gz, table), ga + ZERO, gh / 100, start=near[0])
            near[0] = found["state"]
            return found["cold"] - ZERO - table
        except ValueError:  # no such tower can run: a miss that sends the search back
            return np.full(len(table), 50.0)

    # From 2,000 to 32,000 m2 and from 0.25 to 7.4: far wider than any tower.
    found = least_squares(far, np.log((8000, 1500)), bounds=np.log(((2000, 250), (32000, 7400))), x_scale=0.1, diff_step=1e-4, xtol=1e-9, ftol=1e-11)
    square = found.jac.T @ found.jac
    # A table that no tower makes leaves nothing to tell area and number by. Its reading loses by its miss.
    link = np.linalg.inv(square) if np.linalg.cond(square) < 1e12 else np.full((2, 2), np.nan)
    spread = np.sqrt(np.mean(found.fun**2))
    area, number = sizes(found.x)
    print(f"set on the designers as {reading} ({unit}): area {area:.1f} m2, number {number:.5f}, misses the formula by {spread:.3f} K, at most {np.abs(found.fun).max():.3f} K; "
          f"one spread moves the area by {100 * spread * link[0, 0]**0.5:.1f} and the number by {100 * spread * link[1, 1]**0.5:.1f} in 100, linked {link[0, 1] / (link[0, 0] * link[1, 1])**0.5:+.3f}")
    return area, number, found.x, link * spread**2, spread


def heat_of(half_mw, warm_c):
    """W that the condenser of one unit gives, with the condensate at the steam's temperature."""
    steam = s["steam_slope"] * half_mw + s["steam_const"]  # t/h
    kelvin_c = warm_c + (s["above_low"] + s["above_high"]) / 2
    enthalpy = s["i_const"] - s["i_flow"] * steam + s["i_temp"] * kelvin_c  # kJ/kg
    return steam / 3.6 * (enthalpy * 1e3 - ct.liquid(kelvin_c + ZERO))


def forecast(area, number, unit="t/h", half=power / 2, air=air_c, damp=humid, drift=NATURAL, towers=2):
    one = tower(area, number, unit)
    warm = np.full(len(half), 30.0)
    for _ in range(60):
        joule = heat_of(half, warm) / WATER
        got = one.run(joule, air + ZERO, damp)
        new = got["cold"] - ZERO + joule / 4182.0
        # The warm water that holds this much more than the cooled one.
        for _ in range(4):
            new = new - (ct.liquid(new + ZERO) - ct.liquid(got["cold"]) - joule) / 4182.0
        if np.abs(new - warm).max() < 1e-7:
            break
        warm = new
    else:
        raise SystemExit("the condenser's circle does not settle")
    lost = towers * WATER_T * (got["lost"] + drift)
    return {"cold": got["cold"] - ZERO, "warm": warm, "lost": lost, "each": lost / power, "zone": warm - got["cold"] + ZERO, "heat": joule * WATER * towers / 1e6,
            "ratio": got["ratio"], "speed": got["speed"], "pull": got["pull"], "joule": joule}


def rival(joule, warm, cold, air, damp, drift=NATURAL):
    """The authors' balance: the air leaves saturated at the mean of the warm and the cooled water. t/h from both towers."""
    steam = damp * ct.saturated(air + ZERO)[0]
    w_in = ct.RATIO * steam / (P - steam)
    out = (warm + cold) / 2 + ZERO
    w_out = ct.full(out, P)
    # Water that evaporates leaves the stream; the rest gives its heat.
    gain = ct.moist(out, w_out, P) - ct.moist(air + ZERO, w_in, P) - (w_out - w_in) * ct.liquid(cold + ZERO)
    return 2 * WATER_T * (joule / gain * (w_out - w_in) + drift)


tried = {name: fitted("t/h", name) for name in passes}
READING = min(READINGS, key=lambda name: tried[name][4])
print("reading taken:", READING)
area, number, x, spread, _ = tried[READING]
main = forecast(area, number)
own = rival(main["joule"], main["warm"], main["cold"], air_c, humid)
formula = designers(WATER_T, humid * 100, air_c, main["zone"], READING)
thumb = 2 * WATER_T * main["zone"] * 1.8 * 0.0008
print(f"\nwater {WATER_T:.0f} t/h, pressure {P:.0f} Pa, height {tower(area, number).height:.1f} m, resistance {tower(area, number).resistance:.2f}")
print("air C  power MW wind | heat MW  zone K outside | cooled C formula C | lost t/h  t/MWh | rival t/h | thumb t/h | air/water  m/s   Pa")
for i in range(12):
    outside = not least <= main["zone"][i] <= most
    print(f"{air_c[i]:6.3f} {power[i]:8.3f} {wind[i]:2d} | {main['heat'][i]:7.1f} {main['zone'][i]:6.2f} {'yes' if outside else 'no ':>3} | {main['cold'][i]:6.3f} {formula[i]:6.3f} | "
          f"{main['lost'][i]:8.2f} {main['each'][i]:6.4f} | {own[i]:8.2f} | {thumb[i]:8.2f} | {main['ratio'][i]:.4f} {main['speed'][i]:.3f} {main['pull'][i]:.1f}")

told = {"induced draft's drift": dict(drift=INDUCED), "the quoted drift": dict(drift=s["drift_quoted"] / 100), "no drift": dict(drift=0.0),
        "air at the low end of its band": dict(air=np.maximum(air_c - s["air_band"], 0.1)), "air at the high end": dict(air=air_c + s["air_band"]),
        "humidity low": dict(damp=humid - s["humidity_band"] / 100), "humidity high": dict(damp=humid + s["humidity_band"] / 100)}
for name, how in told.items():
    other = forecast(area, number, **how)
    print(f"told {name}: loss moves by {100 * (other['lost'] / main['lost'] - 1).min():+.2f} to {100 * (other['lost'] / main['lost'] - 1).max():+.2f} in 100, water by {np.min(other['cold'] - main['cold']):+.2f} to {np.max(other['cold'] - main['cold']):+.2f} K")
parts = [forecast(area, number, half=power * share, towers=1)["lost"] for share in (0.4, 0.6)]
uneven = 100 * (sum(parts) / main["lost"] - 1)
print(f"told 40 and 60 in 100 of the power: loss moves by {uneven.min():+.2f} to {uneven.max():+.2f} in 100")
valley = np.linalg.eigh(spread)
way = valley[1][:, 1] * valley[0][1] ** 0.5
for sign in (-1, 1):
    end = sizes(x + sign * way)
    other = forecast(*end)
    print(f"told one end of what area and number can move together ({end[0]:.0f} m2, {end[1]:.4f}): loss {100 * (other['lost'] / main['lost'] - 1).min():+.2f} to {100 * (other['lost'] / main['lost'] - 1).max():+.2f} in 100, water {np.min(other['cold'] - main['cold']):+.2f} to {np.max(other['cold'] - main['cold']):+.2f} K")
kilo = fitted("kg/s", READING)
other = forecast(kilo[0], kilo[1], "kg/s")
print(f"told kilograms a second in the resistance: loss {100 * (other['lost'] / main['lost'] - 1).min():+.2f} to {100 * (other['lost'] / main['lost'] - 1).max():+.2f} in 100, water {np.min(other['cold'] - main['cold']):+.2f} to {np.max(other['cold'] - main['cold']):+.2f} K")
with open(out, "x", encoding="utf-8") as f:
    f.write("air_c\tpower_mw\twind\tlost_t_h\tlost_t_mwh\tcooled_c\twarm_c\trival_t_h\tformula_c\theat_mw\tzone_k\tair_to_water\n")
    for i in range(12):
        f.write("\t".join([rows[i][0], rows[i][1], rows[i][2], f"{main['lost'][i]:.2f}", f"{main['each'][i]:.4f}", f"{main['cold'][i]:.3f}", f"{main['warm'][i]:.3f}", f"{own[i]:.2f}",
                           f"{formula[i]:.3f}", f"{main['heat'][i]:.2f}", f"{main['zone'][i]:.3f}", f"{main['ratio'][i]:.4f}"]) + "\n")
print(f"{time.time() - START:.0f} s; ENDED")
