#!/usr/bin/env python3
"""BD-004 cases for scripts/archive/icr_capture.py against an EPA-shaped ICR fixture site served over real HTTP.

The fixture site has:
- the ICR landing page, whose Component 1-4 span cites a regulations.gov docket document and a test-report page;
- two real Access 2007 databases written by Jackcess (scripts/archive/jackcess_extract/MakeFixture.java);
- a zip holding a byte-identical copy of the Component 2 database;
- a regulations.gov-shaped v4 API with the document and attachments endpoints, its download host, the EPA terms
  page, and an Internet Archive availability endpoint.

Both real extractors run on those databases: A is mdb-reader (Node) and B is Jackcess (Java). mdbtools runs as the
cross-check. Nothing is mocked. The one planted disagreement wraps the real extractor B and changes one cell. The cases
never delete or overwrite a file: each case writes into a fresh tests/.work/bd_004/<run>/<case>/ directory.
Run: python3 scripts/archive/test_bd_004.py   (needs node, java, mdbtools, and the pinned tools named below)
"""
import http.server
import io
import json
import locale
import os
import random
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unittest
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "icr_capture.py")
MAKE = os.path.join(ROOT, "scripts", "archive", "jackcess_extract", "MakeFixture.java")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_004")
WORK = os.path.join(ROOT, "tests", ".work", "bd_004", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
JAR = os.environ.get("FORL_JACKCESS_JAR", "/Users/Shared/forl-archive/tools/jackcess/jackcess-5.0.4.jar")
MDBR = os.environ.get("FORL_MDBREADER_DIR", "/Users/Shared/forl-archive/tools/mdb-reader")
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "5"]
KEY = "TESTKEY-not-a-real-key"
PAGE = "/stationary-sources-air-pollution/comprehensive-data-collected-petroleum-refining-sector"
C1 = "/sites/default/files/2016-06/petroleumrefineryicr_component1_non-cbi_master_copy_to_post.accdb"
C2 = "/sites/default/files/2016-07/petrefactualemissionshapcapotherthru20140131.accdb"
C2Z = "/sites/default/files/2016-07/petrefactualemissionshapcapotherthru20140131.zip"
KMZ = "/sites/default/files/2016-06/kmz_files_for_website.zip"
SUB = "/stationary-sources-air-pollution/source-test-report-coker-steam-vent-hovensa-llc"
SUBPDF = "/sites/default/files/2016-06/documents/source_test_report_coker_steam_vent.pdf"
DOC = "EPA-HQ-OAR-2010-0682-0078"
TERMS = "/web-policies-and-procedures/epa-disclaimers"
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402


def zip_bytes(name, text):
    """A real zip container (one member, fixed timestamp): bytes that carry the signature their name claims."""
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr(zipfile.ZipInfo(name, date_time=(2026, 11, 29, 0, 0, 0)), text)
    return buf.getvalue()
import icr_capture as ic  # noqa: E402

HAVE_TOOLS = all(shutil.which(x) for x in ("node", "java", "mdb-json")) and os.path.isfile(JAR) and \
    os.path.isfile(os.path.join(MDBR, "node_modules", "mdb-reader", "package.json"))
_DB = {}


def fixture_db(variant=""):
    """Real .accdb bytes from Jackcess, written once per run into a fresh file."""
    if variant not in _DB:
        os.makedirs(os.path.join(WORK, "_db"), exist_ok=True)
        path = os.path.join(WORK, "_db", f"fixture{('-' + variant) if variant else ''}.accdb")
        subprocess.run(["java", "-cp", JAR, MAKE, path] + ([variant] if variant else []), check=True,
                       capture_output=True)
        with open(path, "rb") as fh:
            _DB[variant] = fh.read()
    return _DB[variant]


