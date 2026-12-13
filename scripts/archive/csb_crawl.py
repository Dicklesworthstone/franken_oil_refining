#!/usr/bin/env python3
"""BD-009: capture the US Chemical Safety Board completed-investigation corpus (SRC:FED-14) as snapshot WK0-06.

Plan §49.7 corpus 6 (captured second, after EP 724); bead BD-009. The crawl, in order:
  1. Fetch every page of the two seed indexes (the completed-investigations listing and the recommendations table),
     following `?pg=N` while the page links to the next one.
  2. Freeze the investigation denominator from those captured pages (every anchor the site marks `tt="inv"`), write it
     with its BLAKE3 to evidence/BD-009/denominator.json, and never shrink it afterwards.
  3. Fetch each investigation page, then the pages it links that belong to it (its filtered recommendations table,
     its video pages and its own sub-pages), then every document they link (report PDFs, status-change PDFs, other
     documents under the site). Video bytes are kept only within the declared video byte budget; otherwise a video is
     recorded `metadata_only` with its URL and published size.
  4. Build the investigation index (one JSON row per frozen investigation, from the captured bytes only), store it in
     the intake, and put it in the manifest. Write the WK0-06 row, or on a replay compare without rewriting.

Every HTML page is stored raw, as published. Uses forl_archive's fetch, store, manifest, registry, logging and check.
Use --resume after an interrupted or Partial capture: retained bytes and the original denominator are verified and
reused, and only missing objects are fetched. Increase --max-pages to complete a truncated listing; its denominator
can grow but cannot shrink. A verified completed capture accepts an idempotent --resume without network requests.
Exit codes are forl_archive's: 0 Captured | 2 refused before work | 5 Partial or SourceGone | 8 changed replay.
"""
import argparse
import concurrent.futures as cf
import html
import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request
import uuid

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402
import csb_resume as resume  # noqa: E402

BASE = "https://www.csb.gov"  # --base overrides it (the tests point it at a local fixture site)


def seeds(base):
    return {"completed": base + "/investigations/completed-investigations/", "recommendations": base + "/recommendations/"}


SEEDS = seeds(BASE)
DOC_RE = re.compile(r"\.(pdf|docx?|xlsx?|csv|pptx?|zip|txt|rtf)$", re.I)
VIDEO_RE = re.compile(r"\.(mp4|wmv|mov|m4v|avi|flv|mpe?g)$", re.I)
A_RE = re.compile(r"<a\b([^>]*)>(.*?)</a>", re.I | re.S)
ATTR_RE = re.compile(r'([\w:-]+)\s*=\s*"([^"]*)"')
IFRAME_RE = re.compile(r'<iframe\b[^>]*\bsrc\s*=\s*"([^"]+)"', re.I)
TITLE_RE = re.compile(r"<title>(.*?)</title>", re.I | re.S)
FIELDS = [("location", r"Location:\s*(.+?)\s+Accident Occurred On:"),
          ("accident_occurred_on", r"Accident Occurred On:\s*([0-9/]+)"),
          ("final_report_released_on", r"Final Report Released On:\s*([0-9/]+)"),
          ("accident_type", r"Accident Type:\s*(.+?)\s+Investigation Status:"),
          ("investigation_status", r"Investigation Status:\s*(.{1,400}?)(?:\.\s|$)")]


def text_of(fragment):
    return " ".join(re.sub(r"<[^>]+>", " ", html.unescape(fragment)).split())


def anchors(page, base):
    for attrs, inner in A_RE.findall(page):
        a = {k.lower(): html.unescape(v) for k, v in ATTR_RE.findall(attrs)}
        if a.get("href"):
            u = urllib.parse.urldefrag(urllib.parse.urljoin(base, a["href"].strip()))[0]
            yield u, a, text_of(inner)


def on_site(u):
    net = urllib.parse.urlsplit(u).netloc
    return net == urllib.parse.urlsplit(BASE).netloc or (BASE == "https://www.csb.gov" and net == "csb.gov")


