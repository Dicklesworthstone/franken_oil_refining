#!/usr/bin/env python3
"""BD-019: fetch the watch-list pages (public pages only, generic User-Agent), store the bytes content-addressed in the
archive intake OUTSIDE git, and append one `watch_checked` locator line per page (URL, UTC, HTTP status, BLAKE3) to the
evidence JSONL. The repository keeps locators only. Content-addressed blobs are never overwritten with other bytes."""
import datetime as dt
import json
import os
import re
import subprocess
import tomllib
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
UA = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"
PAGES = {
    "Honeywell Forge Plant Cognition": [
        "https://hydrocarbonprocessing.com/news/2026/10/honeywell-technologies-launches-forge-plant-cognition-with-dangote-built-with-nvidia-ai-and-dell-technologies-capabilities/",
        "https://www.engineering.com/honeywell-launches-ai-platform-for-refinery-operations/"],
    "AspenTech AVA over Unified PIMS": [
        "https://www.aspentech.com/en/products/msc/industrial-ai-for-planning-aspen-virtual-advisor-ava-for-unified-pims-aup"],
    "BCG agentic optimizer": [
        "https://www.bcg.com/publications/2026/the-ai-first-refiner-faster-decisions-better-margins"],
    "Physics-free agent benchmarks": [
        "https://arxiv.org/abs/2603.23638", "https://arxiv.org/abs/2604.01212", "https://arxiv.org/abs/2606.18543",
        "https://arxiv.org/abs/2502.15840"],
    "Academic merger of 2503.22057-style planning with OperAItor-style scoring": [
        "https://arxiv.org/abs/2503.22057", "https://arxiv.org/abs/2611.05179"],
}


def intake():
    with open(os.path.join(REPO, "registries", "archive_snapshots.toml"), "rb") as fh:
        for r in tomllib.load(fh).get("snapshot", []):
            if r.get("intake", "").startswith("file://"):
                return r["intake"][7:]


def main():
    base = os.path.join(intake(), "bd019")
    os.makedirs(base, exist_ok=True)
    out = os.path.join(REPO, "evidence", "BD-019", "pages.jsonl")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    for item, urls in PAGES.items():
        for u in urls:
            utc = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
            status, body, err = 0, b"", None
            try:
                with urllib.request.urlopen(urllib.request.Request(u, headers={"User-Agent": UA}), timeout=40) as r:
                    status, body = r.status, r.read(20_000_000)
            except urllib.error.HTTPError as e:
                status = e.code
            except Exception as e:
                err = type(e).__name__
            d = subprocess.run(["b3sum", "--no-names"], input=body, capture_output=True).stdout.decode().strip() if body else None
            if body:
                with open(os.path.join(base, d + ".bin"), "wb") as fh:
                    fh.write(body)
            m = re.search(rb"<title[^>]*>(.*?)</title>", body[:60000], re.S | re.I)
            rec = {"act": "watch_checked", "role": "delivery lead", "item": item, "url": u, "utc": utc,
                   "http_status": status, "bytes": len(body), "artefact_digest": ("blake3:" + d) if d else None,
                   "error": err, "title": m.group(1).decode("utf8", "replace").strip()[:120] if m else ""}
            with open(out, "a", encoding="utf-8") as fh:
                fh.write(json.dumps(rec, sort_keys=True) + "\n")
            print(status, len(body), rec["title"][:70], "|", u[:70])


if __name__ == "__main__":
    main()
