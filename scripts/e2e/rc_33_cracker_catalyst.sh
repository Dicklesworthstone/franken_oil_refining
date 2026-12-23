#!/usr/bin/env bash
# RC-33.40: are the catalyst that a second refinery's cracker moves, and the steam that its flue gas raises, foretold from the coke?
# Calculated twice, against the refinery's flow sheet and against two rivals. Takes a few minutes with the build.
#
#   rc_33_cracker_catalyst.sh OUT
#
#   1  cracker_catalyst_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/cracker_catalyst_reference.py must find the numbers of that file again (needs NumPy and SciPy; PYTHON names the interpreter)
#   3  the same script prints the score, and what was tried once the answers were known
#   4  the test plant_cracker_catalyst does the same sums with FORL's card and holds the score fast
#   5  writes OUT/<host triple>/{digest.txt,second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok,
#      seconds), one for each number (ts, case, quantity, printed, forecast, second, ok) and one for each verdict (ts, verdict, value).
#      `forecast` is FORL's number and `second` the posted one. `ok` means that they agree within 0.2%, for they do not have the same gas
#      tables. `printed` is null where the sheet has no such number. `printed` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecast is
# good: that it fails its rule is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_cracker_catalyst.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "66bb9d7a305d3a69385512b1dbda7be52b32d96d4e2366bee711d96864346e1f"
plant = pathlib.Path("tests/fixtures/plant")
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/cracker_catalyst_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_cracker_catalyst", "--", "--nocapture", "--test-threads=1"]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
found = hashlib.sha256((plant / "cracker_catalyst_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{found}  cracker_catalyst_forecast.tsv\n")
log = [{"ts": now(), "step": 1, "check": "digest", "ok": found == POSTED, "seconds": 0.0}]
print(f"1 digest {'ok' if found == POSTED else 'FAILED'} {found}")
failed, lines = 0 if found == POSTED else 1, []
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score", "--after"]), ("test", test)), 2):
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
with open(plant / "figures.tsv", encoding="utf-8") as f:
    sheet = {r["quantity"]: float(r["printed"].replace(",", "")) for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["case"] == "cracker/trecate"}
sheet["flue_gas_wet"] = sheet["flue_gas_to_chimney"]
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for role, quantity, second, forecast in numbers:
    second, forecast = float(second), float(forecast)
    ok = abs(forecast / second - 1) <= 2e-3
    log.append({"ts": now(), "case": f"cracker/trecate/{role}", "quantity": quantity, "printed": sheet.get(quantity), "forecast": forecast, "second": second, "ok": ok})
    if not ok:
        print(f"{role} {quantity}: {forecast} and {second}", file=sys.stderr)
        failed = failed or 5
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (20, 10):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 20 and 10", file=sys.stderr)
    failed = failed or 5
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