def upath(u):
    return urllib.parse.urlsplit(u).path


class Crawl:
    def __init__(self, a, intake, log, bud, progress=None):
        self.a, self.intake, self.log, self.bud = a, intake, log, bud
        self.stop_at = time.monotonic() + bud["wall_min"] * 60
        self.progress = progress
        self.objects = progress.objects if progress else {}
        self.retained = progress.retained if progress else {}
        self.requested = set()
        self.missing = {}  # url -> fetch info
        self.common = {"snapshot_id": a.snapshot_id, "source_id": a.source_id}

    def get(self, url, kind, keep=False):
        """Fetch and store one object once; returns its bytes when keep (HTML), else None."""
        self.requested.add(url)
        if url not in self.objects and fa.path_of(url) in self.retained:
            self.progress.remember(url, kind, dict(self.retained[fa.path_of(url)], kind=kind))
        if url in self.objects:
            obj = self.objects[url]
            return resume.read_object(self.intake, obj["blake3"], obj["byte_len"]) if keep else None
        if url in self.missing:
            return None
        if self.progress:
            self.progress.remember(url, kind)
        if time.monotonic() > self.stop_at:
            self.defer(url, kind, "wall_budget_exhausted")
            return None
        meta, data = fa.fetch(url, attempts=self.a.attempts)
        if data is None:
            self.missing[url] = meta
            self.log.write(event="object_unfetched", **self.common, url=url, kind=kind, **meta)
            return None
        h = fa.store(self.intake, data)
        item = {"kind": kind, "blake3": h, "byte_len": len(data)}
        if self.progress:
            resume.sync_object(self.intake, h)
            self.progress.remember(url, kind, item)
        else:
            self.objects[url] = item
        self.log.write(event="fetched", **self.common, url=url, kind=kind, **meta, byte_len=len(data), blake3=h,
                       intake_locator=f"blake3/{h[:2]}/{h}")
        time.sleep(self.a.delay)
        return data if keep else None

    def defer(self, url, kind, reason):
        self.requested.add(url)
        if self.progress:
            self.progress.remember(url, kind)
        self.missing[url] = {"error": reason, "http_status": None}
        self.log.write(event="object_unfetched", **self.common, url=url, kind=kind, error=reason)

    def many(self, urls, kind, keep=False):
        urls = [u for u in sorted(set(urls)) if u not in self.missing]
        with cf.ThreadPoolExecutor(max_workers=max(1, self.bud["cores"])) as ex:
            return dict(zip(urls, ex.map(lambda u: self.get(u, kind, keep), urls)))


def listing(crawl, seed_name, seed_url, max_pages):
    """Every page of one seed index, in order; returns [(url, html_text)]."""
    pages, pg = [], 1
    while pg <= max_pages:
        url = seed_url if pg == 1 else f"{seed_url}?pg={pg}"
        data = crawl.get(url, f"listing:{seed_name}", keep=True)
        if data is None:
            break
        t = data.decode("utf-8", "replace")
        pages.append((url, t))
        nxt = f"?pg={pg + 1}"
        if not any(u.endswith(nxt) and upath(u) == upath(seed_url) for u, _, _ in anchors(t, url)):
            break
        if pg == max_pages:
            crawl.defer(seed_url + nxt, f"listing:{seed_name}", "page_budget_exhausted")
        pg += 1
    return pages


def page_links(t, url):
    docs, videos, video_pages, rec_pages = set(), set(), set(), set()
    for u, attrs, _ in anchors(t, url):
        if not on_site(u):
            continue
        p = upath(u)
        if DOC_RE.search(p):
            docs.add(u)
        elif VIDEO_RE.search(p):
            videos.add(u)
        elif re.fullmatch(r"/videos/[^/]+/", p) and p != "/videos/video-feedback-form/":
            video_pages.add(u)
        elif p == "/recommendations/" and "F_InvestigationId=" in u:
            rec_pages.add(u)
    return docs, videos, video_pages, rec_pages


