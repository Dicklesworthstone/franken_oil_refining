#!/usr/bin/env bash
# RC-33.37: does an air cooler with two fitted numbers foretell two later campaigns? Calculated twice, against 36 measured points that were foretold before
# they were read, against five rivals, and beside nine points that the cooler refuses. The forecast holds. Takes about a minute with the build.
#
#   rc_33_air_cooler.sh OUT
#
#   1  air_cooler_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/air_cooler_reference.py must fit the law and its rivals again and find every number of that table
#      (needs NumPy and SciPy; PYTHON names the interpreter)
#   3  the same script prints the score of every law
#   4  it shows how sure the lead over the best rival is, which was looked at after the answers were known
#   5  the test air_cooler does the sums by itself and compares them with that table and with the rule of the bead
#   6  writes OUT/<host triple>/{digest,second,score,after,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one
#      for each foretold number (ts, case, point, quantity, plant, forecast, second, ok) and one for each verdict (ts, verdict, value). In a number's line
#      `ok` means that both calculations agree within 0.005 K. `plant` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_air_cooler.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "6b25f2b580e2eb38d23af3a65ec60995c70571831961dbd8613b5a0761aec8c7"
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/air_cooler_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "air_cooler", "--", "--nocapture", "--test-threads=1"]
log, failed, lines = [], 0, []
foretold = lambda line: "number " in line and ":" in line
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256(pathlib.Path("tests/fixtures/plant/air_cooler_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{digest}  air_cooler_forecast.tsv\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}  air_cooler_forecast.tsv")
failed = 0 if digest == POSTED else 1
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("after", [*reference, "--after"]), ("test", test)), 2):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if not foretold(line)))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if foretold(line)]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for place, quantity, *cells in numbers:
    case, point = place.split(":")
    values = dict(zip(("plant", "forecast", "second"), map(float, cells), strict=True))
    ok = abs(values["forecast"] - values["second"]) <= 0.005
    log.append({"ts": now(), "case": case, "point": int(point), "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{place} {quantity}: {values['forecast']} and {values['second']}", file=sys.stderr)
        failed = failed or 6
for name, *cells in verdicts:
    log.append({"ts": now(), "verdict": name, "value": [float(cell) for cell in cells]})
if (len(numbers), len(verdicts)) != (45, 11):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 45 and 11", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
