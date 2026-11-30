#!/usr/bin/env python3
"""BD-010 cases for scripts/archive/ceser_capture.py against a fixture site served over real HTTP on 127.0.0.1.

The fixture server answers the routes the capture uses, shaped like the live site:
  /ceser/hurricane-response   the index: two event pages (one reached through a 301 then 302 chain) and a listing;
  /ceser/...-situation-reports  event pages linking SitRep PDFs (tests/fixtures/bd_010/, real one-page PDFs);
  /oe/downloads/hurricane-harvey-...  the archived Harvey route, a 301 to an article page that links an archived page;
  /oe-netl/hurricanes_emer/*.aspx  the 2005 OE pages, gone (404) unless a case revives one;
  /wayback/available and /web/<ts>id_/<url>  the mirror API and raw mirror copies of the 2005 pages and PDFs;
  /web-policies (terms).
Nothing is mocked; stamps are read from the PDFs by pdftotext. The cases never delete or overwrite a file: each writes
into a fresh tests/.work/bd_010/<run>/<case>/.
Run: python3 scripts/archive/test_bd_010.py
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
CAP = os.path.join(ROOT, "scripts", "archive", "ceser_capture.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_010")
WORK = os.path.join(ROOT, "tests", ".work", "bd_010", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402
import ceser_capture as cc  # noqa: E402


def fixture(name):
    with open(os.path.join(FIX, name), "rb") as fh:
        return fh.read()


def page(title, links):
    a = "".join(f'<li><a href="{h}">{t}</a></li>' for h, t in links)
    return (f'<html><head><title>{title} | Department of Energy</title></head><body><nav><a href="/ceser">CESER</a></nav>'
            f'<main><h1>{title}</h1><ul>{a}</ul></main><footer><a href="/files/footer.pdf">x</a></footer></body></html>').encode()


class Handler(http.server.BaseHTTPRequestHandler):
    cfg = {}
    base = ""

    def log_message(self, *a):
        pass

    def send(self, code, body=b"", ctype="text/html", location=None):
        self.send_response(code)
        if location:
            self.send_header("Location", location)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Last-Modified", "Thu, 10 Oct 2024 22:11:19 GMT")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        c = self.cfg
        raw = urllib.parse.unquote(self.path)
        u = urllib.parse.urlsplit(raw if raw.startswith("/") else "/" + raw)
        path, q = u.path, urllib.parse.parse_qs(u.query)
        if path == "/ceser/hurricane-response" and not c.get("dead"):
            return self.send(200, page("Hurricane Response", [
                ("/ceser/hurricane-alpha-situation-reports", "Hurricane Alpha Situation Reports"),
                ("/ceser/hurricane-alpha-situation-reports", "Learn More about Hurricane Alpha Situation Reports"),
                ("/ceser/hurricane-old-situation-reports", "Hurricane Old Situation Reports"),
                ("/ceser/articles/doe-prepares-hurricane-season", "DOE Prepares for Hurricane Season"),
                ("/ceser/listings/hurricane-hub-resources", "View More")]))
        if path == "/ceser/listings/hurricane-hub-resources":
            return self.send(200, page("Hurricane Hub Resources", [("/ceser/tropical-storm-beta-situation-reports", "Beta")]))
        if path == "/ceser/hurricane-alpha-situation-reports":
            links = [("/files/alpha_1.pdf", "Situation Report #1"), ("/files/alpha_2.pdf", "Situation Report #2")]
            if c.get("dead_pdf"):
                links.append(("/files/alpha_3.pdf", "Situation Report #3"))
            return self.send(200, page("Hurricane Alpha Situation Reports", links))
        if path == "/ceser/tropical-storm-beta-situation-reports":
            return self.send(200, page("Tropical Storm Beta Situation Reports", [("/files/moved/beta_1.pdf", "Situation Report #1")]))
        if path == "/ceser/hurricane-old-situation-reports":
            return self.send(301, location="/ceser/moved-old")
        if path == "/ceser/moved-old":
            return self.send(302, location="/ceser/articles/hurricane-old-situation-reports")
        if path == "/ceser/articles/hurricane-old-situation-reports":
            return self.send(200, page("Hurricane Old Situation Reports", [("/files/old_1.pdf", "Situation Report #1")]))
        if path == "/oe/downloads/hurricane-harvey-situation-reports-august-2017":
            return self.send(301, location="/ceser/articles/hurricanes-nate-and-harvey-situation-reports")
        if path == "/ceser/articles/hurricanes-nate-and-harvey-situation-reports":
            return self.send(200, page("Hurricanes Nate and Harvey Situation Reports", [
                ("/files/harvey_13.pdf", "Hurricane Harvey Event Summary #13"),
                ("/ceser/articles/harvey-situation-reports-archived-august-26-2017", "HERE")]))
        if path == "/ceser/articles/harvey-situation-reports-archived-august-26-2017":
            return self.send(200, page("Harvey Situation Reports (archived)", [("/files/harvey_2.pdf", "Event Summary #2")]))
        if path == "/files/moved/beta_1.pdf":
            return self.send(301, location="/files/beta_1.pdf")
        if path.startswith("/files/") and os.path.isfile(os.path.join(FIX, os.path.basename(path))):
            name = os.path.basename(path)
            if name == "alpha_2.pdf" and c.get("alpha_revised"):
                name = "old_1.pdf"
            return self.send(200, fixture(name), "application/pdf")
        if path == "/oe-netl/hurricanes_emer/katrina.aspx" and c.get("katrina_live"):
            return self.send(200, self.oe_page("Katrina", "katrina_092205_1500.pdf"))
        if path == "/oe-netl/docs/katrina/katrina_092205_1500.pdf" and c.get("katrina_live"):
            return self.send(200, fixture("katrina_092205_1500.pdf"), "application/pdf")
        if path == "/wayback/available":
            url = q.get("url", [""])[0]
            ok = url.endswith("katrina.aspx") or (url.endswith("rita.aspx") and not c.get("no_rita_mirror")) \
                or url.endswith("/ceser/hurricane-response")
            closest = {"available": True, "status": "200", "timestamp": "20060922212316",
                       "url": f"{self.base}/web/20060922212316/{url}"} if ok else None
            return self.send(200, json.dumps({"archived_snapshots": {"closest": closest} if closest else {}}).encode(),
                             "application/json")
        if path.startswith("/web/20060922212316id_/"):
            orig = path[len("/web/20060922212316id_/"):]
            if orig.endswith("katrina.aspx"):
                return self.send(200, self.oe_page("Katrina", "katrina_092205_1500.pdf"))
            if orig.endswith("rita.aspx"):
                return self.send(200, self.oe_page("Rita", "rita_092605_1100.pdf"))
            if orig.endswith(".pdf") and os.path.isfile(os.path.join(FIX, os.path.basename(orig))):
                return self.send(200, fixture(os.path.basename(orig)), "application/pdf")
        if path == "/web-policies" and not c.get("no_terms"):
            return self.send(200, b"<html>Web policies: public domain unless noted; copyright of contributed items</html>")
        return self.send(404, b"not found")

    def oe_page(self, event, pdf):
        low = event.lower()
        return (f"<html><body><h2>Hurricane {event} Situation Reports</h2>"
                f'<a href="{self.base}/oe-netl/docs/{low}/{pdf}">PDF 55 KB</a> <a href="/oe-netl/docs/{low}/{pdf}">same</a>'
                f"</body></html>").encode()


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
        b = self.base
        self.ranges = [
            {"range": "HC-02", "event": "Katrina", "year": 2005, "mirror_timestamp": "20051101",
             "routes": [b + "/oe-netl/hurricanes_emer/katrina.aspx"]},
            {"range": "HC-02", "event": "Rita", "year": 2005, "mirror_timestamp": "20051101",
             "routes": [b + "/oe-netl/hurricanes_emer/rita.aspx"]},
            {"range": "HC-10", "event": "Harvey", "year": 2017, "mirror_timestamp": "20171001",
             "routes": [b + "/oe/downloads/hurricane-harvey-situation-reports-august-2017"]}]

    def run(self, *args, env=None):
        e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD") and not k.startswith("FORL_JOB_")}
        e.update(env or {})
        p = subprocess.run([sys.executable, CAP, *args], capture_output=True, text=True, env=e)
        return p.returncode, p.stdout, p.stderr

    def capture(self, budget=BUDGET, env=None):
        b = self.base
        return self.run("capture", "--index", b + "/ceser/hurricane-response", "--terms-url", b + "/web-policies",
                        "--mirror-api", b + "/wayback/available", "--routes-json", json.dumps(self.ranges),
                        "--attempts", "1", "--timeout", "30", "--delay", "0", "--mirror-delay", "0", "--mirror-backoff", "0", "--intake", self.intake,
                        "--registry", self.registry, "--evidence", self.evidence, *budget, env=env)

    def check(self, registry=None, intake=None):
        self.n += 1
        code, out, err = self.run("check", "--intake", intake or self.intake, "--registry", registry or self.registry,
                                  "--evidence", self.evidence, "--output", os.path.join(self.dir, f"check_{self.n}.json"))
        return code, json.loads(out)

    def row(self):
        return fa.load_registry(self.registry)[0]

    def log(self):
        with open(os.path.join(self.evidence, "capture.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def sitreps(self):
        with open(os.path.join(self.evidence, "sitreps.jsonl"), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh]

    def coverage(self):
        with open(os.path.join(self.evidence, "coverage.json"), encoding="utf-8") as fh:
            return json.load(fh)

    def planted(self, name, rows):
        path = os.path.join(self.dir, f"planted_{name}.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(rows))
        return path

    def plant_sitreps(self, name, change):
        """A registry copy whose sitreps.jsonl has one record changed, with every digest recomputed."""
        r = self.row()
        recs = [change(dict(s)) for s in self.sitreps()]
        text = "".join(json.dumps(s, sort_keys=True) + "\n" for s in recs).encode()
        h = fa.store(self.intake, text)
        files = [dict(f, blake3=h, byte_len=len(text)) if f["path"] == "forl-meta/WK0-07/sitreps.jsonl" else f for f in r["files"]]
        return self.planted(name, [dict(r, sitreps="blake3:" + h, files=files, manifest=fa.manifest_digest(files),
                                        parts=[dict(p, manifest=fa.manifest_digest(files)) for p in r["parts"]])])


def problems(chk, text):
    return [p for p in chk["problems"] if text in p]


class TestBD010(unittest.TestCase):
    def test_happy_path_captured(self):
        c = Case("happy")
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["source_ids"], r["snapshot_id"], r["sitrep_count"]), ("Captured", ["FED-31"], "WK0-07", 8))
        s = {x["pdf_url"].rsplit("/", 1)[-1]: x for x in c.sitreps()}
        self.assertEqual(sorted(s), ["alpha_1.pdf", "alpha_2.pdf", "beta_1.pdf", "harvey_13.pdf", "harvey_2.pdf",
                                     "katrina_092205_1500.pdf", "old_1.pdf", "rita_092605_1100.pdf"])
        self.assertTrue(all(x["published"] for x in s.values()))
        self.assertEqual((s["alpha_1.pdf"]["issue_printed"], s["alpha_1.pdf"]["published"]),
                         ("Tuesday, July 9, 2024 | 11:00 AM CDT", "2024-07-09T11:00:00-05:00"))
        self.assertEqual((s["alpha_2.pdf"]["published"], s["alpha_2.pdf"]["published_kind"]), ("2024-07-10/2024-07-11", "date_interval"))
        self.assertEqual(s["alpha_1.pdf"]["event"], "Hurricane Alpha")
        self.assertNotEqual(s["alpha_1.pdf"]["published"], s["alpha_1.pdf"]["last_modified"])
        beta = s["beta_1.pdf"]  # a 301 on the PDF itself: recorded hop by hop; the final bytes hashed
        self.assertEqual([h["status"] for h in beta["redirects"]], [301])
        self.assertTrue(beta["served_url"].endswith("/files/beta_1.pdf"))
        self.assertEqual(beta["blake3"], fa.b3_bytes(fixture("beta_1.pdf")))
        old = next(e for e in c.log() if e["event"] == "fetched" and e["url"].endswith("/ceser/hurricane-old-situation-reports"))
        self.assertEqual([h["status"] for h in old["redirects"]], [301, 302])
        for n in ("katrina_092205_1500.pdf", "rita_092605_1100.pdf"):  # labelled mirror copies, never publisher bytes
            self.assertEqual(s[n]["source"], "mirror")
            self.assertIn("/web/20060922212316id_/", s[n]["served_url"])
            self.assertIn("/oe-netl/docs/", s[n]["pdf_url"])
        self.assertEqual(s["harvey_13.pdf"]["source"], "publisher")
        cov = c.coverage()
        self.assertEqual([(x["event"], x["status"], x["sources"]) for x in cov["ranges"]],
                         [("Katrina", "covered", ["mirror"]), ("Rita", "covered", ["mirror"]), ("Harvey", "covered", ["publisher"])])
        self.assertEqual(cov["hc02_flag"]["flagged"], True)
        self.assertFalse(cov["hc02_flag"]["linked_from_current_index"])
        katrina_tried = cov["ranges"][0]["routes_tried"]
        self.assertEqual([(t["kind"], t.get("resolved")) for t in katrina_tried], [("publisher", False), ("mirror", None)])
        gone = {e["url"].rsplit("/", 1)[-1]: e for e in c.log() if e["event"] == "SOURCE_GONE"}
        self.assertEqual(sorted(gone), ["katrina.aspx", "rita.aspx"])  # each dead archived route, with its mirror
        self.assertTrue(all(g["mirror"]["closest"]["available"] and g["substituted"] is False for g in gone.values()))
        self.assertTrue(any(f["path"] == "forl-meta/WK0-07/sitreps.jsonl" for f in r["files"]))
        self.assertFalse(any(f["path"].endswith("footer.pdf") for f in r["files"]))
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual((chk["check"], chk["arm_00a"]), ("CESER SitRep manifest and published-stamp evidence check", "pass"))
        self.assertEqual((chk["stamps"]["restamped"], chk["stamps"]["instant"], chk["stamps"]["date_interval"]), (8, 7, 1))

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

    def test_published_from_retrieval_time_fails(self):
        c = Case("provenance")
        self.assertEqual(c.capture()[0], 0)

        def lie(s):
            if s["pdf_url"].endswith("alpha_1.pdf"):
                s["published"] = s["retrieval_utc"]
            return s
        code, chk = c.check(c.plant_sitreps("published_is_retrieval", lie))
        self.assertTrue(problems(chk, "alpha_1.pdf: published"), chk)
        self.assertTrue(problems(chk, "retrieval time or a header date"), chk)
        self.assertNotEqual(code, 0)

    def test_date_only_with_fabricated_clock_fails(self):
        c = Case("fabricated_clock")
        self.assertEqual(c.capture()[0], 0)

        def clock(s):
            if s["pdf_url"].endswith("alpha_2.pdf"):
                s["published"], s["published_kind"] = "2024-07-10T00:00:00-05:00", "instant"
            return s
        code, chk = c.check(c.plant_sitreps("fabricated_clock", clock))
        self.assertTrue(problems(chk, "alpha_2.pdf: published '2024-07-10T00:00:00-05:00' (instant) is not the printed"), chk)

        def interval_as_clock(s):
            if s["pdf_url"].endswith("alpha_2.pdf"):
                s["published"] = "2024-07-10T00:00"
            return s
        code, chk = c.check(c.plant_sitreps("interval_with_clock", interval_as_clock))
        self.assertTrue(problems(chk, "must be a date interval"), chk)

    def test_index_linked_pdf_missing_is_partial(self):
        c = Case("dead_pdf", dead_pdf=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["missing"]), ("Partial", [c.base + "/files/alpha_3.pdf"]))
        gone = [e for e in c.log() if e["event"] == "SOURCE_GONE" and e["url"].endswith("/files/alpha_3.pdf")]
        self.assertEqual(len(gone), 1)  # the dead listed PDF logs SOURCE_GONE plus the mirror tried for it
        self.assertEqual((gone[0]["mirror"]["queried_url"], gone[0]["substituted"]), (c.base + "/files/alpha_3.pdf", False))
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))  # accounting holds

    def test_uncovered_2005_range_is_a_named_gap(self):
        c = Case("rita_gap", no_rita_mirror=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["missing"]), ("Partial", ["range:HC-02:Rita"]))
        rita = next(x for x in c.coverage()["ranges"] if x["event"] == "Rita")
        self.assertEqual(rita["status"], "gap")
        self.assertEqual([(t["route"].rsplit("/", 1)[-1], t["kind"]) for t in rita["routes_tried"]],
                         [("rita.aspx", "publisher"), ("rita.aspx", "mirror")])
        self.assertTrue(c.coverage()["hc02_flag"]["flagged"])
        code, chk = c.check()
        self.assertEqual((code, chk["problems"]), (5, ["status Partial: missing 1 object(s)"]))
        lied = dict(r, status="Captured", missing=[], parts=[dict(p, status="Captured", missing=[]) for p in r["parts"]])
        code, chk = c.check(c.planted("labelled_captured", [lied]))
        self.assertTrue(problems(chk, "uncovered required ranges"), chk)
        self.assertTrue(problems(chk, "is not named missing"), chk)

    def test_publisher_archived_route_preferred_over_mirror(self):
        c = Case("katrina_live", katrina_live=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        k = next(x for x in c.sitreps() if "katrina" in x["pdf_url"])
        self.assertEqual(k["source"], "publisher")
        self.assertEqual(next(x for x in c.coverage()["ranges"] if x["event"] == "Katrina")["routes_tried"][0]["resolved"], True)

    def test_dead_index_is_source_gone_with_mirror(self):
        c = Case("dead", dead=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        r = c.row()
        self.assertEqual((r["status"], r["files"]), ("SourceGone", []))
        self.assertTrue(json.loads(r["mirror"])["FED-31"]["closest"]["available"])
        self.assertEqual(len([e for e in c.log() if e["event"] == "SOURCE_GONE"]), 1)  # the index's, logged once
        code, chk = c.check()
        self.assertEqual((code, chk["arm_00a"]), (5, "pass"))

    def test_missing_terms_or_rights_fails(self):
        c = Case("no_terms", no_terms=True)
        code, out, err = c.capture()
        self.assertEqual(code, 5, out + err)
        self.assertTrue(problems(c.check()[1], "terms_snapshot missing"))
        d = Case("no_rights")
        self.assertEqual(d.capture()[0], 0)
        code, chk = d.check(d.planted("no_rights", [dict(d.row(), rights_link="")]))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "rights link missing"), chk)

    def test_metamorphic_order_and_copy(self):
        c = Case("metamorphic")
        self.assertEqual(c.capture()[0], 0)
        copy = os.path.join(c.dir, "intake_copy")
        shutil.copytree(c.intake, copy)
        self.assertEqual(c.check(intake=copy)[0], 0)
        r = c.row()
        rev = dict(r, files=list(reversed(r["files"])))
        self.assertEqual(fa.manifest_digest(rev["files"]), r["manifest"])
        self.assertEqual(c.check(c.planted("permuted", [rev]))[0], 0)

    def test_replay_identical_then_changed(self):
        c = Case("replay")
        self.assertEqual(c.capture()[0], 0)
        with open(c.registry, "rb") as fh:
            before = fh.read()
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        self.assertTrue(json.loads(out)["identical"])
        c.handler.cfg = dict(c.handler.cfg, alpha_revised=True)
        code, out, err = c.capture()
        self.assertEqual(code, 8, out + err)
        with open(c.registry, "rb") as fh:
            self.assertEqual(fh.read(), before)

    def test_stamp_layouts(self):
        real = {  # first lines of real SitReps (2024, 2017, 2005), as pdftotext prints them
            "TLP:CLEAR\nHurricane Milton\nSituation Report #3 | Saturday, October 12, 2024 | 4:00 PM EDT\nREPORT DISTRIBUTION: Public\n"
            "Hurricane Milton made landfall near Siesta Key, FL around 8:30 PM EDT, October 9, as a Category 3 storm.":
                ("Saturday, October 12, 2024 | 4:00 PM EDT", "2024-10-12T16:00:00-04:00", "instant"),
            "Tropical Depression Harvey\nEvent Report (Update #13)\nREPORT TIME & DATE: 10:00 AM EDT | Friday, September 1, 2017\n"
            "INCIDENT START DATE: Friday, August 25, 2017":
                ("10:00 AM EDT | Friday, September 1, 2017", "2017-09-01T10:00:00-04:00", "instant"),
            "U.S. DEPARTMENT OF ENERGY\nHurricane Katrina Situation Report #41\nSeptember 22, 2005 (3:00 PM EDT)\nHIGHLIGHTS":
                ("September 22, 2005 (3:00 PM EDT)", "2005-09-22T15:00:00-04:00", "instant"),
            "Hurricane X\nSituation Report #2\nMonday, July 8, 2024\nEXECUTIVE SUMMARY": ("Monday, July 8, 2024", "2024-07-08/2024-07-09", "date_interval"),
            "Situation Report #4 | Monday, July 8, 2024 | 9:00 AM ET": ("Monday, July 8, 2024 | 9:00 AM ET", "2024-07-08/2024-07-09", "date_interval"),
            "Hurricane Y\nNo date printed here": ("", "", "not_printed"),
        }
        for text, want in real.items():
            self.assertEqual(cc.stamp_of(text), want, text[:40])
        self.assertEqual(cc.raw_mirror("http://web.archive.org/web/20060922212316/http://x/a.aspx"),
                         "http://web.archive.org/web/20060922212316id_/http://x/a.aspx")
        self.assertEqual(cc.original_of("http://web.archive.org/web/20060922212316id_/http://x/a.pdf"), "http://x/a.pdf")


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=1)
