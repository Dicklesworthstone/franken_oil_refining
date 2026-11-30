#!/usr/bin/env python3
"""BD-019: the watch-list readout check (§72.2 rule 3), standalone at WK0. Stdlib only; BLAKE3 by the `b3sum` CLI.

The watch list is docs/delivery/watch_list.md. Each watch item is a fenced ```toml block (keyed by `item`), plus one
```toml `[readout]` block. This tool:
  check          the readout check: the five watch items by name, each with claims (Assertions with a source), coverage,
                 checked UTC, search scope, queries and cutoff, and a verdict that matches the fire-condition rule;
                 the re-check procedure and fire condition are written in the file; the readout row matches the entries.
                 Exit 0 pass, 1 rejected.
  verify-pages   recompute BLAKE3 of every stored page and compare with the digest in the entry (pages live outside git).
  readout        emit the readout row (phase, UTC, entries digest, verdict) as one JSON line.

No gate or kill is decided here: the verdict is a recorded readout and never blocks (§70.17). If an item fires, the
fail-closed rule applies until the ADR: no FORL text claims novelty for the property the system shows.
"""
import argparse
import datetime as dt
import json
import os
import re
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
DOC = os.path.join(REPO, "docs", "delivery", "watch_list.md")
REQUIRED = [  # (substring that must appear in exactly one entry's item name, plain label)
    "Honeywell Forge Plant Cognition", "AspenTech AVA", "BCG agentic optimizer", "Physics-free agent benchmarks",
    "2503.22057"]
COV = {"Y", "P", "N", "[U]"}
KINDS = {"announcement", "vendor_page", "paper", "consultancy_publication"}
DOMAINS = ("operations", "commercial", "capital")
UTC = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
PROCEDURE_TERMS = ["Re-check procedure", "Fire condition", "BD-104", "does not block", "fail-closed", "OPEN-OWN-07",
                   "BD-213", "BD-288"]


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def now_utc():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def parse(text):
    entries, readout = [], None
    for m in re.finditer(r"```toml\n(.*?)```", text, re.S):
        d = tomllib.loads(m.group(1))
        if "item" in d:
            entries.append(d)
        elif "readout" in d:
            readout = d["readout"]
    return entries, readout


