"""What FORL's tail gas unit foretells for the SCOT plants that EPA had tested, from the inputs in tgtu/inputs.md alone. Prints the forecast.

The model has no size: one mole of sulfur an hour gives the same shares as a hundred tons. So all plants get the same numbers.
"""
import itertools
import math
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1] + "/scripts/plant")
import sulfur_reference as claus
import tail_gas_reference as unit

# The hypothetical acid gas of V1 table 3-1. Its half percent of hydrocarbon with M = 30 stands here as methane with the same carbon.
SHARES = {"H2S": 0.899, "CO2": 0.046, "CH4": 0.010, "H2O": 0.050}
SULFUR = 63610.0  # mol/h of hydrogen sulfide, FORL's own plant
BEDS, CONDENSER = (507.15, 483.15), 428.15
PASCAL = (1.20e5, 1.17e5, 1.15e5, 1.12e5, 1.10e5, 1.07e5)
CHAMBER_K, OXYGEN = 813.15, 0.02  # the incinerator: about 540 degC in the reports, and oxygen in its dry gas, set here


def chimney(clean, warm_k):
    """Millionths of sulfur dioxide in the dry gas behind an incinerator that burns methane, as it is and counted back to no oxygen."""
    air_k, ratio = 300.0, claus.INERT
    h, s, o, c, n = claus.count(clean)
    needs = c + s + h / 4 - o / 2

    def flue(fuel):
        want = needs + 2 * fuel
        carbon, nitrogen = c + fuel, n / 2 + want * ratio
        spare = OXYGEN * (carbon + s + nitrogen) / (1 - OXYGEN * (1 + ratio))
        return {"CO2": carbon, "SO2": s, "H2O": h / 2 + 2 * fuel, "N2": nitrogen + spare * ratio, "O2": spare}, want + spare

    def short(fuel):
        gas, oxygen = flue(fuel)
        comes = claus.heat(clean, warm_k) + fuel * claus.heat_of("CH4", air_k) + oxygen * (claus.heat_of("O2", air_k) + ratio * claus.heat_of("N2", air_k))
        return claus.heat(gas, CHAMBER_K) - comes

    fuel = unit.brentq(short, 0.0, sum(clean.values()))
    gas, _ = flue(fuel)
    dry = sum(gas.values()) - gas["H2O"]
    return 1e6 * s / dry, 1e6 * s / (dry - gas["O2"] * (1 + ratio))


def run(solvent, steam, colder):
    """`solvent` over FORL's 2.5 kg/s, `steam` over the Signalta plant's 1.5 lb/gal, `colder`: K by which quench and lean solvent stand below FORL's."""
    acid = {name: SULFUR / SHARES["H2S"] * share for name, share in SHARES.items()}
    of = unit.signalta()
    of["heat"] *= steam
    settings = (507.15, 311.0 - colder, 316.0 - colder, 1.06e5, 1.04e5, 1.03e5, 2.5 * solvent)
    air_j = claus.heat_of("O2", 300.0) + claus.INERT * claus.heat_of("N2", 300.0)
    found, behind, tail, clean = unit.closed(acid, claus.heat(acid, 313.15), air_j, BEDS, CONDENSER, PASCAL, -285000.0, settings, of)
    dry = sum(clean.values()) - clean["H2O"]
    other = clean["COS"] + 2 * clean["CS2"]
    seen, counted = chimney(clean, behind["absorber", "treated_gas_temperature"])
    return {"wet": 1e6 * behind["absorber", "treated_gas.H2S"], "dry": 1e6 * clean["H2S"] / dry, "other_dry": 1e6 * other / dry, "so2_dry": seen, "so2_0": counted, "recovered": 1 - claus.count(clean)[1] / SULFUR}


if __name__ == "__main__":
    told = lambda r: f"H2S {r['wet']:.1f} ppm ({r['dry']:.1f} dry), COS and CS2 {r['other_dry']:.3f} dry; stack SO2 {r['so2_dry']:.1f} ppm dry, {r['so2_0']:.1f} dry at 0% oxygen; recovered {100 * r['recovered']:.3f}%"
    begun = time.time()
    central = run(1.0, 1.0, 0.0)
    print(f"central: {told(central)}", flush=True)
    corners = []
    for solvent, steam, colder in itertools.product((0.7, 2.0), (0.67, 1.0), (6.0, -8.0)):
        try:
            r = run(solvent, steam, colder)
        except AssertionError as error:
            print(f"solvent x{solvent} steam x{steam} {colder:+.0f} K colder: no solution, {str(error)[:70]}", flush=True)
            continue
        corners.append(r)
        print(f"solvent x{solvent} steam x{steam} {colder:+.0f} K colder: {told(r)}", flush=True)
    for name in ("wet", "dry", "so2_dry", "so2_0"):
        low, high = min(r[name] for r in corners), max(r[name] for r in corners)
        print(f"range {name}: {low:.1f} to {high:.1f}, a factor of {high / low:.1f}, middle by logarithms {math.sqrt(low * high):.1f}, central {central[name]:.1f}")
    print(f"{time.time() - begun:.0f} s")
