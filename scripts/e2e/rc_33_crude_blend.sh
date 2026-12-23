#!/usr/bin/env bash
# RC-33.24: is the sulfur of a real vacuum gas oil foretold from the day's crude blend? Calculated twice, against the plant and two rivals.
# Takes less than a minute with the build.
#
#   rc_33_crude_blend.sh OUT
#
#   1  scripts/plant/crude_blend_reference.py blends the cuts of each day and must find the numbers of
#      tests/fixtures/plant/crude_blend_reference.tsv (needs NumPy; PYTHON names the interpreter)
#   2  the same script prints the verdicts, all 24 days and the variants
#   3  the test plant_crude_blend does the same sums by itself and compares them with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds),
#      two for each measurement (ts, day, quantity, measured, foretold, rival, second, ok) and one for each verdict (ts, verdict, foretold,
#      rival, copy, ok). `rival` is the whole blend's sulfur times the first day's ratio. In a day's line ok means that both calculations
#      agree; in a verdict's line that the forecast is nearer than both rivals
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecast is
# good: that the ratio is nearer is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_blend.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/crude_blend_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_crude_blend", "--", "--nocapture", "--test-threads=1"]
log, failed = [], 0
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
for day, quantity, *cells in numbers:
    measured, foretold, rival, second = map(float, cells)
    ok = abs(foretold - second) <= 0.00011
    log.append({"ts": ts, "day": int(day), "quantity": quantity, "measured": measured, "foretold": foretold, "rival": rival, "second": second, "ok": ok})
    if not ok:
        print(f"day {day}: {foretold} and {second}", file=sys.stderr)
        failed = failed or 4
for name, *cells in verdicts:
    foretold, rival, copy = map(float, cells)
    log.append({"ts": ts, "verdict": name, "foretold": foretold, "rival": rival, "copy": copy, "ok": foretold < min(rival, copy)})
if (len(numbers), len(verdicts)) != (48, 2):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 48 and 2", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
