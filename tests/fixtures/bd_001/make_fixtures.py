#!/usr/bin/env python3
"""Make the BD-001 planted fixtures from the committed registry. Fixtures are never overwritten: an existing file is
left alone and reported.

  planted_ruled_without_adr.toml   OPEN-OWN-02 marked Ruled, naming docs/adr/ADR-030-crate-prefix.md, which does not
                                   exist. Every digest is resealed, so the missing ADR file is the only defect (§69.1).
  planted_r1_04_owner_role.toml    OPEN-R1-04 with owner_role = "owner" (P3R-R1 row 40: it must be "lead").

Usage: make_fixtures.py [REGISTRY]   (default registries/owner_rulings.toml)
"""
import copy
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "scripts", "owner"))
import owner_rulings as orl  # noqa: E402


def planted(reg, rid, **changes):
    reg = copy.deepcopy(reg)
    row = next(r for r in reg["ruling"] if r["id"] == rid)
    for k, v in changes.items():
        if v is None:
            row.pop(k, None)
        else:
            row[k] = v
    if row.get("status") == "Ruled":
        row.pop("in_force", None)
    return orl.seal(reg)


def main(src):
    reg = orl.load(src)
    out = {}
    for name, reg2 in (
            ("planted_ruled_without_adr.toml",
             planted(reg, "OPEN-OWN-02", status="Ruled", adr="docs/adr/ADR-030-crate-prefix.md")),
            ("planted_r1_04_owner_role.toml", planted(reg, "OPEN-R1-04", owner_role="owner"))):
        path = os.path.join(HERE, name)
        if os.path.exists(path):
            out[name] = "exists (left alone)"
            continue
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(orl.dump_registry(reg2))
        out[name] = orl.b3_file(path)
    print(json.dumps({"source": os.path.relpath(src), "source_blake3": orl.b3_file(src), "fixtures": out}))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else
                  os.path.join(HERE, "..", "..", "..", "registries", "owner_rulings.toml")))
