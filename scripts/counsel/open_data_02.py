#!/usr/bin/env python3
"""BD-342: the OPEN-DATA-02 counsel packet (45 Tier-C `tu` state and district rows). Standalone, stdlib only, plus the
`b3sum` CLI for BLAKE3.

Subcommands:
  capture   fetch each row's terms snapshot (publisher terms page, else the row's dataset page, else a capture-failure
            record), store the bytes content-addressed in the archive intake OUTSIDE git, and write the source file
            registries/open_data_02_rows.toml (refuses to overwrite an existing source);
  render    write docs/counsel/open_data_02.md from the source (deterministic; `--check-only` compares);
  check     the counsel-packet completeness check (§72.2 rule 3): the 45 rows, the order, the digests against the
            stored bytes, the ruling/PP rules and the cleared-row notice rules; exit 0 pass, 1 rejected.

The repository keeps URL, UTC and BLAKE3 only (§49.7). Roles only: no personal names.
"""
import argparse
import concurrent.futures as cf
import csv
import datetime as dt
import json
import os
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
UA = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"
CSV_PATH = os.path.join(REPO, "planning", "research", "R5_public_data_catalog.csv")
PLAN = os.path.join(REPO, "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md")
SOURCE = os.path.join(REPO, "registries", "open_data_02_rows.toml")
PACKET = os.path.join(REPO, "docs", "counsel", "open_data_02.md")
ARCHIVE_ROWS = os.path.join(REPO, "registries", "archive_snapshots.toml")

IDS = [f"ST-{n:02d}" for n in range(1, 46)]
# §52.6 "Cheapest unblock" order: TCEQ, SCAQMD, BAAQMD and the CEC first, then the rest in id order.
PRIORITY_BLOCKS = [("TCEQ", range(25, 29)), ("SCAQMD", range(21, 25)), ("BAAQMD", range(17, 21)), ("CEC", range(1, 10))]
ORDER = [f"ST-{n:02d}" for _, r in PRIORITY_BLOCKS for n in r]
ORDER += [i for i in IDS if i not in ORDER]
PRIORITY1 = set(ORDER[:21])
ACTIONS = {"Fetch", "Retain", "Analyze", "Fit", "RedistributeRaw", "RedistributeDerived"}
DEFAULT = "internal; QuarantineCapture {Fetch, Retain} only"
HEX64 = re.compile(r"^[0-9a-f]{64}$")
UTC_RE = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")

# §52.6: the state rows that name a public product (join row by row after counsel).
UNIT_EVENT = "unit-event monitor"
CREDIT = "compliance-credit cost tracker"
PRODUCTS = {"ST-25": [UNIT_EVENT], "ST-21": [UNIT_EVENT], "ST-17": [UNIT_EVENT], "ST-18": [UNIT_EVENT]}
for _n in (10, 11, 12, 13, 14, 32, 33, 35):  # CARB LCFS and cap-and-invest, WA, OR (§52.6)
    PRODUCTS[f"ST-{_n:02d}"] = [CREDIT]
PRODUCT_OWNER = {UNIT_EVENT: "BD-352", CREDIT: "BD-352 / BD-312.4"}

PUBLISHER = {}
for _n in range(1, 10):
    PUBLISHER[_n] = "CEC"
for _n in range(10, 16):
    PUBLISHER[_n] = "CARB"
PUBLISHER[16] = "CARB-OPERATOR"
for _n in range(17, 21):
    PUBLISHER[_n] = "BAAQMD"
for _n in range(21, 25):
    PUBLISHER[_n] = "SCAQMD"
for _n in range(25, 29):
    PUBLISHER[_n] = "TCEQ"
PUBLISHER.update({29: "RRC", 30: "LDEQ", 31: "LDEQ", 32: "WA", 33: "WA", 34: "WA-LEG", 35: "OR", 36: "CO", 37: "DE",
                  38: "MI", 39: "IN", 40: "IL", 41: "PA", 42: "NJ", 43: "MN", 44: "NONE", 45: "NONE"})
