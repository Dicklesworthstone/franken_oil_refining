#!/usr/bin/env bash
# RC-33.70: FORL's refinery from crude washes its own gas, burns it in eleven heaters and raises steam with the rest. Takes a few minutes.
#
#   rc_33_own_gas.sh OUT [DAY]
#
#   1  the test own_gas closes the books of the wash, the mixed gas, every fire and the boilers, compares the day's first hour with the second calculation's
#      table tests/fixtures/plant/own_gas_reference.tsv, holds the gas against the law, and refuses what cannot be
#   2  scripts/plant/own_gas_reference.py calculates that table again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one temperature is wrong by a thousandth of a kelvin
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds every balance
#      of the gas, the fires and the steam in it, and the levels of docs/twin.md
#   5  own_gas_reference.py calculates all hours of that day, and every number is within 1 in 10^4 or 0.01 K
#   6  check_state.py must refuse the same day with a fire that burns a little more than its part, with more hydrogen sulfide in the gas than the law
#      allows, with steam that nobody made, with sulfur that nobody brought (RC-60), and with sulfur that the unit behind that plant does not let go (RC-68)
#   7  own_gas_reference.py must refuse the day's first hour with a gas that is 0.02 K too warm
#   8  writes OUT/<host triple>/{test,second,state,day}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. No real plant judges here.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_own_gas.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import concurrent.futures, datetime, gzip, json, os, pathlib, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
# Several calculations run side by side, so each keeps to one core.
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1"}


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "own_gas", "--", "--nocapture"])
(out / "test.txt").write_text(done.stdout)
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
names = sorted(words[0] for words in verdicts)
numbers = sum("number " in line and "verdict" not in line for line in done.stdout.splitlines())
good = done.returncode == 0 and names == ["books", "enough", "law", "second"]
tell(1, "test", good, seconds, f"{numbers} numbers compared, verdicts on {', '.join(names)}", done.stderr)

# Not in isolated mode: the script takes the amine's law, the heats and the steam from others beside it.
script = [sys.executable, "-B", "scripts/plant/own_gas_reference.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
state = lambda path: run([sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(path), *beside])
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]


def changed(lines, start, factor=1.0, more=0.0):
    """The lines with the number of the first line that begins so times a factor and a little more."""
    row = next(i for i, line in enumerate(lines) if line.startswith(start))
    cells = lines[row].split("\t")
    cells[3] = repr(float(cells[3]) * factor + more)
    return "\n".join([*lines[:row], "\t".join(cells), *lines[row + 1 :]]) + "\n"


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
    folder = pathlib.Path(folder)
    table = pathlib.Path("tests/fixtures/plant/own_gas_reference.tsv").read_text(encoding="utf-8").splitlines()
    (folder / "table.tsv").write_text(changed(table, "found\tFUELGAS.0\ttemperature\t", more=0.001), encoding="utf-8")
    tables = [pool.submit(run, [*script, "--check"]), pool.submit(run, [*script, "--check", "--table", str(folder / "table.tsv")])]

    day, seconds = folder / "day.tsv", 0.0
    if given:
        raw = pathlib.Path(given).read_bytes()
        day.write_bytes(gzip.decompress(raw) if given.endswith(".gz") else raw)
    else:
        example = ["cargo", "run", "--locked", "-p", "forl-flowsheet", "--example", "crude_state"]
        began = time.monotonic()
        with open(day, "wb") as file:
            made = subprocess.run(example, stdout=file, stderr=subprocess.PIPE)
        seconds = round(time.monotonic() - began, 1)
        if made.returncode:
            print(made.stderr.decode()[-2000:], file=sys.stderr)

    lines = day.read_text(encoding="utf-8").splitlines()
    faults = {
        "burnt": ("0\tTOWER/heater\tfuel_share\t", {"factor": 1.001}),
        "law": ("0\tFUELGAS.0\tamount.H2S\t", {"factor": 50.0}),
        "steam": ("0\tSTEAM/from.boilers\tsteam\t", {"factor": 1.001}),
        "sulfur": ("0\tSULFUR/condenser.2\tsulfur\t", {"factor": 1.0001}),
        "tailgas": ("0\tSULFUR\tclean_gas.H2S\t", {"factor": 1.0001}),
    }
    for check, (start, how) in faults.items():
        (folder / f"{check}.tsv").write_text(changed(lines, start, **how), encoding="utf-8")
    head = [line for line in lines if not line[:1].isdigit() or line.startswith("0\t")]
    (folder / "warm.tsv").write_text(changed(head, "0\tFUELGAS.0\ttemperature\t", more=0.02), encoding="utf-8")
    whole = pool.submit(state, day)
    wrong = {check: pool.submit(state, folder / f"{check}.tsv") for check in faults}
    hours, warm = (pool.submit(run, [*script, "--day", str(path)]) for path in (day, folder / "warm.tsv"))

    done, took = tables[0].result()
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, took, last(done), done.stdout + done.stderr)
    done, took = tables[1].result()
    tell(3, "second-fault", done.returncode == 1 and "1.0e-03 K" in done.stdout, took, last(done), done.stdout + done.stderr)

    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    good = done.returncode == 0 and set(faults) <= rows.keys()
    counted = f"burnt {rows['burnt']['balances']} balances, {rows['burnt']['largest_gap']:.1e}; steam {rows['steam']['balances']}, "
    counted += f"{rows['steam']['largest_gap']:.1e}; law at most {rows['law']['most_ppm']:.3f} and {rows['law']['mean_ppm']:.3f} ppm on average"
    tell(4, "state", good, round(seconds + took, 1), counted, done.stdout + done.stderr)

    done, took = hours.result()
    (out / "day.txt").write_text(done.stdout)
    counted = "; ".join(line for line in done.stdout.splitlines() if line.startswith(("24 hours", "and at most")))
    good = done.returncode == 0 and "second calculation: holds" in done.stdout and "24 hours" in counted
    tell(5, "day", good, took, counted, done.stdout + done.stderr)

    found, took = {}, 0.0
    for check, one in wrong.items():
        done, seconds = one.result()
        took += seconds
        found[check] = done.returncode == 1 and [r["check"] for r in map(json.loads, done.stdout.splitlines()) if not r["ok"]]
    good = all(found[check] and check in found[check] for check in found)
    tell(6, "state-fault", good, round(took, 1), "; ".join(f"{check}: refused by {names}" for check, names in found.items()))
    done, took = warm.result()
    tell(7, "day-fault", done.returncode == 1 and "FUELGAS.0 temperature" in done.stdout, took, last(done), done.stdout + done.stderr)

log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
