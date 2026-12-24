#!/usr/bin/env bash
# RC-33.53: does FORL's vacuum tower foretell what a small refinery draws from its own? The forecast was posted before the answers were read. It fails.
# Takes about two minutes with the build.
#
#   rc_33_small_vacuum.sh OUT
#
#   1  scripts/plant/small_vacuum_reference.py must calculate its table again (needs NumPy and SciPy; PYTHON names the interpreter)
#   2  the test d1160 holds the conversion of the plant's distillations against the example of Riazi's table 3.13
#   3  the test small_vacuum solves the tower with the library and compares it with that table, with the posted forecast, with the plant and with both rivals
#   4  writes OUT/<host triple>/{second,d1160,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, case, quantity, foretold, measured, second, ok; `measured` is null where the plant printed nothing) and one for each verdict (ts, verdict, text).
#      In a number's line `ok` means that both calculations agree within what the rule allows, not that the plant agrees
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_small_vacuum.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/small_vacuum_reference.py"]
steps = (
    ("second", [*reference, "--check"]),
    ("d1160", ["cargo", "test", "--locked", "-p", "forl-assay", "--test", "d1160"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "small_vacuum", "--", "--nocapture", "--test-threads=1"]),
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
    print(f"{step} {name:<10}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for way, quantity, foretold, second, measured, allowed in numbers:
    case = "vacuum-column/osipov" + ("" if way == "feed" else f"-{way}")
    ok = abs(float(foretold) - float(second)) <= float(allowed)
    seen = None if measured == "-" else float(measured)
    log.append({"ts": now(), "case": case, "quantity": quantity, "foretold": float(foretold), "measured": seen, "second": float(second), "ok": ok})
    print(f"    {case} {quantity}: {foretold}, measured {measured}, second calculation {second}")
    if not ok:
        print(f"{case} {quantity}: the two calculations differ", file=sys.stderr)
        failed = failed or 4
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
# Four points of the feed, and for each way of running four flows, five numbers of the tar and 14 stages.
if (len(numbers), len(verdicts)) != (50, 5):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 50 and 5", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