# Candidate publisher terms pages, tried in order; the row's own dataset page is the last resort (and is labelled).
TERMS = {
    "CEC": ["https://www.energy.ca.gov/conditions-of-use"],
    "CARB": ["https://ww2.arb.ca.gov/disclaimer"],
    "BAAQMD": ["https://www.baaqmd.gov/terms-of-use"],
    "SCAQMD": ["https://www.aqmd.gov/nav/about/policies", "https://www.aqmd.gov/privacy"],
    "TCEQ": ["https://www.tceq.texas.gov/help/policies/disclaimer_policy.html", "https://www.tceq.texas.gov/help/policies"],
    "RRC": ["https://www.rrc.texas.gov/site-policies/"],
    "LDEQ": ["https://www.deq.louisiana.gov/about-ldeq/privacy-page"],
    "WA": ["https://ecology.wa.gov/About-us/Accountability-transparency/Website-information/Copyright-information"],
    "OR": ["https://www.oregon.gov/Pages/Disclaimer.aspx"],
    "CO": ["https://cdphe.colorado.gov/contact-us/privacy-notice"],
    "DE": ["http://delaware.gov/help/privacy", "https://de.gov/terms"],
    "MI": ["https://www.michigan.gov/policies"],
    "IN": ["https://www.in.gov/core/policies.html"],
    "IL": ["https://epa.illinois.gov/policies-and-disclaimers.html"],
    "PA": ["https://www.pa.gov/privacy-policy"],
    "NJ": ["https://www.nj.gov/nj/legal.html"],
    "MN": ["https://www.pca.state.mn.us/about-mpca/disclaimer"],
}
BLOCK_TITLES = ("radware", "captcha", "access denied", "just a moment", "forbidden", "not found", "robot")


def b3_files(paths):
    out = subprocess.run(["b3sum"] + list(paths), capture_output=True, text=True, check=True).stdout
    return {line.split(None, 1)[1].strip(): line.split(None, 1)[0] for line in out.splitlines()}


def b3_bytes(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def now_utc():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def default_intake():
    """The archive intake (outside git), from the committed archive rows' `intake` locator or the environment."""
    env = os.environ.get("FORL_ARCHIVE_INTAKE")
    if env:
        return env
    with open(ARCHIVE_ROWS, "rb") as fh:
        for row in tomllib.load(fh).get("snapshot", []):
            loc = row.get("intake", "")
            if loc.startswith("file://"):
                return loc[len("file://"):]
    return ""


def blob_path(intake, digest):
    return os.path.join(intake, "bd342", digest + ".bin")


# ── toml emission ───────────────────────────────────────────────────────────────────────────────────────────────
def q(s):
    return json.dumps(s, ensure_ascii=True)


def qlist(xs):
    return "[" + ", ".join(q(x) for x in xs) + "]"


def toml_row(r):
    o = ["[[row]]",
         f"src_id = {q(r['src_id'])}",
         f"publisher = {q(r['publisher'])}",
         f"dataset = {q(r['dataset'])}",
         f"rr5_licence_terms = {q(r['rr5_licence_terms'])}",
         f"rights_d10v2 = {q(r['rights_d10v2'])}",
         f"rights_current = {q(r['rights_current'])}",
         f"pp = {'true' if r['pp'] else 'false'}",
         f"priority = {r['priority']}",
         f"public_products = {qlist(r['public_products'])}",
         f"fail_closed_default = {q(r['fail_closed_default'])}",
         f"ruling = {q(r['ruling'])}",
         "", "[row.terms_snapshot]"]
    t = r["terms_snapshot"]
    for k in ("blake3", "captured_utc", "url", "kind", "http_status", "bytes"):
        v = t[k]
        o.append(f"{k} = {v if isinstance(v, int) else q(v)}")
    o += ["", "[row.decide_by]"] + ([f"before = {q(r['decide_by']['before'])}"] if r["decide_by"].get("before") else []) + [""]
    c = r.get("cleared")
    if c:
        o += ["[row.cleared]", f"counsel_opinion_digest = {q(c.get('counsel_opinion_digest', ''))}",
              f"granted_actions = {qlist(c.get('granted_actions', []))}", "",
              "[row.cleared.change_record]"]
        for k, v in (c.get("change_record") or {}).items():
            o.append(f"{k} = {q(v)}")
        o += ["", "[row.cleared.notice]"]
        for k, v in (c.get("notice") or {}).items():
            o.append(f"{k} = {q(v)}")
        o.append("")
    return "\n".join(o)


def write_source(path, packet, rows):
    """Write a source file (used by tests and by the lead when applying a ruling's change record)."""
    hdr = ["[packet]"] + [f"{k} = {v if isinstance(v, int) else q(v)}" for k, v in packet.items()] + [""]
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(hdr + [toml_row(r) for r in rows]))


