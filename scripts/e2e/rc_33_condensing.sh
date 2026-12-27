#!/usr/bin/env bash
# RC-33.82: the refinery's own condenser, its law foretold at Qinshan's third plant, and its tower and turbine in every hour of 2019. Takes about four minutes.
#
#   rc_33_condensing.sh OUT [DAY [YEAR]]
#
#   1  the tests condenser_qinshan, condensing and weather_year: the judgment at Qinshan as it was foretold, the books of the usual hour and of every 97th hour
#   2  without FORL, needs SciPy: condenser_qinshan_reference.py finds the stamped forecast again, condensing_reference.py two hours of the day, and
#      weather_year_reference.py every 73rd hour of the year
#   3  each of the three must refuse its table with one number wrong
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds every balance of
#      condenser and tower
#   5  condensing_reference.py, cooling_reference.py and pumps_reference.py calculate condenser, tower and pumps in all hours of that day
#   6  check_state.py must refuse the day with a coefficient 1 in 1,000 too high, and condensing_reference.py with 3 in 1,000 more power
#   7  the example weather_year runs through 2019, unless YEAR names its output (.tsv or .tsv.gz), and weather_year_reference.py counts and judges every hour
#   8  weather_year_reference.py must refuse the year without one of its hours, and with one hour's water under its wet bulb
#   9  writes OUT/<host triple>/{test,second,state,day,year}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree and everything is as it was judged.
# Judgments 2 and 3 at Qinshan fail, and by the letter of the rule judgment 7 does in the fans' power. That stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -ge 1 ] && [ $# -le 3 ] || { echo "usage: rc_33_condensing.sh OUT [DAY [YEAR]]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" "${3:-}" <<'EOF'
import concurrent.futures, datetime, gzip, json, os, pathlib, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2:4]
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
    print(f"{step} {check:<18}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def verdicts(text):
    """Number and words of the lines that judge."""
    return {line.split("verdict ", 1)[1].split()[0]: line.split("verdict ", 1)[1] for line in text.splitlines() if "verdict " in line}


CARGO = ["--locked", "-p", "forl-flowsheet"]
TESTS = ["condenser_qinshan", "condensing", "weather_year"]
done, seconds = run(["cargo", "test", *CARGO, *(word for name in TESTS for word in ("--test", name)), "--", "--nocapture", "--test-threads=1"])
(out / "test.txt").write_text(done.stdout)
judged = verdicts(done.stdout)
passed = sum(int(line.split(" passed")[0].split()[-1]) for line in done.stdout.splitlines() if line.startswith("test result: ok."))
words = {number: words.rsplit(" ", 1)[-1] for number, words in judged.items()}
good = done.returncode == 0 and passed == 11 and words == {"1": "holds", "2": "FAILS", "3": "FAILS"}
tell(1, "test", good, seconds, f"{passed} tests; judgment {', '.join(f'{number} {word}' for number, word in words.items())}", done.stderr)

# Not in isolated mode: they take water, tower, tubes and the figures from others beside them.
script = lambda name: [sys.executable, "-B", f"scripts/plant/{name}_reference.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
state = lambda path: run([sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(path), *beside])
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]
TABLES = {
    # Each with the line, its column and the factor of the planted fault, and what the refusal has to name.
    "condenser_qinshan": ("condensing_forecast.tsv", "second/forl\tpressure\t", 2, 1.00001, "second/forl pressure"),
    "condensing": ("condensing_reference.tsv", "0\tTURBINE/part.3\tpower\t", 3, 1.002, "TURBINE/part.3 power"),
    "weather_year": ("weather_year_reference.tsv", "2019-07-19T17\tanswered\t", 5, 1.002, "2019-07-19T17: last_part"),
}


def changed(lines, start, column, change):
    """The lines with another number in this column of the first line that begins so."""
    row = next(i for i, line in enumerate(lines) if line.startswith(start))
    cells = lines[row].split("\t")
    cells[column] = repr(change(float(cells[column])))
    return "\n".join([*lines[:row], "\t".join(cells), *lines[row + 1 :]]) + "\n"


def example(name, path, chosen):
    """The output of an example, or a file that was given. Seconds."""
    if chosen:
        raw = pathlib.Path(chosen).read_bytes()
        path.write_bytes(gzip.decompress(raw) if chosen.endswith(".gz") else raw)
        return 0.0
    began = time.monotonic()
    with open(path, "wb") as file:
        made = subprocess.run(["cargo", "run", "--release", *CARGO, "--example", name], stdout=file, stderr=subprocess.PIPE)
    if made.returncode:
        print(made.stderr.decode()[-2000:], file=sys.stderr)
    return round(time.monotonic() - began, 1)


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(5) as pool:
    folder = pathlib.Path(folder)
    second, wrong = {}, {}
    for name, (table, start, column, factor, _) in TABLES.items():
        lines = pathlib.Path("tests/fixtures/plant", table).read_text(encoding="utf-8").splitlines()
        (folder / table).write_text(changed(lines, start, column, lambda value: value * factor), encoding="utf-8")
        second[name] = pool.submit(run, [*script(name), "--check"])
        wrong[name] = pool.submit(run, [*script(name), "--check", "--table", str(folder / table)])

    # One program after the other: the year uses eight threads.
    day, year = folder / "day.tsv", folder / "year.tsv"
    made = example("crude_state", day, given[0])
    lines = day.read_text(encoding="utf-8").splitlines()
    (folder / "tubes.tsv").write_text(changed(lines, "0\tTURBINE/condenser\tcoefficient\t", 3, lambda value: 1.001 * value), encoding="utf-8")
    (folder / "power.tsv").write_text(changed(lines, "0\tTURBINE/part.3\tpower\t", 3, lambda value: 1.003 * value), encoding="utf-8")
    whole, tubes = pool.submit(state, day), pool.submit(state, folder / "tubes.tsv")
    hours = {name: pool.submit(run, [*script(name), "--day", str(day)]) for name in ("condensing", "cooling", "pumps")}
    power = pool.submit(run, [*script("condensing"), "--day", str(folder / "power.tsv")])

    texts = []
    for name, one in second.items():
        done, took = one.result()
        texts.append(f"== {name}\n{done.stdout}")
        tell(2, f"second-{name.split('_')[-1]}", done.returncode == 0, took, last(done), done.stdout + done.stderr)
    (out / "second.txt").write_text("\n".join(texts))
    for name, one in wrong.items():
        done, took = one.result()
        tell(3, f"fault-{name.split('_')[-1]}", done.returncode == 1 and TABLES[name][4] in done.stdout, took, last(done), done.stdout + done.stderr)

    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    good = done.returncode == 0 and {"condenser", "cooling"} <= rows.keys()
    counted = "; ".join(f"{name}: {rows[name]['balances']} balances, {rows[name]['largest_gap']:.1e}" for name in ("condenser", "cooling")) if good else "no condenser"
    tell(4, "state", good, round(made + took, 1), counted, done.stdout + done.stderr)

    texts = []
    for name, one in hours.items():
        done, took = one.result()
        texts.append(f"== {name}\n{done.stdout}")
        counted = "; ".join(line for line in done.stdout.splitlines() if line.startswith("24 hours"))
        tell(5, f"day-{name}", done.returncode == 0 and "second calculation holds" in counted, took, counted, done.stdout + done.stderr)
    (out / "day.txt").write_text("\n".join(texts))

    done, took = tubes.result()
    names = [row["check"] for row in map(json.loads, done.stdout.splitlines()) if not row["ok"]]
    tell(6, "state-fault", done.returncode == 1 and "condenser" in names, took, f"refused by {names}", done.stdout + done.stderr)
    done, took = power.result()
    tell(6, "day-fault", done.returncode == 1 and "TURBINE/part.3 power" in done.stdout, took, last(done), done.stdout + done.stderr)

    made = example("weather_year", year, given[1])
    lines = year.read_text(encoding="utf-8").splitlines()
    (folder / "less.tsv").write_text("\n".join(line for line in lines if not line.startswith("2019-07-01T00\t")) + "\n", encoding="utf-8")
    (folder / "cold.tsv").write_text(changed(lines, "2019-07-01T01\t", 2, lambda value: value - 12.0), encoding="utf-8")
    judging, less, cold = (pool.submit(run, [*script("weather_year"), "--year", str(path)]) for path in (year, folder / "less.tsv", folder / "cold.tsv"))
    done, took = judging.result()
    (out / "year.txt").write_text(done.stdout)
    of_year = verdicts(done.stdout)
    judged |= of_year
    # Judgment 7 fails in the fans' power by the limits of this rule, as it was judged. RC-33.83 allows the fans more, and by its limits, 83-7, the year holds.
    stands = {"4": "holds", "5": "holds", "6": "holds", "7": "FAILS", "83-7": "holds"}
    good = done.returncode == 0 and {number: words.rsplit(" ", 1)[-1] for number, words in of_year.items()} == stands
    counted = next((line.removeprefix("number ") for line in done.stdout.splitlines() if line.startswith("number hours of 2019")), "no hours")
    tell(7, "year", good, round(made + took, 1), f"{counted}; {last(done)}", done.stdout + done.stderr)
    done, took = less.result()
    tell(8, "year-less", done.returncode == 1 and "verdict 5 every hour counted once: FAILS" in done.stdout, took, "an hour is missing", done.stdout + done.stderr)
    done, took = cold.result()
    tell(8, "year-cold", done.returncode == 1 and "verdict 6 the year behaves: FAILS" in done.stdout, took, "water under the wet bulb", done.stdout + done.stderr)

log += [{"ts": now(), "verdict": number, "words": words.split(" ", 1)[1]} for number, words in sorted(judged.items())]
print("\n".join(f"    {words}" for _, words in sorted(judged.items())))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
