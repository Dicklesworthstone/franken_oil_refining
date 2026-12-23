#!/usr/bin/env bash
# RC-33.36: does a steam condenser with nothing fitted foretell a measured one? Calculated twice, against 54 measured points that were foretold before they
# were read, against three rivals, and beside FrankenSim's own laws for film and tube. The forecast fails, and the script passes when it fails by as much
# as the documents say. Takes about a minute with the build.
#
#   rc_33_condenser.sh OUT
#
#   1  condenser_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/condenser_reference.py must find every number of that table again
#      (needs NumPy and SciPy; PYTHON names the interpreter)
#   3  the same script prints the score of every law
#   4  it shows what was tried after the answers were known
#   5  the test condenser does the sums by itself and compares them with that table, with FrankenSim's laws and with the rule of the bead
#   6  writes OUT/<host triple>/{digest,second,score,after,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one
#      for each foretold number (ts, case, point, quantity, plant, forecast, second, ok) and one for each verdict (ts, verdict, value). In a number's line
#      `ok` means that both calculations agree within 0.005 K or 0.2% of the steam. `plant` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_condenser.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "07470a3426de92acb9698f7ada0b77f0782eac7c38275dcc6611f2cf3a8159e1"
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/condenser_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "condenser", "--", "--nocapture", "--test-threads=1"]
log, failed, lines = [], 0, []
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256(pathlib.Path("tests/fixtures/plant/condenser_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{digest}  condenser_forecast.tsv\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}  condenser_forecast.tsv")
failed = 0 if digest == POSTED else 1
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("after", [*reference, "--after"]), ("test", test)), 2):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line and line.count(":") == 1]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for place, quantity, *cells in numbers:
    case, point = place.split(":")
    values = dict(zip(("plant", "forecast", "second"), map(float, cells), strict=True))
    near = {"warm": 0.005, "steam": 0.002 * values["second"]}[quantity]
    ok = abs(values["forecast"] - values["second"]) <= near
    log.append({"ts": now(), "case": case, "point": int(point), "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{place} {quantity}: {values['forecast']} and {values['second']}", file=sys.stderr)
        failed = failed or 6
for name, *cells in verdicts:
    log.append({"ts": now(), "verdict": name, "value": [float(cell) for cell in cells]})
if (len(numbers), len(verdicts)) != (110, 10):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 110 and 10", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
