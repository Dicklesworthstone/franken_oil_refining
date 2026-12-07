#!/usr/bin/env python3
"""BD-006: archive EPA's TRI Basic Data Files and Basic Plus files, RY1987 through RY2024 (SRC:EPA-15), as WK0-03.

  capture  fetch the Basic Data Files page and the Basic Plus page (the two source indexes), the EPA terms page, and
           every listed file through --last-year:
           - each year's national Basic Data File (`.../mv_tri_basic_download/<year>_US/csv`, the route the page's own
             download button builds);
           - each year's Basic Plus zip, as the Basic Plus page lists it;
           - the documentation each page links.
           Probe the next year (`2025_US`), log its status, and never count it (end of panel, §48.17). Count every
           Basic Data File's rows and record the refinery NAICS filter (PRIMARY NAICS = 324110) as a query object
           with the row count and subset digest it yields per year. The query is never applied to the archived bytes.
           Writes row WK0-03 with two parts, `EPA-15:BasicData` and `EPA-15:BasicPlus`. A Captured row is never
           rewritten: a replay goes to evidence/BD-006/supplementary/<utc>/ (exit 0 identical, 8 changed).
  check    the named evidence check "archive manifest evidence check" for WK0-03. It runs forl_archive's manifest check,
           then re-derives each part's count from the archived page lists, checks every file sits under the part
           its index names, and recounts every archived Basic Data File's rows against the served count. It also
           re-applies the NAICS query to the archived bytes (same subset digests) and re-counts TRIFDs that are not
           15-character ids. A pre-filtered or id-coerced file is detected as not the served bytes.
  reporting-trend [--from-year YEAR] [--through-year YEAR]
           report annual refinery and national TRI filing-row counts, refinery share, and year-over-year changes.
           Uses the recorded aggregate profiles and verifies them against the registry's original index and NAICS
           query digests. The default inputs are checked into the repository; no national CSV or intake mount is needed.
  query    apply the recorded NAICS query to archived Basic Data Files and print each year's subset digest (the
           archive itself is never changed).

Exit codes are forl_archive's: 0 Captured, 2 refused before work, 5 Partial / SourceGone, 8 a changed replay or a
digest mismatch.
"""
import argparse
import contextlib
import csv
import html
import io
import json
import os
import re
import sys
import urllib.parse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402
from tri_reporting import reporting_trend, snapshot_index  # noqa: E402

BASIC_PAGE = "https://www.epa.gov/toxics-release-inventory-tri-program/tri-basic-data-files-calendar-years-1987-present"
PLUS_PAGE = "https://www.epa.gov/toxics-release-inventory-tri-program/tri-basic-plus-data-files-calendar-years-1987-present"
TERMS_URL = "https://www.epa.gov/web-policies-and-procedures/epa-disclaimers"
ROUTE = "https://data.epa.gov/efservice/downloads/tri/mv_tri_basic_download/{year}_{geo}/csv"
BD, BP = "EPA-15:BasicData", "EPA-15:BasicPlus"
RIGHTS = "Appendix I SRC:EPA-15 (P1 API A/RA); D10-v2 Rights A/RA; sources.toml row pending BD-035"
TRIFD_RE = re.compile(r"^[0-9]{5}[A-Z0-9]{10}$")
DOC_RE = re.compile(r"\.(pdf|xlsx?|docx?|txt|csv|zip)$", re.I)
csv.field_size_limit(1 << 30)


def section(page, start_pat, end_pat):
    t = page.decode("utf-8", "replace")
    m = re.search(start_pat, t)
    if not m:
        return ""
    n = re.search(end_pat, t[m.end():])
    return t[m.start(): m.end() + (n.start() if n else len(t))]


def basic_years(page):
    """Years in the Basic Data page's #select_year list, and the download template its script builds."""
    sel = section(page, r'<select[^>]*id="select_year"', r"</select>")
    years = [int(y) for y in re.findall(r'<option value="(\d{4})"', sel)]
    m = re.search(r"`(https?://[^`]*mv_tri_basic_download/\$\{year\}_\$\{geography\}/csv)`", page.decode("utf-8", "replace"))
    return years, (m.group(1).replace("${year}", "{year}").replace("${geography}", "{geo}") if m else "")


