"""Joins the marks of the charts into the one table that FORL reads (FORL_SEASONS), for one stage of RC-33.81.

Usage: table82.py SCRIPTS FOLDER STAGE OUT
SCRIPTS is scripts/plant of the clone, for the heat of water. FOLDER holds FIGURE-MONTH.tsv from read_chart.py for the figures 8 to 16, as far as they are open,
and design.tsv with lines `name<tab>value`. STAGE is
  first   only the settings: water's temperature and steam's flow of both months
  second  January's meters too, and each month's flow of water. Of July only the median of its flow is worked out and printed, nothing else.
  all     July's meters too, for the judgment
"""
import sys
from pathlib import Path

import numpy as np

HOURS = {"january": 638, "july": 744}
METERS = (9, 10, 11, 12, 13, 15, 16)
ZERO = 273.15


def main():
    scripts, folder, stage, out = sys.argv[1], Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4])
    assert stage in ("first", "second", "all")
    sys.path.insert(0, scripts)
    from condenser_service_reference import heat_capacity

    design = dict(line.split("\t") for line in (folder / "design.tsv").read_text(encoding="utf-8").splitlines())
    sets = {name: float(design[name]) for name in ("design_water", "design_cold", "design_steam_temperature", "design_steam")}

    def marks(figure, month):
        rows = np.loadtxt(folder / f"{figure}-{month}.tsv", skiprows=1)
        assert rows.shape == (HOURS[month], 2) and np.array_equal(rows[:, 0], np.arange(1, HOURS[month] + 1)), (figure, month)
        # A chart may count in hundredths.
        return rows[:, 1] * float(design.get(f"scale_{figure}", 1))

    def water(month):
        """The flow of water that takes the month's heat with the month's rise, kg/s: the median of its hours."""
        cold, steam, share, heat = (marks(n, month) for n in (8, 9, 13, 15))
        rise = share * (steam - cold)
        return float(np.median(heat * 1e6 / (heat_capacity(cold + rise / 2 + ZERO) * rise)))

    if stage != "first":
        sets |= {f"{month}_water": water(month) for month in HOURS}
        print("flow of water, kg/s:", ", ".join(f"{month} {sets[f'{month}_water']:.1f}" for month in HOURS))
    lines = [f"# set {name} {value!r}" for name, value in sets.items()]
    lines.append("month\tmark\twater_c\tsteam_t_h\tsteam_c\tdrop_kj_kg\tefficiency\tdryness\teffectiveness\theat_mw\tpower_mw")
    for month, hours in HOURS.items():
        shown = stage == "all" or stage == "second" and month == "january"
        columns = [marks(8, month), marks(14, month)] + [marks(n, month) if shown else None for n in METERS]
        for k in range(hours):
            lines.append("\t".join([month, str(k + 1)] + ["" if column is None else f"{column[k]:.7g}" for column in columns]))
    with open(out, "x", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print("stage", stage, "with", sum(HOURS.values()), "hours")


if __name__ == "__main__":
    main()
