#!/usr/bin/env python3
"""The shift beds, the furnace and the stack of the published refinery's hydrogen plant (RC-33.32), without FORL.

    python3 scripts/plant/hydrogen_plant_reference.py [--check | --score]

The gas that leaves the tubes comes from the second calculation of the tubes (`furnace_reference.tsv`, wall at 840 °C). Three beds shift it at
rest, all its water is drained, and the purifier takes IEAGHG's share of the hydrogen. What it leaves burns under the tubes with
Petrokemija's fuel gas beside it. This is held against the 18 stack tests in Detroit, with the hydrogen, the oxygen and the weather of each day.
`hydrogen_stack_reference.py` has the gas data, the flue gas law and the tests. The rule was written on the bead before the first calculation.

`--score` holds the stack against the laboratory and says why it carries less gas than the chain of RC-33.31, `--check` compares with tests/fixtures/plant/hydrogen_plant_reference.tsv, and without either
that table is written.
"""
import math
import sys
from pathlib import Path

from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import hydrogen_stack_reference as stack
from gaps import greatest  # noqa: E402

PATH = stack.PLANT / "hydrogen_plant_reference.tsv"
GASES = {"CH4": "methane", "CO": "carbon_monoxide", "CO2": "carbon_dioxide", "H2": "hydrogen", "H2O": "water", "N2": "nitrogen"}
SHARE = 0.4767  # as rounded in the network
SLIP = 0.001  # of every other gas, into the hydrogen


def bed(gas, kelvin):
    """The gas behind an adiabatic bed in which only the shift reaction happens and comes to rest, and its temperature."""
    came = stack.heat(gas, kelvin)

    def settled(t):
        k = stack.constant(stack.SHIFT, t)
        off = lambda x: (gas["CO2"] + x) * (gas["H2"] + x) - k * (gas["CO"] - x) * (gas["H2O"] - x)
        x = brentq(off, -min(gas["CO2"], gas["H2"]), min(gas["CO"], gas["H2O"]), xtol=1e-12, rtol=1e-14)
        return stack.add(gas, {"CO": -x, "H2O": -x, "CO2": x, "H2": x})

    t = brentq(lambda t: stack.heat(settled(t), t) - came, 300, 1500, xtol=1e-9)
    return settled(t), t


def shifted(gas):
    beds = []
    for _ in range(3):
        beds.append(bed(beds[-1][0] if beds else gas, stack.netl("shift_inlet_temperature") + stack.ZERO))
    return beds


def beds_of(name, gas):
    beds = shifted(gas)
    last = beds[-1][0]
    rows = [(name, f"bed.{i}:kelvin", t) for i, (_, t) in enumerate(beds, 1)]
    rows += [(name, f"bed.{i}:{g}", n / sum(out.values())) for i, (out, _) in enumerate(beds, 1) for g, n in out.items()]
    dry = sum(last.values()) - last["H2O"]
    return rows + [(name, "converted_percent", 100 * (1 - last["CO"] / gas["CO"])), (name, "steam_to_dry_gas", last["H2O"] / dry)], last


# From Petrokemija's tubes, kmol/h and MW of the whole plant.
TUBES = {r["quantity"]: float(r["value"]) for r in stack.table("furnace_reference.tsv") if (r["case"], r["depth_m"]) == ("tube-840", "10")}
REFORMED = {g: TUBES[g] for g in GASES if g != "N2"}
REFORMED["N2"] = stack.kutina("feed_flow") * (stack.kutina("feed_nitrogen") + stack.kutina("feed_argon_helium")) / 100
NETL_REFORMED = {g: stack.netl("reformed_flow") * stack.netl(f"reformed_{name}") for g, name in GASES.items()}


class Plant:
    """What burns under the tubes, for the hydrogen that the purifier sells."""

    def __init__(self, reformed):
        self.shift, gas = beds_of("network", reformed)
        self.product = stack.RECOVERY * gas["H2"]
        self.off_gas = {g: 0.0 if g == "H2O" else n - (self.product if g == "H2" else SLIP * n) for g, n in gas.items()}
        percent = lambda q: stack.kutina(f"fuel_{q}") / 100
        fuel = {"C2H6": percent("ethane"), "H2": percent("hydrogen"), "CO2": percent("carbon_dioxide"), "N2": percent("nitrogen") + percent("argon_helium")}
        fuel["CH4"] = 1 - sum(fuel.values())
        self.fired = TUBES["megawatt"] * 3.6e6 / SHARE  # J for each mole that kmol/h count
        self.own = stack.net(self.off_gas)
        self.rest = (self.fired - self.own) / stack.net(fuel)
        self.burned = stack.atoms(stack.add(self.off_gas, stack.scaled(fuel, self.rest)))

    def stack(self, oxygen, damp):
        flue = stack.heater.Flue(self.burned, oxygen)
        return flue.dry, flue.moles["H2O"] + flue.air / stack.heater.AIR_O2 * damp, flue.moles["CO2"]


