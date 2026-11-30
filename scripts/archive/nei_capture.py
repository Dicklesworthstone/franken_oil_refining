#!/usr/bin/env python3
"""BD-007: archive the 2023 National Emissions Inventory point-source files (SRC:EPA-17) as WK0-04.

  capture  fetch the 2023 NEI supporting-data page (the source index), the EPA terms page and the scoped objects:
           required: the page itself, the facility-process by-region zip and the SMOKE point flat file (FF10);
           conditional: the technical support document (TSD) posted on gaftp, an HTML book captured whole within
           its directory (pages, stylesheets, scripts and figures).
           The scoped list is derived from the page. An object the page itself marks unavailable ("coming soon",
           "withdrawn", ...) gets a documented-missing receipt with the page text that says so. A conditional object
           documented missing does not block `Captured`; a required one always does, and so does any undocumented
           gap. Every zip's central directory is read and every member CRC-checked before the zip counts: a truncated
           transfer is refetched, and is named missing (with its byte count and digest logged) if it stays bad.
           Writes row WK0-04 with one part, `EPA-17`, and evidence/BD-007/scoped_list.jsonl. A Captured row is never
           rewritten: a replay goes to evidence/BD-007/supplementary/<utc>/ (exit 0 identical, 8 changed).
  check    the named evidence check "archive manifest evidence check" for WK0-04. It runs forl_archive's manifest check,
           then re-derives the scoped list from the archived page and compares it with the recorded one, checks every
           captured scoped object is in the row with its digest, re-reads every archived zip's central directory and
           CRCs, and refuses `Captured` while a required object is absent.

Exit codes are forl_archive's: 0 Captured, 2 refused before work, 5 Partial / SourceGone, 8 a changed replay or a
digest mismatch.
"""
import argparse
import contextlib
import html
import io
import json
import os
import re
import sys
import urllib.parse
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

PAGE_URL = "https://www.epa.gov/air-emissions-inventories/2023-nei-supporting-data-and-summaries"
TERMS_URL = "https://www.epa.gov/web-policies-and-procedures/epa-disclaimers"
TSD_URL = "https://gaftp.epa.gov/air/nei/2023/doc/TSD/"
PART = "EPA-17"
RIGHTS = "Appendix I SRC:EPA-17 (P0 PAGE A/RA); D10-v2 Rights A/RA; sources.toml row pending BD-035"
CATALOGUE_BYTES = {"facility_process_zip": 421 * 10**6}  # RR5's "421 MB": a sanity note, never an acceptance value
# required scoped objects: (class, link pattern on the page, the words the page uses for it)
REQUIRED = (
    ("facility_process_zip", r"/2023nei_facility_process_byregion[^/]*\.zip$", r"facility[- ]process"),
    ("smoke_point_flat_file", r"/SmokeFlatFile_POINT_[^/]*\.zip$", r"SMOKE[^.<]{0,80}\bpoint\b|\bpoint\b[^.<]{0,80}flat file"),
)
TSD_WORDS = r"technical support document|\bTSD\b"
GONE_WORDS = r"coming soon|not yet available|not available|unavailable|withdrawn|removed|forthcoming|no longer"
SRC_RE = re.compile(r"""\ssrc\s*=\s*["']([^"']+)["']""", re.I)
CSS_URL_RE = re.compile(r"""url\(\s*["']?([^"')]+)["']?\s*\)""", re.I)


def main_text(page):
    t = page.decode("utf-8", "replace")
    m = re.search(r"<main", t)
    e = t.find("</main>", m.end()) if m else -1
    return t[m.start():e] if m and e > 0 else t


def plain(fragment):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", fragment))).strip()


def note_for(text, words):
    """The page's own words saying an object is unavailable: the sentence naming it next to a GONE word."""
    for s in re.split(r"(?<=[.;:!?])\s+|\s{2,}", text):
        if re.search(words, s, re.I) and re.search(GONE_WORDS, s, re.I):
            return s[:400]
    return ""