def head_size(url):
    try:
        req = urllib.request.Request(fa.safe_url(url), method="HEAD", headers={"User-Agent": fa.UA})
        with urllib.request.urlopen(req, timeout=60) as r:
            return r.status, r.headers.get("Content-Length")
    except Exception as e:
        return None, f"{type(e).__name__}"


def main(argv=None):
    global BASE, SEEDS
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--base", default=BASE)
    for k, v in (("--snapshot-id", "WK0-06"), ("--source-id", "FED-14"), ("--terms-url", ""),
                 ("--rights-link", "Appendix I SRC:FED-14, D10-v2 Rights A/RA; sources.toml row pending BD-035/BD-375")):
        p.add_argument(k, default=v)
    for k in ("--intake", "--registry", "--evidence"):
        p.add_argument(k, required=True)
    p.add_argument("--cores")
    p.add_argument("--mem-gb")
    p.add_argument("--wall-min")
    p.add_argument("--video-byte-budget", help="bytes of video kept; declared before capture (0 keeps metadata only)")
    p.add_argument("--delay", type=float, default=0.2)
    p.add_argument("--max-pages", type=int, default=400)
    p.add_argument("--attempts", type=int, default=5, help="fetch attempts per object (the CSB site returns transient HTTP 500s)")
    p.add_argument("--resume", action="store_true", help="verify retained bytes and resume an interrupted or Partial capture")
    a = p.parse_args(argv)
    BASE, SEEDS = a.base.rstrip("/"), seeds(a.base.rstrip("/"))
    a.terms_url = a.terms_url or BASE + "/disclaimers/"
    try:
        bud = fa.declared_budget(a)
        if a.video_byte_budget is None:
            fa.refuse(919, "job_budget_undeclared", 2, missing=["video_byte_budget"],
                      hint="declare --video-byte-budget before capture (0 keeps video metadata only)")
        bud["video_byte_budget"] = int(a.video_byte_budget)
        if bud["video_byte_budget"] < 0 or a.max_pages < 1:
            fa.refuse(902, "input_schema_unsupported", 2, reason="video budget must be nonnegative and max-pages positive")
        intake = fa.valid_intake(a.intake, create=True)
        return run(a, bud, intake)
    except fa.Refusal as r:
        return r.code


def run(a, bud, intake):
    # This lock is specific to this corpus and intake; other snapshot publications retain their own registry lock.
    with fa.registry_lock(os.path.join(resume.directory(a, intake), "checkpoint.json")):
        return run_locked(a, bud, intake)


