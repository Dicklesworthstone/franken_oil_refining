#!/usr/bin/env bash
# RC-33.56: can the sulfur of a delayed coker be foretold from the feed's carbon residue? The forecast was posted before the University of Tulsa's charts
# for eight residues were read. It fails, and so do the lines of 2002. Takes about two minutes with the build.
#
#   rc_33_coker_residues.sh OUT
#
#   1  scripts/plant/coker_residues_reference.py must calculate its table again (needs Python alone; PYTHON names the interpreter)
#   2  the test coker_residues calculates the same with the library and compares it with that table, with the posted forecast, with the charts and with the
#      rivals. It also checks that the library and the coke's card hold what was measured
#   3  writes OUT/<host triple>/{second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, case, quantity, foretold, measured, second, ok) and one for each verdict (ts, verdict, text). `foretold` is null where nothing was foretold.
#      In a number's line `ok` means that both calculations agree, not that the forecast holds
#
# The charts themselves are read by scripts/plant/read_coker_charts.py, which needs the report and mutool.
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_coker_residues.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("second", [sys.executable, "scripts/plant/coker_residues_reference.py", "--check"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "coker_residues", "--", "--nocapture", "--test-threads=1"]),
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
own = {(case, quantity): float(value) for case, quantity, value, _, _ in numbers}


def seen(case, quantity):
    """What was measured of a number that was foretold: a residue's own share, and for the law of 2002 the average of the eight."""
    product = quantity.removeprefix("foretold_").split("_")[0]
    return own["average" if case == "law" else case, f"{product}_drawn"]


for case, quantity, value, second, allowed in numbers:
    told = case == "law" or quantity.startswith("foretold_")
    ok = abs(float(value) - float(second)) <= float(allowed)
    row = {"ts": now(), "case": case, "quantity": quantity, "foretold": float(value) if told else None}
    log.append(row | {"measured": seen(case, quantity) if told else float(value), "second": float(second), "ok": ok})
    if told:
        print(f"    {case} {quantity}: {value}, measured {seen(case, quantity):.5f}, second calculation {second}")
    else:
        print(f"    {case} {quantity}: measured {value}, second calculation {second}")
    if not ok:
        print(f"{case} {quantity}: the two calculations differ", file=sys.stderr)
        failed = failed or 3
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
if (len(numbers), len(verdicts)) != (346, 8):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 346 and 8", file=sys.stderr)
    failed = failed or 3
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