PLANT = Plant(REFORMED)
TESTS = stack.ALL + stack.SECOND


def rows():
    out = beds_of("netl", NETL_REFORMED)[0] + PLANT.shift
    # A tenth of the plant, as in the network.
    out += [("furnace", q, v / 3.6e6 / 10) for q, v in (("fired_mw", PLANT.fired), ("off_gas_mw", PLANT.own), ("natural_gas_mw", PLANT.fired - PLANT.own))]
    out += [("purifier", "hydrogen_kmol_h", PLANT.product / 10)]
    return out + [("stack", f"{t.day}:{q}", v) for t in TESTS for q, v in t.of(PLANT.stack(t.oxygen, t.damp), PLANT.product).items()]


def score():
    rms = lambda v: 100 * math.sqrt(math.fsum(x * x for x in v) / len(v))
    found = {(case, q): v for case, q, v in rows()}
    converted = found["netl", "converted_percent"]
    print(f"NETL's gas: {converted:.2f}% converted, {stack.netl('shift_conversion')} printed; {found['netl', 'steam_to_dry_gas']:.3f} steam for each dry gas, {stack.netl('shift_exit_steam_to_dry_gas')} printed")
    miss, rival = [], []
    for t in TESTS:
        for q, theirs in t.netl().items():
            miss.append(found["stack", f"{t.day}:{q}"] / t.printed[q] - 1)
            rival.append(theirs / t.printed[q] - 1)
            print(f"{t.day:16} {q:15} {t.printed[q]:9.6g} {found['stack', f'{t.day}:{q}']:9.6g} {100 * miss[-1]:+7.2f}% {100 * rival[-1]:+7.2f}%")
    for i, q in enumerate(stack.JUDGED):
        print(f"{q:15} network {rms(miss[i::3]):6.2f}%, NETL {rms(rival[i::3]):6.2f}%")
    held = rms(miss) <= 10 and rms(miss) < rms(rival)
    print(f"verdict: shift {'holds' if abs(converted - stack.netl('shift_conversion')) <= 2 else 'fails'}; stack {rms(miss):.2f}% of at most 10, NETL's scaled stack {rms(rival):.2f}%: {'holds' if held else 'fails'}")


def why():
    """Where the network's dry gas differs from the chain's of RC-33.31, for a mole of hydrogen sold at 3.57% oxygen."""
    chain, flue = stack.LAW, lambda burned: stack.heater.Flue(burned, 0.0357).dry
    came = stack.heat(chain.feed, stack.netl("feed_temperature") + stack.ZERO) + stack.heat({"H2O": stack.STEAM}, stack.netl("steam_temperature") + stack.ZERO)
    warm = chain.duty + came - stack.heat(stack.add(chain.feed, {"H2O": stack.STEAM}), stack.kutina("inlet_temperature"))
    rest = (warm / stack.FURNACE - stack.net(chain.off_gas)) / stack.REFINERY_NET
    warmed = {k: v + rest * stack.refinery_gas.atoms[k] for k, v in stack.atoms(chain.off_gas).items()}
    cases = {
        "the chain of RC-33.31": (chain.duty / chain.product, flue(chain.fuel) / chain.product),
        "the same with its feed as hot as the network's": (warm / chain.product, flue(warmed) / chain.product),
        "the network": (TUBES["megawatt"] * 3.6e6 / PLANT.product, flue(PLANT.burned) / PLANT.product),
    }
    first = cases["the chain of RC-33.31"]
    for name, (duty, dry) in cases.items():
        print(f"{name:47} tubes {duty / 1e3:5.1f} kJ ({100 * (duty / first[0] - 1):+.1f}%), dry flue gas {dry:.3f} mol ({100 * (dry / first[1] - 1):+.1f}%)")


def main():
    if "--score" in sys.argv[1:]:
        score()
        why()
        return 0
    found = rows()
    if "--check" in sys.argv[1:]:
        kept = [tuple(line.split("\t")) for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:2] for k in kept] == [f[:2] for f in found], "other rows than in the file"
        worst = greatest(abs(float(k[2]) - f[2]) / max(abs(f[2]), 1e-3) for k, f in zip(kept, found))
        print(f"{len(found)} numbers, largest difference {worst:.1e}")
        return int(worst > 1e-7)
    PATH.write_text("case\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{v:.10g}\n" for a, b, v in found), encoding="utf-8")
    print(f"wrote {len(found)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
