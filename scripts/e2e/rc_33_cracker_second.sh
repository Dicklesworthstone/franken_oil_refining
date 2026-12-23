#!/usr/bin/env bash
# RC-33.17: the cracker at a second plant, by FORL and by a second calculation, against the plant. Takes about a minute with the build.
#
#   rc_33_cracker_second.sh OUT
#
#   1  scripts/plant/cracker_second_reference.py works out riser, circulation, bed and yields again without FORL and must find the
#      numbers of tests/fixtures/plant/cracker_second_reference.tsv (needs SciPy; PYTHON names the interpreter)
#   2  the same script scores them against the plant and against a copy of the first plant
#   3  the test plant_cracker_second runs FORL's card on the same plant and compares it with that table and with the rule of the bead
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds) and
#      then one for each number: ts, burn, row, quantity, measured, foretold, rival, second, ok. `second` is SciPy's. `foretold` is FORL's; ok
#      means that the two agree. FORL's card refuses beds above 1250 K and has no burn with both carbon monoxide and oxygen: there its
#      bed is null, and its yields are those of its riser at SciPy's bed and circulation
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the model is
# good: the rule's outcome, which is that the first plant's factors do not carry over, is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_second.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cracker_second_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_cracker_second", "--", "--nocapture", "--test-threads=1"]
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
    print("\n".join("    " + line for line in lines))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
for burn, row, quantity, *values in numbers:
    measured, foretold, rival, second = (None if v == "-" else float(v) for v in values)
    near = foretold is None or abs(foretold - second) <= (0.1 if quantity == "bed_k" else 0.02)
    log.append({"ts": ts, "burn": burn, "row": row, "quantity": quantity, "measured": measured, "foretold": foretold,
                "rival": rival, "second": second, "ok": near})
    failed = failed or (0 if near else 4)
if len(numbers) != 24:
    print(f"{len(numbers)} numbers instead of 24", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
