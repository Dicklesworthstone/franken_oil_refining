#!/usr/bin/env python3
"""BD-010: archive DOE CESER's hurricane situation reports (SRC:FED-31) as WK0-07.

  capture  fetch the hurricane-response index, the energy.gov web policies page (terms) and every per-event SitRep page
           the index links (and any situation-report page those link, such as an "archived" page), then every SitRep
           PDF on them. Every redirect is recorded hop by hop. Each SitRep's issue timestamp is read from the PDF's
           own first pages (pdftotext) exactly as printed; `published` is that stamp (an instant when the time and
           its zone are printed, a date interval when only a date is, never a retrieval time or a server header).
           Pre-2017 coverage: for each required event range the HCW1 hindcasts cite (HC-02 Katrina and Rita 2005,
           HC-10 Harvey 2017) with no SitRep from the index, the publisher's archived routes are probed, then the
           Internet Archive. Mirror copies are labelled `mirror`, never passed off as publisher bytes. A range with
           no evidence at either is a named gap. Writes row WK0-07 (one part, FED-31), evidence/BD-010/sitreps.jsonl
           (the per-SitRep metadata, sorted; its BLAKE3 enters the manifest), coverage.json and summary.json.
           A Captured row is never rewritten: a replay goes to evidence/BD-010/supplementary/<utc>/.
  check    the named evidence check "CESER SitRep manifest and published-stamp evidence check": forl_archive's manifest
           check, then every SitRep's PDF is in the row with its digest, its stamp is re-read from the archived bytes
           and must equal the recorded `issue_printed` and `published`, a `published` equal to the retrieval UTC or
           the Last-Modified header fails, a date-only stamp must be a date interval, and `Captured` needs every
           required range covered.

Exit codes are forl_archive's: 0 Captured, 2 refused before work, 5 Partial / SourceGone, 8 a changed replay or a
digest mismatch.
"""
import argparse
import contextlib
import datetime as dt
import html
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

INDEX_URL = "https://www.energy.gov/ceser/hurricane-response"
TERMS_URL = "https://www.energy.gov/web-policies"
PART = "FED-31"
RIGHTS = "Appendix I SRC:FED-31 (P1 PAGE A/RA); D10-v2 Rights A/RA; sources.toml row pending BD-035"
SITREP_PAGE_RE = re.compile(r"situation-reports?(?:-[a-z0-9-]+)?$", re.I)
# the event ranges the HCW1 hindcasts cite for FED-31 (X2 #11; P1 S1 G01-Q3): publisher routes first, then the mirror
REQUIRED_RANGES = (
    {"range": "HC-02", "event": "Katrina", "year": 2005, "mirror_timestamp": "20051101",
     "routes": ["http://www.oe.netl.doe.gov/hurricanes_emer/katrina.aspx"]},
    {"range": "HC-02", "event": "Rita", "year": 2005, "mirror_timestamp": "20051101",
     "routes": ["http://www.oe.netl.doe.gov/hurricanes_emer/rita.aspx"]},
    {"range": "HC-10", "event": "Harvey", "year": 2017, "mirror_timestamp": "20171001",
     "routes": ["https://www.energy.gov/oe/downloads/hurricane-harvey-situation-reports-august-2017"]},
)
MONTHS = {m: i for i, m in enumerate(("January", "February", "March", "April", "May", "June", "July", "August",
                                      "September", "October", "November", "December"), 1)}
DATE_RE = re.compile(r"(?:(?:Mon|Tues|Wednes|Thurs|Fri|Satur|Sun)day,?\s+)?(" + "|".join(MONTHS) + r")\s+(\d{1,2}),\s*(\d{4})")
TIME_RE = re.compile(r"(\d{1,2}):(\d{2})\s*([AaPp])\.?\s*[Mm]\.?\s*(?:\(?\s*([A-Z]{2,4})\b)?")
TZ = {"EDT": -4, "EST": -5, "CDT": -5, "CST": -6, "MDT": -6, "MST": -7, "PDT": -7, "PST": -8, "AKDT": -8,
      "AKST": -9, "HST": -10, "AST": -4, "ADT": -3, "UTC": 0, "GMT": 0, "Z": 0}


