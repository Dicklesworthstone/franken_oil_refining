#!/usr/bin/env python3
"""BD-008.1: ingest locally downloaded HIFLD Open DataLumos files into quarantine.

Start with hifld_open_datalumos_index.xlsx from project 241367 V1 and its terms
page. Supply the publisher worksheet and headers for layer ID, title and project
link. The untouched workbook is the denominator; every nonempty row must parse.
Requires openpyxl and b3sum. Downloads and terms acceptance occur at DataLumos.

Optional --deliveries is a JSON object keyed by the workbook layer ID. Each
delivery has a "family" (refinery, pol_terminal, pipeline or optional), and
"files", a list of {"kind": "terms"|"schema"|"data", "path": "relative/file",
"url": "<versioned DataLumos file or terms URL>", "byte_len": 123}. Paths are
relative to the deliveries file. Include every file belonging to the layer.
Missing deliveries remain unclassified. Optional data is admitted in layer ID
order, as a whole layer, after the petroleum families. Terms and schemas are
retained independently of the optional data budget.

The report describes staged coverage only. This command makes no assertion that
all publisher files were enumerated, that missing originals are gone or that a
mirror is eligible. It never publishes a WK0-05 registry row. Without
--deliveries, exit 0 means the inventory has the expected number of rows. In
delivery mode, it also requires a classification, terms and schema for every
layer, and retained data for all declared petroleum layers across all three
families. Optional data may be inventory-only or excluded by the budget.
"""
import argparse
import json
import math
import os
import re
import shutil
import sys
import tempfile
import zipfile
from pathlib import Path
from urllib.parse import parse_qs, quote, urlsplit

import forl_archive as fa

INDEX_URL = ("https://www.datalumos.org/datalumos/project/241367/version/V1/view"
             "?path=/datalumos/241367/fcr:versions/V1/hifld_open_datalumos_index.xlsx&type=file")
PROJECT = re.compile(r"/datalumos/project/([0-9]+)(?:/version/(V[0-9]+))?(?:/|$)")
FAMILIES = {"refinery", "pol_terminal", "pipeline", "optional"}
EXPECTED_LAYERS = 415


def project(url):
    if not isinstance(url, str) or any(ord(c) < 32 for c in url):
        raise ValueError("expected a DataLumos project URL")
    u = urlsplit(url)
    match = PROJECT.match(u.path)
    if u.scheme == "https" and u.netloc in {"www.datalumos.org", "datalumos.org"} and match:
        return match.groups()
    doi = re.fullmatch(r"/10\.3886/E([0-9]+)(V[0-9]+)", u.path, re.I)
    if u.scheme == "https" and u.netloc == "doi.org" and doi:
        return doi[1], doi[2].upper()
    raise ValueError(f"unrecognized DataLumos project locator: {url!r}")


def read_inventory(workbook, sheet, headers):
    from openpyxl import load_workbook

    book = load_workbook(workbook, read_only=False, data_only=True)
    try:
        rows = iter(book[sheet].iter_rows())
        names = [cell.value for cell in next(rows, ())]
        if len(set(headers)) != 3 or any(names.count(h) != 1 for h in headers):
            raise ValueError("layer ID, title and project must name distinct, unique workbook columns")
        columns = [names.index(name) for name in headers]
        layers = {}
        for rowno, cells in enumerate(rows, 2):
            if all(cell.value is None for cell in cells):
                continue
            ident, title, link = (cells[i] for i in columns)
            key = "" if ident.value is None else str(ident.value).strip()
            url = link.hyperlink.target if link.hyperlink else link.value
            if not key or key in layers or not isinstance(title.value, str) or not title.value.strip():
                raise ValueError(f"missing or duplicate layer identity or missing title at row {rowno}")
            if url:
                project(url)
            layers[key] = {"id": key, "title": title.value.strip(), "project_url": url}
        if not layers:
            raise ValueError("inventory contains no layers")
        return layers
    finally:
        book.close()