def run_locked(a, bud, intake):
    tools = fa.tool_versions()
    tools["crawler"] = "scripts/archive/csb_crawl.py"
    tools["crawler_blake3"] = fa.b3_files([os.path.abspath(__file__)])[os.path.abspath(__file__)]
    rows = fa.load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    if prior and a.resume:
        resume.verify_prior(a, intake, prior, rows)
        if prior["status"] == "Captured":
            fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                                 f"{prior['manifest']}  {a.snapshot_id}  files={prior['file_count']}  "
                                 f"bytes={prior['byte_total']}  status=Captured\n")
            fa._fsync_dir(a.evidence)
            print(json.dumps({"status": "Captured", "resumed": True, "unchanged": True,
                              "manifest": prior["manifest"], "files": prior["file_count"]}))
            return 0
    elif prior and prior.get("status") != "Captured":
        fa.refuse(902, "registry_load_rejected", 2, reason="Partial CSB capture exists; use --resume")
    progress = None if prior and prior.get("status") == "Captured" else resume.Progress(a, bud, intake, prior)
    stamp = fa.utcnow().replace(":", "") + "-" + uuid.uuid4().hex[:8]
    log_path = (os.path.join(a.evidence, "supplementary", stamp, "capture.jsonl") if prior
                else os.path.join(a.evidence, "capture.jsonl"))
    log = fa.Log(log_path)
    started = fa.utcnow()
    crawl = Crawl(a, intake, log, bud, progress)
    log.write(event="capture_start", **crawl.common, seeds=SEEDS, terms_url=a.terms_url, intake="file://" + intake,
              budget=bud, tools=tools, prior_status=prior and prior.get("status"))

    # 1. seed indexes and the terms page
    seed_pages = {name: listing(crawl, name, url, a.max_pages) for name, url in SEEDS.items()}
    terms = crawl.get(a.terms_url, "terms", keep=True)
    if not seed_pages["completed"] and not seed_pages["recommendations"] and not (progress and progress.denominator):
        log.write(event="source_gone", **crawl.common, url=SEEDS["completed"], mirror="", note="no mirror is named for FED-14")
        print(json.dumps({"status": "SourceGone", "log": log_path}))
        return 5

    # 2. freeze the denominator
    original_denominator = progress.denominator if progress else None
    original_doc = json.loads(resume.read_object(intake, original_denominator)) if original_denominator else None
    inv = {row["url"]: row for row in original_doc["investigations"]} if original_doc else {}
    frozen_urls = set(inv)
    for name, pages in seed_pages.items():
        for url, t in pages:
            for u, attrs, label in anchors(t, url):
                if attrs.get("tt") == "inv" and on_site(u):
                    if u in frozen_urls:
                        continue
                    row = inv.setdefault(u, {"url": u, "tid": attrs.get("tid"), "name": label, "seen_on": []})
                    if name not in row["seen_on"]:
                        row["seen_on"].append(name)
                    row["name"] = row["name"] or label
    denominator = sorted(inv.values(), key=lambda r: r["url"])
    if original_doc and denominator == original_doc["investigations"]:
        den_hex = original_denominator
        den_text = resume.read_object(intake, den_hex).decode()
    else:
        den_doc = {"snapshot_id": a.snapshot_id, "derived_from": SEEDS, "frozen_utc": fa.utcnow(),
                   "investigations": denominator}
        if original_denominator:
            den_doc["extends"] = "blake3:" + original_denominator
        den_text = json.dumps(den_doc, indent=1, sort_keys=True) + "\n"
        den_hex = fa.store(intake, den_text.encode())
    if progress:
        progress.pin_denominator(den_hex)
    fa.write_text_atomic(os.path.join(os.path.dirname(log_path), "denominator.json"), den_text)
    log.write(event="denominator_frozen", **crawl.common, investigations=len(denominator), blake3=den_hex)
    print(f"denominator frozen: {len(denominator)} investigations", file=sys.stderr, flush=True)

    # 3. investigation pages, then what they link, then documents
    docs, videos, second = set(), set(), {}
    for url, t in [x for pages in seed_pages.values() for x in pages]:
        d, v, _, _ = page_links(t, url)
        docs |= d
        videos |= v
    inv_pages = crawl.many([r["url"] for r in denominator], "investigation", keep=True)
    per_inv = {}
    for u, data in inv_pages.items():
        if data is None:
            continue
        t = data.decode("utf-8", "replace")
        d, v, vp, rp = page_links(t, u)
        text = text_of(t)
        fields = {k: (m.group(1).strip() if (m := re.search(rx, text)) else None) for k, rx in FIELDS}
        title = TITLE_RE.search(t)
        per_inv[u] = {"fields": fields, "title": text_of(title.group(1)) if title else None, "docs": d, "videos": v,
                      "video_pages": vp, "rec_pages": rp}
        docs |= d
        videos |= v
        for x in vp | rp:
            second.setdefault(x, set()).add(u)
    second_pages = crawl.many(list(second), "linked_page", keep=True)
    video_meta = {}
    for u, data in second_pages.items():
        if data is None:
            continue
        t = data.decode("utf-8", "replace")
        d, v, _, _ = page_links(t, u)
        docs |= d
        videos |= v
        if upath(u).startswith("/videos/"):
            title = TITLE_RE.search(t)
            video_meta[u] = {"title": text_of(title.group(1)) if title else None,
                             "embeds": sorted(set(html.unescape(s) for s in IFRAME_RE.findall(t)))}
    crawl.many(list(docs), "document")
    kept, video_rows, previous_videos = 0, {}, {}
    for v in sorted(videos):
        old = dict(progress.videos[v]) if progress and v in progress.videos else None
        captured = crawl.objects.get(v) or crawl.retained.get(fa.path_of(v))
        if captured or (old and old["mode"] == "bytes"):
            if old and old["mode"] == "bytes" and "budget_bytes" in old:
                charge, basis = old["budget_bytes"], old["budget_basis"]
            elif old and old["mode"] == "bytes" and isinstance(old["published_size"], str) and old["published_size"].isdigit():
                charge, basis = int(old["published_size"]), "published_size"
            elif captured:
                charge, basis = captured["byte_len"], "retained_bytes"
            else:
                fa.refuse(505, "digest_mismatch", 8, reason="retained video allocation has no size", url=v)
            old = dict(old or {"url": v, "published_size": None, "head_status": None},
                       mode="bytes", budget_bytes=charge, budget_basis=basis)
            kept += charge
        if old:
            previous_videos[v] = old
    if kept > bud["video_byte_budget"]:
        fa.refuse(505, "digest_mismatch", 8, reason="retained video allocations exceed the frozen budget")
    for v in sorted(videos):
        if v in previous_videos:
            row = previous_videos[v]
        else:
            status, size = head_size(v)
            size_n = int(size) if isinstance(size, str) and size.isdigit() else None
            row = {"url": v, "published_size": size, "head_status": status, "mode": "metadata_only"}
            if size_n is not None and kept + size_n <= bud["video_byte_budget"]:
                row.update(mode="bytes", budget_bytes=size_n, budget_basis="published_size")
                kept += size_n
        # Reserve before fetching: even a crash between the response and its metadata cannot reallocate its budget.
        if progress:
            progress.pin_video(row)
        if row["mode"] == "bytes":
            crawl.get(v, "video")
        video_rows[v] = row
        log.write(event="video", **crawl.common, **row)

    if progress:
        unseen = set(progress.frontier) - crawl.requested
        unused = set(crawl.retained) - {fa.path_of(url) for url in crawl.objects}
        if unseen or unused:
            fa.refuse(505, "digest_mismatch", 8, reason="retained CSB frontier no longer follows captured pages",
                      unvisited=sorted(unseen), retained_unvisited=sorted(unused))

    # 4. the investigation index, from captured bytes only
    def loc(u):
        o = crawl.objects.get(u)
        return {"url": u, "blake3": o["blake3"] if o else None, "captured": bool(o)}
    index_rows = []
    for r in denominator:
        u, info = r["url"], per_inv.get(r["url"])
        row = {"tid": r["tid"], "name": r["name"], "url": u, "seen_on": r["seen_on"], "page": loc(u)}
        if info:
            row.update(title=info["title"], **info["fields"],
                       documents=[loc(x) for x in sorted(info["docs"])],
                       recommendation_pages=[loc(x) for x in sorted(info["rec_pages"])],
                       video_pages=[{**loc(x), **video_meta.get(x, {})} for x in sorted(info["video_pages"])],
                       video_files=[video_rows.get(x, {"url": x}) for x in sorted(info["videos"])])
        index_rows.append(row)
    index_text = "".join(json.dumps(x, sort_keys=True) + "\n" for x in index_rows)
    index_hex = fa.store(intake, index_text.encode())
    if progress:
        resume.sync_object(intake, index_hex)
    fa.write_text_atomic(os.path.join(os.path.dirname(log_path), "investigations.jsonl.blake3"),
                         f"blake3:{index_hex}  investigations={len(index_rows)}\n")

    files = [{"path": fa.path_of(u), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": a.source_id}
             for u, o in crawl.objects.items() if o["kind"] != "terms"]
    files.append({"path": f"forl-index/{a.snapshot_id}/investigations.jsonl", "byte_len": len(index_text.encode()),
                  "blake3": index_hex, "part": a.source_id})
    terms_hex = crawl.objects.get(a.terms_url, {}).get("blake3", "")
    missing = sorted(crawl.missing)
    inv_missing = [r["url"] for r in denominator if r["url"] not in crawl.objects]
    status = "Captured" if not missing and terms_hex else "Partial"
    md = fa.manifest_digest(files)
    fa.write_text_atomic(os.path.join(intake, "manifests", f"{a.snapshot_id}.{md[7:]}.txt"), fa.canonical_manifest(files))
    fa._fsync_dir(os.path.join(intake, "manifests"))
    fa._fsync_dir(intake)
    index_count = len(crawl.objects) - (1 if terms_hex else 0) + len(missing) - (1 if not terms_hex else 0)
    log.write(event="count", **crawl.common, frontier=index_count, captured=len(files) - 1, missing=len(missing),
              investigations=len(denominator), investigations_missing=len(inv_missing))

    if prior is not None and prior.get("status") == "Captured":
        old = {(f["path"], f["blake3"]) for f in prior["files"]}
        new = {(f["path"], f["blake3"]) for f in files}
        same = old == new
        sup = os.path.dirname(log_path)
        fa.write_text_atomic(os.path.join(sup, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(sup, "manifest.blake3"), f"{md}  {a.snapshot_id}-supplementary  files={len(files)}\n")
        log.write(event="replay_compare", **crawl.common, same=same, manifest=md, committed=prior["manifest"],
                  added_or_changed=sorted(p for p, _ in new - old), no_longer_offered=sorted(p for p, _ in old - new))
        print(json.dumps({"replay": True, "same": same, "row_rewritten": False, "log": log_path}))
        return 0 if same else 8

    row = {"snapshot_id": a.snapshot_id, "source_ids": [a.source_id], "url": SEEDS["completed"], "retrieved_utc": started,
           "status": status, "missing": missing, "index_snapshot": "blake3:" + den_hex, "index_count": index_count,
           "file_count": len(files), "byte_total": sum(f["byte_len"] for f in files), "manifest": md,
           "terms_url": a.terms_url, "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
           "rights_link": a.rights_link, "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools,
           "index_kind": "crawl", "generated_count": 1, "seed_urls": sorted(SEEDS.values()),
           "investigations": len(denominator), "investigations_missing": inv_missing,
           "denominator_extends": json.loads(den_text).get("extends", ""),
           "investigation_index": "blake3:" + index_hex, "video_files": len(video_rows),
           "video_metadata_only": sum(1 for v in video_rows.values() if v["mode"] == "metadata_only"),
           "files": files, "parts": [{"part": a.source_id, "manifest": md,
                                      "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
                                      "status": status, "missing": missing}]}
    if prior is not None:
        log.write(event="row_superseded", **crawl.common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
    fa._fsync_dir(os.path.dirname(os.path.abspath(a.registry)))
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}  files={len(files)}  bytes={row['byte_total']}  status={status}\n")
    fa._fsync_dir(a.evidence)
    log.write(event="capture_end", **crawl.common, status=status, manifest=md, files=len(files), bytes=row["byte_total"],
              missing=missing, investigations=len(denominator), investigations_missing=len(inv_missing))
    print(json.dumps({"status": status, "manifest": md, "files": len(files), "bytes": row["byte_total"],
                      "missing": len(missing), "investigations": len(denominator),
                      "investigations_missing": len(inv_missing), "log": log_path}, sort_keys=True))
    return 0 if status == "Captured" else 5


if __name__ == "__main__":
    sys.exit(main())
