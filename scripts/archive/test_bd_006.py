#!/usr/bin/env python3
"""BD-006 cases for scripts/archive/tri_capture.py against a fixture site served over real HTTP on 127.0.0.1.

The fixture server answers the routes the capture uses, shaped like the live pages and services:
  /tri/basic   the Basic Data Files page: a #select_year list and the download template its script builds;
  /tri/plus    the Basic Plus page: a #select_year list whose option values are the zips, and a guides link;
  /tri/tri-basic-plus-data-files-guides   the guides page, linking the file-type PDFs;
  /efservice/downloads/tri/mv_tri_basic_download/<year>_US/csv   the national Basic Data Files (2025_US is 404);
  /system/files/other-files/us_<year>.zip   the Basic Plus zips, built deterministically from tests/fixtures/bd_006/;
  /system/files/documents/*.pdf, /disclaimers (EPA terms), /wayback/available (the mirror API).
A case can drop a zip, fail a year, list or serve RY2025, kill every page, drop the terms page or serve changed bytes.
Nothing is mocked. The cases never delete or overwrite a file: each writes into a fresh tests/.work/bd_006/<run>/<case>/.
Run: python3 scripts/archive/test_bd_006.py
"""
import http.server
import io
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
import unittest
import urllib.parse
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "tri_capture.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_006")
WORK = os.path.join(ROOT, "tests", ".work", "bd_006", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "2", "--mem-gb", "0.5", "--wall-min", "5"]
YEARS = (2023, 2024)
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402
import tri_capture as tc  # noqa: E402


def fixture(*p):
    with open(os.path.join(FIX, *p), "rb") as fh:
        return fh.read()


def plus_zip(year):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for m in (f"US_1a_{year}.txt", f"US_2a_{year}.txt"):
            z.writestr(zipfile.ZipInfo(m, date_time=(2025, 11, 5, 0, 0, 0)), fixture("honest", m))
    return buf.getvalue()


PDFS = {"basic_data_files_documentation_august_2024.pdf": b"%PDF-1.7 basic", "file_type_1a_1.pdf": b"%PDF-1.7 1a",
        "file_type_2a_1.pdf": b"%PDF-1.7 2a"}


