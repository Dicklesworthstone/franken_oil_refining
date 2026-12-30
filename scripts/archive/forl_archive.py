#!/usr/bin/env python3
"""FORL WK0 archive tool (plan §49.7, §66.3 G-DATA-SNAP-00 arm 00a, §72.2 rule 9; first used by bead BD-003).

Subcommands:
  capture   fetch a corpus index page, its terms page and every file the index offers into a content-addressed
            intake, write receipts to evidence JSONL, and write the corpus's row in registries/archive_snapshots.toml;
  capture --resume  verify retained files against the frozen HTML index and retry missing files or terms.
            Recovered files and newly retrieved terms carry their own retrieval time.
  check     the "archive manifest evidence check": re-derive the index count from the archived index page, recompute
            the canonical manifest digest, re-hash every intake object, and check the row's status rules;
  escalate  write the owner escalation record (role only) with the gap list for a row that is not Captured;
  stores    check the registry's [designation] (bead BD-002): the archive intake and the counted durable stores of
            arm 00b, under the OPEN-DATA-03 ruling or its fail-closed default (two independent, operator-owned,
            non-scratch stores on different media, one off-site);
  dryrun    copy one small file into every counted store, read it back and re-hash it (BD-002's dry run). Every
            store must be mounted; it refuses before copying if the designation does not pass `stores`.
  copy      copy every WK0 row from its intake into each counted durable store and re-hash it there (BD-289, the
            "durable copies evidence check"): staged, verified, published without replacement; `tu` rows and parts
            into each store's owner-only quarantine subtree; only `stores` is appended in the registry, and a receipt
            per store records the copy machine's identity digest for BD-038. `--rehash-only` re-hashes and copies nothing.
  record    the G-DATA-SNAP-00 arm 00a record (BD-013, "the G-DATA-SNAP-00 evidence check"): all ten rows through
            `check`, one row per WK0 #, at least two counted stores per row (BD-289's copies), no archived byte in a
            file git tracks; then the two counts (accounted for, archived outside git) with denominators, the
            SOURCE_GONE, Partial and lost lists, the EP 724 deadline line, the verdict (Pass, or Fail under the
            scoped disposition "SOURCE_GONE plus mirror; never fabricate") and the GateRunRef. It appends the record
            and logs and writes the generated view; a refusal writes nothing and prints the census with each problem.

Standalone on purpose: the workspace and `xtask` do not exist on day one. It needs Python 3.11+ (stdlib only) and
the `b3sum` CLI for BLAKE3; both versions are recorded in every capture.

Exit codes: 0 pass | 2 refused before any work (919 job_budget_undeclared, or a scratch or temporary intake) |
5 incomplete (SourceGone, Partial, a missing blob, a count mismatch, a missing terms snapshot or rights link, or a
missing escalation record; or a store designation refused with 506 `scratch_store_designated` or
`store_designation_insufficient`, or 902 for a malformed one; in `record`, a missing or second WK0 row; in `copy`, a
missing row, a file missing from a store, or a store that cannot hold the quarantine boundary) | 8 integrity (505
digest_mismatch, or a replay whose objects differ from the committed row; in `record`, a corpus with fewer than two
counted copies, an archived byte in a tracked file, or a planted control that passed; in `copy`, an intake or store
object that does not re-hash to the committed entry, which is never overwritten).

Rules kept from the plan: no bytes in git (the repository keeps URL, UTC and BLAKE3 locators only); a scratch path is
never the intake (DR-X1-18); a dead URL is logged SOURCE_GONE with the mirror tried and nothing is substituted; the row
is Captured only when every indexed object is present and re-hashes equal; a Captured row is never rewritten. A file
the publisher no longer serves counts as SourceGone when a second client confirmed it (ADR-030, ruling E;
`second_client.py`): the row stays Partial and keeps the file in `missing`, and `gone_record` names the proof.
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
DESIGNATION_COMMENT = (
    "# [designation]: the archive intake and the counted durable stores of arm 00b (BD-002; OPEN-DATA-03, alias\n"
    "# OPEN-DEL-02). Locators are data the operator writes. `forl_archive.py stores` checks them; `dryrun` copies one\n"
    "# small file into every counted store and re-hashes it. A capture rewrites the rows and keeps this table as is."
)
DESIGNATION_KEYS = ["open_data_03", "intake", "stores"]
STORE_KEYS = ["store_id", "locator", "device_id", "media", "offsite", "owner_role", "sentinel_blake3"]
STORE_SENTINEL = ".forl-store-sentinel"  # optional: a file at a store's root whose BLAKE3 the designation records
DRYRUN_MAX_BYTES = 1 << 20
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


def scratch_hits(path):
    """The real path, and the scratch roots it lies under: $BIG_SCRATCH, $BUILD_SSD and the temporary directories."""
    real = os.path.realpath(path)
    hits = [v for v in ("BIG_SCRATCH", "BUILD_SSD") if os.environ.get(v) and _under(real, os.environ[v])]
    hits += [t for t in sorted({tempfile.gettempdir(), "/tmp", "/private/tmp", "/var/folders", "/private/var/folders"})
             if _under(real, t)]
    return real, hits


def valid_intake(path, create):
    real, hits = scratch_hits(path)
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


def dump_designation(d):
    out = [DESIGNATION_COMMENT, "[designation]"]
    for k in DESIGNATION_KEYS + sorted(k for k in d if k not in DESIGNATION_KEYS):
        if d.get(k) is None:
            continue
        if k == "stores" and isinstance(d[k], list):
            out += ["stores = ["] + [f"  {tstr(x)}," for x in d[k]] + ["]"]
        else:
            out.append(f"{k} = {tstr(d[k])}")
    return out + [""]


def store_file_retrievals(row):
    """Keep file entries within the four-field registry schema; capture metadata belongs on the row."""
    times = {r["path"]: r["retrieved_utc"] for r in row.get("file_retrievals", [])}
    files = []
    for entry in row.get("files", []):
        if "retrieved_utc" in entry:
            entry = dict(entry)
            times[entry["path"]] = entry.pop("retrieved_utc")
        files.append(entry)
    if not times:
        return row
    return dict(row, files=files, file_retrievals=[{"path": path, "retrieved_utc": times[path]} for path in sorted(times)])


def dump_registry(rows, designation=None):
    out = [REGISTRY_HEADER] + (dump_designation(designation) if designation is not None else [])
    for r in sorted(rows, key=lambda r: r["snapshot_id"]):
        if "file_retrievals" in r:
            r = store_file_retrievals(r)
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
        rows = tomllib.load(fh).get("snapshot", [])
    for row in rows:
        if row.get("file_retrievals"):
            times = {r["path"]: r["retrieved_utc"] for r in row["file_retrievals"]}
            for entry in row.get("files", []):
                if entry["path"] in times:
                    entry.setdefault("retrieved_utc", times[entry["path"]])
    return rows


def load_designation(path):
    """The registry's [designation] table, or None. A file that does not parse refuses 902."""
    if not os.path.exists(path):
        return None
    try:
        with open(path, "rb") as fh:
            return tomllib.load(fh).get("designation")
    except tomllib.TOMLDecodeError as e:
        refuse(902, "registry_load_rejected", 5, registry=path, reason=str(e))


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
        write_text_atomic(path, dump_registry(kept + incoming, load_designation(path)))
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
        terms_missing = (not prior.get("terms_snapshot") and a.terms_url in prior.get("missing", [])
                         and not prior["parts"][0].get("terms_snapshot"))
        verified = inspect_snapshot(prior, intake, duplicate=sum(r["snapshot_id"] == a.snapshot_id for r in rows) > 1,
                                    allow_missing_terms=terms_missing)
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
        pending = [u for u in links if path_of(u) not in retained]
        gaps = pending + ([a.terms_url] if terms_missing else [])
        if (sorted(gaps) != sorted(prior["missing"]) or len(pending) + len(retained) != len(links)
                or len(retained) != len(prior["files"])):
            refuse(902, "registry_load_rejected", 5, reason="frozen index and Partial gap list disagree")
        log.write(event="resume_verified", **common, prior_manifest=prior["manifest"], retained=len(retained),
                  pending=len(pending))
    else:
        pending = links

    terms_retrieved_utc = prior.get("terms_retrieved_utc") if a.resume else None
    if a.resume and not terms_missing:
        terms_hex = prior["terms_snapshot"][7:]
        log.write(event="terms_reused", **common, url=a.terms_url, blake3=terms_hex, rights_link=a.rights_link)
    else:
        tmeta, terms = fetch(a.terms_url)
        if a.resume and terms is not None:
            terms_retrieved_utc = utcnow()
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
    if a.resume and len(files) == len(retained) and not (terms_missing and terms_hex):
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
        row = store_file_retrievals(row)
        row.update(retrieved_utc=prior["retrieved_utc"], repaired_utc=utcnow(), prior_manifest=prior["manifest"])
        if terms_retrieved_utc:
            row["terms_retrieved_utc"] = terms_retrieved_utc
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
def confirmed_gone(r, registry):
    """({url: an Internet Archive copy is held}, problems) for the row's `missing` files that a second client confirmed
    gone (ADR-030, ruling E). `gone_record` is second_client.py's output, relative to the repository root, and
    `gone_record_blake3` its digest. Without them nothing counts as gone."""
    if not r.get("gone_record"):
        return {}, []
    path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(registry))), r["gone_record"])
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError:
        return {}, [(5, f"506 input_missing_or_unreadable: gone_record {r['gone_record']}")]
    if "blake3:" + b3_bytes(data) != r.get("gone_record_blake3"):
        return {}, [(8, f"505 digest_mismatch: gone_record {r['gone_record']}")]
    rows = [json.loads(line) for line in data.decode("utf-8").splitlines() if line.strip()]
    return {x["url"]: bool(x["internet_archive"]["copy"]) for x in rows
            if x["source_gone"] is True and x["url"] in r.get("missing", [])}, []


