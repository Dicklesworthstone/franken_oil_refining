#!/usr/bin/env bash
# RC-33.42: are the temperatures and products of a refinery's dehexanizer foretold, tray by tray, from what goes into it?
# Calculated twice, against the measured column and against two simple rules. Takes a few minutes with the build.
#
#   rc_33_light_column.sh OUT
#
#   1  scripts/plant/light_column_reference.py must find the numbers of light_column_forecast.tsv, light_column_second_forecast.tsv and
#      light_column_reformer_forecast.tsv in tests/fixtures/plant again. They were posted on the beads before the answers were read (needs NumPy;
#      PYTHON names the interpreter)
#   2  the same script prints the score
#   3  the test does the same sums with FORL's column. COLUMN=light_column_second takes the debutanizer of RC-33.43 instead, and
#      COLUMN=light_column_reformer the two columns of RC-33.44
#   4  writes OUT/<host triple>/{second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds), one for each
#      number (ts, case, way, quantity, printed, forecast, second, ok) and one for each verdict (ts, verdict, value). `forecast` is FORL's number
#      and `second` the posted one. `ok` means that they agree within two millionths. `printed` is null where the paper has no such number, and
#      `printed` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecast is
# good: that it fails its rule is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_light_column.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" "${COLUMN:-light_column}" <<'PY'
import csv, datetime, json, pathlib, subprocess, sys, time

out, column = pathlib.Path(sys.argv[1]), sys.argv[2]
# Of each test: its cases with what stands before their posted names, what the posted name of a thermometer means on the paper, and how many numbers
# and verdicts it prints.
cases, renamed, expected = {
    "light_column": ({"dehexanizer/porvoo": ""}, {}, (168, 21)),
    "light_column_second": ({"debutanizer/test-run-2001": ""}, {"lowest_tray_temperature": "tray_3_temperature"}, (85, 22)),
    "light_column_reformer": ({"reformer/pashikanti-da301": "da301_", "reformer/pashikanti-da302": "da302_"}, {}, (260, 9)),
}[column]
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/light_column_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", column, "--", "--nocapture", "--test-threads=1"]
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
with open("tests/fixtures/plant/figures.tsv", encoding="utf-8") as f:
    rows = csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
    printed = {cases[r["case"]] + r["quantity"]: float(r["printed"].replace(",", "")) for r in rows if r["case"] in cases}
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for way, quantity, second, forecast in numbers:
    second, forecast = float(second), float(forecast)
    ok = abs(forecast - second) <= 2.5e-6 * max(1.0, abs(second))
    case = next(name for name, prefix in cases.items() if quantity.startswith(prefix))
    log.append({"ts": now(), "case": case, "way": way, "quantity": quantity, "printed": printed.get(renamed.get(quantity, quantity)), "forecast": forecast, "second": second, "ok": ok})
    if not ok:
        print(f"{way} {quantity}: {forecast} and {second}", file=sys.stderr)
        failed = failed or 4
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != expected:
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of {expected[0]} and {expected[1]}", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