class Handler(http.server.BaseHTTPRequestHandler):
    cfg = {}
    base = ""

    def log_message(self, *a):
        pass

    def send(self, code, body, ctype="text/html"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Last-Modified", "Wed, 05 Nov 2025 00:00:00 GMT")
        self.end_headers()
        self.wfile.write(body)

    def page(self, title, body):
        return (f'<html><body><nav><a href="/tri/site-map">Site map</a></nav><main><h1>{title}</h1>{body}</main>'
                f'<footer><a href="/system/files/documents/footer.pdf">footer</a></footer></body></html>').encode()

    def do_GET(self):
        c, u = self.cfg, urllib.parse.urlsplit(self.path)
        path = u.path
        if c.get("dead") and path.startswith("/tri/"):
            return self.send(404, b"not found")
        years = c.get("years", YEARS)
        if path == "/tri/basic":
            opts = "".join(f'<option value="{y}">{y}</option>' for y in sorted(years, reverse=True))
            tpl = f"{self.base}/efservice/downloads/tri/mv_tri_basic_download/" + "${year}_${geography}/csv"
            doc = '<a href="/system/files/documents/basic_data_files_documentation_august_2024.pdf">Documentation</a>'
            return self.send(200, self.page("TRI Basic Data Files", f'<select id="select_year">{opts}</select>'
                                            f'<select id="select_geography"><option value="US">U.S.</option></select>'
                                            f"{doc}<script>const u = `{tpl}`;</script>"))
        if path == "/tri/plus":
            opts = "".join(f'<option value="/system/files/other-files/us_{y}.zip">{y}</option>'
                           for y in sorted(c.get("plus_years", years), reverse=True))
            return self.send(200, self.page("TRI Basic Plus", f'<select id="select_year">{opts}</select>'
                                            '<a href="/tri/tri-basic-plus-data-files-guides">guides</a>'
                                            '<a href="/system/files/documents/basic_data_files_documentation_august_2024.pdf">same doc</a>'))
        if path == "/tri/tri-basic-plus-data-files-guides":
            links = "".join(f'<a href="/system/files/documents/{n}">{n}</a>' for n in PDFS if n.startswith("file_type"))
            return self.send(200, self.page("Basic Plus guides", links))
        m = re.match(r"/efservice/downloads/tri/mv_tri_basic_download/(\d{4})_US/csv$", path)
        if m:
            y = int(m.group(1))
            if y in c.get("fail_years", ()):
                return self.send(500, b'{"error": "internal"}', "application/json")
            if y == 2025 and not c.get("serve_2025"):
                return self.send(404, b'{"error": "not found"}', "application/json")
            name = c.get("variant", {}).get(y)
            body = fixture("planted", name) if name else fixture("honest", f"basic_{min(y, 2024)}_US.csv")
            return self.send(200, body, "text/csv")
        m = re.match(r"/system/files/other-files/us_(\d{4})\.zip$", path)
        if m and int(m.group(1)) not in c.get("missing_zips", ()):
            return self.send(200, plus_zip(int(m.group(1))), "application/zip")
        if path.startswith("/system/files/documents/") and os.path.basename(path) in PDFS:
            return self.send(200, PDFS[os.path.basename(path)], "application/pdf")
        if path == "/disclaimers" and not c.get("no_terms"):
            return self.send(200, b"<html>EPA disclaimers: non-commercial use of documents</html>")
        if path == "/wayback/available":
            snap = {"available": True, "url": "http://web.archive.org/web/2026/x", "timestamp": "20260101000000"}
            return self.send(200, json.dumps({"archived_snapshots": {"closest": snap}}).encode(), "application/json")
        return self.send(404, b"not found")


class Case:
    def __init__(self, name, **cfg):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)
        self.handler = type("H", (Handler,), {"cfg": cfg})
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), self.handler)
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        self.handler.base = self.base
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake = os.path.join(self.dir, "intake")
        self.registry, self.evidence = os.path.join(self.dir, "archive_snapshots.toml"), os.path.join(self.dir, "evidence")
        self.n = 0

    def run(self, *args, env=None):
        e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD") and not k.startswith("FORL_JOB_")}
        e.update(env or {})
        p = subprocess.run([sys.executable, CAP, *args], capture_output=True, text=True, env=e)
        return p.returncode, p.stdout, p.stderr

    def capture(self, budget=True, env=None):
        b = self.base
        return self.run("capture", "--basic-page", b + "/tri/basic", "--plus-page", b + "/tri/plus",
                        "--terms-url", b + "/disclaimers", "--mirror-api", b + "/wayback/available", "--attempts", "1",
                        "--timeout", "30", "--intake", self.intake, "--registry", self.registry,
                        "--evidence", self.evidence, *(BUDGET if budget else []), env=env)

    def check(self, registry=None, intake=None):
        self.n += 1
        out = os.path.join(self.dir, f"check_{self.n}.json")
        code, stdout, err = self.run("check", "--intake", intake or self.intake, "--registry", registry or self.registry,
                                     "--evidence", self.evidence, "--output", out)
        return code, json.loads(stdout)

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

    def swap_file(self, year, planted_name):
        """A registry copy whose RY file entry points at planted bytes stored in the intake, with every digest
        recomputed, so only the content checks can catch it."""
        r = self.row()
        data = fixture("planted", planted_name)
        h = fa.store(self.intake, data)
        files = [dict(f, blake3=h, byte_len=len(data)) if f["path"].endswith(f"/{year}_US/csv") else f for f in r["files"]]
        parts = [dict(p, manifest=fa.manifest_digest([f for f in files if f["part"] == p["part"]])) for p in r["parts"]]
        return self.planted(planted_name, [dict(r, files=files, parts=parts, manifest=fa.manifest_digest(files))])


def read_json(path):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def problems(chk, text):
    return [p for p in chk["problems"] if text in p]


