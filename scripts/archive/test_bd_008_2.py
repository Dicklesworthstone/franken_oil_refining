#!/usr/bin/env python3
"""BD-008.2 cases for scripts/archive/eia_atlas_capture.py against a fixture ArcGIS site served over real HTTP on
127.0.0.1, built from tests/fixtures/bd_008_2/{items,queries}.json.

The fixture site answers the routes the capturer uses, shaped like the live ones (2026-11-30):
  /official/Petroleum_Refineries_US_EIA/FeatureServer/22   the withdrawn layer: an HTML services page, and
                                     {"error":{"code":499,"message":"Token Required",...}} with HTTP 200 for f=json and
                                     queries (or a live layer, for the case where the route answers with data);
  /sharing/rest/search               ArcGIS Online search: paged results (num, start, nextStart) for each fixture query;
  /sharing/rest/content/items/<id>   item metadata;
  /svc/<name>/FeatureServer[/0[/query]]  mirror services: service, layer and query answers (count, ids, extent,
                                     distinct values, features by object id);
  /eia/copyrights_reuse.php          EIA's copyright and reuse page (or 404).
Nothing is mocked inside the capturer. The cases never delete or overwrite a file: each writes into a fresh
tests/.work/bd_008_2/<run>/<case>/, and planted variants are new files beside the honest ones.
Run: python3 scripts/archive/test_bd_008_2.py
"""
import collections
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

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CAP = os.path.join(ROOT, "scripts", "archive", "eia_atlas_capture.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_008_2")
WORK = os.path.join(ROOT, "tests", ".work", "bd_008_2", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(CAP))
import forl_archive as fa  # noqa: E402

with open(os.path.join(FIX, "items.json"), encoding="utf-8") as _fh:
    FIXTURE = json.load(_fh)
with open(os.path.join(FIX, "queries.json"), encoding="utf-8") as _fh:
    QUERIES = json.load(_fh)
ID = {it["fixture_name"]: it["id"] for it in FIXTURE["items"]}
SERVICES = FIXTURE["services"]
TYPE_FILTER = ' type:"Feature Service"'
OFFICIAL_PATH = "/official/Petroleum_Refineries_US_EIA/FeatureServer"
TOKEN = {"error": {"code": 499, "message": "Token Required", "messageCode": "GWM_0003", "details": ["Token Required"]}}
SERVICES_PAGE = (b'<html lang="en">\r\n<head>\r\n  <title>Home</title>\r\n  <link href=\'/ESRI.ArcGIS.SDS.REST.css\' '
                 b'rel=\'stylesheet\' type=\'text/css\'>\r\n</head>\r\n<body>Fixture ArcGIS REST services page</body></html>\r\n')
EIA_TERMS = (b"<!doctype html><html><head><title>Copyrights and Reuse - U.S. Energy Information Administration</title>"
             b"</head><body><h1>Copyrights and Reuse</h1><p>Fixture copy: U.S. government publications are in the public "
             b"domain and are not subject to copyright protection.</p></body></html>\n")
EXCLUDED_WHEN = {"no_terminal_mirror": {"honest_terminal"},
                 "all_fail": {"honest_ref_2021", "honest_ref_2020", "honest_terminal", "honest_crude", "honest_products"}}


def xs(geom):
    if "x" in geom:
        return [geom["x"]]
    return [p[0] for path in geom.get("paths", []) for p in path]


def ys(geom):
    if "y" in geom:
        return [geom["y"]]
    return [p[1] for path in geom.get("paths", []) for p in path]


def layer_json(svc, lid=0):
    s = SERVICES[svc]
    feats = s["features"]
    ext = {"spatialReference": {"wkid": 4326, "latestWkid": 4326}}
    if feats:
        x = [v for _, g in feats for v in xs(g)]
        y = [v for _, g in feats for v in ys(g)]
        ext.update(xmin=min(x), xmax=max(x), ymin=min(y), ymax=max(y))
    return {"currentVersion": 11.3, "id": lid, "name": s["layer"], "type": "Feature Layer", "geometryType": s["geometry"],
            "objectIdField": "OBJECTID", "maxRecordCount": 2000, "extent": ext,
            "advancedQueryCapabilities": {"supportsPagination": True},
            "fields": [{"name": n, "type": t, "alias": n} for n, t in s["fields"]]}