def appendix_rights():
    """D10-v2 Rights cell of each ST row, from Appendix I.4 of the plan (authoritative; hand-edited)."""
    out = {}
    with open(PLAN, encoding="utf-8") as fh:
        for line in fh:
            m = re.match(r"\| `SRC:(ST-\d\d)` \|", line)
            if m:
                out[m.group(1)] = [c.strip() for c in line.split("|")][10]
    return out


# ── capture ─────────────────────────────────────────────────────────────────────────────────────────────────────
def fetch(url, tries=3):
    """One GET with the generic User-Agent; 403/429/5xx and network errors are retried politely, then recorded."""
    res = {"url": url, "status": 0, "body": b"", "final": url}
    for n in range(tries):
        req = urllib.request.Request(url, headers={"User-Agent": UA})
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                return {"url": url, "status": r.status, "body": r.read(25_000_000), "final": r.geturl()}
        except urllib.error.HTTPError as e:
            res = {"url": url, "status": e.code, "body": b"", "final": url}
            if e.code not in (403, 429, 500, 502, 503, 504):
                return res
        except Exception as e:  # a network failure is recorded, never hidden
            res = {"url": url, "status": 0, "body": b"", "final": url, "error": type(e).__name__}
        time.sleep(4 * (n + 1))
    return res


def usable(res):
    """A page counts only if HTTP 200, at least 2000 bytes (a redirect stub is not a terms page) and not a bot wall."""
    if res["status"] != 200 or len(res["body"]) < 2000:
        return False
    m = re.search(rb"<title[^>]*>(.*?)</title>", res["body"][:50000], re.S | re.I)
    title = m.group(1).decode("utf-8", "replace").lower() if m else ""
    return not any(t in title for t in BLOCK_TITLES)


