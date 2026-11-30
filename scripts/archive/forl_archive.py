#!/usr/bin/env python3
"""FORL WK0 archive tool (plan §49.7, §66.3 G-DATA-SNAP-00 arm 00a, §72.2 rule 9; first used by bead BD-003).

Subcommands:
  capture   fetch a corpus index page, its terms page and every file the index offers into a content-addressed
            intake, write receipts to evidence JSONL, and write the corpus's row in registries/archive_snapshots.toml;
  capture --resume  retry missing objects on a Partial HTML-index capture using its frozen index and terms; every
            retained file must pass offline verification first. Recovered files carry their own retrieval time.
  check     the "archive manifest evidence check": re-derive the index count from the archived index page, recompute
            the canonical manifest digest, re-hash every intake object, and check the row's status rules;
  escalate  write the owner escalation record (role only) with the gap list for a row that is not Captured.

Standalone on purpose: the workspace and `xtask` do not exist on day one. It needs Python 3.11+ (stdlib only) and
the `b3sum` CLI for BLAKE3; both versions are recorded in every capture.

Exit codes: 0 pass | 2 refused before any work (919 job_budget_undeclared, or a scratch or temporary intake) |
5 incomplete (SourceGone, Partial, a missing blob, a count mismatch, a missing terms snapshot or rights link, or a
missing escalation record) | 8 integrity (505 digest_mismatch, or a replay whose objects differ from the committed row).

Rules kept from the plan: no bytes in git (the repository keeps URL, UTC and BLAKE3 locators only); a scratch path is
never the intake (DR-X1-18); a dead URL is logged SOURCE_GONE with the mirror tried and nothing is substituted; the row
is Captured only when every indexed object is present and re-hashes equal; a Captured row is never rewritten.
"""
import argparse
import concurrent.futures as cf
import contextlib
import datetime as dt
import errno
import html
import json
import os
import re
import subprocess
import sys
import tempfile
import stat
import threading
import time
import tomllib
import urllib.error
import urllib.parse
import urllib.request
import uuid

UA = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"
NAMED_GAPS = ("region-category:", "resolution:", "index:", "required:", "bound:", "range:", "count:", "terms:",
              "part:")  # `missing` entries that name a gap, not an object
FILE_RE = re.compile(r"\.(xlsx|xlsm|xls|csv|pdf|zip|docx?|txt)$", re.I)
HREF_RE = re.compile(r"""href\s*=\s*["']([^"']+)["']""", re.I)
REGISTRY_HEADER = (
    "# registries/archive_snapshots.toml: the WK0 archive rows (plan §49.7; row rules P1 S1 G01-8, G01-9).\n"
    "# Locators only: URL, UTC and BLAKE3. No archived bytes are ever committed to git.\n"
    "# Written by scripts/archive/forl_archive.py capture; checked by its `check` subcommand.\n"
    "# `stores` (the >= 2 durable copies of arm 00b) is filled by BD-289, never by the capture.\n"
)
ROW_KEYS = ["snapshot_id", "source_ids", "url", "retrieved_utc", "status", "missing", "last_seen", "mirror",
            "index_snapshot", "index_count", "file_count", "byte_total", "manifest", "terms_url", "terms_snapshot",
            "rights_link", "intake", "stores", "budget", "tools"]


class Refusal(SystemExit):
    pass


def refuse(code, name, exit_code, **kw):
    print(json.dumps({"refused": True, "code": code, "name": name, **kw}, sort_keys=True))
    raise Refusal(exit_code)


def utcnow():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


# ── BLAKE3 via b3sum ─────────────────────────────────────────────────────────────────────────────────────────────
def b3_bytes(data):
    return subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True).stdout.decode().strip()


def b3_files(paths):
    """BLAKE3 of many files, batched; returns {path: hex} (missing files are absent)."""
    out, existing = {}, [p for p in paths if os.path.isfile(p)]
    for i in range(0, len(existing), 400):
        chunk = existing[i:i + 400]
        res = subprocess.run(["b3sum", "--"] + chunk, capture_output=True, check=True, text=True).stdout
        for line, p in zip(res.splitlines(), chunk):
            out[p] = line.split()[0].lstrip("\\")
    return out


def tool_versions():
    return {"python": sys.version.split()[0],
            "b3sum": subprocess.run(["b3sum", "--version"], capture_output=True, text=True).stdout.strip(),
            "tool": "scripts/archive/forl_archive.py",
            "tool_blake3": b3_files([os.path.abspath(__file__)])[os.path.abspath(__file__)]}


# ── budget and intake guards ─────────────────────────────────────────────────────────────────────────────────────
def declared_budget(a):
    vals = {"cores": a.cores or os.environ.get("FORL_JOB_CORES"),
            "mem_gb": a.mem_gb or os.environ.get("FORL_JOB_MEM_GB"),
            "wall_min": a.wall_min or os.environ.get("FORL_JOB_WALL_MIN")}
    missing = [k for k, v in vals.items() if not v]
    if missing:
        refuse(919, "job_budget_undeclared", 2, missing=missing,
               hint="declare --cores, --mem-gb and --wall-min (or FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN)")
    return {"cores": int(vals["cores"]), "mem_gb": float(vals["mem_gb"]), "wall_min": float(vals["wall_min"])}