def scoped_from_page(page, base):
    """The page's scoped list: every required object it links, and a documented-missing receipt for a required or
    conditional object it marks unavailable. Deterministic in the page bytes."""
    main = main_text(page)
    text = plain(main)
    links = []
    for h in fa.HREF_RE.findall(main):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        if u not in links:
            links.append(u)
    out = []
    for cls, pat, words in REQUIRED:
        hits = [u for u in links if re.search(pat, urllib.parse.urlsplit(u).path, re.I)]
        for u in hits:
            out.append({"class": cls, "required": True, "url": u, "listed": "linked"})
        if not hits:
            note = note_for(text, words)
            out.append({"class": cls, "required": True, "url": "", "listed": "documented_missing" if note else "absent",
                        "note": note})
    note = note_for(text, TSD_WORDS)
    if note:
        out.append({"class": "tsd", "required": False, "url": "", "listed": "documented_missing", "note": note})
    return out, links


def zip_check(data):
    """Central directory and every member's CRC; a truncated or corrupt zip fails here even when its bytes hash."""
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            bad = z.testzip()
            members = [{"name": i.filename, "size": i.file_size, "crc": f"{i.CRC:08x}"} for i in z.infolist()]
            return {"zip_ok": bad is None, "first_bad_member": bad or "", "members": members}
    except (zipfile.BadZipFile, EOFError, OSError, ValueError) as e:
        return {"zip_ok": False, "first_bad_member": f"{type(e).__name__}: {e}", "members": []}


SCRIPT_BODY_RE = re.compile(r"(<script\b[^>]*>)(.*?)(</script\s*>)", re.S | re.I)


def tsd_refs(data, url, prefix):
    """Same-directory objects a TSD page or stylesheet refers to (links, sources, CSS url()). Script bodies are not
    markup: bookdown's inline `var src = "true";` is a JavaScript string, not a src attribute (the opening
    <script src=...> tag is kept)."""
    t = SCRIPT_BODY_RE.sub(lambda m: m.group(1) + m.group(3), data.decode("utf-8", "replace"))
    raw = fa.HREF_RE.findall(t) + SRC_RE.findall(t) + CSS_URL_RE.findall(t)
    inside, outside = [], []
    for h in raw:
        h = html.unescape(h).strip()
        if not h or h.startswith(("data:", "mailto:", "javascript:", "#")):
            continue
        u = urllib.parse.urldefrag(urllib.parse.urljoin(url, h))[0]
        (inside if u.startswith(prefix) and "?" not in u else outside).append(u)
    return inside, outside


def try_mirror(api, url, timestamp):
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


def scoped_lines(scoped):
    keys = ("class", "required", "kind", "url", "listed", "status", "byte_len", "blake3", "note", "reason")
    return "".join(json.dumps({k: s[k] for k in keys if k in s}, sort_keys=True) + "\n"
                   for s in sorted(scoped, key=lambda s: (not s["required"], s["class"], s.get("url", ""))))


