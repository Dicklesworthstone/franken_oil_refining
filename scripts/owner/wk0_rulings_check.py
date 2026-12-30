#!/usr/bin/env python3
"""Rulings packet consistency check (RC-08).

Usage: wk0_rulings_check.py [--root DIR] [--self-test]

- The owner table of `docs/owner/wk0_rulings.md` equals section 9 of `docs/delivery/bridge_plan.md`.
- Each decision's state starts with `Ruled: ADR-030 <letters>` or `Ruled: ADR-031 <letters>`, `Allowed` or `Default`. Every
  letter is a row of that record's table, and no two decisions cite one letter.
- An `OPEN-*` item named in a `Default` row has status `Default` in `registries/owner_rulings.toml`; in a `Ruled` row it
  has status `Ruled` and names the ADR.
- Every bead count in the packet is stated once, with the deferred part no larger than the count.

Prints one JSON line per decision and a summary. Exit 0 pass, 5 unreadable input, 8 findings.
"""
import argparse
import json
import pathlib
import re
import sys
import tempfile
import tomllib

PACKET = "docs/owner/wk0_rulings.md"
PLAN = "docs/delivery/bridge_plan.md"
ADR = "docs/adr/ADR-030-wk0-owner-rulings.md"
ADRS = {"030": ADR, "031": "docs/adr/ADR-031-owner-rulings.md"}
REGISTRY = "registries/owner_rulings.toml"
HEAD = "| By | Decision or action | State"


def rows(text: str, head: str) -> list[list[str]]:
    """The body rows of the one table whose header line starts with `head`."""
    lines = text.splitlines()
    at = [i for i, x in enumerate(lines) if x.startswith(head)]
    if len(at) != 1:
        raise ValueError(f"expected one table starting {head!r}, found {len(at)}")
    out = []
    for x in lines[at[0] + 2:]:
        if not x.startswith("|"):
            break
        out.append([c.strip() for c in x.strip().strip("|").split("|")])
    return out


def check(root: pathlib.Path) -> tuple[list[dict], list[str]]:
    read = lambda rel: (root / rel).read_text(encoding="utf-8")
    packet = read(PACKET)
    status = {r["id"]: r for r in tomllib.loads(read(REGISTRY))["ruling"]}
    letters = {(n, r[0]) for n, rel in ADRS.items() for r in rows(read(rel), "| # | Question |")}
    table, bad, seen, log = rows(packet, HEAD), [], {}, []
    if table != rows(read(PLAN), HEAD):
        bad.append(f"the owner tables of {PACKET} and {PLAN} differ")
    for by, decision, state, _ in table:
        m = re.match(r"(Default|Allowed|Ruled: ADR-(030|031) ([A-Z](?:, [A-Z])*))(?=\.| |$)", state)
        if not m:
            bad.append(f"{decision}: state {state[:60]!r} is neither Default, Allowed nor a ruling")
            continue
        record, cited = m.group(2), m.group(3).split(", ") if m.group(3) else []
        for x in cited:
            if (record, x) not in letters:
                bad.append(f"{decision}: ADR-{record} has no row {x}")
            if (record, x) in seen:
                bad.append(f"{decision}: ADR-{record} {x} is already cited by {seen[record, x]!r}")
            seen[record, x] = decision
        for item in re.findall(r"OPEN-[A-Z0-9]+-\d{2}", decision):
            want = "Ruled" if cited else "Default"
            row = status.get(item)
            if row is None or row["status"] != want or (cited and pathlib.Path(row.get("adr", "")).name != pathlib.Path(ADRS[record]).name):
                bad.append(f"{decision}: {item} should be {want} in {REGISTRY}")
        log.append({"kind": "decision", "by": by, "decision": decision, "state": m.group(1), "adr_rows": cited})
    beads = []
    for bead, waiting, deferred in rows(packet, "| Bead | Waiting |"):
        beads += re.findall(r"(?:BD|RC)-\d+", bead)
        if int(deferred) > int(waiting.split()[0]):
            bad.append(f"{bead}: {deferred} deferred of {waiting}")
    if len(beads) != len(set(beads)):
        bad.append("a bead count is stated twice")
    return log, bad


def self_test(root: pathlib.Path) -> None:
    """Each planted change to a copy of the live files must be found, and the honest copy must pass."""
    files = {rel: (root / rel).read_text(encoding="utf-8") for rel in (PACKET, PLAN, *ADRS.values(), REGISTRY)}
    plants = [
        ("honest", None, "", "", 0),
        ("plan table drifts", PLAN, "| 2026-12-31 | Allow", "| 2026-12-30 | Allow", 1),
        ("state without a ruling", PACKET, "Ruled: ADR-030 F.", "Agreed.", 1),
        ("letter that the ADR lacks", ADR, "\n| F | ", "\n| Z | ", 1),
        ("letter that the second ADR lacks", ADRS["031"], "\n| C | ", "\n| Z | ", 1),
        ("open item recorded as ruled", REGISTRY, 'id = "OPEN-DATA-03"', 'id = "OPEN-DATA-09"', 1),
        ("deferred above the count", PACKET, "| BD-026 | 506 | 22 |", "| BD-026 | 506 | 522 |", 1),
    ]
    for name, rel, old, new, want in plants:
        with tempfile.TemporaryDirectory() as d:
            for f, text in files.items():
                if f == rel:
                    assert text.count(old) >= 1, name
                    text = text.replace(old, new, 1)
                p = pathlib.Path(d, f)
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(text, encoding="utf-8")
            _, bad = check(pathlib.Path(d))
        assert bool(bad) == bool(want), (name, bad)
        print(json.dumps({"kind": "self_test", "case": name, "findings": len(bad)}))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[2])
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    try:
        if args.self_test:
            self_test(args.root)
        log, bad = check(args.root)
    except (OSError, ValueError, tomllib.TOMLDecodeError) as e:
        print(f"wk0_rulings_check: {e}", file=sys.stderr)
        return 5
    for x in log:
        print(json.dumps(x, ensure_ascii=False))
    for x in bad:
        print(f"finding: {x}", file=sys.stderr)
    print(json.dumps({"kind": "summary", "check": "rulings packet consistency check", "decisions": len(log), "findings": len(bad)}))
    return 8 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