def zipped(name, data):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr(zipfile.ZipInfo(name, date_time=(2016, 7, 1, 0, 0, 0)), data)
    return buf.getvalue()


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        self.server.hits.append(self.path)
        hit = self.server.site.get(path)
        if callable(hit):
            hit = hit(self)
        if hit is None:
            self.send_response(404)
            self.end_headers()
            return
        status, body = hit if isinstance(hit, tuple) else (200, hit)
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class Case(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        cls.srv.site, cls.srv.hits = {}, []
        cls.base = f"http://127.0.0.1:{cls.srv.server_address[1]}"
        threading.Thread(target=cls.srv.serve_forever, daemon=True).start()

    @classmethod
    def tearDownClass(cls):
        cls.srv.shutdown()

    def site(self, drop=(), changed=False, rate_limit=False, page_gone=False, terms_gone=False, no_include=False):
        b = self.base
        page = (f'<html><body><p>Last updated on September 21, 2026</p>'
                f'<a href="{C1}">Component 1 database</a> <a href="{C2Z}">Components 2-4 zip</a> '
                f'<a href="{C2}">Components 2-4 .accdb</a> <a href="{KMZ}">KMZ files</a>'
                f'<h2 id="Component1">Component 1</h2><h2 id="Component3">Component 3</h2>'
                f'<a href="https://www.regulations.gov/document/{DOC}">Component 3 crude data (docket)</a>'
                f'<h2 id="Component4">Component 4</h2><a href="{SUB}">Hovensa coker steam vent test report</a>'
                f'<h2 id="RawData">Raw data</h2><a href="https://www.regulations.gov/document/'
                f'EPA-HQ-OAR-2010-0682-0064">raw data (out of scope)</a></body></html>').encode()
        doc = {"data": {"id": DOC, "attributes": {"title": "Component 3 data", "fileFormats": [
            {"fileUrl": f"{b}/dl/{DOC}/content.pdf", "format": "pdf", "size": 9}]}}}
        att = {"data": [{"id": "1", "attributes": {"title": "Component 3 spreadsheet", "fileFormats": [
            {"fileUrl": f"{b}/dl/{DOC}/attachment_1.xlsx", "format": "xlsx", "size": 10}]}}]}
        site = {PAGE: page, TERMS: b"<html>EPA disclaimers: non-commercial use ...</html>",
                C1: fixture_db(), C2: fixture_db("changed"), C2Z: zipped("PetRefActual.accdb", fixture_db("changed")),
                KMZ: zipped("01053nei_risk.kmz", b"<kml/>"), SUB: f'<main><a href="{SUBPDF}">report</a></main>'.encode(),
                SUBPDF: b"%PDF-1.4 report" + (b" v2" if changed else b""),
                # the v4 API returns attachments in `included` when asked (?include=attachments); no_include serves
                # the older shape, which makes the capturer fall back to the /attachments endpoint
                f"/v4/documents/{DOC}": (lambda h: json.dumps(doc if no_include or "include=attachments" not in h.path
                                                               else dict(doc, included=[dict(att["data"][0], type="attachments")])).encode()),
                f"/v4/documents/{DOC}/attachments": json.dumps(att).encode(),
                f"/dl/{DOC}/content.pdf": b"%PDF memo", f"/dl/{DOC}/attachment_1.xlsx": zip_bytes("xl/workbook.xml", b"xlsx bytes"),
                "/wayback/available": json.dumps({"archived_snapshots": {"closest": {
                    "available": True, "url": "http://web.archive.org/web/20260101/x", "timestamp": "20260101"}}}).encode()}
        if rate_limit:
            site[f"/v4/documents/{DOC}"] = (429, b'{"error": "OVER_RATE_LIMIT"}')
        if page_gone:
            site.pop(PAGE)
        if terms_gone:
            site.pop(TERMS)
        for d in drop:
            site.pop(d)
        self.srv.site = site
        self.srv.hits = []

    def setUp(self):
        self.d = os.path.join(WORK, self.id().split(".")[-1])
        os.makedirs(self.d)
        self.intake = os.path.join(self.d, "intake")
        self.reg = os.path.join(self.d, "archive_snapshots.toml")
        self.ev = os.path.join(self.d, "evidence")
        with open(self.reg, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry([]))
        self.site()

    def run_cap(self, *extra, budget=True, intake=None):
        args = ["capture", "--intake", intake or self.intake, "--registry", self.reg, "--evidence", self.ev,
                "--page-url", self.base + PAGE, "--terms-url", self.base + TERMS, "--regs-api", self.base + "/v4",
                "--api-key", KEY, "--api-delay", "0", "--mirror-api", self.base + "/wayback/available",
                "--attempts", "1", "--timeout", "30"] + (BUDGET if budget else []) + list(extra)
        return self.call(args)

    def run_ext(self, *extra, budget=True, registry=None, evidence=None):
        args = ["extract", "--intake", self.intake, "--registry", registry or self.reg, "--evidence",
                evidence or self.ev, "--mdbreader-dir", MDBR, "--jackcess-jar", JAR] + \
               (BUDGET if budget else []) + list(extra)
        return self.call(args)

    def run_chk(self, registry=None, intake=None):
        out = os.path.join(self.d, f"check-{time.time_ns()}.json")
        p = self.call(["check", "--intake", intake or self.intake, "--registry", registry or self.reg,
                       "--evidence", self.ev, "--output", out])
        with open(out, encoding="utf-8") as fh:
            return p, json.load(fh)

    def call(self, args):
        env = {k: v for k, v in os.environ.items() if not k.startswith("FORL_JOB_")}
        return subprocess.run([sys.executable, CAP] + args, capture_output=True, text=True, env=env)

    def row(self, registry=None):
        return next(r for r in fa.load_registry(registry or self.reg) if r["snapshot_id"] == "WK0-01")

    def read(self, path):
        with open(path, "rb") as fh:
            return fh.read()

    def tampered(self, fn):
        """A planted registry: a fresh copy of the current one with fn applied to its rows."""
        rows = fa.load_registry(self.reg)
        rows = fn(rows) or rows
        path = os.path.join(self.d, f"planted-{time.time_ns()}.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(rows))
        return path

    def captured_and_extracted(self):
        p = self.run_cap()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        p = self.run_ext()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        return self.row()


@unittest.skipUnless(HAVE_TOOLS, "needs node, java, mdbtools, the pinned jackcess jar and mdb-reader install")
class Pipeline(Case):
    def test_happy_path_capture_extract_check(self):
        p = self.run_cap()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        r = self.row()
        self.assertEqual(r["status"], "Captured")
        self.assertEqual(r["generated_count"], 0)
        self.assertEqual({x["part"]: x["status"] for x in r["parts"]}, {"EPA-21": "Captured", "EPA-22": "Captured"})
        self.assertEqual({x["part"]: x["index_count"] for x in r["parts"]}, {"EPA-21": 1, "EPA-22": 8})
        raw_before = list(r["files"])
        receipt = self.read(os.path.join(self.ev, "raw_capture.json"))
        self.assertEqual(fa.b3_bytes(receipt), r["raw_capture"][7:])  # the receipt is durable before extraction
        p = self.run_ext()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        r = self.row()
        self.assertEqual(r["status"], "Captured")
        self.assertEqual([f for f in r["files"] if not f["path"].startswith("forl-extract/")], raw_before)
        csvs = {f["path"]: f for f in r["files"] if f["path"].startswith("forl-extract/")}
        self.assertEqual(r["tables_extracted"], 6)
        self.assertEqual(r["tables_qualified"], 4)
        self.assertEqual(r["generated_count"], 4)
        self.assertTrue(all("pre_1900_times" not in k for k in csvs))  # A and B differ there: listed, not offered
        c1 = csvs["forl-extract/WK0-01/petroleumrefineryicr_component1_non-cbi_master_copy_to_post.accdb/process_units.csv"]
        self.assertEqual(c1["part"], "EPA-21")
        text = self.read(fa.blob_path(self.intake, c1["blake3"])).decode()
        self.assertIn('01234,No.7 FCC,20.770000000000003,0.1,3,200,1234.56,2010-11-05 11:00:00,1,'
                      '"Fluid ""cat"" cracker, line 1\r\nline 2"\n', text)  # leading-zero id stays text
        self.assertIn('AK5A0040,1,-98,,1,0,,,0,""\n', text)  # NULL and "" stay apart
        self.assertIn("1010-09-22 00:00:00", text)
        self.assertIn("TX3B1320,Résidu – unit 2,0.0000001,-0,2147483647,255,0,2011-01-31 23:59:59,1,", text)
        self.assertEqual(self.read(os.path.join(self.ev, "raw_capture.json")), receipt)
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 0, out["problems"])
        self.assertEqual(out["extraction"]["tables_listed"], 2)
        self.assertEqual(out["check"], "archive manifest and extraction evidence check")
        dis = json.loads(self.read(fa.blob_path(self.intake, r["disagreements"][7:])))
        self.assertEqual({t["table"] for t in dis["tables"]}, {"pre_1900_times"})
        cell = dis["tables"][0]["cells"][0]
        self.assertEqual((cell["column"], cell["a"], cell["b"]), ("logged", "1899-12-28 18:00:00", "1899-12-29 06:00:00"))
        for root, _, names in os.walk(self.d):  # the API key is never logged or archived
            for n in names:
                if not n.endswith(".accdb"):
                    self.assertNotIn(KEY.encode(), self.read(os.path.join(root, n)), os.path.join(root, n))

    def test_check_fails_closed_without_the_row(self):
        # The named check never passes when the WK0-01 row is absent: the manifest check's 506 refusal is a failure.
        self.captured_and_extracted()
        # Re-key the only row (an emptied list would make tampered() keep the original rows).
        planted = self.tampered(lambda rows: [{**r, "snapshot_id": "WK0-05"} if r["snapshot_id"] == "WK0-01" else r
                                              for r in rows])
        self.assertFalse(any(r["snapshot_id"] == "WK0-01" for r in fa.load_registry(planted)))
        p, out = self.run_chk(registry=planted)
        self.assertNotEqual(p.returncode, 0, out)
        self.assertNotEqual(out["exit"], 0, out)
        self.assertEqual(out["arm_00a"], "fail", out)
        self.assertTrue(any("506" in x for x in out["problems"]), out["problems"])
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 0, out["problems"])  # the honest registry still passes
        self.assertEqual(out["arm_00a"], "pass")

    def test_budget_undeclared_refused(self):
        self.assertEqual(self.run_cap(budget=False).returncode, 2)
        self.assertEqual(self.run_cap().returncode, 0)
        before = self.read(self.reg)
        self.assertEqual(self.run_ext(budget=False).returncode, 2)
        self.assertEqual(self.read(self.reg), before)

    def test_scratch_intake_refused(self):
        p = self.run_cap(intake=os.path.join(tempfile.gettempdir(), "forl-bd004-intake-never-created"))
        self.assertEqual(p.returncode, 2, p.stdout)
        self.assertIn("scratch_intake_refused", p.stdout)

    def test_planted_disagreement_listed_and_not_offered(self):
        self.assertEqual(self.run_cap().returncode, 0)
        wrapper = os.path.join(self.d, "plant_b.py")
        with open(wrapper, "x", encoding="utf-8") as fh:
            fh.write("import json, subprocess, sys\n"
                     "p = subprocess.run(json.loads(sys.argv[1]) + [sys.argv[2]], capture_output=True)\n"
                     "done = False\n"
                     "for line in p.stdout.decode('utf-8').splitlines():\n"
                     "    o = json.loads(line)\n"
                     "    if not done and isinstance(o, list) and o[:1] == ['AK5A0040'] and len(o) > 2 and o[2] == '-98.0':\n"
                     "        o[2], done, line = '-97.0', True, None\n"
                     "    print(line if line is not None else json.dumps(o))\n"
                     "sys.exit(p.returncode)\n")
        real_b = ["java", "-Xmx1g", "-cp", JAR, ic.B_RUNNER]
        p = self.run_ext("--b-cmd-json", json.dumps([sys.executable, "-I", wrapper, json.dumps(real_b)]))
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        r = self.row()
        self.assertEqual(r["tables_qualified"], 2)
        self.assertTrue(all("process_units" not in f["path"] for f in r["files"]))
        dis = json.loads(self.read(fa.blob_path(self.intake, r["disagreements"][7:])))
        planted = [t for t in dis["tables"] if t["table"] == "process_units"]
        self.assertEqual(len(planted), 2)
        self.assertEqual({(c["row_key"][0], c["column"], c["a"], c["b"]) for t in planted for c in t["cells"]},
                         {("AK5A0040", "throughput_capacity", "-98", "-97")})
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 0, out["problems"])

    def test_crash_path_leaves_row_as_captured(self):
        self.assertEqual(self.run_cap().returncode, 0)
        reg_before, receipt_before = self.read(self.reg), self.read(os.path.join(self.ev, "raw_capture.json"))
        p = self.run_ext("--b-wall-sec", "0")
        self.assertEqual(p.returncode, 5, p.stdout + p.stderr)
        self.assertIn("stopped by the budget guard", p.stdout)
        self.assertEqual(self.read(self.reg), reg_before)
        self.assertEqual(self.read(os.path.join(self.ev, "raw_capture.json")), receipt_before)
        r = self.row()
        self.assertEqual((r["status"], r["generated_count"], r.get("extraction", "")), ("Captured", 0, ""))
        self.assertFalse([f for f in r["files"] if f["path"].startswith("forl-extract/")])
        self.assertTrue(os.listdir(os.path.join(self.ev, "attempts")))
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 0, out["problems"])  # the raw capture itself stays sound

    def test_dead_url_source_gone_with_mirror(self):
        self.site(page_gone=True)
        p = self.run_cap()
        self.assertEqual(p.returncode, 5, p.stdout + p.stderr)
        r = self.row()
        self.assertEqual(r["status"], "SourceGone")
        self.assertEqual(r["files"], [])
        self.assertEqual(json.loads(r["mirror"])["closest"]["timestamp"], "20260101")
        with open(os.path.join(self.ev, "capture.jsonl"), encoding="utf-8") as fh:
            events = [json.loads(x) for x in fh]
        self.assertTrue(any(e["event"] == "SOURCE_GONE" for e in events))
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 5)
        self.assertEqual(out["arm_00a"], "pass")

    def test_missing_component_file_is_partial(self):
        self.site(drop=[f"/dl/{DOC}/attachment_1.xlsx"], no_include=True)  # also drives the /attachments fallback
        p = self.run_cap()
        self.assertEqual(p.returncode, 5, p.stdout + p.stderr)
        r = self.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual({x["part"]: x["status"] for x in r["parts"]}, {"EPA-21": "Captured", "EPA-22": "Partial"})
        self.assertEqual(len(r["missing"]), 1)
        self.assertTrue(r["missing"][0].endswith("attachment_1.xlsx"))
        p = self.run_ext()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertEqual(self.row()["status"], "Partial")  # extraction never relabels the capture
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 5)
        self.assertTrue(any("Partial" in x for x in out["problems"]))

    def test_rate_limit_stops_api_calls(self):
        self.site(rate_limit=True)
        p = self.run_cap()
        self.assertEqual(p.returncode, 5, p.stdout + p.stderr)
        api_hits = [h for h in self.srv.hits if h.startswith("/v4/")]
        self.assertEqual(len(api_hits), 1)  # after the 429, no further API call is attempted
        r = self.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual([m for m in r["missing"] if "/v4/documents/" in m],
                         [f"{self.base}/v4/documents/{DOC}?include=attachments"])

    def test_count_not_index_refused(self):
        self.captured_and_extracted()
        planted = self.tampered(lambda rows: [dict(x, index_count=x["index_count"] + 1) for x in rows])
        p, out = self.run_chk(registry=planted)
        self.assertEqual(p.returncode, 5)
        self.assertTrue(any("index count" in x for x in out["problems"]), out["problems"])

    def test_missing_terms_or_rights_fails(self):
        self.site(terms_gone=True)
        self.assertEqual(self.run_cap().returncode, 5)
        r = self.row()
        self.assertEqual((r["status"], r["terms_snapshot"]), ("Partial", ""))
        self.assertTrue(all(x["status"] == "Partial" for x in r["parts"]))
        p, out = self.run_chk()
        self.assertEqual(p.returncode, 5)
        self.assertIn("terms_snapshot missing", out["problems"])
        self.site()
        d2 = os.path.join(self.d, "second")
        os.makedirs(d2)
        self.reg, self.ev, self.intake = os.path.join(d2, "reg.toml"), os.path.join(d2, "ev"), os.path.join(d2, "intake")
        with open(self.reg, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry([]))
        self.assertEqual(self.run_cap().returncode, 0)
        planted = self.tampered(lambda rows: [dict(x, rights_link="") for x in rows])
        p, out = self.run_chk(registry=planted)
        self.assertEqual(p.returncode, 5)
        self.assertIn("rights link missing", out["problems"])

    def test_parts_planted_failures(self):
        r = self.captured_and_extracted()

        def wrong_part(rows):
            x = rows[0]
            for f in x["files"]:
                if f["path"].startswith("forl-extract/") and "petrefactual" in f["path"]:
                    f["part"] = "EPA-21"
                    break
            for p in x["parts"]:
                pf = [f for f in x["files"] if f["part"] == p["part"]]
                p.update(manifest=fa.manifest_digest(pf), csv_count=sum(1 for f in pf if f["path"].startswith("forl-extract/")))
            x["manifest"] = fa.manifest_digest(x["files"])
        p, out = self.run_chk(registry=self.tampered(wrong_part))
        self.assertNotEqual(p.returncode, 0)
        self.assertTrue(any("wrong part" in x for x in out["problems"]), out["problems"])
        p, out = self.run_chk(registry=self.tampered(lambda rows: rows + [dict(rows[0])]))
        self.assertTrue(any("902" in x and "second" in x for x in out["problems"]), out["problems"])

        def captured_but_partial(rows):
            rows[0]["parts"][1]["status"] = "Partial"
            rows[0]["parts"][1]["missing"] = ["http://example/component2-file"]
        p, out = self.run_chk(registry=self.tampered(captured_but_partial))
        self.assertTrue(any("row status Captured disagrees with its parts" in x for x in out["problems"]), out["problems"])
        self.assertEqual(r["manifest"], fa.manifest_digest(r["files"]))

    def test_metamorphic_copy_intake_and_permute(self):
        r = self.captured_and_extracted()
        copy = os.path.join(self.d, "intake-copy")
        shutil.copytree(self.intake, copy)
        p, out = self.run_chk(intake=copy)
        self.assertEqual(p.returncode, 0, out["problems"])
        self.assertEqual(out["manifest"], r["manifest"])
        rnd = random.Random(4)
        for _ in range(5):
            perm = list(r["files"])
            rnd.shuffle(perm)
            self.assertEqual(fa.manifest_digest(perm), r["manifest"])
        p, out = self.run_chk(registry=self.tampered(lambda rows: [dict(rows[0], files=list(reversed(rows[0]["files"])))]))
        self.assertEqual(p.returncode, 0, out["problems"])

    def test_capture_replay_identical_then_changed(self):
        self.assertEqual(self.run_cap().returncode, 0)
        before = self.read(self.reg)
        p = self.run_cap()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertTrue(json.loads(p.stdout)["identical"])
        self.site(changed=True)
        p = self.run_cap()
        self.assertEqual(p.returncode, 8, p.stdout + p.stderr)
        self.assertEqual(self.read(self.reg), before)
        self.assertEqual(len(os.listdir(os.path.join(self.ev, "supplementary"))), 2)

    def test_extract_replay_deterministic_across_locales(self):
        r = self.captured_and_extracted()
        before = self.read(self.reg)
        p = self.run_ext("--extractor-locale", "de_DE.UTF-8")
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        out = json.loads(p.stdout)
        self.assertTrue(out["identical"])
        self.assertEqual(out["agreement_digest"], r["agreement_digest"])
        self.assertEqual(self.read(self.reg), before)


