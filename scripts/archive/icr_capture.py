#!/usr/bin/env python3
"""BD-004: archive the 2011 Petroleum Refinery ICR, Components 1-4 (SRC:EPA-21, SRC:EPA-22), as snapshot WK0-01, and
extract every Access table to canonical UTF-8 CSV, qualified only where two independent extractors agree cell for cell.

  capture  e2e steps 1-4. Fetch EPA's ICR page, the EPA terms page and every component file the page lists:
           - the files it links directly;
           - the regulations.gov docket documents its Component 1-4 sections cite, with their content files and
             attachments, found through the regulations.gov v4 API (key from FORL_REGULATIONS_API_KEY, else the
             public DEMO_KEY; the key is never logged or archived);
           - the EPA test-report pages those sections link, and the files on them.
           Write content-addressed files, the explicit object index and row WK0-01 with the raw files under their two
           parts, plus the raw capture receipt evidence/BD-004/raw_capture.json, all before any extractor runs; then
           re-hash the raw files against the manifest. A Captured row is never rewritten: a replay goes to
           evidence/BD-004/supplementary/<utc>/ (exit 0 identical, 8 changed).
  extract  e2e steps 5-6. Run extractor A (mdb-reader, JavaScript) and extractor B (Jackcess, Java) on each archived
           .accdb (and on any .accdb inside an archived zip that is not byte-identical to a posted one), each in its
           own process under its declared budget. Canonicalize each extractor's own typed values with one writer,
           compare cell for cell, and list every disagreeing or failed table (table, row key, column, A value, B
           value). Only agreeing tables are appended to WK0-01's `files`, each under its source's part; raw entries
           are never altered. mdbtools, which RR5 names, is run as a recorded third cross-check that never qualifies
           anything. An extractor that crashes or exceeds its budget leaves the row exactly as captured (exit 5).
  check    the named evidence check "archive manifest and extraction evidence check": forl_archive's manifest check
           plus the per-component counts, the raw capture receipt, the part sub-manifests and the extraction ledger.
  compare  compare two canonical CSVs (the tests/fixtures/bd_004 pairs): exit 0 agree, 5 disagree.

Parts: EPA-21 holds Component 1 (its .accdb); EPA-22 holds Components 2-4. Exit codes are forl_archive's: 0 Captured
(or, for extract, every table either qualified or listed), 2 refused before work, 5 Partial / SourceGone / an
incomplete extraction, 8 a changed replay or a digest mismatch.
"""
import argparse
import copy
import collections
import contextlib
import datetime as dt
import decimal
import glob
import hashlib
import html
import io
import json
import os
import re
import struct
import subprocess
import sys
import threading
import time
import urllib.parse
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
PAGE_URL = "https://www.epa.gov/stationary-sources-air-pollution/comprehensive-data-collected-petroleum-refining-sector"
TERMS_URL = "https://www.epa.gov/web-policies-and-procedures/epa-disclaimers"
CSV_PREFIX = "forl-extract/"
PARTS = ("EPA-21", "EPA-22")
FILE_EXT = re.compile(r"\.(accdb|mdb|zip|xlsx|xlsm|xls|csv|pdf|kmz|kml|docx?|txt)$", re.I)
ACCESS = re.compile(r"\.(accdb|mdb)$", re.I)
DOCKET = re.compile(r"regulations\.gov/document/([A-Z]+-[A-Z]+-[A-Z]+-\d{4}-\d{4}-\d{4})")
RIGHTS = ("Appendix I SRC:EPA-21 (P0 API A/RA), SRC:EPA-22 (P1 PAGE A/RA); D10-v2 Rights A/RA; "
          "sources.toml rows pending BD-035")
JACKCESS_SHA256 = "19a7494a56f439a57fda85c059b019b665802085cec5ae8186d1e028cc1bdfbc"  # jackcess-5.0.4.jar
A_LOCK = os.path.join(HERE, "mdbreader_extract", "package-lock.json")
A_RUNNER = os.path.join(HERE, "mdbreader_extract", "extract.mjs")
B_RUNNER = os.path.join(HERE, "jackcess_extract", "Extract.java")


def redact(url):
    """Drop the API key from a URL before it is logged or used as an archive path."""
    s = urllib.parse.urlsplit(url)
    q = [(k, v) for k, v in urllib.parse.parse_qsl(s.query, keep_blank_values=True) if k != "api_key"]
    return urllib.parse.urlunsplit(s._replace(query=urllib.parse.urlencode(q)))


def part_of(url):
    return "EPA-21" if "component1" in urllib.parse.urlsplit(url).path.lower() else "EPA-22"


def links(page, base, lo=None, hi=None):
    t = page.decode("utf-8", "replace")
    if lo:
        i = t.find(lo)
        j = t.find(hi, i + 1) if hi else -1
        t = t[i: j if j > 0 else len(t)] if i >= 0 else ""
    out = []
    for h in fa.HREF_RE.findall(t):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        if u not in out:
            out.append(u)
    return out


def try_mirror(api, url, timestamp):
    """Ask the Internet Archive availability API for the closest snapshot. A locator only: mirror bytes never stand
    in for a component file (rule 9)."""
    q = f"{api}?url={urllib.parse.quote(url, safe='')}&timestamp={timestamp}"
    meta, data = fa.fetch(q, timeout=60, attempts=3)
    closest = None
    if data is not None:
        try:
            closest = json.loads(data).get("archived_snapshots", {}).get("closest")
        except ValueError:
            pass
    return {"api": api, "queried_url": url, "timestamp": timestamp, "http_status": meta.get("http_status"),
            "closest": closest}


def rehash_blob(intake, ref):
    """Re-hash an intake object named by its "blake3:<hex>" locator; None when it is present and intact."""
    hexd = (ref or "")[7:]
    p = fa.blob_path(intake, hexd)
    if not hexd or not os.path.isfile(p):
        return f"506: {ref or 'locator'} missing from the intake"
    return None if fa.b3_files([p]).get(p) == hexd else f"505 digest_mismatch: {ref}"


def fresh_dir(base):
    """A not-yet-existing directory for one replay or attempt (two in the same second never share one)."""
    d, n = base, 1
    while os.path.exists(d):
        n += 1
        d = f"{base}-{n}"
    os.makedirs(d)
    return d


def read_json_blob(intake, ref):
    """Load a JSON object stored in the intake by its "blake3:<hex>" locator, after re-hashing it."""
    hexd = (ref or "")[7:]
    p = fa.blob_path(intake, hexd)
    if not hexd or not os.path.isfile(p):
        return None, f"506: {ref or 'locator'} missing from the intake"
    if fa.b3_files([p]).get(p) != hexd:
        return None, f"505 digest_mismatch: {ref}"
    with open(p, encoding="utf-8") as fh:
        return json.load(fh), None