def query(svc, q):
    s = SERVICES[svc]
    feats = s["features"]
    if q.get("returnCountOnly") == "true":
        return {"count": len(feats)}
    if q.get("returnIdsOnly") == "true":
        return {"objectIdFieldName": "OBJECTID", "objectIds": [a["OBJECTID"] for a, _ in feats]}
    if q.get("returnExtentOnly") == "true":
        return {"extent": layer_json(svc)["extent"]}
    if q.get("returnDistinctValues") == "true":
        names = q.get("outFields", "").split(",")
        seen = []
        for a, _ in feats:
            row = {n: a.get(n) for n in names}
            if row not in seen:
                seen.append(row)
        return {"features": [{"attributes": r} for r in seen]}
    want = [int(x) for x in q["objectIds"].split(",")] if q.get("objectIds") else None
    out = [{"attributes": a, "geometry": g} for a, g in feats if want is None or a["OBJECTID"] in want]
    return {"objectIdFieldName": "OBJECTID", "geometryType": s["geometry"], "spatialReference": {"wkid": 4326},
            "fields": layer_json(svc)["fields"], "features": out}


class Site:
    def __init__(self, **opts):
        self.opts, self.calls = opts, collections.Counter()

    def items(self, qid, base, rerun):
        drop = set()
        for k, names in EXCLUDED_WHEN.items():
            if self.opts.get(k):
                drop |= names
        out = [it for it in FIXTURE["items"] if qid in it["queries"] and it["fixture_name"] not in drop]
        if rerun and self.opts.get("rerun_changes"):
            out += [it for it in FIXTURE["items"] if f"{qid}-rerun" in it["queries"]]
        return [{k: (v.replace("{base}", base) if isinstance(v, str) else v) for k, v in it.items()
                 if k not in ("queries", "fixture_name")} for it in out]

    def search(self, q, base):
        text = q.get("q", "")
        qid = next((x["id"] for x in QUERIES if x["q"] + TYPE_FILTER == text), None)
        start, num = int(q.get("start", 1)), int(q.get("num", 10))
        if start == 1:
            self.calls[qid] += 1
        res = self.items(qid, base, self.calls[qid] > 1) if qid else []
        page = res[start - 1:start - 1 + num]
        return {"query": text, "total": len(res), "start": start, "num": num,
                "nextStart": start + num if start - 1 + num < len(res) else -1, "results": page}