def inspect_snapshot(r, intake, *, duplicate=False, committed_path=None, today=None, escalate_on=None,
                     allow_missing_terms=False, registry=None):
    confirmed, problems = confirmed_gone(r, registry) if registry else ({}, [])  # problems: (exit_code, text)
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
    if not r.get("terms_snapshot") and not allow_missing_terms:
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
    explained = r.get("status") == "Partial" and bool(confirmed) and set(confirmed) == set(r["missing"])
    if r.get("status") in ("Partial", "SourceGone") and not explained:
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
           "source_gone_files": sorted(confirmed), "source_gone_files_with_mirror": sum(confirmed.values()),
           "contents_verified": contents_verified, "problems": [t for _, t in problems], "exit": code}


def cmd_check(a):
    intake = valid_intake(a.intake, create=False)
    matches = [r for r in load_registry(a.registry) if r["snapshot_id"] == a.snapshot_id]
    if not matches:
        refuse(506, "snapshot_row_missing", 5, snapshot_id=a.snapshot_id)
    out = inspect_snapshot(matches[0], intake, duplicate=len(matches) > 1, committed_path=a.committed,
                           today=a.today, escalate_on=a.escalate_on, registry=a.registry)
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


# ── store designation and dry run (BD-002) ──────────────────────────────────────────────────────────────────────
def locator_path(loc):
    """The local path of a file:// locator with an absolute path, else None."""
    if not isinstance(loc, str):
        return None
    u = urllib.parse.urlsplit(loc)
    if u.scheme != "file" or u.netloc not in ("", "localhost") or not u.path.startswith("/"):
        return None
    return urllib.parse.unquote(u.path)


def check_designation(d):
    """Check a [designation] table. Returns (report, problems); each problem is (code, subcase, detail).

    902 registry_load_rejected: the table is missing or malformed. 506 scratch_store_designated: the intake or a
    counted store lies under scratch storage. 506 store_designation_insufficient: fewer than two counted stores, two on
    one device (by label, or by one filesystem when both are mounted here), all on one medium, none off-site, or one
    not operator-owned. 505 digest_mismatch: a mounted store's sentinel file does not match its recorded BLAKE3.
    """
    rej, scr, ins = (902, "registry_load_rejected"), (506, "scratch_store_designated"), \
        (506, "store_designation_insufficient")
    problems, report = [], {"open_data_03": None, "intake": None, "stores": []}
    if not isinstance(d, dict):
        return report, [(*rej, "the registry has no [designation] table")]
    od = d.get("open_data_03")
    report["open_data_03"] = od
    if not isinstance(od, dict) or od.get("status") not in ("default", "ruled"):
        problems.append((*rej, 'open_data_03.status must be "default" (the fail-closed default) or "ruled"'))
    elif not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(od.get("decide_by", ""))):
        problems.append((*rej, "open_data_03.decide_by must be a YYYY-MM-DD date"))
    elif od["status"] == "ruled" and not (isinstance(od.get("adr"), str) and od["adr"].strip()):
        problems.append((*rej, "a ruled OPEN-DATA-03 names its ADR in open_data_03.adr"))
    ip = locator_path(d.get("intake"))
    if ip is None:
        problems.append((*rej, "intake must be a file:// locator with an absolute path"))
    else:
        real, hits = scratch_hits(ip)
        report["intake"] = {"locator": d["intake"], "reachable": os.path.isdir(real)}
        if hits:
            problems.append((*scr, f"the intake {d['intake']} lies under scratch storage ({', '.join(hits)})"))
    stores = d.get("stores")
    if not isinstance(stores, list) or not all(isinstance(x, dict) for x in stores):
        problems.append((*rej, "stores must be a list of store tables"))
        stores = []
    ids = [x.get("store_id") for x in stores]
    if not all(isinstance(i, str) and i.strip() for i in ids) or len(set(ids)) != len(ids):
        problems.append((*rej, "every store needs its own non-empty store_id"))
    devices = {}
    for x in stores:
        sid = x.get("store_id")
        unknown = sorted(k for k in x if k not in STORE_KEYS)
        if unknown:
            problems.append((*rej, f"store {sid}: unknown keys {unknown}"))
        if (not all(isinstance(x.get(k), str) and x[k].strip() for k in ("locator", "device_id", "media", "owner_role"))
                or not isinstance(x.get("offsite"), bool)):
            problems.append((*rej, f"store {sid}: needs locator, device_id, media and owner_role (text) and offsite "
                                   "(true or false)"))
            continue
        e = {"store_id": sid, "locator": x["locator"], "device_id": x["device_id"].strip(),
             "media": x["media"].strip().lower(), "offsite": x["offsite"], "owner_role": x["owner_role"].strip(),
             "reachable": False}
        p = locator_path(x["locator"])
        if p is None:
            problems.append((*rej, f"store {sid}: locator must be file:// with an absolute path (mount a remote store "
                                   "and designate its mount path)"))
        else:
            real, hits = scratch_hits(p)
            if hits:
                problems.append((*scr, f"store {sid} ({x['locator']}) lies under scratch storage ({', '.join(hits)})"))
            if os.path.isdir(real):
                e["reachable"] = True
                devices.setdefault(os.stat(real).st_dev, []).append(sid)
                want = x.get("sentinel_blake3")
                if want is not None:
                    want = str(want).removeprefix("blake3:")
                    sp = os.path.join(real, STORE_SENTINEL)
                    got = b3_files([sp]).get(sp)
                    e["sentinel"] = "match" if got == want else ("missing" if got is None else "mismatch")
                    if got != want:
                        problems.append((505, "digest_mismatch", f"store {sid}: {STORE_SENTINEL} is {e['sentinel']}; "
                                         "the mounted path is not the designated device"))
        report["stores"].append(e)
    ok = report["stores"]
    if len(ok) < 2:
        problems.append((*ins, f"{len(ok)} counted store(s) designated; at least two independent stores are needed"))
    else:
        if len({e["device_id"] for e in ok}) < len(ok):
            problems.append((*ins, "two counted stores name the same device_id; each must be its own device"))
        if len({e["media"] for e in ok}) < 2:
            problems.append((*ins, f"every counted store is on one medium ({ok[0]['media']}); two media are needed"))
        if not any(e["offsite"] for e in ok):
            problems.append((*ins, "no counted store is off-site"))
        others = [e["store_id"] for e in ok if e["owner_role"] != "operator"]
        if others:
            problems.append((*ins, f"not operator-owned: {', '.join(others)}"))
        for same in (v for v in devices.values() if len(v) > 1):
            problems.append((*ins, f"stores {', '.join(same)} are mounted on one filesystem here, so they share a device "
                                   "whatever their labels say"))
    return report, problems


def designation_result(report, problems):
    """The report as printed, the exit code, and the primary refusal (902 first, then 505, then 506 scratch)."""
    out = {"designation_ok": not problems, **report,
           "problems": [{"code": c, "subcase": k, "detail": t} for c, k, t in problems]}
    if not problems:
        return out, 0
    rank = {"registry_load_rejected": 0, "digest_mismatch": 1, "scratch_store_designated": 2}
    code, name, _ = min(problems, key=lambda q: rank.get(q[1], 3))
    out.update(refused=True, code=code, name=name)
    if code == 506:
        out["fix"] = {"kind": "SupplyInput", "field": "store_locator"}
    return out, 8 if any(c == 505 for c, _, _ in problems) else 5


def emit(out, output):
    text = json.dumps(out, sort_keys=True, indent=1) + "\n"
    if output:
        write_text_atomic(output, text)
    print(text, end="")
    print(f"output blake3:{b3_bytes(text.encode())}", file=sys.stderr)


def cmd_stores(a):
    out, rc = designation_result(*check_designation(load_designation(a.registry)))
    emit(out, a.output)
    return rc


def cmd_dryrun(a):
    budget = declared_budget(a)
    d = load_designation(a.registry)
    out, rc = designation_result(*check_designation(d))
    if rc:
        emit(out, a.output)
        return rc
    absent = [e["store_id"] for e in out["stores"] if not e["reachable"]]
    if absent:
        refuse(506, "store_unreachable", 5, stores=absent, hint="mount every counted store, the off-site one "
               "included, and designate it by its mount path as a file:// locator")
    unproved = [e["store_id"] for e in out["stores"] if e.get("sentinel") != "match"]
    if unproved:  # the folder of a mount that is gone is a folder too, on the wrong disk
        refuse(506, "store_unreachable", 5, stores=unproved, hint=f"put a {STORE_SENTINEL} into each store and record its BLAKE3 "
               "as sentinel_blake3; without it nothing shows that the folder is the store")
    if not os.path.isfile(a.file):
        refuse(506, "dryrun_input_missing", 5, file=a.file)
    if os.path.getsize(a.file) > DRYRUN_MAX_BYTES:
        refuse(506, "dryrun_input_too_large", 2, file=a.file, max_bytes=DRYRUN_MAX_BYTES,
               hint="the dry run copies one small file")
    with open(a.file, "rb") as fh:
        data = fh.read()
    want = b3_bytes(data)
    paths = {x["store_id"]: locator_path(x["locator"]) for x in d["stores"]}
    results = []
    for e in out["stores"]:
        folder = os.path.join(os.path.realpath(paths[e["store_id"]]), "forl-dryrun")
        dest = os.path.join(folder, want)
        try:
            os.makedirs(folder, exist_ok=True)
            try:  # exclusive create: an existing copy is re-hashed, never overwritten
                with open(dest, "xb") as fh:
                    fh.write(data)
                    fh.flush()
                    os.fsync(fh.fileno())
                action = "written"
            except FileExistsError:
                action = "present"
            if os.name != "nt":  # make the new directory entry durable too
                dfd = os.open(folder, os.O_RDONLY)
                try:
                    os.fsync(dfd)
                finally:
                    os.close(dfd)
        except OSError as err:
            refuse(506, "store_unwritable", 5, store_id=e["store_id"], locator=e["locator"], error=str(err))
        got = b3_files([dest]).get(dest)
        results.append({"store_id": e["store_id"], "locator": e["locator"], "object": f"forl-dryrun/{want}",
                        "action": action, "bytes": os.path.getsize(dest), "blake3": got, "equal": got == want})
    res = {"dryrun_ok": all(r["equal"] for r in results), "file_blake3": want, "file_bytes": len(data),
           "stores": results, "designation": out, "budget": budget, "tools": tool_versions(), "utc": utcnow(),
           "registry_blake3": b3_files([a.registry]).get(a.registry), "tool_blake3": b3_files([__file__]).get(__file__)}
    if not res["dryrun_ok"]:
        res.update(refused=True, code=505, name="digest_mismatch")
    emit(res, a.output)
    return 0 if res["dryrun_ok"] else 8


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