class Hops(urllib.request.HTTPRedirectHandler):
    def __init__(self):
        self.hops = []

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        self.hops.append({"status": code, "from": fa.redact_signed(req.full_url), "to": fa.redact_signed(newurl)})
        return super().redirect_request(req, fp, code, msg, headers, newurl)


# DOE pages link the same files under hosts that fail in transport: bare energy.gov closes TLS, doe.gov closes TLS,
# cms.doe.gov has no route. www.energy.gov serves the same paths (checked 2026-11-30 on two Helene reports).
ALIAS_HOSTS = ("energy.gov", "doe.gov", "www.doe.gov", "cms.doe.gov")


def fetch_chain(url, timeout=120, attempts=3, alias_www=True, backoff=2):
    """fa.fetch with every redirect hop recorded. A link on a DOE host that fails in transport is retried on
    www.energy.gov with the same path; the alias is recorded, never hidden."""
    info = {}
    tried = [url]
    s = urllib.parse.urlsplit(url)
    if alias_www and s.netloc in ALIAS_HOSTS:
        tried.append(urllib.parse.urlunsplit(s._replace(netloc="www.energy.gov")))
    for target in tried:
        for i in range(1, attempts + 1):
            h = Hops()
            opener = urllib.request.build_opener(h)
            try:
                req = urllib.request.Request(fa.safe_url(target), headers={"User-Agent": fa.UA})
                with opener.open(req, timeout=timeout) as r:
                    data = r.read()
                    info = {"http_status": r.status, "final_url": fa.redact_signed(r.geturl()), "last_modified": r.headers.get("Last-Modified"),
                            "content_type": r.headers.get("Content-Type"), "attempts": i, "redirects": h.hops,
                            "served_url": target, "host_alias": target != url}
                    cl = r.headers.get("Content-Length")
                    if cl is not None and cl.isdigit() and int(cl) != len(data):
                        info.update(error=f"truncated: Content-Length {cl}, read {len(data)}")
                    elif r.status == 200:
                        return info, data
            except urllib.error.HTTPError as e:
                info = {"http_status": e.code, "error": f"HTTP {e.code}", "attempts": i, "redirects": h.hops,
                        "served_url": target}
                if e.code in (404, 410):
                    break
            except Exception as e:  # network errors are recorded, never hidden
                info = {"http_status": None, "error": f"{type(e).__name__}: {e}", "attempts": i, "redirects": h.hops,
                        "served_url": target}
            if i < attempts:
                time.sleep(backoff * i * i)
        if info.get("http_status") is not None:  # a real HTTP answer: no alias retry
            break
    return info, None


def main_part(page):
    t = page.decode("utf-8", "replace")
    m = re.search(r"<main", t)
    e = t.find("</main>", m.end()) if m else -1
    return t[m.start():e] if m and e > 0 else t


