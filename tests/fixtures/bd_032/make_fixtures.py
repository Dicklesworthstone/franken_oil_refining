#!/usr/bin/env python3
"""Make the BD-032 fixtures and record the standalone checkers' verdicts on them. An existing fixture is never
overwritten: it is left alone and reported. A verdict file that already exists is compared with a fresh run, and a
difference fails (exit 1) without touching the file.

Owner rulings (planted from the committed registry with BD-001's own `seal`, so each holds one defect):
  planted_default_missing.toml          OPEN-OWN-05 has no `default` (its row digest resealed)
  planted_blocker_unflagged.toml        OPEN-OWN-04, a §69.4 durable-output blocker, has durable_output_blocker = false
  planted_default_digest_missing.toml   OPEN-OWN-07 has no `default_digest` (its row digest resealed)
  planted_personal_email.toml           OPEN-OWN-09's decider carries an e-mail address
  planted_adjudication_alias.toml       OPEN-OWN-03 lists the adjudication citation INT-cc3-7 as an alias
  -> day1_expected.jsonl: scripts/owner/owner_rulings.py `check` on these, on BD-001's two fixtures and on the
     committed registry, with the plan and the bead map, as {fixture, fixture_blake3, exit, rejections}.

Other registries (text edits of the committed files, or small synthetic files):
  tenants_honest.toml, planted_tenants_numeric_id.toml, planted_tenants_float_id.toml,
  planted_tenants_unknown_field.toml, planted_tenants_duplicate.toml;
  planted_refusals_unknown_field.toml, planted_human_budget_missing_field.toml,
  planted_milestones_schema_version.toml, planted_premise_unpadded_id.toml, aliases_zero_padding.toml.

Archive snapshots (BD-002's row rules; rows trimmed from the committed registry):
  archive_honest_two_part.toml          WK0-03, two Captured parts
  archive_wk0_05_partial.toml           WK0-05, one Captured part and one SourceGone part with a mirror; status Partial
  planted_archive_duplicate_row.toml    two WK0-09 rows
  planted_archive_part_unlisted.toml    a WK0-03 file whose part is not in parts
  planted_archive_captured_sourcegone.toml  WK0-05 declared Captured with a SourceGone part
  -> bd002_crosscheck.jsonl: the `902 registry_load_rejected` problems scripts/archive/forl_archive.py's
     inspect_snapshot reports per row (its other problems need the intake and are left out).

Usage: make_fixtures.py   (run from anywhere; paths are relative to the repository root)
"""
import copy
import json
import os
import re
import sys
import tempfile
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(REPO, "scripts", "owner"))
sys.path.insert(0, os.path.join(REPO, "scripts", "archive"))
import owner_rulings as orl  # noqa: E402
import forl_archive as fa  # noqa: E402

PLAN = os.path.join(REPO, "planning", "plan_parts", "13_partX.md")
BEAD_MAP = os.path.join(REPO, "planning", "beads_conversion", "bd_map.json")
made = {}


def rel(p):
    return os.path.relpath(p, REPO)


def write_new(name, text):
    path = os.path.join(HERE, name)
    if os.path.exists(path):
        made[name] = "exists (left alone)"
        return path
    with open(path, "x", encoding="utf-8") as fh:
        fh.write(text)
    made[name] = orl.b3_file(path)
    return path


# ── owner rulings ───────────────────────────────────────────────────────────────────────────────────────────────
def planted(reg, rid, change):
    reg = copy.deepcopy(reg)
    row = next(r for r in reg["ruling"] if r["id"] == rid)
    change(row)
    for r in reg["ruling"]:
        if "default" in r:
            if "default_digest" in r:
                r["default_digest"] = orl.default_digest(r["default"])
        r["row_digest"] = orl.row_digest(r)
    reg["registry"]["row_count"] = len(reg["ruling"])
    return orl.dump_registry(reg)