# ── durable copies (BD-289; the work G-DATA-SNAP-00 arm 00b measures) ───────────────────────────────────────────
# §49.7 capture order: EP 724 first, then CSB, CEC, GHGRP, HIFLD, ICR, TRI, NEI, CESER, StatCan and the assays.
COPY_ORDER = ["WK0-10", "WK0-06", "WK0-08", "WK0-02", "WK0-05", "WK0-01", "WK0-03", "WK0-04", "WK0-07", "WK0-09"]
CAPTURE_BEAD = {"WK0-01": "BD-004", "WK0-02": "BD-005", "WK0-03": "BD-006", "WK0-04": "BD-007", "WK0-05": "BD-008",
                "WK0-06": "BD-009", "WK0-07": "BD-010", "WK0-08": "BD-011", "WK0-09": "BD-012", "WK0-10": "BD-003"}
MACHINE_TAG = "forl.archive.machine.v1"  # `xtask archive verify` (BD-038) compares identity digests under this tag
QUARANTINE_DIR = "quarantine"  # a store's subtree for `tu` rows and parts, owner-only (§49.3 rule 2; X2 #51)
STAGING_DIR = ".staging"  # bytes not yet verified: never counted, never published (X2 #50)
COPY_CHUNK = 1 << 20
DIGEST_TEXT = re.compile(r"blake3:([0-9a-f]{64})")
REQUIRED_OBJECTS = ("terms_snapshot", "index_snapshot", "table_inventory")  # the row objects `check` re-hashes


def machine_digest(ident):
    """BLAKE3 over the length-prefixed tag and the identifier: forl-types' `Digest32::of(MACHINE_TAG, id)`."""
    tag, n, prefix = MACHINE_TAG.encode(), len(MACHINE_TAG), bytearray()
    while True:
        b, n = n & 0x7F, n >> 7
        prefix.append(b | 0x80 if n else b)
        if not n:
            break
    return "blake3:" + b3_bytes(bytes(prefix) + tag + ident.encode())


def machine_identity(source):
    """The copy machine's identity digest, from a declared source (never guessed; X2 #47): the same vocabulary as
    `xtask archive verify --machine-id-source`."""
    try:
        if source == "macos-platform-uuid":
            out = subprocess.run(["ioreg", "-rd1", "-c", "IOPlatformExpertDevice"], capture_output=True, text=True,
                                 check=True).stdout
            m = re.search(r'"IOPlatformUUID"\s*=\s*"([^"]+)"', out)
            ident = m.group(1) if m else ""
        elif source == "linux-machine-id":
            with open("/etc/machine-id", encoding="utf-8") as fh:
                ident = fh.read()
        elif source.startswith("file:") and len(source) > len("file:"):
            with open(source[len("file:"):], encoding="utf-8") as fh:
                ident = fh.read()
        else:
            refuse(None, "machine_identity_source_unknown", 2, source=source,
                   hint="declare --machine-id-source macos-platform-uuid | linux-machine-id | file:PATH")
    except (OSError, subprocess.CalledProcessError) as e:
        refuse(None, "machine_identity_unreadable", 2, source=source, error=str(e))
    if not ident.strip():
        refuse(None, "machine_identity_unreadable", 2, source=source, error="the identifier is empty")
    return machine_digest(ident.strip())


def _digests_in(value):
    """Every `blake3:<hex>` text inside a value (nested tables and lists included)."""
    if isinstance(value, str):
        m = DIGEST_TEXT.fullmatch(value)
        return [m.group(1)] if m else []
    if isinstance(value, dict):
        return [h for v in value.values() for h in _digests_in(v)]
    if isinstance(value, list):
        return [h for v in value for h in _digests_in(v)]
    return []


def resolve_intake(loc, default):
    """(path, problem): a row's or part's own intake locator, else the default intake."""
    if not loc:
        return default, None
    p = locator_path(loc)
    if p is None:
        return None, (5, f"902 registry_load_rejected: intake {loc!r} is not a file:// locator with an absolute path")
    real, hits = scratch_hits(p)
    if hits:
        return None, (5, f"506 scratch_store_designated: the intake {loc} lies under scratch storage ({', '.join(hits)})")
    if not os.path.isdir(real):
        return None, (5, f"506 input_missing_or_unreadable: the intake {loc} is not reachable")
    return real, None


def row_objects(r, default_intake):
    """Every content-addressed object of a row, keyed by (quarantine, hex): the files, and the metadata objects the
    capture wrote that the row or a part names by digest (terms pages, index snapshots, inventories, mirror-attempt
    logs). A digest with no object in its intake is a digest of canonical text, not an object, unless `check` requires
    it. Each object records its intake path, its recorded byte length (files only), its part and what it is, and
    whether it belongs in the quarantine subtree: every object of a row, or of a part, marked `quarantine` (FE-37)."""
    parts = {p.get("part"): p for p in r.get("parts", [])}
    row_q = r.get("quarantine") is True
    objs, problems, intakes = {}, [], {}

    def intake_of(part):
        loc = (parts.get(part) or {}).get("intake") or r.get("intake")
        if loc not in intakes:
            intakes[loc], problem = resolve_intake(loc, default_intake)
            if problem:
                problems.append(problem)
        return intakes[loc]

    def add(hexd, part, what, byte_len, required):
        src_dir = intake_of(part)
        if src_dir is None:
            return
        q = row_q or (parts.get(part) or {}).get("quarantine") is True
        src = blob_path(src_dir, hexd)
        if not os.path.isfile(src):
            if required:
                problems.append((5, f"506 input_missing_or_unreadable: {what} ({hexd}) is not in the intake"))
            return
        objs.setdefault((q, hexd), {"hex": hexd, "src": src, "byte_len": byte_len, "part": part, "what": what,
                                    "quarantine": q, "file": byte_len is not None})

    for f in r.get("files", []):
        add(f["blake3"], f["part"], f["path"], f["byte_len"], True)
    for k, v in r.items():
        if k in ("files", "parts", "manifest", "stores"):
            continue
        for h in _digests_in(v):
            add(h, None, k, None, k in REQUIRED_OBJECTS and h == (v[7:] if isinstance(v, str) else None))
    for name, p in parts.items():
        for k, v in p.items():
            if k == "manifest":
                continue
            for h in _digests_in(v):
                add(h, name, f"{k} of part {name}", None, k == "terms_snapshot" and v != r.get("terms_snapshot"))
    return objs, problems


def part_manifests(files, parts):
    """Each part's manifest under the capture tool's rule: a part holding every file shares the row manifest."""
    md, out = manifest_digest(files), {}
    for name in parts:
        pf = [f for f in files if f["part"] == name]
        out[name] = md if len(pf) == len(files) else manifest_digest(pf)
    return out


def intake_precheck(r, objs):
    """Step 1 of the copy: the committed manifest, part manifests and file count recomputed from the row's files, and
    every object re-hashed in the intake. A mismatch is 505 and the row is copied nowhere; bytes are never repaired."""
    problems, files = [], r.get("files", [])
    md = manifest_digest(files)
    if md != r.get("manifest"):
        problems.append((8, f"505 digest_mismatch: the files listed digest to {md}, not the committed manifest "
                            f"{r.get('manifest')}"))
    parts = [p.get("part") for p in r.get("parts", [])]
    committed = {p.get("part"): p.get("manifest") for p in r.get("parts", [])}
    for name, digest in part_manifests(files, parts).items():
        if committed.get(name) != digest:
            problems.append((8, f"505 digest_mismatch: part {name}'s files digest to {digest}, not its committed "
                                f"manifest {committed.get(name)}"))
    if r.get("file_count") != len(files):
        problems.append((8, f"505 digest_mismatch: file_count {r.get('file_count')} != {len(files)} files listed"))
    try:
        got = b3_files([o["src"] for o in objs.values()])
    except subprocess.CalledProcessError as e:
        return problems + [(5, f"506 input_missing_or_unreadable: the intake could not be read ({e.stderr.strip()})")]
    for o in sorted(objs.values(), key=lambda o: (o["what"], o["hex"])):
        h = got.get(o["src"])
        if h is None:
            problems.append((5, f"506 input_missing_or_unreadable: {o['what']} is not in the intake"))
        elif h != o["hex"]:
            problems.append((8, f"505 digest_mismatch: intake object {o['what']}: expected blake3 {o['hex']}, "
                                f"observed {h}"))
        elif o["byte_len"] is not None and os.path.getsize(o["src"]) != o["byte_len"]:
            problems.append((8, f"505 digest_mismatch: intake object {o['what']}: expected {o['byte_len']} bytes, "
                                f"observed {os.path.getsize(o['src'])}"))
    return problems


def _mount_options(path):
    """The mount options of the filesystem holding `path` (the longest mount point that contains it)."""
    try:
        if sys.platform == "darwin":
            out = subprocess.run(["/sbin/mount"], capture_output=True, text=True, check=True).stdout
            mounts = [(m.group(1), m.group(2).split(", ")) for m in
                      (re.match(r".+? on (.+) \((.*)\)$", line) for line in out.splitlines()) if m]
        else:
            with open("/proc/self/mounts", encoding="utf-8") as fh:
                mounts = [(f[1].replace("\\040", " "), f[3].split(",")) for f in (ln.split() for ln in fh) if len(f) > 3]
    except (OSError, subprocess.CalledProcessError):
        return None
    real = os.path.realpath(path)
    best = max((m for m in mounts if _under(real, m[0])), key=lambda m: len(m[0]), default=None)
    return best[1] if best else None


