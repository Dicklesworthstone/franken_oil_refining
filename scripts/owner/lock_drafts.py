#!/usr/bin/env python3
"""Registry-lock draft and attribution check (BD-020; plan §62.1, §69.2 OPEN-OWN-15; P-01).

The named evidence check of BD-020 (§72.2 rule 3), standalone at WK0. Once `forl-registry` exists, BD-032 ports it
into the compiled owner-ruling lint. Python 3.11+ stdlib (`tomllib`) plus the `b3sum` CLI.

Subcommands:
  drafts       check the seven registry-lock ADR drafts (docs/adr/drafts/DRAFT-*.md)
  attribution  check premise attribution (registries/premise_attribution.toml) against OPEN-OWN-15's status
  check        both
  liveness     run the planted-defect and honest-control fixtures; append a `gate` profile record
  deliver      append the `human` profile delivery records: one `draft_written` per draft and one `drafts_delivered`
  policy       print the policy decision for an action (it never reads attribution)

Draft rules:
- all seven topics present;
- status `Draft`, nothing frozen, number `unassigned`;
- exactly one ratifier route (an owner or lead role and a ruling id);
- a non-empty `unblocks` list naming known beads;
- non-empty decision, why and rejected fields;
- attribution `lead_default`, or `owner` only when the ratifier's ruling is `Ruled`.

Attribution rules:
- OPEN-OWN-15 `Default`: every record is `lead_default`.
- OPEN-OWN-15 `Ruled{adr}`: the ADR file exists and matches the row's `adr_blake3`. Its `Confirms:` line names what
  the ruling confirms: record ids (e.g. `ADR-022`) or premise keys (`no_real_time_control`, `no_private_data_at_start`,
  `no_fork`, `loss_ordering`; the four premises of OPEN-OWN-15). `owner` is valid only on a record whose id or premise
  is confirmed; every record outside that scope stays `lead_default`.
- Any other status fails.

Exits: 0 pass; 2 usage; 3 a draft or record fails a rule; 5 an input is missing or unparseable; 8 the ruling's ADR
digest differs. Budget: 1 core, <= 256 MiB, <= 60 s.
"""
import argparse
import datetime
import glob
import json
import os
import platform
import re
import subprocess
import sys
import tomllib

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOPICS = ("prefix", "refusal_registry", "time_triad", "component_ref", "stream_state", "world_index", "foil_ids")
RECORDS_REQUIRED = tuple(f"NONGOAL-0{i}" for i in range(1, 8)) + ("ADR-022", "DATA-LANES")
PREMISES = ("no_real_time_control", "no_private_data_at_start", "no_fork", "loss_ordering")  # OPEN-OWN-15's four
PREMISE_KEYS = PREMISES + ("mor_case_boundaries", "none")
ATTRIBUTIONS = ("lead_default", "owner")
ROLES = ("owner", "lead")
RULING = "OPEN-OWN-15"
ID_RE = re.compile(r"^(OPEN-[A-Z0-9]+-[A-Z0-9]+|ADR-\d{3}|BD-\d{3}(\.\d+)?|FE-\d{2})$")
BEAD_RE = re.compile(r"^BD-\d{3}(\.\d+)?$")
CONFIRMS_RE = re.compile(r"^\s*(?:[-*]\s*)?\**Confirms:\**\s*(.+)$", re.M)
GATE_ID = "BD-020-attribution-check"
BUDGET = {"cores": 1, "mem_mib": 256, "wall_s": 60}


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def b3_file(path):
    with open(path, "rb") as fh:
        return b3(fh.read())


def utc():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


class Result:
    def __init__(self):
        self.rows = []
        self.exit = 0

    def add(self, subject, rule, detail, code=3):
        self.rows.append({"subject": subject, "rule": rule, "detail": detail, "exit": code})
        # Precedence: an unreadable input (5) or a digest mismatch (8) outranks a rule failure (3).
        rank = {0: 0, 3: 1, 8: 2, 5: 3}
        if rank[code] > rank[self.exit]:
            self.exit = code

    def json(self):
        return {"exit": self.exit, "rejections": self.rows}


