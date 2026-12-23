#!/usr/bin/env bash
# RC-33.18: a gas factor for the cracker's riser, by FORL and by a second calculation, at three plants and a design. Takes about a
# minute with the build.
#
#   rc_33_cracker_gas.sh OUT
#
#   1  scripts/plant/cracker_gas_reference.py works everything out again without FORL and must find the numbers of
#      tests/fixtures/plant/cracker_gas_reference.tsv (needs SciPy; PYTHON names the interpreter)
#   2  the same script prints the five parts of the bead's rule beside the rival of each
#   3  the test plant_cracker_gas runs FORL's riser and card for parts 1, 2, 3 and 5
#   4  the test plant_cracker runs part 4, at the first plant
#   5  writes OUT/<host triple>/{second.txt,score.txt,gas.txt,first.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok,
#      seconds) and then one for each foretold number: ts, part, case, plant, quantity, measured, foretold, rival, second, ok. `second` is
#      SciPy's. `foretold` is FORL's; ok means that the two agree. In part 4 the numbers are mean misses with the factor, and the rival's
#      are those without it
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the factor
# is good: the rule's outcome, which is that the factor is not adopted, is part of what the tests hold fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_gas.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import collections, datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cracker_gas_reference.py"]
test = lambda name: ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", name, "--", "--nocapture", "--test-threads=1"]
steps = (("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("gas", test("plant_cracker_gas")), ("first", test("plant_cracker")))
log, numbers, failed = [], [], 0
for step, (name, command) in enumerate(steps, 1):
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
    numbers += [(ts, *line.split("number ", 1)[1].split()) for line in lines if "number " in line]
near = {"outlet_k": 0.1, "bed_k": 0.1, "gasoline_miss": 0.05, "outlet_miss": 0.3}
for ts, part, case, plant, quantity, *values in numbers:
    measured, foretold, rival, second = (None if v == "-" else float(v) for v in values)
    ok = abs(foretold - second) <= near.get(quantity, 0.02) + 1e-9
    log.append({"ts": ts, "part": int(part), "case": case, "plant": plant, "quantity": quantity, "measured": measured, "foretold": foretold,
                "rival": rival, "second": second, "ok": ok})
    failed = failed or (0 if ok else 5)
found = collections.Counter(int(number[1]) for number in numbers)
if found != {1: 18, 2: 18, 3: 5, 4: 12, 5: 2}:
    print(f"numbers in each part: {dict(found)}", file=sys.stderr)
    failed = failed or 5
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