def cmd_capture(a):
    if os.path.exists(a.out) and not a.force:
        print(json.dumps({"refused": True, "why": "the source exists; capture never rewrites it"}))
        return 2
    intake = a.intake or default_intake()
    os.makedirs(os.path.join(intake, "bd342"), exist_ok=True)
    with open(CSV_PATH, encoding="utf-8") as fh:
        cat = {r["id"]: r for r in csv.DictReader(fh) if r["id"].startswith("ST-")}
    assert sorted(cat) == IDS, "the catalogue does not hold exactly ST-01..ST-45"
    rights = appendix_rights()
    cache = {}

    def get(u):
        if u not in cache:
            cache[u] = fetch(u)
        return cache[u]

    def one(sid):
        row = cat[sid]
        pub = PUBLISHER[int(sid[3:])]
        url_ok = row["url"].startswith("http") and " " not in row["url"].split(";")[0]
        cands = [(u, "terms_page") for u in TERMS.get(pub, [])]
        if url_ok:
            cands.append((row["url"], "dataset_page"))
        attempts = []
        for u, kind in cands:
            res = get(u)
            ok = usable(res)
            attempts.append({"url": u, "status": res["status"], "usable": ok})
            if ok:
                return sid, kind, res, attempts
        return sid, "capture_failure_record", None, attempts

    results = {}
    with cf.ThreadPoolExecutor(3) as ex:
        for sid, kind, res, attempts in ex.map(one, IDS):
            utc = now_utc()
            if res is not None:
                data, url, status = res["body"], res["url"], res["status"]
            else:
                url = attempts[0]["url"] if attempts else "none: the catalogue gives no single URL for this combined row"
                data = json.dumps({"src_id": sid, "captured_utc": utc, "attempts": attempts, "note":
                                   "no usable terms or dataset page was captured; recorded, never omitted"},
                                  sort_keys=True).encode()
                status = attempts[0]["status"] if attempts else 0
            digest = b3_bytes(data)
            with open(blob_path(intake, digest), "wb") as fh:
                fh.write(data)
            results[sid] = {"blake3": digest, "captured_utc": utc, "url": url, "kind": kind, "http_status": status,
                            "bytes": len(data), "attempts": attempts}
    out = ["# registries/open_data_02_rows.toml: the BD-342 / OPEN-DATA-02 counsel packet source (45 Tier-C `tu` rows).",
           "# Locators only: URL, UTC and BLAKE3; the snapshot bytes live in the archive intake outside git (§49.7).",
           "# Written once by scripts/counsel/open_data_02.py capture; a ruling is applied by editing a row's `ruling`,",
           "# `rights_current` and `pp` together in ONE change record (see docs/counsel/open_data_02.md).",
           "# Roles only: no personal names.", "",
           "[packet]", 'bead = "BD-342"', 'open_item = "OPEN-DATA-02"', 'phase = "WK0"', "rows = 45",
           f"captured_utc = {q(now_utc())}", ""]
    for sid in ORDER:
        row = cat[sid]
        prods = PRODUCTS.get(sid, [])
        before = (f"public activation of the {prods[0]} row for SRC:{sid} (producer {PRODUCT_OWNER[prods[0]]})"
                  if prods else f"any public activation of SRC:{sid}: none is named in §52.6, so it stays internal")
        t = results[sid]
        r = {"src_id": f"SRC:{sid}", "publisher": row["publisher"], "dataset": row["dataset_name"],
             "rr5_licence_terms": row["licence_terms"], "rights_d10v2": rights[sid], "rights_current": rights[sid],
             "pp": False, "priority": 1 if sid in PRIORITY1 else 2, "public_products": prods,
             "fail_closed_default": DEFAULT, "ruling": "Pending",
             "terms_snapshot": {k: t[k] for k in ("blake3", "captured_utc", "url", "kind", "http_status", "bytes")},
             "decide_by": {"before": before}}
        out.append(toml_row(r))
    with open(a.out, "w", encoding="utf-8") as fh:
        fh.write("\n".join(out))
    kinds = {}
    for t in results.values():
        kinds[t["kind"]] = kinds.get(t["kind"], 0) + 1
    if a.log:
        os.makedirs(os.path.dirname(a.log), exist_ok=True)
        with open(a.log, "a", encoding="utf-8") as fh:
            for sid in ORDER:
                t = results[sid]
                fh.write(json.dumps({"act": "terms_captured", "role": "delivery lead", "utc": t["captured_utc"],
                                     "src_id": f"SRC:{sid}", "artefact_digest": "blake3:" + t["blake3"],
                                     "kind": t["kind"], "url": t["url"], "http_status": t["http_status"],
                                     "attempts": t["attempts"]}, sort_keys=True) + "\n")
    print(json.dumps({"captured": len(results), "kinds": kinds}, sort_keys=True))
    return 0


# ── load, render ────────────────────────────────────────────────────────────────────────────────────────────────
def load(path):
    with open(path, "rb") as fh:
        d = tomllib.load(fh)
    return d.get("packet", {}), d.get("row", [])


