#!/usr/bin/env python3
"""BD-005 cases for scripts/archive/ghgrp_capture.py against a fixture site served over real HTTP on 127.0.0.1.

The fixture server answers the routes the capture uses, shaped like the live services:
  /efservice/ghg.<table>/<col>/equals/<year>/CSV and .../<first>:<last>/CSV (Envirofacts CSV and paging, 1-indexed);
  /dmapservice/inventory (the Envirofacts table inventory, including an inactive and an unrelated table);
  /ghgreporting/data-sets and /system/files/... (EPA's data-sets page and its files); /disclaimers (EPA terms);
  /eip (the EIP page), /drive/folders/F (a Drive-style folder page) and /download?id=... (file bytes).
A case can make an extract short (the full CSV drops its last row while paging still sees it), fail a table with
HTTP 500, drop a link, or drop the FOIA folder. Nothing is mocked. The cases never delete or overwrite a file: each
case writes into a fresh tests/.work/bd_005/<run>/<case>/ directory.
Run: python3 scripts/archive/test_bd_005.py
"""
import http.server
import io
import json
import zipfile
import os
import re
import stat
import subprocess
import sys
import threading
import time
import unittest
import urllib.parse

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "ghgrp_capture.py")
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
WORK = os.path.join(ROOT, "tests", ".work", "bd_005", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "2", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402


def zip_bytes(name, text):
    """A real zip container (one member, fixed timestamp): bytes that carry the signature their name claims."""
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr(zipfile.ZipInfo(name, date_time=(2026, 11, 29, 0, 0, 0)), text)
    return buf.getvalue()

INVENTORY = [{"table_name": n, "table_schema": "ghg", "active": act} for n, act in (
    ("y_subpart_level_information", True), ("y_flare_information", True), ("y_retired_table", False),
    ("c_subpart_level_information", True), ("p_subpart_level_info", True), ("mm_subpart_level_information", True),
    ("w_unrelated_subpart", True))]
ROWS = {"y_subpart_level_information": 3, "y_flare_information": 2, "c_subpart_level_information": 5,
        "p_subpart_level_info": 1, "mm_subpart_level_information": 2, "pub_dim_facility": 4}
FILES = {"2023_data_summary_spreadsheets.zip": zip_bytes("summary.xlsx", b"summary"), "ghgp_data_parent_company.xlsb": b"xlsb parent",
         "emissions_by_unit_and_fuel_type_c_d_aa.zip": zip_bytes("unit_fuel.xlsx", b"unit fuel")}
FOIA = {"1mxxFoiaWorkbookId0000000000": ("2024_GHGRP_Direct_Emitter_Summary_Data_EIP.xlsx", b"PK foia workbook"),
        "12fJCloseOutLetterId00000000": ("2025-EPA-07958 Close Out Letter (SL).pdf", b"%PDF-1.6 close out")}


def table_csv(table, year, first=None, last=None, short=False):
    n = 0 if (table, year) == ("y_flare_information", 2022) else ROWS[table]  # one zero-row extract
    col = "year" if table == "pub_dim_facility" else "reporting_year"
    rows = [f'{1000000 + i},"Facility {i}, Unit ""A""\nline two",{year}' for i in range(1, n + 1)]
    if first is not None:
        rows = rows[first - 1:last]
    elif short:
        rows = rows[:-1]
    if not rows:
        return b""
    return ("facility_id,facility_name," + col + "\n" + "\n".join(rows) + "\n").encode()


class Handler(http.server.BaseHTTPRequestHandler):
    cfg = {}

    def log_message(self, *a):
        pass

    def send(self, code, body, ctype="text/html"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        c, u = self.cfg, urllib.parse.urlsplit(self.path)
        path, q = u.path, urllib.parse.parse_qs(u.query)
        c.setdefault("requests", []).append(path)
        m = re.match(r"/efservice/ghg\.([a-z0-9_]+)/([a-z_]+)/equals/(\d{4})(?:/(\d+):(\d+))?/CSV$", path)
        if m:
            table, col, year = m.group(1), m.group(2), int(m.group(3))
            want_col = "year" if table == "pub_dim_facility" else "reporting_year"
            if table not in ROWS or col != want_col:
                return self.send(500, b'{"error": "The column does not exist"}', "application/json")
            if (table, year) in c.get("fail", ()):
                return self.send(500, b'{"error": "internal"}', "application/json")
            first = int(m.group(4)) if m.group(4) else None
            last = int(m.group(5)) if m.group(5) else None
            overrides = c.get("bodies", {})
            if (table, year, first) in overrides:
                return self.send(200, overrides[table, year, first], "text/csv")
            return self.send(200, table_csv(table, year, first, last, short=(table, year) in c.get("short", ())), "text/csv")
        if path == "/dmapservice/inventory":
            return self.send(200, json.dumps(INVENTORY).encode(), "application/json")
        if path == "/ghgreporting/data-sets":
            links = "".join(f'<a href="/system/files/other-files/2024-10/{n}">{n}</a>' for n in FILES
                            if n not in c.get("unlinked", ()))
            return self.send(200, f"<html><h1>GHGRP Data Sets</h1>{links}</html>".encode())
        if path.startswith("/system/files/other-files/2024-10/") and os.path.basename(path) in FILES:
            return self.send(200, FILES[os.path.basename(path)], "application/octet-stream")
        if path == "/disclaimers":
            return self.send(200, c.get("terms", b"<html>Copyright Status: freely distributed for non-commercial purposes</html>"))
        if path == "/eip":
            link = "" if c.get("no_folder") else '<a href="/drive/folders/F?usp=sharing">Download data</a>'
            return self.send(200, f"<html>obtained through a FOIA request {link} All Rights Reserved.</html>".encode())
        if path == "/drive/folders/F":
            items = "".join(f'<div data-id="{i}"><span data-tooltip="{n}"></span></div>' for i, (n, _) in FOIA.items())
            return self.send(200, f"<html><title>2024 GHGRP - Google Drive</title>{items}</html>".encode())
        if path == "/download" and q.get("id", [""])[0] in FOIA:
            return self.send(200, FOIA[q["id"][0]][1], "application/octet-stream")
        return self.send(404, b"not found")


class Case:
    def __init__(self, name, **cfg):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)
        handler = type("H", (Handler,), {"cfg": cfg})
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake, self.quarantine = os.path.join(self.dir, "intake"), os.path.join(self.dir, "quarantine")
        self.registry, self.evidence = os.path.join(self.dir, "archive_snapshots.toml"), os.path.join(self.dir, "evidence")

    def capture(self, budget=True, env=None, quarantine=None, resume=False):
        b = self.base
        args = [sys.executable, CAP, "--first-year", "2022", "--last-year", "2023", "--envirofacts", b + "/efservice",
                "--inventory-url", b + "/dmapservice/inventory", "--datasets-url", b + "/ghgreporting/data-sets",
                "--plan-url-base", b + "/system/files/other-files/2024-10/", "--epa-terms-url", b + "/disclaimers",
                "--eip-url", b + "/eip", "--drive-download", b + "/download?id={id}&export=download", "--delay", "0",
                "--attempts", "1", "--intake", self.intake, "--quarantine-intake", quarantine or self.quarantine,
                "--registry", self.registry, "--evidence", self.evidence, *(BUDGET if budget else [])]
        if resume:
            args.append("--resume-tables")
        e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD") and not k.startswith("FORL_JOB_")}
        e.update(env or {})
        p = subprocess.run(args, capture_output=True, text=True, env=e)
        return p.returncode, p.stdout, p.stderr

    def check(self, registry=None):
        p = subprocess.run([sys.executable, TOOL, "check", "--snapshot-id", "WK0-02", "--intake", self.intake,
                            "--registry", registry or self.registry,
                            "--committed", os.path.join(self.evidence, "manifest.blake3")], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def row(self):
        return fa.load_registry(self.registry)[0]

    def parts(self):
        return {p["part"]: p for p in self.row()["parts"]}

    def log(self):
        with open(os.path.join(self.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def planted(self, name, rows):
        path = os.path.join(self.dir, f"planted_{name}.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(rows))
        return path


class TestBD005(unittest.TestCase):
    def test_happy_path_captured(self):
        c = Case("happy")
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r, parts = c.row(), c.parts()
        self.assertEqual(r["status"], "Captured")
        self.assertEqual(len(parts), 2 * 4 + 3)
        self.assertTrue(all(p["status"] == "Captured" for p in parts.values()))
        self.assertEqual(r["tables_by_subpart"]["Y"], ["pub_dim_facility", "y_flare_information", "y_subpart_level_information"])
        self.assertNotIn("y_retired_table", json.dumps(r["tables_by_subpart"]))  # inactive tables are not enumerated
        self.assertEqual(parts["EPA-11:Y:RY2023"]["rows"], 3 + 2 + 4)
        self.assertEqual(parts["EPA-11:Y:RY2022"]["tables_with_rows"], 2)  # y_flare_information has no RY2022 rows
        self.assertEqual(parts["EPA-12:C:unit-fuel-zip"]["file_count"], 1)
        self.assertEqual(parts["EPA-14"]["file_count"], 3)  # the data-sets page and its two files
        foia = parts["local:EIP-FOIA-RY2024"]
        self.assertEqual((foia["vintage"], foia["source"], foia["foia_request"]), ("RY2024", "EIP FOIA", "2025-EPA-07958"))
        self.assertTrue(foia["quarantine"])
        self.assertEqual(foia["file_count"], 4)  # EIP page, folder listing, workbook, letter
        self.assertEqual(stat.S_IMODE(os.stat(c.quarantine).st_mode), 0o700)
        for _, (_, data) in FOIA.items():  # FOIA bytes live only in the quarantine store
            h = fa.b3_bytes(data)
            self.assertTrue(os.path.isfile(fa.blob_path(c.quarantine, h)))
            self.assertFalse(os.path.exists(fa.blob_path(c.intake, h)))
        zero = [e for e in c.log() if e["event"] == "fetched" and e.get("table") == "y_flare_information"
                and e.get("reporting_year") == 2022][0]
        self.assertEqual((zero["rows"], zero["reconciled"], zero["byte_len"]), (0, True, 0))
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual(chk["arm_00a"], "pass")

    def test_budget_undeclared_refused(self):
        c = Case("budget")
        code, out, _ = c.capture(budget=False)
        self.assertEqual(code, 2)
        self.assertIn("919", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_scratch_quarantine_refused(self):
        c = Case("scratch")
        code, out, _ = c.capture(env={"BIG_SCRATCH": c.quarantine})
        self.assertEqual(code, 2)
        self.assertIn("scratch_intake_refused", out)
        code, out, _ = c.capture(quarantine=c.intake)
        self.assertEqual(code, 2)
        self.assertIn("quarantine_intake_is_the_general_intake", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_short_extract_is_refetched_then_named_missing(self):
        c = Case("short", short={("c_subpart_level_information", 2023)})
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        parts = c.parts()
        self.assertEqual(parts["EPA-12:C:RY2023"]["status"], "Partial")
        self.assertEqual(len(parts["EPA-12:C:RY2023"]["missing"]), 1)
        self.assertEqual(parts["EPA-12:C:RY2022"]["status"], "Captured")
        unrec = [e for e in c.log() if e["event"] == "row_count_unreconciled"]
        self.assertEqual([e["attempt"] for e in unrec], [1, 2])
        self.assertEqual(c.row()["status"], "Partial")
        code, chk = c.check()
        self.assertEqual(code, 5)
        self.assertEqual(chk["problems"], ["status Partial: missing 1 object(s)"])  # accounting holds

    def test_invalid_200_responses_never_certify_tables(self):
        # The legitimate empty extract receives a JSON error on its zero-row probe.
        # Other extracts have an HTML body, a different year, or a truncated CSV row.
        bad = {
            ("y_flare_information", 2022, 1): b'{"error":"service unavailable"}',
            ("p_subpart_level_info", 2022, None): b"<html>offline</html>",
            ("c_subpart_level_information", 2023, None): table_csv("c_subpart_level_information", 2022),
            ("mm_subpart_level_information", 2022, None): b'facility_id,reporting_year\n"1001001,2022',
        }
        c = Case("invalid_200", bodies=bad)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        for p in ("EPA-11:Y:RY2022", "EPA-12:P:RY2022", "EPA-12:C:RY2023", "EPA-13:MM:RY2022"):
            self.assertEqual(c.parts()[p]["status"], "Partial")
            self.assertEqual(len(c.parts()[p]["missing"]), 1)
        self.assertEqual(c.parts()["EPA-13:MM:RY2023"]["status"], "Captured")

    def test_server_error_table_is_partial(self):
        c = Case("fail", fail={("mm_subpart_level_information", 2022)})
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        self.assertEqual(c.parts()["EPA-13:MM:RY2022"]["status"], "Partial")
        self.assertEqual(c.parts()["EPA-13:MM:RY2023"]["status"], "Captured")

    def test_resume_fetches_only_missing_table_and_preserves_retrievals(self):
        failed = ("mm_subpart_level_information", 2022)
        c = Case("resume_tables", fail={failed})
        self.assertEqual(c.capture()[0], 5)
        prior = c.row()
        cfg = c.srv.RequestHandlerClass.cfg
        cfg["fail"].clear()
        cfg["requests"].clear()
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 0, out + err)
        self.assertEqual(json.loads(out)["tables_reused"], 11)
        tables = [p for p in cfg["requests"] if p.startswith("/efservice/")]
        self.assertEqual(len(tables), 3)  # the recovered extract and its two independent page probes
        self.assertTrue(all("ghg.mm_subpart_level_information/reporting_year/equals/2022/" in p for p in tables))
        times = {f["path"]: f["retrieved_utc"] for f in c.row()["files"]}
        for f in prior["files"]:
            if "/efservice/" in f["path"]:
                self.assertEqual(times[f["path"]], f["retrieved_utc"])
        self.assertEqual(c.row()["prior_manifest"], prior["manifest"])
        self.assertEqual(c.check()[0], 0)
        self.assertEqual(c.capture(resume=True)[0], 2)  # Captured rows always take a full replay

    def test_resume_does_not_relabel_cached_tables_with_changed_terms(self):
        c = Case("resume_terms", fail={("mm_subpart_level_information", 2022)})
        self.assertEqual(c.capture()[0], 5)
        prior = c.row()
        cfg = c.srv.RequestHandlerClass.cfg
        cfg["fail"].clear()
        cfg["terms"] = b"Different EPA terms"
        cfg["requests"].clear()
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 5, out + err)
        self.assertIn("resume_terms_unverified", out)
        self.assertFalse(any("/efservice/" in p for p in cfg["requests"]))
        self.assertEqual(c.row(), prior)

    def test_resume_rejects_corrupt_table_without_publishing(self):
        c = Case("resume_corrupt", fail={("mm_subpart_level_information", 2022)})
        self.assertEqual(c.capture()[0], 5)
        prior = c.row()
        entry = next(f for f in prior["files"] if "/efservice/" in f["path"] and f["byte_len"])
        path = fa.blob_path(c.intake, entry["blake3"])
        os.chmod(path, 0o600)
        with open(path, "ab") as fh:
            fh.write(b"corrupt")
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 8, out + err)
        self.assertIn("digest_mismatch", out)
        self.assertEqual(c.row(), prior)

    def test_resume_preserves_partial_when_no_change_or_another_source_drops(self):
        c = Case("resume_no_progress", fail={("mm_subpart_level_information", 2022)})
        self.assertEqual(c.capture()[0], 5)
        prior = c.row()
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 5, out + err)
        self.assertFalse(json.loads(out)["row_rewritten"])
        cfg = c.srv.RequestHandlerClass.cfg
        cfg["fail"].clear()
        cfg["no_folder"] = True
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 5, out + err)
        self.assertIn("resume_would_lose_objects", out)
        self.assertEqual(c.row(), prior)

    def test_resume_legacy_partial_checks_paging_before_reuse(self):
        c = Case("resume_legacy", fail={("mm_subpart_level_information", 2022)})
        self.assertEqual(c.capture()[0], 5)
        prior = c.row()
        del prior["table_validation"], prior["envirofacts_url"], prior["file_retrievals"]
        for f in prior["files"]:
            f.pop("retrieved_utc")
        fa.write_text_atomic(c.registry, fa.dump_registry([prior]))
        cfg = c.srv.RequestHandlerClass.cfg
        cfg["requests"].clear()
        cfg["fail"].clear()
        code, out, err = c.capture(resume=True)
        self.assertEqual(code, 0, out + err)
        paths = [p for p in cfg["requests"] if "/efservice/" in p]
        self.assertEqual(len([p for p in paths if ":" not in p]), 1)
        self.assertEqual(json.loads(out)["tables_reused"], 11)
        self.assertEqual(c.check()[0], 0)

    def test_unlinked_file_falls_back_to_plan_route(self):
        c = Case("unlinked", unlinked={"ghgp_data_parent_company.xlsb"})
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        ev = [e for e in c.log() if e["event"] == "fetched" and e["url"].endswith("ghgp_data_parent_company.xlsb")][0]
        self.assertFalse(ev["found_on_page"])

    def test_missing_foia_folder_is_partial(self):
        c = Case("no_folder", no_folder=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        foia = c.parts()["local:EIP-FOIA-RY2024"]
        self.assertEqual(foia["status"], "Partial")
        self.assertEqual(foia["missing"], [c.base + "/eip"])
        self.assertEqual(c.check()[0], 5)

    def test_replay_same_bytes_leaves_row_byte_identical(self):
        c = Case("replay")
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertTrue(json.loads(out)["identical"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_terms_only_change_fails_replay(self):
        c = Case("replay_terms")
        self.assertEqual(c.capture()[0], 0)
        prior = c.row()
        c.srv.RequestHandlerClass.cfg["terms"] = b"Updated EPA terms"
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        self.assertFalse(json.loads(out)["identical"])
        self.assertEqual(c.row(), prior)

    def test_planted_rows_fail(self):
        c = Case("planted")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        code, chk = c.check(c.planted("duplicate_row", [r, dict(r)]))
        self.assertEqual(code, 5)
        self.assertTrue(any("a second WK0-02 row" in p for p in chk["problems"]))
        self.assertEqual(c.check(c.planted("flipped_manifest", [dict(r, manifest="blake3:" + "0" * 64)]))[0], 8)
        moved = dict(r, parts=[dict(p, intake="") if p["part"] == "local:EIP-FOIA-RY2024" else p for p in r["parts"]])
        code, chk = c.check(c.planted("foia_part_without_its_store", [moved]))
        self.assertEqual(code, 5)  # the FOIA bytes are not in the general intake
        self.assertTrue(any("missing from the intake" in p for p in chk["problems"]))

    def test_csv_row_counting(self):
        sys.path.insert(0, os.path.dirname(CAP))
        import ghgrp_capture as g
        self.assertEqual(g.csv_rows(b""), 0)
        self.assertEqual(g.csv_rows(b"a,b\n"), 0)
        self.assertEqual(g.csv_rows(b'a,b\n1,"x\ny"\n2,z\n'), 2)  # a quoted newline is not a row
        self.assertEqual(g.csv_rows(table_csv("y_subpart_level_information", 2023)), 3)


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