def handler(site):
    class H(http.server.BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def send(self, code, body, ctype):
            self.send_response(code)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def js(self, obj, code=200):
            self.send(code, json.dumps(obj).encode(), "application/json; charset=utf-8")

        def do_GET(self):
            u = urllib.parse.urlsplit(self.path)
            q = dict(urllib.parse.parse_qsl(u.query))
            p = u.path.rstrip("/")
            base = f"http://127.0.0.1:{self.server.server_port}"
            if p == "/sharing/rest/search":
                return self.js(site.search(q, base))
            m = re.match(r"^/sharing/rest/content/items/([0-9a-f]{32})$", p)
            if m:
                it = next((x for x in site.items_all(base) if x["id"] == m.group(1)), None)
                return self.js(it or {"error": {"code": 400, "messageCode": "CONT_0001",
                                                 "message": "Item does not exist or is inaccessible."}})
            if p == "/eia/copyrights_reuse.php":
                return self.send(404, b"not found", "text/html") if site.opts.get("no_terms") else \
                    self.send(200, EIA_TERMS, "text/html; charset=UTF-8")
            if p.startswith(OFFICIAL_PATH):
                rest = p[len(OFFICIAL_PATH):]
                if rest == "/22" and "f" not in q:
                    return self.send(200, SERVICES_PAGE, "text/html; charset=utf-8")
                if not site.opts.get("official_live"):
                    return self.js(TOKEN)
                if rest == "":
                    return self.js({"currentVersion": 11.3, "layers": [{"id": 22, "name": SERVICES["official"]["layer"]}]})
                if rest == "/22":
                    return self.js(layer_json("official", 22))
                if rest == "/22/query":
                    return self.js(query("official", q))
                return self.send(404, b"", "text/plain")
            m = re.match(r"^/svc/([^/]+)/FeatureServer(?:/(\d+))?(/query)?$", p)
            if m and m.group(1) in SERVICES:
                svc = m.group(1)
                if m.group(2) is None:
                    return self.js({"currentVersion": 11.3, "capabilities": "Query",
                                    "layers": [{"id": 0, "name": SERVICES[svc]["layer"]}]})
                if m.group(3):
                    return self.js(query(svc, q))
                return self.js(layer_json(svc))
            return self.send(404, b"not found", "text/plain")
    return H


def _items_all(self, base):
    return [{k: (v.replace("{base}", base) if isinstance(v, str) else v) for k, v in it.items()
             if k not in ("queries", "fixture_name")} for it in FIXTURE["items"]]


Site.items_all = _items_all


class Case:
    def __init__(self, name, **opts):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)
        self.store = os.path.join(self.dir, "quarantine")
        self.evidence = os.path.join(self.dir, "evidence")
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler(Site(**opts)))
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.base = f"http://127.0.0.1:{self.srv.server_port}"
        self.n = 0

    def run(self, *args):
        # The night's runner declares a budget for its jobs in the environment, and one of these cases has none.
        env = {k: v for k, v in os.environ.items() if not k.startswith("FORL_JOB_")}
        p = subprocess.run([sys.executable, "-W", "error::ResourceWarning", CAP, *args], capture_output=True, text=True,
                           cwd=ROOT, timeout=300, env=env)
        return p.returncode, p.stdout, p.stderr

    def capture(self, *extra, budget=True, store=None):
        return self.run("capture", "--quarantine-intake", store or self.store, "--evidence", self.evidence,
                        "--official", self.base + OFFICIAL_PATH + "/22",
                        "--search-api", self.base + "/sharing/rest/search",
                        "--content-api", self.base + "/sharing/rest/content/items",
                        "--eia-terms", self.base + "/eia/copyrights_reuse.php",
                        "--queries-file", os.path.join(FIX, "queries.json"), "--page-size", "2", "--delay", "0",
                        "--attempts", "1", "--timeout", "20", *(BUDGET if budget else []), *extra)

    def check(self, handoff=None, evidence=None):
        self.n += 1
        out = os.path.join(self.dir, f"check_{self.n}.json")
        code, so, se = self.run("check", "--quarantine-intake", self.store, "--evidence", evidence or self.evidence,
                                *(["--handoff", handoff] if handoff else []), "--output", out)
        with open(out, encoding="utf-8") as fh:
            return code, json.load(fh)

    def handoff(self):
        with open(os.path.join(self.evidence, "handoff.json"), encoding="utf-8") as fh:
            return json.load(fh)

    def jsonl(self, name, evidence=None):
        with open(os.path.join(evidence or self.evidence, name), encoding="utf-8") as fh:
            return [json.loads(x) for x in fh if x.strip()]

    def rows(self):
        return {r["item_id"]: r for r in self.jsonl("eligibility.jsonl")}

    def plant_handoff(self, name, change):
        h = self.handoff()
        h = change(h) or h
        path = os.path.join(self.dir, f"planted_{name}.json")
        with open(path, "x", encoding="utf-8") as fh:
            json.dump(h, fh, indent=1, sort_keys=True)
        return path

    def plant_evidence(self, name, change_rows=None, change_capture=None):
        """A new evidence directory: copies of the honest logs, with one log's lines changed."""
        d = os.path.join(self.dir, f"planted_{name}_evidence")
        os.makedirs(d)
        for n, change in (("eligibility.jsonl", change_rows), ("capture.jsonl", change_capture),
                          ("search.jsonl", None), ("handoff.json", None)):
            src = os.path.join(self.evidence, n)
            if change is None:
                shutil.copy2(src, os.path.join(d, n))
            else:
                recs = change(self.jsonl(n))
                with open(os.path.join(d, n), "x", encoding="utf-8") as fh:
                    fh.write("".join(json.dumps(r, sort_keys=True) + "\n" for r in recs))
        return d

    def close(self):
        self.srv.shutdown()
        self.srv.server_close()


