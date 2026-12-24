#!/usr/bin/env bash
# RC-33.60: a catalytic cracker whose coke follows from its own heat, behind the vacuum gas oils of the refinery from crude. The rule carries time stamps
# from before anything was calculated. Heats of formation alone fail twice (heat of cracking, coke). With one number fitted to 35 dated runs the balance
# follows those runs and foretells a second plant's coke. Takes about two minutes with the build.
#
#   rc_33_cracker_unit.sh OUT
#
#   1  scripts/plant/cracker_unit_reference.py must calculate its table again
#   2  the test cracker_unit calculates the same with the library and with the unit in the refinery, compares it with that table, with what the plants print
#      and with the rivals, closes atoms and heat, and looks at what is refused
#   3  writes OUT/<host triple>/{second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, case, quantity, foretold, measured, second, ok) and one for each verdict (ts, verdict, text). `measured` is null where nothing was measured.
#      `foretold` is null where the number is a score, a fit or an average, which then stands under `follows`. In a number's line `ok` means that both
#      calculations agree within the rule's limits, not that the balance is right. Two numbers must not: flue gas and air of Leona's cracker, whose second
#      calculation takes propane from NASA's file. `leona-gri` has the same with the record that FORL uses
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_unit.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("second", [sys.executable, "scripts/plant/cracker_unit_reference.py"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "cracker_unit", "--", "--nocapture", "--test-threads=1"]),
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
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line and "verdict " not in line and "also " not in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for case, quantity, value, measured, second, allowed in numbers:
    ok = abs(float(value) - float(second)) <= float(allowed)
    calculated = case.startswith("run-") and quantity != "more" or case in ("second", "leona", "leona-gri") and quantity not in ("coke_printed", "coke_copy", "more")
    row = {"ts": now(), "case": case, "quantity": quantity, "foretold": float(value) if calculated else None}
    row["measured"] = None if measured == "-" else float(measured)
    log.append(row | ({} if calculated else {"follows": float(value)}) | {"second": float(second), "ok": ok})
    beside = "" if measured == "-" else f", printed {measured}"
    print(f"    {case} {quantity}: {value}{beside}, second calculation {second}")
    if ok == ((case, quantity) in {("leona", "flue_gas"), ("leona", "air")}):
        print(f"{case} {quantity}: the two calculations {'agree now' if ok else 'differ'}", file=sys.stderr)
        failed = failed or 3
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
if (len(numbers), len(verdicts)) != (261, 6):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 261 and 6", file=sys.stderr)
    failed = failed or 3
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