# ── capture (e2e steps 1-4) ─────────────────────────────────────────────────────────────────────────────────────
def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    tools = fa.tool_versions()
    me = os.path.abspath(__file__)
    tools.update(capturer="scripts/archive/icr_capture.py", capturer_blake3=fa.b3_files([me])[me])
    rows = fa.load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    replay = prior is not None and prior.get("status") == "Captured"
    stamp = fa.utcnow()
    edir = fresh_dir(os.path.join(a.evidence, "supplementary", stamp.replace(":", ""))) if replay else a.evidence
    log = fa.Log(os.path.join(edir, "capture.jsonl"))
    key = a.api_key or ""

    def scrub(v):
        return json.loads(json.dumps(v).replace(key, "<api_key>")) if key else v

    common = {"snapshot_id": a.snapshot_id}
    log.write(event="capture_start", **common, intake="file://" + intake, budget=bud, tools=tools, replay=replay)
    have = {}
    if a.resume:  # reuse objects an earlier capture archived, after re-hashing them
        for lp in sorted(glob.glob(os.path.join(a.evidence, "**", "capture.jsonl"), recursive=True)):
            with open(lp, encoding="utf-8") as fh:
                for e in map(json.loads, fh):
                    if e.get("event") == "fetched" and e.get("snapshot_id") == a.snapshot_id:
                        have[e["url"]] = e
        good = fa.b3_files([fa.blob_path(intake, e["blake3"]) for e in have.values()])
        have = {u: e for u, e in have.items() if good.get(fa.blob_path(intake, e["blake3"])) == e["blake3"]}
        log.write(event="resume", **common, reused=len(have))
    objects, missing, limited = [], [], [False]

    def take(url, kind, part, **extra):
        shown = redact(url)
        if shown in have:
            e = have[shown]
            objects.append({"url": shown, "kind": kind, "part": part, "blake3": e["blake3"], "byte_len": e["byte_len"],
                            "last_modified": e.get("last_modified") or "", **extra})
            log.write(event="reused", **common, url=shown, kind=kind, part=part, blake3=e["blake3"],
                      byte_len=e["byte_len"], first_fetched_utc=e.get("utc"), http_status=e.get("http_status"))
            with open(fa.blob_path(intake, e["blake3"]), "rb") as fh:
                return fh.read()
        is_api = url.startswith(a.regs_api)
        if is_api and limited[0]:
            missing.append({"url": shown, "part": part, "kind": kind, "reason": "rate_limited (HTTP 429): not attempted"})
            log.write(event="object_unfetched", **common, url=shown, kind=kind, part=part,
                      error="rate_limited: not attempted after an HTTP 429")
            return None
        if is_api and a.api_delay:
            time.sleep(a.api_delay)
        meta, data = fa.fetch(url, timeout=a.timeout, attempts=1 if is_api else a.attempts)
        meta = scrub(dict(meta, final_url=redact(meta.get("final_url") or url)))
        if is_api and meta.get("http_status") == 429:
            limited[0] = True
        if data is None:
            missing.append({"url": shown, "part": part, "kind": kind, "reason": meta.get("error") or "unfetched"})
            log.write(event="object_unfetched", **common, url=shown, kind=kind, part=part, **meta, **extra)
            return None
        h = fa.store(intake, data)
        objects.append({"url": shown, "kind": kind, "part": part, "blake3": h, "byte_len": len(data),
                        "last_modified": meta.get("last_modified") or "", **extra})
        log.write(event="fetched", **common, url=shown, kind=kind, part=part, **meta, byte_len=len(data), blake3=h,
                  intake_locator=f"blake3/{h[:2]}/{h}", **extra)
        return data

    page_meta, page = fa.fetch(a.page_url, timeout=a.timeout, attempts=a.attempts)
    if page is None:
        mirror = try_mirror(a.mirror_api, a.page_url, a.mirror_timestamp)
        log.write(event="SOURCE_GONE", **common, url=a.page_url, **page_meta, mirror=mirror)
        if replay:  # a Captured row is never rewritten
            print(json.dumps({"replay": True, "source_gone": True, "page": page_meta}, sort_keys=True))
            return 5
        last_seen = prior.get("retrieved_utc", "") if prior else ""
        row = {"snapshot_id": a.snapshot_id, "source_ids": list(PARTS), "url": a.page_url, "retrieved_utc": stamp,
               "status": "SourceGone", "missing": [a.page_url], "last_seen": last_seen,
               "mirror": json.dumps(mirror, sort_keys=True), "index_snapshot": "", "index_count": 0, "file_count": 0,
               "byte_total": 0, "manifest": fa.manifest_digest([]), "terms_url": a.terms_url, "terms_snapshot": "",
               "rights_link": RIGHTS, "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools,
               "index_kind": "explicit", "generated_count": 0, "files": [],
               "parts": [{"part": p, "status": "SourceGone", "missing": [a.page_url], "manifest": fa.manifest_digest([]),
                          "raw_manifest": fa.manifest_digest([]), "terms_snapshot": "", "index_count": 0,
                          "file_count": 0, "byte_total": 0, "csv_count": 0} for p in PARTS]}
        fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
        fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                             f"{row['manifest']}  {a.snapshot_id}  files=0  bytes=0  status=SourceGone\n")
        print(json.dumps({"status": "SourceGone", "page": page_meta, "mirror": mirror}, sort_keys=True))
        return 5
    page_hex = fa.store(intake, page)
    log.write(event="index", **common, url=a.page_url, http_status=page_meta.get("http_status"), blake3=page_hex,
              byte_len=len(page), last_modified=page_meta.get("last_modified"))
    m = re.search(r"Last updated on ([A-Z][a-z]+ \d{1,2}, \d{4})", page.decode("utf-8", "replace"))
    terms = take(a.terms_url, "terms", "terms")
    terms_hex = fa.b3_bytes(terms) if terms is not None else ""
    objects = [o for o in objects if o["kind"] != "terms"]

    direct = [u for u in links(page, a.page_url) if FILE_EXT.search(urllib.parse.urlsplit(u).path)]
    span = links(page, a.page_url, 'id="Component1"', 'id="RawData"')
    dockets = sorted({DOCKET.search(u).group(1) for u in span if DOCKET.search(u)})
    host = urllib.parse.urlsplit(a.page_url).netloc
    subpages = [u for u in span if urllib.parse.urlsplit(u).netloc == host and u.rstrip("/") != a.page_url.rstrip("/")
                and not FILE_EXT.search(urllib.parse.urlsplit(u).path) and "/stationary-sources-air-pollution/" in u
                and re.search(r"test-report|source-test|information-collection-request", u)]
    log.write(event="discovered", **common, direct=direct, dockets=dockets, subpages=subpages)
    for u in direct:
        take(u, "direct_file", part_of(u))
    sub_files, sub_dockets = [], []
    for u in subpages:
        sp = take(u, "test_report_page", "EPA-22")
        if sp is None:
            continue
        for f in links(sp, u, "<main", "</main>"):
            if FILE_EXT.search(urllib.parse.urlsplit(f).path) and f not in direct and f not in sub_files:
                sub_files.append(f)
            d = DOCKET.search(f)
            if d and d.group(1) not in dockets and d.group(1) not in sub_dockets:
                sub_dockets.append(d.group(1))
    log.write(event="discovered_on_subpages", **common, files=sub_files, dockets=sub_dockets)
    for f in sub_files:
        take(f, "test_report_file", "EPA-22")
    for d in dockets + sub_dockets:
        # one API call per document: its attachments come back in `included`; the /attachments endpoint is a fallback
        body = take(f"{a.regs_api}/documents/{d}?include=attachments&api_key={key}", "docket_document", "EPA-22",
                    docket_id=d)
        if body is None:
            continue
        try:
            doc = json.loads(body)
        except ValueError:
            continue
        items = [doc.get("data") or {}]
        if "included" in doc:
            items += [x for x in doc.get("included") or [] if x.get("type") == "attachments"]
        else:
            ab = take(f"{a.regs_api}/documents/{d}/attachments?api_key={key}", "docket_attachments", "EPA-22",
                      docket_id=d)
            try:
                items += (json.loads(ab).get("data") or []) if ab is not None else []
            except ValueError:
                pass
        for it in items:
            for ff in (it.get("attributes") or {}).get("fileFormats") or []:
                if ff.get("fileUrl"):
                    take(ff["fileUrl"], "docket_file", "EPA-22", docket_id=d, api_size=ff.get("size"),
                         title=((it.get("attributes") or {}).get("title") or "")[:200])
    # step 3: the explicit object index, files, parts and per-component counts
    index_objs = sorted([{"url": o["url"], "part": o["part"], "kind": o["kind"]} for o in objects]
                        + [{"url": x["url"], "part": x["part"], "kind": x["kind"], "unfetched": True}
                           for x in missing if x["kind"] != "terms"], key=lambda o: (o["part"], o["url"]))
    index = {"snapshot_id": a.snapshot_id, "page_url": a.page_url, "page_blake3": page_hex, "objects": index_objs}
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": o["part"]}
             for o in objects]
    terms_ref = ("blake3:" + terms_hex) if terms_hex else ""
    parts = []
    for p in PARTS:
        pf = [f for f in files if f["part"] == p]
        pm = sorted(x["url"] for x in missing if x["part"] == p)
        n = sum(1 for o in index_objs if o["part"] == p)
        parts.append({"part": p, "manifest": fa.manifest_digest(pf), "raw_manifest": fa.manifest_digest(pf),
                      "terms_snapshot": terms_ref, "status": "Captured" if pf and not pm and terms_ref else "Partial",
                      "missing": pm, "index_count": n, "file_count": len(pf),
                      "byte_total": sum(f["byte_len"] for f in pf), "csv_count": 0})
        log.write(event="component_count", **common, part=p, index_count=n, captured=len(pf), missing=len(pm))
    status = "Captured" if all(p["status"] == "Captured" for p in parts) else "Partial"
    md = fa.manifest_digest(files)
    summary = {"status": status, "raw_manifest": md, "files": len(files), "bytes": sum(f["byte_len"] for f in files),
               "missing": len(missing), "rate_limited": limited[0], "dockets": len(dockets + sub_dockets),
               "subpages": len(subpages), "parts": {p["part"]: p["status"] for p in parts}}
    if replay:
        fa.write_text_atomic(os.path.join(edir, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(edir, "manifest.blake3"), f"{md}  {a.snapshot_id}  raw\n")
        same = md == prior.get("raw_manifest")
        log.write(event="capture_end", **common, replay=True, identical=same, **summary)
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    # step 4: the raw capture receipt and the row, both before any extractor runs
    receipt = {"receipt": "BD-004 raw capture receipt (e2e step 4); durable whatever extraction does",
               "snapshot_id": a.snapshot_id, "retrieved_utc": stamp, "status": status, "raw_manifest": md,
               "files": files, "missing": sorted(x["url"] for x in missing),
               "parts": [{k: p[k] for k in ("part", "raw_manifest", "status", "missing", "index_count", "file_count")}
                         for p in parts],
               "index_snapshot": "blake3:" + index_hex, "index_page": "blake3:" + page_hex, "terms_snapshot": terms_ref,
               "rights_link": RIGHTS, "intake": "file://" + intake, "fetch_log": "capture.jsonl"}
    rtext = json.dumps(receipt, indent=1, sort_keys=True) + "\n"
    receipt_hex = fa.store(intake, rtext.encode())
    row = {"snapshot_id": a.snapshot_id, "source_ids": list(PARTS), "url": a.page_url, "retrieved_utc": stamp,
           "status": status, "missing": receipt["missing"], "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"], "manifest": md,
           "terms_url": a.terms_url, "terms_snapshot": terms_ref, "rights_link": RIGHTS, "intake": "file://" + intake,
           "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit", "index_page": "blake3:" + page_hex,
           "page_last_updated": m.group(1) if m else "", "raw_manifest": md, "raw_capture": "blake3:" + receipt_hex,
           "generated_count": 0, "files": files, "parts": parts}
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
    fa.write_text_atomic(os.path.join(a.evidence, "raw_capture.json"), rtext)
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={summary['bytes']}  status={status}\n")
    got = fa.b3_files([fa.blob_path(intake, f["blake3"]) for f in files])
    bad = [f["path"] for f in files if got.get(fa.blob_path(intake, f["blake3"])) != f["blake3"]]
    log.write(event="capture_end", **common, raw_capture="blake3:" + receipt_hex, rehash_mismatches=len(bad), **summary)
    print(json.dumps({**summary, "raw_capture": "blake3:" + receipt_hex}, indent=1, sort_keys=True))
    if bad:
        print(json.dumps({"code": 505, "name": "digest_mismatch", "first": bad[0]}), file=sys.stderr)
        return 8
    return 0 if status == "Captured" else 5


