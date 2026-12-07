#!/usr/bin/env python3
"""BD-005: capture GHGRP Subparts Y, C, P and MM for RY2010–RY2023, the EPA-14 files and the EIP FOIA RY2024 set
as snapshot WK0-02 (plan §49.7 Order 4; SRC:EPA-11..-14 plus the quarantine-only part local:EIP-FOIA-RY2024).

Parts (bead BD-005 "Manifest structure"):
  EPA-11:Y:RY<yyyy>, EPA-12:C:RY<yyyy>, EPA-12:P:RY<yyyy>, EPA-13:MM:RY<yyyy>   one per (RY, subpart): 56 for 2010–2023
  EPA-12:C:unit-fuel-zip   EPA's multi-year Subpart C "Emissions by Unit and Fuel Type" zip. It spans every RY, so it
                           is its own sub-manifest rather than being copied into 14 of them.
  EPA-14                   the data-sets page, the 2023 data summary spreadsheets and the parent-company file
  local:EIP-FOIA-RY2024    the EIP FOIA set, its own vintage and rights record, bytes in the quarantine store only

Each (RY, subpart) part holds one Envirofacts CSV extract per table the Envirofacts metadata service lists for that
subpart (the table list is enumerated at capture and archived), plus ghg.pub_dim_facility in the Y part, which the
plan's EPA-11 route names. Envirofacts sends no row count, so each extract of N rows is reconciled by paging: rows
N:N must return one row and N+1:N+1 none. An extract that does not reconcile is fetched again once, then named
missing. Exit codes are forl_archive's: 0 Captured, 2 refused before work, 5 Partial, 8 a changed replay.
"""
import argparse
import concurrent.futures as cf
import csv
import html
import io
import json
import os
import re
import sys
import threading
import time
import urllib.parse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

SUBPARTS = (("Y", "EPA-11", "y_"), ("C", "EPA-12", "c_"), ("P", "EPA-12", "p_"), ("MM", "EPA-13", "mm_"))
EXTRA_TABLES = {"Y": ["pub_dim_facility"]}  # named by the plan's EPA-11 route; facility dimension, all facilities
YEAR_COLUMN = {"pub_dim_facility": "year"}
EPA14_FILES = ("2023_data_summary_spreadsheets.zip", "ghgp_data_parent_company.xlsb")
C_ZIP = "emissions_by_unit_and_fuel_type_c_d_aa.zip"
FOIA_PART = "local:EIP-FOIA-RY2024"
C_ZIP_PART = "EPA-12:C:unit-fuel-zip"
EPA_RIGHTS = ("Appendix I SRC:EPA-11 (P0 API A/RA), SRC:EPA-12 (P1 API A/RA), SRC:EPA-13 (P0 API A/RA), SRC:EPA-14 "
              "(P1 PAGE A/RA); D10-v2 Rights A/RA; sources.toml rows pending BD-035")
FOIA_RIGHTS = ("No catalogue row yet (next free id SRC:EPA-36, §49.2). Underlying records released by EPA under FOIA; "
               "EIP's page footer reads 'All Rights Reserved' and EIP publishes no terms page. Quarantine capture only "
               "{Fetch, Retain} (FE-37): an analysis read refuses 508 use_grant_missing until a UseGrant is recorded")


def csv_rows(data, *, year_column=None, year=None):
    """Data rows in a CSV body (the header excluded); an empty body is zero rows."""
    if not data.strip():
        return 0
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        text = data.decode("latin-1")
    reader = csv.reader(io.StringIO(text, newline=""), strict=True)
    header = next(reader, None)
    if not header:
        raise ValueError("missing CSV header")
    fields = [name.strip().lower() for name in header]
    if year_column and fields.count(year_column) != 1:
        raise ValueError(f"expected one {year_column} column")
    year_index = fields.index(year_column) if year_column else None
    n = 0
    for row in reader:
        if len(row) != len(header):
            raise ValueError(f"CSV record {n + 1} has the wrong number of fields")
        if year_index is not None and row[year_index].strip() != str(year):
            raise ValueError(f"CSV record {n + 1} is outside reporting year {year}")
        n += 1
    return n


