#!/usr/bin/env bash
# RC-33.30: are the flow, water and carbon dioxide of a refinery heater's flue gas foretold from an analyzed fuel? Calculated twice, against an
# outside laboratory and two rivals. Takes less than a minute with the build.
#
#   rc_33_detroit_heaters.sh OUT
#
#   1  scripts/plant/detroit_heaters_reference.py must find the numbers of tests/fixtures/plant/detroit_heaters_reference.tsv
#      (needs NumPy; PYTHON names the interpreter)
#   2  the same script prints the score, the rivals and the variants
#   3  the test plant_detroit_heaters does the same sums by itself and compares them with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds),
#      one for each judged number (ts, case, quantity, plant, forecast, factors, factors_net, methane, second, ok) and one for each verdict
#      (ts, verdict, value). In a number's line `ok` means that both calculations agree within 0.01%; `plant` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree and the rule gives what
# the documents say.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_detroit_heaters.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/detroit_heaters_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_detroit_heaters", "--", "--nocapture", "--test-threads=1"]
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
    values = dict(zip(("plant", "forecast", "factors", "factors_net", "methane", "second"), map(float, cells), strict=True))
    ok = abs(values["forecast"] / values["second"] - 1) <= 1e-4
    log.append({"ts": ts, "case": case, "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{case} {quantity}: {values['forecast']} and {values['second']}", file=sys.stderr)
        failed = failed or 4
for name, value in verdicts:
    log.append({"ts": ts, "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (9, 34):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 9 and 34", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