# ── canonical CSV: one writer for every extractor's own typed values ────────────────────────────────────────────
# RFC 4180 quoting, UTF-8, LF line ends; header = column names in Access ordinal order; NULL = an empty unquoted field
# and a zero-length string = "" (Access keeps them apart). Rows are sorted by their encoded UTF-8 bytes: an Access
# table has no row order, so the file depends only on the multiset of rows. Integer kinds: decimal digits. Double: the
# shortest decimal that round-trips, no exponent, no trailing ".0". Single: the shortest decimal that round-trips
# through float32. Currency and Numeric: the exact decimal, no exponent, no trailing zeros. Boolean: 1 or 0.
# Date/time: "YYYY-MM-DD HH:MM:SS", rounded half up to the second. Binary/OLE: lowercase hex. GUID: lowercase, no
# braces. Text: exactly as stored. A value the writer cannot place is written "?<json>" and so never matches a real
# value. Nothing here reads the process locale.
KIND_A = {"text": "text", "memo": "text", "double": "double", "float": "single", "long": "int", "integer": "int",
          "byte": "int", "bigint": "int", "currency": "decimal", "numeric": "decimal", "datetime": "datetime",
          "datetimextended": "datetimeext", "boolean": "bool", "ole": "binary", "binary": "binary", "repid": "guid"}
KIND_B = {"TEXT": "text", "MEMO": "text", "DOUBLE": "double", "FLOAT": "single", "LONG": "int", "INT": "int",
          "BYTE": "int", "BIG_INT": "int", "MONEY": "decimal", "NUMERIC": "decimal", "SHORT_DATE_TIME": "datetime",
          "EXT_DATE_TIME": "datetimeext", "BOOLEAN": "bool", "OLE": "binary", "BINARY": "binary", "GUID": "guid"}
DT_RE = re.compile(r"^([+-]?\d{4,6})-(\d\d)-(\d\d)[T ](\d\d):(\d\d):(\d\d)(?:\.(\d{1,9}))?Z?$")
INT_RE = re.compile(r"^[+-]?\d+$")


def kind_mdbtools(t):
    t = t.lower()
    for k, v in (("text", "text"), ("memo", "text"), ("double", "double"), ("single", "single"),
                 ("long integer", "int"), ("integer", "int"), ("byte", "int"), ("big int", "int"),
                 ("currency", "decimal"), ("numeric", "decimal"), ("datetime", "datetime"), ("date", "datetime"),
                 ("boolean", "bool"), ("ole", "binary"), ("binary", "binary"), ("replication", "guid")):
        if t.startswith(k):
            return v
    return "other:" + t


def plain(d):
    s = format(d, "f")
    if "." in s:
        s = s.rstrip("0").rstrip(".")
    return "0" if s in ("", "+") else s