def plus_files(page, base):
    """(year, absolute url) for every option of the Basic Plus page's #select_year list."""
    sel = section(page, r'<select[^>]*id="select_year"', r"</select>")
    out = []
    for v, label in re.findall(r'<option value="([^"]+)"[^>]*>\s*(\d{4})\s*<', sel):
        out.append((int(label), urllib.parse.urljoin(base, html.unescape(v))))
    return out


def doc_links(page, base):
    """Documentation files linked from the page's main content."""
    main = section(page, r"<main", r"</main>") or page.decode("utf-8", "replace")
    out = []
    for h in fa.HREF_RE.findall(main):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        if DOC_RE.search(urllib.parse.urlsplit(u).path) and "/other-files/" not in u and u not in out:
            out.append(u)
    return out


def guide_pages(page, base):
    """Same-site guide pages the main content links (the Basic Plus page keeps its file-type guides on one)."""
    main = section(page, r"<main", r"</main>") or page.decode("utf-8", "replace")
    host, out = urllib.parse.urlsplit(base).netloc, []
    for h in fa.HREF_RE.findall(main):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        s = urllib.parse.urlsplit(u)
        if s.netloc == host and re.search(r"-guides?$", s.path) and u not in out:
            out.append(u)
    return out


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


def profile(data, field_suffix="PRIMARY NAICS", value="324110"):
    """Row count, non-conforming TRIFD count and the NAICS subset (count, digest) of one Basic Data File's bytes.
    The subset is re-serialized with one fixed CSV dialect, so applying the query twice gives the same digest."""
    rd = csv.reader(io.StringIO(data.decode("utf-8-sig", "replace"), newline=""))
    header = next(rd, [])
    ti = next((i for i, c in enumerate(header) if c.strip().upper().endswith("TRIFD")), None)
    ni = next((i for i, c in enumerate(header) if c.strip().upper().endswith(field_suffix)), None)
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\n")
    w.writerow(header)
    rows = bad_ids = hits = 0
    for r in rd:
        if not r:
            continue
        rows += 1
        if ti is not None and not TRIFD_RE.match(r[ti] if ti < len(r) else ""):
            bad_ids += 1
        if ni is not None and ni < len(r) and r[ni].strip() == value:
            hits += 1
            w.writerow(r)
    return {"rows": rows, "trifd_nonconforming": bad_ids, "trifd_column": header[ti] if ti is not None else "",
            "naics_column": header[ni] if ni is not None else "", "naics_rows": hits,
            "naics_subset_blake3": fa.b3_bytes(out.getvalue().encode()), "columns": len(header)}


def zip_members(data):
    import zipfile
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            bad = z.testzip()
            return {"members": sorted(i.filename for i in z.infolist()), "zip_ok": bad is None,
                    "first_bad_member": bad or ""}
    except zipfile.BadZipFile as e:
        return {"members": [], "zip_ok": False, "first_bad_member": f"BadZipFile: {e}"}


