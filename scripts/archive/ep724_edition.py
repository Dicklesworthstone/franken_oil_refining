#!/usr/bin/env python3
"""Archive the STB EP 724 consolidated workbooks advertised by the current publisher index.

Used by scripts/e2e/bd_003_ep724.sh --supplementary. The WK0-10 snapshot remains
the record of the first capture. Each sweep writes its own supplementary receipt.
"""
import argparse
import datetime as dt
import io
import json
from pathlib import Path
import re
import tempfile
import urllib.parse
import zipfile
import zlib

import forl_archive as archive


EDITION = re.compile(r"EP\s*724\s+Consolidated\s+Data\s+through\s+(\d{4}-\d{2}-\d{2})\.xlsx", re.I)


def edition_date(url):
    name = urllib.parse.unquote(urllib.parse.urlsplit(url).path.rsplit("/", 1)[-1])
    match = EDITION.fullmatch(name)
    if match:
        try:
            return dt.date.fromisoformat(match[1]).isoformat()
        except ValueError:
            pass
    return None


def retrieve(intake, url, *, workbook=False):
    meta, data = archive.fetch(url)
    receipt = {"url": url, "retrieved_utc": archive.utcnow(), **meta}
    if not data:
        receipt.setdefault("error", "empty response")
        return receipt, None
    if workbook:
        try:
            with zipfile.ZipFile(io.BytesIO(data)) as book:
                for member in ("[Content_Types].xml", "xl/workbook.xml"):
                    book.getinfo(member)
                if book.testzip() is not None:
                    raise zipfile.BadZipFile("corrupt workbook member")
        except (zipfile.BadZipFile, KeyError, RuntimeError, EOFError, zlib.error):
            receipt["error"] = "response is not an XLSX workbook"
            return receipt, None
    receipt.update(blake3=archive.store(intake, data), byte_len=len(data))
    return receipt, data


def capture(args):
    budget = archive.declared_budget(args)
    rows = [r for r in archive.load_registry(args.registry) if r["snapshot_id"] == "WK0-10"]
    if (len(rows) != 1 or rows[0].get("source_ids") != ["FED-25"]
            or not rows[0].get("rights_link") or not rows[0].get("terms_url")
            or rows[0].get("status") not in {"Captured", "Partial"}):
        archive.refuse(902, "registry_load_rejected", 5, reason="expected the FED-25 snapshot for WK0-10")
    row = rows[0]
    intake = archive.valid_intake(args.intake, create=True)
    parent = Path(args.evidence) / "supplementary"
    parent.mkdir(parents=True, exist_ok=True)
    started = archive.utcnow()
    run = Path(tempfile.mkdtemp(prefix="edition-" + started.replace(":", "") + "-", dir=parent))
    index, page = retrieve(intake, row["url"])
    terms, _ = retrieve(intake, row["terms_url"])
    missing = [r["url"] for r in (index, terms) if "blake3" not in r]
    editions, files = [], []
    if page is not None:
        base = index.get("final_url") or row["url"]
        origin = urllib.parse.urlsplit(base)[:2]
        for url in archive.index_links(page, base):
            through = edition_date(url)
            if not through or urllib.parse.urlsplit(url)[:2] != origin:
                continue
            receipt, data = retrieve(intake, url, workbook=True)
            receipt["through_date"] = through
            editions.append(receipt)
            if data is None:
                missing.append(url)
            else:
                files.append({"path": archive.path_of(url), "blake3": receipt["blake3"],
                              "byte_len": receipt["byte_len"], "part": "FED-25"})
        if not editions:
            missing.append("required: publisher index offers no dated EP724 consolidated workbook")
    report = {"snapshot_id": "WK0-10", "source_id": "FED-25", "prior_manifest": row["manifest"],
              "rights_link": row["rights_link"], "intake": "file://" + intake, "budget": budget,
              "retrieved_utc": started, "index": index, "terms": terms, "editions": editions,
              "missing": missing, "status": "Partial" if missing else "Captured",
              "manifest": archive.manifest_digest(files)}
    archive.write_text_atomic(run / "manifest.txt", archive.canonical_manifest(files))
    archive.write_text_atomic(run / "capture.json", json.dumps(report, sort_keys=True, indent=2) + "\n")
    print(json.dumps({"status": report["status"], "edition_count": len(files),
                      "receipt": str(run / "capture.json"), "row_rewritten": False}))
    return 5 if missing else 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("intake", "registry", "evidence"):
        parser.add_argument("--" + name, required=True)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name)
    raise SystemExit(capture(parser.parse_args()))
