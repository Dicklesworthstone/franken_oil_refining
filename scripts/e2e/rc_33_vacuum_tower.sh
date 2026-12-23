#!/usr/bin/env bash
# RC-33.19: a refinery's vacuum tower before and after its rebuild, against its plant, and solved a second time. About a minute after the build.
#
#   rc_33_vacuum_tower.sh OUT
#
#   1  builds the example `vacuum_tower` of forl-unitops in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  scripts/plant/vacuum_tower_reference.py --check: the second solver, which needs NumPy and SciPy, still gives its flashes and towers
#   4  every flash and every stage of the example agree with the second solver, within 0.1 K and 1 in 1,000
#   5  the outcome of the rule on the bead is the recorded one: part 1 fails, part 2 holds
#   6  writes OUT/<host triple>/{tower.jsonl,log.jsonl}. The log has a line for each foretold number with
#      ts, part, case, quantity, measured, foretold, rival, second (what the second solver gives) and ok
#
# `ok` says that two solvers agree, not that the flash hits the plant: it does not. `measured` beside `foretold` shows how far it is off.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_vacuum_tower.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, os, pathlib, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_vacuum_tower: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "vacuum_tower"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/vacuum_tower")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "tower.jsonl").write_text(runs[0].stdout)
rows = [json.loads(line) for line in runs[0].stdout.splitlines()]

again = subprocess.run([sys.executable, "scripts/plant/vacuum_tower_reference.py", "--check"], capture_output=True, text=True)
print(again.stdout, end="")
if again.returncode:
    fail(3, again.stderr[-2000:] or "the second solver's numbers changed")

with open("tests/fixtures/plant/vacuum_tower_reference.tsv", newline="") as f:
    second = {(r["case"], r["quantity"], r["stage"]): float(r["value"]) for r in csv.DictReader(f, delimiter="\t")}
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, kelvin, share, compared = [], 0.0, 0.0, 0


def near(ours, key, is_kelvin):
    """The second solver's number, if it has one, and whether the two agree."""
    global kelvin, share, compared
    theirs = second.get(key)
    if theirs is None:
        return None, None
    compared += 1
    miss = abs(ours - theirs) if is_kelvin else abs(ours / theirs - 1)
    if is_kelvin:
        kelvin = max(kelvin, miss)
    else:
        share = max(share, miss)
    return theirs, miss <= (0.1 if is_kelvin else 1e-3)


for row in rows:
    case = row["case"]
    if row.get("part") in (1, 2):
        theirs, ok = near(row["foretold"], (case, row["quantity"], "-"), row["unit"] == "K")
        log.append({"ts": now, **{k: row[k] for k in ("part", "case", "rule", "quantity", "unit", "measured", "foretold", "rival")}, "second": theirs, "ok": ok})
    if row.get("part") == 1 and case == "rule":
        for name, ours, warm in (("without_a_mixture", row["rival"]["without_a_mixture"], False), ("boiling_k", row["boiling_k"], True)):
            theirs, ok = near(ours, ("rival", name, "-"), warm)
            log.append({"ts": now, "part": 1, "case": "rival", "quantity": name, "measured": None, "foretold": ours, "rival": None, "second": theirs, "ok": ok})
    if row.get("part") == 4:
        for name, ours in row.items():
            if name in ("part", "case"):
                continue
            theirs, ok = near(ours, (case, name, "-"), False)
            log.append({"ts": now, "part": 4, "case": case, "quantity": name, "measured": None, "foretold": ours, "rival": None, "second": theirs, "ok": ok})
    if "stage" in row:
        for name in ("kelvin", "liquid_kg_h", "vapor_kg_h"):
            near(row[name], (case, name, str(row["stage"])), name == "kelvin")
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
if compared != len(second):
    fail(4, f"{compared} numbers compared, and the second solver has {len(second)}")
if kelvin > 0.1 or share > 1e-3:
    fail(4, f"the solvers differ by {kelvin} K and {share} of a flow")

by = {(row["part"], row["case"]): row for row in rows if row.get("part") in (1, 2)}
rule, before = by[1, "rule"], by[2, "rule"]["degf"]
made, old, pure = rule["measured"], rule["rival"]["as_before"], rule["rival"]["without_a_mixture"]
miss = abs(rule["foretold"] - made)
part_1, part_2 = miss < (made - old) / 2 and miss < abs(pure - made), 690 <= before <= 750
for (part, case), row in by.items():
    shown = f"{row['foretold']:7.2f} vol% (plant {made:.0f}, as before {old:.0f}, without a mixture {pure:.2f})" if part == 1 else f"{row['degf']:7.1f} F needed before the rebuild (690 to 750)"
    print(f"part {part}  {'by the rule' if row['rule'] else 'seen afterwards'}  {case:<28}{shown}")
print(f"part 1 {'holds' if part_1 else 'fails'}, part 2 {'holds' if part_2 else 'fails'}")
if part_1 or not part_2:
    fail(5, "the outcome is not the recorded one: docs/twin.md says that part 1 fails and part 2 holds")
print(f"{compared} numbers solved twice: within {kelvin:.1e} K and {share:.1e} of a flow or yield")
PY
