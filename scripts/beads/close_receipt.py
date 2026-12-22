#!/usr/bin/env python3
"""Write the close-time receipt for a bead, immediately before `br close` (BD-022 rule 5; X2 #23).

The receipt `evidence/<BEAD>/close_receipt.json` records the bead's blocking edges and each blocker's status as `br`
reports them at this instant, with the UTC and the HEAD commit. Its BLAKE3 is appended to the hash-chained ledger
`evidence/close_receipts.jsonl`, and the close reason cites it as `receipt:blake3:<digest>`.

`xtask lint close-reasons` decides "no close over an open blocker" from this receipt, never from the tracker's current
edges:
- a later reopen of a blocker does not invalidate a valid close;
- a later closure of a blocker does not validate a close made while it was open.

The script refuses (exit 8, and writes nothing) when a blocker is open, so a receipt always records a closable state.

Usage: python3 scripts/beads/close_receipt.py <issue-id> [--policy FILE]
Prints the reason tokens to cite. Exits: 0 written; 8 an open blocker; 2 malformed br output or policy; 5 br or git
unreadable.
"""

import argparse
import datetime
import json
import os
import subprocess
import sys
import tomllib

SCHEMA = "forl.close_receipt.v1"
LEDGER_SCHEMA = "forl.close_receipt_ledger.v1"


def b3(data: bytes) -> str:
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def canonical_row(row):
    return json.dumps(row, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def br_show(issue):
    p = subprocess.run(["br", "show", issue, "--json"], capture_output=True, text=True)
    if p.returncode != 0:
        raise OSError(f"br show {issue} failed: {p.stderr.strip()[:300]}")
    d = json.loads(p.stdout)
    return d[0] if isinstance(d, list) else d


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("issue")
    ap.add_argument("--policy", default="registries/close_policy.toml")
    a = ap.parse_args(argv)
    try:
        with open(a.policy, "rb") as f:
            ev = tomllib.load(f)["evidence"]
        issue = br_show(a.issue)
        head = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError) as e:
        print(f"close_receipt: unreadable: {e}", file=sys.stderr)
        return 5
    except (tomllib.TOMLDecodeError, KeyError, json.JSONDecodeError) as e:
        print(f"close_receipt: malformed: {e}", file=sys.stderr)
        return 2
    bead = issue.get("external_ref") or ""
    if not bead.startswith(("BD-", "RC-")):
        print(f"close_receipt: {a.issue} has no BD- or RC- external ref", file=sys.stderr)
        return 2
    blockers = []
    for d in issue.get("dependencies", []):
        if d.get("dependency_type") != "blocks":
            continue
        dep = br_show(d["id"])
        blockers.append({"issue": d["id"], "bead": dep.get("external_ref"), "status": dep.get("status")})
    blockers.sort(key=lambda b: b["issue"])
    open_ = [b for b in blockers if b["status"] != "closed"]
    if open_:
        print(f"close_receipt: refused, open blocker(s): {', '.join(b['bead'] or b['issue'] for b in open_)}",
              file=sys.stderr)
        return 8
    utc = datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%S.%fZ")
    receipt = {"schema": SCHEMA, "bead": bead, "issue": a.issue, "utc": utc, "head": head, "blockers": blockers,
               "all_blockers_closed": True}
    data = (json.dumps(receipt, sort_keys=True, indent=1, ensure_ascii=False) + "\n").encode()
    path = os.path.join("evidence", bead, ev["receipt_file"])
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    digest = b3(data)
    ledger = ev["receipt_ledger"]
    prev, seq = "genesis", 0
    if os.path.exists(ledger):
        rows = [json.loads(ln) for ln in open(ledger, encoding="utf-8") if ln.strip()]
        if rows:
            prev, seq = rows[-1]["row_blake3"], rows[-1]["seq"] + 1
    row = {"schema": LEDGER_SCHEMA, "seq": seq, "bead": bead, "issue": a.issue, "receipt": path,
           "receipt_blake3": digest, "utc": utc, "prev": prev}
    row["row_blake3"] = b3(canonical_row(row).encode())
    with open(ledger, "a", encoding="utf-8") as f:
        f.write(json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n")
    print(f"receipt:blake3:{digest}")
    print(f"close_receipt: {path} written; ledger row {seq}; blockers {len(blockers)}, all closed", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