def checked_files(deliveries, layers, base):
    if not isinstance(deliveries, dict) or set(deliveries) - layers.keys():
        raise ValueError("delivery refers to a layer outside the publisher inventory")
    checked = {}
    for key, item in deliveries.items():
        if not isinstance(item, dict) or item.get("family") not in FAMILIES or not isinstance(item.get("files"), list):
            raise ValueError(f"invalid delivery for {key}")
        origin = layers[key]["project_url"]
        files, seen, version = [], set(), None
        for row in item["files"]:
            if not isinstance(row, dict) or row.get("kind") not in {"terms", "schema", "data"}:
                raise ValueError(f"unknown file kind in {key}")
            kind, url, size = row["kind"], row.get("url"), row.get("byte_len")
            if not isinstance(url, str) or url in seen or type(size) is not int or size <= 0:
                raise ValueError(f"duplicate locator or invalid URL/byte_len in {key}")
            pid, rev = project(url)
            if not origin or not rev:
                raise ValueError(f"file requires a versioned project in {key}")
            origin_id, origin_rev = project(origin)
            if pid != origin_id or (origin_rev and rev != origin_rev) or (version and rev != version):
                raise ValueError(f"file project/version does not match the layer in {key}")
            if kind == "terms" and not urlsplit(url).path.endswith("/download/terms"):
                raise ValueError(f"expected the publisher terms route in {key}")
            if kind != "terms":
                route = parse_qs(urlsplit(url).query).get("path", [])
                if len(route) != 1 or not route[0].startswith(f"/datalumos/{pid}/fcr:versions/{rev}/"):
                    raise ValueError(f"file locator must identify a file within its versioned project in {key}")
            version = rev
            seen.add(url)
            name = row.get("path")
            if not isinstance(name, str) or not name or Path(name).is_absolute():
                raise ValueError(f"invalid staged file path in {key}")
            path = (base / name).resolve()
            if not path.is_relative_to(base):
                raise ValueError(f"staged file escapes the delivery directory in {key}")
            files.append((kind, url, size, path))
        checked[key] = (item["family"], sorted(files))
    return checked


def retain(intake, src, size, label, url):
    """Return a canonical manifest entry and the publisher locator for its bytes."""
    # Stage once and hash that very copy, even if an operator is refreshing the source.
    if not src.is_file() or src.stat().st_size != size:
        raise ValueError(f"missing or wrong byte length: {label}")
    with tempfile.NamedTemporaryFile(dir=intake) as tmp, src.open("rb") as origin:
        shutil.copyfileobj(origin, tmp, length=1024 * 1024)
        tmp.flush()
        if tmp.tell() != size:
            raise ValueError(f"file changed during import: {label}")
        tmp.seek(0)
        error = fa.served_type(url, tmp.read(1024)) if not urlsplit(url).path.endswith("/download/terms") else ""
        if error:
            raise ValueError(f"{label}: {error}")
        hexd = fa.b3_files([tmp.name])[tmp.name]
        dst = Path(fa.blob_path(intake, hexd))
        dst.parent.mkdir(parents=True, exist_ok=True)
        os.fchmod(tmp.fileno(), 0o400)
        try:
            os.link(tmp.name, dst)
        except FileExistsError:
            if fa.b3_files([str(dst)]).get(str(dst)) != hexd:
                fa.refuse(505, "digest_mismatch", 8, object=str(dst))
    return {"path": label, "part": "GEO-02", "byte_len": size, "blake3": hexd, "url": url}


def delivery_coverage(layers):
    """Judge staged coverage against the frozen denominator, including undeclared rows."""
    problems = {}
    for key, layer in layers.items():
        reasons = []
        family = layer["family"]
        if family is None:
            reasons.append("unclassified")
        else:
            kinds = {f["kind"] for f in layer["files"]}
            reasons.extend("missing_" + kind for kind in ("terms", "schema") if kind not in kinds)
            if family != "optional" and "data" not in kinds:
                reasons.append("missing_petroleum_data")
            if layer["missing"]:
                reasons.append("missing_declared_files")
        if reasons:
            problems[key] = reasons
    present = {layer["family"] for layer in layers.values()}
    return problems, sorted(FAMILIES - {"optional"} - present)


