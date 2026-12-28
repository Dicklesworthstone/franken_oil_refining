"""The refinery's balance at its border over a day before RC-33.89, line by line, and whether it misses by the sum of the gaps that have a name.
Everything in MW, out less in. Usage: old_border.py SCRIPTS DAY"""
import collections
import sys

sys.path.insert(0, sys.argv[1])
import own_gas_reference as own
import pumps_reference as pumps
import steam_turbine_reference as turbine

atoms, oils, ends = {}, {}, []
hours = collections.defaultdict(lambda: collections.defaultdict(dict))
with open(sys.argv[2], encoding="utf-8") as text:
    for line in text:
        c = line.rstrip("\n").split("\t")
        if line.startswith("# connect"):
            ends.append((c[1], c[2], c[3]))
        elif c[0] == "# component":
            atoms[c[1]] = {a.split(":")[0]: int(a.split(":")[1]) for a in c[2].split()}
        elif len(c) == 7 and c[0].isdigit() and c[3]:
            hours[int(c[0]) // 3600][c[1]][c[2]] = float(c[3])
feeds, products = [s for s, a, _ in ends if a == "-"], [s for s, _, b in ends if b == "-"]
wet, M = (lambda k: float(own.amine.water(k)[1])) if sys.argv[3:] == ["--sr1"] else pumps.water_j_kg, own.STEAM / 1000  # J/kg of boiling water; kg/mol
FED, MAKE_UP, AIR, PIPE = 398.45, 288.15, 293.15, 301.0
LIQUID = -285828.46 / M - wet(298.15)  # so that liquid water has the ledger's zero
SHARE = 0.37 / 77.24
high = turbine.at(3951325.0, 643.15)
boiling = wet(turbine.boils(3951325.0))
A = (-0.703029, 108.4773, -42.52157, 5.862788, 0.678565)
methane = lambda k: (lambda t: A[0] * t + A[1] * t**2 / 2 + A[2] * t**3 / 3 + A[3] * t**4 / 4 - A[4] / t)(k / 1000) * 1e3
worst, shares, free, boiler_pumps, lines = 0.0, [], [], [], []
heat = own.Heat(atoms, {}, own.RECORDS)
PURE = lambda rows, water: {q[7:]: v for q, v in rows.items() if q.startswith("amount.") and v and (water or q != "amount.H2O")}
heat_of = lambda rows, kelvin, water: heat.gas(PURE(rows, water), kelvin) / 3.6e9
gas_exact = lambda rows: heat_of(rows, rows["temperature"], False) - heat_of(rows, PIPE, False)


def furnace_gross(got):
    burned = {}
    for name in ("feed.furnace-gas", "PURIFIER.1", "PURGE.1"):
        for g, mol in PURE(got[name], True).items():
            burned[g] = burned.get(g, 0.0) + mol
    return own.gross(heat, burned, {}, {})[0] / 3.6e9


for hour, got in sorted(hours.items()):
    of = lambda n, q: got[n].get(q, 0.0)
    H = lambda n: of(n, "enthalpy") / 3.6e9
    net = sum(H(n) for n in products) - sum(H(n) for n in feeds)
    books = sum(v["heat"] for n, v in got.items() if "/" not in n and "." not in n and "heat" in v) / 3.6e9
    # what the streams bring over the real border: gas from its pipe, air from outside, water from the main
    gas = sum(v for q, v in got["feed.natural-gas-and-steam"].items() if q.startswith("amount.") and q != "amount.H2O") * (methane(773.0) - methane(PIPE)) / 3.6e9
    blower = of("MACHINES/air-blower.1", "power") / 1e6
    air = of("feed.cracker-air", "mass_flow") * 1.0
    steam_in = {u: (H(f"feed.{n}"), of(f"STEAM/to.{u}", "steam")) for u, n in (("TOWER", "tower-steam"), ("VACUUM", "vacuum-steam"), ("CRACKER", "cracker-steam"))}
    process = sum(of(f"STEAM/to.{u}", "steam") for u in ("TOWER", "VACUUM", "CRACKER", "SMR")) / 3600
    made = sum(of(f"STEAM/from.{n}", "steam") for n in ("cracker", "furnace", "boilers")) / 3600
    let = made * SHARE / (1 - SHARE)
    walls = sum(v["wall_loss"] for v in got.values() if "wall_loss" in v) / 3.6e9
    sold = of("TURBINE", "power_after_cold") / 1e6
    motors = sum(v["power"] - v["shaft_power"] for v in got.values() if "shaft_power" in v) / 1e6
    shafts = sum(v["shaft_power"] for v in got.values() if "shaft_power" in v) / 1e6
    fans = of("COOLING/fans", "power") / 1e6
    tower = of("COOLING", "cooled") / 1e6
    # the two circuits that have a gap of their own, each from its own rows
    names = [n for n in got if "reboiler_temperature" in got[n]]
    back = sum(of(n, "steam") / 3600 * wet(of(n, "reboiler_temperature") + 15) for n in names)
    turned = of("TURBINE/condenser", "condensate")
    condenser = got["TURBINE/condenser"]
    condensate = turned * condenser["specific_enthalpy"] - condenser["heat_into_water"]  # by the condenser's own law of water
    water = ((made + let) * wet(FED) - back - condensate - (process + let) * wet(MAKE_UP)) / 1e6
    superheat = sum(of(f"STEAM/to.{u}", "superheat") for u in ("TOWER", "VACUUM", "CRACKER", "SMR")) / 3.6e9
    nobody = (of("DEHEXANIZER/feed", "heat") + of("STABILIZER/feed", "heat") + of("PSA", "heat")) / 3.6e9
    # the balance: every line from its own rows
    steam_j = sum(j for j, _ in steam_in.values())
    smr = of("STEAM/to.SMR", "steam")
    k = got["feed.natural-gas-and-steam"]
    air_net = H("feed.cracker-air")
    furnace_walls = 0.02 * furnace_gross(got)
    water_in = (process + let) * (LIQUID + wet(MAKE_UP)) / 1e6
    let_out = let * (LIQUID + boiling) / 1e6
    smr_j = H("feed.natural-gas-and-steam") - heat_of(k, PIPE, False)  # the steam and the warming of the gas together
    blow = heat_of(got["feed.cracker-air"], of("feed.cracker-air", "temperature"), True) - heat_of(got["feed.cracker-air"], AIR, True)
    into = sum(H(n) for n in feeds) - steam_j - smr_j - blow + water_in
    smoke_k = own.said("cracker/trecate", "boiler_outlet_temperature") + 273.15  # behind the cracker's boiler
    cooler = heat_of(got["CRACKER.3"], of("CRACKER.3", "temperature"), True) - heat_of(got["CRACKER.3"], smoke_k, True)
    out = sum(H(n) for n in products) - cooler + walls + furnace_walls + tower + sold + motors + fans + let_out
    warm = sum(v["fuel_warmth"] for v in got.values() if "fuel_warmth" in v) / 3.6e9
    machines = of("MACHINES", "power") / 1e6
    named = {"water": water, "superheat": superheat, "feeds": nobody, "gas": gas_exact(k), "air": blow - blower, "shafts": -shafts, "fuel": -warm,
             "machines": of("COOLING/MACHINES", "cooled") / 1e6 - (machines - blower)}
    apart = {}
    # Each from the stream's temperature and its main's pressure alone, and never from the row that says how much superheat it got: so a wrong superheat shows.
    for u, n in (("TOWER", "tower-steam"), ("VACUUM", "vacuum-steam"), ("CRACKER", "cracker-steam"), ("SMR", None)):
        kg = of(f"STEAM/to.{u}", "steam")
        kelvin = of(f"feed.{n}" if n else "feed.natural-gas-and-steam", "temperature")
        law = turbine.at(of(f"STEAM/to.{u}", "main_pressure"), kelvin).heat
        book = H(f"feed.{n}") * 3.6e9 if n else H("feed.natural-gas-and-steam") * 3.6e9 - heat_of(k, of("feed.natural-gas-and-steam", "temperature"), False) * 3.6e9
        apart[u] = (book - kg * (LIQUID + law)) / 3.6e9
    named |= {f"records {u}": mw for u, mw in apart.items()}
    two = sum(apart.values())
    miss = out - into
    rest = miss - sum(named.values())
    worst = max(worst, abs(rest))
    free.append(water + superheat + nobody + named["gas"] + named["air"])
    boiler_pumps.append(sum(of(f"PUMPS/{n}", "shaft_power") for n in ("feed-water", "condensate")) / 1e6)
    lines.append(named)
    shares.append(two / (sum(v['gross_heat'] for v in got.values() if 'gross_heat' in v) / 3.6e9))
    if hour in (0, 11, 23):
        print(f"hour {hour}: misses {miss:.6f}; named {({a: round(b, 4) for a, b in named.items()})} together {sum(named.values()):.6f}; rest {rest:.6f}")
    if hour < 0:
        print(f"hour {hour}: products less feeds {net:.6f}, units' books {books:.6f}, walls {walls:.4f}, tower {tower:.4f}, sold {sold:.4f}, motors {motors:.4f}, shafts {shafts:.4f}, fans {fans:.4f}")
        print(f"   water {water:.4f} superheat {superheat:.4f} feeds {nobody:.4f} gas {gas:.4f} let out {let:.4f} kg/s, made {made:.4f}, process {process:.4f}")
print("records of steam, share of the fires' heat: %.5f to %.5f" % (min(shares), max(shares)))
print("heat from nowhere, MW: hour 0 %.3f, over the day %.3f to %.3f, mean %.3f" % (free[0], min(free), max(free), sum(free) / len(free)))
print("shafts of feed water's and condensate's pumps, MW: %.4f, %.4f to %.4f" % (boiler_pumps[0], min(boiler_pumps), max(boiler_pumps)))
for name in lines[0]:
    print("  ", name, "%.3f (%.3f to %.3f)" % (lines[0][name], min(l[name] for l in lines), max(l[name] for l in lines)))
print("largest rest", worst, "MW;", len(feeds), "feeds", len(products), "products")