def render(packet, rows):
    L = ["# OPEN-DATA-02: state and district counsel packet (BD-342)", "",
         "Rendered from `registries/open_data_02_rows.toml` by `scripts/counsel/open_data_02.py render`; do not edit by "
         "hand. Phase WK0. Roles only: counsel, the rights-review role, the delivery lead.", "",
         "## 1. What this packet asks of counsel", "",
         "Forty-five state and air-district rows (`SRC:ST-01`..`ST-45`) are TIER-C with `tu` (terms unverified). RR5 "
         "records neither public domain nor CC BY for any of them: the CEC says \"CA public record; free; CEC asks "
         "citation\", CARB and the districts say \"public data; free\", the rest say \"no explicit licence stated\". "
         "**A citation request is not a licence.** Until counsel rules, every row is internal: quarantine capture only "
         "(`UseGrant` basis `QuarantineCapture`, actions `Fetch` and `Retain`; the grantee is the quarantine store's "
         "rights-review principal, never an analysis tenant). `Analyze` and `Fit` wait for a recorded grant.", "",
         "Counsel is asked, row by row, whether the terms make the row public domain or CC BY (with which attribution "
         "notice), and which `UseGrant` actions are cleared (`Analyze`, `Fit`, `RedistributeRaw`, "
         "`RedistributeDerived`). Each row is decided alone; a ruling never applies to a sibling row by analogy. "
         "Operator fenceline rows `ST-16` and `ST-19` (\"terms vary\") are listed, and decided per operator site if "
         "counsel requires. `BD-375` takes counsel's answer for `ST-01`, `ST-02`, `ST-11` and `ST-25`.", "",
         "## 2. Delivery to counsel", "",
         "**Status: pending. This needs the owner (the delivery lead, role); it is not done.** No packet has been sent "
         "to counsel, no counsel contact is recorded, and no receipt exists. When the delivery lead sends it, the "
         "receipt (role, UTC, packet BLAKE3, channel reference) is appended to `evidence/BD-342/delivery.jsonl` and a "
         "decide-by date is set for each row before its public activation. Until then nothing is decided, and silence "
         "past a decide-by decides nothing: the row stays internal.", "",
         "## 3. Application rule", "",
         "- A `Cleared` ruling is applied in ONE change record that moves the row's tier, right and obligations "
         "(`rights_current`) and its `PP` tag together. `PP` is added only if §52.6 names a public product for the row "
         "at the current phase; a cleared row with no §52.6 product gets no `PP`.",
         "- `PP` on a row that still carries `tu` is refused (§49.8 (h)).",
         "- A `Cleared` ruling needs a counsel opinion digest. A citation request in a terms page is not one.",
         "- A cleared row's handoff to the monitor or tracker owner (BD-352 / BD-073) carries its notice: for a CEC row "
         "both the last-updated date and the retrieval date of the source; for every other cleared monitor input a "
         "source citation. Clearing the rights row never by itself authorises activation of the public product: with "
         "the notice missing the row stays inactive (internal) and is reported `Cleared-NoticeMissing`.",
         "- Counsel clearing only some actions is recorded as exactly those actions (basis `CounselOpinion`); never "
         "widened.",
         "- Terms digest drift at a later fetch is refusal 514 `source_terms_changed` until re-classified.", "",
         "## 4. The 45 rows", "",
         "Order: TCEQ, SCAQMD, BAAQMD and the CEC first (priority 1), then the rest in id order. Every row is currently "
         "`Pending`: default `internal; QuarantineCapture {Fetch, Retain} only`, no `PP`. The terms snapshot kind says "
         "what was captured: `terms_page` (the publisher's terms page), `dataset_page` (no usable terms page was "
         "reachable, so the row's own dataset page, where RR5 read the wording) or `capture_failure_record` (nothing "
         "usable was reachable; the record of the attempts is what is digested).", ""]
    for blk, title in ((1, "Priority 1: TCEQ, SCAQMD, BAAQMD, CEC"), (2, "Priority 2: the rest, in id order")):
        L += [f"### 4.{blk} {title}", ""]
        for r in rows:
            if r["priority"] != blk:
                continue
            t = r["terms_snapshot"]
            prods = ", ".join(r["public_products"]) if r["public_products"] else "none"
            L += [f"#### {r['src_id']}", "",
                  f"- Publisher: {r['publisher']}",
                  f"- Dataset: {r['dataset']}",
                  f"- RR5 licence wording: {r['rr5_licence_terms']}",
                  f"- Rights (D10-v2): `{r['rights_d10v2']}`; current: `{r['rights_current']}`; `PP`: "
                  f"{'yes' if r['pp'] else 'no'}",
                  f"- Terms snapshot: {t['kind']}, {t['url']}, HTTP {t['http_status']}, captured {t['captured_utc']}",
                  f"- Terms snapshot BLAKE3: `{t['blake3']}`",
                  f"- Public products (§52.6): {prods}",
                  f"- Fail-closed default: {r['fail_closed_default']}",
                  f"- Decide-by: before the {r['decide_by']['before']}",
                  f"- Ruling: {r['ruling']}", ""]
    return "\n".join(L).rstrip("\n") + "\n"


