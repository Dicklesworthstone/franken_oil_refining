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
import re
import shutil
import subprocess
import sys
import threading
import time
import unittest
import urllib.parse
from concurrent.futures import ThreadPoolExecutor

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

    def do_GET(self):
        with self.server.request_lock:
            self.server.requests.append(("GET", self.path))
        gate = self.server.gates.get(self.path)
        if gate:
            entered, released = gate
            entered.set()
            released.wait(20)
        try:
            super().do_GET()
        except (BrokenPipeError, ConnectionResetError):
            pass  # The interruption test terminates a real client while its HTTP response is outstanding.

    def do_HEAD(self):
        with self.server.request_lock:
            self.server.requests.append(("HEAD", self.path))
        super().do_HEAD()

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


# The fixture intake lies in the checkout, which may itself be on a scratch disk; the scratch rule has its own tests.
ENV = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD")}


class Case:
    def __init__(self, name, drop=()):
        self.dir = os.path.join(WORK, name)
        self.site_dir = os.path.join(self.dir, "site")
        shutil.copytree(SITE, self.site_dir, ignore=lambda d, names: [n for n in names
                                                                       if os.path.relpath(os.path.join(d, n), SITE) in drop])
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), lambda *a: Handler(*a, directory=self.site_dir))
        self.srv.requests, self.srv.gates = [], {}
        self.srv.request_lock = threading.Lock()
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.intake, self.registry = os.path.join(self.dir, "intake"), os.path.join(self.dir, "archive_snapshots.toml")
        self.evidence = os.path.join(self.dir, "evidence")

    def start(self, *extra, video_budget="0"):
        args = [sys.executable, CRAWL, "--base", self.base, "--intake", self.intake, "--registry", self.registry,
                "--evidence", self.evidence, "--delay", "0", "--attempts", "1", *BUDGET, *extra]
        if video_budget is not None:
            args += ["--video-byte-budget", video_budget]
        return subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=ENV)

    def crawl(self, *extra, video_budget="0"):
        p = self.start(*extra, video_budget=video_budget)
        out, err = p.communicate(timeout=300)
        return p.returncode, out, err

    def restore(self, relative):
        source, target = os.path.join(SITE, relative), os.path.join(self.site_dir, relative)
        if os.path.isdir(source):
            shutil.copytree(source, target)
        else:
            shutil.copy2(source, target)

    def checkpoint(self):
        path = os.path.join(self.intake, "csb-progress", fa.b3_bytes(b"WK0-06"), "checkpoint.json")
        with open(path, encoding="utf-8") as fh:
            return json.load(fh)

    def check(self):
        p = subprocess.run([sys.executable, TOOL, "check", "--snapshot-id", "WK0-06", "--intake", self.intake,
                            "--registry", self.registry, "--committed", os.path.join(self.evidence, "manifest.blake3")],
                           capture_output=True, text=True, env=ENV)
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

    def test_resume_fetches_only_missing_objects_and_completed_retry_is_idempotent(self):
        self.c = Case("resume", drop=("assets/1/20/Beta_Report.pdf",))
        self.assertEqual(self.c.crawl()[0], 5)
        original = self.c.row()
        self.c.srv.requests.clear()
        code, out, _ = self.c.crawl()
        self.assertEqual((code, json.loads(out)["code"]), (2, 902))
        self.assertEqual(self.c.srv.requests, [])
        self.c.restore("assets/1/20/Beta_Report.pdf")
        code, out, err = self.c.crawl("--resume")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.c.srv.requests, [("GET", "/assets/1/20/Beta_Report.pdf")])
        finished = self.c.row()
        self.assertEqual(finished["index_snapshot"], original["index_snapshot"])
        old = {f["path"]: f["blake3"] for f in original["files"] if not f["path"].startswith("forl-index/")}
        self.assertEqual({f["path"]: f["blake3"] for f in finished["files"] if f["path"] in old}, old)
        self.assertEqual(self.c.check()[0], 0)
        before = open(self.c.registry, "rb").read()
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume")
        self.assertEqual((code, json.loads(out)["unchanged"]), (0, True), out + err)
        self.assertEqual(self.c.srv.requests, [])
        self.assertEqual(open(self.c.registry, "rb").read(), before)

    def test_removed_publisher_item_stays_in_the_original_denominator_and_gap_list(self):
        self.c = Case("removed", drop=("delta-leak",))
        self.assertEqual(self.c.crawl()[0], 5)
        original = self.c.row()
        path = os.path.join(self.c.site_dir, "recommendations", "index.html")
        text = open(path, encoding="utf-8").read()
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(re.sub(r'<h2><a href="/delta-leak/".*?</h2>', "", text))
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume")
        self.assertEqual(code, 5, out + err)
        current = self.c.row()
        self.assertEqual((current["investigations"], current["index_snapshot"]), (4, original["index_snapshot"]))
        self.assertEqual(current["investigations_missing"], [self.c.base + "/delta-leak/"])
        self.assertEqual(self.c.srv.requests, [("GET", "/delta-leak/")])
        self.assertIn("Delta Leak", self.c.index())
        self.c.restore("delta-leak")
        self.assertEqual(self.c.crawl("--resume")[0], 0)
        self.assertEqual(self.c.row()["investigations"], 4)

    def test_listing_page_budget_is_partial_and_resume_extends_without_refetching_seeds(self):
        self.c = Case("pagination")
        code, out, err = self.c.crawl("--max-pages", "1")
        self.assertEqual(code, 5, out + err)
        original = self.c.row()
        self.assertEqual(original["investigations"], 3)
        next_page = "/investigations/completed-investigations/?pg=2"
        self.assertEqual(original["missing"], [self.c.base + next_page])
        self.assertEqual(self.c.check()[0], 5)
        original_denominator = open(fa.blob_path(self.c.intake, original["index_snapshot"][7:]), "rb").read()
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume", "--max-pages", "2")
        self.assertEqual(code, 0, out + err)
        current = self.c.row()
        self.assertEqual(current["investigations"], 4)
        self.assertEqual(current["denominator_extends"], original["index_snapshot"])
        self.assertEqual(open(fa.blob_path(self.c.intake, original["index_snapshot"][7:]), "rb").read(), original_denominator)
        self.assertEqual(set(self.c.srv.requests), {("GET", next_page), ("GET", "/gamma-release/"),
                                                  ("GET", "/assets/1/20/Gamma_Report.pdf")})
        self.assertEqual(self.c.check()[0], 0)

    def test_pagination_resume_reserves_retained_video_bytes_before_new_sorted_urls(self):
        self.c = Case("video-pagination")
        original_video = os.path.join(self.c.site_dir, "assets", "video", "alpha.mp4")
        allowance = str(os.path.getsize(original_video))
        new_video = os.path.join(self.c.site_dir, "assets", "video", "aaa.mp4")
        shutil.copy2(original_video, new_video)
        with open(os.path.join(self.c.site_dir, "gamma-release", "index.html"), "a", encoding="utf-8") as fh:
            fh.write('<a href="/assets/video/aaa.mp4">A newly discovered video</a>')
        self.assertEqual(self.c.crawl("--max-pages", "1", video_budget=allowance)[0], 5)
        original = self.c.row()
        retained = next(f for f in original["files"] if f["path"].endswith("/assets/video/alpha.mp4"))
        self.assertEqual(self.c.index()["Alpha Explosion"]["video_files"][0]["mode"], "bytes")
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume", "--max-pages", "2", video_budget=allowance)
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.c.index()["Alpha Explosion"]["video_files"][0]["mode"], "bytes")
        self.assertEqual(self.c.index()["Gamma Release"]["video_files"][0]["mode"], "metadata_only")
        self.assertIn(retained, self.c.row()["files"])
        self.assertFalse(any(f["path"].endswith("/assets/video/aaa.mp4") for f in self.c.row()["files"]))
        self.assertNotIn(("GET", "/assets/video/aaa.mp4"), self.c.srv.requests)
        self.assertNotIn(("GET", "/assets/video/alpha.mp4"), self.c.srv.requests)
        self.assertNotIn(("HEAD", "/assets/video/alpha.mp4"), self.c.srv.requests)
        self.assertEqual(self.c.check()[0], 0)

    def test_corrupt_or_missing_retained_bytes_refuse_before_network_or_registry_changes(self):
        self.c = Case("corrupt", drop=("assets/1/20/Beta_Report.pdf",))
        self.assertEqual(self.c.crawl()[0], 5)
        before = open(self.c.registry, "rb").read()
        item = next(f for f in self.c.row()["files"] if "Alpha_Final_Report.pdf" in f["path"])
        blob = fa.blob_path(self.c.intake, item["blake3"])
        raw = open(blob, "rb").read()
        os.chmod(blob, 0o644)
        with open(blob, "ab") as fh:
            fh.write(b"changed")
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume")
        self.assertEqual((code, json.loads(out)["code"]), (8, 505), out + err)
        self.assertEqual(self.c.srv.requests, [])
        self.assertEqual(open(self.c.registry, "rb").read(), before)
        with open(blob, "wb") as fh:
            fh.write(raw)
        backup = os.path.join(self.c.dir, "removed-original-blob")
        os.rename(blob, backup)
        code, out, err = self.c.crawl("--resume")
        self.assertEqual((code, json.loads(out)["code"]), (5, 506), out + err)
        self.assertEqual(self.c.srv.requests, [])
        self.assertEqual(open(self.c.registry, "rb").read(), before)

    def test_interrupted_resume_keeps_verified_fetch_progress_before_publication(self):
        self.c = Case("interrupted", drop=("assets/1/20/Beta_Report.pdf", "assets/1/20/Gamma_Report.pdf"))
        self.assertEqual(self.c.crawl()[0], 5)
        before = open(self.c.registry, "rb").read()
        for path in ("assets/1/20/Beta_Report.pdf", "assets/1/20/Gamma_Report.pdf"):
            self.c.restore(path)
        entered, released = threading.Event(), threading.Event()
        self.c.srv.gates["/assets/1/20/Gamma_Report.pdf"] = (entered, released)
        process = self.c.start("--resume", "--cores", "1")
        try:
            self.assertTrue(entered.wait(15), "the real HTTP crawl never reached its interruption point")
            checkpoint = self.c.checkpoint()
            self.assertIn(self.c.base + "/assets/1/20/Beta_Report.pdf", checkpoint["objects"])
            self.assertEqual(open(self.c.registry, "rb").read(), before)
        finally:
            process.terminate()
            process.communicate(timeout=60)
            released.set()
        self.c.srv.gates.clear()
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume", "--cores", "1")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.c.srv.requests, [("GET", "/assets/1/20/Gamma_Report.pdf")])
        self.assertEqual(self.c.check()[0], 0)

    def test_concurrent_resume_fetches_the_missing_report_once(self):
        self.c = Case("concurrent", drop=("assets/1/20/Beta_Report.pdf",))
        self.assertEqual(self.c.crawl()[0], 5)
        self.c.restore("assets/1/20/Beta_Report.pdf")
        self.c.srv.requests.clear()
        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(lambda _: self.c.crawl("--resume"), range(2)))
        self.assertEqual([row[0] for row in results], [0, 0], results)
        self.assertEqual(self.c.srv.requests, [("GET", "/assets/1/20/Beta_Report.pdf")])
        self.assertEqual(self.c.check()[0], 0)

    def test_legacy_partial_row_without_a_checkpoint_resumes_from_its_verified_archive(self):
        self.c = Case("legacy", drop=("assets/1/20/Beta_Report.pdf",))
        self.assertEqual(self.c.crawl()[0], 5)
        original = self.c.row()
        checkpoint = os.path.join(self.c.intake, "csb-progress", fa.b3_bytes(b"WK0-06"), "checkpoint.json")
        os.rename(checkpoint, os.path.join(self.c.dir, "unused-progress.json"))
        self.c.restore("assets/1/20/Beta_Report.pdf")
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.c.srv.requests, [("GET", "/assets/1/20/Beta_Report.pdf")])
        self.assertEqual(self.c.row()["index_snapshot"], original["index_snapshot"])
        self.assertEqual(self.c.check()[0], 0)

    def test_interrupted_initial_capture_resumes_before_a_registry_row_exists(self):
        self.c = Case("initial-interruption")
        entered, released = threading.Event(), threading.Event()
        self.c.srv.gates["/gamma-release/"] = (entered, released)
        process = self.c.start("--cores", "1")
        try:
            self.assertTrue(entered.wait(15), "initial crawl never reached the interruption point")
            self.assertFalse(os.path.exists(self.c.registry))
            saved = set(self.c.checkpoint()["objects"])
            self.assertTrue(any("/completed-investigations/" in url for url in saved))
        finally:
            process.terminate()
            process.communicate(timeout=60)
            released.set()
        self.c.srv.gates.clear()
        self.c.srv.requests.clear()
        code, out, err = self.c.crawl("--resume", "--cores", "1")
        self.assertEqual(code, 0, out + err)
        self.assertFalse(saved & {self.c.base + path for method, path in self.c.srv.requests if method == "GET"})
        self.assertEqual(self.c.row()["investigations"], 4)
        self.assertEqual(self.c.check()[0], 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