def owner_fixtures():
    reg = orl.load(os.path.join(REPO, "registries", "owner_rulings.toml"))
    cases = {
        "planted_default_missing.toml": ("OPEN-OWN-05", lambda r: r.pop("default")),
        "planted_blocker_unflagged.toml": ("OPEN-OWN-04", lambda r: r.update(durable_output_blocker=False)),
        "planted_default_digest_missing.toml": ("OPEN-OWN-07", lambda r: r.pop("default_digest")),
        "planted_personal_email.toml": ("OPEN-OWN-09", lambda r: r.update(decider="owner (jane.doe@example.org)")),
        "planted_adjudication_alias.toml": ("OPEN-OWN-03", lambda r: r.update(alias=r["alias"] + ["INT-cc3-7"])),
    }
    for name, (rid, change) in cases.items():
        write_new(name, planted(reg, rid, change))
    targets = [os.path.join(REPO, "registries", "owner_rulings.toml"),
               os.path.join(REPO, "tests", "fixtures", "bd_001", "planted_ruled_without_adr.toml"),
               os.path.join(REPO, "tests", "fixtures", "bd_001", "planted_r1_04_owner_role.toml")]
    targets += [os.path.join(HERE, n) for n in cases]
    lines = [json.dumps({"kind": "header", "checker": "scripts/owner/owner_rulings.py",
                         "checker_blake3": orl.b3_file(os.path.join(REPO, "scripts", "owner", "owner_rulings.py")),
                         "plan": rel(PLAN), "plan_blake3": orl.b3_file(PLAN),
                         "bead_map": rel(BEAD_MAP), "bead_map_blake3": orl.b3_file(BEAD_MAP)}, sort_keys=True,
                        ensure_ascii=False)]
    for t in targets:
        rej, _ = orl.check(t, root=REPO, plan_path=PLAN, bead_map=BEAD_MAP)
        lines.append(json.dumps({"kind": "verdict", "fixture": rel(t), "fixture_blake3": orl.b3_file(t),
                                 "exit": rej.exit_code(), "rejections": rej.items}, sort_keys=True,
                                ensure_ascii=False))
    return "\n".join(lines) + "\n"


# ── other registries ────────────────────────────────────────────────────────────────────────────────────────────
def read(name):
    with open(os.path.join(REPO, "registries", name), encoding="utf-8") as fh:
        return fh.read()


def insert_after_first(text, header, line):
    i = text.index(header + "\n") + len(header) + 1
    return text[:i] + line + "\n" + text[i:]


def drop_first(text, pattern):
    m = re.search(pattern, text, re.M)
    return text[:m.start()] + text[m.end():]


TENANTS = '''schema = "forl.tenants.v1"

[[tenant]]
tenant = "acme-refining"
region = "us-gulf"

[[tenant]]
tenant = "acme-refining"
region = "nw-europe"

[[tenant]]
tenant = "borealis-trading"
region = "us-gulf"
'''


def other_fixtures():
    write_new("tenants_honest.toml", TENANTS)
    write_new("planted_tenants_numeric_id.toml", TENANTS.replace('tenant = "borealis-trading"', "tenant = 42"))
    write_new("planted_tenants_float_id.toml", TENANTS.replace('region = "nw-europe"', "region = 7.0"))
    write_new("planted_tenants_unknown_field.toml",
              TENANTS.replace('region = "nw-europe"\n', 'region = "nw-europe"\nmarket = "nwe-crude"\n'))
    write_new("planted_tenants_duplicate.toml", TENANTS + '\n[[tenant]]\ntenant = "acme-refining"\nregion = "us-gulf"\n')
    write_new("planted_refusals_unknown_field.toml",
              insert_after_first(read("refusals.toml"), "[[refusal]]", 'severity = "high"'))
    write_new("planted_human_budget_missing_field.toml", drop_first(read("human_budget.toml"), r"^quota = .*\n"))
    ms = read("milestones.toml")
    assert ms.count('schema = "forl.milestones.v1"') == 1
    write_new("planted_milestones_schema_version.toml",
              ms.replace('schema = "forl.milestones.v1"', 'schema = "forl.milestones.v2"'))
    pa = read("premise_attribution.toml")
    assert pa.count('owner_ruling = "OPEN-OWN-15"') == 1
    write_new("planted_premise_unpadded_id.toml", pa.replace('owner_ruling = "OPEN-OWN-15"', 'owner_ruling = "OPEN-OWN-1"'))
    write_new("aliases_zero_padding.toml", read("aliases.toml") + '''
[[alias]]
source = "INV-WAR-1"
target = 902
plan_text = "fixture (BD-032): an exact-string alias; INV-WAR-1 and INV-WAR-01 are distinct keys"

[[alias]]
source = "INV-WAR-01"
target = 506
plan_text = "fixture (BD-032): the zero-padded spelling is a different alias, never a normalised duplicate"
''')


# ── archive snapshots ───────────────────────────────────────────────────────────────────────────────────────────
def tq(s):
    return json.dumps(s, ensure_ascii=False)