def fnum(x):
    if x != x:
        return "NaN"
    if x in (float("inf"), float("-inf")):
        return "Infinity" if x > 0 else "-Infinity"
    return plain(decimal.Decimal(repr(x)))


def f32(x):
    v = struct.unpack("<f", struct.pack("<f", x))[0]
    if v != v or v in (float("inf"), float("-inf")):
        return fnum(v)
    for p in range(1, 10):
        s = "%.*g" % (p, v)
        if struct.unpack("<f", struct.pack("<f", float(s)))[0] == v:
            return plain(decimal.Decimal(s)) if not (v == 0 and s.startswith("-")) else "-0"
    return fnum(v)


def canon_datetime(v):
    m = DT_RE.match(v) if isinstance(v, str) else None
    if not m:
        return "?" + json.dumps(v)
    try:
        t = dt.datetime(*(int(x) for x in m.groups()[:6]))
    except (ValueError, OverflowError):
        return "?" + json.dumps(v)
    if int(((m.group(7) or "") + "000")[:3]) >= 500:
        t += dt.timedelta(seconds=1)
    return f"{t.year:04d}-{t.month:02d}-{t.day:02d} {t.hour:02d}:{t.minute:02d}:{t.second:02d}"


def canon(kind, v):
    if v is None:
        return None
    try:
        if kind == "text":
            return v if isinstance(v, str) else "?" + json.dumps(v)
        if kind == "int":
            if isinstance(v, bool):
                return "?" + json.dumps(v)
            if isinstance(v, int) or (isinstance(v, str) and INT_RE.match(v)):
                return str(int(v))
            return "?" + json.dumps(v)
        if kind in ("double", "single"):
            if isinstance(v, bool) or not isinstance(v, (int, float, str)):
                return "?" + json.dumps(v)
            x = float(v)
            if kind == "double":
                return "-0" if x == 0 and str(v).startswith("-") else fnum(x)
            return f32(x)
        if kind == "decimal":
            return plain(decimal.Decimal(str(v)))
        if kind == "bool":
            if isinstance(v, bool):
                return "1" if v else "0"
            return {1: "1", -1: "1", 0: "0"}.get(v, "?" + json.dumps(v)) if isinstance(v, int) else "?" + json.dumps(v)
        if kind == "datetime":
            return canon_datetime(v)
        if kind == "binary":
            return v[4:] if isinstance(v, str) and v.startswith("hex:") else "?" + json.dumps(v)
        if kind == "guid":
            return v.strip("{}").lower() if isinstance(v, str) else "?" + json.dumps(v)
    except (ValueError, ArithmeticError, TypeError):
        pass
    return "?" + json.dumps(v, sort_keys=True)


def enc(f):
    if f is None:
        return ""
    if f == "" or any(c in f for c in ',"\n\r'):
        return '"' + f.replace('"', '""') + '"'
    return f


def line_of(row):
    return ",".join(enc(x) for x in row) + "\n"


def canonical_csv(columns, rows):
    return (",".join(enc(n) for n, _ in columns) + "\n" + "".join(sorted(line_of(r) for r in rows))).encode("utf-8")


def parse_canonical(data):
    """RFC 4180 reader that keeps NULL (an empty unquoted field) apart from "" (an empty quoted field)."""
    text, rows, row, buf, quoted, inq, i = data.decode("utf-8"), [], [], [], False, False, 0
    n = len(text)
    while i < n:
        c = text[i]
        if inq:
            if c == '"':
                if text[i + 1: i + 2] == '"':
                    buf.append('"')
                    i += 2
                    continue
                inq = False
            else:
                buf.append(c)
        elif c == '"' and not buf and not quoted:
            inq = quoted = True
        elif c in ",\n":
            row.append("".join(buf) if (buf or quoted) else None)
            buf, quoted = [], False
            if c == "\n":
                rows.append(row)
                row = []
        else:
            buf.append(c)
        i += 1
    if buf or quoted or row:
        row.append("".join(buf) if (buf or quoted) else None)
        rows.append(row)
    return (rows[0] if rows else []), rows[1:]


def cell_class(u, v):
    for x, y in ((u, v), (v, u)):
        if isinstance(x, str) and isinstance(y, str) and re.fullmatch(r"\d+", x) and re.fullmatch(r"[+-]?\d+(\.0+)?([eE]\+?\d+)?", y):
            try:
                if float(y) == int(x) and y != x:
                    return "float_coerced_id"
            except ValueError:
                pass
    return "value"


def compare(cols_a, rows_a, cols_b, rows_b, limit=50):
    """Cell-for-cell comparison of two canonical tables as multisets of rows. Unmatched rows are paired by their
    leading key columns, then in sorted order, and each pair is reported cell by cell."""
    names_a, names_b = [c[0] if isinstance(c, (list, tuple)) else c for c in cols_a], \
        [c[0] if isinstance(c, (list, tuple)) else c for c in cols_b]
    la = collections.Counter(line_of(r) for r in rows_a)
    lb = collections.Counter(line_of(r) for r in rows_b)
    by_a, by_b = {line_of(r): r for r in rows_a}, {line_of(r): r for r in rows_b}
    only_a = sorted((la - lb).elements(), key=lambda s: (by_a[s][:2] != [None, None], [str(x) for x in by_a[s][:2]], s))
    only_b = sorted((lb - la).elements(), key=lambda s: (by_b[s][:2] != [None, None], [str(x) for x in by_b[s][:2]], s))
    cells, differing = [], set()
    if names_a == names_b:
        for x, y in zip(only_a, only_b):
            ra, rb = by_a[x], by_b[y]
            for j, (u, v) in enumerate(zip(ra, rb)):
                if u != v:
                    differing.add(names_a[j])
                    if len(cells) < limit:
                        cells.append({"row_key": ra[:2], "column": names_a[j], "a": u, "b": v, "class": cell_class(u, v)})
    agree = names_a == names_b and not only_a and not only_b
    return {"agree": agree, "header_equal": names_a == names_b, "rows_a": len(rows_a), "rows_b": len(rows_b),
            "only_in_a": len(only_a), "only_in_b": len(only_b), "columns_differing": sorted(differing),
            "unpaired_rows": abs(len(only_a) - len(only_b)), "cells": cells}


# ── extractors ──────────────────────────────────────────────────────────────────────────────────────────────────
def run_stream(cmd, kinds, wall_sec, env=None):
    """Run one extractor process under its wall-time guard and parse its line protocol into
    {table: {"columns", "rows", "declared_rows"} | {"error"}}. A process that fails, is stopped by the guard or
    writes an unreadable line yields no tables at all: its partial output is never used."""
    t0 = time.time()
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    fired = threading.Event()

    def guard():
        fired.set()
        p.kill()  # this process only: the extractor this function started
    timer = threading.Timer(max(float(wall_sec), 0.0), guard)
    timer.start()
    err = []
    te = threading.Thread(target=lambda: err.append(p.stderr.read()))
    te.start()
    tables, cur, cols, bad = {}, None, None, None
    try:
        for raw in p.stdout:
            if not raw.strip():
                continue
            o = json.loads(raw)
            if isinstance(o, dict) and "table" in o:
                if "error" in o:
                    tables[o["table"]] = {"error": o["error"]}
                    cur = None
                    continue
                cur = o["table"]
                cols = [(n, kinds.get(ty, "other:" + ty)) for n, ty in o["columns"]]
                tables[cur] = {"columns": cols, "rows": []}
            elif isinstance(o, dict) and "end" in o:
                t = tables.get(o["end"])
                if cur != o["end"] or t is None or "rows" not in t:
                    bad = f"end line for {o['end']!r} out of sequence"
                elif len(t["rows"]) != o["rows"]:
                    tables[cur] = {"error": f"rows read {len(t['rows'])} != rows streamed {o['rows']}"}
                else:
                    t["declared_rows"] = o.get("declared_rows")
                cur = None
            elif cur is not None and isinstance(o, list):
                tables[cur]["rows"].append([canon(k, v) for (_, k), v in zip(cols, o)])
            else:
                bad = "unexpected line outside a table"
    except ValueError as e:
        bad = f"unreadable output line: {e}"
    rc = p.wait()
    timer.cancel()
    te.join()
    status = {"exit": rc, "budget_exceeded": fired.is_set(), "wall_sec": wall_sec, "seconds": round(time.time() - t0, 1),
              "stderr_tail": b"".join(err).decode("utf-8", "replace")[-400:]}
    if fired.is_set() or rc != 0 or bad:
        status["failed"] = "stopped by the budget guard" if fired.is_set() else (bad or f"exit {rc}")
        return {}, status
    return tables, status


