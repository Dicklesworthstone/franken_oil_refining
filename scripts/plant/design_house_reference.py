#!/usr/bin/env python3
"""The net heat of the fuel that five of FORL's units burn for a tonne of feed, worked out without FORL (RC-33.71).

    python3 scripts/plant/design_house_reference.py [--check]             the numbers in design_house_reference.tsv come out again
    python3 scripts/plant/design_house_reference.py --write DAY.tsv[.gz]  write that table; the feeds are those of the day's first hour

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints. From it come only the masses that go into the five units. What each heater burns,
and how much water its flame makes, `own_gas_reference.py` works out again from its own table, which belongs to the same hour. A flame's water stays vapor
here, so its heat of condensing at 25 °C goes off the gross heat. FORL takes that heat from its two records of water, this script too, but reads them itself.
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import own_gas_reference as own
from gaps import greatest  # noqa: E402

PATH = own.PLANT / "design_house_reference.tsv"
GCAL, HOUR = 4.1868e9, 3600.0
CLOSE = 1e-4  # as the bead's fourth judgment has it
# The unit, what it is fed in the day's file, and its heaters. The reformer's naphtha is counted without the gas that comes back to it.
UNITS = {
    "crude unit": ("feed.crude", ("TOWER/heater",)),
    "vacuum unit": ("TOWER.6", ("VACUUM/heater",)),
    "reformer": ("DEHEXANIZER.0", tuple(f"REFORMER/heater.{i}" for i in own.FOUR)),
    "gas oil hydrotreater": ("DIESELS.0", ("HYDROTREATER/heater",)),
    "coker": ("VACUUM.4", ("COKER/heater",)),
}


def fires():
    """What `own_gas_reference.py` finds for the first hour, from the numbers that came in there."""
    atoms, oils, came = {}, {}, {}
    for row in own.table("own_gas_reference.tsv"):
        role, place, quantity = row["role"], row["place"], row["quantity"]
        if role == "component":
            atoms[place] = {a.split(":")[0]: int(a.split(":")[1]) for a in quantity.split()}
        elif role == "oil":
            oils[place] = tuple(None if v == "-" else float(v) for v in quantity.split())
        elif role == "came":
            came[place, quantity] = float(row["value"])
    return own.work_out(own.Hour(came), atoms, oils, own.Wash())


def work_out(feeds):
    """Gcal for a tonne of feed. `feeds` has kg/s."""
    condensed = own.of_record(own.RECORDS["H2O"], own.STANDARD) - own.liquid_water(own.STANDARD)
    burned, found = fires(), {}
    for unit, (_, heaters) in UNITS.items():
        net = sum(burned[place, "gross_heat"] - burned[place, "flue_gas.H2O"] * condensed for place in heaters)
        found[unit] = net / GCAL / (feeds[unit] * HOUR / 1000)
    return found


def write(path):
    _, _, hours = own.read(path, 1)
    feeds = {unit: hours[0][stream, "mass_flow"] for unit, (stream, _) in UNITS.items()}
    found = work_out(feeds)
    lines = ["unit\tfeed_kg_s\tnet_gcal_t"] + [f"{unit}\t{feeds[unit]!r}\t{found[unit]:.10g}" for unit in UNITS]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
    return 0


def check(path):
    rows = {row["unit"]: row for row in own.table(path.absolute())}
    found = work_out({unit: float(row["feed_kg_s"]) for unit, row in rows.items()})
    gaps = [abs(found[unit] / float(rows[unit]["net_gcal_t"]) - 1) for unit in UNITS]
    print(f"{len(gaps)} numbers, at most {max(gaps):.1e} of a number from the table's")
    return int(len(rows) != len(UNITS) or greatest(gaps) > 1e-7)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--write", type=Path, metavar="DAY")
    choice.add_argument("--check", action="store_true")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    return write(asked.write) if asked.write else check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
