#!/usr/bin/env python3
"""Write the BD-020 fixtures from the committed records, drafts and owner registry.

It never overwrites: an existing fixture with identical bytes is left alone, a differing one is a refusal.

Run once from the repository root: python3 tests/fixtures/bd_020/make_fixtures.py

Records (copies of registries/premise_attribution.toml with one field changed):
  records_lead_default.toml          honest twin: every record lead_default
  records_owner_nongoal03.toml       planted: NONGOAL-03 carries attribution = owner
  records_owner_all.toml             every record owner (valid only under ruled_full)
  records_owner_premises.toml        owner on the records that carry one of the four premises, lead_default elsewhere
  records_owner_adr022.toml          ADR-022 owner, the rest lead_default
  records_owner_adr022_nongoal03.toml ADR-022 and NONGOAL-03 owner

Owner-registry roots (each a minimal repository root: registries/owner_rulings.toml plus the ADR it names):
  ruled_all/            OPEN-OWN-15 Ruled{adr}; the ADR confirms all four premises (by premise key) and nothing else
  ruled_full/           OPEN-OWN-15 Ruled{adr}; the four premises plus NONGOAL-02, -04, -05 and -07 by record id
  ruled_adr022/         OPEN-OWN-15 Ruled{adr}; the ADR confirms only ADR-022 (partial ruling, X2 #22)
  ruled_adr_missing/    OPEN-OWN-15 Ruled{adr}; the ADR file is absent
  ruled_digest_differs/ OPEN-OWN-15 Ruled{adr}; the row's adr_blake3 is not the file's digest

Planted drafts (each replaces DRAFT-foil-ids.md in a copy of the seven committed drafts; the tests build the copies):
  drafts_planted/no_ratifier.md, empty_unblocks.md, self_numbered.md, freezes.md, unknown_bead.md
"""
import os
import re
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
RECORDS = os.path.join(ROOT, "registries/premise_attribution.toml")
OWNER = os.path.join(ROOT, "registries/owner_rulings.toml")
FOIL = os.path.join(ROOT, "docs/adr/drafts/DRAFT-foil-ids.md")


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def write_new(rel, text):
    path = os.path.join(HERE, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        with open(path, encoding="utf-8") as fh:
            if fh.read() == text:
                return
        sys.exit(f"refusing to overwrite {rel}: it exists with different bytes")
    with open(path, "x", encoding="utf-8") as fh:
        fh.write(text)


def set_attribution(text, owner_ids):
    """Flip `attribution` to owner for the records in owner_ids; every other record stays lead_default."""
    out, cur = [], None
    for line in text.split("\n"):
        m = re.match(r'^id = "([^"]+)"$', line)
        if m:
            cur = m.group(1)
        if line.startswith("attribution = ") and cur is not None:
            line = 'attribution = "owner"' if cur in owner_ids else 'attribution = "lead_default"'
        out.append(line)
    return "\n".join(out)


def own15_row():
    with open(OWNER, encoding="utf-8") as fh:
        text = fh.read()
    blocks = re.split(r"(?m)^(?=\[\[ruling\]\])", text)
    row = next(b for b in blocks if 'id = "OPEN-OWN-15"' in b)
    # keep the row and its sub-tables ([ruling.decide_by], [ruling.blocks], ...) up to the next [[ruling]]
    return row.rstrip() + "\n"


def ruled_registry(adr, adr_digest):
    row = own15_row()
    row = row.replace('status = "Default"', 'status = "Ruled"', 1)
    row = row.replace('in_force = "until ADR"', f'adr = "{adr}"\nadr_blake3 = "{adr_digest}"\nin_force = "ruled"', 1)
    assert 'status = "Ruled"' in row and "adr_blake3" in row
    return ("# BD-020 fixture: OPEN-OWN-15 as if ruled. Not the real registry.\n"
            '[registry]\nschema = "forl.owner_rulings.v1"\n\n' + row)


def adr_text(confirms):
    return ("# ADR-030: OPEN-OWN-15 premise ruling (BD-020 fixture, not a real ruling)\n\n"
            "Ruling on OPEN-OWN-15 (C023, C024).\n\n"
            f"Confirms: {', '.join(confirms)}\n")


def main():
    with open(RECORDS, encoding="utf-8") as fh:
        rec = fh.read()
    ids = re.findall(r'(?m)^id = "([^"]+)"$', rec)
    write_new("records_lead_default.toml", set_attribution(rec, set()))
    write_new("records_owner_nongoal03.toml", set_attribution(rec, {"NONGOAL-03"}))
    write_new("records_owner_all.toml", set_attribution(rec, set(ids)))
    write_new("records_owner_adr022.toml", set_attribution(rec, {"ADR-022"}))
    four_keys = ("no_real_time_control", "no_private_data_at_start", "no_fork", "loss_ordering")
    premised = {r["id"] for r in tomllib.loads(rec)["record"] if r["premise"] in four_keys}
    assert premised == {"NONGOAL-01", "NONGOAL-03", "NONGOAL-06", "ADR-022", "DATA-LANES"}, premised
    write_new("records_owner_premises.toml", set_attribution(rec, premised))
    write_new("records_owner_adr022_nongoal03.toml", set_attribution(rec, {"ADR-022", "NONGOAL-03"}))

    adr = "docs/adr/ADR-030-premises.md"
    four = adr_text(list(four_keys))
    full = adr_text(list(four_keys) + ["NONGOAL-02", "NONGOAL-04", "NONGOAL-05", "NONGOAL-07"])
    only022 = adr_text(["ADR-022"])
    write_new(f"ruled_all/{adr}", four)
    write_new("ruled_all/registries/owner_rulings.toml", ruled_registry(adr, b3(four.encode())))
    write_new(f"ruled_full/{adr}", full)
    write_new("ruled_full/registries/owner_rulings.toml", ruled_registry(adr, b3(full.encode())))
    write_new(f"ruled_adr022/{adr}", only022)
    write_new("ruled_adr022/registries/owner_rulings.toml", ruled_registry(adr, b3(only022.encode())))
    write_new("ruled_adr_missing/registries/owner_rulings.toml", ruled_registry(adr, b3(four.encode())))
    write_new(f"ruled_digest_differs/{adr}", four)
    write_new("ruled_digest_differs/registries/owner_rulings.toml", ruled_registry(adr, "0" * 64))

    with open(FOIL, encoding="utf-8") as fh:
        foil = fh.read()

    def planted(old, new):
        assert foil.count(old) == 1, old
        return foil.replace(old, new)

    write_new("drafts_planted/no_ratifier.md", planted('ratifier = { role = "lead", ruling_id = "ADR-025" }\n', ""))
    write_new("drafts_planted/empty_unblocks.md", planted('unblocks = ["BD-167"]', "unblocks = []"))
    write_new("drafts_planted/self_numbered.md", planted('number = "unassigned"', 'number = "ADR-030"'))
    write_new("drafts_planted/freezes.md", planted('status = "Draft"', 'status = "Draft"\nfreeze = true'))
    write_new("drafts_planted/unknown_bead.md", planted('unblocks = ["BD-167"]', 'unblocks = ["BD-999"]'))
    print("wrote the BD-020 fixtures")


if __name__ == "__main__":
    main()