def anchors(page, base):
    out = []
    for h, txt in re.findall(r"""<a\b[^>]*\bhref\s*=\s*["']([^"']+)["'][^>]*>(.*?)</a>""", main_part(page), re.S | re.I):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base, html.unescape(h).strip()))[0]
        out.append((u, re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", txt))).strip()))
    return out


def title_of(page):
    m = re.search(r"<h1[^>]*>(.*?)</h1>", main_part(page), re.S | re.I) or re.search(r"<title>(.*?)</title>",
                                                                                   page.decode("utf-8", "replace"), re.S | re.I)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", m.group(1)))).strip() if m else ""


def is_pdf(u):
    return urllib.parse.urlsplit(u).path.lower().endswith(".pdf")


def pdf_text(data, pages=2):
    with tempfile.NamedTemporaryFile(suffix=".pdf") as fh:
        fh.write(data)
        fh.flush()
        p = subprocess.run(["pdftotext", "-l", str(pages), "-layout", fh.name, "-"], capture_output=True, timeout=120)
    return p.stdout.decode("utf-8", "replace") if p.returncode == 0 else ""


def stamp_of(text):
    """The issue timestamp exactly as printed near the top of a SitRep, and `published` from it.
    Returns (issue_printed, published, kind) with kind instant | date_interval | not_printed."""
    lines = [l.strip() for l in text.splitlines() if l.strip()][:40]
    pick = None
    for want in (lambda l: re.search(r"REPORT TIME|AS OF|ISSUED", l, re.I), lambda l: True):
        for i, l in enumerate(lines):
            if re.search(r"INCIDENT START|LANDFALL", l, re.I) or not DATE_RE.search(l) or not want(l):
                continue
            pick = i
            break
        if pick is not None:
            break
    if pick is None:
        return "", "", "not_printed"
    line = lines[pick]
    d = DATE_RE.search(line)
    t = TIME_RE.search(line)
    if not t and pick + 1 < len(lines) and not DATE_RE.search(lines[pick + 1]):
        t2 = TIME_RE.search(lines[pick + 1])
        if t2:
            line, t = line + " | " + lines[pick + 1], TIME_RE.search(line + " | " + lines[pick + 1])
    day = dt.date(int(d.group(3)), MONTHS[d.group(1)], int(d.group(2)))
    lo, hi = (min(d.start(), t.start()), max(d.end(), t.end())) if t else (d.start(), d.end())
    hi += 1 if line[hi:hi + 1] == ")" and "(" in line[lo:hi] else 0
    printed = re.sub(r"\s+", " ", line[lo:hi]).strip(" |")
    if t and t.group(4) in TZ:
        hh = int(t.group(1)) % 12 + (12 if t.group(3).lower() == "p" else 0)
        inst = dt.datetime(day.year, day.month, day.day, hh, int(t.group(2)),
                           tzinfo=dt.timezone(dt.timedelta(hours=TZ[t.group(4)])))
        return printed, inst.isoformat(), "instant"
    return printed, f"{day.isoformat()}/{(day + dt.timedelta(days=1)).isoformat()}", "date_interval"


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


def raw_mirror(snapshot_url):
    """A Wayback snapshot URL in raw (id_) form, so the bytes are the archived bytes, not the replay rewrite."""
    m = re.match(r"(https?://[^/]+/web/)(\d+)(?:[a-z]{2}_)?/(.*)$", snapshot_url)
    return f"{m.group(1)}{m.group(2)}id_/{m.group(3)}" if m else snapshot_url


def original_of(u):
    m = re.match(r"https?://[^/]+/web/\d+(?:[a-z]{2}_)?/(.*)$", u)
    return m.group(1) if m else u


def cmd_capture(a):
    bud = fa.declared_budget(a)
    intake = fa.valid_intake(a.intake, create=True)
    tools = fa.tool_versions()
    me = os.path.abspath(__file__)
    pv = subprocess.run(["pdftotext", "-v"], capture_output=True, text=True)
    tools.update(capturer="scripts/archive/ceser_capture.py", capturer_blake3=fa.b3_files([me])[me],
                 pdftotext=(pv.stderr or pv.stdout).splitlines()[0] if (pv.stderr or pv.stdout) else "")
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
    common = {"snapshot_id": a.snapshot_id, "source_id": "SRC:FED-31", "part": PART}
    log.write(event="capture_start", **common, intake="file://" + intake, budget=bud, tools=tools, replay=replay)
    objects, missing, gaps, sitreps, seen = [], [], [], [], {}

    def get(url, kind, probe=False, gone_log=True, **kw):
        """Fetch and store one object. A probe (an archived route tried for coverage) that fails is logged as a route
        tried, not as a missing object: only objects a captured page lists can be missing. A listed object that stays
        dead after its attempts also logs SOURCE_GONE with the mirror tried for it (recorded, never substituted); a
        probe's SOURCE_GONE is logged by the coverage loop, which tries the mirror with the range's timestamp."""
        if url in seen:
            return seen[url]
        mirror = "archive.org" in urllib.parse.urlsplit(url).netloc
        # the Internet Archive refuses connections after a burst: mirror fetches are paced, with a wider backoff
        time.sleep(a.mirror_delay if mirror else a.delay)
        # a refused mirror connection is transient, not a dead route: mirror probes retry too; publisher probes once
        m, d = fetch_chain(url, timeout=a.timeout, attempts=max(a.attempts, 5) if mirror else (1 if probe else a.attempts),
                           backoff=a.mirror_backoff if mirror else 2)
        utc = fa.utcnow()
        if d is None:
            if not probe:
                missing.append({"url": url, "kind": kind, "reason": m.get("error") or "unfetched"})
            log.write(event="route_unresolved" if probe else "object_unfetched", **common, url=url, kind=kind, utc=utc,
                      **m, **kw)
            if not probe and not mirror and gone_log:
                log.write(event="SOURCE_GONE", **common, url=url, kind=kind, error=m.get("error"),
                          http_status=m.get("http_status"), substituted=False,
                          mirror=try_mirror(a.mirror_api, url, a.mirror_timestamp))
            seen[url] = None
            return None
        h = fa.store(intake, d)
        o = {"url": url, "kind": kind, "blake3": h, "byte_len": len(d), "utc": utc, "meta": m, **kw}
        objects.append(o)
        log.write(event="fetched", **common, url=url, kind=kind, utc=utc, **m, byte_len=len(d), blake3=h,
                  intake_locator=f"blake3/{h[:2]}/{h}", **kw)
        seen[url] = (o, d)
        return seen[url]

    got = get(a.index, "index_page", gone_log=False)  # a dead index has its own SOURCE_GONE row below
    if got is None:
        mirror = try_mirror(a.mirror_api, a.index, a.mirror_timestamp)
        log.write(event="SOURCE_GONE", **common, url=a.index, mirror=mirror)
        if replay:
            print(json.dumps({"replay": True, "source_gone": True}, sort_keys=True))
            return 5
        row = {"snapshot_id": a.snapshot_id, "source_ids": ["FED-31"], "url": a.index, "retrieved_utc": stamp,
               "status": "SourceGone", "missing": [a.index], "last_seen": prior.get("retrieved_utc", "") if prior else "",
               "mirror": json.dumps({PART: mirror}, sort_keys=True), "index_snapshot": "", "index_count": 0,
               "file_count": 0, "byte_total": 0, "manifest": fa.manifest_digest([]), "terms_url": a.terms_url,
               "terms_snapshot": "", "rights_link": RIGHTS, "intake": "file://" + intake, "stores": [], "budget": bud,
               "tools": tools, "index_kind": "explicit", "files": [],
               "parts": [{"part": PART, "status": "SourceGone", "missing": [a.index], "manifest": fa.manifest_digest([]),
                          "index_count": 0, "file_count": 0, "byte_total": 0}]}
        fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
        fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                             f"{row['manifest']}  {a.snapshot_id}  files=0  bytes=0  status=SourceGone\n")
        print(json.dumps({"status": "SourceGone", "mirror": mirror}, sort_keys=True))
        return 5
    index_obj, index_page = got
    tm, terms = fa.fetch(a.terms_url, timeout=a.timeout, attempts=a.attempts)
    terms_hex = fa.store(intake, terms) if terms is not None else ""
    log.write(event="terms" if terms is not None else "object_unfetched", **common, url=a.terms_url, **tm, blake3=terms_hex)

    def sitrep_pages(page, base):
        return [u for u, _ in anchors(page, base)
                if (urllib.parse.urlsplit(u).netloc.endswith("energy.gov")
                    or urllib.parse.urlsplit(u).netloc == urllib.parse.urlsplit(a.index).netloc)
                and SITREP_PAGE_RE.search(urllib.parse.urlsplit(u).path)]

    def take_pdfs(page, page_url, event, source, ts=None, original=None, prefix="https://web.archive.org/web/"):
        """Every SitRep PDF a page links. A mirror page's links resolve against its original URL, and each PDF is
        fetched raw from the mirror at the snapshot's timestamp, labelled `mirror`."""
        for u, label in anchors(page, original or page_url):
            src_url = original_of(u) if source == "mirror" else u
            if not is_pdf(src_url):
                continue
            fetch_url = f"{prefix}{ts}id_/{src_url}" if source == "mirror" else u
            r = get(fetch_url, "sitrep_pdf", storm=event, page_url=page_url, linked_url=src_url, source=source,
                    link_text=label[:120])
            if r is None or r[0].get("stamped"):
                continue
            o, d = r
            printed, published, kind = stamp_of(pdf_text(d))
            o["stamped"] = True
            rec = {"event": event, "page_url": page_url, "pdf_url": src_url, "served_url": o["meta"].get("final_url") or fetch_url,
                   "source": source, "redirects": o["meta"].get("redirects", []), "host_alias": bool(o["meta"].get("host_alias")),
                   "issue_printed": printed, "published": published, "published_kind": kind, "retrieval_utc": o["utc"],
                   "last_modified": o["meta"].get("last_modified") or "", "http_status": o["meta"].get("http_status"),
                   "byte_len": o["byte_len"], "blake3": o["blake3"]}
            sitreps.append(rec)
            log.write(event="sitrep", **common, storm=event, **{k: rec[k] for k in ("pdf_url", "source", "issue_printed",
                                                                                    "published", "published_kind", "blake3")})

    # the index, its listings, the per-event pages and the situation-report pages they link
    todo, done, index_pages = [(u, 1) for u in sitrep_pages(index_page, a.index)], set(), set()
    listings = [u for u, _ in anchors(index_page, a.index) if "/listings/" in u and "hurricane" in u]
    for u in listings:
        r = get(u, "listing_page")
        if r:
            todo += [(v, 1) for v in sitrep_pages(r[1], u)]
    while todo:
        u, depth = todo.pop(0)
        if u in done:
            continue
        done.add(u)
        r = get(u, "event_page")
        if r is None:
            continue
        o, page = r
        event = re.sub(r"\s*Situation Reports?\s*$", "", title_of(page), flags=re.I) or u.rsplit("/", 1)[-1]
        o["event"] = event
        index_pages.add(o["meta"].get("final_url") or u)
        take_pdfs(page, o["meta"].get("final_url") or u, event, "publisher")
        if depth < 2:
            todo += [(v, depth + 1) for v in sitrep_pages(page, o["meta"].get("final_url") or u) if v not in done]
    # pre-2017 coverage over the required event ranges
    coverage = []
    for rq in REQUIRED_RANGES:
        ev = rq["event"].lower()

        def covered():
            return [s for s in sitreps if ev in (s["event"] + " " + s["pdf_url"] + " " + s["issue_printed"]).lower()
                    or ev in urllib.parse.unquote(s["pdf_url"]).lower()]

        tried = []
        if not covered():
            for route in rq["routes"]:
                r = get(route, "archived_route_page", probe=True)
                tried.append({"route": route, "kind": "publisher", "resolved": r is not None})
                if r:
                    page_url = r[0]["meta"].get("final_url") or route
                    take_pdfs(r[1], page_url, title_of(r[1]) or rq["event"], "publisher")
                    for v in sitrep_pages(r[1], page_url):
                        rr = get(v, "event_page")
                        if rr:
                            take_pdfs(rr[1], rr[0]["meta"].get("final_url") or v, title_of(rr[1]) or rq["event"], "publisher")
                if covered():
                    break
        if not covered():
            for route in rq["routes"]:
                mirror = try_mirror(a.mirror_api, route, rq["mirror_timestamp"])
                snap = (mirror.get("closest") or {})
                entry = {"route": route, "kind": "mirror", "api": a.mirror_api, "closest": snap or None}
                tried.append(entry)
                log.write(event="mirror_probe", **common, range=rq["range"], range_event=rq["event"], **entry)
                if snap.get("available") and snap.get("url"):
                    r = get(raw_mirror(snap["url"]), "mirror_page", probe=True, source="mirror", original_url=route)
                    if r:
                        pm = re.match(r"(https?://[^/]+/web/)", snap["url"])
                        take_pdfs(r[1], snap["url"], title_of(r[1]) or rq["event"], "mirror", ts=snap.get("timestamp"),
                                  original=route, prefix=pm.group(1) if pm else "https://web.archive.org/web/")
                if covered():
                    break
        for t_ in [x for x in tried if x["kind"] == "publisher" and not x["resolved"]]:
            # every dead archived route logs SOURCE_GONE with the mirror tried for that route
            entry = next((x for x in tried if x["kind"] == "mirror" and x["route"] == t_["route"]), None)
            if entry is None:
                mirror = try_mirror(a.mirror_api, t_["route"], rq["mirror_timestamp"])
                entry = {"route": t_["route"], "kind": "mirror", "api": a.mirror_api, "closest": mirror.get("closest") or None}
                tried.append(entry)
            log.write(event="SOURCE_GONE", **common, url=t_["route"], kind="archived_route_page", range=rq["range"],
                      range_event=rq["event"], substituted=False, mirror=entry)
        n = covered()
        status = "covered" if n else "gap"
        coverage.append({"range": rq["range"], "event": rq["event"], "year": rq["year"], "status": status,
                         "sitreps": len(n), "sources": sorted({s["source"] for s in n}), "routes_tried": tried})
        if not n:
            gaps.append(f"range:{rq['range']}:{rq['event']}")
        log.write(event="coverage", **common, storm=rq["event"], **{k: v for k, v in coverage[-1].items() if k != "event"})
    from_index = any(s["page_url"] in index_pages and s["published"][:4] == "2005" for s in sitreps)
    cov = {"snapshot_id": a.snapshot_id, "ranges": coverage,
           "hc02_flag": {"flagged": True, "linked_from_current_index": from_index,
                         "note": "HC-02 (Katrina and Rita, 2005) is required for HCW1; the current index links no 2005 SitRep"
                                 if not from_index else "HC-02 SitReps are linked from the current index"}}
    covtext = json.dumps(cov, indent=1, sort_keys=True) + "\n"
    cov_hex = fa.store(intake, covtext.encode())
    keys = ("event", "page_url", "pdf_url", "served_url", "source", "redirects", "host_alias", "issue_printed", "published",
            "published_kind", "retrieval_utc", "last_modified", "http_status", "byte_len", "blake3")
    stext = "".join(json.dumps({k: s[k] for k in keys}, sort_keys=True) + "\n"
                    for s in sorted(sitreps, key=lambda s: (s["event"], s["pdf_url"], s["blake3"])))
    s_hex = fa.store(intake, stext.encode())
    index_objs = sorted([{"url": o["url"], "kind": o["kind"]} for o in objects]
                        + [{"url": m["url"], "kind": m["kind"], "unfetched": True} for m in missing], key=lambda o: o["url"])
    index = {"snapshot_id": a.snapshot_id, "index": "blake3:" + index_obj["blake3"], "objects": index_objs,
             "sitreps": "blake3:" + s_hex, "coverage": "blake3:" + cov_hex}
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": PART} for o in objects]
    files.append({"path": "forl-meta/WK0-07/sitreps.jsonl", "byte_len": len(stext.encode()), "blake3": s_hex,
                  "part": PART})  # the metadata file's digest enters the manifest
    terms_ref = ("blake3:" + terms_hex) if terms_hex else ""
    all_missing = sorted([m["url"] for m in missing] + gaps + ([a.terms_url] if not terms_hex else []))
    status = "Captured" if not all_missing else "Partial"
    md = fa.manifest_digest(files)
    per_event = {}
    for s in sitreps:
        per_event.setdefault(s["event"], {"sitreps": 0, "mirror": 0, "instant": 0, "date_interval": 0, "not_printed": 0})
        per_event[s["event"]]["sitreps"] += 1
        per_event[s["event"]]["mirror"] += s["source"] == "mirror"
        per_event[s["event"]][s["published_kind"]] += 1
    summary = {"status": status, "manifest": md, "files": len(files), "bytes": sum(f["byte_len"] for f in files),
               "sitreps": len(sitreps), "events": len(per_event), "missing": all_missing, "per_event": per_event,
               "sitreps_digest": "blake3:" + s_hex, "coverage": [{k: c[k] for k in ("range", "event", "status", "sitreps", "sources")}
                                                               for c in coverage]}
    if replay:
        fa.write_text_atomic(os.path.join(edir, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(edir, "sitreps.jsonl"), stext)
        # sitreps.jsonl carries each retrieval UTC, so a replay compares the publisher's bytes, not the metadata file
        def core(fs):
            return fa.manifest_digest([f for f in fs if not f["path"].startswith("forl-meta/")])
        same = core(files) == core(prior.get("files", []))
        log.write(event="capture_end", **common, replay=True, identical=same, **{k: v for k, v in summary.items() if k != "per_event"})
        print(json.dumps({"replay": True, "identical": same, **summary}, indent=1, sort_keys=True))
        return 0 if same else 8
    part = {"part": PART, "manifest": md, "terms_snapshot": terms_ref, "status": status, "missing": all_missing,
            "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"]}
    row = {"snapshot_id": a.snapshot_id, "source_ids": ["FED-31"], "url": a.index, "retrieved_utc": stamp,
           "status": status, "missing": all_missing, "index_snapshot": "blake3:" + index_hex,
           "index_count": len(index_objs), "file_count": len(files), "byte_total": summary["bytes"], "manifest": md,
           "terms_url": a.terms_url, "terms_snapshot": terms_ref, "rights_link": RIGHTS, "intake": "file://" + intake,
           "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit", "generated_count": 1,
           "named_gaps": gaps, "sitreps": "blake3:" + s_hex, "coverage": "blake3:" + cov_hex,
           "sitrep_count": len(sitreps), "files": files, "parts": [part]}
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.write_text_atomic(a.registry, fa.dump_registry([r for r in rows if r["snapshot_id"] != a.snapshot_id] + [row]))
    fa.write_text_atomic(os.path.join(a.evidence, "sitreps.jsonl"), stext)
    fa.write_text_atomic(os.path.join(a.evidence, "coverage.json"), covtext)
    fa.write_text_atomic(os.path.join(a.evidence, "summary.json"), json.dumps(summary, indent=1, sort_keys=True) + "\n")
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={summary['bytes']}  status={status}\n")
    back = next(x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id)  # parse the row back
    hashed = fa.b3_files([fa.blob_path(intake, f["blake3"]) for f in files])
    bad = [f["path"] for f in files if hashed.get(fa.blob_path(intake, f["blake3"])) != f["blake3"]]
    log.write(event="capture_end", **common, rehash_mismatches=len(bad), row_parsed_back=back["manifest"] == md,
              **{k: v for k, v in summary.items() if k != "per_event"})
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

    def err(e, what):
        problems.append((8 if e.startswith("505") else 5, f"{what}: {e}"))

    r = next((x for x in fa.load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    stats = {"sitreps": 0, "restamped": 0, "instant": 0, "date_interval": 0, "not_printed": 0}
    if r is not None and r.get("status") != "SourceGone":
        sraw, e = load_blob(intake, r.get("sitreps"))
        if e:
            err(e, "sitreps.jsonl")
        craw, e2 = load_blob(intake, r.get("coverage"))
        if e2:
            err(e2, "coverage.json")
        by_blake = {f["blake3"] for f in r.get("files", [])}
        if sraw is not None:
            for line in sraw.decode().splitlines():
                s = json.loads(line)
                stats["sitreps"] += 1
                stats[s["published_kind"]] = stats.get(s["published_kind"], 0) + 1
                name = s["pdf_url"].rsplit("/", 1)[-1]
                if s["blake3"] not in by_blake:
                    problems.append((5, f"{name}: SitRep PDF not in the row with its digest"))
                    continue
                data, e3 = load_blob(intake, "blake3:" + s["blake3"])
                if e3:
                    err(e3, name)
                    continue
                printed, published, kind = stamp_of(pdf_text(data))
                stats["restamped"] += 1
                if (printed, published, kind) != (s["issue_printed"], s["published"], s["published_kind"]):
                    problems.append((5, f"{name}: published {s['published']!r} ({s['published_kind']}) is not the printed "
                                        f"issue time {printed!r} -> {published!r} ({kind})"))
                if s["published"] and s["published"] in (s["retrieval_utc"], s["last_modified"]) and s["published"] != published:
                    problems.append((5, f"{name}: published is the retrieval time or a header date, not the printed stamp"))
                if s["published_kind"] == "date_interval" and ("T" in s["published"] or "/" not in s["published"]):
                    problems.append((5, f"{name}: a date-only stamp must be a date interval, not a clock time"))
        if craw is not None:
            cov = json.loads(craw)
            gaps = [c for c in cov["ranges"] if c["status"] != "covered"]
            if r.get("status") == "Captured" and gaps:
                problems.append((5, f"row says Captured with uncovered required ranges: {[c['range'] + ':' + c['event'] for c in gaps]}"))
            if not cov.get("hc02_flag", {}).get("flagged"):
                problems.append((5, "coverage.json lacks the HC-02 flag"))
            for c in gaps:
                if f"range:{c['range']}:{c['event']}" not in r.get("missing", []):
                    problems.append((5, f"uncovered range {c['range']}:{c['event']} is not named missing"))
    code = max([c for c, _ in problems], default=0)
    out = {**base, "check": "CESER SitRep manifest and published-stamp evidence check", "stamps": stats,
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
        x.add_argument("--snapshot-id", default="WK0-07")
        for k in ("--intake", "--registry", "--evidence"):
            x.add_argument(k, required=True)
        if name == "capture":
            x.add_argument("--index", default=INDEX_URL)
            x.add_argument("--terms-url", default=TERMS_URL)
            x.add_argument("--mirror-api", default="https://archive.org/wayback/available")
            x.add_argument("--mirror-timestamp", default="20261127")
            x.add_argument("--routes-json", help="tests only: a JSON list replacing REQUIRED_RANGES")
            x.add_argument("--timeout", type=int, default=120)
            x.add_argument("--attempts", type=int, default=3)
            x.add_argument("--delay", type=float, default=0.5)
            x.add_argument("--mirror-delay", type=float, default=3.0, help="pause before each Internet Archive fetch")
            x.add_argument("--mirror-backoff", type=float, default=8.0, help=argparse.SUPPRESS)
            x.add_argument("--cores")
            x.add_argument("--mem-gb")
            x.add_argument("--wall-min")
        else:
            x.add_argument("--output")
    a = p.parse_args(argv)
    if getattr(a, "routes_json", None):
        global REQUIRED_RANGES
        REQUIRED_RANGES = tuple(json.loads(a.routes_json))
    try:
        return {"capture": cmd_capture, "check": cmd_check}[a.cmd](a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