def bead_ids(bead_map):
    """The plan bead ids, from the BD-id -> br-id map that BD-001's checker also reads."""
    with open(bead_map, encoding="utf-8") as fh:
        return set(json.load(fh))


def load_draft(path):
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    parts = text.split("+++")
    if not text.startswith("+++") or len(parts) < 3:
        raise ValueError("no `+++` TOML front matter")
    return tomllib.loads(parts[1]), "+++".join(parts[2:])


def load_registry(path):
    with open(path, "rb") as fh:
        reg = tomllib.load(fh)
    rows = reg.get("ruling") or reg.get("rulings") or []
    return {r.get("id"): r for r in rows}


def check_drafts(drafts_dir, bead_map, owner_registry, res):
    try:
        known = bead_ids(bead_map)
    except (OSError, ValueError) as e:
        res.add(os.path.basename(bead_map), "bead_map_unreadable", str(e), 5)
        known = None
    try:
        owner_rows = load_registry(owner_registry)
    except (OSError, tomllib.TOMLDecodeError) as e:
        res.add(owner_registry, "owner_registry_unreadable", str(e), 5)
        owner_rows = {}
    seen, summary = {}, []
    files = sorted(glob.glob(os.path.join(drafts_dir, "DRAFT-*.md")))
    for f in files:
        name = os.path.basename(f)
        try:
            d, _body = load_draft(f)
        except (OSError, ValueError, tomllib.TOMLDecodeError) as e:
            res.add(name, "draft_unparseable", str(e), 5)
            continue
        topic = d.get("topic")
        if topic not in TOPICS:
            res.add(name, "draft_topic_unknown", f"topic {topic!r}; expected one of {', '.join(TOPICS)}")
            continue
        if topic in seen:
            res.add(name, "draft_duplicate", f"topic {topic} is also drafted in {seen[topic]}")
            continue
        seen[topic] = name
        if d.get("schema") != "forl.adr_draft.v1":
            res.add(name, "draft_schema", "schema must be forl.adr_draft.v1")
        if d.get("status") != "Draft":
            res.add(name, "draft_not_draft", f"status {d.get('status')!r}: a draft never rules or freezes (ADR-017)")
        for k in ("freeze", "frozen", "freezes"):
            if d.get(k):
                res.add(name, "draft_freezes", f"`{k}` is set: no draft freezes a schema before ADR-017's conditions")
        if d.get("number") != "unassigned" or re.match(r"^ADR-\d{3}", name):
            res.add(name, "draft_self_numbered", f"number {d.get('number')!r}: the lead assigns ADR numbers (§0.3)")
        rat = d.get("ratifier")
        if not isinstance(rat, dict) or rat.get("role") not in ROLES or not str(rat.get("ruling_id", "")).strip():
            res.add(name, "draft_no_ratifier", "exactly one ratifier route: { role = owner|lead, ruling_id = ... }")
        elif not ID_RE.match(rat["ruling_id"]):
            res.add(name, "draft_ratifier_id", f"ruling id {rat['ruling_id']!r} is not an OPEN-/ADR-/FE- id")
        unb = d.get("unblocks")
        if not isinstance(unb, list) or not unb:
            res.add(name, "draft_unblocks_empty", "a draft names the beads it unblocks")
        else:
            for b in unb:
                if not isinstance(b, str) or not BEAD_RE.match(b):
                    res.add(name, "draft_unblocks_id", f"{b!r} is not a BD id")
                elif known is not None and b not in known:
                    res.add(name, "draft_unblocks_unknown", f"{b} is not in the bead map")
        for w in d.get("waits_on", []):
            if not ID_RE.match(str(w)):
                res.add(name, "draft_waits_on_id", f"{w!r} is not an OPEN-/ADR-/BD-/FE- id")
        for k in ("title", "decision", "why", "rejected"):
            if not str(d.get(k, "")).strip():
                res.add(name, "draft_field_missing", f"`{k}` is empty")
        att = d.get("attribution")
        if att not in ATTRIBUTIONS:
            res.add(name, "draft_attribution", f"attribution {att!r}: lead_default or owner")
        elif att == "owner":
            rid = rat.get("ruling_id") if isinstance(rat, dict) else None
            if not (isinstance(rat, dict) and rat.get("role") == "owner" and owner_rows.get(rid, {}).get("status") == "Ruled"):
                res.add(name, "draft_owner_attribution_unruled",
                        f"`owner` attribution needs an owner ratifier whose ruling {rid} is Ruled")
        summary.append({"draft": name, "topic": topic, "ratifier": rat, "unblocks": unb, "digest": b3_file(f)})
    for t in TOPICS:
        if t not in seen:
            res.add(f"DRAFT-{t.replace('_', '-')}.md", "draft_missing", f"no draft for topic {t}")
    return summary


