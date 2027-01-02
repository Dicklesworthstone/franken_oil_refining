#!/usr/bin/env bash
# BD-176.1 end to end: the lifted reconciliation engine gives mining's answers and FORL's codes, and each file is its original but for the declared changes. The
# tests that carry the bead's criteria pass, each by its name, and then the example reconciles the plan's month at a mill as a program.
#
# Usage: scripts/e2e/bd_176_1_lift.sh [OUT]. OUT is evidence/BD-176.1 if nothing is said. For budget, exit codes and files of the tests see named_tests.py.
# OUT/<triple>/example.txt has the example's answers. Exit 4 if one of them is another than it should be, or if the workspace knows a crate of mining's.
set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=${1:-evidence/BD-176.1}
python3 -I scripts/e2e/named_tests.py BD-176.1 bd_176_1_lift "$OUT" <<'TABLE'
forl-recon bd_176_1 gb24_exact gb25_refuses_205 gb25_post_audit upstream_diff code_map_complete no_fmine_numerics_or_flow over_budget_903 a_search_pays_for_every_round_it_may_take cap_not_carried_over_known_answer digests_and_the_normal_law_are_the_published_ones
forl-recon bd_176_1_upstream
xtask bd_176_1 lint_l7_headers lint_l7_exits_69_7 lint_l7_roster_row
TABLE
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$OUT/$TRIPLE/example.txt" <<'PY'
import json, pathlib, subprocess, sys

said, bad = [], []


def example(file, budget=None):
    made = json.loads(pathlib.Path("tests/fixtures/bd_176_1", file).read_text())
    made.pop("budget") if budget == "none" else made.update(budget=budget or made["budget"])
    path = pathlib.Path(sys.argv[1]).with_suffix(".json")
    path.write_text(json.dumps(made))
    done = subprocess.run(["cargo", "run", "--locked", "-q", "-p", "forl-recon", "--example", "reconcile", path], capture_output=True, text=True)
    path.unlink()
    said.append(f"$ reconcile {file}, budget {budget or 'as it stands there'}: exit {done.returncode}\n{done.stdout}{done.stderr}")
    return done


def check(what, ok):
    said.append(f"{'ok' if ok else 'WRONG'}: {what}\n")
    bad.extend([] if ok else [what])


done = example("mill_month.json")
rows = {row["meter"]: row for row in map(json.loads, done.stdout.splitlines()) if "meter" in row}
check("the month at the mill", done.returncode == 0 and {name: round(row["reconciled"]) for name, row in rows.items()} == {"trucks": 988909, "mill": 961136, "stockpile": 27773})
done = example("mill_month.json", 1)
check("one multiplication is too few", done.returncode == 4 and "FORL-REF-903" in done.stderr)
done = example("mill_month.json", "none")
check("nobody declared a budget", done.returncode == 2 and "FORL-REF-919" in done.stderr)
known = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"], capture_output=True, text=True, check=True).stdout)
check("no crate of mining's in the workspace", not [one["name"] for one in known["packages"] if one["name"].startswith("fmine")])
pathlib.Path(sys.argv[1]).write_text("".join(said))
print("".join(said), end="")
sys.exit(4 if bad else 0)
PY
