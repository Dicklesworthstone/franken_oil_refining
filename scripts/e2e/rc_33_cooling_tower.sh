#!/usr/bin/env bash
# RC-33.34: does a cooling tower's cold water follow from the weather? Calculated twice, against 114 measured points that were foretold before they
# were read, and against four simpler rules that know as much. Takes about a minute with the build.
#
#   rc_33_cooling_tower.sh OUT
#
#   1  tests/fixtures/plant/cooling_tower_forecast.tsv must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/cooling_tower_reference.py must find every number of that table again from the posted constants
#      (needs NumPy and SciPy; PYTHON names the interpreter)
#   3  the same script fits the tower and its rivals again to the sixteen points of the fit
#   4  it prints the score of every law
#   5  the test cooling_tower does the sums by itself and compares them with that table and with the rule of the bead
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

POSTED = "571065123b71d6413e3af3550699be81c1561e5edd53a314549754f00c240440"
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cooling_tower_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "cooling_tower", "--", "--nocapture", "--test-threads=1"]
log, failed, lines = [], 0, []
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256(pathlib.Path("tests/fixtures/plant/cooling_tower_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(digest + "\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}")
failed = 0 if digest == POSTED else 1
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
if (len(numbers), len(verdicts)) != (264, 19):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 264 and 19", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
