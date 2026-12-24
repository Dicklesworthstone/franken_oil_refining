#!/usr/bin/env bash
# RC-33.45 to RC-33.47: do a drum and two recontacting steps behind a reformer give the gases that the plant's own analyses show?
# Calculated twice, held against the analyses and against two simple rules. The same three drums stand in the example refinery with the two product
# columns behind them, and all five are calculated twice there too. Takes a few minutes with the build.
#
#   rc_33_reformer_drum.sh OUT
#
#   1  scripts/plant/reformer_drum_reference.py must find the numbers of tests/fixtures/plant/reformer_drum.tsv again (needs NumPy; PYTHON names the
#      interpreter)
#   2  the same script prints the score by the rule of the bead
#   3  the example `plant_state` writes a day of the example refinery
#   4  the script of step 1 takes the outlet of its reactors from that file and calculates the three drums and both columns again, hour by hour
#   5  the test does the sums of step 1 with FORL's drum
#   6  writes OUT/<host triple>/{second.txt,score.txt,state.txt,network.txt,test.txt,log.jsonl}. The log has a line for each step (ts, step, check, ok, seconds), one for each
#      number (ts, case, quantity, printed, forl, second, ok) and one for each verdict (ts, verdict, value). `ok` means that the two calculations agree
#      within two millionths. `printed` is what the plant's table says, and null where it says nothing. The analyses end at pentane and add up to 100,
#      but the calculated shares count everything heavier too. The verdicts put both on the same footing
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the numbers agree, not if the gases are
# right: that the pentanes break the rule is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_reformer_drum.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, pathlib, subprocess, sys, time

out, case, expected = pathlib.Path(sys.argv[1]), "reformer/pashikanti", (102, 15)
keys = {"hydrogen": "h2", "methane": "c1", "ethane": "c2", "propane": "c3", "isobutane": "ic4", "n-butane": "nc4", "isopentane": "ic5", "n-pentane": "nc5", "rate": "rate"}
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/reformer_drum_reference.py"]
test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "reformer_drum", "--", "--nocapture", "--test-threads=1"]
state = ["cargo", "run", "--release", "--locked", "-q", "-p", "forl-flowsheet", "--example", "plant_state"]
network = [*reference, "--network", str(out / "state.txt")]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
failed, lines, log = 0, [], []
steps = (("second", [*reference, "--check"]), ("score", [*reference, "--score"]), ("state", state), ("network", network), ("test", test))
for step, (name, command) in enumerate(steps, 1):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    if name != "state":
        print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
with open("tests/fixtures/plant/figures.tsv", encoding="utf-8") as f:
    rows = csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
    printed = {r["quantity"]: float(r["printed"].replace(",", "")) for r in rows if r["case"] == case}


def there(quantity):
    for stream, name in (("recycle_gas_", "recycle_"), ("rich_gas_", "rich_gas_")):
        if quantity.startswith(stream):
            return printed.get(name + keys.get(quantity.removeprefix(stream), "-"))


numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for quantity, second, forl in numbers:
    second, forl = float(second), float(forl)
    ok = abs(forl - second) <= 2.5e-6
    log.append({"ts": now(), "case": case, "quantity": quantity, "printed": there(quantity), "forl": forl, "second": second, "ok": ok})
    if not ok:
        print(f"{quantity}: {forl} and {second}", file=sys.stderr)
        failed = failed or 6
for name, value in verdicts:
    log.append({"ts": now(), "verdict": name, "value": float(value)})
if (len(numbers), len(verdicts)) != expected:
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of {expected[0]} and {expected[1]}", file=sys.stderr)
    failed = failed or 6
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