def tval(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, float):
        return repr(v)
    if isinstance(v, str):
        return tq(v)
    if isinstance(v, list):
        return "[" + ", ".join(tval(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{" + ", ".join(f"{tkey(k)} = {tval(x)}" for k, x in v.items()) + "}"
    raise TypeError(type(v).__name__)


def tkey(k):
    return k if re.match(r"^[A-Za-z0-9_-]+$", k) else tq(k)


def dump_archive(doc):
    out = ["# BD-032 fixture: rows trimmed from registries/archive_snapshots.toml (made by make_fixtures.py)", ""]
    out.append("[designation]")
    for k, v in doc["designation"].items():
        out.append(f"{tkey(k)} = {tval(v)}")
    for row in doc["snapshot"]:
        out += ["", "[[snapshot]]"]
        for k, v in row.items():
            if k in ("parts", "files"):
                out.append(f"{k} = [")
                out += [f"  {tval(x)}," for x in v]
                out.append("]")
            else:
                out.append(f"{tkey(k)} = {tval(v)}")
    return "\n".join(out) + "\n"


def trim(row, per_part=2):
    row = copy.deepcopy(row)
    kept, seen = [], {}
    for f in row["files"]:
        if seen.get(f["part"], 0) < per_part:
            kept.append(f)
            seen[f["part"]] = seen.get(f["part"], 0) + 1
    row["files"] = kept
    return row


def archive_fixtures():
    with open(os.path.join(REPO, "registries", "archive_snapshots.toml"), "rb") as fh:
        doc = tomllib.load(fh)
    rows = {r["snapshot_id"]: r for r in doc["snapshot"]}
    base = {"designation": doc["designation"]}
    w03 = trim(rows["WK0-03"])
    w05 = copy.deepcopy(w03)
    w05["snapshot_id"] = "WK0-05"
    gone = w05["parts"][1]
    gone["status"] = "SourceGone"
    gone["mirror"] = "https://web.archive.org/web/2026/https://example.invalid/basicplus/"
    gone["missing"] = [f["path"] for f in w05["files"] if f["part"] == gone["part"]]
    w05["files"] = [f for f in w05["files"] if f["part"] != gone["part"]]
    w05["status"] = "Partial"
    w05["missing"] = gone["missing"]
    w09 = trim(rows["WK0-09"])
    unlisted = copy.deepcopy(w03)
    unlisted["files"][0]["part"] = "EPA-15:NotAPart"
    captured_gone = copy.deepcopy(w05)
    captured_gone["status"] = "Captured"
    captured_gone["missing"] = []
    cases = {
        "archive_honest_two_part.toml": [w03],
        "archive_wk0_05_partial.toml": [w05],
        "planted_archive_duplicate_row.toml": [w09, w09],
        "planted_archive_part_unlisted.toml": [unlisted],
        "planted_archive_captured_sourcegone.toml": [captured_gone],
    }
    lines = [json.dumps({"kind": "header", "checker": "scripts/archive/forl_archive.py inspect_snapshot",
                         "checker_blake3": orl.b3_file(os.path.join(REPO, "scripts", "archive", "forl_archive.py")),
                         "scope": "the `902 registry_load_rejected` problems only; the rest need the intake"},
                        sort_keys=True)]
    with tempfile.TemporaryDirectory() as intake:
        for name, snaps in cases.items():
            path = write_new(name, dump_archive({**base, "snapshot": snaps}))
            with open(path, "rb") as fh:
                parsed = tomllib.load(fh)["snapshot"]
            per_row = []
            for r in parsed:
                dup = sum(x["snapshot_id"] == r["snapshot_id"] for x in parsed) > 1
                problems = fa.inspect_snapshot(r, intake, duplicate=dup)["problems"]
                per_row.append({"snapshot_id": r["snapshot_id"],
                                "problems_902": [p for p in problems if p.startswith("902 ")]})
            lines.append(json.dumps({"kind": "verdict", "fixture": rel(path), "fixture_blake3": orl.b3_file(path),
                                     "rows": per_row}, sort_keys=True, ensure_ascii=False))
    return "\n".join(lines) + "\n"


def verdict_file(name, text):
    path = os.path.join(HERE, name)
    if os.path.exists(path):
        with open(path, encoding="utf-8") as fh:
            old = fh.read()
        if old != text:
            print(json.dumps({"error": f"{name} differs from a fresh run; left alone"}))
            return False
        made[name] = "exists (same as a fresh run)"
        return True
    with open(path, "x", encoding="utf-8") as fh:
        fh.write(text)
    made[name] = orl.b3_file(path)
    return True


def main():
    ok = verdict_file("day1_expected.jsonl", owner_fixtures())
    other_fixtures()
    ok = verdict_file("bd002_crosscheck.jsonl", archive_fixtures()) and ok
    print(json.dumps({"fixtures": made}, indent=1, sort_keys=True))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
