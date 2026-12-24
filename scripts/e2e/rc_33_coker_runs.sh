#!/usr/bin/env bash
# RC-33.55: does FORL foretell what a pilot coker makes of two vacuum residues, and where their sulfur goes? The forecast was posted before the yields
# were read. The yields hold, the split of the sulfur fails. Takes about two minutes with the build.
#
#   rc_33_coker_runs.sh OUT
#
#   1  scripts/plant/coker_runs_reference.py must calculate its table again (needs Python alone; PYTHON names the interpreter)
#   2  the test coker_runs calculates the same with the library and compares it with that table, with the posted forecast, with the patent and with the rivals
#   3  writes OUT/<host triple>/{second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, case, pressure, quantity, foretold, measured, second, ok) and one for each verdict (ts, verdict, text). `pressure` says how the patent's drum
#      pressure is read; the forecast is `gauge`. In a number's line `ok` means that both calculations agree, not that the patent agrees
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_coker_runs.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("second", [sys.executable, "scripts/plant/coker_runs_reference.py", "--check"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "coker_runs", "--", "--nocapture", "--test-threads=1"]),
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
for run, pressure, quantity, foretold, second, measured, allowed in numbers:
    case = f"coker/us-6673234-{run}"
    ok = abs(float(foretold) - float(second)) <= float(allowed)
    row = {"ts": now(), "case": case, "pressure": pressure, "quantity": quantity}
    log.append(row | {"foretold": float(foretold), "measured": float(measured), "second": float(second), "ok": ok})
    if pressure == "gauge" and "fluid" not in quantity:
        print(f"    {case} {quantity}: {foretold}, measured {measured}, second calculation {second}")
    if not ok:
        print(f"{case} {quantity}: the two calculations differ", file=sys.stderr)
        failed = failed or 3
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
# For each of two runs and two readings of the pressure four yields, and shares and contents of three products by the average and by either feed.
if (len(numbers), len(verdicts)) != (88, 5):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 88 and 5", file=sys.stderr)
    failed = failed or 3
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