def _under(path, root):
    root = os.path.realpath(root)
    return path == root or path.startswith(root.rstrip("/") + "/")


def valid_intake(path, create):
    real = os.path.realpath(path)
    hits = [v for v in ("BIG_SCRATCH", "BUILD_SSD") if os.environ.get(v) and _under(real, os.environ[v])]
    hits += [t for t in sorted({tempfile.gettempdir(), "/tmp", "/private/tmp", "/var/folders", "/private/var/folders"})
             if _under(real, t)]
    if hits:
        refuse("DR-X1-18", "scratch_intake_refused", 2, intake_under=hits,
               hint="the intake must be operator-owned, non-scratch storage outside $BIG_SCRATCH and $BUILD_SSD")
    if create:
        os.makedirs(real, exist_ok=True)
    elif not os.path.isdir(real):
        refuse(506, "intake_missing", 5, intake=real)
    return real


# ── fetch and store ─────────────────────────────────────────────────────────────────────────────────────────────
def served_type(name, head):
    """'' when the first bytes are what the name says; else why not. The name's extension comes from its path, or
    from a `path=` query (the publisher API's file route). Pages and API answers pass as served."""
    s = urllib.parse.urlsplit(name if "://" in name else "x://" + name)
    q = urllib.parse.parse_qs(s.query).get("path")
    ext = os.path.splitext((q[0] if q else s.path).lower())[1]
    html_shell = head.lstrip()[:15].lower().startswith((b"<!doctype html", b"<html"))
    if ext in (".xlsx", ".zip", ".docx"):
        return "" if head[:4] == b"PK\x03\x04" else f"not a {ext[1:]}: no zip signature"
    if ext == ".xls":
        ole = head[:8] == b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"
        return "" if ole or head[:4] == b"PK\x03\x04" else "not an xls: no OLE or zip signature"
    if ext == ".pdf":
        return "" if b"%PDF" in head[:1024] else "not a pdf: no %PDF header"
    if ext in (".csv", ".txt", ".json", ".xml", ".mdb", ".accdb"):
        return f"an HTML page served for a {ext[1:]}" if html_shell else ""
    return ""



def safe_url(url):
    return urllib.parse.quote(url, safe=":/?#[]@!$&'()*+,;=%~")


SIGNED_QUERY_RE = re.compile(r"(?i)[?&](?:sig|signature|x-amz-signature|x-goog-signature)=")


def redact_signed(url):
    """A redirect to signed storage (an Azure SAS, an S3 or GCS presigned URL) carries a signature and the signer's
    ids in its query. Logs keep the path and drop that query: evidence never holds a credential."""
    if not url or not SIGNED_QUERY_RE.search(url):
        return url
    return url.split("?", 1)[0] + "?<signed-query-redacted>"


def fetch(url, timeout=120, attempts=3):
    info = {}
    for i in range(1, attempts + 1):
        try:
            req = urllib.request.Request(safe_url(url), headers={"User-Agent": UA})
            with urllib.request.urlopen(req, timeout=timeout) as r:
                data = r.read()
                info = {"http_status": r.status, "final_url": redact_signed(r.geturl()), "last_modified": r.headers.get("Last-Modified"),
                        "etag": r.headers.get("ETag"), "content_type": r.headers.get("Content-Type"), "attempts": i}
                cl = r.headers.get("Content-Length")
                if cl is not None and cl.isdigit() and int(cl) != len(data):
                    info.update(error=f"truncated: Content-Length {cl}, read {len(data)}")
                elif r.status == 200:
                    return info, data
        except urllib.error.HTTPError as e:
            info = {"http_status": e.code, "error": f"HTTP {e.code}", "attempts": i}
        except Exception as e:  # network errors are recorded, never hidden
            info = {"http_status": None, "error": f"{type(e).__name__}: {e}", "attempts": i}
        if i < attempts:
            time.sleep(2 * i * i)
    return info, None


def blob_path(intake, hexd):
    return os.path.join(intake, "blake3", hexd[:2], hexd)


def store(intake, data):
    """Write bytes content-addressed and read-only; an existing object must re-hash to its name."""
    h = b3_bytes(data)
    dst = blob_path(intake, h)
    if os.path.exists(dst):
        if b3_files([dst]).get(dst) != h:
            refuse(505, "digest_mismatch", 8, object=dst)
        return h
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    part_dir = os.path.join(intake, ".partial")
    os.makedirs(part_dir, exist_ok=True)
    tmp = os.path.join(part_dir, f"{h}.{os.getpid()}.{threading.get_ident()}")
    with open(tmp, "wb") as fh:
        fh.write(data)
    os.replace(tmp, dst)
    os.chmod(dst, 0o444)
    return h


