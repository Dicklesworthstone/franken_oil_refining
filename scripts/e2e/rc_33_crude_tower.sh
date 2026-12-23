#!/usr/bin/env bash
# RC-33.14: a refinery's crude tower, tray by tray, against its plant, and solved a second time. About a minute after the build.
#
#   rc_33_crude_tower.sh OUT
#
#   1  builds the example `crude_tower` of forl-unitops in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  scripts/plant/crude_tower_reference.py --check: the second solver, which needs NumPy and SciPy, still gives its two towers
#   4  every stage and all seventeen numbers of the example agree with the second solver, within 0.1 K and 1 in 1,000
#   5  the tower is nearer to the plant than the guess, for the temperatures and for the 95% points
#   6  writes OUT/<host triple>/{tower.jsonl,log.jsonl}. The log has a line for each quantity with
#      ts, quantity, unit, measured, computed, guess, second (what the second solver gives) and ok
#
# `ok` says that two solvers agree, not that the tower hits the plant: `measured` beside `computed` shows how far it is off.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_tower.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, os, pathlib, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_tower: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "crude_tower"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_tower")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "tower.jsonl").write_text(runs[0].stdout)
rows = [json.loads(line) for line in runs[0].stdout.splitlines()]

again = subprocess.run([sys.executable, "scripts/plant/crude_tower_reference.py", "--check"], capture_output=True, text=True)
print(again.stdout, end="")
if again.returncode:
    fail(3, again.stderr[-2000:] or "the two towers changed")

with open("tests/fixtures/plant/crude_tower_reference.tsv", newline="") as f:
    second = {(r["quantity"], r["stage"]): float(r["value"]) for r in csv.DictReader(f, delimiter="\t") if r["case"] == "as_printed"}
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, kelvin, share = [], 0.0, 0.0
for row in rows:
    if "quantity" in row:
        theirs = second[row["quantity"], "-"]
        kelvin = max(kelvin, abs(row["computed"] - theirs))
        log.append({"ts": now, **row, "second": theirs, "ok": abs(row["computed"] - theirs) <= 0.1})
    if "stage" in row:
        at = str(row["stage"])
        kelvin = max(kelvin, abs(row["kelvin"] - second["kelvin", at]))
        for flow in ("liquid_kg_h", "vapor_kg_h"):
            share = max(share, abs(row[flow] / second[flow, at] - 1))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
for row in log:
    print(f"{row['quantity']:<30}plant {row['measured']:>6.0f}  tower {row['computed']:>7.1f}  guess {row['guess']:>7.1f}")
for row in rows:
    if "score" in row:
        print(f"{row['score']:<28}{row['by']:<7}temperatures {row['temperatures_k']:>5.1f} K  95% points {row['points_k']:>5.1f} K")
if kelvin > 0.1 or share > 1e-3:
    fail(4, f"the solvers differ by {kelvin} K and {share} of a flow")
tower, guess = [next(r for r in rows if r.get("score") == "as printed" and r["by"] == by) for by in ("tower", "guess")]
if tower["temperatures_k"] >= guess["temperatures_k"] or tower["points_k"] >= guess["points_k"]:
    fail(5, "the guess without a tower is as near to the plant")
print(f"{len(log)} quantities and {sum('stage' in r for r in rows)} stages solved twice: within {kelvin:.1e} K and {share:.1e} of a flow")
PY
