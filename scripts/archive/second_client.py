#!/usr/bin/env python3
"""Second-client confirmation of the files a publisher no longer serves (ADR-030, ruling E; beads BD-003 and BD-009).

A file named in a WK0 row's `missing` list counts as SourceGone when a second client confirms the failure and any
Internet Archive copy is recorded. The first client is `forl_archive.py` (Python's urllib). The second is curl, which
has its own HTTP and TLS code. It uses the same client name, follows redirects and asks once per file with a pause, so
it never works around a refusal. A refusal (HTTP 401, 403, 429) is not a missing file and never counts as gone.

Each file gets one JSON line: what each client saw, the Internet Archive copy kept by `wayback_mirror.py` (digest and
size; an empty copy counts as none), and `source_gone`. A file that curl can fetch is not gone: capture it with
`forl_archive.py capture --resume`. `--apply` records the output in the row (`gone_record`, `gone_record_blake3`) when
every file is confirmed gone. The row's status and its `missing` list never change here, so the gap stays listed.

Usage: second_client.py --snapshot-id WK0-10 --first LOG.jsonl --mirror LOG.jsonl --out OUT.jsonl [--apply]
       second_client.py --self-test
Exit: 0 every missing file is confirmed gone; 5 at least one is not; 2 usage or an unreadable input.
"""
import argparse
import json
import subprocess
import sys
import tempfile
import time
import urllib.parse
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import forl_archive as fa  # noqa: E402


def ask(url):
    """One GET with curl; the body goes to a temporary file and only its length and type are kept."""
    with tempfile.NamedTemporaryFile() as body:
        r = subprocess.run(
            ["curl", "-sS", "-L", "--max-time", "60", "--max-redirs", "10", "-A", fa.UA, "-o", body.name, "-w",
             "%{http_code}\t%{size_download}\t%{content_type}\t%{url_effective}", fa.safe_url(url)],
            capture_output=True, text=True)
        head = Path(body.name).read_bytes()[:1024]
    status, size, ctype, final = (r.stdout.split("\t") + ["", "", "", ""])[:4]
    return {"exit": r.returncode, "http_status": int(status or 0), "bytes": int(size or 0), "content_type": ctype,
            "final_url": fa.redact_signed(final), "error": r.stderr.strip() or None}, head


def served(url, seen, head):
    """Whether curl got the file: HTTP 200 with bytes of the kind its name promises, not an error page."""
    if seen["exit"] != 0 or seen["http_status"] != 200 or seen["bytes"] == 0:
        return False
    asked, final = urllib.parse.urlsplit(url), urllib.parse.urlsplit(seen["final_url"])
    moved = urllib.parse.unquote(final.path).lower() != urllib.parse.unquote(asked.path).lower()
    if moved and ("error" in final.path.lower() or "500" in final.path or "rejected" in final.query.lower()):
        return False
    return not fa.served_type(fa.path_of(url), head)


def events(path):
    return [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]


def confirm(missing, first, mirror, asker=ask, pause=1.0):
    """One row per missing file, in list order."""
    failed = {e["url"]: e for e in first if e.get("event") == "object_unfetched"}
    copies = {e["original_url"]: e for e in mirror if e.get("blake3") and e.get("byte_len")}
    tried = {e["original_url"] for e in mirror if e.get("original_url")}
    out = []
    for n, url in enumerate(missing):
        if n:
            time.sleep(pause)
        seen, head = asker(url)
        one, copy = failed.get(url), copies.get(url)
        ok = served(url, seen, head)
        out.append({
            "url": url, "utc": fa.utcnow(),
            "first_client": one and {k: one.get(k) for k in ("utc", "http_status", "error", "attempts")},
            "second_client": {"name": "curl", **seen, "served": ok},
            "internet_archive": {"looked_up": url in tried,
                                 "copy": copy and {k: copy.get(k) for k in ("blake3", "byte_len", "mirror_url")}},
            "source_gone": bool(one) and not ok and seen["exit"] == 0 and url in tried
            and (seen["http_status"] in (200, 404, 410) or seen["http_status"] >= 500)})
    return out


def self_test():
    gone, back, down = "https://x.test/a.pdf", "https://x.test/b.pdf", "https://x.test/c.pdf"
    page, new, no = "https://x.test/list?id=1", "https://x.test/d.pdf", "https://x.test/e.pdf"
    say = {gone: ({"exit": 0, "http_status": 404, "bytes": 10, "final_url": gone}, b"<html>"),
           back: ({"exit": 0, "http_status": 200, "bytes": 10, "final_url": back}, b"%PDF-1.7"),
           down: ({"exit": 28, "http_status": 0, "bytes": 0, "final_url": down}, b""),
           page: ({"exit": 0, "http_status": 200, "bytes": 10, "final_url": "https://x.test/error-500"}, b"<html>"),
           new: ({"exit": 0, "http_status": 404, "bytes": 0, "final_url": new}, b""),
           no: ({"exit": 0, "http_status": 403, "bytes": 9, "final_url": no}, b"<html>")}
    first = [{"event": "object_unfetched", "url": u, "http_status": 404} for u in (gone, back, down, page, no)]
    mirror = [{"original_url": u} for u in (back, down, page, new, no)] + [{"original_url": gone, "blake3": "ab", "byte_len": 5}]
    got = {r["url"]: r for r in confirm(list(say), first, mirror, asker=say.get, pause=0)}
    want = {gone: True, back: False, down: False, page: True, new: False, no: False}
    assert {u: r["source_gone"] for u, r in got.items()} == want, got
    assert got[gone]["internet_archive"]["copy"]["byte_len"] == 5 and got[page]["internet_archive"]["copy"] is None
    print("self-test: a 404 and an error page count; a served file, a timeout, a refusal and an unrecorded failure do not")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--registry", default="registries/archive_snapshots.toml")
    for name in ("--snapshot-id", "--first", "--mirror", "--out"):
        p.add_argument(name)
    p.add_argument("--pause", type=float, default=1.0)
    p.add_argument("--apply", action="store_true")
    p.add_argument("--self-test", action="store_true")
    a = p.parse_args()
    if a.self_test:
        return self_test()
    if not (a.snapshot_id and a.first and a.mirror and a.out):
        p.error("--snapshot-id, --first, --mirror and --out are required")
    row = next((r for r in fa.load_registry(a.registry) if r["snapshot_id"] == a.snapshot_id), None)
    if row is None:
        p.error(f"{a.registry} has no row {a.snapshot_id}")
    rows = confirm(row["missing"], events(a.first), events(a.mirror), pause=a.pause)
    fa.write_text_atomic(a.out, "".join(json.dumps(r, sort_keys=True, ensure_ascii=False) + "\n" for r in rows))
    gone = sum(r["source_gone"] for r in rows)
    copies = sum(bool(r["internet_archive"]["copy"]) for r in rows)
    print(f"{a.snapshot_id}: {gone} of {len(rows)} missing files confirmed gone; {copies} have an Internet Archive copy")
    if gone != len(rows):
        return 5
    if a.apply:
        new = {**row, "gone_record": a.out, "gone_record_blake3": "blake3:" + fa.b3_bytes(Path(a.out).read_bytes())}
        fa.publish_snapshots(a.registry, [new], {a.snapshot_id: row})
        print(f"{a.snapshot_id}: recorded in {a.registry}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