class Canonical(unittest.TestCase):
    def table(self, rnd, n=200):
        def cell(k):
            c = rnd.random()
            if c < 0.1:
                return None
            if k == "text":
                return rnd.choice(["", "01234", "a,b", 'q"uote', "line\r\nbreak", "Résidu – 2", "x" * rnd.randint(1, 9)])
            if k == "double":
                return ic.canon("double", rnd.choice([rnd.uniform(-1e6, 1e6), rnd.random() * 1e-9, 20.770000000000003,
                                                       -0.0, 1e21, float(rnd.randint(-99, 99))]))
            return ic.canon("single", struct.unpack("<f", struct.pack("<f", rnd.uniform(-1e4, 1e4)))[0])
        kinds = [("id", "text"), ("v", "double"), ("w", "single")]
        return kinds, [[cell(k) for _, k in kinds] for _ in range(n)]

    def test_writer_is_order_and_locale_independent(self):
        rnd = random.Random(11)
        for _ in range(20):
            cols, rows = self.table(rnd)
            ref = ic.canonical_csv(cols, rows)
            shuffled = list(rows)
            rnd.shuffle(shuffled)
            self.assertEqual(ic.canonical_csv(cols, shuffled), ref)
            for loc in ("de_DE.UTF-8", "fr_FR.UTF-8"):
                try:
                    old = locale.setlocale(locale.LC_ALL, loc)
                except locale.Error:
                    continue
                try:
                    self.assertEqual(ic.canonical_csv(cols, rows), ref)
                finally:
                    locale.setlocale(locale.LC_ALL, "C")
            h, back = ic.parse_canonical(ref)
            self.assertEqual(h, [n for n, _ in cols])
            self.assertEqual(sorted(map(ic.line_of, back)), sorted(map(ic.line_of, rows)))

    def test_numbers_round_trip_without_exponent(self):
        rnd = random.Random(7)
        for _ in range(20000):
            x = struct.unpack("<d", struct.pack("<Q", rnd.getrandbits(64)))[0]
            if x != x or x in (float("inf"), float("-inf")):
                continue
            s = ic.fnum(x)
            self.assertNotIn("e", s.lower())
            self.assertEqual(float(s), x)
            self.assertFalse(s.endswith(".0"))
            f = struct.unpack("<f", struct.pack("<I", rnd.getrandbits(32)))[0]
            if f == f and f not in (float("inf"), float("-inf")):
                g = ic.f32(f)
                self.assertNotIn("e", g.lower())
                self.assertEqual(struct.unpack("<f", struct.pack("<f", float(g)))[0], f)
        self.assertEqual(ic.canon("double", "1.0E-7"), ic.canon("double", 1e-7))
        self.assertEqual(ic.canon("single", "0.1"), ic.canon("single", 0.10000000149011612))
        self.assertEqual(ic.canon("datetime", "2010-11-05 10:59:59.999"), "2010-11-05 11:00:00")
        self.assertEqual(ic.canon("datetime", "2010-11-05T10:59:59.499Z"), "2010-11-05 10:59:59")
        self.assertEqual(ic.canon("decimal", "1234.5600"), "1234.56")
        self.assertEqual(ic.canon("int", "0123"), "123")
        self.assertEqual(ic.canon("text", "0123"), "0123")

    def test_fixture_pairs(self):
        p = subprocess.run([sys.executable, CAP, "compare", "--a", os.path.join(FIX, "honest_A.csv"), "--b",
                            os.path.join(FIX, "honest_B.csv")], capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stdout)
        self.assertTrue(json.loads(p.stdout)["available_to_parser"])
        p = subprocess.run([sys.executable, CAP, "compare", "--a", os.path.join(FIX, "planted_A.csv"), "--b",
                            os.path.join(FIX, "planted_B.csv")], capture_output=True, text=True)
        self.assertEqual(p.returncode, 5, p.stdout)
        out = json.loads(p.stdout)
        self.assertFalse(out["available_to_parser"])
        self.assertEqual(sorted((c["column"], c["a"], c["b"], c["class"]) for c in out["cells"]),
                         [("facility_id", "01234", "1234.0", "float_coerced_id"),
                          ("throughput_capacity", "-98", "-97", "value")])


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=2)
