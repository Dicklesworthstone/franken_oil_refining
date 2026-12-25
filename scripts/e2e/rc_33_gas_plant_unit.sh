#!/usr/bin/env bash
# RC-33.68: the gas plant inside FORL's own refinery, behind its cracker and its coker. Takes a few minutes.
#
#   rc_33_gas_plant_unit.sh OUT [DAY]
#
#   1  the test gas_plant_unit holds the limits of the products, every molecule and every joule, and compares the unit with the second calculation's table
#      tests/fixtures/plant/gas_plant_unit_reference.tsv. The four feeds that it prints must be the table's
#   2  scripts/plant/gas_plant_unit_reference.py calculates the table again from those feeds without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one temperature is wrong by 0.01 K
#   4  the test critical_points holds the law for oil cuts against measured hydrocarbons
#   5  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py finds every balance
#      of the gas plant's stages, streams and substances in it, and the levels of docs/twin.md
#   6  it must refuse the same day with a little hydrogen gone inside the gas plant, and with an LPG that leaves warmer than its condenser
#   7  writes OUT/<host triple>/{test,second,cuts,state}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. No real plant judges here.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_gas_plant_unit.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def tests(crate, name):
    return run(["cargo", "test", "--locked", "-p", crate, "--test", name, "--", "--nocapture", "--test-threads=1"])


table = pathlib.Path("tests/fixtures/plant/gas_plant_unit_reference.tsv").read_text(encoding="utf-8").splitlines()
feeds = {tuple(line.split("\t")[1:4]): float(line.split("\t")[4]) for line in table if line.startswith("feed\t")}

done, seconds = tests("forl-flowsheet", "gas_plant_unit")
(out / "test.txt").write_text(done.stdout)
printed = [line[line.index("feed\t") :].split("\t")[1:] for line in done.stdout.splitlines() if "feed\t" in line]
came = {tuple(row[:3]): float(row[3]) for row in printed}
same = came.keys() == feeds.keys() and all(abs(value / feeds[key] - 1) < 1e-9 for key, value in came.items())
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
good = done.returncode == 0 and same and len(verdicts) == 3
tell(1, "test", good, seconds, f"{len(came)} feeds, {len(verdicts)} verdicts", done.stderr)

# Not in isolated mode: the script takes the equation of state, the column and the gas plant from others beside it.
script = [sys.executable, "-B", "scripts/plant/gas_plant_unit_reference.py", "--check"]
done, seconds = run(script)
(out / "second.txt").write_text(done.stdout)
tell(2, "second", done.returncode == 0, seconds, done.stdout.strip(), done.stderr)

with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    row = next(i for i, line in enumerate(table) if line.startswith("stage\tdesorber.20\ttemperature\t"))
    cells = table[row].split("\t")
    cells[4] = f"{float(cells[4]) + 0.01:.6f}"
    (folder / "table.tsv").write_text("\n".join([*table[:row], "\t".join(cells), *table[row + 1 :]]) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--table", str(folder / "table.tsv")])
    tell(3, "second-fault", done.returncode == 1 and "at stage desorber.20 temperature" in done.stdout, seconds, done.stdout.strip(), done.stderr)

    done, seconds = tests("forl-thermo-bridge", "critical_points")
    (out / "cuts.txt").write_text(done.stdout)
    counted = re.findall(r"(\d+) hydrocarbons", done.stdout)
    tell(4, "cuts", done.returncode == 0 and "test result: ok. 1 passed" in done.stdout, seconds, f"{counted[0] if counted else 'no'} hydrocarbons", done.stderr)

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
    beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
    state = lambda path: run([sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(path), *beside])
    done, more = state(day)
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    ours = [name for name in ("trays", "density", "parted", "joined") if name in rows]
    counted = "; ".join(f"{name} {rows[name]['balances']} balances, {rows[name]['largest_gap']:.1e}" for name in ours)
    tell(5, "state", done.returncode == 0 and len(ours) == 4, round(seconds + more, 1), counted, done.stdout + done.stderr)

    lines = day.read_text(encoding="utf-8").splitlines()
    names = lines[next(i for i, line in enumerate(lines) if not line.startswith("#"))].split("\t")
    at, found, took = names.index("value"), {}, 0.0
    for check, place, factor in (("parted", ("GASPLANT/lean-gas", "amount.H2"), 1.001), ("joined", ("GASPLANT.1", "temperature"), 1.001)):
        row = next(i for i, line in enumerate(lines) if not line.startswith("#") and tuple(line.split("\t")[1:3]) == place)
        cells = lines[row].split("\t")
        cells[at] = repr(float(cells[at]) * factor)
        wrong = folder / f"{check}.tsv"
        wrong.write_text("\n".join([*lines[:row], "\t".join(cells), *lines[row + 1 :]]) + "\n", encoding="utf-8")
        done, seconds = state(wrong)
        took += seconds
        found[check] = done.returncode == 1 and [r["check"] for r in map(json.loads, done.stdout.splitlines()) if not r["ok"]]
    good = all(found[check] and check in found[check] for check in found)
    tell(6, "state-fault", good, round(took, 1), "; ".join(f"{check}: refused by {names}" for check, names in found.items()))

log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