def check_attribution(records_path, owner_registry, root, res):
    try:
        with open(records_path, "rb") as fh:
            recs = tomllib.load(fh).get("record", [])
    except (OSError, tomllib.TOMLDecodeError) as e:
        res.add(records_path, "records_unreadable", str(e), 5)
        return {}
    try:
        rows = load_registry(owner_registry)
    except (OSError, tomllib.TOMLDecodeError) as e:
        res.add(owner_registry, "owner_registry_unreadable", str(e), 5)
        return {}
    by_id = {}
    for r in recs:
        rid = r.get("id", "?")
        if rid in by_id:
            res.add(rid, "record_duplicate", "the record id appears twice")
        by_id[rid] = r
        if r.get("attribution") not in ATTRIBUTIONS:
            res.add(rid, "record_attribution", f"attribution {r.get('attribution')!r}: lead_default or owner")
        pol = r.get("policy")
        if not isinstance(pol, dict) or not pol.get("action") or not pol.get("decision"):
            res.add(rid, "record_policy", "a record carries policy = { action, decision, refusal }")
        if r.get("premise") not in PREMISE_KEYS:
            res.add(rid, "record_premise", f"premise {r.get('premise')!r}: one of {', '.join(PREMISE_KEYS)}")
    for need in RECORDS_REQUIRED:
        if need not in by_id:
            res.add(need, "record_missing", "the NONGOAL rows, ADR-022 and the data-lane schema are all recorded")
    row = rows.get(RULING)
    info = {"ruling": RULING, "status": None, "confirms": [], "adr": None,
            "owner_registry_blake3": b3_file(owner_registry)}
    if row is None:
        res.add(RULING, "ruling_row_missing", f"{owner_registry} has no {RULING} row", 5)
        return info
    st = row.get("status")
    info["status"] = st
    info["row_digest"] = row.get("row_digest")
    owner_recs = sorted(i for i, r in by_id.items() if r.get("attribution") == "owner")
    if st == "Default":
        for i in owner_recs:
            res.add(i, "attribution_owner_while_default",
                    f"`owner` attribution while {RULING} is Default; the record carries lead_default until it is ruled")
    elif st == "Ruled":
        adr = row.get("adr")
        info["adr"] = adr
        path = os.path.join(root, adr) if isinstance(adr, str) and adr else None
        if not path or not os.path.isfile(path):
            res.add(RULING, "ruling_adr_missing", f"status Ruled but the ADR file {adr!r} does not exist")
            return info
        want = row.get("adr_blake3")
        got = b3_file(path)
        info["adr_blake3"] = got
        if want != got:
            res.add(RULING, "ruling_adr_digest", f"{adr}: BLAKE3 {got} differs from the row's adr_blake3 {want!r}", 8)
            return info
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        if RULING not in text:
            res.add(RULING, "ruling_adr_does_not_name_row", f"{adr} does not name {RULING}")
        scope = set()
        for m in CONFIRMS_RE.finditer(text):
            scope |= {x.strip().strip("`") for x in m.group(1).split(",") if x.strip()}
        info["confirms"] = sorted(scope)
        if not scope:
            res.add(RULING, "ruling_scope_missing", f"{adr} has no `Confirms:` line naming the records it confirms")
        unknown = sorted(x for x in scope if x not in by_id and x not in PREMISES)
        if unknown:
            res.add(RULING, "ruling_scope_unknown", f"`Confirms:` names {unknown}: neither a record id nor a premise key")
        info["premises_confirmed"] = sorted(x for x in scope if x in PREMISES)
        for i in owner_recs:
            if i not in scope and by_id[i].get("premise") not in scope:
                res.add(i, "attribution_outside_ruling",
                        f"`owner` attribution outside the ruling's scope {sorted(scope)} (premise {by_id[i].get('premise')})")
    else:
        res.add(RULING, "ruling_status_unexpected", f"status {st!r}: the attribution check reads Default or Ruled{{adr}}")
    info["owner_records"] = owner_recs
    return info


