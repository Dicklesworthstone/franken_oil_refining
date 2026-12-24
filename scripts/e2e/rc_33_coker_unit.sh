#!/usr/bin/env bash
# RC-33.57: a delayed coker with closed element books behind Leona's vacuum residue. Its liquids get the hydrogen that coke and gas leave. How much that is was
# foretold for a new residue before the densities of its liquids were read. The forecast fails. Takes about two minutes with the build.
#
#   rc_33_coker_unit.sh OUT
#
#   1  scripts/plant/coker_unit_reference.py must calculate its table again (needs NumPy and SciPy for Leona's heat; PYTHON names the interpreter)
#   2  the test coker_unit calculates the same with the library and the network, compares it with that table, with what was measured and with the rivals,
#      closes the books of the unit and looks at what it refuses
#   3  writes OUT/<host triple>/{second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, case, quantity, foretold, measured, second, ok) and one for each verdict (ts, verdict, text). `measured` is null where nothing was measured, and
#      `foretold` is null where the number is a measured one. In a number's line `ok` means that both calculations agree, not that the forecast holds
#
# The charts themselves are read by scripts/plant/read_coker_cuts.py, which needs the report and mutool.
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_coker_unit.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("second", [sys.executable, "scripts/plant/coker_unit_reference.py", "--check"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "coker_unit", "--", "--nocapture", "--test-threads=1"]),
)
log, lines, failed = [], [], 0
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
for step, (name, command) in enumerate(steps, 1):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<8}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for case, quantity, value, measured, second, allowed in numbers:
    # What the charts and the patent say, as against what the unit gives.
    seen = quantity.startswith("measured") or case.startswith(("chevron-", "miss")) or (case == "patent" and quantity != "miss")
    ok = abs(float(value) - float(second)) <= float(allowed)
    row = {"ts": now(), "case": case, "quantity": quantity, "foretold": None if seen else float(value)}
    row["measured"] = float(value) if seen and case != "miss" else None if measured == "-" else float(measured)
    log.append(row | {"second": float(second), "ok": ok})
    beside = "" if measured == "-" else f", measured {measured}"
    print(f"    {case} {quantity}: {value}{beside}, second calculation {second}")
    if not ok:
        print(f"{case} {quantity}: the two calculations differ", file=sys.stderr)
        failed = failed or 3
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
if (len(numbers), len(verdicts)) != (92, 5):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 92 and 5", file=sys.stderr)
    failed = failed or 3
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
