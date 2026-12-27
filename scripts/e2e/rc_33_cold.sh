#!/usr/bin/env bash
# RC-33.83: the loop of propane that takes the cold which cooling water cannot give, and the machines that judge its law. Takes about four minutes.
#
#   rc_33_cold.sh OUT [DAY [YEAR]]
#
#   1  the test cold: the judgment of two measured machines and thirteen from a maker's list as it was foretold, the loop's books, its refusals
#   2  without FORL, needs SciPy: cold_reference.py makes that judgment again and calculates the loop of its table
#   3  it must refuse that table with one number wrong
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds every balance of
#      loop and tower
#   5  cold_reference.py calculates the loop in all hours of that day, from the reformer's outlet on, and cooling_reference.py and pumps_reference.py tower and pumps
#   6  check_state.py must refuse the day with 1 in 10,000 more power for the loop, and cold_reference.py with 3 in 1,000 more
#   7  the example weather_year runs through 2019, unless YEAR names its output (.tsv or .tsv.gz). cold_reference.py closes the loop's books in every hour, and
#      weather_year_reference.py calculates tower, condenser and loop together
#   8  cold_reference.py must refuse the year with 3 in 1,000 more power in one hour
#   9  writes OUT/<host triple>/{test,second,state,day,year}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree and everything is as it was judged.
# Judgments 1, 3 and 5 fail. That stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -ge 1 ] && [ $# -le 3 ] || { echo "usage: rc_33_cold.sh OUT [DAY [YEAR]]" >&2; exit 1; }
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
    return {line.split("verdict ", 1)[1].split()[0].rstrip(":"): line.split("verdict ", 1)[1] for line in text.splitlines() if line.startswith("verdict ")}


def held(judged):
    return {number: words.rsplit(" ", 1)[-1] for number, words in judged.items()}


CARGO = ["--locked", "-p", "forl-flowsheet"]
done, seconds = run(["cargo", "test", *CARGO, "--test", "cold", "--", "--nocapture", "--test-threads=1"])
(out / "test.txt").write_text(done.stdout)
judged = verdicts(done.stdout)
passed = sum(int(line.split(" passed")[0].split()[-1]) for line in done.stdout.splitlines() if line.startswith("test result: ok."))
AS_JUDGED = {"1": "FAILS", "2": "holds", "3": "FAILS", "4": "holds"}
good = done.returncode == 0 and passed == 9 and held(judged) == AS_JUDGED
tell(1, "test", good, seconds, f"{passed} tests; judgment {', '.join(f'{number} {word}' for number, word in sorted(held(judged).items()))}", done.stderr)