def mdbtools_table(path, table, wall_sec):
    """The recorded cross-check (never a qualifier): mdbtools, as RR5 names it, on one table."""
    try:
        sch = subprocess.run(["mdb-schema", "--table", table, path], capture_output=True, text=True, timeout=wall_sec).stdout
        block = sch[sch.find("CREATE TABLE"):]
        block = block[:block.find(");")] if ");" in block else block
        cols = []
        for ln in block.splitlines()[1:]:
            mm = re.match(r"\s*\[(.+?)\]\s+(.+?),?\s*$", ln)
            if mm:
                cols.append((mm.group(1), kind_mdbtools(mm.group(2))))
        if not cols:
            return {"error": "mdb-schema returned no columns"}
        pr = subprocess.run(["mdb-json", "-D", "%Y-%m-%d %H:%M:%S", "-T", "%Y-%m-%d %H:%M:%S", path, table],
                            capture_output=True, timeout=wall_sec)
    except subprocess.TimeoutExpired:
        return {"error": "stopped by the budget guard"}
    if pr.returncode != 0:
        return {"error": f"mdb-json exit {pr.returncode}"}
    rows = []
    for ln in pr.stdout.decode("utf-8", "replace").splitlines():
        if ln.strip():
            o = json.loads(ln)
            rows.append([canon(k, o.get(n)) for n, k in cols])
    return {"columns": cols, "rows": rows}


def extractor_pins(a):
    """Name, version and digest of every extractor component; refuses (exit 2) unless both are the pinned builds."""
    def b3(p):
        rp = os.path.realpath(p)
        return fa.b3_files([rp]).get(rp, "") if os.path.isfile(rp) else ""

    def which(x):
        return subprocess.run(["which", x], capture_output=True, text=True).stdout.strip()
    tools_lock = os.path.join(a.mdbreader_dir, "package-lock.json")
    problems = []
    if not os.path.isfile(tools_lock) or b3(tools_lock) != b3(A_LOCK):
        problems.append("extractor A: the tools dir lock differs from scripts/archive/mdbreader_extract/package-lock.json "
                        "(install with `npm ci --ignore-scripts` from that lock)")
    lock = json.load(open(A_LOCK, encoding="utf-8")) if os.path.isfile(A_LOCK) else {"packages": {}}
    mr = lock["packages"].get("node_modules/mdb-reader", {})
    jar = a.jackcess_jar or ""
    jar_sha = hashlib.sha256(open(jar, "rb").read()).hexdigest() if os.path.isfile(jar) else ""
    if jar_sha != JACKCESS_SHA256:
        problems.append(f"extractor B: {jar or 'no jar'} is not jackcess-5.0.4.jar (sha256 {JACKCESS_SHA256})")
    node, java = which("node"), which("java")
    nv = subprocess.run(["node", "--version"], capture_output=True, text=True).stdout.strip() if node else ""
    jv = subprocess.run(["java", "-version"], capture_output=True, text=True) if java else None
    pins = {"A": {"name": "mdb-reader", "version": mr.get("version", ""), "integrity": mr.get("integrity", ""),
                  "lock_blake3": b3(A_LOCK), "runner": "scripts/archive/mdbreader_extract/extract.mjs",
                  "runner_blake3": b3(A_RUNNER), "runtime": f"node {nv}", "runtime_blake3": b3(node) if node else ""},
            "B": {"name": "jackcess", "version": "5.0.4", "jar_sha256": jar_sha, "jar_blake3": b3(jar) if jar else "",
                  "runner": "scripts/archive/jackcess_extract/Extract.java", "runner_blake3": b3(B_RUNNER),
                  "runtime": ((jv.stderr or jv.stdout).splitlines() or [""])[0] if jv else "",
                  "runtime_blake3": b3(java) if java else ""}}
    if a.mdbtools_crosscheck:
        mj = which("mdb-json")
        pins["C_crosscheck"] = {"name": "mdbtools", "role": "recorded cross-check; never qualifies a table",
                                "version": subprocess.run(["mdb-json", "--version"], capture_output=True,
                                                          text=True).stdout.strip() if mj else "",
                                "mdb_json_blake3": b3(mj) if mj else "", "mdb_schema_blake3": b3(which("mdb-schema"))}
    if a.b_cmd_json:
        pins["B"]["override"] = "test override of extractor B's command (never used for a real capture)"
    return pins, problems


def access_dbs(intake, raw):
    """The posted Access databases, plus each Access member of an archived zip that no posted file duplicates."""
    dbs = [{"label": f["path"], "name": os.path.basename(f["path"]), "blake3": f["blake3"], "part": f["part"],
            "source": "posted"} for f in raw if ACCESS.search(f["path"])]
    posted = {d["blake3"]: d["label"] for d in dbs}
    members = []
    for f in raw:
        if not f["path"].lower().endswith(".zip"):
            continue
        try:
            with zipfile.ZipFile(fa.blob_path(intake, f["blake3"])) as z:
                for i in z.infolist():
                    if ACCESS.search(i.filename):
                        data = z.read(i.filename)
                        h = fa.b3_bytes(data)
                        members.append({"zip": f["path"], "member": i.filename, "blake3": h, "byte_len": len(data),
                                        "identical_to": posted.get(h, "")})
                        if h not in posted:
                            fa.store(intake, data)
                            dbs.append({"label": f"{f['path']}#{i.filename}", "name": os.path.basename(i.filename),
                                        "blake3": h, "part": f["part"], "source": "zip_member"})
                            posted[h] = dbs[-1]["label"]
        except zipfile.BadZipFile as e:
            members.append({"zip": f["path"], "error": f"BadZipFile: {e}"})
    return dbs, members


def csv_path(snap, dbname, table):
    return f"{CSV_PREFIX}{snap}/{dbname}/{table.replace('%', '%25').replace('/', '%2F')}.csv"


def agreement_digest(records):
    lines = sorted(f"{r['csv_blake3']}  {r['db_blake3']}  {r['table']}\n" for r in records if r["qualified"])
    return "blake3:" + fa.b3_bytes("".join(lines).encode())


