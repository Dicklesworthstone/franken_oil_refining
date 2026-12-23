#!/usr/bin/env bash
# RC-33.22: does the cracker in Burgas follow its plant once a run has also set its heat and its gas? By FORL and by a second calculation,
# against the plant and two rivals. Takes about a minute with the build.
#
#   rc_33_cracker_follows.sh OUT
#
#   1  scripts/plant/cracker_follows_reference.py sets four factors on each run, foretells the other 34 without FORL, and must find the
#      numbers of tests/fixtures/plant/cracker_follows_reference.tsv (needs NumPy; PYTHON names the interpreter)
#   2  the same script scores them against the plant and both rivals, with all variants
#   3  the test plant_cracker_follows runs FORL's card on the same 1,190 pairs and compares it with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds),
#      one for each factor that a run sets (ts, run, factor, value), and one for each verdict: ts, quantity, foretold, rival, second, wins, ok.
#      `foretold` is the typical miss of FORL's card, `rival` that of a copy, `second` that of a copy that knows the feed, and `wins` counts the
#      setting runs that beat both; ok means that the card misses by less than both
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the model is
# good: the rule's outcome, which is that a copy that knows the feed is better, is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_follows.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cracker_follows_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_cracker_follows", "--", "--nocapture", "--test-threads=1"]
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
    print("\n".join("    " + line for line in lines if "factor " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
factors = [line.split("factor ", 1)[1].split() for line in lines if "factor " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
log += [{"ts": ts, "run": int(run), "factor": name, "value": float(value)} for run, name, value in factors]
for quantity, *numbers, wins in verdicts:
    foretold, rival, second = map(float, numbers)
    log.append({"ts": ts, "quantity": quantity, "foretold": foretold, "rival": rival, "second": second, "wins": int(wins),
                "ok": foretold < min(rival, second)})
if (len(factors), len(verdicts)) != (140, 5):
    print(f"{len(factors)} factors and {len(verdicts)} verdicts instead of 140 and 5", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