def _extended_acl(path):
    """Access-control entries on a directory beyond its mode bits: macOS ACLs (`ls -lde`), Linux POSIX ACLs."""
    if sys.platform == "darwin":
        out = subprocess.run(["/bin/ls", "-lde", path], capture_output=True, text=True).stdout.splitlines()
        return [ln.strip() for ln in out[1:] if ln.strip()]
    try:
        return [n for n in os.listxattr(path) if n.startswith("system.posix_acl")]
    except (AttributeError, OSError):
        return []


def quarantine_boundary(store_root, create):
    """None when the store's quarantine subtree can be held readable only by the identity running the copy (the
    rights-review principal under its QuarantineCapture grant); else why not. The probe sets the owner-only mode and
    reads it back. It fails a symbolic link, another filesystem mounted there, a subtree owned by another identity, a
    filesystem that keeps no modes or ignores ownership (`noowners`), and an access-control list."""
    q = os.path.join(store_root, QUARANTINE_DIR)
    if os.path.islink(q):
        return f"{QUARANTINE_DIR}/ is a symbolic link"
    if not os.path.isdir(q):
        if not create:
            return f"{QUARANTINE_DIR}/ does not exist"
        try:
            os.mkdir(q, 0o700)
        except OSError as e:
            return f"{QUARANTINE_DIR}/ cannot be created ({e.strerror})"
    try:
        if create:
            os.chmod(q, 0o700)
        st, root_st = os.lstat(q), os.stat(store_root)
    except OSError as e:
        return f"the owner-only mode cannot be set ({e.strerror})"
    if st.st_dev != root_st.st_dev:
        return f"another filesystem is mounted at {QUARANTINE_DIR}/"
    if st.st_uid != os.geteuid():
        return f"{QUARANTINE_DIR}/ is owned by another identity (uid {st.st_uid})"
    if stat.S_IMODE(st.st_mode) & 0o077:
        return f"{QUARANTINE_DIR}/ keeps mode {oct(stat.S_IMODE(st.st_mode))} after chmod 0700: the filesystem does " \
               "not enforce modes"
    opts = _mount_options(q)
    if opts is None:
        return "the mount options cannot be read, so ownership enforcement is unproven"
    if "noowners" in opts:
        return "the filesystem is mounted with ownership ignored (noowners)"
    acl = _extended_acl(q)
    if acl:
        return f"an access-control list applies to {QUARANTINE_DIR}/: {acl[0]}"
    return None


def _rename_noreplace(src, dst):
    """An atomic rename that fails with FileExistsError when `dst` exists."""
    import ctypes
    libc = ctypes.CDLL(None, use_errno=True)
    if sys.platform == "darwin":
        fn = libc.renamex_np
        fn.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
        rc = fn(os.fsencode(src), os.fsencode(dst), 0x00000004)  # RENAME_EXCL
    elif sys.platform.startswith("linux") and hasattr(libc, "renameat2"):
        fn = libc.renameat2
        fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
        rc = fn(-100, os.fsencode(src), -100, os.fsencode(dst), 1)  # AT_FDCWD, RENAME_NOREPLACE
    else:
        raise OSError(errno.ENOSYS, "no exclusive rename on this platform", dst)
    if rc != 0:
        e = ctypes.get_errno()
        raise OSError(e, os.strerror(e), dst)


def publish_no_replace(src, dst):
    """Publish a verified staging file under its final name without ever replacing an existing name: an exclusive
    rename, or where the filesystem has none, a hard link (which also refuses an existing name) whose staging name is
    then dropped (the bytes stay under the final name)."""
    try:
        _rename_noreplace(src, dst)
        return
    except FileExistsError:
        raise
    except OSError as e:
        if e.errno not in (errno.ENOTSUP, errno.EOPNOTSUPP, errno.EINVAL, errno.ENOSYS):
            raise
    os.link(src, dst)
    os.unlink(src)


def _fsync_dir(path):
    if os.name != "nt":
        fd = os.open(path, os.O_RDONLY)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)


def copy_object(sub, o):
    """Copy one object into a store subtree (X2 #50): bytes go to a uniquely named staging file on the store's own
    medium, are fsynced and verified (length and BLAKE3), and only then published under the content-addressed name
    without replacement. Returns (action, observed): copied; present (an equal object already there, not rewritten);
    differs (an object with other bytes holds the name; never overwritten); staged_differs (nothing published)."""
    final = blob_path(sub, o["hex"])
    if os.path.lexists(final):
        h = b3_files([final]).get(final)
        return ("present" if h == o["hex"] else "differs"), h
    stage_dir = os.path.join(sub, STAGING_DIR)
    os.makedirs(stage_dir, exist_ok=True)
    stage = os.path.join(stage_dir, f"{o['hex']}.{os.getpid()}.{uuid.uuid4().hex}")
    with open(o["src"], "rb") as src, open(stage, "xb") as dst:
        while chunk := src.read(COPY_CHUNK):
            dst.write(chunk)
        dst.flush()
        os.fsync(dst.fileno())
    h = b3_files([stage]).get(stage)
    if h != o["hex"] or (o["byte_len"] is not None and os.path.getsize(stage) != o["byte_len"]):
        return "staged_differs", h
    os.chmod(stage, 0o400 if o["quarantine"] else 0o444)
    os.makedirs(os.path.dirname(final), exist_ok=True)
    try:
        publish_no_replace(stage, final)
    except FileExistsError:  # published meanwhile by another run: re-hash it, never replace it
        h = b3_files([final]).get(final)
        return ("present" if h == o["hex"] else "differs"), h
    _fsync_dir(os.path.dirname(final))
    return "copied", h


def staging_left(store_root):
    """Staging files an earlier run left (an interrupted copy). They are never counted or published; the copy writes
    afresh, and the receipt lists them for the operator."""
    out = []
    for sub in (store_root, os.path.join(store_root, QUARANTINE_DIR)):
        d = os.path.join(sub, STAGING_DIR)
        if os.path.isdir(d) and not os.path.islink(d):
            out += [os.path.relpath(os.path.join(d, n), store_root) for n in sorted(os.listdir(d))]
    return out


def rehash_store(r, objs, store_id, store_root, skip_quarantine):
    """Step 4: re-hash a row's copy from the store, never from the intake. Every file's BLAKE3 and length, each part's
    manifest and the row manifest recomputed in canonical form from the observed bytes, the file count, and every
    metadata object. Returns (summary, problems): a missing file is 506, a differing one 505 naming the store, the
    snapshot and the first differing file (canonical order) with the expected and observed digests."""
    sid, files = r["snapshot_id"], r.get("files", [])
    row_q = r.get("quarantine") is True
    q_parts = {p.get("part") for p in r.get("parts", []) if p.get("quarantine") is True}

    def where(hexd, q):
        return blob_path(os.path.join(store_root, QUARANTINE_DIR) if q else store_root, hexd)
    listed = [(f, where(f["blake3"], row_q or f["part"] in q_parts)) for f in files
              if not (skip_quarantine and (row_q or f["part"] in q_parts))]
    meta = [(o, where(o["hex"], o["quarantine"])) for o in objs.values()
            if not o["file"] and not (skip_quarantine and o["quarantine"])]
    got = b3_files([p for _, p in listed] + [p for _, p in meta])
    observed, missing, differing, problems = [], [], [], []
    for f, p in sorted(listed, key=lambda t: (t[0]["path"], t[0]["blake3"])):
        h = got.get(p)
        if h is None:
            missing.append(f)
            continue
        n = os.path.getsize(p)
        observed.append({"path": f["path"], "byte_len": n, "blake3": h, "part": f["part"]})
        if h != f["blake3"] or n != f["byte_len"]:
            differing.append((f, h, n))
    md = manifest_digest(observed)
    if missing:
        f = missing[0]
        problems.append((5, f"506 input_missing_or_unreadable: store {store_id}, snapshot {sid}: {len(missing)} "
                            f"file(s) missing, first {f['path']} (part {f['part']})"))
    if differing:
        f, h, n = differing[0]
        problems.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: {len(differing)} file(s) differ, "
                            f"first {f['path']} (part {f['part']}): expected blake3 {f['blake3']} ({f['byte_len']} "
                            f"bytes), observed {h} ({n} bytes)"))
    if not missing and not differing and not skip_quarantine:
        if md != r.get("manifest"):
            problems.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: the manifest recomputed "
                                f"from the store is {md}, not {r.get('manifest')}"))
        committed = {p.get("part"): p.get("manifest") for p in r.get("parts", [])}
        for name, digest in part_manifests(observed, list(committed)).items():
            if digest != committed[name]:
                problems.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: part {name}'s manifest "
                                    f"recomputed from the store is {digest}, not {committed[name]}"))
        if len(observed) != r.get("file_count"):
            problems.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: {len(observed)} files in the "
                                f"store, file_count {r.get('file_count')}"))
    for o, p in sorted(meta, key=lambda t: t[0]["what"]):
        h = got.get(p)
        if h is None:
            problems.append((5, f"506 input_missing_or_unreadable: store {store_id}, snapshot {sid}: {o['what']} "
                                "missing"))
        elif h != o["hex"]:
            problems.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: {o['what']}: expected "
                                f"blake3 {o['hex']}, observed {h}"))
    return {"files": len(observed), "bytes": sum(f["byte_len"] for f in observed), "manifest": md,
            "metadata_objects": len(meta)}, problems


def _without_stores(r):
    return {k: v for k, v in r.items() if k != "stores"}


