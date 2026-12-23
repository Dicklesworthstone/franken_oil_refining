#!/usr/bin/env bash
# RC-09.3 end to end: what a seat is sent does not depend on what it must not know.
#
#   rc_09_port.sh OUT [TWINS]
#
# Plays TWINS (300) twins of the made-up month in each of three arrangements for an idle and for a moving pair of seats, and the
# same with two planted faults. Writes to OUT/<triple>/: totals.csv, refusals.csv (one row for each refusal that a seat met: seat,
# move, code, the first twin that differs there and its first differing byte), fields.csv (in how many twins each hidden field had
# another value), ranges.csv and planted.csv. Exit 0 if no twin differs, all balance, every hidden field was drawn again and both
# faults are found; 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_09_port.sh OUT [TWINS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
out=$1/$triple
mkdir -p "$out"
cargo build --locked -p forl-world --example provisional_twins
twins() { cargo run --locked -q -p forl-world --example provisional_twins -- "$@"; }
status=0
twins twins "${2:-300}" > "$out/twins.txt" || status=8
twins planted > "$out/planted.txt" || status=8
exec python3 -I - "$out" "$status" "${2:-300}" <<'EOF'
import csv, pathlib, sys

out, status, twins = pathlib.Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
tables = {}
for source in ["twins.txt", "planted.txt"]:
    name = None
    for line in (out / source).read_text().splitlines():
        if line.startswith("# file "):
            name = line.removeprefix("# file ")
            tables[name] = []
        else:
            tables[name].append(line)
    (out / source).unlink()
for name, lines in tables.items():
    (out / name).write_text("\n".join(lines) + "\n")
rows = {name: list(csv.DictReader(lines)) for name, lines in tables.items()}
problems = []
# An idle pair ships nothing, gives no orders and changes nothing by abstaining.
IDLE = {"Control.loaded", "Control.shipped", "DecisionCoordinator.history", "NativeOrderRuntime.history"}
for row in rows["totals.csv"]:
    who = f"({row['arrangement']}) {row['actor']}"
    print(f"{who}: {row['twins']} twins, {row['different']} differ, {row['unbalanced']} do not balance; {row['messages']} messages, {row['bytes']} bytes")
    if int(row["twins"]) != twins or row["different"] != "0" or row["unbalanced"] != "0":
        problems.append(who)
    fields = [f for f in rows["fields.csv"] if (f["arrangement"], f["actor"]) == (row["arrangement"], row["actor"])]
    still = [f["hidden_field"] for f in fields if f["twins_with_another_value"] == "0"]
    print(f"  {len(fields) - len(still)} of {len(fields)} hidden fields had other values" + (f"; the same in all: {' '.join(still)}" if row["arrangement"] != "b" and still else ""))
    # In (b) most numbers have to stay.
    if not fields or len(still) == len(fields) or (row["arrangement"] != "b" and set(still) != (IDLE if row["actor"] == "Idle" else set())):
        problems.append(f"{who}: hidden fields not drawn again")
found = {(r["fault"], r["arrangement"], r["actor"]): r for r in rows["planted.csv"] if r["first_twin"] != "none"}
expected = {("RefusalText", "a", "Moving"), ("RefusalText", "c", "Moving"), ("LabResult", "c", "Idle"), ("LabResult", "c", "Moving")}
for key, row in found.items():
    print(f"planted {key[0]} in ({key[1]}) {key[2]}: found in twin {row['first_twin']}, narrowed to {row['hidden_numbers']}")
if set(found) != expected or any(r["first_twin"] != "0" or not r["hidden_numbers"].startswith("tank-1/") for r in found.values()):
    problems.append("the planted faults")
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else status)
EOF