def cmd_extract(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=False)
    pins, pin_problems = extractor_pins(a)
    if pin_problems and not a.b_cmd_json:
        fa.refuse(919, "extractor_not_pinned", 2, problems=pin_problems)
    rows = fa.load_registry(a.registry)
    r = next((x for x in rows if x["snapshot_id"] == a.snapshot_id), None)
    if r is None or not r.get("raw_capture"):
        fa.refuse(506, "raw_capture_missing", 5, hint="run `icr_capture.py capture` first")
    receipt, err = read_json_blob(intake, r["raw_capture"])
    if err:
        fa.refuse(505 if err.startswith("505") else 506, "raw_capture_receipt", 8 if err.startswith("505") else 5, detail=err)
    raw = [f for f in r["files"] if not f["path"].startswith(CSV_PREFIX)]
    key = lambda f: (f["path"], f["blake3"])  # noqa: E731
    if sorted(raw, key=key) != sorted(receipt["files"], key=key):
        fa.refuse(505, "raw_entry_altered", 8, hint="the row's raw entries differ from the raw capture receipt")
    got = fa.b3_files([fa.blob_path(intake, f["blake3"]) for f in raw])
    bad = [f["path"] for f in raw if got.get(fa.blob_path(intake, f["blake3"])) != f["blake3"]]
    if bad:
        fa.refuse(505, "digest_mismatch", 8, first=bad[0], count=len(bad))
    replay = bool(r.get("extraction"))
    stamp = fa.utcnow()
    edir = fresh_dir(os.path.join(a.evidence, "supplementary", stamp.replace(":", ""))) if replay else a.evidence
    log = fa.Log(os.path.join(edir, "extraction.jsonl"))
    common = {"snapshot_id": a.snapshot_id}
    short = {"A": f"{pins['A']['name']} {pins['A']['version']} {pins['A']['integrity'][:19]}",
             "B": f"{pins['B']['name']} {pins['B']['version']} sha256:{pins['B']['jar_sha256'][:16]}"}
    log.write(event="extract_start", **common, budget=bud, extractors=pins, raw_manifest=r.get("raw_manifest"),
              replay=replay)
    dbs, members = access_dbs(intake, raw)
    log.write(event="zip_access_members", **common, members=members)
    wall = bud["wall_min"] * 60
    a_wall = wall if a.a_wall_sec is None else a.a_wall_sec
    b_wall = wall if a.b_wall_sec is None else a.b_wall_sec
    mem_mb = max(int(bud["mem_gb"] * 1024), 256)
    env = dict(os.environ, LC_ALL=a.extractor_locale, LANG=a.extractor_locale)
    records, dis_tables, runs, process_failed = [], [], [], []
    for d in dbs:
        path = fa.blob_path(intake, d["blake3"])
        a_cmd = ["node", f"--max-old-space-size={mem_mb}", A_RUNNER, a.mdbreader_dir, path]
        b_cmd = (json.loads(a.b_cmd_json) if a.b_cmd_json else
                 ["java", f"-Xmx{max(mem_mb // 1024, 1)}g", "-cp", a.jackcess_jar, B_RUNNER]) + [path]
        run = {"db": d["label"]}
        runs.append(run)
        out = {}
        for side, cmd, kinds, wsec in (("A", a_cmd, KIND_A, a_wall), ("B", b_cmd, KIND_B, b_wall)):
            out[side], run[side] = run_stream(cmd, kinds, wsec, env)
            log.write(event="extractor_run", **common, extractor=side, db=d["label"], db_blake3=d["blake3"],
                      **run[side], tables=len(out[side]))
            if run[side].get("failed"):
                process_failed.append(f"{side} on {d['label']}: {run[side]['failed']}")
                break
        if process_failed:  # stop at the first failed process: this extraction is void
            break
        ta, tb = out["A"], out["B"]
        for name in sorted(set(ta) | set(tb)):
            ra = ta.get(name) or {"error": "not listed by extractor A"}
            rb = tb.get(name) or {"error": "not listed by extractor B"}
            rec = {"db": d["label"], "db_blake3": d["blake3"], "db_source": d["source"], "part": d["part"],
                   "table": name, "qualified": False}
            sides = {}
            for side, res in (("a", ra), ("b", rb)):
                if "error" in res:
                    rec[side] = {"error": res["error"]}
                    continue
                data = canonical_csv(res["columns"], res["rows"])
                sides[side] = (res, data, fa.store(intake, data))  # staged: stored, unlisted until qualified
                rec[side] = {"rows": len(res["rows"]), "declared_rows": res.get("declared_rows"),
                             "blake3": sides[side][2], "byte_len": len(data)}
            reason = ""
            if len(sides) < 2:
                reason = "extraction failed: " + "; ".join(f"{s.upper()} {rec[s]['error']}" for s in "ab" if "error" in rec[s])
            else:
                (ra, da, ha), (rb, db_, hb) = sides["a"], sides["b"]
                cmp_ = compare(ra["columns"], ra["rows"], rb["columns"], rb["rows"])
                kinds_equal = ra["columns"] == rb["columns"]
                rec["columns"] = [list(c) for c in ra["columns"]]
                rec["compare"] = {k: cmp_[k] for k in ("header_equal", "only_in_a", "only_in_b", "columns_differing",
                                                       "unpaired_rows")} | {"kinds_equal": kinds_equal}
                if not kinds_equal:
                    reason = "column kinds differ: A " + json.dumps(ra["columns"]) + " B " + json.dumps(rb["columns"])
                elif not cmp_["agree"] or ha != hb:
                    reason = f"cells differ: {cmp_['only_in_a']} row(s) only in A, {cmp_['only_in_b']} only in B"
                elif ra.get("declared_rows") != len(ra["rows"]) or rb.get("declared_rows") != len(rb["rows"]):
                    reason = (f"row count unreconciled: read {len(ra['rows'])}, declared A {ra.get('declared_rows')} "
                              f"B {rb.get('declared_rows')}")
                if reason:
                    dis_tables.append({"db": d["label"], "table": name, "part": d["part"], "reason": reason,
                                       "a_blake3": ha, "b_blake3": hb, "cells": cmp_["cells"],
                                       "only_in_a": cmp_["only_in_a"], "only_in_b": cmp_["only_in_b"]})
                else:
                    rec.update(qualified=True, csv=csv_path(a.snapshot_id, d["name"], name), csv_blake3=ha,
                               byte_len=len(da))
            if reason and len(sides) < 2:
                dis_tables.append({"db": d["label"], "table": name, "part": d["part"], "reason": reason, "cells": []})
            if reason:
                rec["reason"] = reason
            if a.mdbtools_crosscheck and "a" in sides:
                rc_ = mdbtools_table(path, name, a_wall)
                if "error" in rc_:
                    rec["mdbtools"] = "error: " + rc_["error"]
                else:
                    c3 = compare(sides["a"][0]["columns"], sides["a"][0]["rows"], rc_["columns"], rc_["rows"], limit=0)
                    rec["mdbtools"] = "agrees with A" if c3["agree"] else \
                        f"differs from A: {c3['only_in_a']} row(s); columns {c3['columns_differing'][:8]}"
            records.append(rec)
            log.write(event="table", **common, extractors=short, db=d["label"], table=name, part=d["part"],
                      rows=(rec.get("a") or {}).get("rows"), a_blake3=(rec.get("a") or {}).get("blake3"),
                      b_blake3=(rec.get("b") or {}).get("blake3"), csv_blake3=rec.get("csv_blake3", ""),
                      agreement="qualified" if rec["qualified"] else "listed: " + rec.get("reason", "")[:200],
                      mdbtools=rec.get("mdbtools", ""))
    attempt = {"snapshot_id": a.snapshot_id, "started": stamp, "budget": bud, "extractors": pins, "runs": runs,
               "raw_manifest": r.get("raw_manifest"), "zip_access_members": members}
    if process_failed:  # failed extraction: the row stays exactly as captured; nothing is listed or verified
        adir = fresh_dir(os.path.join(a.evidence, "attempts", stamp.replace(":", "")))
        fa.write_text_atomic(os.path.join(adir, "extraction_attempt.json"),
                             json.dumps({**attempt, "failed": process_failed}, indent=1, sort_keys=True) + "\n")
        log.write(event="extract_end", **common, failed=process_failed, row_unchanged=True, csv_listed=0)
        print(json.dumps({"extraction": "failed", "failed": process_failed, "row_unchanged": True,
                          "status": r.get("status")}, indent=1, sort_keys=True))
        return 5
    records.sort(key=lambda x: (x["db"], x["table"]))
    dis_tables.sort(key=lambda x: (x["db"], x["table"]))
    dis_hex = fa.store(intake, (json.dumps({"snapshot_id": a.snapshot_id, "tables": dis_tables}, indent=1,
                                           sort_keys=True, ensure_ascii=False) + "\n").encode())
    agree = agreement_digest(records)
    record = {**attempt, "tables": records, "agreement_digest": agree, "disagreements": "blake3:" + dis_hex,
              "tables_extracted": len(records), "tables_qualified": sum(1 for x in records if x["qualified"])}
    rtext = json.dumps(record, indent=1, sort_keys=True) + "\n"
    rec_hex = fa.store(intake, rtext.encode())
    fa.write_text_atomic(os.path.join(edir, "extraction.json"), rtext)
    new_csv = {x["csv"]: {"path": x["csv"], "byte_len": x["byte_len"], "blake3": x["csv_blake3"], "part": x["part"]}
               for x in records if x["qualified"]}
    listed = {f["path"]: f for f in r["files"] if f["path"].startswith(CSV_PREFIX)}
    changed = sorted(p for p in listed if p not in new_csv or new_csv[p]["blake3"] != listed[p]["blake3"])
    added = sorted(p for p in new_csv if p not in listed)
    summary = {"tables_extracted": len(records), "tables_qualified": record["tables_qualified"],
               "tables_listed": len(dis_tables), "agreement_digest": agree, "disagreements": "blake3:" + dis_hex,
               "extraction": "blake3:" + rec_hex}
    if changed:  # a listed CSV would change or vanish: the row is never rewritten
        log.write(event="extract_end", **common, replay=replay, changed=changed[:20], row_unchanged=True, **summary)
        print(json.dumps({"replay": replay, "changed": len(changed), "first": changed[0], **summary}, indent=1,
                         sort_keys=True))
        return 8
    if replay and not added:
        same = agree == r.get("agreement_digest")
        log.write(event="extract_end", **common, replay=True, identical=same, **summary)
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    # step 6: append the qualified CSVs (never altering a raw entry), recompute the part and row manifests
    prior = r
    r = copy.deepcopy(prior)
    files = raw + [listed[p] for p in sorted(listed)] + [new_csv[p] for p in added]
    for p in r["parts"]:
        pf = [f for f in files if f["part"] == p["part"]]
        p.update(manifest=fa.manifest_digest(pf), file_count=len(pf), byte_total=sum(f["byte_len"] for f in pf),
                 csv_count=sum(1 for f in pf if f["path"].startswith(CSV_PREFIX)))
    md = fa.manifest_digest(files)
    r.update(files=files, file_count=len(files), byte_total=sum(f["byte_len"] for f in files), manifest=md,
             generated_count=sum(1 for f in files if f["path"].startswith(CSV_PREFIX)), extraction="blake3:" + rec_hex,
             extractions=list(r.get("extractions", [])) + ["blake3:" + rec_hex], agreement_digest=agree,
             disagreements="blake3:" + dis_hex, tables_extracted=len(records),
             tables_qualified=record["tables_qualified"], tables_listed=len(dis_tables), extraction_budget=bud,
             extractors=json.dumps({k: {kk: v[kk] for kk in ("name", "version")} for k, v in pins.items()},
                                   sort_keys=True))
    fa.publish_snapshots(a.registry, [r], {a.snapshot_id: prior})
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={r['byte_total']}  status={r['status']}\n")
    got = fa.b3_files([fa.blob_path(intake, f["blake3"]) for f in files])
    bad = [f["path"] for f in files if got.get(fa.blob_path(intake, f["blake3"])) != f["blake3"]]
    log.write(event="extract_end", **common, replay=replay, appended=len(added), manifest=md, rehash_mismatches=len(bad),
              **summary)
    print(json.dumps({"appended": len(added), "manifest": md, "files": len(files), **summary}, indent=1, sort_keys=True))
    return 8 if bad else 0


