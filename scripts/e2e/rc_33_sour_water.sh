#!/usr/bin/env bash
# RC-33.13: working sour water strippers against the tray column, and every column solved a second time. A few minutes with the build.
#
#   rc_33_sour_water.sh OUT
#
#   1  builds the example `sour_water_strippers` of forl-unitops in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  scripts/plant/sour_water_reference.py --check: the second solver, which needs NumPy and SciPy, still gives its four columns
#   4  the second solver repeats every column that the example prints; what is left must agree within 1 in 1,000
#   5  writes OUT/<host triple>/{strippers.jsonl,log.jsonl}. The log has a line for each stripper and quantity with
#      ts, stripper, kind, quantity, measured, computed, set_or_checked, second (what the second solver leaves) and ok
#
# `ok` says that two solvers agree, not that the model hits the plant: `measured` beside `computed` shows how far it is off.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_sour_water.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, os, pathlib, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
SOLVER = "scripts/plant/sour_water_reference.py"


def fail(step, why):
    print(f"rc_33_sour_water: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "sour_water_strippers"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/sour_water_strippers")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "strippers.jsonl").write_text(runs[0].stdout)
rows = [json.loads(line) for line in runs[0].stdout.splitlines()]

four = subprocess.run([sys.executable, SOLVER, "--check"], capture_output=True, text=True)
print(four.stdout, end="")
if four.returncode:
    fail(3, four.stderr[-2000:] or "the four columns changed")


def again(column):
    """ppm of ammonia and hydrogen sulfide left by the second solver, or why it has none."""
    done = subprocess.run([sys.executable, SOLVER, "--column"], input=json.dumps(column), capture_output=True, text=True)
    return json.loads(done.stdout) if done.returncode == 0 else done.stderr.strip()[-200:]


columns = [row for row in rows if "column" in row]
with ThreadPoolExecutor(4) as pool:
    second = dict(zip((c["column"] for c in columns), pool.map(again, columns)))
# Largest difference between the two solvers, by column. Below a millionth of a ppm a number means nothing.
apart = {}
for c in columns:
    theirs = second[c["column"]]
    if isinstance(theirs, str):
        print(f"{c['column']}: {theirs}", file=sys.stderr)
        apart[c["column"]] = float("inf")
    else:
        apart[c["column"]] = max(abs(a - b) / max(a, b, 1e-6) for a, b in zip(c["left"], theirs))
worst = max(apart.values())

now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log = []
for row in rows:
    if "quantity" not in row:
        continue
    name, checked = row["stripper"], row["set_or_checked"] == "checked"
    twice = second.get(name) if checked else None
    log.append({
        "ts": now,
        **row,
        "second": twice[int("sulfide" in row["quantity"])] if isinstance(twice, list) else None,
        # The two ends for 1987 stand for all their columns.
        "ok": not checked or apart.get(name, worst) <= 1e-3,
    })
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
for row in log:
    print(f"{row['stripper']:<22}{row['kind']:<10}{row['quantity']:<28}{row['measured']:>10.4g}{row['computed']:>12.4g}  {row['set_or_checked']}")
if worst > 1e-3:
    fail(4, f"the solvers differ: { {name: far for name, far in apart.items() if far > 1e-3} }")
print(f"{len(columns)} columns solved twice, largest difference {worst:.1e}")
EOF