def entries_digest(entries):
    return b3(json.dumps(entries, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode())


def expected_verdict(e):
    f = e.get("fire_condition", {})
    return "fires" if all(f.get(k) is True for k in
                          ("sealed_scoring_contract", "multi_unit_assay_model", "output_uncertainty")) else "does not fire"


def check(text):
    rej = []

    def bad(item, rule, detail):
        rej.append({"item": item, "rule": rule, "detail": detail})

    entries, readout = parse(text)
    names = [e["item"] for e in entries]
    for req in REQUIRED:
        n = sum(1 for x in names if req in x)
        if n == 0:
            bad(req, "watch_item_missing", f"no watch entry names {req!r}")
        elif n > 1:
            bad(req, "watch_item_duplicated", f"{n} entries name {req!r}")
    if len(entries) != 5:
        bad("list", "entry_count", f"expected 5 entries, found {len(entries)}")
    for e in entries:
        it = e["item"]
        if not UTC.match(e.get("checked_utc", "") or ""):
            bad(it, "checked_utc_missing", f"checked_utc {e.get('checked_utc')!r} is absent or not UTC")
        claims = e.get("claims") or []
        if not claims:
            bad(it, "claims_missing", "the entry has no claims")
        for c in claims:
            if not (c.get("text") or "").strip() or not (c.get("source_url") or "").strip():
                bad(it, "claim_incomplete", "a claim lacks its text or source URL")
            if c.get("source_kind") not in KINDS:
                bad(it, "claim_source_kind_invalid", f"source_kind {c.get('source_kind')!r}")
            if c.get("status") != "Assertion":
                bad(it, "claim_not_assertion", f"claim status {c.get('status')!r}: a vendor statement is an Assertion (K.4 L1)")
            if c.get("source_kind") == "announcement" and c.get("deployment") is True:
                bad(it, "announcement_marked_deployment", "an announcement is not a deployment (K.4 L1; C137)")
        cov = e.get("coverage") or {}
        for k in ("P1", "P2", "P3"):
            if cov.get(k) not in COV:
                bad(it, "coverage_invalid", f"coverage {k} = {cov.get(k)!r}, must be one of {sorted(COV)}")
        s = e.get("search") or {}
        if not (s.get("scope") or "").strip():
            bad(it, "search_scope_missing", "no search scope")
        if not s.get("queries"):
            bad(it, "search_queries_missing", "no queries recorded")
        if not UTC.match(s.get("cutoff_utc", "") or ""):
            bad(it, "search_cutoff_missing", "the search has no UTC cutoff")
        f = e.get("fire_condition") or {}
        for k in ("sealed_scoring_contract", "multi_unit_assay_model", "output_uncertainty"):
            if not isinstance(f.get(k), bool):
                bad(it, "fire_condition_incomplete", f"{k} is not a boolean")
        dom = f.get("contract_domains") or {}
        evidenced = [d for d in DOMAINS if (dom.get(d) or "").strip()]
        if f.get("sealed_scoring_contract") is True and len(evidenced) != 3:
            bad(it, "sealed_without_domain_evidence",
                f"sealed_scoring_contract is true but only {evidenced or 'no domain'} is evidenced (X2 #21)")
        if f.get("sealed_scoring_contract") is False and len(evidenced) == 3:
            bad(it, "sealed_flag_inconsistent", "all three domains are evidenced but the flag is false")
        v = e.get("verdict")
        if v not in ("fires", "does not fire"):
            bad(it, "verdict_invalid", f"verdict {v!r}")
        elif all(isinstance(f.get(k), bool) for k in ("sealed_scoring_contract", "multi_unit_assay_model", "output_uncertainty")):
            if v != expected_verdict(e):
                bad(it, "verdict_inconsistent",
                    f"verdict {v!r} but the three fire-condition flags give {expected_verdict(e)!r}")
        for p in e.get("pages") or []:
            if not p.get("url") or not UTC.match(p.get("utc", "") or ""):
                bad(it, "page_incomplete", "a page record lacks its URL or UTC")
            if not HEX64.match(p.get("blake3", "") or "") and not p.get("stale"):
                bad(it, "page_digest_missing", f"{p.get('url')}: no digest and not marked stale")
    for term in PROCEDURE_TERMS:
        if term not in text:
            bad("list", "procedure_missing", f"the file does not contain {term!r}")
    if readout is None:
        bad("readout", "readout_missing", "no [readout] block")
    else:
        if readout.get("phase") != "WK0":
            bad("readout", "readout_phase", f"phase {readout.get('phase')!r}")
        if not UTC.match(readout.get("checked_utc", "") or ""):
            bad("readout", "readout_utc", "no UTC")
        if readout.get("entries_digest") != entries_digest(entries):
            bad("readout", "readout_digest_mismatch", f"readout {readout.get('entries_digest')} != {entries_digest(entries)}")
        agg = "fires" if any(e.get("verdict") == "fires" for e in entries) else "does not fire"
        if readout.get("verdict") != agg:
            bad("readout", "readout_verdict_inconsistent", f"readout {readout.get('verdict')!r}, entries give {agg!r}")
        if agg == "fires" and not readout.get("adr_ref") and "fail-closed" not in text:
            bad("readout", "fires_without_failclosed", "a firing list needs the fail-closed rule")
    return {"verdict": "rejected" if rej else "accepted", "entries": len(entries), "rejections": rej,
            "entries_digest": entries_digest(entries) if entries else None,
            "readout_verdict": (readout or {}).get("verdict"),
            "oldest_checked_utc": min((e.get("checked_utc", "") for e in entries), default=None),
            "blocks_wk0_exit": False}


def intake():
    with open(os.path.join(REPO, "registries", "archive_snapshots.toml"), "rb") as fh:
        for r in tomllib.load(fh).get("snapshot", []):
            if r.get("intake", "").startswith("file://"):
                return r["intake"][7:]


def verify_pages(text, base):
    entries, _ = parse(text)
    res, bad = [], []
    for e in entries:
        for p in e.get("pages") or []:
            if not p.get("blake3"):
                res.append({"url": p["url"], "stale": True})
                continue
            path = os.path.join(base, "bd019", p["blake3"] + ".bin")
            if not os.path.isfile(path):
                bad.append({"url": p["url"], "why": "stored page missing", "blake3": p["blake3"]})
                continue
            with open(path, "rb") as fh:
                got = b3(fh.read())
            (res if got == p["blake3"] else bad).append({"url": p["url"], "recorded": p["blake3"], "recomputed": got})
    return res, bad


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("cmd", choices=["check", "verify-pages", "readout"])
    ap.add_argument("--file", default=DOC)
    ap.add_argument("--intake")
    a = ap.parse_args(argv)
    text = open(a.file, encoding="utf-8").read()
    if a.cmd == "check":
        out = check(text)
        print(json.dumps(out, sort_keys=True))
        for r in out["rejections"]:
            print(f"REJECT {r['item']} {r['rule']}: {r['detail']}", file=sys.stderr)
        return 0 if out["verdict"] == "accepted" else 1
    if a.cmd == "verify-pages":
        ok, bad = verify_pages(text, a.intake or intake())
        print(json.dumps({"verified": len(ok), "mismatched_or_missing": bad}, sort_keys=True))
        return 0 if not bad else 1
    entries, readout = parse(text)
    print(json.dumps({"act": "readout_recorded", "role": "delivery lead", "phase": readout["phase"], "utc": now_utc(),
                      "checked_utc": readout["checked_utc"], "entries_digest": entries_digest(entries),
                      "verdict": readout["verdict"], "artefact_digest": "blake3:" + b3(text.encode()),
                      "blocks_wk0_exit": False}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
