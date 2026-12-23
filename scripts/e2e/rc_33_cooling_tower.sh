#!/usr/bin/env bash
# RC-33.34 and RC-33.35: does a cooling tower's cold water follow from the weather? Calculated twice, against 114 measured points that were foretold
# before they were read, against 22 of a later campaign that were foretold too, and against four simpler rules that know as much. The first forecast
# holds and the second fails. Takes about a minute with the build.
#
#   rc_33_cooling_tower.sh OUT
#
#   1  cooling_tower_forecast.tsv and cooling_tower_later_forecast.tsv in tests/fixtures/plant must have the digests that were posted on the beads before
#      the answers were read
#   2  scripts/plant/cooling_tower_reference.py must find every number of those tables again from the posted constants
#      (needs NumPy and SciPy; PYTHON names the interpreter)
#   3  the same script fits the tower and its rivals again to the sixteen points of the fit
#   4  it prints the score of every law
#   5  the test cooling_tower does the sums by itself and compares them with those tables and with the rule of the beads
#   6  writes OUT/<host triple>/{digest,second,fit,score,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one
#      for each foretold number (ts, case, point, quantity, plant, forecast, second, ok) and one for each verdict (ts, verdict, value). In a number's
#      line `ok` means that both calculations agree within 0.005 K or 0.1 l/h. `plant` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cooling_tower.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = {
    "cooling_tower_forecast.tsv": "571065123b71d6413e3af3550699be81c1561e5edd53a314549754f00c240440",
    "cooling_tower_later_forecast.tsv": "9dd12c0b86f04e56ee311225039797c9952d1f92d526869d95a6520fb142de15",
}
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cooling_tower_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "cooling_tower", "--", "--nocapture", "--test-threads=1"]
log, failed, lines = [], 0, []
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digests = {name: hashlib.sha256(pathlib.Path("tests/fixtures/plant", name).read_bytes()).hexdigest() for name in POSTED}
same = digests == POSTED
(out / "digest.txt").write_text("".join(f"{digest}  {name}\n" for name, digest in digests.items()))
log.append({"ts": now(), "step": 1, "check": "digest", "ok": same, "seconds": 0.0})
print(f"1 digest {'ok' if same else 'FAILED'}")
print("\n".join(f"    {digest}  {name}" for name, digest in digests.items()))
failed = 0 if same else 1
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("fit", [*reference, "--fit"]), ("score", [*reference, "--score"]), ("test", test)), 2):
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
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for case, point, quantity, *cells in numbers:
    values = dict(zip(("plant", "forecast", "second"), map(float, cells), strict=True))
    ok = abs(values["forecast"] - values["second"]) <= {"cold": 0.005, "consumed": 0.1}[quantity]
    log.append({"ts": now(), "case": case, "point": int(point), "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{case} {point} {quantity}: {values['forecast']} and {values['second']}", file=sys.stderr)
        failed = failed or 6
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (310, 37):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 310 and 37", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