class Run:
    def __init__(self, a, intake, quarantine, log, common):
        self.a, self.intake, self.quarantine, self.log, self.common = a, intake, quarantine, log, common
        self.objects, self.missing, self.lock = [], [], threading.Lock()
        self.retained_tables = {}
        self.reused_tables = 0
        self.legacy_tables = False

    def take(self, url, kind, part, store_in=None, **extra):
        meta, data = fa.fetch(url, timeout=self.a.timeout, attempts=self.a.attempts)
        return self.keep(url, kind, part, meta, data, store_in, **extra)

    def keep(self, url, kind, part, meta, data, store_in=None, **extra):
        if data is None:
            with self.lock:
                self.missing.append({"url": url, "part": part, "reason": meta.get("error") or "unfetched"})
            self.log.write(event="object_unfetched", **self.common, url=url, kind=kind, part=part, **meta, **extra)
            return None
        h = fa.store(store_in or self.intake, data)
        o = {"url": url, "kind": kind, "part": part, "blake3": h, "byte_len": len(data),
             "last_modified": meta.get("last_modified") or "", "retrieved_utc": fa.utcnow(), **extra}
        with self.lock:
            self.objects.append(o)
        self.log.write(event="fetched", **self.common, url=url, kind=kind, part=part, **meta, byte_len=len(data),
                       blake3=h, intake_locator=f"blake3/{h[:2]}/{h}", **extra)
        return data

    def page_probes(self, base, col, year, n):
        probes = []
        for rng, want in (((f"{n}:{n}", 1), (f"{n + 1}:{n + 1}", 0)) if n else ((f"1:1", 0),)):
            pm, pd = fa.fetch(f"{base}/{rng}/CSV", timeout=self.a.timeout, attempts=self.a.attempts)
            probe = {"rows": rng, "want": want, "got": None, "http_status": pm.get("http_status")}
            if pd is not None:
                try:
                    probe["got"] = csv_rows(pd, year_column=col, year=year)
                except (ValueError, csv.Error) as exc:
                    probe["error"] = str(exc)
            probes.append(probe)
        return probes

    def try_retained(self, base, url, part, table, col, year):
        cached = self.retained_tables.get((part, fa.path_of(url)))
        if cached is None:
            return False
        digest = cached["blake3"]
        path = fa.blob_path(self.intake, digest)
        try:
            with open(path, "rb") as fh:
                data = fh.read()
        except FileNotFoundError:
            return False
        if fa.b3_bytes(data) != digest or len(data) != cached["byte_len"]:
            fa.refuse(505, "digest_mismatch", 8, object=path)
        try:
            count = csv_rows(data, year_column=col, year=year)
        except (ValueError, csv.Error) as exc:
            self.log.write(event="retained_table_invalid", **self.common, url=url, reason=str(exc))
            return False
        if self.legacy_tables:
            probes = self.page_probes(base, col, year, count)
            self.log.write(event="legacy_table_probes", **self.common, url=url, probes=probes)
            if not all(p["got"] == p["want"] for p in probes):
                return False
        obj = {"url": url, "kind": "envirofacts_table", "part": part, "blake3": cached["blake3"],
               "byte_len": cached["byte_len"], "table": table, "rows": count, "retrieved_utc": cached["retrieved_utc"]}
        with self.lock:
            self.objects.append(obj)
            self.reused_tables += 1
        self.log.write(event="table_reused", **self.common, **obj)
        return True

    def table(self, job):
        """One Envirofacts extract, reconciled by paging; fetched again once if it does not reconcile."""
        year, sp, part, table = job
        col = YEAR_COLUMN.get(table, "reporting_year")
        base = f"{self.a.envirofacts}/ghg.{table}/{col}/equals/{year}"
        url = base + "/CSV"
        if self.try_retained(base, url, part, table, col, year):
            return
        for attempt in (1, 2):
            time.sleep(self.a.delay)
            meta, data = fa.fetch(url, timeout=self.a.timeout, attempts=self.a.attempts)
            if data is None:
                break
            try:
                n = csv_rows(data, year_column=col, year=year)
            except (ValueError, csv.Error) as exc:
                reason = f"invalid extract: {exc}"
                self.log.write(event="invalid_table_response", **self.common, url=url, part=part,
                               reason=reason, attempt=attempt)
                continue
            probes = self.page_probes(base, col, year, n)
            ok = all(p["got"] == p["want"] for p in probes)
            if ok:
                self.keep(url, "envirofacts_table", part, meta, data, table=table, reporting_year=year, subpart=sp,
                          rows=n, reconciled=True, probes=probes, query=urllib.parse.urlsplit(url).path)
                return
            reason = f"row count not reconciled ({n} rows; probes {probes})"
            self.log.write(event="row_count_unreconciled", **self.common, url=url, part=part, rows=n, probes=probes,
                           attempt=attempt)
        else:
            meta = {"error": f"after 2 fetches: {reason}"}
            data = None
        self.keep(url, "envirofacts_table", part, meta, None, table=table, reporting_year=year, subpart=sp)