# ── the named evidence check ───────────────────────────────────────────────────────────────────────────────────
def cmd_check(a):
    intake = fa.valid_intake(a.intake, create=False)
    ns = argparse.Namespace(snapshot_id=a.snapshot_id, intake=a.intake, registry=a.registry, output=None, today=None,
                            escalate_on=None, committed=os.path.join(a.evidence, "manifest.blake3"))
    buf = io.StringIO()
    refused_exit = 0
    with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(io.StringIO()):
        try:
            fa.cmd_check(ns)
        except fa.Refusal as e:
            refused_exit = int(e.code or 5)
    text = buf.getvalue()
    base = json.loads(text) if text.strip().startswith("{") else {"problems": [text.strip()], "exit": 5}
    problems = [(base.get("exit", 0) or 0, t) for t in base.get("problems", [])]
    if base.get("refused"):
        # A refusal from the manifest check is a failure of this check, never a pass. It once printed the 506 and
        # still exited 0 with arm_00a "pass" (found by the BD-004 verifier, 2026-12-03).
        problems.append((refused_exit or 5, f"{base.get('code')} {base.get('name')}: the manifest check refused"))
    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    if r is None and not base.get("refused"):
        problems.append((5, f"506 snapshot_row_missing: no {a.snapshot_id} row in {a.registry}"))
    ext = {}
    if r is not None and r.get("status") != "SourceGone":
        files = r.get("files", [])
        raw = [f for f in files if not f["path"].startswith(CSV_PREFIX)]
        csvs = [f for f in files if f["path"].startswith(CSV_PREFIX)]
        receipt, err = read_json_blob(intake, r.get("raw_capture"))
        if err:
            problems.append((8 if err.startswith("505") else 5, "raw capture receipt: " + err))
        else:
            ev = os.path.join(a.evidence, "raw_capture.json")
            if not os.path.isfile(ev) or fa.b3_files([ev]).get(ev) != r["raw_capture"][7:]:
                problems.append((8, f"505 digest_mismatch: {ev} is not the receipt {r['raw_capture']}"))
            key = lambda f: (f["path"], f["blake3"], f["byte_len"], f["part"])  # noqa: E731
            if sorted(raw, key=key) != sorted(receipt["files"], key=key):
                problems.append((8, "505 raw entry altered: the row's raw files differ from the raw capture receipt"))
            if not (fa.manifest_digest(raw) == receipt["raw_manifest"] == r.get("raw_manifest")):
                problems.append((8, "505 digest_mismatch: raw manifest"))
        index, err = read_json_blob(intake, r.get("index_snapshot"))
        perr = rehash_blob(intake, r.get("index_page")) if r.get("index_page") else "index page locator missing"
        if perr:
            problems.append((8 if perr.startswith("505") else 5, "index page: " + perr))
        for p in r.get("parts", []):
            pf = [f for f in files if f["part"] == p["part"]]
            praw = [f for f in pf if not f["path"].startswith(CSV_PREFIX)]
            if fa.manifest_digest(pf) != p.get("manifest"):
                problems.append((8, f"505 digest_mismatch: part {p['part']} sub-manifest"))
            if fa.manifest_digest(praw) != p.get("raw_manifest"):
                problems.append((8, f"505 digest_mismatch: part {p['part']} raw sub-manifest"))
            n = sum(1 for o in index["objects"] if o["part"] == p["part"]) if index else None
            if n is not None and n != p.get("index_count"):
                problems.append((5, f"part {p['part']}: index count {n} re-derived != recorded {p.get('index_count')}"))
            if len(praw) + len(p.get("missing", [])) != p.get("index_count"):
                problems.append((5, f"component count: part {p['part']} has {len(praw)} raw file(s) + "
                                    f"{len(p.get('missing', []))} missing != index {p.get('index_count')}"))
            if p.get("status") == "Captured" and (p.get("missing") or not p.get("terms_snapshot")):
                problems.append((5, f"part {p['part']} says Captured with a gap or no terms digest"))
            if p.get("csv_count", 0) != sum(1 for f in pf if f["path"].startswith(CSV_PREFIX)):
                problems.append((5, f"part {p['part']}: csv_count disagrees with its files"))
        if int(r.get("generated_count", 0)) != len(csvs):
            problems.append((5, f"generated_count {r.get('generated_count')} != CSV files listed {len(csvs)}"))
        if r.get("extraction"):
            rec, err = read_json_blob(intake, r["extraction"])
            dis, derr = read_json_blob(intake, r.get("disagreements"))
            if err or derr:
                problems.append((8 if (err or derr).startswith("505") else 5, "extraction ledger: " + (err or derr)))
            else:
                q = {x["csv"]: x for x in rec["tables"] if x["qualified"]}
                raw_parts = {f["path"]: f["part"] for f in raw}
                for f in csvs:
                    x = q.get(f["path"])
                    if x is None:
                        problems.append((5, f"902 a listed CSV is not a qualified table: {f['path']}"))
                    elif x["csv_blake3"] != f["blake3"] or not (x["a"]["blake3"] == x["b"]["blake3"] == f["blake3"]):
                        problems.append((8, f"505 digest_mismatch: CSV {f['path']} is not the agreed A = B bytes"))
                    elif x["part"] != f["part"] or raw_parts.get(x["db"].split("#")[0]) != f["part"]:
                        problems.append((5, f"902 CSV filed under the wrong part: {f['path']} under {f['part']}"))
                unlisted = sorted(set(q) - {f["path"] for f in csvs})
                if unlisted:
                    problems.append((5, f"{len(unlisted)} qualified table(s) not listed, first {unlisted[0]}"))
                if agreement_digest(rec["tables"]) != r.get("agreement_digest") or rec["agreement_digest"] != r.get("agreement_digest"):
                    problems.append((8, "505 digest_mismatch: agreement digest"))
                named = {(t["db"], t["table"]) for t in dis["tables"]}
                silent = [x["table"] for x in rec["tables"] if not x["qualified"] and (x["db"], x["table"]) not in named]
                if silent:
                    problems.append((5, f"{len(silent)} unqualified table(s) missing from the disagreement list, first {silent[0]}"))
                if r.get("tables_qualified") != len(q) or r.get("tables_extracted") != len(rec["tables"]):
                    problems.append((5, "table counts in the row disagree with the extraction ledger"))
                ext = {"tables_extracted": len(rec["tables"]), "tables_qualified": len(q),
                       "tables_listed": len(dis["tables"]), "agreement_digest": rec["agreement_digest"],
                       "extractors": {k: f"{v['name']} {v['version']}" for k, v in rec["extractors"].items()}}
        elif csvs:
            problems.append((5, "902 CSV files listed with no extraction ledger"))
    code = max([c for c, _ in problems], default=0)
    out = {**base, "check": "archive manifest and extraction evidence check", "extraction": ext,
           "problems": [t for _, t in problems], "exit": code,
           "arm_00a": "pass" if code == 0 or (r and r.get("status") == "SourceGone" and r.get("mirror") and code < 8) else "fail"}
    text = json.dumps(out, sort_keys=True, indent=1) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
    print(text, end="")
    print(f"output blake3:{fa.b3_bytes(text.encode())}", file=sys.stderr)
    return code


