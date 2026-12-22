#!/usr/bin/env python3
"""BD-013 cases for scripts/archive/forl_archive.py `record` (the G-DATA-SNAP-00 arm 00a record).

Every case runs the real tool in a subprocess against a ten-row registry and a content-addressed intake it builds
itself, with real bytes; nothing is mocked. Run:   python3 scripts/archive/test_bd_013.py
Work files go to a fresh tests/.work/bd_013/<run>/ per run (gitignored). The cases never delete or overwrite a file.

The designated stores are absolute paths that are not mounted here. Arm 00a records the copies a row names; reading
them is BD-038's, so an unmounted store passes BD-002's label checks and nothing here needs a second filesystem.
With FORL_BD013_CONTROLS=FILE the run also writes the planted and honest results as JSON for `record --controls`
(scripts/e2e/bd_013_snap00.sh does this).
"""
import json
import os
import subprocess
import sys
import time
import tomllib
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
WORK = os.path.join(ROOT, "tests", ".work", "bd_013", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
UTC = "2026-12-02T12:00:00Z"
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402

SOURCES = {1: ["EPA-21", "EPA-22"], 2: ["EPA-11"], 3: ["EPA-15"], 4: ["EPA-17"], 5: ["GEO-02", "EIA-25"],
           6: ["FED-14"], 7: ["FED-31"], 8: ["ST-01"], 9: ["CA-03", "CA-26", "ASY-12", "ASY-15"], 10: ["FED-25"]}
RESULTS = {"planted": [], "honest": None}
GATES = os.path.join(ROOT, "registries", "gates.toml")


def env(**extra):
    e = {k: v for k, v in os.environ.items()
         if k not in ("BIG_SCRATCH", "BUILD_SSD", "FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")}
    e.update(extra)
    return e


class Case:
    """One fresh directory: an intake, a designation of two unmounted stores, and ten honest rows to edit."""
    n = 0

    def __init__(self, name):
        Case.n += 1
        self.name = name
        self.dir = os.path.join(WORK, f"{Case.n:02d}-{name}")
        os.makedirs(self.dir)
        self.intake = os.path.join(self.dir, "intake")
        os.makedirs(self.intake)
        self.registry = os.path.join(self.dir, "registries", "archive_snapshots.toml")
        off = f"/nonexistent-forl-bd013-{os.getpid()}-{Case.n}"
        self.designation = {
            "open_data_03": {"status": "default", "decide_by": "2026-12-15", "adr": ""},
            "intake": "file://" + os.path.realpath(self.intake),
            "stores": [
                {"store_id": "store-a", "locator": f"file://{off}/a", "device_id": "disk-a", "media": "hdd",
                 "offsite": False, "owner_role": "operator"},
                {"store_id": "store-b", "locator": f"file://{off}/b", "device_id": "cloud-b", "media": "object",
                 "offsite": True, "owner_role": "operator"},
            ]}
        self.rows = [self.row(n) for n in range(1, 11)]

    def put(self, data):
        return fa.store(self.intake, data)

    def file(self, sid, part, i, data=None, salt=""):
        data = data if data is not None else (f"FORL BD-013 fixture {sid} {part} file {i}{salt}\n" * (i + 3)).encode()
        path = f"example.invalid/{sid.lower()}/{part.lower().replace(':', '-')}/f{i}.bin"
        return {"path": path, "byte_len": len(data), "blake3": self.put(data), "part": part}

    def row(self, n, retrieved="2026-11-30T03:00:00Z", salt=""):
        sid = f"WK0-{n:02d}"
        parts = SOURCES[n]
        files = [self.file(sid, p, i, salt=salt) for p in parts for i in range(2)]
        terms = "blake3:" + self.put(f"{sid} terms page{salt}\n".encode())
        r = {"snapshot_id": sid, "source_ids": parts, "url": f"https://example.invalid/{sid.lower()}/",
             "retrieved_utc": retrieved, "status": "Captured", "missing": [], "index_kind": "explicit",
             "terms_url": f"https://example.invalid/{sid.lower()}/terms", "terms_snapshot": terms,
             "rights_link": "Appendix I " + ", ".join(f"SRC:{p}" for p in parts),
             "intake": "file://" + os.path.realpath(self.intake), "stores": ["store-a", "store-b"],
             "files": files, "parts": [{"part": p, "terms_snapshot": terms, "status": "Captured", "missing": []}
                                       for p in parts]}
        return self.seal(r, [f["path"] for f in files])

    def seal(self, r, listed):
        """Index, counts and manifests from the row's files: the capture tool's bookkeeping."""
        r["index_snapshot"] = "blake3:" + self.put(json.dumps(
            {"objects": [{"url": "https://" + p} for p in listed]}, sort_keys=True).encode())
        r["index_count"] = len(listed)
        r["file_count"] = len(r["files"])
        r["byte_total"] = sum(f["byte_len"] for f in r["files"])
        r["manifest"] = fa.manifest_digest(r["files"])
        for p in r["parts"]:
            pf = [f for f in r["files"] if f["part"] == p["part"]]
            p["manifest"] = r["manifest"] if len(pf) == len(r["files"]) else fa.manifest_digest(pf)
        return r

    def own_intake(self, sid, name="quarantine", parent=None):
        """Rebuild `sid` with its bytes (salted, so the main intake lacks them) in an intake of its own."""
        q = os.path.join(parent or self.dir, name)
        os.makedirs(q)
        main, self.intake = self.intake, q
        n = int(sid[-2:])
        self.rows[n - 1] = self.row(n, salt=" quarantined")
        self.intake = main
        return self.rows[n - 1]

    def crawl(self, sid):
        """Rebuild `sid` as a crawl: its archived index is a frozen denominator of investigations."""
        r = self.get(sid)
        r["index_kind"] = "crawl"
        r["index_snapshot"] = "blake3:" + self.put(json.dumps(
            {"investigations": [{"url": "https://" + f["path"]} for f in r["files"]]}, sort_keys=True).encode())
        r["investigations"] = len(r["files"])
        return r

    def get(self, sid):
        return next(r for r in self.rows if r["snapshot_id"] == sid)

    def gone(self, sid, part, mirror=None):
        """Make `part` of `sid` SourceGone: its objects named missing (mirror None) or held as mirror copies."""
        r = self.get(sid)
        listed = [f["path"] for f in r["files"]]
        p = next(x for x in r["parts"] if x["part"] == part)
        lost = [f for f in r["files"] if f["part"] == part]
        p["status"] = "SourceGone"
        p["missing"] = ["https://" + f["path"] for f in lost]
        if mirror:
            p["mirror"] = mirror
        else:
            r["files"] = [f for f in r["files"] if f["part"] != part]
        if len(r["parts"]) == 1:
            r["status"], r["last_seen"] = "SourceGone", "2026-11-01"
            r["missing"] = [] if mirror else p["missing"]
            if mirror:
                r["mirror"] = mirror
            r.pop("index_snapshot", None)
            self.seal(r, listed)
            r.pop("index_snapshot", None)
            r.pop("index_count", None)
        else:
            r["status"] = "Partial"
            r["missing"] = [] if mirror else p["missing"]
            self.seal(r, listed)
        return r

    def write(self, rows=None):
        os.makedirs(os.path.dirname(self.registry), exist_ok=True)
        out = [fa.REGISTRY_HEADER] + fa.dump_designation(self.designation)
        for r in (self.rows if rows is None else rows):
            out.append("[[snapshot]]")
            keys = fa.ROW_KEYS + sorted(k for k in r if k not in fa.ROW_KEYS and k not in ("files", "parts"))
            out += [f"{k} = {fa.tstr(r[k])}" for k in keys if r.get(k) is not None]
            out.append("files = [")
            out += [f"  {fa.tstr(f)}," for f in r.get("files", [])]
            out.append("]")
            for p in r.get("parts", []):
                out += ["", "[[snapshot.parts]]"] + [f"{k} = {fa.tstr(p[k])}" for k in p]
            out.append("")
        with open(self.registry, "x", encoding="utf-8") as fh:
            fh.write("\n".join(out))
        return self.registry

    def run(self, *extra, budget=True, **envx):
        if not os.path.exists(self.registry):
            self.write()
        args = [sys.executable, TOOL, "record", "--registry", self.registry, "--intake", self.intake, "--root", ROOT,
                "--utc", UTC, *(BUDGET if budget else []), *extra]
        p = subprocess.run(args, capture_output=True, text=True, env=env(**envx))
        try:
            out = json.loads(p.stdout)
        except ValueError:
            out = {"unparsed_stdout": p.stdout, "stderr": p.stderr}
        return p.returncode, out


def planted(test, case, expect_exit, needle, *extra, **envx):
    """A planted defect: the record is refused with `expect_exit`, a problem names `needle`, nothing is written."""
    rc, out = case.run("--out-run", os.path.join(case.dir, "gate_run_00a.toml"), *extra, **envx)
    RESULTS["planted"].append({"name": case.name, "exit": rc, "refused": rc != 0 and out.get("refused") is True})
    test.assertEqual(rc, expect_exit, json.dumps(out.get("problems", out), indent=1)[:3000])
    test.assertTrue(out.get("refused"))
    test.assertFalse(out.get("record_written"))
    test.assertTrue(any(needle in p["detail"] for p in out["problems"]),
                    f"no problem names {needle!r}: {[p['detail'] for p in out['problems']]}")
    test.assertFalse(os.path.exists(os.path.join(case.dir, "gate_run_00a.toml")))
    return out


class Honest(unittest.TestCase):
    def test_ten_captured_rows_pass_with_both_counts(self):
        c = Case("honest")
        run_toml, view = os.path.join(c.dir, "gate_run_00a.toml"), os.path.join(c.dir, "G-DATA-SNAP-00.md")
        alog, glog = os.path.join(c.dir, "archive.jsonl"), os.path.join(c.dir, "gate.jsonl")
        rc, out = c.run("--out-run", run_toml, "--view", view, "--archive-log", alog, "--gate-log", glog,
                        "--revision", "0" * 40)
        RESULTS["honest"] = {"name": c.name, "exit": rc, "passed": rc == 0 and out.get("verdict") == "Pass",
                             "record_digest": out.get("record_digest")}
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Pass")
        m = out["measured"]
        self.assertEqual((m["accounted_for"]["n"], m["accounted_for"]["of"]), (10, 10))
        self.assertEqual((m["archived"]["n"], m["archived"]["of"]), (10, 10))
        self.assertEqual(m["archived"]["bytes"], sum(c2["bytes"] for c2 in out["corpora"]))
        self.assertEqual((m["source_gone"], m["partial"], m["lost"]), ([], [], []))
        self.assertEqual(out["exclusions"], [])
        self.assertEqual(out["deadline"]["state"], "target met")
        ref = out["gate_run_ref"]
        self.assertEqual((ref["gate"], ref["arm"], ref["kind"]), ("G-DATA-SNAP-00", "00a", "gate_run_ref"))
        # the registered G-DATA-SNAP-00 row (registries/gates.toml, BD-086), its digest recomputed here independently
        with open(GATES, "rb") as fh:
            row = next(r for r in tomllib.load(fh)["gate"] if r["id"] == "G-DATA-SNAP-00")
        self.assertIn("00a", [x["arm"] for x in row["arms"]])
        self.assertEqual(row["predicate_digest"], fa.b3_bytes(row["predicate_text"].encode()))
        self.assertEqual(ref["predicate_digest"], row["predicate_digest"])
        self.assertIn("registered G-DATA-SNAP-00 row", ref["predicate_source"])
        self.assertEqual(ref["revision"], "0" * 40)
        self.assertEqual(out["arm_00b"]["verdict"], "awaiting BD-038's second-machine re-hash")
        self.assertTrue(all(x["counted_stores"] == ["store-a", "store-b"] for x in out["arm_00b"]["copy_evidence"]))
        with open(run_toml, "rb") as fh:
            parsed = fa.tomllib.load(fh)["gate_run"]
        self.assertEqual(len(parsed), 1)
        self.assertEqual(parsed[0]["record_digest"], out["record_digest"])
        self.assertEqual(parsed[0]["measured"]["archived"]["n"], 10)
        with open(alog) as fh:
            self.assertEqual([json.loads(x)["corpus"] for x in fh], fa.WK0_IDS)
        with open(glog) as fh:
            g = [json.loads(x) for x in fh]
        self.assertEqual((len(g), g[0]["gate"], g[0]["verdict"]), (1, "G-DATA-SNAP-00:00a", "Pass"))
        with open(view) as fh:
            text = fh.read()
        self.assertIn("Accounted for: 10/10", text)
        self.assertIn("Archived outside git: 10/10", text)
        # append-only: a second run adds a second table and keeps the first byte for byte
        with open(run_toml, "rb") as fh:
            before = fh.read()
        rc2, out2 = c.run("--out-run", run_toml, "--revision", "0" * 40)
        self.assertEqual(rc2, 0)
        with open(run_toml, "rb") as fh:
            after = fh.read()
        self.assertTrue(after.startswith(before) and len(after) > len(before))
        self.assertEqual(out2["record_digest"], out["record_digest"])  # same bytes, same record

    def test_a_lost_corpus_is_the_scoped_fail(self):
        c = Case("scoped-lost")
        c.gone("WK0-07", "FED-31")
        rc, out = c.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Fail")
        m = out["measured"]
        self.assertEqual((m["accounted_for"]["n"], m["archived"]["n"]), (10, 9))
        self.assertEqual(m["lost"], [{"snapshot_id": "WK0-07", "part": "FED-31", "mirror_tried": None}])
        self.assertEqual(out["disposition"]["fallback"], fa.DISPOSITION)
        self.assertEqual([e["snapshot_id"] for e in out["exclusions"]], ["WK0-07"])
        self.assertEqual(out["exclusions"][0]["consumers"], fa.CONSUMERS["WK0-07"])
        self.assertGreaterEqual(m["accounted_for"]["n"], m["archived"]["n"])

    def test_a_held_mirror_passes_00a_but_counts_only_as_source_gone(self):
        c = Case("mirror-held")
        c.gone("WK0-07", "FED-31", mirror="https://web.archive.org/web/2026/example.invalid/wk0-07/")
        rc, out = c.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Pass")
        m = out["measured"]
        self.assertEqual((m["accounted_for"]["n"], m["archived"]["n"]), (10, 9))
        self.assertEqual([(x["snapshot_id"], x["mirror_bytes_held"]) for x in m["source_gone"]], [("WK0-07", True)])
        self.assertNotIn("WK0-07", [x["snapshot_id"] for x in out["corpora"] if x["archived"]])

    def test_multi_part_rows_are_evaluated_per_part(self):
        held = Case("multipart-mirror")
        held.gone("WK0-05", "EIA-25", mirror="https://web.archive.org/web/2026/example.invalid/eia-25/")
        rc, out = held.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Pass")
        self.assertEqual(out["measured"]["archived"]["n"], 9)
        self.assertEqual([(x["snapshot_id"], x["part"]) for x in out["measured"]["source_gone"]],
                         [("WK0-05", "EIA-25")])
        lost = Case("multipart-lost")
        lost.gone("WK0-05", "EIA-25")
        rc, out = lost.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Fail")
        self.assertEqual(out["measured"]["lost"], [{"snapshot_id": "WK0-05", "part": "EIA-25", "mirror_tried": None}])

    def test_a_partial_row_is_accounted_not_archived_with_its_missing_list(self):
        c = Case("partial")
        r = c.get("WK0-04")
        extra = "https://example.invalid/wk0-04/epa-17/f9.bin"
        r["status"], r["missing"] = "Partial", [extra]
        r["parts"][0]["status"], r["parts"][0]["missing"] = "Partial", [extra]
        c.seal(r, [f["path"] for f in r["files"]] + [extra[len("https://"):]])
        rc, out = c.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Fail")
        m = out["measured"]
        self.assertEqual((m["accounted_for"]["n"], m["archived"]["n"]), (10, 9))
        self.assertEqual(m["partial"][0]["snapshot_id"], "WK0-04")
        self.assertEqual(m["partial"][0]["missing"], [extra])

    def gap(self, name, confirmed=True, listed=True, digest=None):
        """WK0-04 with one missing file and a second client's record for it (ADR-030, ruling E)."""
        c = Case(name)
        r = c.get("WK0-04")
        extra = "https://example.invalid/wk0-04/epa-17/f9.bin"
        r["status"], r["missing"] = "Partial", [extra]
        r["parts"][0]["status"], r["parts"][0]["missing"] = "Partial", [extra]
        c.seal(r, [f["path"] for f in r["files"]] + [extra[len("https://"):]])
        line = json.dumps({"url": extra if listed else extra + "x", "source_gone": confirmed,
                           "internet_archive": {"looked_up": True, "copy": None}}) + "\n"
        with open(os.path.join(c.dir, "gone.jsonl"), "x", encoding="utf-8") as fh:
            fh.write(line)
        r["gone_record"] = "gone.jsonl"
        r["gone_record_blake3"] = digest or "blake3:" + fa.b3_bytes(line.encode())
        return c, extra

    def test_a_file_confirmed_gone_passes_00a_and_stays_listed(self):
        c, extra = self.gap("gone-file")
        rc, out = c.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["verdict"], "Pass")
        m = out["measured"]
        self.assertEqual((m["accounted_for"]["n"], m["archived"]["n"]), (10, 9), "never counted as archived whole")
        self.assertEqual(m["source_gone_files"], [{"snapshot_id": "WK0-04", "files": 1, "with_mirror": 0,
                                                   "record": "gone.jsonl"}])
        row = next(x for x in out["corpora"] if x["snapshot_id"] == "WK0-04")
        self.assertEqual((row["status"], row["arm_00a"], row["missing"]), ("Partial", "gone_files", [extra]))

    def test_a_file_the_second_client_did_not_confirm_stays_partial(self):
        for name, kw in (("gone-served", {"confirmed": False}), ("gone-other-file", {"listed": False})):
            rc, out = self.gap(name, **kw)[0].run()
            self.assertEqual((rc, out["verdict"]), (0, "Fail"), name)
            self.assertEqual(out["measured"]["partial"][0]["snapshot_id"], "WK0-04")

    def test_the_deadline_line(self):
        for day, state, verdict in (("2026-12-19", "target met", "Pass"),
                                    ("2026-12-22", "target missed, before end", "Pass"),
                                    ("2027-01-02", "end missed", "Fail")):
            c = Case("deadline-" + day)
            c.rows[9] = c.row(10, retrieved=day + "T10:00:00Z")
            rc, out = c.run()
            self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
            self.assertEqual((out["deadline"]["state"], out["verdict"]), (state, verdict), day)
            if state == "end missed":
                self.assertIn("WK0-10", [x["snapshot_id"] for x in out["measured"]["lost"]])
                self.assertEqual(out["measured"]["archived"]["n"], 9)

    def test_a_row_reads_its_own_intake_and_a_crawl_counts_investigations(self):
        c = Case("own-intake-and-crawl")
        c.own_intake("WK0-08")
        r = c.crawl("WK0-06")
        r["files"].append(c.file("WK0-06", "FED-14", 2))  # two investigations, three objects
        c.seal(r, [f["path"] for f in r["files"]])
        r["investigations"] = 2
        r["index_snapshot"] = "blake3:" + c.put(json.dumps(
            {"investigations": [{"url": "https://" + f["path"]} for f in r["files"][:2]]}, sort_keys=True).encode())
        rc, out = c.run()
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual((out["verdict"], out["measured"]["archived"]["n"]), ("Pass", 10))
        self.assertTrue(c.get("WK0-08")["intake"].endswith("/quarantine"))

    def test_row_order_changes_the_registry_receipt_not_the_scope(self):
        a, b = Case("order-a"), Case("order-b")
        b.rows = a.rows  # the same rows and intake bytes, written in reverse order into b's registry
        b.intake = a.intake
        a.write()
        b.write(list(reversed(a.rows)))
        rca, outa = a.run()
        rcb, outb = b.run()
        self.assertEqual((rca, rcb), (0, 0))
        self.assertEqual(outa["gate_run_ref"]["scope"], outb["gate_run_ref"]["scope"])
        self.assertEqual(outa["verdict"], outb["verdict"])
        self.assertNotEqual(outa["gate_run_ref"]["inputs"][0]["blake3"], outb["gate_run_ref"]["inputs"][0]["blake3"])

    def test_link_rows_and_controls_are_recorded(self):
        c = Case("links")
        links = os.path.join(c.dir, "links.jsonl")
        with open(links, "x") as fh:
            fh.write(json.dumps({"arm": "00b", "receipt_digest": "blake3:" + "1" * 64, "gate_run_ref": {},
                                 "appended_utc": UTC}) + "\n")
        controls = os.path.join(c.dir, "controls.json")
        with open(controls, "x") as fh:
            json.dump({"planted": [{"name": "single-copy", "exit": 8, "refused": True}],
                       "honest": {"name": "honest", "exit": 0, "passed": True}}, fh)
        rc, out = c.run("--links", links, "--controls", controls)
        self.assertEqual(rc, 0, json.dumps(out.get("problems", out), indent=1)[:3000])
        self.assertEqual(out["arm_00b"]["verdict"], "linked")
        self.assertEqual(out["arm_00b"]["links"][0]["receipt_digest"], "blake3:" + "1" * 64)
        self.assertEqual(out["gate_run_ref"]["inputs"][1]["name"], "controls")
        bad = os.path.join(c.dir, "controls_inc0.json")
        with open(bad, "x") as fh:
            json.dump({"planted": [{"name": "single-copy", "exit": 0, "refused": False}],
                       "honest": {"name": "honest", "exit": 0, "passed": True}}, fh)
        rc, out = c.run("--controls", bad)
        self.assertEqual(rc, 8)
        self.assertTrue(any("INC0" in p["detail"] for p in out["problems"]))