def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    tools = fa.tool_versions()
    me = os.path.abspath(__file__)
    tools.update(capturer="scripts/archive/tri_capture.py", capturer_blake3=fa.b3_files([me])[me])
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
    common = {"snapshot_id": a.snapshot_id, "source_id": "SRC:EPA-15"}
    log.write(event="capture_start", **common, intake="file://" + intake, budget=bud, tools=tools, replay=replay)
    objects, missing, stats, seen = [], [], {}, set()

    def take(url, kind, part, year=None):
        if url in seen:  # one object, filed under the first part that lists it
            log.write(event="already_listed", **common, url=url, kind=kind, part=part)
            return None
        seen.add(url)
        meta, data = fa.fetch(url, timeout=a.timeout, attempts=a.attempts)
        if data is None:
            missing.append({"url": url, "part": part, "kind": kind, "year": year, "reason": meta.get("error") or "unfetched"})
            log.write(event="object_unfetched", **common, url=url, kind=kind, part=part, ry=year, **meta)
            return None
        h = fa.store(intake, data)
        extra = {}
        if kind == "basic_data_file":
            extra = profile(data, a.naics_field, a.naics_value)
            stats[year] = {"year": year, "url": url, "blake3": h, **extra}
        elif kind == "basic_plus_zip":
            extra = zip_members(data)
        objects.append({"url": url, "kind": kind, "part": part, "year": year, "blake3": h, "byte_len": len(data)})
        log.write(event="fetched", **common, url=url, kind=kind, part=part, ry=year, **meta, byte_len=len(data),
                  blake3=h, intake_locator=f"blake3/{h[:2]}/{h}", **extra)
        return data

    pages = {}
    for part, url in ((BD, a.basic_page), (BP, a.plus_page)):
        meta, data = fa.fetch(url, timeout=a.timeout, attempts=a.attempts)
        pages[part] = (url, meta, data)
        log.write(event="index" if data is not None else "index_unfetched", **common, part=part, url=url, **meta,
                  blake3=fa.b3_bytes(data) if data is not None else "", byte_len=len(data) if data is not None else 0)
    if all(d is None for _, _, d in pages.values()):
        mirror = {p: try_mirror(a.mirror_api, u, a.mirror_timestamp) for p, (u, _, _) in pages.items()}
        log.write(event="SOURCE_GONE", **common, urls=[u for u, _, _ in pages.values()], mirror=mirror)
        if replay:
            print(json.dumps({"replay": True, "source_gone": True}, sort_keys=True))
            return 5
        row = {"snapshot_id": a.snapshot_id, "source_ids": ["EPA-15"], "url": a.basic_page, "retrieved_utc": stamp,
               "status": "SourceGone", "missing": [a.basic_page, a.plus_page],
               "last_seen": prior.get("retrieved_utc", "") if prior else "", "mirror": json.dumps(mirror, sort_keys=True),
               "index_snapshot": "", "index_count": 0, "file_count": 0, "byte_total": 0, "manifest": fa.manifest_digest([]),
               "terms_url": a.terms_url, "terms_snapshot": "", "rights_link": RIGHTS, "intake": "file://" + intake,
               "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit", "files": [],
               "parts": [{"part": p, "status": "SourceGone", "missing": [u], "manifest": fa.manifest_digest([]),
                          "index_count": 0, "file_count": 0, "byte_total": 0} for p, (u, _, _) in pages.items()]}
        fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
        fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                             f"{row['manifest']}  {a.snapshot_id}  files=0  bytes=0  status=SourceGone\n")
        print(json.dumps({"status": "SourceGone", "mirror": mirror}, sort_keys=True))
        return 5
    page_refs, gaps = {}, []
    for part, (url, meta, data) in pages.items():
        if data is None:
            gaps.append({"url": f"index:{url}", "part": part, "kind": "index", "reason": meta.get("error") or "unfetched"})
            continue
        page_refs[part] = "blake3:" + fa.store(intake, data)
    terms_meta, terms = fa.fetch(a.terms_url, timeout=a.timeout, attempts=a.attempts)
    terms_hex = fa.store(intake, terms) if terms is not None else ""
    log.write(event="terms" if terms is not None else "object_unfetched", **common, url=a.terms_url, **terms_meta,
              blake3=terms_hex)
    # the two page lists, through --last-year
    years, template = [], ""
    if pages[BD][2] is not None:
        years, template = basic_years(pages[BD][2])
        if not template:
            template = ROUTE
            log.write(event="template_not_on_page", **common, used=ROUTE, note="the RR5 api_or_download_route")
    later = sorted(y for y in years if y > a.last_year)
    years = sorted(y for y in years if y <= a.last_year)
    plus = []
    if pages[BP][2] is not None:
        allp = plus_files(pages[BP][2], a.plus_page)
        later += sorted(y for y, _ in allp if y > a.last_year)
        plus = sorted((y, u) for y, u in allp if y <= a.last_year)
    log.write(event="page_lists", **common, basic_years=years, basic_plus=[{"ry": y, "url": u} for y, u in plus],
              template=template, beyond_scope=sorted(set(later)))
    docs = {p: doc_links(pages[p][2], pages[p][0]) for p in (BD, BP) if pages[p][2] is not None}
    for p in (BD, BP):
        if pages[p][2] is None:
            continue
        for g in guide_pages(pages[p][2], pages[p][0]):  # a guides page and the documents it lists
            gdata = take(g, "documentation_page", p)
            if gdata is not None:
                docs[p] += [u for u in doc_links(gdata, g) if u not in docs[p]]
    for p, us in docs.items():
        for u in us:
            take(u, "documentation", p)
    for y in years:
        take(template.format(year=y, geo="US"), "basic_data_file", BD, y)
    for y, u in plus:
        take(u, "basic_plus_zip", BP, y)
    probe_url = template.format(year=a.last_year + 1, geo="US") if template else ""
    if probe_url:  # end of panel: logged, never counted, never a status change
        pm, pdata = fa.fetch(probe_url, timeout=120, attempts=1)
        log.write(event="end_of_panel_probe", **common, url=probe_url, http_status=pm.get("http_status"),
                  error=pm.get("error"), resolved=pdata is not None, counted=False)
    # the NAICS query object: recorded next to the bytes, never applied to them
    query = {"query": "refinery subset of the TRI Basic Data Files", "field_suffix": a.naics_field,
             "field": next((s["naics_column"] for s in stats.values() if s["naics_column"]), ""),
             "value": a.naics_value, "applies_to": BD, "applied_to_archive": False,
             "note": "the archived files stay national and unfiltered; consumers apply this query (BD-006)",
             "yields": [{"ry": y, "rows": stats[y]["naics_rows"], "subset_blake3": stats[y]["naics_subset_blake3"]}
                        for y in sorted(stats)]}
    qtext = json.dumps(query, indent=1, sort_keys=True) + "\n"
    qhex = fa.store(intake, qtext.encode())
    index = snapshot_index(a.snapshot_id, page_refs, years, plus, template, objects, missing, stats)
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": o["part"]}
             for o in objects]
    terms_ref = ("blake3:" + terms_hex) if terms_hex else ""
    parts = []
    for p in (BD, BP):
        pf = [f for f in files if f["part"] == p]
        pm = sorted(m["url"] for m in missing if m["part"] == p) + sorted(g["url"] for g in gaps if g["part"] == p)
        listed = len(years) if p == BD else len(plus)
        got = sum(1 for o in objects if o["part"] == p and o["kind"] in ("basic_data_file", "basic_plus_zip"))
        parts.append({"part": p, "manifest": fa.manifest_digest(pf), "terms_snapshot": terms_ref,
                      "status": "Captured" if pf and not pm and terms_ref and got == listed else "Partial",
                      "missing": pm, "index_count": sum(1 for o in index["objects"] if o["part"] == p),
                      "listed_files": listed, "file_count": len(pf), "byte_total": sum(f["byte_len"] for f in pf),
                      "index_page": page_refs.get(p, "")})
        log.write(event="part_count", **common, part=p, listed=listed, captured=got, missing=pm)
    status = "Captured" if all(p["status"] == "Captured" for p in parts) else "Partial"
    md = fa.manifest_digest(files)
    all_missing = sorted([m["url"] for m in missing] + [g["url"] for g in gaps]
                         + ([a.terms_url] if not terms_hex else []))
    summary = {"status": status, "manifest": md, "files": len(files), "bytes": sum(f["byte_len"] for f in files),
               "basic_years": len(years), "basic_plus": len(plus), "missing": len(all_missing),
               "naics_query": "blake3:" + qhex, "beyond_scope_years": sorted(set(later))}
    if replay:
        fa.write_text_atomic(os.path.join(edir, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(edir, "manifest.blake3"), f"{md}  {a.snapshot_id}\n")
        same = md == prior.get("manifest")
        log.write(event="capture_end", **common, replay=True, identical=same, **summary)
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    row = {"snapshot_id": a.snapshot_id, "source_ids": ["EPA-15"], "url": a.basic_page, "retrieved_utc": stamp,
           "status": status, "missing": all_missing, "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index["objects"]), "file_count": len(files), "byte_total": summary["bytes"], "manifest": md,
           "terms_url": a.terms_url, "terms_snapshot": terms_ref, "rights_link": RIGHTS, "intake": "file://" + intake,
           "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit",
           "named_gaps": [g["url"] for g in gaps], "naics_query": "blake3:" + qhex,
           "last_year": a.last_year, "files": files, "parts": parts}
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
    fa.write_text_atomic(os.path.join(a.evidence, "naics_query.json"), qtext)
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
    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    recounted = {}
    if r is not None and r.get("status") != "SourceGone":
        raw, err = load_blob(intake, r.get("index_snapshot"))
        index = json.loads(raw) if raw else None
        if err:
            problems.append((8 if err.startswith("505") else 5, "index: " + err))
        qraw, qerr = load_blob(intake, r.get("naics_query"))
        query = json.loads(qraw) if qraw else None
        if qerr:
            problems.append((8 if qerr.startswith("505") else 5, "NAICS query object: " + qerr))
        elif query.get("applied_to_archive") is not False or not query.get("value"):
            problems.append((5, "the NAICS query object must be a separate, unapplied query"))
        if index:
            where = {fa.path_of(o["url"]): o["part"] for o in index["objects"]}
            for f in r.get("files", []):
                if where.get(f["path"]) not in (None, f["part"]):
                    problems.append((5, f"902 wrong part: {f['path']} is {where[f['path']]} in the index, filed under {f['part']}"))
            for p in r.get("parts", []):
                listed = len(index["basic_years"]) if p["part"] == BD else len(index["basic_plus"])
                if listed != p.get("listed_files"):
                    problems.append((5, f"part {p['part']}: page list {listed} != recorded {p.get('listed_files')}"))
                pf = [f for f in r["files"] if f["part"] == p["part"]]
                if fa.manifest_digest(pf) != p.get("manifest"):
                    problems.append((8, f"505 digest_mismatch: part {p['part']} sub-manifest"))
                kind = "basic_data_file" if p["part"] == BD else "basic_plus_zip"
                n = sum(1 for o in index["objects"] if o["part"] == p["part"] and o["kind"] == kind and not o.get("unfetched"))
                if p.get("status") == "Captured" and (n != listed or p.get("missing")):
                    problems.append((5, f"part {p['part']} says Captured with {n} of {listed} listed files"))
                for pg in ([p["index_page"]] if p.get("index_page") else []):
                    _, perr = load_blob(intake, pg)
                    if perr:
                        problems.append((8 if perr.startswith("505") else 5, f"part {p['part']} page: " + perr))
            by_path = {f["path"]: f for f in r.get("files", [])}
            yields = {y["ry"]: y for y in (query or {}).get("yields", [])}
            for s in index.get("served", []):
                f = by_path.get(fa.path_of(s["url"]))
                if f is None:
                    problems.append((5, f"RY{s['year']}: served Basic Data File not in the row"))
                    continue
                data, err = load_blob(intake, "blake3:" + f["blake3"])
                if err:
                    problems.append((8 if err.startswith("505") else 5, f"RY{s['year']}: " + err))
                    continue
                prof = profile(data, (query or {}).get("field_suffix", "PRIMARY NAICS"), (query or {}).get("value", "324110"))
                recounted[s["year"]] = prof["rows"]
                if f["blake3"] != s["blake3"]:
                    problems.append((8, f"505 RY{s['year']}: the listed file is not the served bytes"))
                if prof["rows"] != s["rows"]:
                    problems.append((5, f"RY{s['year']}: {prof['rows']} archived rows != {s['rows']} served (pre-filtered?)"))
                if prof["trifd_nonconforming"] != s["trifd_nonconforming"]:
                    problems.append((5, f"RY{s['year']}: {prof['trifd_nonconforming']} non-15-character TRIFDs != "
                                        f"{s['trifd_nonconforming']} served (coerced ids?)"))
                y = yields.get(s["year"])
                if y is None or y["subset_blake3"] != prof["naics_subset_blake3"] or y["rows"] != prof["naics_rows"]:
                    problems.append((5, f"RY{s['year']}: the NAICS query does not reproduce its recorded subset"))
    code = max([c for c, _ in problems], default=0)
    out = {**base, "check": "archive manifest evidence check", "rows_recounted": recounted,
           "problems": [t for _, t in problems], "exit": code,
           "arm_00a": "pass" if code == 0 or (r and r.get("status") == "SourceGone" and r.get("mirror") and code < 8) else "fail"}
    text = json.dumps(out, sort_keys=True, indent=1) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
    print(text, end="")
    print(f"output blake3:{fa.b3_bytes(text.encode())}", file=sys.stderr)
    return code


def cmd_query(a):
    intake = fa.valid_intake(a.intake, create=False)
    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    if r is None:
        fa.refuse(506, "snapshot_row_missing", 5)
    qraw, err = load_blob(intake, r.get("naics_query"))
    if err:
        fa.refuse(506, "naics_query_missing", 5, detail=err)
    q = json.loads(qraw)
    out = []
    for f in r["files"]:
        if f["part"] != BD or "mv_tri_basic_download" not in f["path"]:
            continue
        data, err = load_blob(intake, "blake3:" + f["blake3"])
        if err:
            out.append({"path": f["path"], "error": err})
            continue
        prof = profile(data, q["field_suffix"], q["value"])
        out.append({"path": f["path"], "rows": prof["naics_rows"], "subset_blake3": prof["naics_subset_blake3"]})
    print(json.dumps({"query": {k: q[k] for k in ("field", "value")}, "subsets": out}, indent=1, sort_keys=True))
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    trend = sub.add_parser("reporting-trend", help="compare annual TRI reporting coverage for petroleum refineries")
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    trend.add_argument("--snapshot-id", default="WK0-03")
    trend.add_argument("--registry", default=os.path.join(root, "registries", "archive_snapshots.toml"))
    trend.add_argument("--evidence", default=os.path.join(root, "evidence", "BD-006"))
    trend.add_argument("--from-year", type=int)
    trend.add_argument("--through-year", type=int)
    for name in ("capture", "check", "query"):
        x = sub.add_parser(name)
        x.add_argument("--snapshot-id", default="WK0-03")
        for k in ("--intake", "--registry"):
            x.add_argument(k, required=True)
        if name != "query":
            x.add_argument("--evidence", required=True)
        if name == "capture":
            x.add_argument("--basic-page", default=BASIC_PAGE)
            x.add_argument("--plus-page", default=PLUS_PAGE)
            x.add_argument("--terms-url", default=TERMS_URL)
            x.add_argument("--last-year", type=int, default=2024)
            x.add_argument("--naics-field", default="PRIMARY NAICS", help="header suffix of the NAICS column")
            x.add_argument("--naics-value", default="324110")
            x.add_argument("--mirror-api", default="https://archive.org/wayback/available")
            x.add_argument("--mirror-timestamp", default="20261127")
            x.add_argument("--timeout", type=int, default=900)
            x.add_argument("--attempts", type=int, default=5)
            x.add_argument("--cores")
            x.add_argument("--mem-gb")
            x.add_argument("--wall-min")
        if name == "check":
            x.add_argument("--output")
    a = p.parse_args(argv)
    try:
        if a.cmd == "reporting-trend":
            print(json.dumps(reporting_trend(a), sort_keys=True, indent=1))
            return 0
        return {"capture": cmd_capture, "check": cmd_check, "query": cmd_query}[a.cmd](a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