def cmd_compare(a):
    with open(a.a, "rb") as fh:
        ha, ra = parse_canonical(fh.read())
    with open(a.b, "rb") as fh:
        hb, rb = parse_canonical(fh.read())
    c = compare(ha, ra, hb, rb)
    out = {"table": a.table or os.path.basename(a.a), "agree": c["agree"],
           "available_to_parser": c["agree"], **{k: c[k] for k in c if k != "agree"}}
    text = json.dumps(out, indent=1, sort_keys=True, ensure_ascii=False) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
    print(text, end="")
    return 0 if c["agree"] else 5


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    def common(x, budget=True):
        x.add_argument("--snapshot-id", default="WK0-01")
        for k in ("--intake", "--registry", "--evidence"):
            x.add_argument(k, required=True)
        if budget:
            x.add_argument("--cores")
            x.add_argument("--mem-gb")
            x.add_argument("--wall-min")
    c = sub.add_parser("capture")
    common(c)
    c.add_argument("--page-url", default=PAGE_URL)
    c.add_argument("--terms-url", default=TERMS_URL)
    c.add_argument("--regs-api", default="https://api.regulations.gov/v4")
    c.add_argument("--api-key", default=os.environ.get("FORL_REGULATIONS_API_KEY", "DEMO_KEY"),
                   help="regulations.gov key; the public DEMO_KEY by default. Never logged or archived")
    c.add_argument("--api-delay", type=float, default=2.0, help="seconds between regulations.gov API calls")
    c.add_argument("--mirror-api", default="https://archive.org/wayback/available")
    c.add_argument("--mirror-timestamp", default="20261127")
    c.add_argument("--resume", action="store_true", help="reuse objects an earlier capture archived (re-hashed first)")
    c.add_argument("--timeout", type=int, default=600)
    c.add_argument("--attempts", type=int, default=5)
    x = sub.add_parser("extract")
    common(x)
    x.add_argument("--mdbreader-dir", default=os.environ.get("FORL_MDBREADER_DIR", ""),
                   help="tools dir holding node_modules/mdb-reader, installed from the committed lock")
    x.add_argument("--jackcess-jar", default=os.environ.get("FORL_JACKCESS_JAR", ""))
    x.add_argument("--a-wall-sec", type=float, help="extractor A's wall time (default: the declared budget)")
    x.add_argument("--b-wall-sec", type=float, help="extractor B's wall time (default: the declared budget)")
    x.add_argument("--extractor-locale", default="C", help="LC_ALL for the extractor processes")
    x.add_argument("--no-mdbtools-crosscheck", dest="mdbtools_crosscheck", action="store_false")
    x.add_argument("--b-cmd-json", default="", help=argparse.SUPPRESS)  # tests only: plant a disagreeing extractor B
    k = sub.add_parser("check")
    common(k, budget=False)
    k.add_argument("--output")
    m = sub.add_parser("compare")
    m.add_argument("--a", required=True)
    m.add_argument("--b", required=True)
    m.add_argument("--table")
    m.add_argument("--output")
    a = p.parse_args(argv)
    try:
        return {"capture": cmd_capture, "extract": cmd_extract, "check": cmd_check, "compare": cmd_compare}[a.cmd](a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