def policy_decision(record, action):
    """The record's policy decision for `action`, or None. Attribution is deliberately not an input."""
    pol = record.get("policy") or {}
    if pol.get("action") != action:
        return None
    return {"decision": pol.get("decision"), "refusal": pol.get("refusal") or None}


def run_check(a, which):
    res = Result()
    out = {"check": "registry-lock draft and attribution check", "ts_utc": utc(), "budget": BUDGET}
    if which in ("drafts", "check"):
        out["drafts"] = check_drafts(a.drafts, a.bead_map, a.owner_registry, res)
    if which in ("attribution", "check"):
        out["attribution"] = check_attribution(a.records, a.owner_registry, a.root, res)
    out.update(res.json())
    return out


def rel(root, p):
    try:
        r = os.path.relpath(os.path.realpath(p), os.path.realpath(root))
        return r if not r.startswith("..") else os.path.basename(p)
    except ValueError:
        return os.path.basename(p)


def append_jsonl(path, rec):
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(rec, sort_keys=True, ensure_ascii=False) + "\n")


def cmd_liveness(a):
    """Planted: NONGOAL-03 with `owner` while OPEN-OWN-15 is Default. Honest twin: the same record, lead_default."""
    fx = os.path.join(a.root, "tests/fixtures/bd_020")
    cases = {}
    for label, recs in (("planted", "records_owner_nongoal03.toml"), ("honest", "records_lead_default.toml")):
        res = Result()
        check_attribution(os.path.join(fx, recs), a.owner_registry, a.root, res)
        cases[label] = res.json()
    planted_ok = cases["planted"]["exit"] == 3 and any(
        r["rule"] == "attribution_owner_while_default" and r["subject"] == "NONGOAL-03" for r in cases["planted"]["rejections"])
    honest_ok = cases["honest"]["exit"] == 0
    rec = {"profile": "gate", "record": "liveness", "gate": GATE_ID, "ts_utc": utc(),
           "planted_defect": {"fixture": "tests/fixtures/bd_020/records_owner_nongoal03.toml",
                              "result": "rejected" if planted_ok else "NOT rejected", "exit": cases["planted"]["exit"]},
           "honest_control": {"fixture": "tests/fixtures/bd_020/records_lead_default.toml",
                              "result": "accepted" if honest_ok else "NOT accepted", "exit": cases["honest"]["exit"]},
           "verifier": {"id": "scripts/owner/lock_drafts.py", "blake3": b3_file(os.path.abspath(__file__))},
           "trust_root": {"owner_registry": rel(a.root, a.owner_registry), "blake3": b3_file(a.owner_registry)},
           "host_scope": {"triple": f"{platform.machine()}-{platform.system().lower()}", "python": platform.python_version()},
           "record_path": rel(a.root, a.log) if a.log else None, "budget": BUDGET, "decides_gate": False}
    if a.log:
        append_jsonl(a.log, rec)
    print(json.dumps(rec, sort_keys=True, ensure_ascii=False))
    return 0 if planted_ok and honest_ok else 3


