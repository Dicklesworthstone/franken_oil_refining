#!/usr/bin/env python3
"""BD-011: capture the CEC Weekly Fuels Watch workbook while it keeps the north/south Region split (SRC:ST-01, WK0-08).

Plan §49.7 Order 3 (WK0 # 8); bead BD-011. `ST-01` has unknown terms (`tu`), so this is a quarantine capture only
{Fetch, Retain} (FE-37): the intake must be the quarantine store, and reading the workbook for the Region check is
rights review, not analysis.

  capture       record the resolution chain (/media/6522, every redirect hop, the page link to the dated
                /sites/default/files/YYYY-MM/WFW_Data_Web_ADA.xlsx); fetch the landing page, the media page, the
                resolved workbook and the terms page; probe earlier YYYY-MM paths, which are candidate originals
                (not mirrors); run the Region check on every captured workbook; write the WK0-08 row.
  region-check  re-run the Region check from the archived bytes in the intake and compare it with the row.

Outcome rule (bead BD-011): a captured workbook whose historical weeks carry both the published north and south Region
categories → Captured; only one of them → Partial naming the missing one; no non-statewide Region value at all →
SourceGone with the mirror tried, the statewide file still kept. Exit codes are forl_archive's (0, 2, 5, 8).
"""
import argparse
import collections
import datetime as dt
import html
import io
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

BASE = "https://www.energy.ca.gov"
NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
WB_NAME = "WFW_Data_Web_ADA.xlsx"


# ── the Region check (stdlib xlsx reader) ───────────────────────────────────────────────────────────────────────
def region_check(data):
    """Per Region value: first and last week and row count; then the north/south verdict. Never raises on bad input."""
    try:
        z = zipfile.ZipFile(io.BytesIO(data))
        ss = []
        if "xl/sharedStrings.xml" in z.namelist():
            for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall("m:si", NS):
                ss.append("".join(t.text or "" for t in si.iter("{%s}t" % NS["m"])))
        sheets = sorted(n for n in z.namelist() if re.match(r"xl/worksheets/sheet\d+\.xml$", n))
    except Exception as e:
        return {"readable": False, "error": f"{type(e).__name__}: {e}", "passes": False}

    def val(c):
        v = c.find("m:v", NS)
        if v is None:
            t = c.find("m:is/m:t", NS)
            return t.text if t is not None else None
        return ss[int(v.text)] if c.get("t") == "s" else v.text

    info = {}
    for sh in sheets:
        for c in ET.fromstring(z.read(sh)).iter("{%s}c" % NS["m"]):
            s = (val(c) or "").strip()
            m = re.match(r"(Date of Last Upload|Date Range)\s*:\s*(.+)", s)
            if m:
                info["last_upload" if m.group(1).startswith("Date of") else "date_range"] = m.group(2).strip()
    for sh in sheets:
        header, span, by_date = None, collections.defaultdict(lambda: {"first": None, "last": None, "rows": 0}), collections.defaultdict(set)
        for r in ET.fromstring(z.read(sh)).find("m:sheetData", NS):
            cells = {re.match(r"[A-Z]+", c.get("r")).group(0): val(c) for c in r.findall("m:c", NS)}
            if header is None:
                if any((v or "").strip().lower() == "region" for v in cells.values()):
                    header = {k: (v or "").strip() for k, v in cells.items()}
                    rc = next(k for k, v in header.items() if v.lower() == "region")
                    dc = next((k for k, v in header.items() if v.lower() == "date"), None)
                continue
            reg, d = (cells.get(rc) or "").strip(), cells.get(dc) if dc else None
            try:
                d = (dt.date(1899, 12, 30) + dt.timedelta(days=float(d))).isoformat()
            except (TypeError, ValueError):
                pass
            s = span[reg]
            s["rows"] += 1
            if d:
                s["first"] = d if s["first"] is None or d < s["first"] else s["first"]
                s["last"] = d if s["last"] is None or d > s["last"] else s["last"]
                by_date[d].add(reg)
        if header is None:
            continue
        statewide = {k for k in span if k.lower() in ("(all)", "all", "statewide", "california")}
        north = sorted(k for k in span if k not in statewide and re.search(r"north", k, re.I))
        south = sorted(k for k in span if k not in statewide and re.search(r"south", k, re.I))
        other = sorted(k for k in span if k and k not in statewide and k not in north and k not in south)
        split_weeks = sorted(d for d, regs in by_date.items() if regs - statewide)
        statewide_only = sorted(d for d, regs in by_date.items() if not (regs - statewide))
        return {"readable": True, "sheet": sh, "header": header, "info": info, "regions": dict(sorted(span.items())),
                "north": north, "south": south, "unrecognized_non_statewide": other,
                "last_split_week": split_weeks[-1] if split_weeks else None,
                "first_statewide_only_week": next((d for d in statewide_only if not split_weeks or d > split_weeks[-1]), None),
                "passes": bool(north and south)}
    return {"readable": True, "info": info, "error": "no sheet with a Region column", "passes": False}


