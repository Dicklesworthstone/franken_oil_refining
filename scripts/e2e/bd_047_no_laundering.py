"""Steps 2 and 3 of scripts/e2e/bd_047_no_laundering.sh, which describes them. Usage: bd_047_no_laundering.py LIVENESS HISTORIES

Exit 0, or the number of the first step that does not hold.
"""
import json
import sys

LAWS = {"NL-1", "NL-2", "NL-3", "NL-4", "NL-5", "NL-6", "NL-7", "NL-8", "LN-1", "LN-2", "LN-2a", "LN-4", "LN-5"}
# NL-3 and NL-8 are no defects of a history: a signature and a score have tests of their own.
IN_HISTORIES = LAWS - {"NL-3", "NL-8"}


def verdict(step, what, missing):
    print(f"step {step}: {what}: {'holds' if not missing else 'DOES NOT HOLD: ' + ', '.join(sorted(missing))}")
    if missing:
        sys.exit(step)


with open(sys.argv[1], encoding="utf-8") as file:
    rows = [json.loads(line) for line in file]
both = {row["arm"] for row in rows if row["planted"]["exit"] != 0 and row["planted"]["key"] and len(row["honest"]) == 64}
verdict(2, f"{len(LAWS)} laws refuse their planted claim and take the honest one", LAWS ^ both | ({"a law twice"} if len(rows) != len(LAWS) else set()))

with open(sys.argv[2], encoding="utf-8") as file:
    counts = json.load(file)
rare = {law for law in IN_HISTORIES if counts["planted_and_named"].get(law, 0) < 1_000}
few = {f"only {counts['histories']} histories"} if counts["histories"] < 100_000 else set()
verdict(3, f"{counts['histories']} histories (seed {counts['seed']}, {counts['claims']} claims) break no law unseen", rare | few)
