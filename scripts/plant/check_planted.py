"""Does every reference script refuse its own table when one number in it is NaN? Every comparison with a NaN is false, so `if gap > limit` lets it through.

    python3 -B scripts/plant/check_planted.py [--jobs N] [NAME...]

Each script `NAME_reference.py` gets a copy of the repository's scripts and tables of its own, with "nan" in the place of one number of each table that it keeps:
once in the first row that has a number, once in the last. `NAME_reference.py --check` must then end with another code than 0. Nothing in the repository changes.
A script that ends because a file or a module is missing in its copy has refused nothing: BROKEN.
Prints a line for each planted table. Exit 0 only if every plant was refused.
"""

import argparse
import concurrent.futures
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS, TABLES = "scripts/plant", "tests/fixtures/plant"
# What the scripts read besides their tables.
RECORDS = ["crates/forl-thermo-bridge/src/sulfur_records.tsv"]
MISSING = ("FileNotFoundError", "ModuleNotFoundError", "ImportError")
# A module that others import. It keeps no table.
KEEPS_NONE = {"staged"}
# Tables that a script keeps under a name that is not its own.
ELSEWHERE = {"drum": ["drum_forecast.tsv", "drum_levels.tsv", "drum_reference.tsv"], "reformer_drum": ["reformer_drum.tsv"],
             "cooling": ["cooling_fans_foretold.tsv"], "draught": ["draught_foretold.tsv"],
             "turbine_seasons": ["turbine_seasons_forecast.tsv", "turbine_seasons_hours.tsv"], "condenser_qinshan": ["condensing_forecast.tsv"]}
NUMBER = re.compile(r"[-+]?\d+(\.\d+)?([eE][-+]?\d+)?")


def keeps(name):
    """The tables that this script writes and checks."""
    if name in ELSEWHERE:
        return ELSEWHERE[name]
    text = (ROOT / SCRIPTS / f"{name}_reference.py").read_text(encoding="utf-8")
    named = set(re.findall(r"[a-z0-9_]+\.tsv", text))
    stem = name.split("_")[0]
    return sorted(table for table in named if table.endswith(("_reference.tsv", "_forecast.tsv")) and table.startswith(stem) and own(name, table))


def own(name, table):
    """Not the table of another script whose name begins alike."""
    kept = table.removesuffix(".tsv").removesuffix("_reference").removesuffix("_forecast")
    others = {path.name.removesuffix("_reference.py") for path in (ROOT / SCRIPTS).glob("*_reference.py")} - {name}
    return kept not in others


def plant(path, last):
    """Puts nan in the place of the last number of the first or last row that has one, and says where."""
    lines = path.read_text(encoding="utf-8").splitlines()
    rows = range(len(lines) - 1, 0, -1) if last else range(1, len(lines))
    # A number with a decimal point before a whole one, which may only count something.
    for i, whole in [(i, False) for i in rows] + [(i, True) for i in rows]:
        cells = lines[i].split("\t")
        for j in range(len(cells) - 1, 0, -1):
            # A cell may hold a list of numbers.
            before, space, was = cells[j].rpartition(" ")
            if NUMBER.fullmatch(was) and (whole or "." in was or "e" in was.lower()):
                cells[j] = f"{before}{space}nan"
                lines[i] = "\t".join(cells)
                path.write_text("\n".join(lines) + "\n", encoding="utf-8")
                return f"row {i + 1}, column {j + 1}, was {was}"
    raise ValueError(f"{path.name} has no number")


def copy_to(folder):
    """All that the scripts need, in a folder of their own."""
    for part in (SCRIPTS, TABLES):
        shutil.copytree(ROOT / part, Path(folder) / part, ignore=shutil.ignore_patterns("__pycache__"))
    for name in RECORDS:
        (Path(folder) / name).parent.mkdir(parents=True)
        shutil.copy(ROOT / name, Path(folder) / name)


def refused(name, table, last):
    began = time.monotonic()
    with tempfile.TemporaryDirectory() as folder:
        copy_to(folder)
        where = plant(Path(folder) / TABLES / table, last)
        alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1", "PYTHONDONTWRITEBYTECODE": "1"}
        done = subprocess.run([sys.executable, "-B", f"{SCRIPTS}/{name}_reference.py", "--check"], cwd=folder, env=alone, capture_output=True, text=True, check=False)
    printed, complained = done.stdout.strip().splitlines(), done.stderr.strip().splitlines()
    broken = done.returncode != 0 and bool(complained) and complained[-1].startswith(MISSING)
    verdict = "PASSED" if done.returncode == 0 else "BROKEN" if broken else "refused"
    said = (complained if broken else printed or complained or ["nothing"])[-1]
    return verdict, name, table, where, done.returncode, round(time.monotonic() - began, 1), said


def main():
    options = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    options.add_argument("--jobs", type=int, default=8)
    options.add_argument("names", nargs="*")
    chosen = options.parse_args()
    names = chosen.names or sorted(path.name.removesuffix("_reference.py") for path in (ROOT / SCRIPTS).glob("*_reference.py"))
    asked, without = [], []
    for name in names:
        tables = keeps(name)
        if not tables and name not in KEEPS_NONE:
            without.append(name)
        asked += [(name, table, last) for table in tables for last in (False, True)]
    verdicts = []
    with concurrent.futures.ThreadPoolExecutor(chosen.jobs) as pool:
        for verdict, name, table, where, code, seconds, said in pool.map(lambda one: refused(*one), asked):
            verdicts.append(verdict)
            print(f"{verdict}\t{name}\t{table}\t{where}\texit {code}\t{seconds} s\t{said[:120]}", flush=True)
    for name in without:
        print(f"NO TABLE\t{name}")
    passed, broken = verdicts.count("PASSED"), verdicts.count("BROKEN")
    print(f"{len(asked)} plants, {passed} of them passed a check that should have refused them, {broken} broken, {len(without)} scripts without a table")
    return int(set(verdicts) != {"refused"} or bool(without))


if __name__ == "__main__":
    sys.exit(main())
