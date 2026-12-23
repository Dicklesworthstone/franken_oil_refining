#!/usr/bin/env bash
# RC-33.20: the densities of the twin's cuts against 37 measured crudes, calculated twice. Seconds after the build.
#
#   rc_33_crude_cuts.sh OUT
#
#   1  runs the test `plant_crude_cuts` of forl-unitops and keeps what it prints
#   2  scripts/plant/crude_cuts_reference.py --check: the second calculation, which needs NumPy and SciPy, still gives its table
#   3  works out each crude's miss from the table and the printed densities, and compares it with the test's, within 1 in 10,000
#   4  writes OUT/<host triple>/{test.txt,log.jsonl}. The log has a line for each crude and part with
#      ts, part, crude, quantity, measured, foretold, rival and ok
#
# Parts 1 and 2: root mean square of foretold minus printed density, by one Watson factor and by the shape of all other crudes. `ok` says that
# the rival misses by more. Part 3: the typical error of the cuts' sulfur as a factor. Part 4: what the cuts add up to beside the whole crude.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_cuts.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, re, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_cuts: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


test = subprocess.run(["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_crude_cuts", "--", "--nocapture"], capture_output=True, text=True)
(out / "test.txt").write_text(test.stdout)
if test.returncode:
    fail(1, test.stderr[-2000:] + test.stdout[-2000:])
rows = [json.loads(line) for line in re.findall(r'\{"part".*?\}', test.stdout)]
if len(rows) != 37 + 37 + 4 + 3 + 73:
    fail(1, f"{len(rows)} lines for the log")

again = subprocess.run([sys.executable, "scripts/plant/crude_cuts_reference.py", "--check"], capture_output=True, text=True)
print(again.stdout, end="")
if again.returncode:
    fail(2, again.stderr[-2000:])

sys.path.insert(0, "scripts/plant")
sys.dont_write_bytecode = True
import crude_cuts_reference as second

crudes = second.table()
lines = [line.split("\t") for line in second.PATH.read_text(encoding="utf-8").splitlines()]
cuts = [tuple(int(e) if e else None for e in c.split("-")) for c in lines[0][2].split()]
table = {(name, quantity): values.split() for name, quantity, values in lines[1:]}


def miss(name, quantity):
    """From the table, whose value for 70 to 110 °C stands under 70 to 100."""
    printed = crudes[name]["density"]
    pairs = []
    for cut, value in zip(cuts, table[name, quantity]):
        cut = (70, 110) if cut == (70, 100) and (70, 110) in printed else cut
        if value != "-" and cut in second.judged(crudes[name]):
            pairs.append(float(value) - printed[cut])
    return second.rms(pairs)


worst = 0.0
quantities = {1: ("one_factor", "typical_crude"), 2: ("typical_shape", "one_factor")}
for row in rows:
    if row["part"] in quantities and row["crude"] in crudes:
        for ours, theirs in zip((row["foretold"], row["rival"]), quantities[row["part"]]):
            worst = max(worst, abs(ours / miss(row["crude"], theirs) - 1))
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
(out / "log.jsonl").write_text("".join(json.dumps({"ts": now, **row}) + "\n" for row in sorted(rows, key=lambda r: r["part"])))
if worst > 1e-3:
    fail(3, f"the two calculations differ by {worst:.1e} of a miss")
for row in rows:
    if row["crude"] in ("accepted", "all") or row["part"] == 3:
        print(f"part {row['part']}  {row['crude']:<18}{row['quantity']:<20}{row['foretold']:.4f} against {row['rival']:.4f}")
print(f"{len(rows)} lines, both calculations miss by the same within {worst:.1e}")
PY
