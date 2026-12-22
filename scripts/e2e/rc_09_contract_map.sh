#!/usr/bin/env bash
# RC-09.1: docs/delivery/gym_contract_map.md has one row, with a verdict, for every public item of the contract between the
# gym and the world. Exit 0 if so, 8 if a row is missing, stale or doubled, or if more than a third are conflicts.
# With a file name it also writes the record there.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I - "$@" <<'EOF'
import collections, json, pathlib, re, subprocess, sys

SOURCES = ["contract.rs", "gym.rs"]
TRAITS = ["WorldRunner", "ActorPort", "SeatAgent"]
STRUCTS = ["Snapshot", "StepReport", "WakeSet", "MoveReceipt", "BalanceReport", "PeriodClose", "ChannelValue", "DecisionCardLite"]
VERDICTS = ["exact", "convertible", "unavailable", "conflict"]

root = pathlib.Path("crates/forl-gym-contract/src")
code = "\n".join((root / name).read_text() for name in SOURCES)
code = re.sub(r"//[^\n]*", "", code)


def body(head):
    """The text between the braces that follow `head`, which must occur once."""
    found = [m.end() for m in re.finditer(re.escape(head) + r"\s*\{", code)]
    if len(found) != 1:
        sys.exit(f"rc_09_contract_map: `{head}` occurs {len(found)} times in the contract")
    depth, at = 1, found[0]
    while depth:
        depth += {"{": 1, "}": -1}.get(code[at], 0)
        at += 1
    return code[found[0]:at - 1]


items = []
for name in TRAITS:
    for method, arguments in re.findall(r"fn (\w+)\s*\((.*?)\)\s*(?:->|;)", body(f"pub trait {name}"), re.S):
        items.append(f"{name}::{method}")
        items += [f"{name}::{method}.{a}" for a in re.findall(r"(\w+)\s*:(?!:)", arguments)]
for name in STRUCTS:
    items += [f"{name}::{field}" for field in re.findall(r"pub (\w+)\s*:", body(f"pub struct {name}"))]
moves = body("pub enum AgentMove")
for variant, fields in re.findall(r"^    (\w+)(?:\([^)]*\)|\s*\{(.*?)\})?,", moves, re.S | re.M):
    items.append(f"AgentMove::{variant}")
    items += [f"AgentMove::{variant}.{field}" for field in re.findall(r"(\w+)\s*:(?!:)", fields)]
items += [f"MoveBatch::{method}" for method in re.findall(r"pub (?:const )?fn (\w+)", body("impl MoveBatch"))]

rows = collections.Counter()
record = []
verdicts = collections.Counter()
wrong = []
for line in pathlib.Path("docs/delivery/gym_contract_map.md").read_text().splitlines():
    cells = [cell.strip() for cell in line.split(" | ")]
    item = re.fullmatch(r"\| `([\w:.]+)`", cells[0])
    if not item:
        continue
    rows[item[1]] += 1
    if len(cells) != 4 or cells[1] not in VERDICTS or not cells[3].strip("| "):
        wrong.append(f"no verdict or no action: {item[1]}")
    verdicts[cells[1]] += 1
    record.append({"item": item[1], "verdict": cells[1]})

wrong += [f"no row: {item}" for item in items if item not in rows]
wrong += [f"not in the contract: {item}" for item in rows if item not in items]
wrong += [f"{count} rows: {item}" for item, count in rows.items() if count > 1]
if 3 * verdicts["conflict"] > len(items):
    wrong.append("more than a third are conflicts: the design question goes to the owner")
print(f"contract map check: {len(items)} public items, " + ", ".join(f"{verdicts[v]} {v}" for v in VERDICTS))
print("\n".join(wrong) or "every item has one row")
if len(sys.argv) > 1:
    head = subprocess.run(["git", "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip()
    result = {"check": "contract map check", "commit": head, "exit": 8 if wrong else 0, "problems": wrong,
              "counts": {v: verdicts[v] for v in VERDICTS}, "rows": record}
    pathlib.Path(sys.argv[1]).write_text(json.dumps(result, indent=1) + "\n")
sys.exit(8 if wrong else 0)
EOF
