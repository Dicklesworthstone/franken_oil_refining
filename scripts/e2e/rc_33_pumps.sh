#!/usr/bin/env bash
# RC-33.75: pumps lift FORL's liquids to the pressures that its units need. Takes a few minutes.
#
#   rc_33_pumps.sh OUT [DAY]
#
#   1  the test pumps holds the best efficiency of real pumps, the power on their meters and the loads of designed power plants against what was foretold,
#      compares every pump with the second calculation's table tests/fixtures/plant/pumps_reference.tsv, closes the books of the usual hour, and refuses
#      what cannot be
#   2  scripts/plant/pumps_reference.py calculates that table again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one efficiency is wrong by a millionth
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds every balance
#      of the pumps in it, and the levels of docs/twin.md
#   5  pumps_reference.py calculates the pumps of all hours of that day, and every number is within 1 in 10^4
#   6  check_state.py must refuse the same day with a pump whose shaft gives a little more than its liquid needs
#   7  pumps_reference.py must refuse the day's first hour with a pump that takes 1 in 1,000 more power
#   8  writes OUT/<host triple>/{test,second,state,day}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. What the real pumps
# say of the regulation's efficiencies stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_pumps.sh OUT [DAY]" >&2; exit 1; }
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


NAMES = ["beside_the_rival", "best_efficiency", "loads_as_printed", "loads_mended", "power_at_the_wires", "second", "seven_stages"]
done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "pumps", "--", "--nocapture"])
(out / "test.txt").write_text(done.stdout)
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
names = sorted(words[0] for words in verdicts)
numbers = sum("number " in line and "verdict" not in line for line in done.stdout.splitlines())
good = done.returncode == 0 and names == NAMES
tell(1, "test", good, seconds, f"{numbers} numbers compared, verdicts on {', '.join(names)}", done.stderr)

# Not in isolated mode: it takes the figures and the water from others beside it.
script = [sys.executable, "-B", "scripts/plant/pumps_reference.py"]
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
    table = pathlib.Path("tests/fixtures/plant/pumps_reference.tsv").read_text(encoding="utf-8").splitlines()
    (folder / "table.tsv").write_text(changed(table, "pump/kasompe-1\tbest_efficiency\t", factor=1.000001, column=2), encoding="utf-8")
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
    faults = {"pumps": ("0\tPUMPS/diesels\tshaft_power\t", 1.0001)}
    for check, (start, factor) in faults.items():
        (folder / f"{check}.tsv").write_text(changed(lines, start, factor), encoding="utf-8")
    head = [line for line in lines if not line[:1].isdigit() or line.startswith("0\t")]
    (folder / "more.tsv").write_text(changed(head, "0\tPUMPS/feed-water\tpower\t", 1.001), encoding="utf-8")
    whole = pool.submit(state, day)
    wrong = {check: pool.submit(state, folder / f"{check}.tsv") for check in faults}
    hours, more = (pool.submit(run, [*script, "--day", str(path)]) for path in (day, folder / "more.tsv"))

    done, took = tables[0].result()
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, took, last(done), done.stdout + done.stderr)
    done, took = tables[1].result()
    tell(3, "second-fault", done.returncode == 1 and "pump/kasompe-1 best_efficiency" in done.stdout, took, last(done), done.stdout + done.stderr)

    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    good = done.returncode == 0 and set(faults) <= rows.keys()
    counted = f"pumps: {rows['pumps']['balances']} balances, {rows['pumps']['largest_gap']:.1e}"
    tell(4, "state", good, round(seconds + took, 1), counted, done.stdout + done.stderr)

    done, took = hours.result()
    (out / "day.txt").write_text(done.stdout)
    counted = "; ".join(line for line in done.stdout.splitlines() if line.startswith(("24 hours", "at most")))
    good = done.returncode == 0 and "second calculation holds" in done.stdout and "24 hours" in counted
    tell(5, "day", good, took, counted, done.stdout + done.stderr)

    found, took = {}, 0.0
    for check, one in wrong.items():
        done, seconds = one.result()
        took += seconds
        found[check] = done.returncode == 1 and [r["check"] for r in map(json.loads, done.stdout.splitlines()) if not r["ok"]]
    good = all(found[check] and check in found[check] for check in found)
    tell(6, "state-fault", good, round(took, 1), "; ".join(f"{check}: refused by {names}" for check, names in found.items()))
    done, took = more.result()
    tell(7, "day-fault", done.returncode == 1 and "PUMPS/feed-water power" in done.stdout, took, last(done), done.stdout + done.stderr)

log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