class TestBD006(unittest.TestCase):
    def test_happy_path_captured(self):
        c = Case("happy")
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r, parts = c.row(), c.parts()
        self.assertEqual((r["status"], r["source_ids"], r["snapshot_id"]), ("Captured", ["EPA-15"], "WK0-03"))
        bd, bp = parts[tc.BD], parts[tc.BP]
        self.assertEqual((bd["status"], bd["listed_files"]), ("Captured", 2))
        self.assertEqual((bp["status"], bp["listed_files"]), ("Captured", 2))
        self.assertEqual(bd["file_count"], 3)  # two years and the documentation (listed on both pages, filed once)
        self.assertEqual(bp["file_count"], 2 + 1 + 2)  # two zips, the guides page, two guides
        self.assertTrue(r["terms_snapshot"].startswith("blake3:") and r["rights_link"].startswith("Appendix I SRC:EPA-15"))
        for y in YEARS:  # the archived bytes are the served bytes, national and unfiltered
            f = next(f for f in r["files"] if f["path"].endswith(f"/{y}_US/csv"))
            self.assertEqual(f["blake3"], fa.b3_bytes(fixture("honest", f"basic_{y}_US.csv")))
            self.assertEqual(f["part"], tc.BD)
        log = c.log()
        rows = {e["ry"]: (e["rows"], e["naics_rows"], e["trifd_nonconforming"]) for e in log
                if e["event"] == "fetched" and e["kind"] == "basic_data_file"}
        self.assertEqual(rows, {2023: (5, 3, 0), 2024: (5, 3, 0)})
        self.assertTrue(all(e.get("part") for e in log if e["event"] == "fetched"))
        probe = [e for e in log if e["event"] == "end_of_panel_probe"]
        self.assertEqual([(p["http_status"], p["resolved"], p["counted"]) for p in probe], [(404, False, False)])
        self.assertFalse(any("2025" in f["path"] for f in r["files"]))
        zips = [e for e in log if e["event"] == "fetched" and e["kind"] == "basic_plus_zip"]
        self.assertTrue(all(z["zip_ok"] and len(z["members"]) == 2 for z in zips))
        q = read_json(os.path.join(c.evidence, "naics_query.json"))
        self.assertEqual(r["naics_query"], "blake3:" + fa.b3_bytes(json.dumps(q, indent=1, sort_keys=True).encode() + b"\n"))
        want = json.loads(fixture("honest", "naics_query.json"))
        self.assertEqual({k: q[k] for k in want}, want)
        self.assertEqual([y["rows"] for y in q["yields"]], [3, 3])
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual((chk["arm_00a"], chk["check"]), ("pass", "archive manifest evidence check"))
        self.assertEqual(chk["rows_recounted"], {"2023": 5, "2024": 5})

    def test_budget_undeclared_refused(self):
        c = Case("budget")
        code, out, _ = c.capture(budget=False)
        self.assertEqual(code, 2)
        self.assertIn("919", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_scratch_intake_refused(self):
        c = Case("scratch")
        code, out, _ = c.capture(env={"BIG_SCRATCH": c.dir})
        self.assertEqual(code, 2)
        self.assertIn("scratch_intake_refused", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_missing_basic_plus_file_is_partial(self):
        c = Case("missing_zip", missing_zips={2023})
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r, parts = c.row(), c.parts()
        zip_url = c.base + "/system/files/other-files/us_2023.zip"
        self.assertEqual(r["status"], "Partial")
        self.assertEqual((parts[tc.BP]["status"], parts[tc.BP]["missing"]), ("Partial", [zip_url]))
        self.assertEqual(parts[tc.BD]["status"], "Captured")
        self.assertIn(zip_url, r["missing"])
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))  # accounting holds
        lied = dict(r, status="Captured", parts=[dict(p, status="Captured", missing=[]) for p in r["parts"]], missing=[])
        code, chk = c.check(c.planted("labelled_captured", [lied]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "says Captured with 1 of 2 listed files"), chk)
        self.assertTrue(problems(chk, "never labelled complete"), chk)

    def test_basic_plus_file_under_wrong_part_fails(self):
        c = Case("wrong_part")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        files = [dict(f, part=tc.BD) if f["path"].endswith("us_2024.zip") else f for f in r["files"]]
        code, chk = c.check(c.planted("zip_in_basic_data", [dict(r, files=files)]))
        self.assertEqual(code, 8)  # the part sub-manifests no longer match, and the index names the true part
        self.assertTrue(problems(chk, "902 wrong part"), chk)

    def test_prefiltered_file_fails(self):
        c = Case("prefiltered")
        self.assertEqual(c.capture()[0], 0)
        code, chk = c.check(c.swap_file(2024, "basic_2024_US_prefiltered.csv"))
        self.assertEqual(code, 8)
        self.assertTrue(problems(chk, "RY2024: 3 archived rows != 5 served (pre-filtered?)"), chk)
        self.assertTrue(problems(chk, "505 RY2024: the listed file is not the served bytes"), chk)
        # the refinery subset of a pre-filtered file is the same three rows: only the row count exposes it
        self.assertFalse(problems(chk, "the NAICS query does not reproduce"), chk)

    def test_coerced_trifd_fails(self):
        c = Case("coerced")
        self.assertEqual(c.capture()[0], 0)
        code, chk = c.check(c.swap_file(2024, "basic_2024_US_coerced_trifd.csv"))
        self.assertEqual(code, 8)
        self.assertTrue(problems(chk, "RY2024: 2 non-15-character TRIFDs != 0 served (coerced ids?)"), chk)
        self.assertTrue(problems(chk, "not the served bytes"), chk)

    def test_query_object_must_exist_unapplied(self):
        c = Case("query_gone")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        code, chk = c.check(c.planted("no_query", [dict(r, naics_query="")]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "NAICS query object: 506"), chk)
        applied = json.dumps(dict(read_json(os.path.join(c.evidence, "naics_query.json")),
                                  applied_to_archive=True), indent=1, sort_keys=True) + "\n"
        h = fa.store(c.intake, applied.encode())
        code, chk = c.check(c.planted("applied_query", [dict(r, naics_query="blake3:" + h)]))
        self.assertTrue(problems(chk, "separate, unapplied query"), chk)

    def test_short_count_fails(self):
        c = Case("short")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        files = [f for f in r["files"] if not f["path"].endswith("/2023_US/csv")]  # digests recomputed: only counts catch it
        parts = [dict(p, manifest=fa.manifest_digest([f for f in files if f["part"] == p["part"]]),
                      file_count=sum(1 for f in files if f["part"] == p["part"])) for p in r["parts"]]
        short = dict(r, files=files, parts=parts, file_count=len(files), manifest=fa.manifest_digest(files))
        code, chk = c.check(c.planted("short", [short]))
        self.assertEqual(code, 8)  # the committed digest also disagrees
        self.assertTrue(problems(chk, "RY2023: served Basic Data File not in the row"), chk)
        self.assertTrue(problems(chk, "index shrank"), chk)

    def test_one_missing_year_is_partial(self):
        c = Case("year_fails", fail_years={2023})
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        url = c.base + "/efservice/downloads/tri/mv_tri_basic_download/2023_US/csv"
        bd = c.parts()[tc.BD]
        self.assertEqual((bd["status"], bd["missing"]), ("Partial", [url]))
        self.assertEqual(c.row()["status"], "Partial")
        unf = [e for e in c.log() if e["event"] == "object_unfetched" and e.get("ry") == 2023]
        self.assertEqual(unf[0]["http_status"], 500)
        self.assertEqual(c.check()[0], 5)

    def test_ry2025_resolving_is_logged_not_counted(self):
        c = Case("ry2025", years=(2023, 2024, 2025), plus_years=(2023, 2024), serve_2025=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertEqual(json.loads(out)["beyond_scope_years"], [2025])
        probe = [e for e in c.log() if e["event"] == "end_of_panel_probe"][0]
        self.assertEqual((probe["http_status"], probe["resolved"], probe["counted"]), (200, True, False))
        self.assertEqual(c.parts()[tc.BD]["listed_files"], 2)
        self.assertFalse(any("2025" in f["path"] for f in c.row()["files"]))

    def test_dead_source_is_source_gone_with_mirror(self):
        c = Case("dead", dead=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "SourceGone")
        mirror = json.loads(r["mirror"])
        self.assertEqual(sorted(mirror), [tc.BD, tc.BP])
        self.assertTrue(all(m["closest"]["available"] for m in mirror.values()))
        self.assertTrue(any(e["event"] == "SOURCE_GONE" for e in c.log()))
        self.assertEqual(r["files"], [])
        code, chk = c.check()
        self.assertEqual((code, chk["arm_00a"]), (5, "pass"))  # SourceGone plus the mirror tried

    def test_missing_terms_or_rights_fails(self):
        c = Case("no_terms", no_terms=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        self.assertEqual(c.row()["status"], "Partial")
        code, chk = c.check()
        self.assertTrue(problems(chk, "terms_snapshot missing"), chk)
        d = Case("no_rights")
        self.assertEqual(d.capture()[0], 0)
        code, chk = d.check(d.planted("no_rights", [dict(d.row(), rights_link="")]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "rights link missing"), chk)

    def test_metamorphic_copy_permute_and_query_twice(self):
        c = Case("metamorphic")
        self.assertEqual(c.capture()[0], 0)
        copy = os.path.join(c.dir, "intake_copy")
        shutil.copytree(c.intake, copy)
        code, chk = c.check(intake=copy)
        self.assertEqual(code, 0, chk)
        r = c.row()
        rev = dict(r, files=list(reversed(r["files"])))
        self.assertEqual(fa.manifest_digest(rev["files"]), r["manifest"])
        self.assertEqual(c.check(c.planted("permuted", [rev]))[0], 0)
        q1 = c.run("query", "--intake", c.intake, "--registry", c.registry)
        q2 = c.run("query", "--intake", copy, "--registry", c.registry)
        self.assertEqual((q1[0], q2[0]), (0, 0))
        self.assertEqual(q1[1], q2[1])
        sub = {os.path.basename(os.path.dirname(s["path"])): s for s in json.loads(q1[1])["subsets"]}
        yields = {y["ry"]: y for y in read_json(os.path.join(c.evidence, "naics_query.json"))["yields"]}
        self.assertEqual(sub["2024_US"]["subset_blake3"], yields[2024]["subset_blake3"])
        got = fa.b3_files([fa.blob_path(copy, f["blake3"]) for f in r["files"]])
        self.assertEqual(sorted(got.values()), sorted(f["blake3"] for f in r["files"]))  # the copy re-hashes equal
        self.assertEqual(c.row()["manifest"], r["manifest"])  # querying never changes the archive

    def test_replay_identical_then_changed(self):
        c = Case("replay")
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertTrue(json.loads(out)["identical"])
        c.handler.cfg = dict(c.handler.cfg, variant={2024: "basic_2024_US_prefiltered.csv"})  # EPA revises RY2024
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        self.assertFalse(json.loads(out)["identical"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)  # a Captured row is never rewritten
        self.assertEqual(len(os.listdir(os.path.join(c.evidence, "supplementary"))), 2)

    def test_reporting_trend_from_frozen_metadata_without_intake(self):
        c = Case("trend")
        self.assertEqual(c.capture()[0], 0)
        args = ("reporting-trend", "--registry", c.registry, "--evidence", c.evidence)
        os.rename(c.intake, c.intake + "-offline")
        code, stdout, err = c.run(*args, "--from-year", "2024")
        self.assertEqual(code, 0, stdout + err)
        one, = json.loads(stdout)["series"]
        self.assertEqual((one["national_records"], one["refinery_records"], one["refinery_share_percent"]), (5, 3, "60.0000"))
        self.assertEqual(one["refinery_change_records"], 0)  # includes the prior year's comparison outside the range
        self.assertEqual(one["payload"], "blake3:" + next(f["blake3"] for f in c.row()["files"]
                                                         if "/2024_US/csv" in f["path"]))
        self.assertEqual(c.run(*args, "--through-year", "2025")[0], 5)
        with open(os.path.join(c.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            log = [json.loads(line) for line in fh]
        next(e for e in log if e.get("kind") == "basic_data_file")["rows"] += 1
        with open(os.path.join(c.evidence, "capture.jsonl"), "w", encoding="utf-8") as fh:
            for e in log:
                print(json.dumps(e), file=fh)
        code, stdout, _ = c.run(*args)
        self.assertEqual(code, 8, stdout)
        self.assertNotIn("series", json.loads(stdout))

    def test_reporting_trend_reports_missing_year_and_suppresses_change(self):
        c = Case("trend_gap", fail_years={2023})
        self.assertEqual(c.capture()[0], 5)
        code, out, err = c.run("reporting-trend", "--registry", c.registry, "--evidence", c.evidence)
        self.assertEqual(code, 0, out + err)
        missing, reported = json.loads(out)["series"]
        self.assertEqual(missing, {"year": 2023, "status": "missing"})
        self.assertIsNone(reported["refinery_change_records"])

    def test_committed_reporting_trend(self):
        code, out, err = Case("committed_trend").run("reporting-trend")
        self.assertEqual(code, 0, out + err)
        rows = json.loads(out)["series"]
        self.assertEqual((rows[0]["year"], rows[-1]["year"], len(rows)), (1987, 2024, 38))
        self.assertEqual((rows[-1]["refinery_records"], rows[-1]["national_records"]), (3463, 77295))
        self.assertEqual(sum(row["refinery_records"] for row in rows), 136313)

    def test_profile_on_fixtures(self):
        honest = tc.profile(fixture("honest", "basic_2024_US.csv"))
        self.assertEqual((honest["rows"], honest["naics_rows"], honest["trifd_nonconforming"]), (5, 3, 0))
        self.assertEqual((honest["trifd_column"], honest["naics_column"]), ("2. TRIFD", "30. PRIMARY NAICS"))
        self.assertEqual(tc.profile(fixture("planted", "basic_2024_US_prefiltered.csv"))["rows"], 3)
        self.assertEqual(tc.profile(fixture("planted", "basic_2024_US_coerced_trifd.csv"))["trifd_nonconforming"], 2)
        self.assertEqual(tc.profile(fixture("honest", "basic_2024_US.csv"))["naics_subset_blake3"],
                         honest["naics_subset_blake3"])  # the query applied twice gives one digest
        quoted = b'"2. TRIFD","30. PRIMARY NAICS"\n"77590BPMCC2401F","324110"\n"07036BYWYRFOOTO"," 324110 "\n'
        self.assertEqual(tc.profile(quoted)["naics_rows"], 2)  # padded values match after strip
        self.assertEqual(tc.profile(b"")["rows"], 0)


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