def drive_files(folder_html):
    """(file id, name) for each file a public Google Drive folder page lists."""
    out = {}
    for m in re.finditer(r'data-id="([A-Za-z0-9_-]{20,})"', folder_html):
        n = re.search(r'(?:data-tooltip|aria-label)="([^"]+?\.(?:xlsx|xlsb|xls|csv|zip|pdf|docx?|txt))', folder_html[m.start():m.start() + 3000])
        if n:
            out.setdefault(m.group(1), html.unescape(n.group(1)))
    return sorted(out.items(), key=lambda kv: kv[1])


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
    tools.update(capturer="scripts/archive/ghgrp_capture.py", capturer_blake3=fa.b3_files([me])[me])
    rows = fa.load_registry(a.registry)
    prior = next((r for r in rows if r["snapshot_id"] == a.snapshot_id), None)
    replay = prior is not None and prior.get("status") == "Captured"
    log_path = (os.path.join(a.evidence, "supplementary", fa.utcnow().replace(":", ""), "capture.jsonl") if prior
                else os.path.join(a.evidence, "capture.jsonl"))
    log = fa.Log(log_path)
    started, common = fa.utcnow(), {"snapshot_id": a.snapshot_id}
    years = list(range(a.first_year, a.last_year + 1))
    log.write(event="capture_start", **common, intake="file://" + intake, quarantine_intake="file://" + quarantine,
              budget=bud, tools=tools, years=[years[0], years[-1]])
    run = Run(a, intake, quarantine, log, common)

    # 1. the table inventory, enumerated from the Envirofacts metadata service and archived
    meta, inv = fa.fetch(a.inventory_url, timeout=a.timeout, attempts=a.attempts)
    if inv is None:
        log.write(event="inventory_unfetched", **common, url=a.inventory_url, **meta)
        print(json.dumps({"refused": True, "reason": "table inventory unreachable; nothing to enumerate", **meta}))
        return 5
    inv_hex = fa.store(intake, inv)
    listed = json.loads(inv)
    if a.resume_tables:
        foia = next((p for p in (prior or {}).get("parts", []) if p.get("part") == FOIA_PART), {})
        if (not prior or prior.get("status") != "Partial" or prior.get("stores")
                or not foia.get("quarantine") or foia.get("intake") != "file://" + quarantine
                or foia.get("terms_url") != a.eip_url
                or prior.get("reporting_years") != [years[0], years[-1]]
                or prior.get("intake") != "file://" + intake
                or prior.get("url") != a.datasets_url
                or prior.get("table_inventory") != "blake3:" + inv_hex
                or (prior.get("envirofacts_url") is not None and prior["envirofacts_url"] != a.envirofacts)
                or prior.get("terms_url") != a.epa_terms_url):
            fa.refuse(902, "registry_load_rejected", 2,
                      reason="resume-tables requires the original Partial capture scope, endpoints and inventory")
        if fa.manifest_digest(prior["files"]) != prior.get("manifest"):
            fa.refuse(505, "digest_mismatch", 8, object="prior manifest")
        # Older rows only have exact per-object retrieval times in the capture log.
        # An undated object is fetched again instead of backdating it to the start of the run.
        receipts = {}
        if any("retrieved_utc" not in f for f in prior["files"]):
            try:
                with open(os.path.join(a.evidence, "capture.jsonl"), encoding="utf-8") as fh:
                    for line in fh:
                        event = json.loads(line)
                        if (event.get("snapshot_id") == a.snapshot_id and event.get("event") == "fetched"
                                and event.get("kind") == "envirofacts_table"):
                            receipts[event["part"], fa.path_of(event["url"]), event["blake3"]] = event["utc"]
            except FileNotFoundError:
                pass
        for f in prior["files"]:
            if not re.fullmatch(r"EPA-1[123]:(?:Y|C|P|MM):RY\d{4}", f["part"]):
                continue
            if not re.fullmatch(r"[0-9a-f]{64}", f["blake3"]):
                fa.refuse(505, "digest_mismatch", 8, object=f["path"])
            key = (f["part"], f["path"])
            when = f.get("retrieved_utc") or receipts.get((*key, f["blake3"]))
            if when:
                run.retained_tables[key] = dict(f, retrieved_utc=when)
        run.legacy_tables = prior.get("table_validation") != 1
    tables = {}
    for sp, _, prefix in SUBPARTS:
        tables[sp] = sorted({t["table_name"] for t in listed if t.get("active") and t["table_name"].startswith(prefix)}
                            | set(EXTRA_TABLES.get(sp, [])))
    log.write(event="enumeration", **common, url=a.inventory_url, blake3=inv_hex, byte_len=len(inv),
              tables={k: v for k, v in tables.items()}, counts={k: len(v) for k, v in tables.items()})

    # 2. terms: EPA's disclaimers page for the EPA parts
    epa_terms = run.take(a.epa_terms_url, "terms", "terms")
    epa_terms_hex = fa.b3_bytes(epa_terms) if epa_terms is not None else ""
    if a.resume_tables and prior.get("terms_snapshot") and prior["terms_snapshot"] != "blake3:" + epa_terms_hex:
        fa.refuse(506, "resume_terms_unverified", 5, prior_terms=prior["terms_snapshot"],
                  fetched_terms="blake3:" + epa_terms_hex if epa_terms_hex else None)
    run.objects = [o for o in run.objects if o["kind"] != "terms"]  # terms are the terms_snapshot, not a part file

    # 3. the 56 (RY, subpart) parts, in parallel within the declared cores
    jobs = [(y, sp, f"{src}:{sp}:RY{y}", t) for y in years for sp, src, _ in SUBPARTS for t in tables[sp]]
    log.write(event="jobs", **common, count=len(jobs))
    done = [0]

    def work(job):
        run.table(job)
        with run.lock:
            done[0] += 1
            if done[0] % 25 == 0 or done[0] == len(jobs):
                print(f"progress {done[0]}/{len(jobs)}", file=sys.stderr, flush=True)

    with cf.ThreadPoolExecutor(max(1, int(float(bud["cores"])))) as ex:
        list(ex.map(work, jobs))

    # 4. the data-sets page: EPA-14 files and the Subpart C zip, at the URLs the page links
    page = run.take(a.datasets_url, "datasets_page", "EPA-14")
    links = {}
    if page is not None:
        for h in fa.HREF_RE.findall(page.decode("utf-8", "replace")):
            u = urllib.parse.urljoin(a.datasets_url, html.unescape(h).strip())
            links.setdefault(os.path.basename(urllib.parse.urlsplit(u).path), u)
    for name in EPA14_FILES + (C_ZIP,):
        url = links.get(name) or a.plan_url_base + name
        run.take(url, "datasets_file", C_ZIP_PART if name == C_ZIP else "EPA-14", found_on_page=name in links)

    # 5. the EIP FOIA RY2024 set, quarantine store only
    eip = run.take(a.eip_url, "foia_landing_page", FOIA_PART, store_in=quarantine)
    foia_request, folder = "", None
    if eip is not None:
        t = eip.decode("utf-8", "replace")
        folder = next((urllib.parse.urljoin(a.eip_url, html.unescape(h).strip()) for h in fa.HREF_RE.findall(t)
                       if "/drive/folders/" in h), None)
    log.write(event="foia_folder", **common, folder=folder)
    files_listed = []
    if folder:
        fp = run.take(folder, "foia_folder_listing", FOIA_PART, store_in=quarantine)
        if fp is not None:
            files_listed = drive_files(fp.decode("utf-8", "replace"))
            log.write(event="foia_listing", **common, files=[{"id": i, "name": n} for i, n in files_listed])
            for fid, name in files_listed:
                run.take(a.drive_download.format(id=fid), "foia_file", FOIA_PART, store_in=quarantine, drive_name=name)
                m = re.search(r"\d{4}-EPA-\d{4,6}", name)
                foia_request = foia_request or (m.group(0) if m else "")
        if not files_listed:
            run.missing.append({"url": folder, "part": FOIA_PART, "reason": "the folder lists no files"})
    elif eip is not None:
        run.missing.append({"url": a.eip_url, "part": FOIA_PART, "reason": "the EIP page links no download folder"})
    eip_hex = fa.b3_bytes(eip) if eip is not None else ""

    # 6. parts, index, manifests and the row
    part_names = [f"{src}:{sp}:RY{y}" for y in years for sp, src, _ in SUBPARTS] + [C_ZIP_PART, "EPA-14", FOIA_PART]
    files = [{"path": fa.path_of(o["url"]), "byte_len": o["byte_len"], "blake3": o["blake3"], "part": o["part"],
              "retrieved_utc": o["retrieved_utc"]}
             for o in run.objects]
    parts = []
    for p in part_names:
        pf = [f for f in files if f["part"] == p]
        pm = sorted(m["url"] for m in run.missing if m["part"] == p)
        terms = ("blake3:" + eip_hex if eip_hex else "") if p == FOIA_PART else ("blake3:" + epa_terms_hex if epa_terms_hex else "")
        st = "Captured" if pf and not pm and terms else "Partial"
        entry = {"part": p, "manifest": fa.manifest_digest(pf), "terms_snapshot": terms, "status": st, "missing": pm,
                 "file_count": len(pf), "byte_total": sum(f["byte_len"] for f in pf)}
        if re.match(r"EPA-1[123]:", p) and ":RY" in p:
            sp = p.split(":")[1]
            got = {o["table"]: o["rows"] for o in run.objects if o["part"] == p and o["kind"] == "envirofacts_table"}
            entry.update(enumerated_from="blake3:" + inv_hex, tables=len(tables[sp]),
                         rows=sum(got.values()), tables_with_rows=sum(1 for v in got.values() if v))
        if p == FOIA_PART:
            entry.update(intake="file://" + quarantine, quarantine=True, grant="QuarantineCapture {Fetch, Retain}",
                         vintage="RY2024", source="EIP FOIA", foia_request=foia_request, rights_record=FOIA_RIGHTS,
                         catalogue_id_pending="SRC:EPA-36", terms_url=a.eip_url)
        parts.append(entry)
    missing = sorted(m["url"] for m in run.missing)
    status = "Captured" if all(p["status"] == "Captured" for p in parts) and epa_terms_hex else "Partial"
    index = {"snapshot_id": a.snapshot_id, "objects": sorted(
        [{"url": o["url"], "part": o["part"], "kind": o["kind"]} for o in run.objects]
        + [{"url": m["url"], "part": m["part"], "kind": "unfetched"} for m in run.missing if m["url"] != a.epa_terms_url],
        key=lambda x: (x["part"], x["url"]))}
    index_hex = fa.store(intake, (json.dumps(index, indent=1, sort_keys=True) + "\n").encode())
    md = fa.manifest_digest(files)
    row = {"snapshot_id": a.snapshot_id, "source_ids": ["EPA-11", "EPA-12", "EPA-13", "EPA-14", FOIA_PART],
           "url": a.datasets_url, "retrieved_utc": started, "status": status, "missing": missing,
           "index_snapshot": "blake3:" + index_hex, "index_count": len(index["objects"]), "file_count": len(files),
           "byte_total": sum(f["byte_len"] for f in files), "manifest": md, "terms_url": a.epa_terms_url,
           "terms_snapshot": ("blake3:" + epa_terms_hex) if epa_terms_hex else "", "rights_link": EPA_RIGHTS,
           "intake": "file://" + intake, "stores": [], "budget": bud, "tools": tools, "index_kind": "explicit",
           "table_validation": 1, "envirofacts_url": a.envirofacts,
           "table_inventory": "blake3:" + inv_hex, "reporting_years": [years[0], years[-1]],
           "tables_by_subpart": {k: v for k, v in tables.items()}, "flight_used": False,
           "files": files, "parts": parts}
    row = fa.store_file_retrievals(row)
    if a.resume_tables:
        row["prior_manifest"] = prior["manifest"]
        # Keep a transient outage at a previously captured source from discarding its evidence.
        previous = {(f["part"], f["path"]) for f in prior["files"]}
        current = {(f["part"], f["path"]) for f in files}
        if previous - current or (prior.get("terms_snapshot") and not row["terms_snapshot"]):
            fa.refuse(506, "resume_would_lose_objects", 5,
                      missing=sorted(previous - current), prior_manifest=prior["manifest"])
        if (md == prior["manifest"] and row["terms_snapshot"] == prior.get("terms_snapshot")
                and row["missing"] == prior.get("missing") and status == "Partial"):
            log.write(event="resume_no_progress", **common, manifest=md)
            print(json.dumps({"status": status, "manifest": md, "row_rewritten": False,
                              "tables_reused": run.reused_tables, "log": log_path}))
            return 5
    line = f"{md}  {a.snapshot_id}  files={len(files)}  bytes={row['byte_total']}  status={status}\n"
    parts_text = "".join(f"{p['manifest']}  {p['part']}  files={p['file_count']}  status={p['status']}\n" for p in parts)
    summary = {"status": status, "manifest": md, "files": len(files), "bytes": row["byte_total"], "parts": len(parts),
               "parts_captured": sum(1 for p in parts if p["status"] == "Captured"), "missing": len(missing),
               "foia_files": len(files_listed), "tables_reused": run.reused_tables, "log": log_path}
    if replay:
        sup = os.path.dirname(log_path)
        fa.write_text_atomic(os.path.join(sup, "manifest.txt"), fa.canonical_manifest(files))
        fa.write_text_atomic(os.path.join(sup, "manifest.blake3"), line)
        fa.write_text_atomic(os.path.join(sup, "parts.blake3"), parts_text)
        same = (status == "Captured" and md == prior.get("manifest")
                and row["terms_snapshot"] == prior.get("terms_snapshot")
                and row["table_inventory"] == prior.get("table_inventory"))
        log.write(event="capture_end", **common, replay=True, identical=same, prior_manifest=prior.get("manifest"),
                  manifest=md, status=status)
        print(json.dumps({"replay": True, "identical": same, "prior_manifest": prior.get("manifest"), **summary},
                         indent=1, sort_keys=True))
        return 0 if same else 8
    if prior is not None:
        log.write(event="row_superseded", **common, prior_status=prior.get("status"), prior_manifest=prior.get("manifest"))
    fa.publish_snapshots(a.registry, [row], {a.snapshot_id: prior})
    for part in parts:
        name = part["part"]
        part_files = [f for f in files if f["part"] == name]
        root = quarantine if name == FOIA_PART else intake
        fa.write_text_atomic(os.path.join(root, "manifests", a.snapshot_id, name.replace(":", "_") + ".txt"),
                             fa.canonical_manifest(part_files))
    fa.write_text_atomic(os.path.join(a.evidence, "manifest.blake3"), line)
    fa.write_text_atomic(os.path.join(a.evidence, "parts.blake3"), parts_text)
    log.write(event="capture_end", **common, status=status, manifest=md, files=len(files), missing=missing)
    print(json.dumps(summary, indent=1, sort_keys=True))
    return 0 if status == "Captured" else 5


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--snapshot-id", default="WK0-02")
    p.add_argument("--resume-tables", action="store_true",
                   help="reuse verified Envirofacts tables from a Partial run; retry gaps and refresh other sources")
    p.add_argument("--first-year", type=int, default=2010)
    p.add_argument("--last-year", type=int, default=2023)
    p.add_argument("--envirofacts", default="https://data.epa.gov/efservice")
    p.add_argument("--inventory-url",
                   default="https://data.epa.gov/dmapservice/metadata.qb_subject_area_tables/table_schema/equals/ghg/JSON")
    p.add_argument("--datasets-url", default="https://www.epa.gov/ghgreporting/data-sets")
    p.add_argument("--plan-url-base", default="https://www.epa.gov/system/files/other-files/2024-10/",
                   help="the RR5 route, used only for a file the data-sets page no longer links")
    p.add_argument("--epa-terms-url", default="https://www.epa.gov/web-policies-and-procedures/epa-disclaimers")
    p.add_argument("--eip-url", default="https://environmentalintegrity.org/2024-greenhouse-gas-reporting-program-data/")
    p.add_argument("--drive-download", default="https://drive.usercontent.google.com/download?id={id}&export=download")
    p.add_argument("--delay", type=float, default=0.2)
    p.add_argument("--timeout", type=int, default=600)
    p.add_argument("--attempts", type=int, default=5)
    for k in ("--intake", "--quarantine-intake", "--registry", "--evidence"):
        p.add_argument(k, required=True)
    p.add_argument("--cores")
    p.add_argument("--mem-gb")
    p.add_argument("--wall-min")
    a = p.parse_args(argv)
    try:
        return cmd_capture(a)
    except fa.Refusal as r:
        return r.code


if __name__ == "__main__":
    sys.exit(main())