# ── index, manifest and registry ────────────────────────────────────────────────────────────────────────────────
def index_links(page, base_url):
    """Every file the index page offers: href targets whose path ends in a document or data extension."""
    out = set()
    for h in HREF_RE.findall(page.decode("utf-8", "replace")):
        u = urllib.parse.urldefrag(urllib.parse.urljoin(base_url, html.unescape(h).strip()))[0]
        if FILE_RE.search(urllib.parse.urlsplit(u).path):
            out.add(u)
    return sorted(out)


def path_of(url):
    s = urllib.parse.urlsplit(url)
    return s.netloc + s.path + ("?" + s.query if s.query else "")


def canonical_manifest(files):
    """One line per object, sorted by (path, blake3): '<blake3>  <byte_len>  <part>  <path>'. Order-independent."""
    return "".join(f"{f['blake3']}  {f['byte_len']}  {f['part']}  {f['path']}\n"
                   for f in sorted(files, key=lambda f: (f["path"], f["blake3"])))


def manifest_digest(files):
    return "blake3:" + b3_bytes(canonical_manifest(files).encode())


def tstr(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return repr(v)
    if isinstance(v, str):
        return json.dumps(v, ensure_ascii=True)
    if isinstance(v, list):
        return "[" + ", ".join(tstr(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {tstr(x)}" for k, x in v.items()) + " }"
    raise TypeError(type(v))


def dump_registry(rows):
    out = [REGISTRY_HEADER]
    for r in sorted(rows, key=lambda r: r["snapshot_id"]):
        out.append("[[snapshot]]")
        keys = ROW_KEYS + sorted(k for k in r if k not in ROW_KEYS and k not in ("files", "parts"))
        out += [f"{k} = {tstr(r[k])}" for k in keys if r.get(k) is not None]
        out.append("files = [")
        out += [f"  {tstr(f)}," for f in sorted(r.get("files", []), key=lambda f: (f["path"], f["blake3"]))]
        out.append("]")
        for p in r.get("parts", []):
            out += ["", "[[snapshot.parts]]"] + [f"{k} = {tstr(p[k])}" for k in p]
        out.append("")
    return "\n".join(out)


def load_registry(path):
    if not os.path.exists(path):
        return []
    with open(path, "rb") as fh:
        return tomllib.load(fh).get("snapshot", [])


def write_text_atomic(path, text):
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    tmp = f"{path}.{uuid.uuid4().hex}.tmp"
    fh = open(tmp, "x", encoding="utf-8")
    try:
        with fh:
            fh.write(text)
            fh.flush()
            os.fsync(fh.fileno())
        try:
            mode = os.stat(path).st_mode
        except FileNotFoundError:
            pass
        else:
            os.chmod(tmp, stat.S_IMODE(mode))
        os.replace(tmp, path)
    finally:
        if os.path.exists(tmp):
            # An inherited Windows read-only attribute must not prevent failure cleanup.
            os.chmod(tmp, stat.S_IWRITE | stat.S_IREAD)
            os.unlink(tmp)


@contextlib.contextmanager
def registry_lock(path):
    """Lock a stable sibling file that survives atomic replacement of the registry itself."""
    directory = os.path.dirname(os.path.abspath(path))
    os.makedirs(directory, exist_ok=True)
    with open(os.path.join(directory, ".forl-archive-registry.lock"), "a+b") as lock:
        if os.name == "nt":
            import msvcrt
            lock.seek(0)
            # Windows byte-range locks may extend beyond EOF. Closing the handle releases the lock.
            while True:
                try:
                    msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
                    break
                except OSError as e:
                    if e.errno not in (errno.EACCES, errno.EAGAIN, errno.EDEADLK):
                        raise
                    time.sleep(0.05)
        else:
            import fcntl
            fcntl.flock(lock.fileno(), fcntl.LOCK_EX)
        yield


def publish_snapshots(path, incoming, expected):
    """Compare each changed row to its pre-work state and publish the batch in one atomic replacement.

    Downloads, extraction and hashing occur outside the lock. Updates to unrelated snapshots are preserved.
    """
    with registry_lock(path):
        rows = load_registry(path)
        ids = {r["snapshot_id"] for r in incoming}
        if len(ids) != len(incoming) or ids != expected.keys():
            refuse(902, "registry_load_rejected", 2, reason="invalid snapshot update batch")
        for sid in ids:
            current = [r for r in rows if r["snapshot_id"] == sid]
            old = expected[sid]
            if current != ([] if old is None else [old]):
                refuse(902, "registry_load_rejected", 5, snapshot_id=sid,
                       reason="snapshot changed during capture or merge; retry from its new row")
        kept = [r for r in rows if r["snapshot_id"] not in ids]
        write_text_atomic(path, dump_registry(kept + incoming))
        return [r["snapshot_id"] for r in kept]


class Log:
    def __init__(self, path):
        os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
        self.fh, self.lock = open(path, "a", encoding="utf-8"), threading.Lock()

    def write(self, **kw):
        with self.lock:
            self.fh.write(json.dumps({"utc": utcnow(), **kw}, sort_keys=True) + "\n")
            self.fh.flush()


# ── capture ──────────────────────────────────────────────────────────────────────────────────────────────────────
def cmd_capture(a):
    bud = declared_budget(a)
    intake = valid_intake(a.intake, create=True)
    tools = tool_versions()
    stop_at = time.monotonic() + bud["wall_min"] * 60
    rows = load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    retained = {}
    if a.resume:
        if (not prior or prior.get("status") != "Partial" or prior.get("index_kind")
                or prior.get("generated_count") or len(prior.get("parts", [])) != 1
                or prior.get("source_ids") != [a.source_id] or prior["parts"][0]["part"] != a.source_id
                or prior["parts"][0].get("intake") or prior.get("stores")
                or (prior.get("url"), prior.get("terms_url"), prior.get("rights_link")) !=
                   (a.index_url, a.terms_url, a.rights_link)):
            refuse(902, "registry_load_rejected", 2, reason="resume requires the original Partial single-source HTML capture")
        verified = inspect_snapshot(prior, intake, duplicate=sum(r["snapshot_id"] == a.snapshot_id for r in rows) > 1)
        if not verified["contents_verified"]:
            refuse(505 if verified["exit"] == 8 else 506, "partial_capture_unverified", verified["exit"],
                   snapshot_id=a.snapshot_id, problems=verified["problems"])
        retained = {f["path"]: f for f in prior["files"]}
    replay = prior is not None and prior.get("status") == "Captured"
    stamp = (a.utc or utcnow()).replace(":", "")
    log_path = (os.path.join(a.evidence, "supplementary", stamp, "capture.jsonl") if prior
                else os.path.join(a.evidence, "capture.jsonl"))
    log = Log(log_path)
    started = a.utc or utcnow()
    common = {"snapshot_id": a.snapshot_id, "source_id": a.source_id}
    log.write(event="capture_start", **common, index_url=a.index_url, terms_url=a.terms_url, mirror_url=a.mirror_url,
              intake="file://" + intake, budget=bud, tools=tools, replay_of_captured_row=replay, prior_status=prior and prior.get("status"))

    if a.resume:
        index_hex = prior["index_snapshot"][7:]
        with open(blob_path(intake, index_hex), "rb") as fh:
            page = fh.read()
        meta = {"final_url": prior.get("index_base", a.index_url)}
    else:
        meta, page = fetch(a.index_url)
    if page is None:
        mmeta = fetch(a.mirror_url)[0] if a.mirror_url else {}
        log.write(event="source_gone", **common, url=a.index_url, **meta, mirror=a.mirror_url,
                  mirror_http_status=mmeta.get("http_status"), note="the mirror is a successor portal; nothing is substituted")
        if prior is None:
            row = {"snapshot_id": a.snapshot_id, "source_ids": [a.source_id], "url": a.index_url, "retrieved_utc": started,
                   "status": "SourceGone", "missing": [a.index_url], "mirror": a.mirror_url or "", "index_count": 0,
                   "file_count": 0, "byte_total": 0, "manifest": manifest_digest([]), "terms_url": a.terms_url,
                   "terms_snapshot": "", "rights_link": a.rights_link, "intake": "file://" + intake, "stores": [],
                   "budget": bud, "tools": tools, "files": [],
                   "parts": [{"part": a.source_id, "manifest": manifest_digest([]), "terms_snapshot": "", "status": "SourceGone"}]}
            publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
        print(json.dumps({"status": "SourceGone", "url": a.index_url, **meta, "log": log_path}, sort_keys=True))
        return 5

    if not a.resume:
        index_hex = store(intake, page)
    index_base = meta.get("final_url") or a.index_url
    links = index_links(page, index_base)
    log.write(event="index_reused" if a.resume else "index", **common, url=a.index_url, **meta, byte_len=len(page), blake3=index_hex, index_count=len(links))
    if a.resume:
        terms_hex = prior["terms_snapshot"][7:]
        log.write(event="terms_reused", **common, url=a.terms_url, blake3=terms_hex, rights_link=a.rights_link)
        pending = [u for u in links if path_of(u) not in retained]
        if (set(pending) != set(prior["missing"]) or len(pending) + len(retained) != len(links)
                or len(retained) != len(prior["files"])):
            refuse(902, "registry_load_rejected", 5, reason="frozen index and Partial gap list disagree")
        log.write(event="resume_verified", **common, prior_manifest=prior["manifest"], retained=len(retained),
                  pending=len(pending))
    else:
        pending = links
        tmeta, terms = fetch(a.terms_url)
        terms_hex = store(intake, terms) if terms is not None else ""
        log.write(event="terms" if terms is not None else "source_gone", **common, url=a.terms_url, **tmeta,
                  byte_len=len(terms) if terms is not None else None, blake3=terms_hex or None, rights_link=a.rights_link)

    def one(u):
        if time.monotonic() > stop_at:
            return u, {"http_status": None, "error": "wall_budget_exhausted", "attempts": 0}, None
        m, data = fetch(u)
        if data is None:
            return u, m, None
        why = served_type(u, data[:1024])
        if why:
            return u, dict(m, error=f"served_type_mismatch: {why}"), None
        time.sleep(a.delay)
        return u, m, (store(intake, data), len(data))

    files, missing = list(retained.values()), []
    with cf.ThreadPoolExecutor(max_workers=max(1, bud["cores"])) as ex:
        for n, (u, m, got) in enumerate(ex.map(one, pending), 1):
            if got:
                entry = {"path": path_of(u), "byte_len": got[1], "blake3": got[0], "part": a.source_id}
                if a.resume:
                    entry["retrieved_utc"] = utcnow()
                files.append(entry)
                log.write(event="fetched", **common, url=u, **m, byte_len=got[1], blake3=got[0],
                          intake_locator=f"blake3/{got[0][:2]}/{got[0]}")
            else:
                missing.append(u)
                log.write(event="object_unfetched", **common, url=u, **m)
            if n % 500 == 0:
                print(f"progress {n}/{len(links)} fetched={len(files)} missing={len(missing)}", file=sys.stderr, flush=True)
    if missing and a.mirror_url:
        mmeta = fetch(a.mirror_url)[0]
        for u in missing:
            log.write(event="source_gone", **common, url=u, mirror=a.mirror_url, mirror_http_status=mmeta.get("http_status"),
                      note="the successor portal does not host the published files; nothing is substituted")
    if not terms_hex:
        missing.append(a.terms_url)
    status = "Captured" if not missing else "Partial"
    if a.resume and len(files) == len(retained):
        log.write(event="resume_no_progress", **common, missing=missing)
        print(json.dumps({"status": "Partial", "manifest": prior["manifest"], "row_rewritten": False,
                          "missing": len(missing), "log": log_path}, sort_keys=True))
        return 5
    md = manifest_digest(files)
    write_text_atomic(os.path.join(intake, "manifests", f"{a.snapshot_id}.{md[7:]}.txt"), canonical_manifest(files))
    log.write(event="count", **common, index_count=len(links), captured=len(files), missing=len(missing))

    if replay:
        old = {(f["path"], f["blake3"]) for f in prior["files"]}
        new = {(f["path"], f["blake3"]) for f in files}
        added, gone = sorted(new - old), sorted(old - new)
        terms_changed = ("blake3:" + terms_hex if terms_hex else "") != prior.get("terms_snapshot")
        sup = os.path.dirname(log_path)
        write_text_atomic(os.path.join(sup, "manifest.txt"), canonical_manifest(files))
        write_text_atomic(os.path.join(sup, "manifest.blake3"), f"{md}  {a.snapshot_id}-supplementary  files={len(files)}\n")
        same = status == "Captured" and not added and not gone and not terms_changed and md == prior["manifest"]
        log.write(event="replay_compare", **common, same=same, manifest=md, committed=prior["manifest"],
                  added_or_changed=[p for p, _ in added], no_longer_offered=[p for p, _ in gone], terms_changed=terms_changed)
        print(json.dumps({"replay": True, "same": same, "manifest": md, "committed": prior["manifest"],
                          "added_or_changed": len(added), "no_longer_offered": len(gone), "terms_changed": terms_changed,
                          "row_rewritten": False, "log": log_path}, sort_keys=True))
        return 0 if same else 8

    row = {"snapshot_id": a.snapshot_id, "source_ids": [a.source_id], "url": a.index_url, "retrieved_utc": started,
           "status": status, "missing": sorted(missing), "index_snapshot": "blake3:" + index_hex, "index_base": index_base,
           "index_count": len(links), "file_count": len(files), "byte_total": sum(f["byte_len"] for f in files),
           "manifest": md, "terms_url": a.terms_url, "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
           "rights_link": a.rights_link, "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools,
           "files": files, "parts": [{"part": a.source_id, "manifest": md,
                                      "terms_snapshot": ("blake3:" + terms_hex) if terms_hex else "",
                                      "status": status, "missing": sorted(missing)}]}
    if a.resume:
        row.update(retrieved_utc=prior["retrieved_utc"], repaired_utc=utcnow(), prior_manifest=prior["manifest"])
    if prior is not None:  # a Partial or SourceGone row may be completed; a Captured row never reaches here
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
    write_text_atomic(os.path.join(a.evidence, "manifest.blake3"),
                      f"{md}  {a.snapshot_id}  files={len(files)}  bytes={row['byte_total']}  status={status}\n")
    log.write(event="capture_end", **common, status=status, manifest=md, files=len(files), bytes=row["byte_total"],
              missing=sorted(missing))
    print(json.dumps({"status": status, "manifest": md, "index_count": len(links), "files": len(files),
                      "bytes": row["byte_total"], "missing": len(missing), "log": log_path}, sort_keys=True))
    return 0 if status == "Captured" else 5


# ── check: the archive manifest evidence check ──────────────────────────────────────────────────────────────────
def inspect_snapshot(r, intake, *, duplicate=False, committed_path=None, today=None, escalate_on=None):
    problems = []  # (exit_code, text)
    if duplicate:
        problems.append((5, f"902 registry_load_rejected: a second {r['snapshot_id']} row"))
    files = r.get("files", [])
    parts = {p["part"]: p for p in r.get("parts", [])}
    part_intakes = {}

    def intake_of(part):
        """A part may hold its bytes in its own store (WK0-02's quarantine-only FOIA part); else the row's intake."""
        loc = (parts.get(part) or {}).get("intake")
        if not loc:
            return intake
        if loc not in part_intakes:
            part_intakes[loc] = valid_intake(loc[len("file://"):] if loc.startswith("file://") else loc, create=False)
        return part_intakes[loc]
    if not r.get("terms_snapshot"):
        problems.append((5, "terms_snapshot missing"))
    if not r.get("rights_link"):
        problems.append((5, "rights link missing"))
    if not parts:
        problems.append((5, "902 registry_load_rejected: no parts"))
    for f in files:
        if f.get("part") not in parts:
            problems.append((5, f"902 registry_load_rejected: file part {f.get('part')!r} not in parts: {f['path']}"))
            break
    if len(parts) != len(r.get("parts", [])):
        problems.append((5, "902 registry_load_rejected: duplicate part"))
    if r.get("status") not in ("Captured", "Partial", "SourceGone"):
        problems.append((5, f"902 registry_load_rejected: unknown status {r.get('status')!r}"))
    if r.get("status") == "Captured" and any(p.get("status") != "Captured" for p in parts.values()):
        problems.append((5, "902 registry_load_rejected: row status Captured disagrees with its parts"))
    md = manifest_digest(files)
    if md != r.get("manifest"):
        problems.append((8, f"505 digest_mismatch: canonical manifest {md} != committed {r.get('manifest')}"))
    grouped = {name: [] for name in parts}
    for f in files:
        if f["part"] in grouped:
            grouped[f["part"]].append(f)
    for name, p in parts.items():
        pf = grouped[name]
        part_digest = md if len(pf) == len(files) else manifest_digest(pf)
        if p.get("manifest") != part_digest:
            problems.append((8, f"505 digest_mismatch: part {name} manifest"))
        if "file_count" in p and p["file_count"] != len(pf):
            problems.append((5, f"part {name} file_count differs from its manifest"))
        if "byte_total" in p and p["byte_total"] != sum(f["byte_len"] for f in pf):
            problems.append((5, f"part {name} byte_total differs from its manifest"))
    if r.get("byte_total") != sum(f["byte_len"] for f in files):
        problems.append((5, "byte_total differs from the manifest"))
    if committed_path and os.path.exists(committed_path):
        committed = open(committed_path, encoding="utf-8").read().split()[0]
        if committed != r.get("manifest"):
            problems.append((8, f"505 digest_mismatch: evidence digest {committed} != row {r.get('manifest')}"))
    # count reconciliation against the archived index (the page itself, or a crawl's frozen denominator)
    idx = r.get("index_snapshot", "")[7:]
    index_count = None
    gen = int(r.get("generated_count", 0))
    if idx and r.get("index_kind") == "crawl":
        ip = blob_path(intake, idx)
        if not os.path.isfile(ip):
            problems.append((5, "506: archived denominator missing from the intake"))
        elif b3_files([ip]).get(ip) != idx:
            problems.append((8, "505 digest_mismatch: archived denominator"))
        else:
            with open(ip, encoding="utf-8") as fh:
                den = json.load(fh)["investigations"]
            index_count = len(den)
            have = {f["path"] for f in files}
            lost = [d["url"] for d in den if path_of(d["url"]) not in have and d["url"] not in r.get("missing", [])]
            if lost:
                problems.append((5, f"denominator shrank: {len(lost)} frozen investigation(s) neither captured nor named missing, first {lost[0]}"))
            if index_count != r.get("investigations"):
                problems.append((5, f"denominator {index_count} != recorded investigations {r.get('investigations')}"))
    elif idx and r.get("index_kind") == "explicit":
        # an explicit object list written at capture (WK0-08): every listed object is captured or named missing
        ip = blob_path(intake, idx)
        if not os.path.isfile(ip):
            problems.append((5, "506: archived object index missing from the intake"))
        elif b3_files([ip]).get(ip) != idx:
            problems.append((8, "505 digest_mismatch: archived object index"))
        else:
            with open(ip, encoding="utf-8") as fh:
                listed = json.load(fh)["objects"]
            index_count = len(listed)
            have = {f["path"] for f in files}
            lost = [o["url"] for o in listed if path_of(o["url"]) not in have and o["url"] not in r.get("missing", [])]
            if lost:
                problems.append((5, f"index shrank: {len(lost)} listed object(s) neither captured nor named missing, first {lost[0]}"))
            if index_count != r.get("index_count"):
                problems.append((5, f"index count {index_count} re-derived != recorded {r.get('index_count')}"))
    elif idx:
        ip = blob_path(intake, idx)
        if not os.path.isfile(ip):
            problems.append((5, "506: archived index page missing from the intake"))
        elif b3_files([ip]).get(ip) != idx:
            problems.append((8, "505 digest_mismatch: archived index page"))
        else:
            with open(ip, "rb") as fh:
                links = index_links(fh.read(), r.get("index_base", r["url"]))
            index_count = len(links)
            have = {f["path"] for f in files}
            missing = set(r.get("missing", []))
            lost = [u for u in links if path_of(u) not in have and u not in missing]
            if lost:
                problems.append((5, f"index: {len(lost)} listed object(s) neither captured nor named missing, first {lost[0]}"))
            if index_count != r.get("index_count"):
                problems.append((5, f"index count {index_count} re-derived != recorded {r.get('index_count')}"))
    elif r.get("status") != "SourceGone":
        problems.append((5, "index_snapshot missing"))
    if len(files) != r.get("file_count"):
        problems.append((5, f"file_count {r.get('file_count')} != files listed {len(files)}"))
    # a named gap (WK0-08's missing Region category or failed resolution) is in `missing` but is not an object
    expected = (r.get("index_count", 0) + (1 if r.get("terms_url") in r.get("missing", []) else 0)
                + sum(1 for m in r.get("missing", []) if m.startswith(NAMED_GAPS)))
    if r.get("status") != "SourceGone" and len(files) - gen + len(r.get("missing", [])) != expected:
        problems.append((5, f"accounting: {len(files)} files + {len(r.get('missing', []))} missing != index {r.get('index_count')}"))
    if r.get("status") == "Captured" and (r.get("missing") or len(files) - gen != r.get("index_count")):
        problems.append((5, "row says Captured with a short count; never labelled complete"))
    # re-hash every object, the terms page included
    want = {blob_path(intake_of(f["part"]), f["blake3"]): f["path"] for f in files}
    if r.get("terms_snapshot"):
        want[blob_path(intake, r["terms_snapshot"][7:])] = "terms_snapshot"
    if r.get("table_inventory"):
        want[blob_path(intake, r["table_inventory"][7:])] = "table_inventory"
    for name, p in parts.items():
        if p.get("terms_snapshot") and p["terms_snapshot"] != r.get("terms_snapshot"):
            want[blob_path(intake_of(name), p["terms_snapshot"][7:])] = f"terms_snapshot of part {name}"
    got = b3_files(list(want))
    mism = [want[p] for p in want if p in got and got[p] != os.path.basename(p)]
    gone = [want[p] for p in want if p not in got]
    if mism:
        problems.append((8, f"505 digest_mismatch: {len(mism)} object(s), first {mism[0]}"))
    if gone:
        problems.append((5, f"506: {len(gone)} object(s) missing from the intake, first {gone[0]}"))
    # substitution: the archived bytes are what each name says (an HTML app shell served 200 for a .csv is not the csv)
    typed = 0
    for f in files:
        bp = blob_path(intake_of(f["part"]), f["blake3"])
        if os.path.isfile(bp):
            with open(bp, "rb") as fh:
                actual_len = os.fstat(fh.fileno()).st_size
                if actual_len != f["byte_len"]:
                    problems.append((8, f"505 digest_mismatch: {f['path']} byte_len {f['byte_len']} != archived {actual_len}"))
                why = served_type(f["path"], fh.read(1024))
            typed += 1
            if why:
                problems.append((5, f"served_type_mismatch: {f['path']}: {why}"))
    # calendar contract
    contents_verified = not problems
    if r.get("status") in ("Partial", "SourceGone"):
        problems.append((5, f"status {r.get('status')}: missing {len(r.get('missing', []))} object(s)"))
    today = today or dt.date.today().isoformat()
    esc = os.path.join(os.path.dirname(committed_path) if committed_path else ".", "escalation.json")
    if escalate_on and today >= escalate_on and r.get("status") != "Captured" and not os.path.exists(esc):
        problems.append((5, f"calendar: {today} >= {escalate_on} with gaps and no escalation record"))
    code = max([c for c, _ in problems], default=0)
    return {"check": "archive manifest evidence check", "snapshot_id": r["snapshot_id"], "row_status": r.get("status"),
           "files": len(files), "bytes": sum(f["byte_len"] for f in files), "index_count": r.get("index_count"),
           "objects_type_verified": typed,
           "index_count_rederived": index_count, "manifest": md, "objects_rehashed": len(got),
           # §66.3 arm 00a: Captured, or SourceGone plus the mirror tried, with no integrity problem
           "arm_00a": "pass" if code == 0 or (r.get("status") == "SourceGone" and r.get("mirror")
                                              and code < 8) else "fail",
           "arm_00b_gap": len(r.get("stores", [])) < 2,
           "contents_verified": contents_verified, "problems": [t for _, t in problems], "exit": code}


def cmd_check(a):
    intake = valid_intake(a.intake, create=False)
    matches = [r for r in load_registry(a.registry) if r["snapshot_id"] == a.snapshot_id]
    if not matches:
        refuse(506, "snapshot_row_missing", 5, snapshot_id=a.snapshot_id)
    out = inspect_snapshot(matches[0], intake, duplicate=len(matches) > 1, committed_path=a.committed,
                           today=a.today, escalate_on=a.escalate_on)
    text = json.dumps(out, sort_keys=True, indent=1) + "\n"
    if a.output:
        write_text_atomic(a.output, text)
    print(text, end="")
    print(f"output blake3:{b3_bytes(text.encode())}", file=sys.stderr)
    return out["exit"]


def cmd_escalate(a):
    r = next((x for x in load_registry(a.registry) if x["snapshot_id"] == a.snapshot_id), None)
    if r is None:
        refuse(506, "snapshot_row_missing", 5, snapshot_id=a.snapshot_id)
    tried = {}
    log = os.path.join(a.evidence, "capture.jsonl")
    if os.path.exists(log):
        for line in open(log, encoding="utf-8"):
            e = json.loads(line)
            if e.get("event") in ("object_unfetched", "source_gone"):
                tried.setdefault(e["url"], []).append({k: e.get(k) for k in ("http_status", "error", "mirror", "mirror_http_status")})
    rec = {"to_role": "owner", "snapshot_id": a.snapshot_id, "status": r.get("status"), "deadline": a.deadline,
           "gap_list": [{"url": u, "attempts": tried.get(u, [])} for u in r.get("missing", [])], "written_utc": utcnow()}
    write_text_atomic(os.path.join(a.evidence, "escalation.json"), json.dumps(rec, indent=1, sort_keys=True) + "\n")
    print(json.dumps({"escalation": os.path.join(a.evidence, "escalation.json"), "gaps": len(rec["gap_list"])}))
    return 0


def cmd_merge(a):
    """Move the rows a capture wrote to a side registry (a run beside another capture, which would otherwise race on
    the main registry) into the main registry. A Captured row there is never rewritten; Partial or SourceGone is
    superseded. Every other row is carried over unchanged, and each merged row is parsed back."""
    incoming = load_registry(a.source)
    ids = [r["snapshot_id"] for r in incoming]
    if not incoming or len(set(ids)) != len(ids):
        refuse(902, "registry_load_rejected", 2, source=a.source, reason="no rows, or a snapshot id twice")
    target = load_registry(a.registry)
    prior = {r["snapshot_id"]: r for r in target}
    for r in incoming:
        old = prior.get(r["snapshot_id"])
        if old is not None and old.get("status") == "Captured":
            refuse(902, "captured_row_never_rewritten", 2, snapshot_id=r["snapshot_id"])
    kept = publish_snapshots(a.registry, incoming, {sid: prior.get(sid) for sid in ids})
    back = {r["snapshot_id"]: r for r in load_registry(a.registry)}
    bad = [i for i, r in zip(ids, incoming) if back.get(i, {}).get("manifest") != r.get("manifest")]
    print(json.dumps({"merged": ids, "superseded": [i for i in ids if i in prior], "carried_over": kept,
                      "parse_back_mismatch": bad}, sort_keys=True))
    return 8 if bad else 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("capture")
    for k in ("--snapshot-id", "--source-id", "--index-url", "--terms-url", "--rights-link", "--intake", "--registry", "--evidence"):
        c.add_argument(k, required=True)
    c.add_argument("--mirror-url", default="")
    c.add_argument("--resume", action="store_true", help="verify the frozen Partial capture and retry its missing files")
    c.add_argument("--cores")
    c.add_argument("--mem-gb")
    c.add_argument("--wall-min")
    c.add_argument("--delay", type=float, default=0.05, help="pause per object per worker, to be polite to the publisher")
    c.add_argument("--utc", help=argparse.SUPPRESS)  # fixed timestamp for test fixtures only
    k = sub.add_parser("check")
    for x in ("--snapshot-id", "--intake", "--registry"):
        k.add_argument(x, required=True)
    k.add_argument("--committed", help="evidence manifest.blake3 holding the committed digest")
    k.add_argument("--escalate-on", default="", help="ISO date after which a gap needs an escalation record")
    k.add_argument("--today", default="")
    k.add_argument("--output")
    e = sub.add_parser("escalate")
    for x in ("--snapshot-id", "--registry", "--evidence", "--deadline"):
        e.add_argument(x, required=True)
    m = sub.add_parser("merge", help="move rows from a side registry into the main one")
    m.add_argument("--source", required=True, help="the side registry a capture wrote")
    m.add_argument("--registry", required=True, help="the main registry")
    a = p.parse_args(argv)
    try:
        return {"capture": cmd_capture, "check": cmd_check, "escalate": cmd_escalate, "merge": cmd_merge}[a.cmd](a)
    except Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