def capture(a):
    budget = fa.declared_budget(a)
    if any(not math.isfinite(v) or v <= 0 for v in budget.values()) or a.optional_bytes < 0:
        raise ValueError("job budgets must be positive and optional bytes nonnegative")
    root = fa.valid_intake(a.intake, create=True)
    problem = fa.quarantine_boundary(root, create=True)
    if problem:
        raise ValueError(problem)
    intake = Path(root) / fa.QUARANTINE_DIR
    files = []
    for src, label, url in [(a.terms, "index/terms.html", a.terms_url), (a.inventory, "index/hifld_open_datalumos_index.xlsx", INDEX_URL)]:
        if not src.is_file() or src.stat().st_size == 0:
            raise ValueError(f"missing or empty input: {src}")
        files.append(retain(intake, src, src.stat().st_size, label, url))
    frozen_book = fa.blob_path(intake, files[1]["blake3"])
    with open(frozen_book, "rb") as frozen:
        layers = read_inventory(frozen, a.sheet, (a.id_column, a.title_column, a.project_column))
    deliveries = {}
    if a.deliveries:
        deliveries = checked_files(json.loads(a.deliveries.read_text()), layers, a.deliveries.resolve().parent)
    remaining = a.optional_bytes
    for layer in layers.values():
        layer.update(family=None, files=[], missing=[], declared_files=[], data_status="inventory_only")
    for key, (family, rows) in deliveries.items():
        layers[key]["family"] = family
        layers[key]["declared_files"] = [{"kind": kind, "url": url, "byte_len": size} for kind, url, size, _ in rows]
    # Every schema and terms file precedes the first layer's data.
    for phase in ("metadata", "petroleum", "optional"):
        for key in sorted(deliveries):
            family, rows = deliveries[key]
            layer = layers[key]
            if phase == "metadata":
                selected = [row for row in rows if row[0] != "data"]
            else:
                if (family == "optional") != (phase == "optional"):
                    continue
                selected = [row for row in rows if row[0] == "data"]
                if not selected:
                    continue
                if not any(f["kind"] == "terms" for f in layer["files"]):
                    layer["data_status"] = "missing_terms"
                    continue
                if phase == "optional" and sum(row[2] for row in selected) > remaining:
                    layer["data_status"] = "over_budget"
                    continue
            collected = []
            for kind, url, size, path in selected:
                if not path.is_file() or path.stat().st_size != size:
                    layer["missing"].append(url)
            # A missing metadata item must not discard other available metadata.
            if phase != "metadata" and any(url in layer["missing"] for _, url, _, _ in selected):
                layer["data_status"] = "missing_files"
                continue
            for kind, url, size, path in selected:
                if url in layer["missing"]:
                    continue
                # The versioned source path can contain spaces; encode one logical path component.
                source_path = parse_qs(urlsplit(url).query).get("path", ["terms"])[0]
                label = f"layers/{quote(key, safe='')}/{kind}/{quote(source_path, safe='')}"
                record = retain(intake, path, size, label, url)
                collected.append({**record, "kind": kind})
                files.append(record)
            layer["files"].extend(collected)
            if phase != "metadata":
                layer["data_status"] = "staged_data_retained"
                if phase == "optional":
                    remaining -= sum(f["byte_len"] for f in collected)
    # Repeated logical names must resolve to the same immutable object.
    by_path = {}
    for record in files:
        previous = by_path.setdefault(record["path"], record)
        if previous != record:
            raise ValueError("conflicting bytes for one immutable source locator")
    unique = list(by_path.values())
    count_matches = len(layers) == EXPECTED_LAYERS
    mode = "deliveries" if a.deliveries else "inventory_only"
    gaps, missing_families = delivery_coverage(layers) if a.deliveries else ({}, [])
    status = "partial"
    if count_matches and not gaps and not missing_families:
        status = "declared_deliveries_complete" if a.deliveries else "inventory_complete"
    exclusions = sorted(k for k, v in layers.items() if v["data_status"] == "over_budget")
    report = {"bead": "BD-008.1", "snapshot_id": "WK0-05", "source": "SRC:GEO-02",
              "capture_mode": "QuarantineCapture", "rights": "A/RA {tu}", "imported_utc": fa.utcnow(),
              "budget": budget, "optional_bytes": a.optional_bytes, "optional_bytes_used": a.optional_bytes - remaining,
              "expected_layers": EXPECTED_LAYERS, "inventory_count": len(layers), "count_matches": count_matches,
              "mode": mode, "status": status, "delivery_gaps": gaps, "missing_families": missing_families,
              "optional_budget_exclusions": exclusions,
              "inventory": files[1], "terms_snapshot": files[0], "manifest": "blake3:" + fa.store(intake, fa.canonical_manifest(unique).encode()),
              "files": sorted(unique, key=lambda f: f["path"]), "layers": [layers[k] for k in sorted(layers)]}
    digest = fa.store(intake, json.dumps(report, sort_keys=True, separators=(",", ":")).encode())
    return {"report_blake3": "blake3:" + digest, "report": fa.blob_path(intake, digest),
            "manifest": report["manifest"], "inventory_count": len(layers), "count_matches": report["count_matches"],
            "mode": mode, "status": status, "incomplete_layers": len(gaps), "missing_families": missing_families,
            "optional_budget_exclusions": len(exclusions)}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--inventory", required=True, type=Path)
    parser.add_argument("--terms", required=True, type=Path)
    parser.add_argument("--terms-url", required=True)
    parser.add_argument("--sheet", required=True)
    for name in ("id", "title", "project"):
        parser.add_argument(f"--{name}-column", required=True)
    parser.add_argument("--deliveries", type=Path)
    parser.add_argument("--intake", required=True, help="operator archive root; objects go under its quarantine subtree")
    parser.add_argument("--optional-bytes", type=int, required=True)
    parser.add_argument("--cores", type=int)
    parser.add_argument("--mem-gb", type=float)
    parser.add_argument("--wall-min", type=float)
    args = parser.parse_args(argv)
    try:
        if project(args.terms_url) != ("241367", "V1") or not urlsplit(args.terms_url).path.endswith("/download/terms"):
            raise ValueError("inventory terms must refer to the published index version")
        result = capture(args)
    except (KeyError, ValueError, OSError, ImportError, zipfile.BadZipFile) as err:
        parser.exit(5, f"capture failed: {err}\n")
    print(json.dumps(result, sort_keys=True))
    return 5 if result["status"] == "partial" else 0


if __name__ == "__main__":
    sys.exit(main())