def problems(chk, text):
    return [p for p in chk["problems"] if text in p]


class TestBD0082(unittest.TestCase):
    def case(self, name, **opts):
        c = Case(name, **opts)
        self.addCleanup(c.close)
        return c

    def test_happy_path_every_kind_held(self):
        c = self.case("happy")
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        h = c.handoff()
        self.assertEqual((h["child_status"], h["snapshot_id"], h["source_ids"], h["parent"]),
                         ("Captured", "WK0-05", ["SRC:EIA-25"], "BD-008"))
        self.assertEqual({k: v["status"] for k, v in h["kinds"].items()},
                         {"refinery": "held", "petroleum_product_terminal": "held", "crude_oil_pipeline": "held",
                          "petroleum_product_pipeline": "held"})
        self.assertEqual({k: v["status"] for k, v in h["families"].items()},
                         {"refinery": "held", "pol_terminal": "held", "pipeline": "held"})
        # the probe records what the withdrawn route answers: a services page, then 499 Token Required as JSON
        self.assertEqual([(p["http_status"], (p["arcgis_error"] or {}).get("code")) for p in h["probe"]],
                         [(200, None), (200, 499), (200, 499)])
        self.assertTrue(h["probe"][0]["path"].endswith(".html") and h["probe"][1]["path"].endswith(".json"))
        self.assertFalse(h["official_live"])
        rows = c.rows()
        self.assertEqual(len(rows), 15)  # the logged candidates, de-duplicated; the re-run-only item is not one
        reason = {n: (rows[ID[n]]["reason"] or "") for n in ID if ID[n] in rows}
        self.assertTrue(reason["no_terms"].startswith("criterion 2 (terms): licenseInfo empty"), reason["no_terms"])
        self.assertTrue(reason["no_lineage"].startswith("criterion 3 (lineage): EIA named in neither"), reason["no_lineage"])
        self.assertIn("no as-of date stated", reason["no_lineage"])
        self.assertTrue(reason["hifld_terminal"].startswith("criterion 3 (lineage)"), reason["hifld_terminal"])
        self.assertTrue(reason["non_petroleum"].startswith("criterion 1 (family)"), reason["non_petroleum"])
        self.assertTrue(reason["modified_after_cutoff"].startswith("cutoff:"), reason["modified_after_cutoff"])
        self.assertIn("criterion 4 (consistent): fields missing: AD_Mbpd", reason["renamed_fields"])
        self.assertIn("unit fields not numeric: AD_Mbpd", reason["units_as_text"])
        self.assertIn("degrees is not national", reason["state_clip"])
        self.assertIn("service answers error 499 Token Required", reason["points_to_official"])
        self.assertTrue(rows[ID["points_to_official"]]["points_to_official"])
        self.assertIn("as-of dates disagree: 2019-01, 2021-01", reason["edition_conflict"])
        eligible = sorted(n for n in ID if ID[n] in rows and rows[ID[n]]["decision"] == "eligible")
        self.assertEqual(eligible, ["honest_crude", "honest_products", "honest_ref_2020", "honest_ref_2021", "honest_terminal"])
        for r in rows.values():  # every criterion's result is on the row
            self.assertEqual(set(r["criteria"]), {"cutoff", "family", "terms", "lineage", "consistent"})
        ref = {f["item_id"]: f for f in h["kinds"]["refinery"]["mirrors"]}
        self.assertEqual(sorted(f["as_of"] for f in ref.values()), ["2020-01-01", "2021-01-01"])  # both editions kept
        f21 = ref[ID["honest_ref_2021"]]
        for k in ("owner", "item_id", "layer_ids", "as_of", "schema", "attribution", "terms", "lineage"):
            self.assertTrue(f21[k], k)
        self.assertEqual((f21["feature_count"], f21["reconciled"], f21["attribution"], f21["layer_ids"]),
                         (3, True, "U.S. Energy Information Administration", [0]))
        self.assertEqual(f21["lineage"]["period_values"], ["As of Jan. 1 2021"])
        # an owner is an ArcGIS username, often an e-mail address: evidence keeps its digest and where the name is
        self.assertEqual(f21["owner"], {"digest": "blake3:" + fa.b3_bytes(b"fixture_univ_a"),
                                        "source": f"mirrors/{ID['honest_ref_2021']}/item.json", "field": "owner"})
        for n in ("handoff.json", "eligibility.jsonl", "capture.jsonl", "search.jsonl"):
            with open(os.path.join(c.evidence, n), encoding="utf-8") as fh:
                text = fh.read()
            self.assertNotIn("student@example.edu", text, n)
            self.assertNotIn("fixture_univ_a", text, n)
        self.assertEqual(h["kinds"]["petroleum_product_terminal"]["mirrors"][0]["as_of"], "2020-01")
        # order: plan digest, then every query, then the search-log digest, then every selection, then each freeze
        cap, srch = c.jsonl("capture.jsonl"), c.jsonl("search.jsonl")
        plan = next(e for e in cap if e["event"] == "search_plan")
        slog = next(e for e in cap if e["event"] == "search_log")
        self.assertTrue(all(plan["seq"] < s["seq"] < slog["seq"] for s in srch))
        self.assertTrue(all(r["seq"] > slog["seq"] for r in rows.values()))
        self.assertEqual(len(next(s for s in srch if s["query_id"] == "F1")["pages"]), 5)  # paged, 2 per page
        self.assertTrue(all(e["equal"] for e in cap if e["event"] == "search_rerun"))
        st = os.stat(c.store)
        self.assertEqual(st.st_mode & 0o777, 0o700)
        code, chk = c.check()
        self.assertEqual(code, 0, chk)
        self.assertEqual((chk["check"], chk["candidates"], chk["eligible"], chk["frozen"]),
                         ("mirror eligibility evidence check", 15, 5, 5))
        self.assertEqual(chk["objects_type_verified"], h["file_count"])

    def test_budget_undeclared_refused(self):
        c = self.case("budget")
        code, out, err = c.capture(budget=False)
        self.assertEqual(code, 2, out + err)
        self.assertIn('"code": 919', out)
        self.assertFalse(os.path.exists(os.path.join(c.evidence, "handoff.json")))

    def test_scratch_store_refused(self):
        c = self.case("scratch")
        code, out, err = c.capture(store="/tmp/forl-bd0082-never-used")
        self.assertEqual(code, 2, out + err)
        self.assertIn("scratch_intake_refused", out)

    def test_quarantine_store_not_private_refused(self):
        c = self.case("not_private")
        os.makedirs(c.store, mode=0o755)
        os.chmod(c.store, 0o755)
        with open(os.path.join(c.store, "someone-elses-file"), "x") as fh:
            fh.write("x")
        code, out, err = c.capture()
        self.assertEqual(code, 2, out + err)
        self.assertIn("quarantine_not_private", out)

    def test_handoff_never_rewritten(self):
        c = self.case("rewrite")
        self.assertEqual(c.capture()[0], 0)
        code, out, err = c.capture()
        self.assertEqual(code, 2, out + err)
        self.assertIn("handoff_exists", out)

    def test_fabricated_probe_fails(self):
        c = self.case("probe")
        self.assertEqual(c.capture()[0], 0)

        def fabricate(h):
            h["probe"][1] = {"url": h["probe"][1]["url"], "http_status": 200, "arcgis_error": None}
        code, chk = c.check(c.plant_handoff("fabricated_200", fabricate))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "claims HTTP 200 without archived bytes"), chk)

        def claim_live(h):
            h["official_live"] = True
        code, chk = c.check(c.plant_handoff("claims_live", claim_live))
        self.assertTrue(problems(chk, "official_live does not match the archived probe body"), chk)

    def test_selection_before_search_log_fails(self):
        c = self.case("order")
        self.assertEqual(c.capture()[0], 0)

        def early(rows):
            rows[0] = dict(rows[0], utc="2000-01-01T00:00:00Z", seq=1)
            return rows
        code, chk = c.check(evidence=c.plant_evidence("early_selection", change_rows=early))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "selection before the search log was digested"), chk)

    def test_eligibility_row_must_follow_from_inputs(self):
        c = self.case("tamper")
        self.assertEqual(c.capture()[0], 0)

        def promote(rows):
            return [dict(r, decision="eligible", reason=None) if r["item_id"] == ID["no_terms"] else r for r in rows]
        code, chk = c.check(evidence=c.plant_evidence("promoted", change_rows=promote))
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, f"{ID['no_terms']}: eligibility row does not follow from the archived inputs"), chk)
        self.assertTrue(problems(chk, f"eligible candidate has no freeze record: {ID['no_terms']}"), chk)

    def test_freeze_record_incomplete_fails(self):
        c = self.case("freeze")
        self.assertEqual(c.capture()[0], 0)
        def other_owner(h):
            for f in h["kinds"]["refinery"]["mirrors"]:
                if f["item_id"] == ID["honest_ref_2021"]:
                    f["owner"] = {"digest": "blake3:" + fa.b3_bytes(b"someone else"), "source": "x", "field": "owner"}
        code, chk = c.check(c.plant_handoff("other_owner", other_owner))
        self.assertTrue(problems(chk, f"{ID['honest_ref_2021']}: owner digest does not match the archived item"), chk)
        for field in ("attribution", "lineage", "as_of", "schema", "terms", "owner", "layer_ids"):
            def strip(h, field=field):
                for f in h["kinds"]["refinery"]["mirrors"]:
                    if f["item_id"] == ID["honest_ref_2021"]:
                        f[field] = "" if isinstance(f[field], str) else type(f[field])()
            code, chk = c.check(c.plant_handoff(f"no_{field}", strip))
            self.assertEqual(code, 5, field)
            self.assertTrue(problems(chk, f"freeze record {ID['honest_ref_2021']} missing: {field}"), (field, chk))

    def test_no_eligible_mirror_is_source_gone_naming_attempts(self):
        c = self.case("all_fail", all_fail=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)  # SOURCE_GONE is a recorded outcome, not a script failure
        h = c.handoff()
        self.assertEqual(h["child_status"], "SourceGone")
        self.assertTrue(all(v["status"] == "SOURCE_GONE" and v["receipt"] for v in h["kinds"].values()))
        ref = h["kinds"]["refinery"]["receipt"]
        self.assertEqual(sorted(ref["attempted_mirrors"]), sorted(ID[n] for n in (
            "no_terms", "no_lineage", "renamed_fields", "units_as_text", "state_clip", "points_to_official",
            "modified_after_cutoff", "edition_conflict")))
        self.assertEqual(ref["official_route"]["observed"][1]["arcgis_error"]["code"], 499)
        self.assertEqual(h["kinds"]["petroleum_product_terminal"]["receipt"]["attempted_mirrors"], [ID["hifld_terminal"]])
        self.assertEqual(h["kinds"]["crude_oil_pipeline"]["receipt"]["queries"], ["F3"])
        gone = [e for e in c.jsonl("capture.jsonl") if e["event"] == "SOURCE_GONE"]
        self.assertEqual(sorted(e["kind"] for e in gone), sorted(h["kinds"]))
        code, chk = c.check()
        self.assertEqual(code, 0, chk)

        def empty_held(h):
            h["kinds"]["refinery"].update(status="held", receipt=None)
            h["families"]["refinery"]["status"] = "held"
        code, chk = c.check(c.plant_handoff("empty_held", empty_held))
        self.assertTrue(problems(chk, "refinery: held with no reconciled mirror (never an empty Captured)"), chk)

    def test_mixed_coverage_terminal_receipt(self):  # X2 #9
        c = self.case("mixed", no_terminal_mirror=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        h = c.handoff()
        self.assertEqual(h["child_status"], "Partial")
        self.assertEqual({k: v["status"] for k, v in h["kinds"].items()},
                         {"refinery": "held", "petroleum_product_terminal": "SOURCE_GONE", "crude_oil_pipeline": "held",
                          "petroleum_product_pipeline": "held"})
        rc = h["kinds"]["petroleum_product_terminal"]["receipt"]
        self.assertEqual(rc["attempted_mirrors"], [ID["hifld_terminal"]])
        self.assertTrue(rc["reasons"][ID["hifld_terminal"]].startswith("criterion 3 (lineage)"))
        code, chk = c.check()
        self.assertEqual(code, 0, chk)

        def omit(h):
            del h["kinds"]["petroleum_product_terminal"]
        code, chk = c.check(c.plant_handoff("omits_terminal", omit))
        self.assertTrue(problems(chk, "layer kind missing from the handoff: petroleum_product_terminal"), chk)

        def unnamed(h):
            h["kinds"]["petroleum_product_terminal"]["receipt"]["attempted_mirrors"] = []
        code, chk = c.check(c.plant_handoff("names_no_mirror", unnamed))
        self.assertTrue(problems(chk, "petroleum_product_terminal: receipt does not name the attempted mirrors"), chk)

    def test_metamorphic_order_and_rerun(self):
        c = self.case("rerun", rerun_changes=True)
        self.assertEqual(c.capture()[0], 0)
        rr = {e["query_id"]: e for e in c.jsonl("capture.jsonl") if e["event"] == "search_rerun"}
        self.assertEqual((rr["F1"]["equal"], rr["F1"]["added"], rr["F1"]["removed"]), (False, [ID["rerun_only"]], []))
        self.assertTrue(rr["F2"]["equal"])
        self.assertNotIn(ID["rerun_only"], c.rows())  # the logged list governs; later results are a new run
        code, chk = c.check()
        self.assertEqual(code, 0, chk)

        def reverse(h):
            h["files"] = list(reversed(h["files"]))
        code, chk = c.check(c.plant_handoff("reversed_files", reverse))
        self.assertEqual((code, chk["manifest"]), (0, c.handoff()["manifest"]))

        def drop_rerun(rows):
            return [e for e in rows if not (e["event"] == "search_rerun" and e["query_id"] == "F2")]
        code, chk = c.check(evidence=c.plant_evidence("no_rerun", change_capture=drop_rerun))
        self.assertTrue(problems(chk, "query F2 was not re-run"), chk)

    def test_digest_mismatch_exits_8(self):
        c = self.case("digest")
        self.assertEqual(c.capture()[0], 0)

        def flip(h):
            f = next(x for x in h["files"] if x["path"].endswith("features-0000.json"))
            f["blake3"] = ("0" if f["blake3"][0] != "0" else "1") + f["blake3"][1:]
            h["manifest"] = fa.manifest_digest(h["files"])
        code, chk = c.check(c.plant_handoff("flipped", flip))
        self.assertEqual(code, 8, chk)

    def test_page_under_a_json_name_fails(self):
        c = self.case("served_type")
        self.assertEqual(c.capture()[0], 0)
        shell = b"<!doctype html><html><body>an app shell, not data</body></html>"
        hx = fa.store(c.store, shell)

        def swap(h):
            f = next(x for x in h["files"] if x["path"] == f"mirrors/{ID['honest_crude']}/features-0000.json")
            f.update(blake3=hx, byte_len=len(shell))
            h["manifest"] = fa.manifest_digest(h["files"])
            h["byte_total"] = sum(x["byte_len"] for x in h["files"])
        code, chk = c.check(c.plant_handoff("html_as_json", swap))
        self.assertEqual(code, 5, chk)
        self.assertTrue(problems(chk, f"served_type_mismatch: mirrors/{ID['honest_crude']}/features-0000.json"), chk)
        self.assertTrue(problems(chk, f"{ID['honest_crude']}: feature reconciliation does not match"), chk)

    def test_official_route_answering_is_captured(self):
        c = self.case("official_live", official_live=True)
        code, out, err = c.capture()
        self.assertEqual(code, 0, out + err)
        h = c.handoff()
        self.assertTrue(h["official_live"])
        off = [f for f in h["kinds"]["refinery"]["mirrors"] if f["official"]]
        self.assertEqual((len(off), off[0]["feature_count"], off[0]["reconciled"]), (1, 3, True))
        self.assertIsNone(h["probe"][1]["arcgis_error"])
        code, chk = c.check()
        self.assertEqual(code, 0, chk)

    def test_missing_terms_page_fails(self):
        c = self.case("no_terms", no_terms=True)
        self.assertEqual(c.capture()[0], 0)
        code, chk = c.check()
        self.assertEqual(code, 5)
        self.assertTrue(problems(chk, "terms_snapshot missing"), chk)

        def unlink(h):
            h["rights"] = {k: v for k, v in h["rights"].items() if k != "d10_v2_rights"}
        code, chk = c.check(c.plant_handoff("no_rights", unlink))
        self.assertTrue(problems(chk, "rights link missing"), chk)

    def test_parsers(self):
        import eia_atlas_capture as e
        self.assertEqual(e.as_of_dates("as of January 1, 2021; As of Jan. 1 2020; as of January 2020"),
                         ["2021-01-01", "2020-01-01", "2020-01"])
        kinds = {t: e.kind_of({"title": t, "name": ""}) for t in (
            "PetroleumProduct_Terminals_US_EIA", "POL Terminals (HIFLD)", "POLA Terminals", "CrudeOil_Pipelines_US_EIA",
            "Pipelines - Crude Oil", "Petroleum Products Pipelines", "Hydrocarbon Gas Liquids Pipelines",
            "Crude Oil Rail Terminals", "State Crude Oil Reserves", "Petroleum_Refineries_US_EIA")}
        self.assertEqual(kinds, {"PetroleumProduct_Terminals_US_EIA": "petroleum_product_terminal",
                                 "POL Terminals (HIFLD)": "petroleum_product_terminal", "POLA Terminals": None,
                                 "CrudeOil_Pipelines_US_EIA": "crude_oil_pipeline",
                                 "Pipelines - Crude Oil": "crude_oil_pipeline",
                                 "Petroleum Products Pipelines": "petroleum_product_pipeline",
                                 "Hydrocarbon Gas Liquids Pipelines": None, "Crude Oil Rail Terminals": None,
                                 "State Crude Oil Reserves": None, "Petroleum_Refineries_US_EIA": "refinery"})
        merc = {"layer": {"extent": {"xmin": -13627361.0, "xmax": -8348000.0, "spatialReference": {"latestWkid": 3857}}}}
        lo, hi = e.lonlat_extent(merc)
        self.assertAlmostEqual(lo, -122.42, places=1)
        self.assertAlmostEqual(hi, -74.99, places=1)


if __name__ == "__main__":
    unittest.main(verbosity=1)