def cmd_copy(a):
    """BD-289: copy every WK0 row from its intake into each counted durable store and re-hash it there; append the
    counted store ids to the rows' `stores` (nothing else is edited); write the per-store receipts and the archive
    log. `--rehash-only` re-hashes the stores each row already names and copies and writes nothing to the registry."""
    budget = declared_budget(a)
    if not a.machine_id_source:
        refuse(None, "machine_identity_undeclared", 2, hint="declare --machine-id-source macos-platform-uuid | "
               "linux-machine-id | file:PATH; BD-038 compares the copy machine's identity digest with its own")
    machine = machine_identity(a.machine_id_source)
    utc = a.utc or utcnow()
    try:
        with open(a.registry, "rb") as fh:
            reg_bytes = fh.read()
        parsed = tomllib.loads(reg_bytes.decode("utf-8"))
    except FileNotFoundError:
        refuse(506, "input_missing_or_unreadable", 5, registry=a.registry)
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e:
        refuse(902, "registry_load_rejected", 5, registry=a.registry, reason=str(e))
    rows, d = parsed.get("snapshot", []), parsed.get("designation")
    wanted = a.snapshot_id or WK0_IDS
    unknown = [s for s in wanted if s not in WK0_IDS]
    if unknown:
        refuse(None, "snapshot_id_unknown", 2, snapshot_ids=unknown, hint="WK0-01..WK0-10")
    # one row per WK0 # (P1 ruling S1 G01-9): an unknown id or a second row refuses before any byte moves
    seen, bad = {}, []
    for i, r in enumerate(rows):
        sid = r.get("snapshot_id")
        if sid not in WK0_IDS:
            bad.append(f"row {i} has snapshot id {sid!r}, not one of WK0-01..WK0-10")
        elif sid in seen:
            bad.append(f"a second {sid} row (rows {seen[sid]} and {i}); one row per WK0 #")
        else:
            seen[sid] = i
    if bad:
        refuse(902, "registry_load_rejected", 5, registry=a.registry, problems=bad)
    # step 2: BD-002's designation, and every counted store mounted, before any byte moves
    report, rc = designation_result(*check_designation(d))
    if rc:
        emit(report, a.output)
        return rc
    absent = [e["store_id"] for e in report["stores"] if not e["reachable"]]
    if absent:
        refuse(506, "store_unreachable", 5, stores=absent, hint="mount every counted store, the off-site one "
               "included, and designate it by its mount path as a file:// locator")
    stores = {x["store_id"]: os.path.realpath(locator_path(x["locator"])) for x in d["stores"]}
    meta = {x["store_id"]: x for x in d["stores"]}
    default_intake, problem = resolve_intake(d.get("intake"), None)
    if problem:
        refuse(506, "intake_missing", 5, intake=d.get("intake"), reason=problem[1])
    rehash_only = bool(a.rehash_only)
    left = {s: staging_left(root) for s, root in stores.items()}
    boundary = {}
    log = Log(a.log) if a.log else None
    entries, problems, counted = [], [], {}
    receipts = {s: [] for s in stores}
    for sid in [s for s in COPY_ORDER if s in wanted]:
        if sid not in seen:
            problems.append((5, sid, f"506 input_missing_or_unreadable: no {sid} row; nothing to copy until its "
                                     f"capture ({CAPTURE_BEAD[sid]}) writes it"))
            continue
        r = rows[seen[sid]]
        base = {"snapshot_id": sid, "source_ids": r.get("source_ids", []), "url": r.get("url"),
                "parts": [p.get("part") for p in r.get("parts", [])], "capture_status": r.get("status"),
                "http_status": "n/a", "last_seen": r.get("last_seen"), "mirror": r.get("mirror"),
                "manifest_committed": r.get("manifest"), "file_count": r.get("file_count"),
                "bytes": r.get("byte_total"), "intake": r.get("intake") or d.get("intake")}
        objs, pre = row_objects(r, default_intake)
        if not pre:
            pre = intake_precheck(r, objs)
        if pre:  # step 1: never copy a row whose intake does not match its committed manifest
            texts = [t for _, t in pre]
            problems += [(c, sid, f"{sid} intake: {t}") for c, t in pre]
            entry = {**base, "store_id": None, "counted": False, "intake_precheck": "refused", "problems": texts,
                     "route_to": CAPTURE_BEAD[sid]}
            entries.append(entry)
            if log:
                log.write(**entry, mode="rehash" if rehash_only else "copy", machine_identity=machine)
            continue
        for store_id, root in stores.items():
            if rehash_only and store_id not in r.get("stores", []):
                continue
            sp, actions, why = [], {}, None
            q_names = sorted({o["part"] or "(row)" for o in objs.values() if o["quarantine"]})
            if q_names:
                if store_id not in boundary:
                    boundary[store_id] = quarantine_boundary(root, create=not rehash_only)
                why = boundary[store_id]
                if why:
                    sp.append((5, f"506 store_designation_insufficient: store {store_id} cannot hold the quarantine "
                                  f"boundary ({why}); refused for {sid} {', '.join(q_names)}, nothing copied for it"))
            if not rehash_only:
                for o in sorted(objs.values(), key=lambda o: (o["what"], o["hex"])):
                    if o["quarantine"] and why:
                        continue
                    sub = os.path.join(root, QUARANTINE_DIR) if o["quarantine"] else root
                    try:
                        act, h = copy_object(sub, o)
                    except OSError as e:
                        sp.append((5, f"506 store_unwritable: store {store_id}, snapshot {sid}: {o['what']}: {e}; a "
                                      "partial copy is never counted"))
                        break
                    actions[act] = actions.get(act, 0) + 1
                    if act == "differs":
                        sp.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: {o['what']} already "
                                      f"holds its content-addressed name with blake3 {h}, not {o['hex']}; never "
                                      "overwritten"))
                    elif act == "staged_differs":
                        sp.append((8, f"505 digest_mismatch: store {store_id}, snapshot {sid}: the staged copy of "
                                      f"{o['what']} re-hashed {h}, not {o['hex']}; nothing published"))
            summary, rp = rehash_store(r, objs, store_id, root, skip_quarantine=bool(why))
            sp += rp
            ok = not sp
            if ok and not rehash_only:
                counted.setdefault(sid, []).append(store_id)
            problems += [(c, sid, t) for c, t in sp]
            entry = {**base, "store_id": store_id, "store_locator": meta[store_id]["locator"],
                     "manifest_rehashed": summary["manifest"], "files_rehashed": summary["files"],
                     "bytes_rehashed": summary["bytes"], "metadata_objects": summary["metadata_objects"],
                     "actions": actions, "quarantine_parts": q_names, "rehash": "equal" if ok else "refused",
                     "counted": ok and not rehash_only, "problems": [t for _, t in sp]}
            entries.append(entry)
            receipts[store_id].append({k: entry[k] for k in (
                "snapshot_id", "capture_status", "manifest_committed", "manifest_rehashed", "file_count",
                "files_rehashed", "bytes_rehashed", "metadata_objects", "actions", "quarantine_parts", "rehash",
                "counted", "problems")})
            if log:
                log.write(**entry, mode="rehash" if rehash_only else "copy", machine_identity=machine)
    # step 5: append the counted store ids; every other field must stay byte-identical
    changes, written = {}, False
    if counted and not rehash_only:
        with registry_lock(a.registry):
            now = load_registry(a.registry)
            before = {r["snapshot_id"]: r for r in rows}
            for r in now:
                sid = r["snapshot_id"]
                if sid not in counted:
                    continue
                if _without_stores(r) != _without_stores(before.get(sid, {})):
                    problems.append((5, sid, f"902 registry_load_rejected: {sid} changed during the copy; its stores "
                                             "are not recorded, rerun"))
                    continue
                add = [s for s in counted[sid] if s not in r.get("stores", [])]
                if add:
                    r["stores"] = list(r.get("stores", [])) + add
                    changes[sid] = add
            if changes:
                text = dump_registry(now, load_designation(a.registry))
                back = tomllib.loads(text)
                old = {r["snapshot_id"]: _without_stores(r) for r in load_registry(a.registry)}
                new = {r["snapshot_id"]: _without_stores(r) for r in back.get("snapshot", [])}
                if old != new or back.get("designation") != load_designation(a.registry):
                    refuse(902, "registry_load_rejected", 8, registry=a.registry,
                           reason="the rewritten register differs outside `stores`; nothing written")
                write_text_atomic(a.registry, text)
                written = True
    receipt_digests = {}
    if a.receipts and not rehash_only:
        for store_id, rows_done in receipts.items():
            x = meta[store_id]
            rec = {"receipt": "BD-289 copy and re-hash", "utc": utc, "store_id": store_id, "locator": x["locator"],
                   "device_id": x["device_id"], "media": x["media"], "offsite": x["offsite"],
                   "owner_role": x["owner_role"], "machine_identity": machine, "machine_tag": MACHINE_TAG,
                   "machine_id_source": a.machine_id_source, "quarantine_boundary": boundary.get(store_id, "not needed")
                   or "enforced", "staging_left_by_earlier_runs": left[store_id], "rows": rows_done,
                   "registry_blake3": "blake3:" + b3_bytes(reg_bytes), "budget": budget, "tools": tool_versions()}
            path = os.path.join(a.receipts, "receipt_" + re.sub(r"[^A-Za-z0-9._-]", "_", store_id) + ".json")
            text = json.dumps(rec, sort_keys=True, indent=1) + "\n"
            write_text_atomic(path, text)
            receipt_digests[path] = "blake3:" + b3_bytes(text.encode())
    code = max([c for c, _, _ in problems], default=0)
    out = {"copy_ok": code == 0, "mode": "rehash" if rehash_only else "copy", "utc": utc,
           "machine_identity": machine, "stores": list(stores), "counted": counted, "registry_written": written,
           "stores_appended": changes, "receipts": receipt_digests, "staging_left_by_earlier_runs": left,
           "quarantine_boundary": {s: (w or "enforced") for s, w in boundary.items()},
           "rows": entries, "problems": [f"{t}" for _, _, t in problems], "budget": budget, "exit": code}
    if code:
        first = min(problems, key=lambda p: (-p[0], COPY_ORDER.index(p[1]) if p[1] in COPY_ORDER else 99))[2]
        m = re.search(r"\b(\d{3}) ([a-z_]+)", first)
        out.update(refused=True, code=int(m.group(1)) if m else None, name=m.group(2) if m else None)
    emit(out, a.output)
    return code


