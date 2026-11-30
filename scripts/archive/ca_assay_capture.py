#!/usr/bin/env python3
"""BD-012: archive four terminated or frozen sources as snapshot WK0-09, one part per source.

  ASY-12  DOE SPR crude oil assays: the assay page, its 16 Excel files, the Crude Oil Assay Manual and the other PDFs
          it links; the older-year route the catalogue names is probed and logged. Terms unverified (`tu`), so the
          bytes go to the quarantine store only.
  CA-26   ECCC Crude Oil and Petroleum Product Database (= ASY-14): the CKAN package record and every resource it
          lists (CSV, XLSX, per-oil PDF zip, methods and references PDFs, EN and FR).
  ASY-15  Crude Oil Analysis database (NETL / USBM via OpenEI submission 178): the submission page (its CC BY 4.0
          licence is the terms snapshot) and both zip routes. Equal digests collapse to one content-addressed file
          with both source URLs; differing digests keep both, with OpenEI's recorded as the original (§49.9).
  CA-03   Statistics Canada legacy tables 25-10-0044, -0041, -0042, -0043, -0014 and -0076: for each, the WDS
          full-table CSV route answer, the zip it names, and the WDS cube metadata with its status flags exactly as
          returned ("CURRENT" on discontinued series is recorded, not corrected).
  Each part has its own sub-manifest, terms snapshot and status; the row manifest is the BLAKE3 over the sorted union,
  and the row `terms_snapshot` is the BLAKE3 over the four parts' terms digests. WK0-09 is `Captured` only when all four
  parts are. A row whose four parts are all `SourceGone` is written `Partial{missing}` naming all four (X2 #13).
  The FE-23 assay licence rows (ASY-12, ASY-15, and CA-26/ASY-14 and CA-03 for completeness) are written to
  evidence/BD-012/licence_rows.json with their terms digests. A Captured row is never rewritten (replays go to
  evidence/BD-012/supplementary/<utc>/).

  check   the named evidence check "WK0-09 per-source manifest and licence-row evidence check": forl_archive's manifest
          check, then exactly the four source parts, every part sub-manifest and terms digest, the row terms digest,
          no row-level SourceGone, the SPR Excel count (16, never padded), the six CA-03 tables, the COA route record,
          and the licence rows (ASY-12 TierA with TermsUnverified; ASY-15 TierBAttribution with its CC BY notice;
          neither in an FE-23 class it does not have).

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
import time
import urllib.parse
import urllib.request
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

PARTS = ("ASY-12", "CA-26", "ASY-15", "CA-03")  # capture order (Appendix I guidance)
SPR_PAGE = "https://www.spr.doe.gov/reports/Crude_Oil_Assays.html"
SPR_TERMS = "https://www.spr.doe.gov/disclaimer.html"
SPR_OLDER = "https://www.spr.doe.gov/reports/Assays/{year}/"
SPR_EXCEL = 16
CKAN = "https://open.canada.ca/data/api/action/package_show?id=53c38f91-35c8-49a6-a437-b311703db8c5"
ECCC_CSV = "ECCC_Petroleum_Products_Database-2021-01-22.EN.csv"
# Since 2026 the package's data-donnees URLs redirect to a catalogue app that answers every file URL with its HTML shell
# (200, text/html, 2,200 bytes); the app itself reads files through this API, which serves the publisher's bytes.
ECCC_API = "https://data-donnees.az.ec.gc.ca/api"
OGL = "https://open.canada.ca/en/open-government-licence-canada"
COA_PAGE = "https://data.openei.org/submissions/178"
COA_ROUTES = ("https://data.openei.org/files/178/coa.zip", "https://www.netl.doe.gov/sites/default/files/netl-file/coa.zip")
STATCAN_PAGE = "https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=2510004401"
STATCAN_TERMS = "https://www.statcan.gc.ca/en/reference/licence"
WDS = "https://www150.statcan.gc.ca/t1/wds/rest"
PIDS = (25100044, 25100041, 25100042, 25100043, 25100014, 25100076)
RIGHTS = {
    "ASY-12": "Appendix I SRC:ASY-12 (PAGE A/RA {tu}); D10-v2 Rights A/RA; §48.13 TIER-A from memory; sources.toml row pending BD-035/BD-375",
    "CA-26": "Appendix I SRC:CA-26 = SRC:ASY-14 (API A/RA {at}); D10-v2 Rights A/RA; OGL-Canada; sources.toml row pending BD-035",
    "ASY-15": "Appendix I SRC:ASY-15 (PAGE B-at/RA {at}); D10-v2 Rights B-at/RA; CC BY 4.0; sources.toml row pending BD-035",
    "CA-03": "Appendix I SRC:CA-03 (API A/RA {at}); D10-v2 Rights A/RA; Statistics Canada Open Licence; sources.toml row pending BD-035",
}
# FE-23 assay licence rows at capture; provisional until the ids are in registries/sources.toml
LICENCE = {
    "ASY-12": {"licence_tier": "TierA", "redistribution_right": "Unverified", "obligations": ["TermsUnverified"],
               "basis_evidence": "RR5: US federal work - public domain (17 USC 105, from memory); no restrictions or "
                                 "disclaimer on the assay page. Stays tu until BD-375 records a statutory basis or a grant",
               "store": "quarantine"},
    "ASY-15": {"licence_tier": "TierBAttribution", "redistribution_right": "RedistributableWithAttribution",
               "obligations": ["Attribution(CC BY 4.0 notice)"], "basis_evidence": "OpenEI submission 178 page: "
               "Creative Commons Attribution 4.0; packs bundling COA rows wait for OPEN-OWN-04", "store": "intake"},
    "CA-26": {"licence_tier": "TierA", "redistribution_right": "RedistributableWithAttribution",
              "obligations": ["Attribution"], "basis_evidence": "CKAN package licence ca-ogl-lgo (Open Government "
              "Licence - Canada); also catalogued as SRC:ASY-14", "store": "intake"},
    "CA-03": {"licence_tier": "TierA", "redistribution_right": "RedistributableWithAttribution",
              "obligations": ["Attribution"], "basis_evidence": "Statistics Canada Open Licence", "store": "intake"},
}
WRONG_CLASSES = ("TierCInternalCalibrationOnly", "ReferenceOnlyNoDerivedFit")


def post_json(url, body, timeout, attempts, backoff=4):
    info = {}
    for i in range(1, attempts + 1):
        try:
            req = urllib.request.Request(url, data=json.dumps(body).encode(), method="POST",
                                         headers={"User-Agent": fa.UA, "Content-Type": "application/json"})
            with urllib.request.urlopen(req, timeout=timeout) as r:
                data = r.read()
                info = {"http_status": r.status, "final_url": r.geturl(), "content_type": r.headers.get("Content-Type"),
                        "attempts": i, "method": "POST", "body": body}
                if r.status == 200:
                    return info, data
        except urllib.error.HTTPError as e:
            info = {"http_status": e.code, "error": f"HTTP {e.code}", "attempts": i, "method": "POST", "body": body}
        except Exception as e:
            info = {"http_status": None, "error": f"{type(e).__name__}: {e}", "attempts": i, "method": "POST", "body": body}
        if i < attempts:
            time.sleep(backoff * i * i)
    return info, None


served_type = fa.served_type  # the shared signature check (forl_archive), also run by the base check


def size_agrees(n, label):
    """The publisher's listing rounds sizes ('186 B', '448 KiB', '5 MiB'); floor or round must give the label."""
    try:
        v, unit = label.split()
        scale = {"B": 1, "KiB": 1024, "MiB": 1024 ** 2, "GiB": 1024 ** 3}[unit]
        return int(v) in (n // scale, round(n / scale))
    except (ValueError, KeyError):
        return None


def zip_ok(data):
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            return z.testzip() is None, len(z.infolist())
    except (zipfile.BadZipFile, EOFError, OSError, ValueError):
        return False, 0


def links(page, base, pat):
    out = []
    for h in fa.HREF_RE.findall(page.decode("utf-8", "replace")):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        if re.search(pat, urllib.parse.urlsplit(u).path, re.I) and u not in out:
            out.append(u)
    return sorted(out)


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


class Run:
    def __init__(self, a, intake, quarantine, log):
        self.a, self.intake, self.quarantine, self.log = a, intake, quarantine, log
        self.objects, self.missing, self.gaps, self.info = [], [], {p: [] for p in PARTS}, {p: {} for p in PARTS}
        self.terms = {}

    def store_of(self, part):
        return self.quarantine if LICENCE[part]["store"] == "quarantine" else self.intake

    def common(self, part):
        return {"snapshot_id": self.a.snapshot_id, "source_id": "SRC:" + part, "part": part}

    def take(self, part, url, kind, data_meta=None, record_url=None, required=True, alt=None, **kw):
        """Fetch (or accept already-fetched bytes), verify the bytes are what the name says, store in the part's store,
        log. Bytes of the wrong type (an HTML app shell served for a CSV, a zip that fails its central directory) are
        logged with their digest and never recorded; `alt` is the publisher's own route for the same file, tried
        then. A required object that still fails is named missing under its part, with the mirror tried."""
        if data_meta is None:
            time.sleep(self.a.delay)
            meta, data = fa.fetch(url, timeout=self.a.timeout, attempts=self.a.attempts)
        else:
            meta, data = data_meta
        rec = record_url or url
        extra = {}
        if data is not None:
            why = served_type(rec, data[:1024])
            if not why and kind.endswith("zip"):
                ok, n = zip_ok(data)
                extra = {"zip_ok": ok, "zip_members": n}
                why = "" if ok else "zip_integrity_failed"
            if not why and kw.get("listed_size"):
                extra["listed_size_agrees"] = size_agrees(len(data), kw["listed_size"])
            if why:
                self.log.write(event="served_type_mismatch", **self.common(part), url=url, record_url=rec, kind=kind,
                               reason=why, content_type=meta.get("content_type"), final_url=meta.get("final_url"),
                               byte_len=len(data), blake3=fa.b3_bytes(data), recorded=False)
                meta, data = dict(meta, error=why), None
        if data is None and alt:
            self.log.write(event="resolve_via_publisher_api", **self.common(part), url=rec, alt=alt,
                           first_error=meta.get("error"))
            return self.take(part, alt, kind, record_url=rec, required=required, resolved_via="publisher_api",
                             listed_url=rec, **kw)
        if data is None:
            mirror = try_mirror(self.a.mirror_api, rec, self.a.mirror_timestamp) if required else None
            if required:
                self.missing.append({"url": rec, "part": part, "kind": kind, "reason": meta.get("error") or "unfetched"})
            self.log.write(event="object_unfetched" if required else "probe_unresolved", **self.common(part), url=rec,
                           kind=kind, **meta, **kw, **({"mirror": mirror} if mirror else {}))
            return None
        h = fa.store(self.store_of(part), data)
        o = {"url": rec, "part": part, "kind": kind, "blake3": h, "byte_len": len(data), **extra, **kw}
        self.objects.append(o)
        self.log.write(event="fetched", **self.common(part), url=rec, kind=kind, **meta, byte_len=len(data), blake3=h,
                       served_url=meta.get("final_url") or url,
                       store="quarantine" if self.store_of(part) == self.quarantine else "intake",
                       intake_locator=f"blake3/{h[:2]}/{h}", **extra, **kw)
        return data

    def take_terms(self, part, url):
        meta, data = fa.fetch(url, timeout=self.a.timeout, attempts=self.a.attempts)
        if data is None:
            self.log.write(event="object_unfetched", **self.common(part), url=url, kind="terms", **meta)
            self.gaps[part].append(f"terms:{part} {url}")
            return None
        h = fa.store(self.store_of(part), data)
        self.terms[part] = {"url": url, "terms_snapshot": "blake3:" + h, "final_url": meta.get("final_url")}
        self.log.write(event="terms", **self.common(part), url=url, **meta, blake3=h, byte_len=len(data))
        return data

    def asy12(self):
        a = self.a
        self.take_terms("ASY-12", a.spr_terms)
        page = self.take("ASY-12", a.spr_page, "assay_page")
        if page is None:
            return
        excel = links(page, a.spr_page, r"\.xlsx?$")
        pdfs = links(page, a.spr_page, r"\.pdf$")
        self.info["ASY-12"].update(excel_listed=len(excel), excel_expected=SPR_EXCEL, pdfs_listed=len(pdfs))
        if len(excel) != SPR_EXCEL:  # never padded: the count is what the page lists
            self.gaps["ASY-12"].append(f"count:ASY-12 the page lists {len(excel)} Excel files, not {SPR_EXCEL}")
        if not any(u.rsplit("/", 1)[-1].lower() == "crudeoilassaymanual.pdf" for u in pdfs):
            self.gaps["ASY-12"].append("required:ASY-12 Crude Oil Assay Manual not linked")
        for u in excel:
            self.take("ASY-12", u, "assay_excel")
        for u in pdfs:
            self.take("ASY-12", u, "assay_manual" if "manual" in u.lower() else "page_document")
        probes = []
        for y in a.spr_older_years:
            u = a.spr_older.format(year=y)
            meta, data = fa.fetch(u, timeout=a.timeout, attempts=1)
            files = links(data, u, r"/reports/Assays/%d/[^/]+\.(xlsx?|pdf)$" % y) if data else []
            probes.append({"url": u, "http_status": meta.get("http_status"), "listing_files": len(files)})
            self.log.write(event="older_year_probe", **self.common("ASY-12"), url=u, http_status=meta.get("http_status"),
                           error=meta.get("error"), listing_files=len(files), counted=bool(files))
            if files:
                self.take("ASY-12", u, "older_year_listing", data_meta=(meta, data))
                for f in files:
                    self.take("ASY-12", f, "older_year_file")
        self.info["ASY-12"]["older_year_probes"] = probes

    def eccc_rel(self, u):
        """The file's path under the publisher's data root (for /data/<rel> URLs; a landing page has none)."""
        s = urllib.parse.urlsplit(u)
        if s.query or s.path.endswith("/") or not s.path.startswith(self.a.eccc_data_prefix):
            return ""
        return urllib.parse.unquote(s.path[len(self.a.eccc_data_prefix):])

    def eccc_file(self, rel):
        return f"{self.a.eccc_api}/file?path=" + urllib.parse.quote("/" + rel.lstrip("/"), safe="")

    def ca26(self):
        a = self.a
        self.take_terms("CA-26", a.ogl)
        raw = self.take("CA-26", a.ckan, "ckan_package")
        if raw is None:
            return
        try:
            res = json.loads(raw)["result"]
        except (ValueError, KeyError):
            self.gaps["CA-26"].append("required:CA-26 CKAN package record unreadable")
            return
        urls = sorted({r["url"] for r in res.get("resources", []) if r.get("url")})
        self.info["CA-26"].update(resources_listed=len(urls), licence_id=res.get("license_id", ""),
                                  metadata_modified=res.get("metadata_modified", ""))
        if not any(u.endswith(ECCC_CSV) for u in urls):
            self.gaps["CA-26"].append(f"required:CA-26 {ECCC_CSV} not among the package resources")
        rels = [r for r in (self.eccc_rel(u) for u in urls) if r]
        dirs = sorted({r.rsplit("/", 1)[0] if "/" in r else "" for r in rels})
        listed = {}
        for d in dirs:  # the publisher's own directory listing: sizes to cross-check, and files the record omits
            lurl = f"{a.eccc_api}/path_contents?path=" + urllib.parse.quote("/" + d, safe="")
            lraw = self.take("CA-26", lurl, "publisher_directory_listing")
            try:
                entries = json.loads(lraw).get("path_contents", []) if lraw else []
            except ValueError:
                entries = []
            for e in entries:
                if not e.get("is_directory"):
                    listed[e["path"].lstrip("/")] = e
        for u in urls:
            rel = self.eccc_rel(u)
            e = listed.get(rel, {})
            kind = "resource_zip" if u.lower().endswith(".zip") else ("resource_file" if rel else "resource_page")
            self.take("CA-26", u, kind, alt=self.eccc_file(rel) if rel else None,
                      **({"listed_size": e["content_length"]} if e.get("content_length") else {}))
        in_record = set(rels)
        extras = sorted(k for k in listed if k not in in_record)
        for rel in extras:
            e = listed[rel]
            self.take("CA-26", self.eccc_file(rel), "publisher_directory_file",
                      listed_size=e.get("content_length", ""), listed_modified=e.get("last_modified", ""))
        self.info["CA-26"].update(directory_files_listed=len(listed), directory_files_not_in_record=len(extras),
                                  listed_size_disagreements=sum(1 for o in self.objects if o["part"] == "CA-26"
                                                                and o.get("listed_size_agrees") is False))

    def asy15(self):
        a = self.a
        page = self.take_terms("ASY-15", a.coa_page)  # the submission page states the licence: it is the terms snapshot
        if page is not None:
            self.take("ASY-15", a.coa_page, "submission_page", data_meta=({"http_status": 200}, page))
        got = []
        for u in a.coa_routes:
            time.sleep(a.delay)
            meta, data = fa.fetch(u, timeout=a.timeout, attempts=a.attempts)
            ok = data is not None and zip_ok(data)[0]
            if data is not None and not ok:
                meta = dict(meta, error="zip_integrity_failed")
            got.append((u, meta, data if ok else None))
            self.log.write(event="coa_route", **self.common("ASY-15"), url=u, http_status=meta.get("http_status"),
                           error=meta.get("error") if data is None else ("" if ok else "zip_integrity_failed"),
                           blake3=fa.b3_bytes(data) if data is not None else "", byte_len=len(data) if data else 0)
        live = [(u, m, d) for u, m, d in got if d is not None]
        digests = {fa.b3_bytes(d) for _, _, d in live}
        original = a.coa_routes[0]
        if len(live) == 2 and len(digests) == 1:  # one content-addressed file, two source URLs
            u, m, d = live[0]
            self.take("ASY-15", u, "coa_zip", data_meta=(m, d), source_urls=list(a.coa_routes), routes_equal=True)
        else:
            for u, m, d in got:
                self.take("ASY-15", u, "coa_zip", data_meta=(m, d), original=(u == original), routes_equal=False)
        mirror = None
        if not live:
            mirror = {u: try_mirror(a.mirror_api, u, a.mirror_timestamp) for u in a.coa_routes}
            self.log.write(event="SOURCE_GONE", **self.common("ASY-15"), urls=list(a.coa_routes), mirror=mirror)
        self.info["ASY-15"].update(coa_routes=[{"url": u, "resolved": d is not None} for u, _, d in got],
                                   routes_equal=len(live) == 2 and len(digests) == 1, original=original,
                                   **({"mirror": json.dumps(mirror, sort_keys=True)} if mirror else {}))

    def ca03(self):
        a = self.a
        self.take_terms("CA-03", a.statcan_terms)
        self.take("CA-03", a.statcan_page, "table_page")
        flags = {}
        for pid in a.pids:
            route = f"{a.wds}/getFullTableDownloadCSV/{pid}/en"
            raw = self.take("CA-03", route, "wds_csv_route", pid=pid)
            zurl = ""
            if raw is not None:
                try:
                    zurl = json.loads(raw).get("object", "")
                except ValueError:
                    zurl = ""
            if zurl:
                self.take("CA-03", zurl, "full_table_csv_zip", pid=pid)
            else:
                self.gaps["CA-03"].append(f"required:CA-03 {pid} full-table CSV route named no file")
            time.sleep(a.delay)
            # WDS answers bursts with 503: one table per POST, at least five attempts with a widening backoff
            m, d = post_json(f"{a.wds}/getCubeMetadata", [{"productId": pid}], a.timeout, max(a.attempts, 5),
                             backoff=a.wds_backoff)
            rec = f"{a.wds}/getCubeMetadata?productId={pid}"  # a POST; the body is recorded, the path is unique
            d2 = self.take("CA-03", rec, "wds_cube_metadata", data_meta=(m, d), pid=pid)
            if d2 is not None:
                try:
                    o = json.loads(d2)[0].get("object", {})
                    flags[str(pid)] = {k: o.get(k) for k in ("archiveStatusCode", "archiveStatusEn", "cubeStartDate",
                                                             "cubeEndDate", "releaseTime", "cubeTitleEn")}
                except (ValueError, IndexError, AttributeError):
                    flags[str(pid)] = {"unreadable": True}
        self.info["CA-03"].update(tables=len(a.pids), wds_status=flags)


def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    q_new = not os.path.exists(a.quarantine_intake)
    quarantine = fa.valid_intake(a.quarantine_intake, create=True)
    if q_new:
        os.chmod(quarantine, 0o700)  # read by the rights-review role only
    if quarantine == intake:
        fa.refuse(919, "quarantine_intake_is_the_general_intake", 2, intake=intake)
    tools = fa.tool_versions()
    me = os.path.abspath(__file__)
    tools.update(capturer="scripts/archive/ca_assay_capture.py", capturer_blake3=fa.b3_files([me])[me])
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
    log.write(event="capture_start", snapshot_id=a.snapshot_id, intake="file://" + intake,
              quarantine_intake="file://" + quarantine, budget=bud, tools=tools, replay=replay, order=list(PARTS))
    run = Run(a, intake, quarantine, log)
    for p in PARTS:
        {"ASY-12": run.asy12, "CA-26": run.ca26, "ASY-15": run.asy15, "CA-03": run.ca03}[p]()
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": o["part"]}
             for o in run.objects]
    index_objs = sorted([{"url": o["url"], "part": o["part"], "kind": o["kind"]} for o in run.objects]
                        + [{"url": m["url"], "part": m["part"], "kind": m["kind"], "unfetched": True} for m in run.missing],
                        key=lambda o: (o["part"], o["url"]))
    index = {"snapshot_id": a.snapshot_id, "objects": index_objs, "info": run.info}
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    parts, all_missing = [], []
    for p in PARTS:
        pf = [f for f in files if f["part"] == p]
        pm = sorted([m["url"] for m in run.missing if m["part"] == p] + run.gaps[p])
        t = run.terms.get(p, {})
        gone = not pf and bool(pm)
        st = "SourceGone" if gone else ("Captured" if not pm and t else "Partial")
        if gone and "mirror" not in run.info[p]:  # a dead source: SOURCE_GONE plus the mirror tried
            primary = {"ASY-12": a.spr_page, "CA-26": a.ckan, "ASY-15": a.coa_page, "CA-03": a.statcan_page}[p]
            mirror = try_mirror(a.mirror_api, primary, a.mirror_timestamp)
            log.write(event="SOURCE_GONE", **run.common(p), url=primary, mirror=mirror)
            run.info[p]["mirror"] = json.dumps(mirror, sort_keys=True)
        part = {"part": p, "manifest": fa.manifest_digest(pf), "terms_snapshot": t.get("terms_snapshot", ""),
                "terms_url": t.get("url", ""), "status": st, "missing": pm, "file_count": len(pf),
                "byte_total": sum(f["byte_len"] for f in pf), "rights_link": RIGHTS[p],
                "index_count": sum(1 for o in index_objs if o["part"] == p)}
        if LICENCE[p]["store"] == "quarantine":
            part.update(intake="file://" + quarantine, quarantine=True)
        for k, v in run.info[p].items():
            part[k] = v if isinstance(v, (str, int, float, bool)) else json.dumps(v, sort_keys=True)
        parts.append(part)
        all_missing += pm
    # the row terms digest: BLAKE3 over the four parts' terms digests (stored, so it re-hashes)
    tlist = "".join(f"{p['part']}  {p['terms_snapshot']}\n" for p in parts)
    tl_hex = fa.store(intake, tlist.encode())
    licence_rows = [{"source": p, **{k: v for k, v in LICENCE[p].items()},
                     "terms_snapshot_digest": run.terms.get(p, {}).get("terms_snapshot", ""),
                     "provisional": "until the id is in registries/sources.toml (BD-035, BD-375)"} for p in PARTS]
    ltext = json.dumps({"snapshot_id": a.snapshot_id, "licence_rows": licence_rows}, indent=1, sort_keys=True) + "\n"
    l_hex = fa.store(intake, ltext.encode())
    statuses = {p["part"]: p["status"] for p in parts}
    # X2 #13: a WK0-09 row is never SourceGone as a whole; all four gone is Partial naming all four parts
    status = "Captured" if all(s == "Captured" for s in statuses.values()) else "Partial"
    if all(s == "SourceGone" for s in statuses.values()):
        all_missing = [f"part:{p} SourceGone" for p in PARTS] + all_missing
    all_missing = sorted(set(all_missing))
    md = fa.manifest_digest(files)
    summary = {"status": status, "manifest": md, "files": len(files), "bytes": sum(f["byte_len"] for f in files),
               "parts": {p["part"]: {"status": p["status"], "files": p["file_count"], "bytes": p["byte_total"],
                                     "manifest": p["manifest"], "missing": p["missing"]} for p in parts},
               "licence_rows": "blake3:" + l_hex}
    if replay:
        fa.write_text_atomic(os.path.join(edir, "manifest.txt"), fa.canonical_manifest(files))
        same = md == prior.get("manifest")
        log.write(event="capture_end", snapshot_id=a.snapshot_id, replay=True, identical=same, manifest=md)
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    row = {"snapshot_id": a.snapshot_id, "source_ids": list(PARTS), "url": a.spr_page, "retrieved_utc": stamp,
           "status": status, "missing": all_missing, "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"], "manifest": md,
           "terms_url": "per part", "terms_snapshot": "blake3:" + tl_hex, "rights_link": "; ".join(RIGHTS[p] for p in PARTS),
           "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit",
           "licence_rows": "blake3:" + l_hex, "files": files, "parts": parts}
    if prior is not None:
        log.write(event="row_superseded", snapshot_id=a.snapshot_id, prior_status=prior.get("status"),
                  prior_manifest=prior.get("manifest"))
    fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
    fa.write_text_atomic(os.path.join(a.evidence, "licence_rows.json"), ltext)
    fa.write_text_atomic(os.path.join(a.evidence, "summary.json"), json.dumps(summary, indent=1, sort_keys=True) + "\n")
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={summary['bytes']}  status={status}\n")
    back = next(x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id)  # parse the row back
    want = {fa.blob_path(quarantine if f["part"] == "ASY-12" else intake, f["blake3"]): f["blake3"] for f in files}
    got = fa.b3_files(list(want))
    bad = [p for p, h in want.items() if got.get(p) != h]
    log.write(event="capture_end", snapshot_id=a.snapshot_id, rehash_mismatches=len(bad), row_parsed_back=back["manifest"] == md,
              **{k: v for k, v in summary.items() if k != "parts"}, part_status=statuses)
    print(json.dumps(summary, indent=1, sort_keys=True))
    if bad or back["manifest"] != md:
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
    if r is not None:
        parts = {p["part"]: p for p in r.get("parts", [])}
        if r.get("status") == "SourceGone":
            problems.append((5, "902 registry_load_rejected: a WK0-09 row is never SourceGone as a whole (X2 #13); "
                                "all four parts gone is Partial naming them"))
        if sorted(parts) != sorted(PARTS):
            problems.append((5, f"902 registry_load_rejected: parts {sorted(parts)} are not the four sources {sorted(PARTS)}"))
        for p, part in parts.items():
            pf = [f for f in r.get("files", []) if f["part"] == p]
            if fa.manifest_digest(pf) != part.get("manifest"):
                problems.append((8, f"505 digest_mismatch: part {p} sub-manifest"))
            store = intake
            if part.get("intake"):
                loc = part["intake"]
                store = fa.valid_intake(loc[7:] if loc.startswith("file://") else loc, create=False)
            if part.get("status") != "SourceGone":
                if not part.get("terms_snapshot"):
                    problems.append((5, f"part {p}: terms_snapshot missing"))
                else:
                    _, e = load_blob(store, part["terms_snapshot"])
                    if e:
                        problems.append((8 if e.startswith("505") else 5, f"part {p} terms: {e}"))
                if not part.get("rights_link"):
                    problems.append((5, f"part {p}: rights link missing"))
            if part.get("status") == "Captured" and part.get("missing"):
                problems.append((5, f"part {p} says Captured with missing objects"))
        tl, e = load_blob(intake, r.get("terms_snapshot"))
        if tl is not None:
            want = "".join(f"{p}  {parts[p].get('terms_snapshot', '')}\n" for p in PARTS if p in parts)
            if tl.decode() != want:
                problems.append((5, "row terms_snapshot is not the digest over the four parts' terms digests"))
        spr = parts.get("ASY-12", {})
        if spr.get("status") == "Captured" and spr.get("excel_listed") != SPR_EXCEL:
            problems.append((5, f"ASY-12: {spr.get('excel_listed')} Excel files recorded, not {SPR_EXCEL} (never padded)"))
        n_excel = sum(1 for f in r.get("files", []) if f["part"] == "ASY-12" and re.search(r"\.xlsx?$", f["path"], re.I)
                      and "/reports/Assays/" in f["path"])
        if spr.get("status") == "Captured" and n_excel < SPR_EXCEL:
            problems.append((5, f"ASY-12: {n_excel} Excel files in the row, fewer than {SPR_EXCEL}"))
        stores = {}
        for p, part in parts.items():
            loc = part.get("intake") or ""
            stores[p] = fa.valid_intake(loc[7:] if loc.startswith("file://") else loc, create=False) if loc else intake
        typed = 0
        for f in r.get("files", []):  # every archived zip opens: its central directory and member CRCs
            bp = fa.blob_path(stores.get(f["part"], intake), f["blake3"])
            if not os.path.isfile(bp):
                continue  # reported by the base check
            with open(bp, "rb") as fh:
                head = fh.read(1024)
            if f["path"].lower().endswith(".zip"):  # the signature is the base check's; the central directory is ours
                with open(bp, "rb") as fh:
                    if not zip_ok(fh.read())[0]:
                        problems.append((5, f"served_type_mismatch: {f['path']}: zip_integrity_failed"))
                typed += 1
        ca03 = parts.get("CA-03", {})
        n_zip = sum(1 for f in r.get("files", []) if f["part"] == "CA-03" and f["path"].endswith(".zip"))
        if ca03.get("status") == "Captured" and n_zip != len(PIDS):
            problems.append((5, f"CA-03: {n_zip} full-table CSV zips, not the six tables"))
        lraw, e = load_blob(intake, r.get("licence_rows"))
        if e:
            problems.append((8 if e.startswith("505") else 5, "licence rows: " + e))
        else:
            lr = {x["source"]: x for x in json.loads(lraw)["licence_rows"]}
            s12, s15 = lr.get("ASY-12", {}), lr.get("ASY-15", {})
            if "TermsUnverified" not in s12.get("obligations", []):
                problems.append((5, "licence row ASY-12 lacks TermsUnverified"))
            if s12.get("licence_tier") in WRONG_CLASSES or s12.get("licence_tier") != "TierA":
                problems.append((5, f"licence row ASY-12 has the wrong FE-23 class {s12.get('licence_tier')!r}"))
            if not any(o.startswith("Attribution") for o in s15.get("obligations", [])):
                problems.append((5, "licence row ASY-15 lacks its attribution obligation"))
            if s15.get("licence_tier") != "TierBAttribution":
                problems.append((5, f"licence row ASY-15 has the wrong FE-23 class {s15.get('licence_tier')!r}"))
            for p, x in lr.items():
                if p in parts and x.get("terms_snapshot_digest") != parts[p].get("terms_snapshot"):
                    problems.append((5, f"licence row {p}: terms digest differs from the part's terms snapshot"))
    code = max([c for c, _ in problems], default=0)
    out = {**base, "check": "WK0-09 per-source manifest and licence-row evidence check",
           "zips_verified": typed if r is not None else 0,
           "part_status": {p["part"]: p["status"] for p in (r or {}).get("parts", [])},
           "problems": [t for _, t in problems], "exit": code, "arm_00a": "pass" if code == 0 else "fail"}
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
        x.add_argument("--snapshot-id", default="WK0-09")
        for k in ("--intake", "--registry", "--evidence"):
            x.add_argument(k, required=True)
        if name == "capture":
            x.add_argument("--quarantine-intake", required=True, help="the 0700 store for tu bytes (ASY-12)")
            x.add_argument("--spr-page", default=SPR_PAGE)
            x.add_argument("--spr-terms", default=SPR_TERMS)
            x.add_argument("--spr-older", default=SPR_OLDER)
            x.add_argument("--spr-older-years", type=int, nargs="*", default=list(range(2015, 2026)))
            x.add_argument("--ckan", default=CKAN)
            x.add_argument("--ogl", default=OGL)
            x.add_argument("--eccc-api", default=ECCC_API, help="the publisher's catalogue API (file and listing routes)")
            x.add_argument("--eccc-data-prefix", default="/data/", help="the URL path prefix of the package's files")
            x.add_argument("--coa-page", default=COA_PAGE)
            x.add_argument("--coa-routes", nargs=2, default=list(COA_ROUTES))
            x.add_argument("--statcan-page", default=STATCAN_PAGE)
            x.add_argument("--statcan-terms", default=STATCAN_TERMS)
            x.add_argument("--wds", default=WDS)
            x.add_argument("--pids", type=int, nargs="*", default=list(PIDS))
            x.add_argument("--wds-backoff", type=float, default=4.0, help=argparse.SUPPRESS)
            x.add_argument("--mirror-api", default="https://archive.org/wayback/available")
            x.add_argument("--mirror-timestamp", default="20261127")
            x.add_argument("--timeout", type=int, default=600)
            x.add_argument("--attempts", type=int, default=3)
            x.add_argument("--delay", type=float, default=0.5)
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
