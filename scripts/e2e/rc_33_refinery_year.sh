#!/usr/bin/env bash
# RC-33.27: is a refinery's year foretold from the crude that it bought? Calculated twice, against the plant and two rivals.
# Takes less than a minute with the build.
#
#   rc_33_refinery_year.sh OUT
#
#   1  scripts/plant/refinery_year_reference.py must find the numbers of tests/fixtures/plant/refinery_year_reference.tsv
#      (needs NumPy; PYTHON names the interpreter)
#   2  the same script prints the verdict, the variants and the other refineries
#   3  the test plant_refinery_year does the same sums by itself and compares them with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds),
#      one for each stream (ts, case, quantity, plant, law, alike, habit, second, ok) and one for each verdict (ts, verdict, value).
#      In a stream's line `ok` means that both calculations agree; `plant` beside `law` shows how far the forecast is off
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecast
# is good: that the forecast is worse than both rivals is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_refinery_year.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, math, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/refinery_year_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_refinery_year", "--", "--nocapture", "--test-threads=1"]
log, failed, lines = [], 0, []
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("test", test)), 1):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    ts = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    log.append({"ts": ts, "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for case, quantity, *cells in numbers:
    values = dict(zip(("plant", "law", "alike", "habit", "second"), map(float, cells), strict=True))
    ok = abs(values["law"] - values["second"]) <= 0.00011
    log.append({"ts": ts, "case": case, "quantity": quantity, **{k: None if math.isnan(v) else v for k, v in values.items()}, "ok": ok})
    if not ok:
        print(f"{case} {quantity}: {values['law']} and {values['second']}", file=sys.stderr)
        failed = failed or 4
for name, value in verdicts:
    log.append({"ts": ts, "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (29, 16):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 29 and 16", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