def cmd_render(a):
    packet, rows = load(a.source)
    text = render(packet, rows)
    if a.check_only:
        cur = open(a.packet, encoding="utf-8").read() if os.path.exists(a.packet) else None
        print(json.dumps({"render_matches_committed": cur == text}))
        return 0 if cur == text else 1
    os.makedirs(os.path.dirname(a.packet), exist_ok=True)
    with open(a.packet, "w", encoding="utf-8") as fh:
        fh.write(text)
    print(json.dumps({"written": os.path.relpath(a.packet, REPO), "blake3": b3_bytes(text.encode())}))
    return 0


# ── the completeness check ──────────────────────────────────────────────────────────────────────────────────────
def is_cec(r):
    return r.get("publisher", "").startswith(("CEC", "California Energy Commission"))


def check(source, packet_path, intake, verify_bytes=True):
    rej = []

    def bad(rid, rule, detail):
        rej.append({"id": rid, "rule": rule, "detail": detail})

    pk, rows = load(source)
    ids = [r.get("src_id", "?").replace("SRC:", "") for r in rows]
    seen = {}
    for i in ids:
        seen[i] = seen.get(i, 0) + 1
    for i in IDS:
        if i not in seen:
            bad(f"SRC:{i}", "row_missing", f"{len(rows)} rows, no row for SRC:{i}")
    for i, c in seen.items():
        if c > 1:
            bad(f"SRC:{i}", "row_duplicated", f"SRC:{i} appears {c} times")
        if i not in IDS:
            bad(f"SRC:{i}", "row_unknown", "not one of ST-01..ST-45")
    if len(rows) != 45:
        bad("packet", "row_count", f"expected 45 rows, found {len(rows)}")
    uniq = [i for n, i in enumerate(ids) if i in IDS and i not in ids[:n]]
    want = [i for i in ORDER if i in uniq]
    if uniq != want:
        first = next(n for n, (x, y) in enumerate(zip(uniq, want, strict=False)) if x != y)
        bad(f"SRC:{uniq[first]}", "order", f"expected SRC:{want[first]} at position {first + 1} "
            "(TCEQ, SCAQMD, BAAQMD, CEC first, then id order)")

    to_hash = {}
    for r in rows:
        rid = r.get("src_id", "?")
        t = r.get("terms_snapshot") or {}
        d = t.get("blake3", "")
        if not HEX64.match(d or ""):
            bad(rid, "terms_digest_invalid", f"terms_snapshot.blake3 is not 64 lowercase hex: {d!r}")
        elif verify_bytes:
            p = blob_path(intake, d)
            if not os.path.isfile(p):
                bad(rid, "terms_snapshot_missing", f"no stored snapshot for digest {d}")
            else:
                to_hash[p] = (rid, d)
        if not UTC_RE.match(t.get("captured_utc", "") or ""):
            bad(rid, "capture_utc_invalid", f"captured_utc {t.get('captured_utc')!r} is not UTC")
        if not isinstance(r.get("public_products"), list):
            bad(rid, "products_missing", "public_products list is absent")
        if not r.get("fail_closed_default", "").startswith("internal"):
            bad(rid, "default_not_internal", f"fail_closed_default is {r.get('fail_closed_default')!r}")
        if not (r.get("decide_by") or {}).get("before"):
            bad(rid, "decide_by_missing", "no decide-by tied to a public activation")
    if to_hash:
        got = b3_files(list(to_hash))
        for p, (rid, d) in to_hash.items():
            if got.get(p) != d:
                bad(rid, "terms_digest_mismatch", f"packet digest {d}; stored bytes hash to {got.get(p)}")

    eligible = {}
    for r in rows:
        rid = r.get("src_id", "?")
        ruling = r.get("ruling", "Pending")
        rc, r0 = r.get("rights_current", ""), r.get("rights_d10v2", "")
        pp = bool(r.get("pp", False))
        prods = r.get("public_products", [])
        before = len(rej)
        if pp and "tu" in rc.split("{")[-1]:
            bad(rid, "pp_while_tu", f"PP is set while the row is still tu ({rc}); §49.8 (h)")
        if ruling in ("Pending", "Refused"):
            if rc != r0:
                bad(rid, "rights_changed_without_ruling", f"{ruling} row has rights {rc} != {r0}")
            if pp and "tu" not in rc.split("{")[-1]:
                bad(rid, "pp_without_clearance", f"{ruling} row carries PP")
        elif ruling == "Cleared":
            c = r.get("cleared") or {}
            if not HEX64.match(c.get("counsel_opinion_digest", "") or ""):
                bad(rid, "cleared_without_counsel_opinion",
                    "no counsel opinion digest; a citation request is not a licence")
            ch = c.get("change_record") or {}
            if not ch.get("rights_change_id") or ch.get("rights_change_id") != ch.get("pp_change_id"):
                bad(rid, "rights_pp_not_same_change",
                    f"rights change {ch.get('rights_change_id')!r} vs PP change {ch.get('pp_change_id')!r}")
            if rc == r0 or "tu" in rc.split("{")[-1]:
                bad(rid, "cleared_rights_not_moved", f"rights_current {rc} was not moved off {r0}")
            acts = c.get("granted_actions", [])
            if not acts or set(acts) - ACTIONS:
                bad(rid, "granted_actions_invalid", f"granted_actions {acts!r}")
            if pp != bool(prods):
                bad(rid, "pp_not_paired_with_product",
                    f"PP is {pp} but §52.6 names {prods or 'no product'} for the row")
            n = c.get("notice") or {}
            if is_cec(r):
                if not (DATE_RE.match(n.get("last_updated", "") or "") and DATE_RE.match(n.get("retrieved", "") or "")):
                    bad(rid, "cleared_notice_missing",
                        "a CEC row needs both last_updated and retrieved dates (Cleared-NoticeMissing)")
            elif prods and not (n.get("citation") or "").strip():
                bad(rid, "cleared_notice_missing",
                    "a cleared monitor input needs a source citation (Cleared-NoticeMissing)")
        else:
            bad(rid, "ruling_unknown", f"ruling {ruling!r} is not Pending, Cleared or Refused")
        eligible[rid] = ruling == "Cleared" and len(rej) == before and bool(prods)
    if packet_path:
        try:
            with open(packet_path, encoding="utf-8") as fh:
                if fh.read() != render(pk, rows):
                    bad("packet", "packet_not_rendered_from_source", "the packet differs from its source")
        except OSError as e:
            bad("packet", "packet_missing", str(e))
    return {"verdict": "rejected" if rej else "accepted", "rows": len(rows), "rejections": rej,
            "activation_eligible": sorted(k for k, v in eligible.items() if v),
            "pending": sum(1 for r in rows if r.get("ruling", "Pending") == "Pending")}


def cmd_check(a):
    out = check(a.source, a.packet, a.intake or default_intake(), verify_bytes=not a.no_bytes)
    print(json.dumps(out, sort_keys=True))
    for r in out["rejections"]:
        print(f"REJECT {r['id']} {r['rule']}: {r['detail']}", file=sys.stderr)
    return 0 if out["verdict"] == "accepted" else 1


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("capture")
    c.add_argument("--out", default=SOURCE)
    c.add_argument("--intake")
    c.add_argument("--log")
    c.add_argument("--force", action="store_true")
    c.set_defaults(fn=cmd_capture)
    r = sub.add_parser("render")
    r.add_argument("--source", default=SOURCE)
    r.add_argument("--packet", default=PACKET)
    r.add_argument("--check-only", action="store_true")
    r.set_defaults(fn=cmd_render)
    k = sub.add_parser("check")
    k.add_argument("--source", default=SOURCE)
    k.add_argument("--packet", default=PACKET)
    k.add_argument("--intake")
    k.add_argument("--no-bytes", action="store_true")
    k.set_defaults(fn=cmd_check)
    a = p.parse_args(argv)
    return a.fn(a)


if __name__ == "__main__":
    sys.exit(main())
