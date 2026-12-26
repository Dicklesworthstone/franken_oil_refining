#!/usr/bin/env bash
# RC-33.78: a cooling tower takes the heat of FORL's refinery in a measured day's air, and the fans that were foretold for it. Takes a few minutes.
#
#   rc_33_cooling.sh OUT [DAY]
#
#   1  the test cooling holds the foretold powers against 23 measured states of a pilot plant, 21 designed power plants and a unit designed for Taranto, and
#      closes the books of the refinery's tower in one hour
#   2  scripts/plant/cooling_reference.py finds every foretold power again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one of these powers is wrong by a millionth
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds a taker for all
#      heat, every balance of water and air, and the levels of docs/twin.md
#   5  cooling_reference.py calculates the tower of all hours of that day, and every number is within 1 in 10^3, every temperature within 3 mK
#   6  check_state.py must refuse the same day with a unit whose heat went nowhere, and with a tower that evaporates 1 in 10,000 more
#   7  cooling_reference.py must refuse the day with fans that take 3 in 1,000 more power
#   8  writes OUT/<host triple>/{test,second,state,day}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. What the measured fans say of
# the foretold law stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_cooling.sh OUT [DAY]" >&2; exit 1; }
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


NAMES = ["beside_the_rival", "both_fans", "power_plants", "taranto", "towers_fan"]
done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "cooling", "--", "--nocapture"])
(out / "test.txt").write_text(done.stdout)
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
names = sorted(words[0] for words in verdicts)
states = sum("number almeria-" in line for line in done.stdout.splitlines())
good = done.returncode == 0 and names == NAMES and states == 23
tell(1, "test", good, seconds, f"{states} measured states, verdicts on {', '.join(names)}", done.stderr)

# Not in isolated mode: it takes the tower, the pumps and the figures from others beside it.
script = [sys.executable, "-B", "scripts/plant/cooling_reference.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
state = lambda path: run([sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(path), *beside])
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]


def changed(lines, start, factor, column=3):
    """The lines with the number of the first line that begins so times a factor."""
    row = next(i for i, line in enumerate(lines) if line.startswith(start))
    cells = lines[row].split("\t")
    cells[column] = repr(float(cells[column]) * factor)
    return "\n".join([*lines[:row], "\t".join(cells), *lines[row + 1 :]]) + "\n"


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
    folder = pathlib.Path(folder)
    table = pathlib.Path("tests/fixtures/plant/cooling_fans_foretold.tsv").read_text(encoding="utf-8").splitlines()
    (folder / "table.tsv").write_text(changed(table, "netl-b1a\ttower_fans_kw\t", factor=1.000001, column=2), encoding="utf-8")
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
    faults = {"heat": ("0\tCOOLING/GASPLANT\tcooled\t", 0.9999), "water": ("0\tCOOLING/evaporated\tmass_flow\t", 1.0001)}
    for name, (start, factor) in faults.items():
        (folder / f"{name}.tsv").write_text(changed(lines, start, factor), encoding="utf-8")
    (folder / "more.tsv").write_text(changed(lines, "0\tCOOLING/fans\tpower\t", 1.003), encoding="utf-8")
    whole = pool.submit(state, day)
    wrong = {name: pool.submit(state, folder / f"{name}.tsv") for name in faults}
    hours, more = (pool.submit(run, [*script, "--day", str(path)]) for path in (day, folder / "more.tsv"))

    done, took = tables[0].result()
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, took, last(done), done.stdout + done.stderr)
    done, took = tables[1].result()
    tell(3, "second-fault", done.returncode == 1 and "netl-b1a tower_fans_kw" in done.stdout, took, last(done), done.stdout + done.stderr)

    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    good = done.returncode == 0 and "cooling" in rows
    counted = f"cooling: {rows['cooling']['balances']} balances, {rows['cooling']['largest_gap']:.1e}" if good else "no cooling"
    tell(4, "state", good, round(seconds + took, 1), counted, done.stdout + done.stderr)

    done, took = hours.result()
    (out / "day.txt").write_text(done.stdout)
    counted = "; ".join(line for line in done.stdout.splitlines() if line.startswith(("24 hours", "at most", "hour ")))
    good = done.returncode == 0 and "second calculation holds" in done.stdout and "24 hours" in counted
    tell(5, "day", good, took, counted, done.stdout + done.stderr)

    found, took = {}, 0.0
    for name, one in wrong.items():
        done, seconds = one.result()
        took += seconds
        found[name] = done.returncode == 1 and [r["check"] for r in map(json.loads, done.stdout.splitlines()) if not r["ok"]]
    good = all(names and "cooling" in names for names in found.values())
    tell(6, "state-fault", good, round(took, 1), "; ".join(f"{name}: refused by {names}" for name, names in found.items()))
    done, took = more.result()
    tell(7, "day-fault", done.returncode == 1 and "COOLING/fans power" in done.stdout, took, last(done), done.stdout + done.stderr)

log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
