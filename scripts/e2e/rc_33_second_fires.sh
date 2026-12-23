#!/usr/bin/env bash
# RC-33.38: are a second refinery's carbon dioxide, heat and chimneys foretold from its fuels? Calculated twice, against the refinery and
# against official factors. Takes less than a minute with the build.
#
#   rc_33_second_fires.sh OUT
#
#   1  second_fires_forecast_1.txt and _2.txt in tests/fixtures/plant must have the digests that were posted on the bead before the answers
#      were read
#   2  scripts/plant/second_fires_reference.py must find the numbers of tests/fixtures/plant/second_fires_reference.tsv
#      (needs NumPy; PYTHON names the interpreter)
#   3  the same script prints the score, the rivals and the variants
#   4  the test plant_second_fires does the same sums by itself and compares them with that table, with the posts and with the rule of the bead
#   5  writes OUT/<host triple>/{digest.txt,second.txt,score.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok,
#      seconds), one for each judged number (ts, case, quantity, printed, forecast, official, second, ok) and one for each verdict (ts, verdict,
#      value). In a number's line `ok` means that both calculations agree within 0.01%; `printed` beside `forecast` shows the miss
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the forecasts
# are good: that the heat and the chimneys fail their rule is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_second_fires.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = {
    "second_fires_forecast_1.txt": "efda897736909376913de3f2dc189089f9cbdc924e0feb5c8538d2d7660edb1d",
    "second_fires_forecast_2.txt": "0de50a9226243a62c2e7cf79efd025feac420dc793f0022515f80f666565fb5b",
}
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/second_fires_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_second_fires", "--", "--nocapture", "--test-threads=1"]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
found = {name: hashlib.sha256((pathlib.Path("tests/fixtures/plant") / name).read_bytes()).hexdigest() for name in POSTED}
digests = "".join(f"{digest}  {name}\n" for name, digest in found.items())
(out / "digest.txt").write_text(digests)
log = [{"ts": now(), "step": 1, "check": "digest", "ok": found == POSTED, "seconds": 0.0}]
print(f"1 digest {'ok' if found == POSTED else 'FAILED'}\n    " + digests.strip().replace("\n", "\n    "))
failed, lines = 0 if found == POSTED else 1, []
for step, (name, command) in enumerate((("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("test", test)), 2):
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
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for quantity, *cells in numbers:
    values = dict(zip(("printed", "forecast", "official", "second"), map(float, cells), strict=True))
    ok = abs(values["forecast"] - values["second"]) <= 1e-4 * values["second"] + 0.001
    log.append({"ts": now(), "case": "refinery/trecate", "quantity": quantity, **values, "ok": ok})
    if not ok:
        print(f"{quantity}: {values['forecast']} and {values['second']}", file=sys.stderr)
        failed = failed or 5
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != (17, 20):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 17 and 20", file=sys.stderr)
    failed = failed or 5
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
