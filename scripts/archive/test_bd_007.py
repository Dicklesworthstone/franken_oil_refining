#!/usr/bin/env python3
"""BD-007 cases for scripts/archive/nei_capture.py against a fixture site served over real HTTP on 127.0.0.1.

The fixture server answers the routes the capture uses, shaped like the live pages:
  /nei/supporting   the 2023 NEI supporting-data page (a page variant from tests/fixtures/bd_007/);
  /gaftp/air/nei/2023/...   the facility-process zip, the SMOKE flat files and the TSD book under doc/TSD/;
  /disclaimers (EPA terms) and /wayback/available (the mirror API). The page's documentation link is a 404, as live.
A case can swap the page, truncate the flat file (always or once), drop the TSD, kill the page or drop the terms page.
Nothing is mocked. The cases never delete or overwrite a file: each writes into a fresh tests/.work/bd_007/<run>/<case>/.
Run: python3 scripts/archive/test_bd_007.py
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
CAP = os.path.join(ROOT, "scripts", "archive", "nei_capture.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_007")
WORK = os.path.join(ROOT, "tests", ".work", "bd_007", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "2", "--mem-gb", "0.5", "--wall-min", "5"]
FP = "2023nei_facility_process_byregion_21jul2026.zip"
FF = "SmokeFlatFile_POINT_20260720.zip"
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402
import nei_capture as nc  # noqa: E402


def fixture(*p):
    with open(os.path.join(FIX, *p), "rb") as fh:
        return fh.read()


def read_json(path):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


class Handler(http.server.BaseHTTPRequestHandler):
    cfg = {}
    base = ""
    hits = {}

    def log_message(self, *a):
        pass

    def send(self, code, body, ctype="text/html"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Last-Modified", "Tue, 21 Jul 2026 11:37:00 GMT")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        c, path = self.cfg, urllib.parse.urlsplit(self.path).path
        self.hits[path] = self.hits.get(path, 0) + 1
        if path == "/nei/supporting" and not c.get("dead"):
            page = fixture(*c.get("page", ("honest", "supporting.html")))
            return self.send(200, page.replace(b"{gaftp}", (self.base + "/gaftp").encode()))
        if path.endswith("/data_summaries//" + FP) or path.endswith("/data_summaries/" + FP):
            return self.send(200, fixture("honest", FP), "application/zip")
        if path.endswith("/flat_files/" + FF):
            cut = c.get("truncated") or (c.get("truncated_once") and self.hits[path] == 1)
            body = fixture("planted", "SmokeFlatFile_POINT_20260720_truncated.zip") if cut else fixture("honest", FF)
            return self.send(200, body, "application/zip")
        tsd = "/gaftp/air/nei/2023/doc/TSD/"
        if path.startswith(tsd) and not c.get("no_tsd"):
            rel = path[len(tsd):] or "index.html"
            p = os.path.join(FIX, "honest", "tsd", *rel.split("/"))
            if os.path.isfile(p) and not (c.get("dead_tsd_figure") and rel == "figures/bg.png"):
                body = fixture("honest", "tsd", *rel.split("/"))
                if rel == "point-sources.html" and c.get("tsd_revised"):
                    body = body.replace(b"3.2 Point source approach", b"3.2 Point source approach (revised)")
                return self.send(200, body)
        if path == "/disclaimers" and not c.get("no_terms"):
            return self.send(200, b"<html>EPA disclaimers</html>")
        if path == "/wayback/available":
            snap = {"available": True, "url": "http://web.archive.org/web/2026/x", "timestamp": "20260101000000"}
            return self.send(200, json.dumps({"archived_snapshots": {"closest": snap}}).encode(), "application/json")
        return self.send(404, b"not found")


class Case:
    def __init__(self, name, **cfg):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)
        self.handler = type("H", (Handler,), {"cfg": cfg, "hits": {}})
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

    def capture(self, budget=BUDGET, env=None, extra=()):
        b = self.base
        return self.run("capture", "--page", b + "/nei/supporting", "--terms-url", b + "/disclaimers",
                        "--tsd-url", b + "/gaftp/air/nei/2023/doc/TSD/", "--mirror-api", b + "/wayback/available",
                        "--attempts", "1", "--timeout", "30", "--intake", self.intake, "--registry", self.registry,
                        "--evidence", self.evidence, *budget, *extra, env=env)

    def check(self, registry=None, intake=None):
        self.n += 1
        code, out, err = self.run("check", "--intake", intake or self.intake, "--registry", registry or self.registry,
                                  "--evidence", self.evidence, "--output", os.path.join(self.dir, f"check_{self.n}.json"))
        return code, json.loads(out)

    def row(self):
        return fa.load_registry(self.registry)[0]

    def log(self, evidence=None):
        with open(os.path.join(evidence or self.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def scoped(self):
        with open(os.path.join(self.evidence, "scoped_list.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def planted(self, name, rows):
        path = os.path.join(self.dir, f"planted_{name}.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(rows))
        return path


def problems(chk, text):
    return [p for p in chk["problems"] if text in p]


class TestBD007(unittest.TestCase):
    def test_happy_path_captured(self):
        c = Case("happy")
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["source_ids"], r["snapshot_id"], r["tsd_status"]), ("Captured", ["EPA-17"], "WK0-04", "captured"))
        self.assertEqual([p["part"] for p in r["parts"]], ["EPA-17"])
        self.assertEqual(r["page_last_updated"], "October 28, 2026")
        self.assertEqual(r["file_count"], 1 + 2 + 7)  # the page, two zips, the TSD book (7 objects)
        for name in (FP, FF):
            f = next(f for f in r["files"] if f["path"].endswith(name))
            self.assertEqual(f["blake3"], fa.b3_bytes(fixture("honest", name)))
        self.assertFalse(any("ONROAD" in f["path"] for f in r["files"]))  # out of scope
        s = c.scoped()
        req = [x for x in s if x["required"]]
        self.assertEqual(sorted((x["class"], x["status"]) for x in req),
                         [("facility_process_zip", "captured"), ("smoke_point_flat_file", "captured"),
                          ("supporting_data_page", "captured")])
        self.assertEqual(len([x for x in s if x["class"] == "tsd" and x["status"] == "captured"]), 7)
        log = c.log()
        zips = [e for e in log if e["event"] == "fetched" and e.get("kind") == "zip"]
        self.assertTrue(all(z["zip_ok"] and z["members"] for z in zips))
        fpe = next(z for z in zips if z["url"].endswith(FP))
        self.assertEqual(fpe["catalogue_bytes"], 421 * 10**6)  # a sanity note only
        doc = [e for e in log if e["event"] == "documentation_link"]
        self.assertEqual([(d["http_status"], d["resolved"], d["counted"]) for d in doc], [(404, False, False)])
        self.assertTrue(doc[0]["mirror"]["closest"]["available"])
        summ = next(e for e in log if e["event"] == "tsd_summary")
        self.assertEqual(summ["external"], ["https://cdn.jsdelivr.net/npm/fuse.js@6.4.6/dist/fuse.min.js",
                                            "https://github.com/USEPA/EIB-TSD/tree/main/2023/NEI"])
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual((chk["arm_00a"], chk["check"]), ("pass", "archive manifest evidence check"))
        self.assertEqual(sorted(chk["zips_verified"]), ["facility_process_zip", "smoke_point_flat_file"])

    def test_budget_without_wall_time_refused(self):
        c = Case("budget")
        code, out, _ = c.capture(budget=["--cores", "2", "--mem-gb", "0.5"])
        self.assertEqual(code, 2)
        self.assertIn("919", out)
        self.assertIn("wall_min", out)
        self.assertFalse(os.path.exists(c.registry))

    def test_scratch_intake_refused(self):
        c = Case("scratch")
        code, out, _ = c.capture(env={"BUILD_SSD": c.dir})
        self.assertEqual(code, 2)
        self.assertIn("scratch_intake_refused", out)

    def test_tsd_documented_missing_is_still_captured(self):
        c = Case("tsd_documented", page=("honest", "supporting_tsd_documented_missing.html"), no_tsd=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["tsd_status"]), ("Captured", "documented_missing"))
        t = [x for x in c.scoped() if x["class"] == "tsd"]
        self.assertEqual([(x["status"], x["required"]) for x in t], [("documented_missing", False)])
        self.assertIn("coming soon", t[0]["note"])
        self.assertEqual(c.check()[0], 0)

    def test_tsd_not_posted_is_recorded_not_failed(self):
        c = Case("tsd_absent", no_tsd=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertEqual(c.row()["tsd_status"], "not_found")
        self.assertEqual([x["status"] for x in c.scoped() if x["class"] == "tsd"], ["not_found_unlisted"])

    def test_required_object_documented_missing_is_partial(self):
        c = Case("flat_unavailable", page=("planted", "supporting_flatfile_unavailable.html"))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["missing"]), ("Partial", ["required:smoke_point_flat_file"]))
        rec = next(x for x in c.scoped() if x["class"] == "smoke_point_flat_file")
        self.assertEqual((rec["status"], rec["kind"]), ("documented_missing", "documented_missing_receipt"))
        self.assertIn("temporarily unavailable", rec["note"])
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))  # accounting holds
        lied = dict(r, status="Captured", missing=[], parts=[dict(p, status="Captured", missing=[]) for p in r["parts"]])
        code, chk = c.check(c.planted("labelled_captured", [lied]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "row says Captured without the required smoke_point_flat_file"), chk)
        self.assertTrue(problems(chk, "required object documented missing or absent"), chk)

    def test_withdrawal_notice_is_never_captured(self):
        c = Case("withdrawn", page=("planted", "supporting_withdrawn.html"))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertEqual(r["missing"], ["required:facility_process_zip", "required:smoke_point_flat_file"])
        self.assertTrue(all(x["status"] == "documented_missing" and "withdrawn" in x["note"]
                            for x in c.scoped() if x["class"] in ("facility_process_zip", "smoke_point_flat_file")))

    def test_undocumented_gap_is_partial(self):
        c = Case("gap", page=("planted", "supporting_undocumented_gap.html"))
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        rec = next(x for x in c.scoped() if x["class"] == "smoke_point_flat_file")
        self.assertEqual((rec["listed"], rec["status"]), ("absent", "missing"))
        self.assertEqual(c.row()["missing"], ["required:smoke_point_flat_file"])

    def test_truncated_transfer_is_never_recorded(self):
        c = Case("truncated", truncated=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        url = c.base + "/gaftp/air/nei/2023/flat_files/" + FF
        self.assertEqual((r["status"], r["missing"]), ("Partial", [url]))
        bad = [e for e in c.log() if e["event"] == "zip_integrity_failed"]
        self.assertEqual([e["attempt"] for e in bad], [1, 2])
        cut = fixture("planted", "SmokeFlatFile_POINT_20260720_truncated.zip")
        self.assertEqual((bad[0]["byte_len"], bad[0]["blake3"], bad[0]["recorded"]), (len(cut), fa.b3_bytes(cut), False))
        self.assertFalse(os.path.exists(fa.blob_path(c.intake, fa.b3_bytes(cut))))
        self.assertEqual(next(x for x in c.scoped() if x["class"] == "smoke_point_flat_file")["reason"], "zip_integrity_failed")

    def test_truncated_once_is_refetched(self):
        c = Case("truncated_once", truncated_once=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertEqual(len([e for e in c.log() if e["event"] == "zip_integrity_failed"]), 1)

    def test_planted_truncated_blob_fails_check(self):
        c = Case("planted_truncated")
        self.assertEqual(c.capture()[0], 0)
        r = c.row()
        cut = fixture("planted", "SmokeFlatFile_POINT_20260720_truncated.zip")
        h = fa.store(c.intake, cut)
        files = [dict(f, blake3=h, byte_len=len(cut)) if f["path"].endswith(FF) else f for f in r["files"]]
        bad = dict(r, files=files, manifest=fa.manifest_digest(files),
                   parts=[dict(p, manifest=fa.manifest_digest(files)) for p in r["parts"]])
        code, chk = c.check(c.planted("truncated_flat_file", [bad]))
        self.assertEqual(code, 8)  # the committed digest disagrees too
        self.assertTrue(problems(chk, "smoke_point_flat_file: archive integrity check failed"), chk)
        self.assertTrue(problems(chk, "captured but not in the row with its digest"), chk)

    def test_tsd_bound_is_a_named_gap(self):
        c = Case("bound")
        code, out, err = c.capture(extra=("--tsd-max-objects", "3"))
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["missing"], r["tsd_status"]), (["bound:tsd 3 objects reached"], "bound_reached"))
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))

    def test_dead_page_is_source_gone_with_mirror(self):
        c = Case("dead", dead=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["files"]), ("SourceGone", []))
        self.assertTrue(json.loads(r["mirror"])["EPA-17"]["closest"]["available"])
        self.assertTrue(any(e["event"] == "SOURCE_GONE" for e in c.log()))
        code, chk = c.check()
        self.assertEqual((code, chk["arm_00a"]), (5, "pass"))

    def test_dead_object_logs_source_gone_with_mirror(self):
        c = Case("dead_object", dead_tsd_figure=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        url = c.base + "/gaftp/air/nei/2023/doc/TSD/figures/bg.png"
        r = c.row()
        self.assertEqual((r["status"], r["missing"]), ("Partial", [url]))
        log = c.log()
        gone = [e for e in log if e["event"] == "SOURCE_GONE"]
        self.assertEqual([e["url"] for e in gone], [url])
        self.assertEqual((gone[0]["http_status"], gone[0]["substituted"]), (404, False))
        self.assertEqual(gone[0]["mirror"]["queried_url"], url)
        self.assertTrue(gone[0]["mirror"]["closest"]["available"])
        unf = [i for i, e in enumerate(log) if e["event"] == "object_unfetched" and e["url"] == url]
        self.assertEqual(log.index(gone[0]), unf[0] + 1)  # the receipt follows the unfetched record
        self.assertFalse(any(e["event"] == "fetched" and e["url"] == url for e in log))  # nothing substituted

    def test_missing_terms_or_rights_fails(self):
        c = Case("no_terms", no_terms=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        self.assertEqual(c.row()["status"], "Partial")
        self.assertTrue(problems(c.check()[1], "terms_snapshot missing"))
        d = Case("no_rights")
        self.assertEqual(d.capture()[0], 0)
        code, chk = d.check(d.planted("no_rights", [dict(d.row(), rights_link="")]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "rights link missing"), chk)

    def test_metamorphic_copy_permute_and_recapture(self):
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
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()  # the unchanged page again: a replay, the same scoped list
        self.assertEqual(code, 0, out + err)
        o = json.loads(out)
        self.assertTrue(o["identical"])
        self.assertEqual(o["scoped_list"], r["scoped_list"])
        sup = os.path.join(c.evidence, "supplementary", os.listdir(os.path.join(c.evidence, "supplementary"))[0])
        self.assertTrue([e for e in c.log(sup) if e["event"] == "capture_end"][0]["same_scoped_list"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_replay_changed_bytes_never_rewrite(self):
        c = Case("replay_changed")
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        c.handler.cfg = dict(c.handler.cfg, tsd_revised=True)
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        self.assertFalse(json.loads(out)["identical"])
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_units(self):
        base = "http://h/nei"
        page = fixture("honest", "supporting.html").replace(b"{gaftp}", b"http://g")
        s, links = nc.scoped_from_page(page, base)
        self.assertEqual(sorted((x["class"], x["listed"]) for x in s),
                         [("facility_process_zip", "linked"), ("smoke_point_flat_file", "linked")])
        self.assertNotIn("http://h/sites/footer.zip", links)  # outside <main>
        s, _ = nc.scoped_from_page(fixture("planted", "supporting_withdrawn.html"), base)
        self.assertEqual({x["listed"] for x in s}, {"documented_missing"})
        self.assertTrue(nc.zip_check(fixture("honest", FF))["zip_ok"])
        z = nc.zip_check(fixture("planted", "SmokeFlatFile_POINT_20260720_truncated.zip"))
        self.assertFalse(z["zip_ok"])
        inside, outside = nc.tsd_refs(fixture("honest", "tsd", "libs", "style.css"), "http://g/TSD/libs/style.css", "http://g/TSD/")
        self.assertEqual((inside, outside), (["http://g/TSD/figures/bg.png"], []))
        self.assertEqual(nc.note_for("SMOKE flat files: Point, Onroad.", r"\bpoint\b"), "")

    def test_script_bodies_are_not_references(self):
        page = (b'<html><head><script src="libs/app.js"></script><script>\n    var src = "true";\n'
                b'    if (src === "" || src === "true") src = "https://cdn.example/mathjax.js";\n</script></head>'
                b'<body><a href="ch1.html">1</a><img src="figures/a.png"></body></html>')
        base = "https://h/doc/TSD/"
        inside, outside = nc.tsd_refs(page, base + "index.html", base)
        self.assertEqual(sorted(inside), [base + "ch1.html", base + "figures/a.png", base + "libs/app.js"])
        self.assertNotIn(base + "true", inside)

if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