# ── the G-DATA-SNAP-00 arm 00a record (BD-013) ──────────────────────────────────────────────────────────────────
WK0_IDS = [f"WK0-{n:02d}" for n in range(1, 11)]
EP724_ID, EP724_TARGET, EP724_END = "WK0-10", "2026-12-20", "2026-12-31"
# Direct consumers of each corpus (BD-013's table); forl-src computes the full degradation set at M0 (§48.17).
CONSUMERS = {
    "WK0-01": ["BD-065 (ICR ingest)", "BD-345 (ICR 20% sealed partition)"],
    "WK0-02": ["BD-065 (GHGRP Y/C/P/MM)", "BD-345 (RY2022-2023 sealed)"],
    "WK0-03": ["the TRI census check (§50.4), as declared to forl-src"],
    "WK0-04": ["BD-065 (NEI)", "BD-345 (20% of states sealed)"],
    "WK0-05": ["the HIFLD and EIA Atlas geometry consumers, as declared to forl-src"],
    "WK0-06": ["BD-069 (CSB index FED-14)"],
    "WK0-07": ["the DOE CESER trail consumers, as declared to forl-src"],
    "WK0-08": ["the CEC Fuels Watch consumers, as declared to forl-src"],
    "WK0-09": ["BD-067 (StatCan, ECCC)", "BD-345 (open assays 20% sealed; ASY-15 attribution)"],
    "WK0-10": ["EP 724 Netback freight (§20.9), as declared to forl-src"],
}
DISPOSITION = "SOURCE_GONE plus mirror; never fabricate"


def _status_gap_text(r):
    """The status line inspect_snapshot adds for a Partial or SourceGone row: a scoped result here, not a refusal."""
    return f"status {r.get('status')}: missing {len(r.get('missing', []))} object(s)"


def tracked_blake3(root):
    """BLAKE3 of every non-empty file git tracks under `root`, as {hex: path}; None when git cannot list them."""
    try:
        out = subprocess.run(["git", "-C", root, "ls-files", "-z"], capture_output=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        return None
    paths = [os.path.join(root, p) for p in out.decode("utf-8", "replace").split("\0") if p]
    paths = [p for p in paths if os.path.isfile(p) and not os.path.islink(p) and os.path.getsize(p) > 0]
    return {h: os.path.relpath(p, root) for p, h in b3_files(paths).items()}


def part_verdicts(r, contents_ok, gone=()):
    """Each part's arm-00a result: pass (Captured), source_gone (SourceGone with its mirror's bytes held), lost
    (SourceGone with no mirror), gone_files (Partial, and every missing file is confirmed gone; ruling E) or partial. A row's top-level mirror stands for a one-part row's part."""
    out = []
    for p in r.get("parts", []):
        st = p.get("status")
        mirror = p.get("mirror", r.get("mirror") if len(r.get("parts", [])) == 1 else None)
        held = [f for f in r.get("files", []) if f.get("part") == p.get("part")]
        e = {"part": p.get("part"), "status": st, "files": len(held), "bytes": sum(f["byte_len"] for f in held)}
        if st == "Captured":
            e["arm_00a"] = "pass"
        elif st == "SourceGone":
            e["mirror"] = mirror
            e["mirror_bytes_held"] = bool(mirror) and bool(held) and contents_ok
            e["arm_00a"] = "source_gone" if e["mirror_bytes_held"] else "lost"
        else:
            e["missing"] = list(p.get("missing", []))
            explained = contents_ok and e["missing"] and set(e["missing"]) <= set(gone)
            e["arm_00a"] = "gone_files" if explained else "partial"
        out.append(e)
    return out


def canonical_rows(rows):
    """The scope serialization: rows by snapshot id, parts by name, files by (path, blake3); the same census always
    has one scope, whatever the file's row order (X2 #14)."""
    def norm(r):
        r = dict(r)
        r["files"] = sorted(r.get("files", []), key=lambda f: (f["path"], f["blake3"]))
        r["parts"] = sorted(r.get("parts", []), key=lambda p: p.get("part", ""))
        return r
    rows = sorted((norm(r) for r in rows), key=lambda r: r["snapshot_id"])
    return json.dumps(rows, sort_keys=True, separators=(",", ":"), default=str, ensure_ascii=True)


def toml_value(v):
    """`tstr` with null keys dropped (TOML has no null) and nested tables kept inline."""
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{json.dumps(k)} = {toml_value(x)}" for k, x in v.items() if x is not None) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(toml_value(x) for x in v if x is not None) + "]"
    return tstr(v)


def render_view(rec):
    """docs/delivery/gates/G-DATA-SNAP-00.md: a generated view of the record, never the record (§70.2 rule 5)."""
    m = rec["measured"]
    lines = [
        "# G-DATA-SNAP-00 (alias GATE-DATA-SNAP-00)",
        "",
        "Generated by `scripts/archive/forl_archive.py record` from the arm 00a record; edit the record's inputs, never "
        "this file.",
        "",
        f"- Arm 00a verdict: **{rec['verdict']}** ({rec['verdict_rule']})",
        f"- Record digest: `{rec['record_digest']}`; scope `{rec['gate_run_ref']['scope']}`",
        f"- Accounted for: {m['accounted_for']['n']}/{m['accounted_for']['of']}",
        f"- Archived outside git: {m['archived']['n']}/{m['archived']['of']} ({m['archived']['bytes']} bytes)",
        f"- SOURCE_GONE: {len(m['source_gone'])} part(s); Partial: {len(m['partial'])} row(s); lost: "
        f"{len(m['lost'])} part(s)",
        f"- Files gone at the publisher, confirmed by a second client: "
        + (", ".join(f"{x['snapshot_id']} {x['files']} ({x['with_mirror']} with an Internet Archive copy)"
                     for x in m["source_gone_files"]) or "none"),
        f"- EP 724 deadline: {rec['deadline']['line']}",
        f"- Arm 00b: {rec['arm_00b']['verdict']}",
        "",
        "| Snapshot | Status | Arm 00a | Files | Bytes | Counted stores |",
        "|---|---|---|---|---|---|",
    ]
    for c in rec["corpora"]:
        lines.append(f"| {c['snapshot_id']} | {c['status']} | {c['arm_00a']} | {c['files']} | {c['bytes']} | "
                     f"{len(c['stores'])} |")
    if rec["exclusions"]:
        lines += ["", "## Exclusions (consumers of corpora that do not pass)", ""]
        lines += [f"- {e['snapshot_id']} ({e['arm_00a']}): {'; '.join(e['consumers'])}" for e in rec["exclusions"]]
    return "\n".join(lines) + "\n"