# Not in isolated mode: they take water, tower, column and the figures from others beside them.
script = lambda name: [sys.executable, "-B", f"scripts/plant/{name}_reference.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
state = lambda path: run([sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(path), *beside])
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]
number = lambda done, start: next((line.removeprefix("number ") for line in done.stdout.splitlines() if line.startswith(f"number {start}")), "no number")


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


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(6) as pool:
    folder = pathlib.Path(folder)
    lines = pathlib.Path("tests/fixtures/plant/cold_reference.tsv").read_text(encoding="utf-8").splitlines()
    (folder / "table.tsv").write_text(changed(lines, "day\tCOLD/machine\tpower\t", 3, lambda value: value * 1.003), encoding="utf-8")
    second = pool.submit(run, [*script("cold"), "--check"])
    wrong = pool.submit(run, [*script("cold"), "--check", "--table", str(folder / "table.tsv")])

    # One program after the other: the year uses eight threads.
    day, year = folder / "day.tsv", folder / "year.tsv"
    made = example("crude_state", day, given[0])
    lines = day.read_text(encoding="utf-8").splitlines()
    for name, factor in (("watt", 1.0001), ("power", 1.003)):
        (folder / f"{name}.tsv").write_text(changed(lines, "0\tCOLD/machine\tpower\t", 3, lambda value: factor * value), encoding="utf-8")
    whole, watt = pool.submit(state, day), pool.submit(state, folder / "watt.tsv")
    hours = {name: pool.submit(run, [*script(name), "--day", str(day)]) for name in ("cold", "cooling", "pumps")}
    power = pool.submit(run, [*script("cold"), "--day", str(folder / "power.tsv")])

    done, took = second.result()
    (out / "second.txt").write_text(done.stdout)
    again = held(verdicts(done.stdout))
    tell(2, "second", done.returncode == 0 and again == AS_JUDGED | {"5": "FAILS"}, took, last(done), done.stdout + done.stderr)
    judged["5"] = verdicts(done.stdout).get("5", "5 missing")
    done, took = wrong.result()
    tell(3, "fault", done.returncode == 1 and "COLD/machine power" in done.stdout, took, last(done), done.stdout + done.stderr)

    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    good = done.returncode == 0 and {"cold", "cooling"} <= rows.keys()
    counted = "; ".join(f"{name}: {rows[name]['balances']} balances, {rows[name]['largest_gap']:.1e}" for name in ("cold", "cooling")) if good else "no loop"
    tell(4, "state", good, round(made + took, 1), counted, done.stdout + done.stderr)

    texts = []
    for name, one in hours.items():
        done, took = one.result()
        texts.append(f"== {name}\n{done.stdout}")
        good = done.returncode == 0
        if name == "cold":
            of_day = verdicts(done.stdout)
            good = good and held(of_day) == {"6": "holds", "7": "holds"}
            counted = number(done, "the day's books")
        else:
            counted = "; ".join(line for line in done.stdout.splitlines() if line.startswith("24 hours"))
            good = good and "second calculation holds" in counted
        tell(5, f"day-{name}", good, took, counted, done.stdout + done.stderr)
    (out / "day.txt").write_text("\n".join(texts))

    done, took = watt.result()
    names = [row["check"] for row in map(json.loads, done.stdout.splitlines()) if not row["ok"]]
    tell(6, "state-fault", done.returncode == 1 and "cold" in names, took, f"refused by {names}", done.stdout + done.stderr)
    done, took = power.result()
    tell(6, "day-fault", done.returncode == 1 and "COLD/machine power" in done.stdout, took, last(done), done.stdout + done.stderr)

    made = example("weather_year", year, given[1])
    lines = year.read_text(encoding="utf-8").splitlines()
    names = next(line for line in lines if line.startswith("hour\t")).split("\t")
    (folder / "more.tsv").write_text(changed(lines, "2019-07-19T17\t", names.index("propane_machine"), lambda value: 1.003 * value), encoding="utf-8")
    judging, weather, more = (pool.submit(run, [*script(name), "--year", str(path)]) for name, path in (("cold", year), ("weather_year", year), ("cold", folder / "more.tsv")))
    done, took = judging.result()
    texts = [f"== cold\n{done.stdout}"]
    of_year = verdicts(done.stdout)
    judged |= {number: f"{number} the day and the year: {'holds' if held(of_day).get(number) == held(of_year).get(number) == 'holds' else 'FAILS'}" for number in ("6", "7")}
    tell(7, "year", done.returncode == 0 and held(of_year) == {"6": "holds", "7": "holds"}, round(made + took, 1), number(done, "the loop's books"), done.stdout + done.stderr)
    done, took = weather.result()
    texts.append(f"== weather_year\n{done.stdout}")
    # Its judgment 7 fails by the limits of RC-33.82 in the fans' power, as it was judged there, and has to hold by those of RC-33.83.
    known = held(verdicts(done.stdout))
    tell(7, "year-weather", done.returncode == 0 and known.get("83-7") == "holds", took, last(done), done.stdout + done.stderr)
    (out / "year.txt").write_text("\n".join(texts))
    done, took = more.result()
    tell(8, "year-fault", done.returncode == 1 and "FAILS" in done.stdout, took, "3 in 1,000 more power in one hour", done.stdout + done.stderr)

log += [{"ts": now(), "verdict": number, "words": words.split(" ", 1)[-1]} for number, words in sorted(judged.items())]
print("\n".join(f"    {words}" for _, words in sorted(judged.items())))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
