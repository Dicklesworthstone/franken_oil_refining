#!/usr/bin/env python3
"""BD-012 cases for scripts/archive/ca_assay_capture.py against a fixture site served over real HTTP on 127.0.0.1.

The fixture site answers the four sources' routes, shaped like the live ones:
  /spr/reports/Crude_Oil_Assays.html   16 Excel links, the Crude Oil Assay Manual and an SDS PDF; older-year
                                       directories (2018 is 403 as on the live site; 2019 is a listing with one file);
  /ckan/package_show                   tests/fixtures/bd_012/ckan_package.json (the real package's record, URLs moved
                                       to the fixture host): 11 ECCC resources under /eccc/;
  /openei/submissions/178              the COA page (CC BY 4.0) and two zip routes, /openei/files/178/coa.zip and
                                       /netl/coa.zip (equal bytes unless a case makes them differ);
  /wds/getFullTableDownloadCSV/<pid>/en and POST /wds/getCubeMetadata  StatCan WDS (flags from
                                       tests/fixtures/bd_012/wds_cube_metadata.json, CURRENT on discontinued series);
  /wayback/available                   the mirror API.
Zips are built in memory with fixed timestamps, so every run serves the same bytes. Nothing is mocked inside the
capturer. The cases never delete or overwrite a file: each writes into a fresh tests/.work/bd_012/<run>/<case>/.
Run: python3 scripts/archive/test_bd_012.py
"""
import http.server
import io
import json
import os
import shutil
import subprocess
import sys
import threading
import time
import unittest
import urllib.parse
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "ca_assay_capture.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_012")
WORK = os.path.join(ROOT, "tests", ".work", "bd_012", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402
import ca_assay_capture as cac  # noqa: E402

EXCEL = ["2021/BigHillSwPIANO.xlsx", "2021/BryanMoundSrPIANO.xlsx", "2021/BryanMoundSwPIANO.xlsx",
         "2021/WestHackberrySrPIANO.xlsx", "2021/WestHackberrySwPIANO.xlsx", "2024/BigHillSwAssay.xlsx",
         "2024/BryanMoundSwAssay.xlsx", "2024/WestHackberrySrAssay.xlsx", "2024/WestHackberrySwAssay.xlsx",
         "2026/BM_SourCalAssay.xlsx", "2026/BayouChoctawSrAssay.xls", "2026/BayouChoctawSrPIANO.xls",
         "2026/BigHillSrAssay.xlsx", "2026/BigHillSrPIANO.xls", "2026/DOE_(80399)_BayouChoctawSweetComprehensiveAssay.xls",
         "2026/DOE_(80399)_BayouChoctawSweet_PIAN_Assay.xls"]
with open(os.path.join(FIX, "wds_cube_metadata.json"), encoding="utf-8") as _fh:
    WDS_META = json.load(_fh)


def make_zip(members):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name, text in members:
            z.writestr(zipfile.ZipInfo(name, date_time=(2021, 1, 22, 0, 0, 0)), text)
    return buf.getvalue()


COA = make_zip([("coa.mdb", b"fixture Access bytes " * 40), ("coa.xls", b"fixture Excel bytes " * 30)])
COA_NETL_OTHER = make_zip([("coa.mdb", b"another build of the Access file " * 40)])
OLE = bytes.fromhex("d0cf11e0a1b11ae1")
# the catalogue app's answer to every file URL since 2026 (status 200, text/html), as served
APP_SHELL = (b'<!doctype html>\n<html lang="en">\n  <head>\n    <meta charset="utf-8" />\n    <title>ECCC Data Catalogue / '
             b'Catalogue de donnees</title>\n  </head>\n  <body><div id="root"></div></body>\n</html>\n')
ECCC_EXTRAS = {"eccc-db/.dir_metadata.json": b'{"title": "fixture directory metadata"}\n',
               "eccc-db/bbe47635-805a-4580-a98d-9674e5b0c3de.xml": b'<?xml version="1.0"?><metadata>fixture</metadata>\n'}


def typed_bytes(name):
    """Bytes whose signature matches the name, as the publisher serves them."""
    low = name.lower()
    if low.endswith((".xlsx", ".zip")):
        return make_zip([(os.path.basename(name)[:-4] + "/sheet.xml", f"fixture {name}".encode() * 20)])
    if low.endswith(".xls"):
        return OLE + f" fixture spreadsheet {name}".encode() * 20
    if low.endswith(".pdf"):
        return b"%PDF-1.4\n% fixture " + name.encode() + b"\n%%EOF\n"
    return f"fixture ECCC resource {name}\n".encode() * 10


def eccc_listing():
    names = json.load(open(os.path.join(FIX, "ckan_package.json"), encoding="utf-8"))["result"]["resources"]
    rels = sorted({"eccc-db/" + r["url"].rsplit("/", 1)[-1] for r in names if "?" not in r["url"] and not r["url"].endswith("/")})
    out = []
    for rel in rels + sorted(ECCC_EXTRAS):
        n = len(ECCC_EXTRAS.get(rel) or typed_bytes(rel))
        label = f"{n} B" if n < 1024 else f"{n // 1024} KiB"
        out.append({"content_length": label, "is_directory": False, "last_modified": "2023-11-10",
                    "name": rel.rsplit("/", 1)[-1], "path": rel})
    return {"path_catalogue_id": "bbe47635-805a-4580-a98d-9674e5b0c3de", "path_contents": out, "path_parent": "/"}


def page(title, links, extra=""):
    a = "".join(f'<li><a href="{h}">{t}</a></li>' for h, t in links)
    return f"<html><head><title>{title}</title></head><body><h1>{title}</h1>{extra}<ul>{a}</ul></body></html>".encode()


class Handler(http.server.BaseHTTPRequestHandler):
    cfg = {}
    base = ""
    seen = {}

    def log_message(self, *a):
        pass

    def send(self, code, body=b"", ctype="text/html"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def gone(self, path):
        c = self.cfg
        if c.get("all_gone") and not path.startswith("/wayback/"):
            return True
        return any(path.startswith(p) for p in c.get("dead_prefixes", []))

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"[]")
        path = urllib.parse.urlsplit(self.path).path
        if self.gone(path) or path != "/wds/getCubeMetadata":
            return self.send(404, b"not found")
        pid = str(body[0]["productId"])
        n = self.seen[pid] = self.seen.get(pid, 0) + 1
        if pid in self.cfg.get("wds_503_once", []) and n == 1:
            return self.send(503, b"Service Unavailable")
        return self.send(200, json.dumps([{"status": "SUCCESS", "object": {"productId": int(pid), **WDS_META[pid]}}]).encode(),
                         "application/json")

    def do_GET(self):
        c, b = self.cfg, self.base
        u = urllib.parse.urlsplit(urllib.parse.unquote(self.path))
        path, q = u.path, urllib.parse.parse_qs(u.query)
        if self.gone(path):
            return self.send(404, b"not found")
        if path == "/spr/reports/Crude_Oil_Assays.html":
            excel = EXCEL[:15] if c.get("spr_15") else EXCEL
            links = [(f"Assays/{e}", e.rsplit("/", 1)[-1]) for e in excel]
            links += [("docs/CrudeOilAssayManual.pdf", "Crude Oil Assay Manual"), ("docs/SDS-Sour_2017.pdf", "SDS"),
                      ("#", "top"), ("Crude_Oil_Assays.html", "this page")]
            return self.send(200, page("SPR Crude Oil Assays", links))
        if path.startswith("/spr/reports/Assays/2018/"):
            return self.send(403, b"forbidden")
        if path == "/spr/reports/Assays/2019/":
            return self.send(200, page("Index of /reports/Assays/2019", [("BigHillSwAssay2019.xls", "BigHillSwAssay2019.xls")]))
        if path.startswith("/spr/reports/Assays/"):
            name = path[len("/spr/reports/Assays/"):]
            if name in EXCEL + ["2019/BigHillSwAssay2019.xls"] and name != c.get("spr_dead"):
                return self.send(200, typed_bytes(name), "application/vnd.ms-excel")
        if path in ("/spr/reports/docs/CrudeOilAssayManual.pdf", "/spr/reports/docs/SDS-Sour_2017.pdf"):
            return self.send(200, b"%PDF-1.4\n% fixture " + path.encode() + b"\n%%EOF\n", "application/pdf")
        if path == "/spr/disclaimer.html":
            return self.send(200, b"<html>SPR website disclaimer: information on this site is public</html>")
        if path == "/ckan/package_show" and q.get("id"):
            with open(os.path.join(FIX, "ckan_package.json"), encoding="utf-8") as fh:
                return self.send(200, fh.read().replace("{base}", b).encode(), "application/json")
        if path.startswith("/data/eccc-db"):
            if c.get("eccc_app_shell") or path.endswith("/") or u.query:
                return self.send(200, APP_SHELL)  # what the package's URLs serve now
            return self.send(200, typed_bytes(path[len("/data/"):]), "application/octet-stream")  # = the API bytes
        if path == "/ecapi/path_contents" and q.get("path") == ["/eccc-db"]:
            return self.send(200, json.dumps(eccc_listing()).encode(), "application/json")
        if path == "/ecapi/file" and q.get("path", [""])[0].startswith("/eccc-db/"):
            rel = q["path"][0][1:]
            return self.send(200, ECCC_EXTRAS.get(rel) or typed_bytes(rel), "application/octet-stream")
        if path == "/ogl":
            return self.send(200, b"<html>Open Government Licence - Canada: attribution required</html>")
        if path == "/openei/submissions/178":
            return self.send(200, page("Crude Oil Analysis Database", [("/openei/files/178/coa.zip", "coa.zip"),
                                                                          (b + "/netl/coa.zip", "NETL copy")],
                                       extra="<p>License: Creative Commons Attribution 4.0</p>"))
        if path == "/openei/files/178/coa.zip":
            return self.send(200, COA, "application/zip")
        if path == "/netl/coa.zip":
            return self.send(200, COA_NETL_OTHER if c.get("coa_differ") else COA, "application/zip")
        if path == "/statcan/tv":
            return self.send(200, b"<html>Table 25-10-0044-01 (terminated)</html>")
        if path == "/statcan/licence":
            return self.send(200, b"<html>Statistics Canada Open Licence</html>")
        if path.startswith("/wds/getFullTableDownloadCSV/"):
            pid = path.split("/")[3]
            if pid not in WDS_META:
                return self.send(404, b"not found")
            return self.send(200, json.dumps({"status": "SUCCESS", "object": f"{b}/statcan/csv/{pid}-eng.zip"}).encode(),
                             "application/json")
        if path.startswith("/statcan/csv/") and path.endswith("-eng.zip"):
            pid = path.rsplit("/", 1)[-1][:8]
            return self.send(200, make_zip([(f"{pid}.csv", f'"REF_DATE","GEO","VALUE"\n"2018-12","Canada","{pid}"\n'),
                                            (f"{pid}_MetaData.csv", "Cube Title\n")]), "application/zip")
        if path == "/wayback/available":
            closest = {"available": True, "status": "200", "timestamp": "20250101000000",
                       "url": f"{b}/web/20250101000000/{q.get('url', [''])[0]}"}
            return self.send(200, json.dumps({"archived_snapshots": {"closest": closest}}).encode(), "application/json")
        return self.send(404, b"not found")


class Case:
    def __init__(self, name, **cfg):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)
        self.handler = type("H", (Handler,), {"cfg": cfg, "seen": {}})
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), self.handler)
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        self.handler.base = self.base
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake, self.quarantine = os.path.join(self.dir, "intake"), os.path.join(self.dir, "quarantine")
        self.registry, self.evidence = os.path.join(self.dir, "archive_snapshots.toml"), os.path.join(self.dir, "evidence")
        self.n = 0

    def run(self, *args, env=None):
        e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD") and not k.startswith("FORL_JOB_")}
        e.update(env or {})
        p = subprocess.run([sys.executable, CAP, *args], capture_output=True, text=True, env=e)
        return p.returncode, p.stdout, p.stderr

    def capture(self, budget=BUDGET, env=None):
        b = self.base
        return self.run("capture", "--spr-page", b + "/spr/reports/Crude_Oil_Assays.html", "--spr-terms", b + "/spr/disclaimer.html",
                        "--spr-older", b + "/spr/reports/Assays/{year}/", "--spr-older-years", "2018", "2019",
                        "--ckan", b + "/ckan/package_show?id=53c38f91-35c8-49a6-a437-b311703db8c5", "--ogl", b + "/ogl",
                        "--eccc-api", b + "/ecapi",
                        "--coa-page", b + "/openei/submissions/178", "--coa-routes", b + "/openei/files/178/coa.zip",
                        b + "/netl/coa.zip", "--statcan-page", b + "/statcan/tv", "--statcan-terms", b + "/statcan/licence",
                        "--wds", b + "/wds", "--mirror-api", b + "/wayback/available", "--wds-backoff", "0",
                        "--attempts", "1", "--timeout", "30", "--delay", "0", "--intake", self.intake,
                        "--quarantine-intake", self.quarantine, "--registry", self.registry, "--evidence", self.evidence,
                        *budget, env=env)

    def check(self, registry=None):
        self.n += 1
        code, out, err = self.run("check", "--intake", self.intake, "--registry", registry or self.registry,
                                  "--evidence", self.evidence, "--output", os.path.join(self.dir, f"check_{self.n}.json"))
        return code, json.loads(out)

    def row(self):
        return fa.load_registry(self.registry)[0]

    def parts(self):
        return {p["part"]: p for p in self.row()["parts"]}

    def log(self):
        with open(os.path.join(self.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def licence(self):
        with open(os.path.join(self.evidence, "licence_rows.json"), encoding="utf-8") as fh:
            return {x["source"]: x for x in json.load(fh)["licence_rows"]}

    def planted(self, name, rows):
        path = os.path.join(self.dir, f"planted_{name}.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(rows))
        return path

    def plant_licence(self, name, change):
        r = self.row()
        rows = self.licence()
        change(rows)
        text = json.dumps({"snapshot_id": "WK0-09", "licence_rows": list(rows.values())}, indent=1, sort_keys=True) + "\n"
        return self.planted(name, [dict(r, licence_rows="blake3:" + fa.store(self.intake, text.encode()))])


def problems(chk, text):
    return [p for p in chk["problems"] if text in p]


class TestBD012(unittest.TestCase):
    def test_happy_path_captured(self):
        c = Case("happy", wds_503_once=["25100043"])
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r, parts = c.row(), c.parts()
        self.assertEqual((r["status"], r["source_ids"], r["missing"]), ("Captured", list(cac.PARTS), []))
        self.assertEqual({p: x["status"] for p, x in parts.items()}, {p: "Captured" for p in cac.PARTS})
        files = r["files"]
        spr = [f for f in files if f["part"] == "ASY-12"]
        self.assertEqual(sum(1 for f in spr if f["path"].rsplit("/", 1)[-1] in {e.rsplit("/", 1)[-1] for e in EXCEL}), 16)
        self.assertTrue(any(f["path"].endswith("CrudeOilAssayManual.pdf") for f in spr))
        self.assertTrue(any(f["path"].endswith("2019/BigHillSwAssay2019.xls") for f in spr))  # reachable older year
        probes = json.loads(parts["ASY-12"]["older_year_probes"])
        self.assertEqual([(p["url"].rsplit("/", 2)[-2], p["http_status"]) for p in probes], [("2018", 403), ("2019", 200)])
        for f in spr:  # tu bytes: quarantine store only, never the general intake
            self.assertTrue(os.path.isfile(fa.blob_path(c.quarantine, f["blake3"])), f["path"])
            self.assertFalse(os.path.exists(fa.blob_path(c.intake, f["blake3"])), f["path"])
        self.assertEqual(parts["ASY-12"]["quarantine"], True)
        self.assertEqual(oct(os.stat(c.quarantine).st_mode & 0o777), "0o700")
        eccc = [f for f in files if f["part"] == "CA-26"]
        # the package record, its 11 resources, the publisher's directory listing and the 2 files only it lists
        self.assertEqual(len(eccc), 15)
        self.assertTrue(any(f["path"].endswith(cac.ECCC_CSV) for f in eccc))
        sizes = [e.get("listed_size_agrees") for e in c.log() if e["event"] == "fetched" and e.get("listed_size")]
        self.assertEqual((len(sizes), all(sizes)), (11, True))
        self.assertEqual(int(c.parts()["CA-26"]["listed_size_disagreements"]), 0)
        coa = [f for f in files if f["part"] == "ASY-15" and f["path"].endswith(".zip")]
        self.assertEqual(len(coa), 1)  # equal digests: one content-addressed file with two source URLs
        z = next(e for e in c.log() if e["event"] == "fetched" and e["kind"] == "coa_zip")
        self.assertEqual((z["routes_equal"], len(z["source_urls"])), (True, 2))
        ca03 = [f for f in files if f["part"] == "CA-03" and f["path"].endswith("-eng.zip")]
        self.assertEqual(len(ca03), 6)
        flags = json.loads(parts["CA-03"]["wds_status"])  # as returned: CURRENT on series that ended in 2018
        self.assertEqual((flags["25100044"]["archiveStatusCode"], flags["25100044"]["cubeEndDate"]), ("2", "2018-12-01"))
        self.assertTrue(flags["25100044"]["archiveStatusEn"].startswith("CURRENT"))
        self.assertTrue(flags["25100076"]["archiveStatusEn"].startswith("ARCHIVED"))
        self.assertEqual(c.handler.seen["25100043"], 2)  # a 503 retried, not recorded as a gap
        lic = c.licence()
        self.assertEqual((lic["ASY-12"]["licence_tier"], lic["ASY-12"]["obligations"]), ("TierA", ["TermsUnverified"]))
        self.assertEqual((lic["ASY-15"]["licence_tier"], lic["ASY-15"]["redistribution_right"]),
                         ("TierBAttribution", "RedistributableWithAttribution"))
        for p in cac.PARTS:
            self.assertEqual(lic[p]["terms_snapshot_digest"], parts[p]["terms_snapshot"])
            self.assertTrue(parts[p]["terms_snapshot"] and parts[p]["rights_link"])
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual((chk["check"], chk["arm_00a"]), ("WK0-09 per-source manifest and licence-row evidence check", "pass"))

    def test_budget_undeclared_refused(self):
        c = Case("budget")
        code, out, _ = c.capture(budget=[])
        self.assertEqual(code, 2)
        self.assertIn("919", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_scratch_intake_refused(self):
        c = Case("scratch")
        code, out, _ = c.capture(env={"BIG_SCRATCH": c.dir})
        self.assertEqual(code, 2)
        self.assertIn("scratch_intake_refused", out)

    def test_one_row_and_four_parts(self):
        c = Case("one_row")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        code, chk = c.check(c.planted("second_row", [r, dict(r, retrieved_utc="2026-01-01T00:00:00Z")]))
        self.assertTrue(problems(chk, "902 registry_load_rejected: a second WK0-09 row"), chk)
        stray = dict(r["files"][0], part="ASY-14", path="stray/object")
        code, chk = c.check(c.planted("stray_part", [dict(r, files=r["files"] + [stray], file_count=len(r["files"]) + 1)]))
        self.assertTrue(problems(chk, "file part 'ASY-14' not in parts"), chk)
        self.assertNotEqual(code, 0)
        code, chk = c.check(c.planted("three_parts", [dict(r, parts=[p for p in r["parts"] if p["part"] != "CA-03"])]))
        self.assertTrue(problems(chk, "are not the four sources"), chk)

    def test_licence_rows(self):
        c = Case("licence")
        self.assertEqual(c.capture()[0], 0)

        def no_tu(rows):
            rows["ASY-12"]["obligations"] = []
        self.assertTrue(problems(c.check(c.plant_licence("asy12_no_tu", no_tu))[1], "ASY-12 lacks TermsUnverified"))

        def no_attr(rows):
            rows["ASY-15"]["obligations"] = []
        self.assertTrue(problems(c.check(c.plant_licence("asy15_no_attr", no_attr))[1], "ASY-15 lacks its attribution"))
        for tier in cac.WRONG_CLASSES:
            def wrong(rows, tier=tier):
                rows["ASY-12"]["licence_tier"] = tier
            code, chk = c.check(c.plant_licence("asy12_" + tier, wrong))
            self.assertTrue(problems(chk, f"wrong FE-23 class '{tier}'"), chk)
            self.assertEqual(code, 5)

    def test_missing_spr_file_is_partial(self):
        c = Case("spr_dead", spr_dead="2024/BigHillSwAssay.xlsx")
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r, parts = c.row(), c.parts()
        dead = c.base + "/spr/reports/Assays/2024/BigHillSwAssay.xlsx"
        self.assertEqual((r["status"], r["missing"], parts["ASY-12"]["status"]), ("Partial", [dead], "Partial"))
        self.assertEqual({p: parts[p]["status"] for p in ("CA-26", "ASY-15", "CA-03")}, dict.fromkeys(("CA-26", "ASY-15", "CA-03"), "Captured"))
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))

    def test_spr_count_short_is_never_padded(self):
        c = Case("spr_15", spr_15=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        p = c.parts()["ASY-12"]
        self.assertEqual((p["status"], p["excel_listed"]), ("Partial", 15))
        self.assertEqual(p["missing"], ["count:ASY-12 the page lists 15 Excel files, not 16"])
        r = c.row()
        lied = dict(r, status="Captured", missing=[], parts=[dict(x, status="Captured", missing=[]) for x in r["parts"]])
        code, chk = c.check(c.planted("spr_15_captured", [lied]))
        self.assertTrue(problems(chk, "ASY-12: 15 Excel files recorded, not 16"), chk)

    def test_all_four_gone_is_partial_naming_all(self):
        c = Case("all_gone", all_gone=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r, parts = c.row(), c.parts()
        self.assertEqual(r["status"], "Partial")  # X2 #13: never SourceGone as a whole
        for p in cac.PARTS:
            self.assertIn(f"part:{p} SourceGone", r["missing"])
            self.assertEqual(parts[p]["status"], "SourceGone")
            self.assertTrue(parts[p].get("mirror") or parts[p].get("coa_routes"), p)
        self.assertTrue(json.loads(parts["ASY-12"]["mirror"])["closest"]["available"])
        self.assertEqual(sum(1 for e in c.log() if e["event"] == "SOURCE_GONE"), 4)
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, [f"status Partial: missing {len(r['missing'])} object(s)"]))
        code, chk = c.check(c.planted("row_source_gone", [dict(r, status="SourceGone")]))
        self.assertTrue(problems(chk, "902 registry_load_rejected: a WK0-09 row is never SourceGone"), chk)

    def test_coa_routes_differ_keep_both(self):
        c = Case("coa_differ", coa_differ=True)
        self.assertEqual(c.capture()[0], 0)
        z = {e["url"]: e for e in c.log() if e["event"] == "fetched" and e["kind"] == "coa_zip"}
        self.assertEqual(len(z), 2)
        self.assertEqual(len({e["blake3"] for e in z.values()}), 2)
        self.assertEqual({u.rsplit("/", 2)[-2]: e["original"] for u, e in z.items()}, {"178": True, "netl": False})
        self.assertEqual(c.parts()["ASY-15"]["routes_equal"], False)
        self.assertEqual(c.check()[0], 0)

    def test_app_shell_resolved_through_publisher_api(self):
        c = Case("app_shell", eccc_app_shell=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        log = c.log()
        shells = [e for e in log if e["event"] == "served_type_mismatch"]
        self.assertEqual(len(shells), 9)  # every file URL in the package record answered with the app's HTML shell
        self.assertTrue(all(e["recorded"] is False and e["blake3"] == fa.b3_bytes(APP_SHELL) for e in shells))
        got = {e["url"]: e for e in log if e["event"] == "fetched" and e.get("resolved_via") == "publisher_api"}
        self.assertEqual(len(got), 9)
        csv = next(e for u, e in got.items() if u.endswith(cac.ECCC_CSV))
        self.assertIn("/ecapi/file?path=", csv["served_url"])
        self.assertEqual(csv["listed_url"], csv["url"])
        self.assertEqual(csv["blake3"], fa.b3_bytes(typed_bytes("eccc-db/" + cac.ECCC_CSV)))
        self.assertNotIn(fa.b3_bytes(APP_SHELL), {f["blake3"] for f in c.row()["files"] if "?" not in f["path"]
                                                  and not f["path"].endswith("/")})
        self.assertEqual(c.check()[0], 0)

    def test_app_shell_without_publisher_api_is_partial(self):
        c = Case("app_shell_no_api", eccc_app_shell=True, dead_prefixes=["/ecapi/"])
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        p = c.parts()["CA-26"]
        self.assertEqual(p["status"], "Partial")
        self.assertEqual(len(p["missing"]), 10)  # 9 files and the directory listing; an HTML shell is never the file
        self.assertTrue(any(m.endswith(cac.ECCC_CSV) for m in p["missing"]))
        shell = fa.b3_bytes(APP_SHELL)
        self.assertEqual([f["path"] for f in c.row()["files"] if f["blake3"] == shell],
                         [f for f in (fa.path_of(c.base + "/data/eccc-db/?lang=en"), fa.path_of(c.base + "/data/eccc-db/?lang=fr"))])
        unfetched = [e for e in c.log() if e["event"] == "object_unfetched" and e["part"] == "CA-26"]
        self.assertTrue(all(e.get("mirror", {}).get("closest") for e in unfetched))  # the mirror tried, not used
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 10 object(s)"]))

    def test_html_bytes_under_a_data_name_fail_the_check(self):
        c = Case("planted_shell")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        h = fa.store(c.intake, APP_SHELL)
        files = [dict(f, blake3=h, byte_len=len(APP_SHELL)) if f["path"].endswith(cac.ECCC_CSV) else f for f in r["files"]]
        code, chk = c.check(c.planted("shell_as_csv", [dict(r, files=files)]))
        self.assertTrue(problems(chk, f"served_type_mismatch: {fa.path_of(c.base + '/data/eccc-db/' + cac.ECCC_CSV)}: "
                                      "an HTML page served for a csv"), chk)
        self.assertNotEqual(code, 0)

    def test_terms_or_rights_missing_fails(self):
        c = Case("no_ogl", dead_prefixes=["/ogl"])
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        p = c.parts()["CA-26"]
        self.assertEqual((p["status"], p["terms_snapshot"]), ("Partial", ""))
        self.assertEqual(p["missing"], [f"terms:CA-26 {c.base}/ogl"])
        self.assertTrue(problems(c.check()[1], "part CA-26: terms_snapshot missing"))
        d = Case("no_rights")
        self.assertEqual(d.capture()[0], 0)
        r = d.row()
        stripped = dict(r, parts=[dict(x, rights_link="") if x["part"] == "ASY-15" else x for x in r["parts"]])
        code, chk = d.check(d.planted("no_rights", [stripped]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "part ASY-15: rights link missing"), chk)

    def test_metamorphic_order_and_copy(self):
        c = Case("metamorphic")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        rev = dict(r, files=list(reversed(r["files"])), parts=list(reversed(r["parts"])))
        self.assertEqual(fa.manifest_digest(rev["files"]), r["manifest"])
        self.assertEqual(c.check(c.planted("permuted", [rev]))[0], 0)
        qcopy, icopy = os.path.join(c.dir, "quarantine_copy"), os.path.join(c.dir, "intake_copy")
        shutil.copytree(c.quarantine, qcopy)
        shutil.copytree(c.intake, icopy)
        moved = dict(r, parts=[dict(x, intake="file://" + qcopy) if x.get("quarantine") else x for x in r["parts"]])
        path = c.planted("copied", [moved])
        code, out, err = c.run("check", "--intake", icopy, "--registry", path, "--evidence", c.evidence)
        self.assertEqual(code, 0, out + err)

    def test_replay_identical_then_changed(self):
        c = Case("replay")
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertTrue(json.loads(out)["identical"])
        c.handler.cfg = dict(c.handler.cfg, coa_differ=True)
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_signed_redirects_are_redacted(self):
        sas = ("https://acct.blob.core.windows.net/public/eccc-db/m.xml?se=2026-12-01&sp=r&sv=2022-11-02&sr=b"
               "&skoid=00000000-0000-0000-0000-000000000000&sig=abc%2Bdef%3D")
        self.assertEqual(fa.redact_signed(sas), "https://acct.blob.core.windows.net/public/eccc-db/m.xml?<signed-query-redacted>")
        s3 = "https://b.s3.amazonaws.com/k.csv?X-Amz-Algorithm=AWS4&X-Amz-Signature=ff00"
        self.assertTrue(fa.redact_signed(s3).endswith("k.csv?<signed-query-redacted>"))
        plain = "https://data-donnees.az.ec.gc.ca/api/file?path=%2Feccc-db%2Fa.csv"
        self.assertEqual(fa.redact_signed(plain), plain)

if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