def census(a):
    """Arm 00a over the register: every check result, the refusal problems in the e2e step order, and the counts."""
    reg_path = a.registry
    try:
        with open(reg_path, "rb") as fh:
            reg_bytes = fh.read()
        parsed = tomllib.loads(reg_bytes.decode("utf-8"))
    except FileNotFoundError:
        refuse(506, "input_missing_or_unreadable", 5, registry=reg_path)
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e:
        refuse(902, "registry_load_rejected", 5, registry=reg_path, reason=str(e))
    rows = parsed.get("snapshot", [])
    designation = parsed.get("designation")
    intake = valid_intake(a.intake, create=False)
    steps = {"ids": [], "rows": [], "copies": [], "git": []}  # e2e steps 2, 3, 4 and condition 7
    seen = {}
    for i, r in enumerate(rows):
        sid = r.get("snapshot_id")
        if sid not in WK0_IDS:
            steps["ids"].append((5, sid, f"902 registry_load_rejected: row {i} has snapshot id {sid!r}, not one of "
                                         "WK0-01..WK0-10"))
            continue
        if sid in seen:
            steps["ids"].append((5, sid, f"902 registry_load_rejected: a second {sid} row (rows {seen[sid]} and {i}); "
                                         "one row per WK0 # (P1 ruling S1 G01-9)"))
            continue
        seen[sid] = i
    for sid in WK0_IDS:
        if sid not in seen:
            steps["ids"].append((5, sid, f"506 input_missing_or_unreadable: no {sid} row; the corpus has no status "
                                         "(Pending), and the check refuses rather than assume"))
    d_report, d_problems = check_designation(designation)
    listed = {s.get("store_id") for s in (designation or {}).get("stores", []) if isinstance(s, dict)}
    for c, k, t in d_problems:  # copies count only under a designation that passes BD-002's predicate
        steps["copies"].append((8 if c == 505 else 5, None, f"{c} {k}: {t}"))
    designated = set() if d_problems else listed
    corpora = []
    for sid in WK0_IDS:
        if sid not in seen:
            continue
        r = rows[seen[sid]]
        # a row holds its bytes in the intake it names (WK0-08's FE-37 quarantine intake); a row naming none uses
        # --intake. The named intake must be a file:// path outside scratch storage that exists (DR-X1-18).
        row_intake = intake
        if r.get("intake"):
            p = locator_path(r["intake"])
            if p is None:
                steps["rows"].append((5, sid, f"902 registry_load_rejected: intake {r['intake']!r} is not a file:// "
                                              "locator with an absolute path"))
            else:
                row_intake, hits = scratch_hits(p)
                if hits:
                    steps["rows"].append((5, sid, f"506 scratch_store_designated: the intake {r['intake']} lies under "
                                                  f"scratch storage ({', '.join(hits)})"))
                elif not os.path.isdir(row_intake):
                    steps["rows"].append((5, sid, f"506 input_missing_or_unreadable: the intake {r['intake']} is not "
                                                  "reachable"))
        res = inspect_snapshot(r, row_intake, registry=reg_path)
        gap = _status_gap_text(r)
        problems = [t for t in res["problems"] if t != gap]
        # conditions 3, 5 and 6 with their registered codes: a count that differs from the index is 505 (exit 8); a
        # missing terms snapshot or rights link is 506 (exit 5). A crawl's archived index is its frozen denominator of
        # investigations, compared with `investigations`; the other kinds list objects, compared with `index_count`.
        rederived = res.get("index_count_rederived")
        field = "investigations" if r.get("index_kind") == "crawl" else "index_count"
        if rederived is not None and rederived != r.get(field):
            steps["rows"].append((8, sid, f"505 digest_mismatch: count: the archived index lists {rederived} "
                                          f"item(s); the row records {field} {r.get(field)}"))
        if len(r.get("files", [])) != r.get("file_count"):
            steps["rows"].append((8, sid, f"505 digest_mismatch: count: the manifest lists {len(r.get('files', []))} "
                                          f"file(s); the row records file_count {r.get('file_count')}"))
        for key, text in (("terms_snapshot", "terms_snapshot missing"), ("rights_link", "rights link missing")):
            if not r.get(key):
                steps["rows"].append((5, sid, f"506 input_missing_or_unreadable: {sid} has no {key}; each corpus "
                                              "needs its terms snapshot (BLAKE3) and a source-rights row"))
        for t in problems:
            if t not in ("terms_snapshot missing", "rights link missing"):
                steps["rows"].append((8 if t.startswith("505") else 5, sid, t))
        contents_ok = not problems
        parts = part_verdicts(r, contents_ok, res["source_gone_files"])
        for p in parts:
            if p["status"] == "SourceGone" and not p.get("mirror") and p["files"]:
                steps["rows"].append((5, sid, f"902 registry_load_rejected: archive/source-gone-substitute: part "
                                              f"{p['part']} is SourceGone with no mirror yet lists {p['files']} "
                                              "file(s); nothing is put in a gone source's place"))
        if r.get("status") == "Captured" and (r.get("mirror") or r.get("last_seen")
                                              or any(q.get("mirror") for q in r.get("parts", []))):
            steps["rows"].append((5, sid, "902 registry_load_rejected: a mirror capture labelled Captured; a "
                                          "SOURCE_GONE corpus is never counted as archived"))
        stores = list(r.get("stores", []))
        counted = [s for s in stores if s in designated]
        if len(counted) < 2:
            steps["copies"].append((8, sid, f"single copy: {sid} has {len(counted)} counted store(s) "
                                            f"({', '.join(counted) or 'none'}); arm 00b's copy evidence needs at "
                                            "least two (BD-289)"))
        uncounted = [s for s in stores if s not in listed]
        if uncounted:
            steps["copies"].append((5, sid, f"902 registry_load_rejected: {sid} names stores the designation does "
                                            f"not list: {', '.join(map(str, uncounted))}"))
        verdicts = {p["arm_00a"] for p in parts} or {"partial"}
        row_00a = ("pass" if verdicts == {"pass"} else "source_gone" if verdicts <= {"pass", "source_gone"}
                   else "gone_files" if verdicts <= {"pass", "source_gone", "gone_files"}
                   else "lost" if "lost" in verdicts and "partial" not in verdicts else "partial")
        archived = r.get("status") == "Captured" and verdicts == {"pass"} and contents_ok
        corpora.append({"snapshot_id": sid, "source_ids": r.get("source_ids", []), "status": r.get("status"),
                        "arm_00a": row_00a, "archived": archived, "parts": parts,
                        "files": len(r.get("files", [])), "bytes": sum(f["byte_len"] for f in r.get("files", [])),
                        "manifest": r.get("manifest"), "url": r.get("url"), "retrieved_utc": r.get("retrieved_utc"),
                        "terms_snapshot": r.get("terms_snapshot"), "rights_link": r.get("rights_link"),
                        "intake": r.get("intake"), "stores": stores, "counted_stores": counted,
                        "missing": list(r.get("missing", [])), "mirror": r.get("mirror"),
                        "gone_record": r.get("gone_record"), "source_gone_files": res["source_gone_files"],
                        "source_gone_files_with_mirror": res["source_gone_files_with_mirror"],
                        "check": {k: res[k] for k in ("files", "bytes", "objects_rehashed", "index_count",
                                                      "index_count_rederived", "contents_verified", "exit")}})
    objects = {f["blake3"]: (c["snapshot_id"], f["path"]) for c in corpora
               for f in rows[seen[c["snapshot_id"]]].get("files", []) if f.get("byte_len", 0) > 0}
    tracked = tracked_blake3(a.root)
    if tracked is None:
        steps["git"].append((5, None, f"506 input_missing_or_unreadable: git cannot list {a.root}; the no-bytes-in-git "
                                      "condition is unchecked"))
    else:
        for h, (sid, path) in sorted(objects.items()):
            if h in tracked:
                steps["git"].append((8, sid, f"bytes in git: {tracked[h]} is {sid}'s object {path} (blake3:{h})"))
    return reg_bytes, rows, designation, d_report, d_problems, corpora, steps


def deadline_line(corpora):
    c = next((x for x in corpora if x["snapshot_id"] == EP724_ID), None)
    if c is None or not c.get("retrieved_utc"):
        return {"snapshot_id": EP724_ID, "retrieved_utc": None, "target": EP724_TARGET, "end": EP724_END,
                "state": "no capture", "line": f"EP 724 ({EP724_ID}) has no capture"}
    day = str(c["retrieved_utc"])[:10]
    state = ("target met" if day <= EP724_TARGET else "target missed, before end" if day <= EP724_END
             else "end missed")
    return {"snapshot_id": EP724_ID, "retrieved_utc": c["retrieved_utc"], "target": EP724_TARGET, "end": EP724_END,
            "state": state, "line": f"EP 724 retrieved {c['retrieved_utc']}: {state} (DESIGN target {EP724_TARGET}, "
                                    f"end {EP724_END})"}


def registered_predicate(gates_path, gate, arm):
    """The gate's predicate digest from its registered row in `registries/gates.toml` (BD-086; generated from the plan
    by scripts/gates/gen_gates.py), or None while that registry does not exist. The row's digest is recomputed from
    its own predicate text (the plain BLAKE3 of its UTF-8 bytes), so a hand-edited row refuses 505; a
    missing row, a row with no predicate, or an arm the row does not register refuses 902 (an arm is never invented,
    and an inline predicate text is never hashed)."""
    try:
        with open(gates_path, "rb") as fh:
            doc = tomllib.load(fh)
    except FileNotFoundError:
        return None
    except (OSError, tomllib.TOMLDecodeError) as e:
        refuse(902, "registry_load_rejected", 5, file=gates_path, error=str(e))
    hits = [r for r in doc.get("gate", []) if r.get("id") == gate]
    if len(hits) != 1:
        refuse(902, "registry_load_rejected", 5, file=gates_path, gate=gate, rows=len(hits))
    row = hits[0]
    if arm is not None and arm not in [x.get("arm") for x in row.get("arms", [])]:
        refuse(902, "registry_load_rejected", 5, file=gates_path, gate=gate, arm=arm,
               reason="the arm is not registered on the gate's row")
    text, digest = row.get("predicate_text"), row.get("predicate_digest")
    if not isinstance(text, str) or not isinstance(digest, str):
        refuse(902, "registry_load_rejected", 5, file=gates_path, gate=gate,
               reason="the row registers no predicate (cited-only rows fail closed)")
    recomputed = b3_bytes(text.encode())
    if recomputed != digest:
        refuse(505, "digest_mismatch", 8, file=gates_path, gate=gate, registered=digest, recomputed=recomputed)
    return digest