# ── resolution chain ─────────────────────────────────────────────────────────────────────────────────────────────
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k):
        return None


def chain(url, limit=10):
    """Every hop from url, without following redirects automatically."""
    opener, hops = urllib.request.build_opener(NoRedirect), []
    for _ in range(limit):
        try:
            with opener.open(urllib.request.Request(fa.safe_url(url), headers={"User-Agent": fa.UA}), timeout=60) as r:
                hops.append({"url": url, "http_status": r.status, "content_type": r.headers.get("Content-Type")})
                return hops
        except urllib.error.HTTPError as e:
            loc = e.headers.get("Location")
            hops.append({"url": url, "http_status": e.code, "location": loc})
            if e.code in (301, 302, 303, 307, 308) and loc:
                url = urllib.parse.urljoin(url, loc)
                continue
            return hops
        except Exception as e:
            hops.append({"url": url, "http_status": None, "error": f"{type(e).__name__}: {e}"})
            return hops
    return hops


def head_status(url):
    try:
        req = urllib.request.Request(fa.safe_url(url), method="HEAD", headers={"User-Agent": fa.UA})
        with urllib.request.build_opener(NoRedirect).open(req, timeout=60) as r:
            return r.status
    except urllib.error.HTTPError as e:
        return e.code
    except Exception:
        return None


def try_mirror(api, url, timestamp):
    """Ask the Internet Archive availability API for the snapshot of url closest to timestamp. A locator only:
    mirror bytes never stand in for the workbook (rule 9)."""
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


def months_back(start, n):
    y, m = start
    for _ in range(n):
        m -= 1
        if m == 0:
            y, m = y - 1, 12
        yield f"{y:04d}-{m:02d}"