class Planted(unittest.TestCase):
    def test_budget_undeclared(self):
        c = Case("no-budget")
        rc, out = c.run(budget=False)
        RESULTS["planted"].append({"name": c.name, "exit": rc, "refused": rc != 0})
        self.assertEqual((rc, out.get("code")), (2, 919))

    def test_a_missing_row_is_pending_and_refused(self):
        c = Case("missing-row")
        c.rows = [r for r in c.rows if r["snapshot_id"] != "WK0-05"]
        out = planted(self, c, 5, "no WK0-05 row")
        self.assertEqual(out["measured"]["accounted_for"]["n"], 9)

    def test_a_second_row_for_a_wk0_number(self):
        c = Case("duplicate")
        c.rows.append(dict(c.get("WK0-09")))
        planted(self, c, 5, "a second WK0-09 row")

    def test_a_captured_row_with_a_partial_part(self):
        c = Case("captured-partial-part")
        c.get("WK0-01")["parts"][1]["status"] = "Partial"
        planted(self, c, 5, "row status Captured disagrees with its parts")

    def test_a_source_gone_corpus_counted_as_archived(self):
        c = Case("source-gone-as-archived")
        r = c.get("WK0-03")
        r["mirror"], r["last_seen"] = "https://web.archive.org/web/2026/example.invalid/wk0-03/", "2026-11-01"
        planted(self, c, 5, "never counted as archived")

    def test_a_single_copy(self):
        c = Case("single-copy")
        c.get("WK0-03")["stores"] = ["store-a"]
        planted(self, c, 8, "single copy: WK0-03 has 1 counted store")

    def test_a_count_that_differs_from_the_index(self):
        c = Case("count-mismatch")
        c.get("WK0-02")["index_count"] += 1
        planted(self, c, 8, "505 digest_mismatch: count")

    def test_a_crawl_denominator_that_differs(self):
        c = Case("crawl-count-mismatch")
        c.crawl("WK0-06")["investigations"] += 1
        planted(self, c, 8, "the row records investigations")

    def test_a_row_intake_on_scratch(self):
        c = Case("row-intake-scratch")
        scratch = os.path.join(c.dir, "scratch")
        os.makedirs(scratch)
        c.own_intake("WK0-08", parent=scratch)
        planted(self, c, 5, "506 scratch_store_designated: the intake", BIG_SCRATCH=os.path.realpath(scratch))

    def test_an_edited_gone_record(self):
        c, _ = Honest.gap(self, "gone-record-edited", digest="blake3:" + "0" * 64)
        planted(self, c, 8, "505 digest_mismatch: gone_record gone.jsonl")

    def test_a_missing_terms_snapshot(self):
        c = Case("no-terms")
        c.get("WK0-06")["terms_snapshot"] = ""
        planted(self, c, 5, "WK0-06 has no terms_snapshot")

    def test_a_missing_rights_link(self):
        c = Case("no-rights")
        c.get("WK0-08")["rights_link"] = ""
        planted(self, c, 5, "WK0-08 has no rights_link")

    def test_a_scratch_copy_offered_as_counted(self):
        c = Case("scratch-copy")
        scratch = os.path.join(c.dir, "scratch")
        os.makedirs(os.path.join(scratch, "b"))
        c.designation["stores"][1]["locator"] = "file://" + os.path.realpath(os.path.join(scratch, "b"))
        # a designation that fails BD-002's predicate counts no copy, so every row is also a single copy (exit 8)
        planted(self, c, 8, "scratch_store_designated", BIG_SCRATCH=os.path.realpath(scratch))

    def test_a_substituted_file_under_source_gone(self):
        c = Case("substitute")
        c.gone("WK0-06", "FED-14")
        r = c.get("WK0-06")
        r["files"] = [c.file("WK0-06", "FED-14", 0, b"a file put in a gone source's place\n")]
        c.seal(r, [])
        r.pop("index_snapshot", None)
        r.pop("index_count", None)
        planted(self, c, 5, "archive/source-gone-substitute")

    def test_archived_bytes_in_a_tracked_file(self):
        c = Case("bytes-in-git")
        with open(os.path.join(ROOT, "LICENSE"), "rb") as fh:
            data = fh.read()
        r = c.get("WK0-03")
        r["files"][0] = c.file("WK0-03", "EPA-15", 0, data)
        c.seal(r, [f["path"] for f in r["files"]])
        planted(self, c, 8, "bytes in git: LICENSE")


