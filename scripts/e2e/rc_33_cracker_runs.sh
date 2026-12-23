#!/usr/bin/env bash
# RC-33.21: the cracker in Burgas over 35 dated runs, by FORL and by a second calculation, against the plant. Takes about a minute with
# the build.
#
#   rc_33_cracker_runs.sh OUT
#
#   1  scripts/plant/cracker_runs_reference.py works out every run from every other one again without FORL and must find the numbers of
#      tests/fixtures/plant/cracker_runs_reference.tsv (needs NumPy; PYTHON names the interpreter)
#   2  the same script scores them against the plant and against a copy of the run that set the factors, with all variants
#   3  the test plant_cracker_runs runs FORL's card on the same runs and compares it with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds),
#      then one for each number: ts, row, run, quantity, measured, foretold, rival, second, ok. `alone` is the regenerator with the plant's
#      own coke, air and catalyst to oil, `own` is a run foretold by the factors that it set itself. `foretold` is FORL's, `second` the
#      other calculation's; ok means that the two agree. FORL's card finds no beds above 1250 K: there its bed is null. Last comes a line
#      for each verdict: ts, verdict, quantity, foretold, rival, and ok, which means that the model misses by less than the rival or the limit
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the model is
# good: the rule's outcome, which is that the riser does not follow the plant, is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_runs.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cracker_runs_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_cracker_runs", "--", "--nocapture", "--test-threads=1"]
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
for row, run, quantity, *values in numbers:
    measured, foretold, rival, second = (None if v == "-" else float(v) for v in values)
    near = foretold is None or abs(foretold - second) <= (0.3 if quantity == "bed_k" else 0.02)
    log.append({"ts": ts, "row": row, "run": int(run), "quantity": quantity, "measured": measured, "foretold": foretold,
                "rival": rival, "second": second, "ok": near})
    failed = failed or (0 if near else 4)
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for verdict, quantity, foretold, rival in verdicts:
    log.append({"ts": ts, "verdict": verdict, "quantity": quantity, "foretold": float(foretold), "rival": float(rival),
                "ok": float(foretold) < float(rival)})
if (len(numbers), len(verdicts)) != (140, 6):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 140 and 6", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