# ── capture ─────────────────────────────────────────────────────────────────────────────────────────────────────
def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    tools = fa.tool_versions()
    tools.update(capturer="scripts/archive/cec_capture.py",
                 capturer_blake3=fa.b3_files([os.path.abspath(__file__)])[os.path.abspath(__file__)])
    rows = fa.load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    replay = prior is not None and prior.get("status") == "Captured"  # a Captured row is never rewritten
    log_path = (os.path.join(a.evidence, "supplementary", fa.utcnow().replace(":", ""), "capture.jsonl") if prior
                else os.path.join(a.evidence, "capture.jsonl"))
    log = fa.Log(log_path)
    started, common = fa.utcnow(), {"snapshot_id": a.snapshot_id, "source_id": a.source_id}
    log.write(event="capture_start", **common, intake="file://" + intake, budget=bud, tools=tools,
              grant="QuarantineCapture {Fetch, Retain} (FE-37; tu row)")
    objects, missing, workbooks = [], [], []

    def take(url, kind):
        meta, data = fa.fetch(url)
        if data is None:
            missing.append(url)
            log.write(event="object_unfetched", **common, url=url, kind=kind, **meta)
            return None
        h = fa.store(intake, data)
        objects.append({"url": url, "kind": kind, "blake3": h, "byte_len": len(data), "last_modified": meta.get("last_modified")})
        log.write(event="fetched", **common, url=url, kind=kind, **meta, byte_len=len(data), blake3=h,
                  intake_locator=f"blake3/{h[:2]}/{h}")
        return data

    landing = take(a.landing_url, "landing_page")
    hops = chain(a.media_url)
    log.write(event="resolution_hops", **common, start=a.media_url, hops=hops)
    media = take(hops[-1]["url"] if hops else a.media_url, "media_page")
    resolved = None
    if media is not None:
        links = [urllib.parse.urljoin(a.media_url, html.unescape(h).strip()) for h in fa.HREF_RE.findall(media.decode("utf-8", "replace"))]
        resolved = next((u for u in links if u.endswith("/" + WB_NAME)), None)
    log.write(event="resolution", **common, media_url=a.media_url, resolved_workbook=resolved)
    if resolved:
        data = take(resolved, "workbook_resolved")
        if data is not None:
            workbooks.append((resolved, "resolved", data))
    terms = take(a.terms_url, "terms")
    terms_hex = objects[-1]["blake3"] if terms is not None and objects[-1]["kind"] == "terms" else ""
    terms_updated = None
    if terms is not None:
        m = re.search(r"(?:Last updated|Updated|Revised|Effective)[^0-9A-Za-z]{0,20}([A-Z][a-z]+ \d{1,2}, \d{4}|\d{1,2}/\d{1,2}/\d{4}|\d{4}-\d{2}-\d{2})",
                      " ".join(re.sub(r"<[^>]+>", " ", terms.decode("utf-8", "replace")).split()))
        terms_updated = m.group(1) if m else None
    # earlier YYYY-MM paths: candidate originals, probed politely with HEAD
    probes = []
    cur = re.search(r"/(\d{4})-(\d{2})/" + re.escape(WB_NAME), resolved or "")
    start = (int(cur.group(1)), int(cur.group(2))) if cur else (dt.date.today().year, dt.date.today().month)
    for ym in months_back((start[0], start[1] + 1) if start[1] < 12 else (start[0] + 1, 1), a.months_back + 1):
        u = f"{a.base}/sites/default/files/{ym}/{WB_NAME}"
        if u == resolved:
            continue
        time.sleep(a.delay)
        st = head_status(u)
        probes.append({"url": u, "head_status": st})
        if st == 200:
            data = take(u, "workbook_earlier_path")
            if data is not None:
                workbooks.append((u, "earlier_path", data))
    log.write(event="earlier_path_probe", **common, probed=len(probes), found=sum(1 for p in probes if p["head_status"] == 200),
              probes=probes, note="earlier paths still served are candidate originals, not mirrors")
    # the Region check over every captured workbook
    checks = {u: {"role": role, **region_check(data)} for u, role, data in workbooks}
    for u, c in checks.items():
        log.write(event="region_check", **common, url=u, **{k: c.get(k) for k in ("role", "passes", "north", "south",
                  "unrecognized_non_statewide", "last_split_week", "first_statewide_only_week", "error")})
    any_ns = [u for u, c in checks.items() if c.get("passes")]
    # bead BD-011 outcome rule: one category only, or only unrecognized non-statewide codes, is Partial naming what
    # is missing; a file with no non-statewide Region value at all is SourceGone (the bytes are kept either way)
    some_split = [u for u, c in checks.items() if not c.get("passes")
                  and (c.get("north") or c.get("south") or c.get("unrecognized_non_statewide"))]
    if resolved is None and not workbooks:
        status = "SourceGone"
    elif any_ns and resolved and not missing and terms_hex:
        status = "Captured"
    elif any_ns or some_split:
        status = "Partial"
    else:
        status = "SourceGone"
    if status == "Partial" and not resolved:  # the split survives only at an earlier path; the link did not resolve
        missing.append(f"resolution:{a.media_url} links no {WB_NAME}")
    if status == "Partial" and not any_ns:
        have_n = any(c.get("north") for c in checks.values())
        have_s = any(c.get("south") for c in checks.values())
        missing += [f"region-category:{k}" for k, have in (("north", have_n), ("south", have_s)) if not have]
        if have_n and have_s:  # each category only in a different file: no one workbook keeps the split
            missing.append("region-category:north-and-south-in-one-workbook")
    index = {"snapshot_id": a.snapshot_id, "objects": [{"url": o["url"], "kind": o["kind"]} for o in objects if o["kind"] != "terms"]
             + [{"url": u, "kind": "unfetched"} for u in missing if not u.startswith(fa.NAMED_GAPS) and u != a.terms_url]}
    index_text = json.dumps(index, indent=1, sort_keys=True) + "\n"
    index_hex = fa.store(intake, index_text.encode())
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": a.source_id}
             for o in objects if o["kind"] != "terms"]
    md = fa.manifest_digest(files)
    summary = {u: {k: c.get(k) for k in ("role", "passes", "north", "south", "unrecognized_non_statewide",
                                          "last_split_week", "first_statewide_only_week")} for u, c in checks.items()}
    fa.write_text_atomic(os.path.join(os.path.dirname(log_path), "region_check.json"),
                         json.dumps(checks, indent=1, sort_keys=True) + "\n")
    fa.write_text_atomic(os.path.join(intake, "manifests", f"{a.snapshot_id}.{md[7:]}.txt"), fa.canonical_manifest(files))
    row = {"snapshot_id": a.snapshot_id, "source_ids": [a.source_id], "url": a.landing_url, "retrieved_utc": started,
           "status": status, "missing": sorted(missing), "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index["objects"]), "file_count": len(files), "byte_total": sum(f["byte_len"] for f in files),
           "manifest": md, "terms_url": a.terms_url, "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
           "rights_link": a.rights_link, "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools,
           "index_kind": "explicit", "quarantine": True, "grant": "QuarantineCapture {Fetch, Retain}",
           "retrieval_date": started[:10], "terms_last_updated": terms_updated or "",
           "citation_last_updated": next((checks[u].get("info", {}).get("last_upload") for u, role, _ in workbooks
                                          if role == "resolved"), None) or "",
           "workbook_date_range": next((checks[u].get("info", {}).get("date_range") for u, role, _ in workbooks
                                        if role == "resolved"), None) or "",
           "candidate_originals": [{"url": o["url"], "blake3": o["blake3"], "byte_len": o["byte_len"],
                                    "last_modified": o["last_modified"] or ""}
                                   for o in objects if o["kind"] == "workbook_earlier_path"],
           "resolution": {"media_url": a.media_url, "resolved_workbook": resolved or "", "hops": len(hops)},
           "region_check": json.dumps(summary, sort_keys=True),
           "files": files, "parts": [{"part": a.source_id, "manifest": md,
                                      "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
                                      "status": status, "missing": sorted(missing)}]}
    if status == "SourceGone":
        # rule 9: record the mirror tried. The plan names none, so ask the Internet Archive for the workbook as it was
        # before the split was removed; record its locator and the outcome.
        tried = [try_mirror(a.mirror_api, u, a.mirror_timestamp) for u in dict.fromkeys(x for x in (resolved, a.media_url) if x)]
        log.write(event="mirror_tried", **common, attempts=tried)
        hit = next((m["closest"]["url"] for m in tried if m["closest"] and m["closest"].get("available")), None)
        row["mirror"] = a.mirror or (hit if hit else f"tried {a.mirror_api} for {', '.join(m['queried_url'] for m in tried)}: no snapshot")
        row["last_seen"] = max((c.get("last_split_week") or "" for c in checks.values()), default="") or "unknown at capture"
    line = f"{md}  {a.snapshot_id}  files={len(files)}  bytes={row['byte_total']}  status={status}\n"
    if replay:
        sup = os.path.dirname(log_path)
        fa.write_text_atomic(os.path.join(sup, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(sup, "manifest.blake3"), line)
        same = md == prior.get("manifest")
        log.write(event="replay_compared", **common, prior_manifest=prior.get("manifest"), manifest=md, identical=same,
                  status=status)
        log.write(event="capture_end", **common, replay=True, status=status, manifest=md, files=len(files))
        print(json.dumps({"replay": True, "identical": same, "prior_manifest": prior.get("manifest"), "manifest": md,
                          "status": status, "region_check": summary, "log": log_path}, indent=1, sort_keys=True))
        return 0 if same else 8
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"), line)
    log.write(event="capture_end", **common, status=status, manifest=md, files=len(files), missing=sorted(missing),
              region_check=summary)
    print(json.dumps({"status": status, "manifest": md, "files": len(files), "workbooks": len(workbooks),
                      "earlier_paths_found": sum(1 for p in probes if p["head_status"] == 200),
                      "region_check": summary, "log": log_path}, indent=1, sort_keys=True))
    return 0 if status == "Captured" else 5


def cmd_region_check(a):
    """Re-derive the Region check from the archived bytes and compare it with the row."""
    intake = fa.valid_intake(a.intake, create=False)
    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    if r is None:
        fa.refuse(506, "snapshot_row_missing", 5, snapshot_id=a.snapshot_id)
    recorded = json.loads(r.get("region_check") or "{}")
    problems, rederived = [], {}
    by_path = {fa.path_of(u): u for u in recorded}
    for f in r["files"]:
        if not f["path"].endswith(WB_NAME):
            continue
        url = by_path.get(f["path"])
        if url is None:
            problems.append(f"archived workbook {f['path']} has no recorded Region check")
            url = f["path"]
        with open(fa.blob_path(intake, f["blake3"]), "rb") as fh:
            c = region_check(fh.read())
        rederived[url] = {k: c.get(k) for k in ("passes", "north", "south", "unrecognized_non_statewide",
                                                 "last_split_week", "first_statewide_only_week")}
        want = {k: v for k, v in recorded.get(url, {}).items() if k != "role"}
        if want != rederived[url]:
            problems.append(f"region check differs from the row for {url}")
    passes = any(v["passes"] for v in rederived.values())
    if r["status"] == "Captured" and not passes:
        problems.append("row says Captured but no archived workbook keeps both north and south")
    out = {"check": "WK0-08 Region check (re-derived from archived bytes)", "passes": passes,
           "workbooks": rederived, "problems": problems, "exit": 8 if problems else (0 if passes else 5)}
    text = json.dumps(out, indent=1, sort_keys=True) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
    print(text, end="")
    return out["exit"]


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("capture")
    c.add_argument("--base", default=BASE)
    c.add_argument("--snapshot-id", default="WK0-08")
    c.add_argument("--source-id", default="ST-01")
    c.add_argument("--landing-url", default="")
    c.add_argument("--media-url", default="")
    c.add_argument("--terms-url", default="")
    c.add_argument("--mirror", default="", help="a mirror locator to record instead of asking the Internet Archive")
    c.add_argument("--mirror-api", default="https://archive.org/wayback/available")
    c.add_argument("--mirror-timestamp", default="20250601", help="ask for the snapshot closest to this date (YYYYMMDD)")
    c.add_argument("--rights-link", default="Appendix I SRC:ST-01, D10-v2 Rights C/FR {at,tu}; quarantine capture only "
                                            "{Fetch, Retain} (FE-37); rights pending BD-375 with counsel (BD-342)")
    c.add_argument("--months-back", type=int, default=36)
    c.add_argument("--delay", type=float, default=0.5, help="seconds between earlier-path probes")
    for k in ("--intake", "--registry", "--evidence"):
        c.add_argument(k, required=True)
    c.add_argument("--cores")
    c.add_argument("--mem-gb")
    c.add_argument("--wall-min")
    k = sub.add_parser("region-check")
    k.add_argument("--snapshot-id", default="WK0-08")
    for x in ("--intake", "--registry"):
        k.add_argument(x, required=True)
    k.add_argument("--output")
    a = p.parse_args(argv)
    if a.cmd == "capture":
        a.base = a.base.rstrip("/")
        a.landing_url = a.landing_url or a.base + "/data-reports/reports/weekly-fuels-watch"
        a.media_url = a.media_url or a.base + "/media/6522"
        a.terms_url = a.terms_url or a.base + "/conditions-of-use"
    try:
        return cmd_capture(a) if a.cmd == "capture" else cmd_region_check(a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