def cmd_deliver(a):
    if not re.match(r"^[0-9a-f]{40}$", a.commit or ""):
        print(json.dumps({"refused": True, "name": "commit_required", "detail": "--commit <40-hex sha>"}))
        return 2
    res = Result()
    drafts = check_drafts(a.drafts, a.bead_map, a.owner_registry, res)
    if res.exit:
        print(json.dumps({"refused": True, "name": "drafts_do_not_pass", **res.json()}))
        return res.exit
    ts = utc()
    recs = [{"profile": "human", "role": "lead", "act": "draft_written", "ts_utc": ts, "artefact": d["draft"],
             "topic": d["topic"], "blake3": d["digest"], "ratifier": d["ratifier"], "unblocks": d["unblocks"]}
            for d in drafts]
    recs.append({"profile": "human", "role": "lead", "act": "drafts_delivered", "ts_utc": ts,
                 "to_roles": sorted({d["ratifier"]["role"] for d in drafts}), "via": f"commit {a.commit} (public repository)",
                 "artefacts": {d["draft"]: d["digest"] for d in drafts},
                 "records": {"registries/premise_attribution.toml": b3_file(a.records)},
                 "note": "drafts only: no draft is ratified, numbered or frozen by delivery"})
    for r in recs:
        append_jsonl(a.log, r)
    print(json.dumps({"delivered": len(drafts), "log": rel(a.root, a.log)}))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description="BD-020 registry-lock draft and attribution check")
    ap.add_argument("cmd", choices=["drafts", "attribution", "check", "liveness", "deliver", "policy"])
    ap.add_argument("--root", default=REPO)
    ap.add_argument("--drafts", default=None)
    ap.add_argument("--records", default=None)
    ap.add_argument("--owner-registry", default=None)
    ap.add_argument("--bead-map", default=None)
    ap.add_argument("--output", default=None, help="also write the JSON result here")
    ap.add_argument("--log", default=None, help="JSONL log to append (liveness, deliver)")
    ap.add_argument("--commit", default=None)
    ap.add_argument("--action", default=None)
    ap.add_argument("--attribution", default=None, help="policy: evaluate as if the record carried this attribution")
    a = ap.parse_args(argv)
    a.drafts = a.drafts or os.path.join(a.root, "docs/adr/drafts")
    a.records = a.records or os.path.join(a.root, "registries/premise_attribution.toml")
    a.owner_registry = a.owner_registry or os.path.join(a.root, "registries/owner_rulings.toml")
    a.bead_map = a.bead_map or os.path.join(a.root, "planning/beads_conversion/bd_map.json")
    if a.cmd == "liveness":
        return cmd_liveness(a)
    if a.cmd == "deliver":
        if not a.log:
            print(json.dumps({"refused": True, "name": "log_required"}))
            return 2
        return cmd_deliver(a)
    if a.cmd == "policy":
        with open(a.records, "rb") as fh:
            recs = tomllib.load(fh).get("record", [])
        out = []
        for r in recs:
            if a.attribution:
                r = dict(r, attribution=a.attribution)
            d = policy_decision(r, a.action)
            if d:
                out.append({"record": r["id"], "attribution": r["attribution"], **d})
        print(json.dumps(out, sort_keys=True))
        return 0 if out else 3
    out = run_check(a, a.cmd)
    text = json.dumps(out, sort_keys=True, ensure_ascii=False, indent=1)
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(text + "\n")
        print(f"output blake3:{b3_file(a.output)}")
    print(text)
    return out["exit"]


if __name__ == "__main__":
    sys.exit(main())