def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    tools = fa.tool_versions()
    me = os.path.abspath(__file__)
    tools.update(capturer="scripts/archive/nei_capture.py", capturer_blake3=fa.b3_files([me])[me])
    rows = fa.load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    replay = prior is not None and prior.get("status") == "Captured"
    stamp = fa.utcnow()
    edir = a.evidence
    if replay:
        edir = base = os.path.join(a.evidence, "supplementary", stamp.replace(":", ""))
        n = 1
        while os.path.exists(edir):
            n += 1
            edir = f"{base}-{n}"
    log = fa.Log(os.path.join(edir, "capture.jsonl"))
    common = {"snapshot_id": a.snapshot_id, "source_id": "SRC:EPA-17", "part": PART}
    log.write(event="capture_start", **common, intake="file://" + intake, budget=bud, tools=tools, replay=replay)
    meta, page = fa.fetch(a.page, timeout=a.timeout, attempts=a.attempts)
    log.write(event="index" if page is not None else "index_unfetched", **common, url=a.page, **meta,
              blake3=fa.b3_bytes(page) if page is not None else "", byte_len=len(page) if page is not None else 0)
    if page is None:
        mirror = try_mirror(a.mirror_api, a.page, a.mirror_timestamp)
        log.write(event="SOURCE_GONE", **common, url=a.page, mirror=mirror)
        if replay:
            print(json.dumps({"replay": True, "source_gone": True}, sort_keys=True))
            return 5
        row = {"snapshot_id": a.snapshot_id, "source_ids": ["EPA-17"], "url": a.page, "retrieved_utc": stamp,
               "status": "SourceGone", "missing": [a.page], "last_seen": prior.get("retrieved_utc", "") if prior else "",
               "mirror": json.dumps({PART: mirror}, sort_keys=True), "index_snapshot": "", "index_count": 0,
               "file_count": 0, "byte_total": 0, "manifest": fa.manifest_digest([]), "terms_url": a.terms_url,
               "terms_snapshot": "", "rights_link": RIGHTS, "intake": "file://" + intake, "stores": [], "budget": bud,
               "tools": tools, "index_kind": "explicit", "files": [],
               "parts": [{"part": PART, "status": "SourceGone", "missing": [a.page], "manifest": fa.manifest_digest([]),
                          "index_count": 0, "file_count": 0, "byte_total": 0}]}
        fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
        fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                             f"{row['manifest']}  {a.snapshot_id}  files=0  bytes=0  status=SourceGone\n")
        print(json.dumps({"status": "SourceGone", "mirror": mirror}, sort_keys=True))
        return 5
    page_hex = fa.store(intake, page)
    lm = re.search(r"Last updated on ([^<]+)<", page.decode("utf-8", "replace"))
    terms_meta, terms = fa.fetch(a.terms_url, timeout=a.timeout, attempts=a.attempts)
    terms_hex = fa.store(intake, terms) if terms is not None else ""
    log.write(event="terms" if terms is not None else "object_unfetched", **common, url=a.terms_url, **terms_meta,
              blake3=terms_hex)
    scoped, links = scoped_from_page(page, a.page)
    # the page capture is itself a required scoped object (it is also the row's index page)
    objects = [{"url": a.page, "class": "supporting_data_page", "required": True, "kind": "page", "blake3": page_hex,
                "byte_len": len(page)}]
    missing, gaps = [], []
    for s in scoped:
        s["kind"] = "zip" if s["url"] else "documented_missing_receipt"
    log.write(event="scoped_list", **common, page_blake3=page_hex, scoped=[{k: s[k] for k in ("class", "url", "listed")}
                                                                             for s in scoped])
    doc_links = [u for u in links if re.search(r"nei-documentation|technical-support", u, re.I)]
    for u in doc_links:  # the page's own documentation links: observed and logged, not counted (the TSD is on gaftp)
        m, d = fa.fetch(u, timeout=120, attempts=1)
        log.write(event="documentation_link", **common, url=u, http_status=m.get("http_status"), error=m.get("error"),
                  resolved=d is not None, counted=False,
                  mirror=try_mirror(a.mirror_api, u, a.mirror_timestamp) if d is None else None)

    def take(url, cls, required, kind, check_zip=False):
        last = None
        for attempt in range(1, a.zip_attempts + 1 if check_zip else 2):
            m, data = fa.fetch(url, timeout=a.timeout, attempts=a.attempts)
            if data is None:
                last = {"reason": m.get("error") or "unfetched", **m}
                break
            extra = zip_check(data) if check_zip else {}
            if check_zip and not extra["zip_ok"]:
                last = {"reason": "zip_integrity_failed", **m}
                log.write(event="zip_integrity_failed", **common, url=url, attempt=attempt, byte_len=len(data),
                          blake3=fa.b3_bytes(data), first_bad_member=extra["first_bad_member"], recorded=False)
                continue
            h = fa.store(intake, data)
            sanity = {}
            if cls in CATALOGUE_BYTES:
                sanity = {"catalogue_bytes": CATALOGUE_BYTES[cls], "ratio_to_catalogue": round(len(data) / CATALOGUE_BYTES[cls], 4)}
            log.write(event="fetched", **common, url=url, **{"class": cls}, required=required, kind=kind, **m,
                      byte_len=len(data), blake3=h, intake_locator=f"blake3/{h[:2]}/{h}",
                      **({"zip_ok": True, "members": extra["members"]} if check_zip else {}), **sanity)
            o = {"url": url, "class": cls, "required": required, "kind": kind, "blake3": h, "byte_len": len(data)}
            if check_zip:
                o["members"] = len(extra["members"])
            objects.append(o)
            return data
        missing.append({"url": url, "class": cls, "required": required, "kind": kind, "reason": last["reason"]})
        log.write(event="object_unfetched", **common, url=url, **{"class": cls}, required=required, kind=kind,
                  **{k: v for k, v in last.items() if k != "reason"}, reason=last["reason"])
        if last["reason"] != "zip_integrity_failed":  # a dead URL, not bytes that failed their check
            log.write(event="SOURCE_GONE", **common, url=url, **{"class": cls}, error=last.get("error"),
                      http_status=last.get("http_status"), substituted=False,
                      mirror=try_mirror(a.mirror_api, url, a.mirror_timestamp))
        return None

    for s in scoped:
        if s["url"]:
            take(s["url"], s["class"], True, "zip", check_zip=True)
        elif s["required"]:
            gaps.append(f"required:{s['class']}")
            log.write(event="required_object_absent", **common, **{"class": s["class"]}, listed=s["listed"],
                      note=s.get("note", ""))
    # the TSD on gaftp: an HTML book, captured whole within its directory, bounded by --tsd-max-objects
    tsd = {"url": a.tsd_url, "status": "not_checked", "external": []}
    if a.tsd_url:
        queue, seen, external = [a.tsd_url], {a.tsd_url}, set()
        first = True
        while queue:
            u = queue.pop(0)
            if len([o for o in objects if o["class"] == "tsd"]) >= a.tsd_max_objects:
                gaps.append(f"bound:tsd {a.tsd_max_objects} objects reached")  # a named gap, never a silent cut
                tsd["status"] = "bound_reached"
                log.write(event="tsd_bound_reached", **common, bound=a.tsd_max_objects, unvisited=len(queue) + 1)
                break
            if first:
                m, d = fa.fetch(u, timeout=a.timeout, attempts=a.attempts)
                first = False
                if d is None:
                    note = next((s.get("note", "") for s in scoped if s["class"] == "tsd"), "")
                    tsd["status"] = "documented_missing" if note else "not_found"
                    log.write(event="tsd_not_found", **common, url=u, http_status=m.get("http_status"), note=note,
                              counted=False)
                    break
                h = fa.store(intake, d)
                objects.append({"url": u, "class": "tsd", "required": False, "kind": "tsd_object", "blake3": h,
                                "byte_len": len(d)})
                log.write(event="fetched", **common, url=u, **{"class": "tsd"}, required=False, kind="tsd_object", **m,
                          byte_len=len(d), blake3=h, intake_locator=f"blake3/{h[:2]}/{h}")
                data = d
            else:
                data = take(u, "tsd", False, "tsd_object")
            if data is None:
                continue
            if u.endswith((".html", ".htm", ".css", "/")):
                inside, outside = tsd_refs(data, u, a.tsd_url)
                external.update(outside)
                for v in inside:
                    if v not in seen:
                        seen.add(v)
                        queue.append(v)
        if tsd["status"] == "not_checked":
            tsd["status"] = "partial" if any(m["class"] == "tsd" for m in missing) else "captured"
        tsd["external"] = sorted(external)
        tsd["objects"] = len([o for o in objects if o["class"] == "tsd"])
        log.write(event="tsd_summary", **common, **tsd, external_count=len(external))
    # the scoped list as written: required and conditional objects with their status
    final = []
    for o in objects:
        final.append({"class": o["class"], "required": o["required"], "kind": o["kind"], "url": o["url"],
                      "listed": "linked" if o["class"] != "tsd" else "gaftp", "status": "captured",
                      "byte_len": o["byte_len"], "blake3": o["blake3"]})
    for m in missing:
        final.append({"class": m["class"], "required": m["required"], "kind": m["kind"], "url": m["url"],
                      "listed": "linked" if m["class"] != "tsd" else "gaftp", "status": "missing", "reason": m["reason"]})
    for s in scoped:
        if not s["url"]:
            final.append({"class": s["class"], "required": s["required"], "kind": "documented_missing_receipt", "url": "",
                          "listed": s["listed"], "note": s.get("note", ""),
                          "status": "documented_missing" if s["listed"] == "documented_missing" else "missing"})
    if a.tsd_url and tsd["status"] in ("not_found",) and not any(s["class"] == "tsd" for s in scoped):
        final.append({"class": "tsd", "required": False, "kind": "tsd_object", "url": a.tsd_url, "listed": "gaftp",
                      "status": "not_found_unlisted", "note": "[U] TSD not posted at capture; not a capture failure"})
    stext = scoped_lines(final)
    shex = fa.store(intake, stext.encode())
    index_objs = sorted([{"url": o["url"], "class": o["class"], "required": o["required"], "kind": o["kind"]}
                         for o in objects] + [{"url": m["url"], "class": m["class"], "required": m["required"],
                                               "kind": m["kind"], "unfetched": True} for m in missing],
                        key=lambda o: o["url"])
    index = {"snapshot_id": a.snapshot_id, "page": "blake3:" + page_hex, "objects": index_objs,
             "scoped_list": "blake3:" + shex, "tsd": tsd, "documentation_links": doc_links}
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": PART}
             for o in objects]
    terms_ref = ("blake3:" + terms_hex) if terms_hex else ""
    all_missing = sorted([m["url"] for m in missing] + gaps + ([a.terms_url] if not terms_hex else []))
    status = "Captured" if not all_missing else "Partial"
    md = fa.manifest_digest(files)
    summary = {"status": status, "manifest": md, "files": len(files), "bytes": sum(f["byte_len"] for f in files),
               "missing": all_missing, "scoped_list": "blake3:" + shex, "tsd_status": tsd["status"],
               "tsd_objects": tsd.get("objects", 0)}
    if replay:
        fa.write_text_atomic(os.path.join(edir, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(edir, "manifest.blake3"), f"{md}  {a.snapshot_id}\n")
        fa.write_text_atomic(os.path.join(edir, "scoped_list.jsonl"), stext)
        same = md == prior.get("manifest")
        log.write(event="capture_end", **common, replay=True, identical=same, same_scoped_list=shex == prior.get("scoped_list", "")[7:], **summary)
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    part = {"part": PART, "manifest": md, "terms_snapshot": terms_ref, "status": status, "missing": all_missing,
            "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"]}
    row = {"snapshot_id": a.snapshot_id, "source_ids": ["EPA-17"], "url": a.page, "retrieved_utc": stamp,
           "status": status, "missing": all_missing, "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"], "manifest": md,
           "terms_url": a.terms_url, "terms_snapshot": terms_ref, "rights_link": RIGHTS, "intake": "file://" + intake,
           "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit", "named_gaps": gaps,
           "scoped_list": "blake3:" + shex, "index_page": "blake3:" + page_hex,
           "page_last_updated": lm.group(1).strip() if lm else "", "tsd_status": tsd["status"], "files": files,
           "parts": [part]}
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
    fa.write_text_atomic(os.path.join(a.evidence, "scoped_list.jsonl"), stext)
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={summary['bytes']}  status={status}\n")
    got = fa.b3_files([fa.blob_path(intake, f["blake3"]) for f in files])
    bad = [f["path"] for f in files if got.get(fa.blob_path(intake, f["blake3"])) != f["blake3"]]
    log.write(event="capture_end", **common, rehash_mismatches=len(bad), **summary)
    print(json.dumps(summary, indent=1, sort_keys=True))
    if bad:
        return 8
    return 0 if status == "Captured" else 5


