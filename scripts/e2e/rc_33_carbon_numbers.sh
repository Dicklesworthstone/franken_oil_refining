#!/usr/bin/env bash
# RC-33.49: from a boiling test and three family totals to carbon numbers. Calculated twice, against 24 solvents that were foretold before they were read
# and against four naphthas. The forecast fails. Takes about a minute with the build.
#
#   rc_33_carbon_numbers.sh OUT
#
#   1  carbon_numbers_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read
#   2  scripts/plant/carbon_numbers_reference.py must calculate that forecast and its own table again, digit for digit (needs NumPy; PYTHON names the
#      interpreter)
#   3  the same script prints the score of the law, of the plain tile rule and of the ruler of normal paraffins
#   4  it shows what tiles that end some kelvin higher would do, which was looked at after the answers were known
#   5  the test carbon_numbers does the sums with the library's closed formula and compares them with those tables and with the rule of the bead
#   6  writes OUT/<host triple>/{digest,second,score,after,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one
#      for each share of three naphthas (ts, naphtha, group, forl, second, ok) and one for each verdict (ts, verdict, value). In a share's line `ok` means
#      that both calculations agree within 0.01 points
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_carbon_numbers.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "8286e02c462c6adac3ea6483fd21069c9781c7f4a370ce4f87c9bbefbd5daa48"
forecast = pathlib.Path("tests/fixtures/plant/carbon_numbers_forecast.tsv")
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/carbon_numbers_reference.py"]
steps = (
    ("second", [*reference, "--check"]),
    ("score", [*reference, "--score"]),
    ("after", [*reference, "--after"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "carbon_numbers", "--", "--nocapture", "--test-threads=1"]),
)
log, lines = [], []
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256(forecast.read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{digest}  {forecast.name}\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}  {forecast.name}")
failed = 0 if digest == POSTED else 1
for step, (name, command) in enumerate(steps, 2):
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
for naphtha, group, forl, second in numbers:
    ok = abs(float(forl) - float(second)) <= 0.01
    log.append({"ts": now(), "naphtha": naphtha, "group": group, "forl": float(forl), "second": float(second), "ok": ok})
    if not ok:
        print(f"{naphtha} {group}: {forl} and {second}", file=sys.stderr)
        failed = failed or 6
for name, *cells in verdicts:
    log.append({"ts": now(), "verdict": name, "value": [float(cell) for cell in cells]})
if (len(numbers), len(verdicts)) != (81, 4):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 81 and 4", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
