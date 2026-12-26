"""bandar.py: the activity that each run of Bandar Abbas's diesel unit implies, over that of its first run, with FORL's own law (order 1.4, 11,144.4 K).

The bed is integrated here in plain Python (its warming from the two measured temperatures, like tests/plant_hydrotreater.rs), with nothing taken from FORL
but the numbers in figures.tsv."""
import math
import pathlib

figures = {}
for line in open(pathlib.Path(__file__).resolve().parents[2] / "tests/fixtures/plant/figures.tsv"):
    cells = line.rstrip("\n").split("\t")
    if cells[0] == "hydrotreater/bandar-abbas":
        try:
            figures[cells[1]] = float(cells[2])
        except ValueError:
            pass
f = figures
feed = f["sulfur_in"] * 1e4
ppm = feed / f["sulfur_start"]
end = feed * f["sulfur_end"] / f["sulfur_start"]
warm = (f["temperature_end"] - f["inlet_temperature"]) / (1 - end / feed) / feed
ORDER, ENERGY, MIDDLE = 1.4, 11_144.4, 624.15


def leaves(rate, kelvin, lhsv, start, steps=400):
    s, h = start, 1 / lhsv / steps
    slope = lambda s: -rate * math.exp(ENERGY * (1 / MIDDLE - 1 / (kelvin + warm * (start - s)))) * max(s, 0) ** ORDER
    for _ in range(steps):
        a = slope(s); b = slope(s + h / 2 * a); c = slope(s + h / 2 * b); d = slope(s + h * c)
        s += h / 6 * (a + 2 * b + 2 * c + d)
    return s


def implied(kelvin, lhsv, start, out):
    low, high = 1e-4, 10.0
    for _ in range(60):
        rate = math.sqrt(low * high)
        if leaves(rate, kelvin, lhsv, start) > out:
            low = rate
        else:
            high = rate
    return rate


base = implied(f["inlet_temperature"] + 273.15, f["lhsv"], feed, end)
print(f"first run: in {feed:.0f} ppm, out {end:.0f} ppm; {base / 0.7123:.3f} of the pilot's activity")
for name, start, out, celsius, lhsv in [
    ("340 degC", "sulfur_start_temperature_pair", "sulfur_end_340_degC", 340, f["lhsv"]),
    ("334 degC", "sulfur_start_temperature_pair", "sulfur_end_334_degC", 334, f["lhsv"]),
    ("5.17 MPa", "sulfur_start_pressure_pair", "sulfur_end_5.17_MPa", f["inlet_temperature"], f["lhsv"]),
    ("6.1 MPa", "sulfur_start_pressure_pair", "sulfur_end_6.1_MPa", f["inlet_temperature"], f["lhsv"]),
    ("gas 184", "sulfur_start_gas_pair", "sulfur_end_gas_184", f["inlet_temperature"], f["lhsv"]),
    ("gas 156", "sulfur_start_gas_pair", "sulfur_end_gas_156", f["inlet_temperature"], f["lhsv"]),
    ("LHSV 2.34", "sulfur_start_flow_pair", "sulfur_end_lhsv_2.34", f["inlet_temperature"], 2.34),
    ("LHSV 2.10", "sulfur_start_flow_pair", "sulfur_end_lhsv_2.1", f["inlet_temperature"], 2.10),
]:
    rate = implied(celsius + 273.15, lhsv, ppm * f[start], ppm * f[out])
    print(f"{name:10} in {ppm * f[start]:7.0f}  out {ppm * f[out]:6.0f} ppm   activity over the first run's {rate / base:.2f}")