def load_blob(intake, ref):
    hexd = (ref or "")[7:]
    p = fa.blob_path(intake, hexd)
    if not hexd or not os.path.isfile(p):
        return None, f"506: {ref or 'locator'} missing from the intake"
    if fa.b3_files([p]).get(p) != hexd:
        return None, f"505 digest_mismatch: {ref}"
    with open(p, "rb") as fh:
        return fh.read(), None


def cmd_check(a):
    intake = fa.valid_intake(a.intake, create=False)
    ns = argparse.Namespace(snapshot_id=a.snapshot_id, intake=a.intake, registry=a.registry, output=None, today=None,
                            escalate_on=None, committed=os.path.join(a.evidence, "manifest.blake3"))
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(io.StringIO()):
        try:
            fa.cmd_check(ns)
        except fa.Refusal:
            pass
    text = buf.getvalue()
    base = json.loads(text) if text.strip().startswith("{") else {"problems": [text.strip()], "exit": 5}
    problems = [(base.get("exit", 0) or 0, t) for t in base.get("problems", [])]

    def err(e, what):
        problems.append((8 if e.startswith("505") else 5, f"{what}: {e}"))

    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    zips = {}
    if r is not None and r.get("status") != "SourceGone":
        page, e = load_blob(intake, r.get("index_page"))
        if e:
            err(e, "supporting-data page")
        sraw, e2 = load_blob(intake, r.get("scoped_list"))
        if e2:
            err(e2, "scoped list")
        if page is not None and sraw is not None:
            recorded = [json.loads(x) for x in sraw.decode().splitlines() if x.strip()]
            derived, _ = scoped_from_page(page, r["url"])
            req = {c for c, _, _ in REQUIRED}
            page_view = sorted((s["class"], s["url"], s["listed"]) for s in derived)
            rec_view = sorted((s["class"], s["url"], s["listed"]) for s in recorded
                              if s["class"] in req or (s["class"] == "tsd" and s["listed"] == "documented_missing"))
            if page_view != rec_view:
                problems.append((5, f"scoped list {rec_view} != the archived page's {page_view}"))
            by_path = {f["path"]: f for f in r.get("files", [])}
            for s in recorded:
                if s["status"] == "captured":
                    f = by_path.get(fa.path_of(s["url"]))
                    if f is None or f["blake3"] != s["blake3"]:
                        problems.append((5, f"scoped object {s['url']} captured but not in the row with its digest"))
            for cls, _, _ in REQUIRED:
                if not any(s["class"] == cls and s["status"] == "captured" for s in recorded) and r.get("status") == "Captured":
                    problems.append((5, f"row says Captured without the required {cls}"))
            if r.get("status") == "Captured" and any(s["required"] and s["status"] != "captured" for s in recorded):
                problems.append((5, "row says Captured with a required object documented missing or absent"))
            for s in recorded:
                if s["kind"] == "zip" and s["status"] == "captured":
                    f = by_path.get(fa.path_of(s["url"]))
                    if f is None:
                        continue
                    data, e3 = load_blob(intake, "blake3:" + f["blake3"])
                    if e3:
                        err(e3, s["class"])
                        continue
                    z = zip_check(data)
                    zips[s["class"]] = {"members": len(z["members"]), "zip_ok": z["zip_ok"]}
                    if not z["zip_ok"]:
                        problems.append((5, f"{s['class']}: archive integrity check failed ({z['first_bad_member']})"))
    code = max([c for c, _ in problems], default=0)
    out = {**base, "check": "archive manifest evidence check", "zips_verified": zips,
           "problems": [t for _, t in problems], "exit": code,
           "arm_00a": "pass" if code == 0 or (r and r.get("status") == "SourceGone" and r.get("mirror") and code < 8) else "fail"}
    text = json.dumps(out, sort_keys=True, indent=1) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
    print(text, end="")
    print(f"output blake3:{fa.b3_bytes(text.encode())}", file=sys.stderr)
    return code


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    for name in ("capture", "check"):
        x = sub.add_parser(name)
        x.add_argument("--snapshot-id", default="WK0-04")
        for k in ("--intake", "--registry", "--evidence"):
            x.add_argument(k, required=True)
        if name == "capture":
            x.add_argument("--page", default=PAGE_URL)
            x.add_argument("--terms-url", default=TERMS_URL)
            x.add_argument("--tsd-url", default=TSD_URL, help="the TSD's gaftp directory ('' skips it)")
            x.add_argument("--tsd-max-objects", type=int, default=2000)
            x.add_argument("--mirror-api", default="https://archive.org/wayback/available")
            x.add_argument("--mirror-timestamp", default="20261127")
            x.add_argument("--timeout", type=int, default=1800)
            x.add_argument("--attempts", type=int, default=4)
            x.add_argument("--zip-attempts", type=int, default=2, help="fetches of a zip that fails its integrity check")
            x.add_argument("--cores")
            x.add_argument("--mem-gb")
            x.add_argument("--wall-min")
        else:
            x.add_argument("--output")
    a = p.parse_args(argv)
    try:
        return {"capture": cmd_capture, "check": cmd_check}[a.cmd](a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