class GateRegister(unittest.TestCase):
    """The record's predicate digest comes only from the registered row in registries/gates.toml (BD-086)."""

    def register(self, c, edit=None):
        with open(GATES, encoding="utf-8") as fh:
            text = fh.read()
        if edit:
            new = edit(text)
            self.assertNotEqual(new, text, "the planted edit changed nothing")
            text = new
        path = os.path.join(c.dir, "gates.toml")
        with open(path, "x", encoding="utf-8") as fh:
            fh.write(text)
        return path

    def refused(self, name, edit, expect_exit, code, needle):
        c = Case(name)
        run_toml = os.path.join(c.dir, "gate_run_00a.toml")
        rc, out = c.run("--gates", self.register(c, edit), "--out-run", run_toml)
        RESULTS["planted"].append({"name": c.name, "exit": rc, "refused": rc != 0 and out.get("refused") is True})
        self.assertEqual((rc, out.get("code")), (expect_exit, code), json.dumps(out)[:2000])
        self.assertIn(needle, json.dumps(out))
        self.assertFalse(os.path.exists(run_toml), "nothing is recorded on a refusal")

    @staticmethod
    def snap_block(text):
        start = text.index('[[gate]]\nid = "G-DATA-SNAP-00"')
        return start, text.index("\n[[", start)

    def test_without_a_register_the_digest_stays_pending(self):
        c = Case("no-gates-register")
        rc, out = c.run("--gates", os.path.join(c.dir, "absent", "gates.toml"))
        self.assertEqual(rc, 0, json.dumps(out)[:2000])
        self.assertIsNone(out["gate_run_ref"]["predicate_digest"])
        self.assertTrue(out["gate_run_ref"]["predicate_source"].startswith("pending:"))

    def test_a_hand_edited_digest(self):
        with open(GATES, "rb") as fh:
            d = next(r for r in tomllib.load(fh)["gate"] if r["id"] == "G-DATA-SNAP-00")["predicate_digest"]
        self.refused("gates-hand-edited", lambda t: t.replace(d, "f" * 64), 8, 505, "recomputed")

    def test_an_unregistered_arm(self):
        def drop_00a(t):
            a, b = self.snap_block(t)
            block = "\n".join(ln for ln in t[a:b].split("\n") if 'arm = "00a"' not in ln)
            return t[:a] + block + t[b:]
        self.refused("gates-no-arm-00a", drop_00a, 5, 902, "the arm is not registered")

    def test_a_row_without_a_predicate(self):
        def drop_text(t):
            a, b = self.snap_block(t)
            block = "\n".join(ln for ln in t[a:b].split("\n") if not ln.startswith("predicate_text = "))
            return t[:a] + block + t[b:]
        self.refused("gates-no-predicate", drop_text, 5, 902, "registers no predicate")

    def test_two_rows_for_the_gate(self):
        def dup(t):
            a, b = self.snap_block(t)
            return t + "\n" + t[a:b] + "\n"
        self.refused("gates-two-rows", dup, 5, 902, '"rows": 2')


def tearDownModule():
    out = os.environ.get("FORL_BD013_CONTROLS")
    if out:
        with open(out, "x", encoding="utf-8") as fh:
            json.dump(RESULTS, fh, indent=1, sort_keys=True)
            fh.write("\n")


if __name__ == "__main__":
    unittest.main(verbosity=2)
