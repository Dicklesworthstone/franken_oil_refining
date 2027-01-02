#!/usr/bin/env python3
"""BD-011 cases for scripts/archive/cec_capture.py against a CEC-shaped fixture site served over real HTTP on 127.0.0.1.

The fixture site has the Fuels Watch landing page, the /media/6522 page that links the dated
/sites/default/files/YYYY-MM/WFW_Data_Web_ADA.xlsx workbook, the Conditions of Use page, and an Internet Archive
availability endpoint. The workbooks are real .xlsx files built with the stdlib, deterministically, with an Info sheet and
a Data sheet shaped like CEC's. Nothing is mocked. The cases never delete or overwrite a file: each case writes into a
fresh tests/.work/bd_011/<run>/<case>/ directory, and a changed site is a new directory the server is pointed at.
Run: python3 scripts/archive/test_bd_011.py
"""
import datetime as dt
import http.server
import json
import os
import subprocess
import sys
import threading
import time
import unittest
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "cec_capture.py")
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
WORK = os.path.join(ROOT, "tests", ".work", "bd_011", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
WB = "WFW_Data_Web_ADA.xlsx"
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402

SPLIT = [("Northern California", "2005-01-07", "2026-02-06"), ("Southern California", "2005-01-07", "2026-02-06"),
         ("(All)", "2026-02-13", "2026-11-20")]


def serial(d):
    return (dt.date.fromisoformat(d) - dt.date(1899, 12, 30)).days


def weeks(first, last, step=91):
    d, out = dt.date.fromisoformat(first), []
    while d <= dt.date.fromisoformat(last):
        out.append(d.isoformat())
        d += dt.timedelta(days=step)
    return out + ([last] if out[-1] != last else [])


def xlsx(regions, upload="November 25, 2026", region_column=True):
    """A deterministic CEC-shaped workbook: Info sheet (date range, last upload) and Data sheet."""
    def cell(ref, v):
        if isinstance(v, (int, float)):
            return f'<c r="{ref}"><v>{v}</v></c>'
        return f'<c r="{ref}" t="inlineStr"><is><t>{v}</t></is></c>'
    def sheet(rows):
        body = "".join(f'<row r="{i}">' + "".join(cell(f"{chr(65 + j)}{i}", v) for j, v in enumerate(r)) + "</row>"
                       for i, r in enumerate(rows, 1))
        return ('<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/'
                f'spreadsheetml/2006/main"><sheetData>{body}</sheetData></worksheet>')
    last = max(l for _, _, l in regions) if regions else "2026-11-20"
    info = [["California Energy Commission"], ["Weekly Fuels Watch Summary "],
            [f"Date Range: January 07, 2005 through the week ending {dt.date.fromisoformat(last):%B %d, %Y}"],
            ["Source: PIIRA Database"], [f"Date of Last Upload: {upload}"]]
    head = ["Date", "Product Category", "Product Type", "Throughput Type"] + (["Region"] if region_column else []) + \
           ["Throughput", "Stocks"]
    data = [head]
    for reg, first, lst in regions:
        for w in weeks(first, lst):
            data.append([serial(w), "Gasoline", "CARB Reformulated Gasoline", "Production"]
                        + ([reg] if region_column else []) + [812, 4100])
    files = {"[Content_Types].xml": '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>',
             "xl/workbook.xml": '<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                                '<sheets><sheet name="Info" sheetId="1"/><sheet name="Data" sheetId="2"/></sheets></workbook>',
             "xl/worksheets/sheet1.xml": sheet(info), "xl/worksheets/sheet2.xml": sheet(data)}
    import io
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name, text in files.items():
            z.writestr(zipfile.ZipInfo(name, date_time=(2026, 11, 25, 0, 0, 0)), text)
    return buf.getvalue()


def write(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "xb") as fh:  # "x": a fixture file is created once, never overwritten
        fh.write(data if isinstance(data, bytes) else data.encode())


def site(d, workbook=None, month="2026-10", link=True, earlier=None, wayback=None):
    write(os.path.join(d, "data-reports", "reports", "weekly-fuels-watch"),
          "<html><title>Weekly Fuels Watch</title><a href='/media/6522'>Data</a><a href='/conditions-of-use'>Conditions of Use</a></html>")
    href = f"<a href='/sites/default/files/{month}/{WB}'>Weekly Fuels Watch Data</a>" if link else "<p>coming soon</p>"
    write(os.path.join(d, "media", "6522"), f"<html><title>Weekly Fuels Watch Data</title>{href}</html>")
    write(os.path.join(d, "conditions-of-use"), "<html><h1>Conditions of Use</h1><p>Materials are free for public use "
          "consistent with the Public Records Act, provided the Energy Commission is credited.</p></html>")
    if workbook is not None:
        write(os.path.join(d, "sites", "default", "files", month, WB), workbook)
    for m, data in (earlier or {}).items():
        write(os.path.join(d, "sites", "default", "files", m, WB), data)
    write(os.path.join(d, "wayback", "available"), json.dumps(wayback if wayback is not None else {"archived_snapshots": {}}))
    return d


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass


class Case:
    def __init__(self, name, **site_kw):
        self.dir = os.path.join(WORK, name)
        self.cur = site(os.path.join(self.dir, "site"), **site_kw)
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), lambda *a: Handler(*a, directory=self.cur))
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake, self.registry = os.path.join(self.dir, "intake"), os.path.join(self.dir, "archive_snapshots.toml")
        self.evidence = os.path.join(self.dir, "evidence")

    def repoint(self, name, **site_kw):
        """Serve a new site directory (the old one is kept as it was)."""
        self.cur = site(os.path.join(self.dir, name), **site_kw)

    def capture(self, *extra, budget=True, env=None):
        args = [sys.executable, CAP, "capture", "--base", self.base, "--intake", self.intake, "--registry", self.registry,
                "--evidence", self.evidence, "--months-back", "3", "--delay", "0",
                "--mirror-api", self.base + "/wayback/available", *(BUDGET if budget else []), *extra]
        e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD") and not k.startswith("FORL_JOB_")}
        e.update(env or {})
        p = subprocess.run(args, capture_output=True, text=True, env=e)
        return p.returncode, p.stdout, p.stderr

    def check(self, registry=None):
        p = subprocess.run([sys.executable, TOOL, "check", "--snapshot-id", "WK0-08", "--intake", self.intake,
                            "--registry", registry or self.registry,
                            "--committed", os.path.join(self.evidence, "manifest.blake3")], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def region_check(self, registry=None):
        p = subprocess.run([sys.executable, CAP, "region-check", "--intake", self.intake,
                            "--registry", registry or self.registry], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def row(self, registry=None):
        return fa.load_registry(registry or self.registry)[0]

    def planted(self, name, **changes):
        r = dict(self.row())
        r.update(changes)
        path = os.path.join(self.dir, f"planted_{name}.toml")
        write(path, fa.dump_registry([r]))
        return path

    def log(self):
        with open(os.path.join(self.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]


class TestBD011(unittest.TestCase):
    def test_happy_path_split_captured(self):
        c = Case("happy", workbook=xlsx(SPLIT))
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r = c.row()
        self.assertEqual(r["status"], "Captured")
        self.assertEqual(r["missing"], [])
        self.assertTrue(r["quarantine"])
        self.assertEqual(r["grant"], "QuarantineCapture {Fetch, Retain}")
        self.assertEqual(r["citation_last_updated"], "November 25, 2026")
        self.assertIn("week ending November 20, 2026", r["workbook_date_range"])
        self.assertTrue(r["terms_snapshot"].startswith("blake3:"))
        self.assertTrue(r["resolution"]["resolved_workbook"].endswith(f"/2026-10/{WB}"))
        rc = json.loads(r["region_check"])[r["resolution"]["resolved_workbook"]]
        self.assertTrue(rc["passes"])
        self.assertEqual((rc["north"], rc["south"]), (["Northern California"], ["Southern California"]))
        self.assertEqual(rc["last_split_week"], "2026-02-06")
        self.assertEqual(rc["first_statewide_only_week"], "2026-02-13")
        self.assertEqual(r["file_count"], 3)  # landing page, media page, workbook (terms is the terms_snapshot)
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual(chk["arm_00a"], "pass")
        code, k = c.region_check()
        self.assertEqual(code, 0, k)
        self.assertEqual(k["problems"], [])
        events = [e["event"] for e in c.log()]
        for ev in ("capture_start", "resolution_hops", "resolution", "earlier_path_probe", "region_check", "capture_end"):
            self.assertIn(ev, events)

    def test_budget_undeclared_refused(self):
        c = Case("budget", workbook=xlsx(SPLIT))
        code, out, _ = c.capture(budget=False)
        self.assertEqual(code, 2)
        self.assertIn("919", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_scratch_intake_refused(self):
        c = Case("scratch", workbook=xlsx(SPLIT))
        code, out, _ = c.capture(env={"BIG_SCRATCH": c.dir})
        self.assertEqual(code, 2)
        self.assertIn("scratch_intake_refused", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_only_north_is_partial_naming_south(self):
        c = Case("north_only", workbook=xlsx([SPLIT[0], SPLIT[2]]))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual(r["missing"], ["region-category:south"])
        code, chk = c.check()
        self.assertEqual(code, 5)
        self.assertEqual(chk["problems"], ["status Partial: missing 1 object(s)"])  # accounting holds
        self.assertEqual(chk["arm_00a"], "fail")

    def test_unrecognized_codes_only_is_partial(self):
        c = Case("unrecognized", workbook=xlsx([("Bay Area", "2005-01-07", "2026-02-06"), SPLIT[2]]))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual(r["missing"], ["region-category:north", "region-category:south"])
        rc = json.loads(r["region_check"])[r["resolution"]["resolved_workbook"]]
        self.assertEqual(rc["unrecognized_non_statewide"], ["Bay Area"])
        self.assertFalse(rc["passes"])

    def test_statewide_only_is_source_gone_with_mirror(self):
        snap = {"archived_snapshots": {"closest": {"available": True, "status": "200", "timestamp": "20250601000000",
                                                   "url": f"http://web.archive.org/web/20250601000000/x/{WB}"}}}
        c = Case("statewide", workbook=xlsx([("(All)", "2005-01-07", "2026-11-20")]), wayback=snap)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "SourceGone")
        self.assertEqual(r["mirror"], snap["archived_snapshots"]["closest"]["url"])
        self.assertEqual(r["last_seen"], "unknown at capture")
        self.assertEqual(r["file_count"], 3)  # the statewide file is still kept with provenance
        self.assertIn("mirror_tried", [e["event"] for e in c.log()])
        code, chk = c.check()
        self.assertEqual(code, 5)
        self.assertEqual(chk["arm_00a"], "pass")  # §66.3: SourceGone plus the mirror tried, no integrity problem

    def test_region_column_dropped_is_source_gone(self):
        c = Case("no_region_col", workbook=xlsx([("(All)", "2005-01-07", "2026-11-20")], region_column=False))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        self.assertEqual(c.row()["status"], "SourceGone")
        self.assertIn("no snapshot", c.row()["mirror"])

    def test_no_workbook_link_is_source_gone(self):
        c = Case("no_link", link=False)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "SourceGone")
        self.assertEqual(r["resolution"]["resolved_workbook"], "")
        self.assertTrue(r["mirror"].startswith("tried "))

    def test_earlier_path_is_candidate_original(self):
        older = xlsx(SPLIT, upload="September 30, 2026")
        c = Case("earlier", workbook=xlsx(SPLIT), earlier={"2026-09": older})
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r = c.row()
        self.assertEqual(len(r["candidate_originals"]), 1)
        self.assertTrue(r["candidate_originals"][0]["url"].endswith(f"/2026-09/{WB}"))
        self.assertEqual(r["candidate_originals"][0]["blake3"], fa.b3_bytes(older))
        self.assertNotIn("mirror", r)
        roles = {v["role"] for v in json.loads(r["region_check"]).values()}
        self.assertEqual(roles, {"resolved", "earlier_path"})
        self.assertEqual(c.check()[0], 0)

    def test_split_only_at_earlier_path_is_partial(self):
        # The link gives no month, so the capture looks back from today: three months (`--months-back 3`).
        last_month = dt.date.today().replace(day=1) - dt.timedelta(days=1)
        c = Case("unresolved", link=False, earlier={f"{last_month:%Y-%m}": xlsx(SPLIT)})
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual(len(r["missing"]), 1)
        self.assertTrue(r["missing"][0].startswith("resolution:"))
        code, chk = c.check()
        self.assertEqual(chk["problems"], ["status Partial: missing 1 object(s)"])

    def test_replay_same_bytes_leaves_row_byte_identical(self):
        c = Case("replay_same", workbook=xlsx(SPLIT))
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertTrue(json.loads(out)["identical"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_replay_changed_workbook_exits_8_row_untouched(self):
        c = Case("replay_changed", workbook=xlsx(SPLIT))
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        c.repoint("site_next_week", workbook=xlsx(SPLIT[:2] + [("(All)", "2026-02-13", "2026-11-27")], upload="December 2, 2026"))
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        o = json.loads(out)
        self.assertFalse(o["identical"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)
        sup = os.path.dirname(o["log"])
        self.assertTrue(os.path.isfile(os.path.join(sup, "manifest.txt")))
        self.assertTrue(os.path.isfile(os.path.join(sup, "region_check.json")))

    def test_planted_rows_fail(self):
        c = Case("planted", workbook=xlsx(SPLIT))
        self.assertEqual(c.capture()[0], 0)
        flipped = c.planted("flipped_manifest", manifest="blake3:" + "0" * 64)
        self.assertEqual(c.check(flipped)[0], 8)
        rc = json.loads(c.row()["region_check"])
        u = next(iter(rc))
        rc[u] = dict(rc[u], passes=False)
        lied = c.planted("region_check_lie", region_check=json.dumps(rc, sort_keys=True))
        code, k = c.region_check(lied)
        self.assertEqual(code, 8)
        self.assertTrue(k["problems"])
        short = c.planted("captured_missing_terms", terms_snapshot="")
        self.assertEqual(c.check(short)[0], 5)

    def test_region_check_is_deterministic(self):
        a, b = xlsx(SPLIT), xlsx(SPLIT)
        self.assertEqual(a, b)
        sys.path.insert(0, os.path.dirname(CAP))
        import cec_capture
        self.assertEqual(cec_capture.region_check(a), cec_capture.region_check(b))
        bad = cec_capture.region_check(b"not a zip")
        self.assertEqual((bad["readable"], bad["passes"]), (False, False))


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
