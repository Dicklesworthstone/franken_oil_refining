#!/usr/bin/env python3
"""BD-009 cases for scripts/archive/csb_crawl.py against a CSB-shaped fixture site served over real HTTP on 127.0.0.1.

The fixture server maps `?pg=N` to index.pgN.html and `?F_InvestigationId=N` to index.invN.html, the way the CSB site
paginates its listings and filters its recommendations table. Nothing is mocked. The cases never delete or overwrite a
file: variants are built by copying into a fresh tests/.work/bd_009/<run>/ directory.
Run: python3 scripts/archive/test_bd_009.py
"""
import http.server
import json
import os
import shutil
import subprocess
import sys
import threading
import time
import unittest
import urllib.parse

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CRAWL = os.path.join(ROOT, "scripts", "archive", "csb_crawl.py")
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
SITE = os.path.join(ROOT, "tests", "fixtures", "bd_009", "site")
WORK = os.path.join(ROOT, "tests", ".work", "bd_009", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "2", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def translate_path(self, path):
        parts = urllib.parse.urlsplit(path)
        q = urllib.parse.parse_qs(parts.query)
        base = super().translate_path(parts.path)
        if os.path.isdir(base):
            if q.get("pg") and q["pg"][0] != "1":
                return os.path.join(base, f"index.pg{q['pg'][0]}.html")
            if q.get("F_InvestigationId"):
                return os.path.join(base, f"index.inv{q['F_InvestigationId'][0]}.html")
        return base


class Case:
    def __init__(self, name, drop=()):
        self.dir = os.path.join(WORK, name)
        self.site_dir = os.path.join(self.dir, "site")
        shutil.copytree(SITE, self.site_dir, ignore=lambda d, names: [n for n in names
                                                                       if os.path.relpath(os.path.join(d, n), SITE) in drop])
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), lambda *a: Handler(*a, directory=self.site_dir))
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake, self.registry = os.path.join(self.dir, "intake"), os.path.join(self.dir, "archive_snapshots.toml")
        self.evidence = os.path.join(self.dir, "evidence")

    def crawl(self, *extra, video_budget="0"):
        args = [sys.executable, CRAWL, "--base", self.base, "--intake", self.intake, "--registry", self.registry,
                "--evidence", self.evidence, "--delay", "0", *BUDGET, *extra]
        if video_budget is not None:
            args += ["--video-byte-budget", video_budget]
        p = subprocess.run(args, capture_output=True, text=True, env={k: v for k, v in os.environ.items()
                                                                     if k not in ("BIG_SCRATCH", "BUILD_SSD")})
        return p.returncode, p.stdout, p.stderr

    def check(self):
        p = subprocess.run([sys.executable, TOOL, "check", "--snapshot-id", "WK0-06", "--intake", self.intake,
                            "--registry", self.registry, "--committed", os.path.join(self.evidence, "manifest.blake3")],
                           capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def row(self):
        return fa.load_registry(self.registry)[0]

    def index(self):
        h = self.row()["investigation_index"][7:]
        with open(fa.blob_path(self.intake, h), encoding="utf-8") as fh:
            return {json.loads(x)["name"]: json.loads(x) for x in fh}

    def close(self):
        self.srv.shutdown()
        self.srv.server_close()


class BD009(unittest.TestCase):
    def tearDown(self):
        self.c.close()

    def test_happy_path(self):
        self.c = Case("happy")
        rc, out, err = self.c.crawl()
        self.assertEqual(rc, 0, out + err)
        r = self.c.row()
        self.assertEqual((r["status"], r["investigations"], r["investigations_missing"]), ("Captured", 4, []))
        idx = self.c.index()
        self.assertEqual(sorted(idx), ["Alpha Explosion", "Beta Fire", "Delta Leak", "Gamma Release"])  # union of both seeds
        a = idx["Alpha Explosion"]
        self.assertEqual((a["location"], a["accident_occurred_on"], a["final_report_released_on"], a["accident_type"]),
                         ("Plaquemine, LA", "07/14/2023", "02/26/2026", "Explosion and Fire"))
        self.assertTrue(all(d["captured"] for d in a["documents"]))
        self.assertEqual(a["video_pages"][0]["embeds"], ["https://www.youtube.com/embed/FIXTURE123"])
        self.assertEqual(a["video_files"][0]["mode"], "metadata_only")  # budget 0: metadata only
        paths = {f["path"].split("/", 1)[1] for f in r["files"] if not f["path"].startswith("forl-index/")}
        for want in ("assets/recommendation/Status_Change_Summary_Alpha_R2_O-ARAR.pdf",  # from the filtered table
                     "investigations/completed-investigations/?pg=2", "assets/1/20/Alpha_Final_Report.pdf?17322"):
            self.assertIn(want, paths)
        self.assertNotIn("assets/video/alpha.mp4", paths)
        rc, res = self.c.check()
        self.assertEqual((rc, res["arm_00a"]), (0, "pass"), res["problems"])

    def test_video_budget_undeclared_refused(self):
        self.c = Case("nobudget")
        rc, out, _ = self.c.crawl(video_budget=None)
        self.assertEqual((rc, json.loads(out)["code"]), (2, 919))

    def test_video_bytes_kept_within_budget(self):
        self.c = Case("videobytes")
        self.assertEqual(self.c.crawl(video_budget="1000")[0], 0)
        self.assertEqual(self.c.index()["Alpha Explosion"]["video_files"][0]["mode"], "bytes")

    def test_partial_missing_report(self):
        self.c = Case("partial", drop=("assets/1/20/Beta_Report.pdf",))
        rc, _, _ = self.c.crawl()
        self.assertEqual(rc, 5)
        r = self.c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertTrue(r["missing"][0].endswith("/assets/1/20/Beta_Report.pdf"))
        self.assertEqual(self.c.check()[0], 5)

    def test_denominator_never_shrinks(self):
        self.c = Case("shrink", drop=("delta-leak",))
        self.assertEqual(self.c.crawl()[0], 5)
        r = self.c.row()
        self.assertEqual(r["investigations"], 4)
        self.assertTrue(r["investigations_missing"][0].endswith("/delta-leak/"))
        self.assertFalse(self.c.index()["Delta Leak"]["page"]["captured"])
        rc, res = self.c.check()
        self.assertEqual(rc, 5)

    def test_replay_same_bytes_row_unchanged(self):
        self.c = Case("replay")
        self.assertEqual(self.c.crawl()[0], 0)
        with open(self.c.registry, "rb") as fh:
            before = fh.read()
        rc, out, _ = self.c.crawl()
        self.assertEqual((rc, json.loads(out)["same"]), (0, True))
        with open(self.c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)


if __name__ == "__main__":
    unittest.main(verbosity=2)
