#!/usr/bin/env bash
# RC-33.41: is the steam of a boiler behind a refinery's gas turbine foretold from what goes into the turbine?
# Calculated twice, against the refinery's flow sheets of two states and against a copy. Takes a few minutes with the build.
#
#   rc_33_exhaust_boiler.sh OUT
#
#   1  scripts/plant/exhaust_boiler_reference.py must find the numbers of exhaust_boiler_forecast.tsv in tests/fixtures/plant again. They were posted
#      on the bead in three steps, each before its answer was read (needs SciPy; PYTHON names the interpreter)
#   2  the same script prints the score
#   3  the test exhaust_boiler does the same sums with FORL's boiler
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds), one for each
#      number (ts, case, quantity, printed, forecast, second, ok) and one for each verdict (ts, verdict, value). `forecast` is FORL's number
#      and `second` the posted one. `ok` means that they agree within 0.01%. `printed` is null where the sheet has no such number. `printed`
#      beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecast is
# good: that it fails its rule is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_exhaust_boiler.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, pathlib, subprocess, sys, time

plant = pathlib.Path("tests/fixtures/plant")
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/exhaust_boiler_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "exhaust_boiler", "--", "--nocapture", "--test-threads=1"]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
failed, lines, log = 0, [], []
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("test", test)), 1):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
sheets = {}
with open(plant / "figures.tsv", encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
        if r["case"].startswith("cogeneration/trecate-"):
            sheets[r["case"].removeprefix("cogeneration/trecate-"), r["quantity"]] = float(r["printed"].replace(",", ""))
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for role, quantity, second, forecast in numbers:
    second, forecast, state = float(second), float(forecast), role.split("/")[1]
    ok = abs(forecast / second - 1) <= 1e-4
    log.append({"ts": now(), "case": f"cogeneration/trecate-{role}", "quantity": quantity, "printed": sheets.get((state, quantity)), "forecast": forecast, "second": second, "ok": ok})
    if not ok:
        print(f"{role} {quantity}: {forecast} and {second}", file=sys.stderr)
        failed = failed or 4
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (9, 12):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 9 and 12", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