def cmd_record(a):
    budget = declared_budget(a)
    run_utc = a.utc or utcnow()
    gates_path = a.gates or os.path.join(a.root, "registries", "gates.toml")
    predicate = registered_predicate(gates_path, "G-DATA-SNAP-00", "00a")
    reg_bytes, rows, designation, d_report, d_problems, corpora, steps = census(a)
    dl = deadline_line(corpora)
    if dl["state"] == "end missed":
        for c in corpora:
            if c["snapshot_id"] == EP724_ID:
                c["arm_00a"], c["archived"] = "lost", False
    measured = {
        "accounted_for": {"n": len(corpora), "of": 10},
        "archived": {"n": sum(c["archived"] for c in corpora), "of": 10,
                     "bytes": sum(c["bytes"] for c in corpora if c["archived"])},
        "source_gone": [{"snapshot_id": c["snapshot_id"], "part": p["part"], "mirror": p.get("mirror"),
                         "mirror_bytes_held": p["mirror_bytes_held"]}
                        for c in corpora for p in c["parts"] if p["status"] == "SourceGone"],
        "source_gone_files": [{"snapshot_id": c["snapshot_id"], "files": len(c["source_gone_files"]),
                               "with_mirror": c["source_gone_files_with_mirror"], "record": c["gone_record"]}
                              for c in corpora if c["source_gone_files"]],
        "partial": [{"snapshot_id": c["snapshot_id"],
                     "parts": [{"part": p["part"], "missing": p["missing"]} for p in c["parts"]
                               if p["arm_00a"] == "partial"],
                     "missing": c["missing"]} for c in corpora if c["arm_00a"] == "partial"],
        "lost": [{"snapshot_id": c["snapshot_id"], "part": p["part"], "mirror_tried": p.get("mirror")}
                 for c in corpora for p in c["parts"] if p["arm_00a"] == "lost"]
                + ([{"snapshot_id": EP724_ID, "part": None, "mirror_tried": None, "why": "captured after the end"}]
                   if dl["state"] == "end missed" else []),
    }
    problems = []
    exit_code = 0
    for step in ("ids", "rows", "copies", "git"):
        if steps[step] and not exit_code:
            exit_code = max(code for code, _, _ in steps[step])
        problems += [{"step": step, "exit": code, "snapshot_id": sid, "detail": t} for code, sid, t in steps[step]]
    controls = None
    if a.controls:
        try:
            with open(a.controls, "rb") as fh:
                cbytes = fh.read()
            controls = json.loads(cbytes)
        except (OSError, ValueError) as e:
            refuse(506, "input_missing_or_unreadable", 5, controls=a.controls, reason=str(e))
        passed = [c.get("name") for c in controls.get("planted", []) if not c.get("refused")]
        if passed or not controls.get("planted") or not controls.get("honest", {}).get("passed"):
            problems.append({"step": "controls", "exit": 8, "snapshot_id": None,
                             "detail": f"INC0: planted control(s) passed: {passed}" if passed
                             else "the controls file has no planted results or its honest control did not pass"})
            exit_code = exit_code or 8
        controls = {"file_blake3": "blake3:" + b3_bytes(cbytes), **controls}
    base = {"gate": "G-DATA-SNAP-00", "arm": "00a", "phase": "WK0", "kind": "DataAcquisition",
            "measured": measured, "deadline": dl, "corpora": corpora, "run_utc": run_utc}
    if exit_code:
        out = {"refused": True, "exit": exit_code, "record_written": False, "problems": problems,
               "designation": {"report": d_report,
                               "problems": [{"code": c, "subcase": k, "detail": t} for c, k, t in d_problems]},
               **base}
        emit(out, a.output)
        return exit_code
    not_passing = [c for c in corpora if c["arm_00a"] not in ("pass", "source_gone", "gone_files")]
    passing = not not_passing and dl["state"] != "end missed"
    links = []
    if a.links and os.path.exists(a.links):
        with open(a.links, encoding="utf-8") as fh:
            links = [json.loads(line) for line in fh if line.strip()]
    links_00b = [x for x in links if x.get("arm") == "00b"]
    first = min((str(c["retrieved_utc"]) for c in corpora if c.get("retrieved_utc")), default=None)
    designation_canon = json.dumps(designation, sort_keys=True, separators=(",", ":"), default=str)
    tool = tool_versions()
    rec = {
        **base,
        "verdict": "Pass" if passing else "Fail",
        "verdict_rule": "every corpus, and every part, Captured or SourceGone with mirror bytes held; a file that a second "
                        "client confirmed gone counts as SourceGone and stays listed (ADR-030, E); EP 724 before "
                        f"{EP724_END} (P1 ruling S1 G01-18)" if passing else f"scoped disposition: {DISPOSITION}",
        "disposition": None if passing else {
            "fallback": DISPOSITION,
            "lost": measured["lost"],
            "partial": [x["snapshot_id"] for x in measured["partial"]],
            "claims_withheld": "the consumers below refuse 506 (reason SourceGone) for what the corpus lacks; "
                               "forl-src computes the degradation sets for the M0 report (§48.17)"},
        "exclusions": [{"snapshot_id": c["snapshot_id"], "arm_00a": c["arm_00a"],
                        "consumers": CONSUMERS[c["snapshot_id"]]} for c in not_passing],
        "arm_00b": {"verdict": "linked" if links_00b else "awaiting BD-038's second-machine re-hash",
                    "links": links_00b, "open_data_03": (designation or {}).get("open_data_03"),
                    "copy_evidence": [{"snapshot_id": c["snapshot_id"], "counted_stores": c["counted_stores"]}
                                      for c in corpora],
                    "note": "BD-013 records BD-289's copies; the 00b verdict is BD-038's, appended as a link row"},
        "gate_run_ref": {
            "kind": "gate_run_ref", "schema": "forl.gate_run_ref.v1", "gate": "G-DATA-SNAP-00", "arm": "00a",
            "predicate_digest": predicate,
            "predicate_source": f"{gates_path}: the registered G-DATA-SNAP-00 row (arm 00a)" if predicate else
                                f"pending: {gates_path} does not exist (BD-086); an inline predicate text is never "
                                "hashed",
            "scope": "blake3:" + b3_bytes(canonical_rows([rows[i] for i in range(len(rows))]).encode()),
            "configuration": "blake3:" + b3_bytes((tool["tool_blake3"] + "\n" + designation_canon).encode()),
            "inputs": [{"name": "registry_file", "blake3": "blake3:" + b3_bytes(reg_bytes)}]
                      + ([{"name": "controls", "blake3": controls["file_blake3"]}] if controls else []),
            "window": {"first_capture_utc": first, "run_utc": run_utc},
            "revision": a.revision},
        "verified_by": {"check": "G-DATA-SNAP-00 evidence check", "tool": tool["tool"],
                        "tool_blake3": tool["tool_blake3"], "trust_root": "the committed manifest digests at revision"},
        "environment": {"host_scope": f"{sys.platform}", "python": tool["python"], "b3sum": tool["b3sum"]},
        "budget": budget,
        "controls": controls,
    }
    rec["record_digest"] = "blake3:" + b3_bytes(json.dumps(rec, sort_keys=True, separators=(",", ":"),
                                                           default=str).encode())
    for path in (a.out_run, a.archive_log, a.gate_log):
        if path:
            os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    if a.out_run:
        with open(a.out_run, "a", encoding="utf-8") as fh:  # append-only: a run is never rewritten
            fh.write("[[gate_run]]\n" + "".join(f"{json.dumps(k)} = {toml_value(v)}\n"
                                                for k, v in rec.items() if v is not None) + "\n")
    if a.archive_log:
        with open(a.archive_log, "a", encoding="utf-8") as fh:
            for c in corpora:
                fh.write(json.dumps({"profile": "archive", "run_utc": run_utc, "corpus": c["snapshot_id"],
                                     "url": c["url"], "retrieved_utc": c["retrieved_utc"], "bytes": c["bytes"],
                                     "manifest": c["manifest"], "copies": [c["intake"]] + c["stores"],
                                     "status": c["status"], "arm_00a": c["arm_00a"],
                                     "source_gone": [p for p in c["parts"] if p["status"] == "SourceGone"]},
                                    sort_keys=True) + "\n")
    if a.gate_log:
        with open(a.gate_log, "a", encoding="utf-8") as fh:
            fh.write(json.dumps({"profile": "gate", "gate": "G-DATA-SNAP-00:00a", "run_utc": run_utc,
                                 "verdict": rec["verdict"], "record_digest": rec["record_digest"],
                                 "controls": controls, "verifier": rec["verified_by"],
                                 "host_scope": rec["environment"]["host_scope"], "record": a.out_run},
                                sort_keys=True) + "\n")
    if a.view:
        write_text_atomic(a.view, render_view(rec))
    emit(rec, a.output)
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("capture")
    for k in ("--snapshot-id", "--source-id", "--index-url", "--terms-url", "--rights-link", "--intake", "--registry", "--evidence"):
        c.add_argument(k, required=True)
    c.add_argument("--mirror-url", default="")
    c.add_argument("--resume", action="store_true", help="verify the frozen Partial capture and retry its missing files or terms")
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
    st = sub.add_parser("stores", help="check the registry's store designation (BD-002)")
    st.add_argument("--registry", required=True)
    st.add_argument("--output")
    dr = sub.add_parser("dryrun", help="copy one small file into every counted store and re-hash it (BD-002)")
    dr.add_argument("--registry", required=True)
    dr.add_argument("--file", required=True, help="the small file to copy")
    dr.add_argument("--output")
    for k in ("--cores", "--mem-gb", "--wall-min"):
        dr.add_argument(k)
    rc = sub.add_parser("record", help="the G-DATA-SNAP-00 arm 00a record over all ten WK0 rows (BD-013)")
    rc.add_argument("--registry", required=True)
    rc.add_argument("--intake", required=True)
    rc.add_argument("--root", default=".", help="the repository whose tracked files may hold no archived bytes")
    rc.add_argument("--revision", help="the git revision holding the committed manifests")
    rc.add_argument("--gates", help="the gate register (default <root>/registries/gates.toml; BD-086)")
    rc.add_argument("--controls", help="JSON results of the planted controls and the honest control")
    rc.add_argument("--links", help="the append-only link rows (BD-038 appends its 00b receipt)")
    rc.add_argument("--out-run", help="append the record as a [[gate_run]] table (never rewritten)")
    rc.add_argument("--archive-log", help="append one archive-profile line per corpus")
    rc.add_argument("--gate-log", help="append one gate-profile line per run")
    rc.add_argument("--view", help="write the generated docs/delivery/gates/G-DATA-SNAP-00.md view")
    rc.add_argument("--output")
    rc.add_argument("--utc", help=argparse.SUPPRESS)  # fixed run time for test fixtures only
    for k in ("--cores", "--mem-gb", "--wall-min"):
        rc.add_argument(k)
    cp = sub.add_parser("copy", help="copy every WK0 row into each counted durable store and re-hash it (BD-289)")
    cp.add_argument("--registry", required=True)
    cp.add_argument("--machine-id-source", help="macos-platform-uuid | linux-machine-id | file:PATH (as BD-038)")
    cp.add_argument("--snapshot-id", action="append", help="copy only this row (repeatable); default all ten")
    cp.add_argument("--rehash-only", action="store_true", help="re-hash the stores each row names; copy nothing")
    cp.add_argument("--log", help="append one archive-profile line per row and store (evidence/BD-289/copies.jsonl)")
    cp.add_argument("--receipts", help="write receipt_<store>.json for each store into this directory")
    cp.add_argument("--output")
    cp.add_argument("--utc", help=argparse.SUPPRESS)  # fixed run time for test fixtures only
    for k in ("--cores", "--mem-gb", "--wall-min"):
        cp.add_argument(k)
    a = p.parse_args(argv)
    try:
        return {"capture": cmd_capture, "check": cmd_check, "escalate": cmd_escalate, "merge": cmd_merge,
                "stores": cmd_stores, "dryrun": cmd_dryrun, "record": cmd_record, "copy": cmd_copy}[a.cmd](a)
    except Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
