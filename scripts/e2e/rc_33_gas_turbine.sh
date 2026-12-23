#!/usr/bin/env bash
# RC-33.39: does a gas turbine with two fitted numbers foretell two later years? Calculated twice, against 1,455 measured hours that were foretold before
# they were read, and against four rivals. The forecast fails: the exhaust of 2014 is missed by 5.001 K where 5 K were allowed. Takes about two minutes
# with the build.
#
#   rc_33_gas_turbine.sh OUT
#
#   1  gas_turbine_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/gas_turbine_reference.py must fit the law and its rivals again and find every number of that table (needs NumPy; PYTHON names the
#      interpreter)
#   3  the same script prints the score of every law
#   4  it shows when the machine changed, which was looked at after the answers were known
#   5  it takes FrankenSim's gas records instead of NASA's, for FORL has those
#   6  the test gas_turbine does the sums by itself and compares them with that table and with the rule of the bead
#   7  writes OUT/<host triple>/{digest,second,score,after,same,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), two for
#      every 25th of the foretold hours (ts, year, row, quantity, plant, posted, forl, second, ok) and one for each verdict (ts, verdict, value). In a
#      number's line `ok` means that FORL and the second calculation agree within 0.001 when both have FrankenSim's records. `posted` was calculated with
#      NASA's. `plant` beside `posted` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_gas_turbine.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "f2e04a71635c655cbe85818dad5ce93c1198daaaa485cdc58f12a209c888de06"
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/gas_turbine_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "gas_turbine", "--", "--nocapture", "--test-threads=1"]
log, failed, lines, same = [], 0, [], {}
foretold = lambda line: ("number " in line or line.startswith("same ")) and ":" in line
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256(pathlib.Path("tests/fixtures/plant/gas_turbine_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{digest}  gas_turbine_forecast.tsv\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}  gas_turbine_forecast.tsv")
failed = 0 if digest == POSTED else 1
steps = (("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("after", [*reference, "--after"]), ("same", [*reference, "--same-records"]), ("test", test))
running = [(name, time.monotonic(), subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)) for name, command in steps]
for step, (name, began, process) in enumerate(running, 2):
    stdout, stderr = process.communicate()
    (out / f"{name}.txt").write_text(stdout)
    lines = [line for line in stdout.splitlines() if line.strip()]
    ok = process.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if not foretold(line)))
    if name == "same":
        for place, *pair in (line.split()[1:] for line in lines if foretold(line)):
            same.update(zip(((place, "exhaust_c"), (place, "yield_mwh")), map(float, pair), strict=True))
    if not ok:
        print(stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if foretold(line)]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for place, quantity, *cells in numbers:
    year, row = map(int, place.split(":"))
    values = dict(zip(("plant", "forl", "posted"), map(float, cells), strict=True))
    values["second"] = same.get((place, quantity), float("nan"))
    ok = abs(values["forl"] - values["second"]) <= 0.001
    log.append({"ts": now(), "year": year, "row": row, "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{place} {quantity}: {values['forl']} and {values['second']}", file=sys.stderr)
        failed = failed or 7
for name, *cells in verdicts:
    log.append({"ts": now(), "verdict": name, "value": [float(cell) for cell in cells]})
if (len(numbers), len(verdicts)) != (118, 24):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 118 and 24", file=sys.stderr)
    failed = failed or 7
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
