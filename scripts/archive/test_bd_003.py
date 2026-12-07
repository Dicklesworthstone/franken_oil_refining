#!/usr/bin/env python3
"""BD-003 cases for scripts/archive/forl_archive.py, the "archive manifest evidence check" (bead BD-003 test plan).

Every case runs the real tool against a real HTTP server on 127.0.0.1 that serves fixture files; nothing is mocked.
Run:   python3 scripts/archive/test_bd_003.py            (all cases)
       python3 scripts/archive/test_bd_003.py --write-fixtures   (regenerate tests/fixtures/bd_003/{honest,planted_*})
Work files go to a fresh tests/.work/bd_003/<run>/ per run (gitignored). The cases never delete or overwrite a
file: site variants are built by copying, and planted registry rows are written to new files.
"""
import functools
import http.server
import io
import json
import multiprocessing
import os
import stat
import shutil
import subprocess
import sys
import threading
import time
import tomllib
import unittest
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_003")
WORK = os.path.join(ROOT, "tests", ".work", "bd_003", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "2", "--mem-gb", "0.5", "--wall-min", "5"]
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass


def readb(path):
    with open(path, "rb") as fh:
        return fh.read()


class Site:
    """A real HTTP server; `directory` can be switched to a variant so the same URLs serve new bytes."""

    def __init__(self, directory):
        self.directory = directory
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), lambda *a: Quiet(*a, directory=self.directory))
        self.url = f"http://127.0.0.1:{self.srv.server_address[1]}"
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()

    def close(self):
        self.srv.shutdown()
        self.srv.server_close()


def env(**extra):
    e = {k: v for k, v in os.environ.items() if k not in ("BIG_SCRATCH", "BUILD_SSD", "FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")}
    e.update(extra)
    return e


def run(*args, **envx):
    p = subprocess.run([sys.executable, TOOL, *args], capture_output=True, text=True, env=env(**envx))
    return p.returncode, p.stdout, p.stderr


def copy_site(src, dst):
    """Copy the fixture site into a fresh directory. site/a.xlsx is a 2026-11-29 placeholder without a zip signature;
    an .xlsx or .zip whose bytes lack one is served inside a real zip container (one member holding the placeholder
    bytes, fixed timestamp), so the served bytes are what the name says. The committed fixture is never rewritten."""
    os.makedirs(dst)
    for name in sorted(os.listdir(src)):
        data = readb(os.path.join(src, name))
        if name.lower().endswith((".xlsx", ".zip")) and not data.startswith(b"PK\x03\x04"):
            buf = io.BytesIO()
            with zipfile.ZipFile(buf, "w") as z:
                z.writestr(zipfile.ZipInfo(name + ".placeholder", date_time=(2026, 11, 29, 0, 0, 0)), data)
            data = buf.getvalue()
        with open(os.path.join(dst, name), "xb") as fh:
            fh.write(data)


class Case:
    """One isolated work directory: a copy of the fixture site, an intake, a registry and an evidence dir."""

    def __init__(self, name, site_src=os.path.join(FIX, "site")):
        self.dir = os.path.join(WORK, name)
        os.makedirs(self.dir)  # fresh per run; never reused
        self.site_dir = os.path.join(self.dir, "site")
        copy_site(site_src, self.site_dir)
        self.n = 0
        self.intake = os.path.join(self.dir, "intake")
        self.registry = os.path.join(self.dir, "archive_snapshots.toml")
        self.evidence = os.path.join(self.dir, "evidence")
        self.site = Site(self.site_dir)

    def capture(self, *extra, budget=True, index="index.html", **envx):
        return run("capture", "--snapshot-id", "WK0-T", "--source-id", "FX-01", "--index-url", f"{self.site.url}/{index}",
                   "--terms-url", f"{self.site.url}/terms.html", "--rights-link", "fixture rights row FX-01",
                   "--mirror-url", f"{self.site.url}/mirror/", "--intake", self.intake, "--registry", self.registry,
                   "--evidence", self.evidence, "--delay", "0", *(BUDGET if budget else []), *extra, **envx)

    def check(self, *extra, intake=None, registry=None):
        return run("check", "--snapshot-id", "WK0-T", "--intake", intake or self.intake, "--registry", registry or self.registry,
                   "--committed", os.path.join(self.evidence, "manifest.blake3"), *extra)

    def variant(self, exclude=(), replace=None, extra=None, index_append=""):
        """Serve a new copy of the site: files left out, replaced or added at copy time (nothing is deleted)."""
        self.n += 1
        d = os.path.join(self.dir, f"site_v{self.n}")
        os.makedirs(d)
        for name in os.listdir(self.site_dir):
            if name in exclude:
                continue
            data = (replace or {}).get(name, readb(os.path.join(self.site_dir, name)))
            if name == "index.html":
                data += index_append.encode()
            with open(os.path.join(d, name), "wb") as fh:
                fh.write(data)
        for name, data in (extra or {}).items():
            with open(os.path.join(d, name), "wb") as fh:
                fh.write(data)
        self.site.directory = d

    def row(self):
        return fa.load_registry(self.registry)[0]

    def planted(self, row):
        """Write a planted row to a new registry file and return its path."""
        self.n += 1
        path = os.path.join(self.dir, f"planted_{self.n}.toml")
        fa.write_text_atomic(path, fa.dump_registry([row]))
        return path

    def log(self):
        return [json.loads(x) for x in open(os.path.join(self.evidence, "capture.jsonl"))]


class BD003(unittest.TestCase):
    def setUp(self):
        self.c = Case(self.id().split(".")[-1])

    def tearDown(self):
        self.c.site.close()

    def test_happy_path_and_honest_single_copy(self):
        rc, out, err = self.c.capture()
        self.assertEqual(rc, 0, out + err)
        r = self.c.row()
        self.assertEqual((r["status"], r["index_count"], r["file_count"]), ("Captured", 3, 3))
        rc, out, _ = self.c.check()
        res = json.loads(out)
        self.assertEqual((rc, res["arm_00a"], res["arm_00b_gap"]), (0, "pass", True))  # one copy: 00a passes, 00b gap
        self.assertEqual(res["index_count_rederived"], 3)

    def test_budget_undeclared(self):
        rc, out, _ = self.c.capture(budget=False)
        self.assertEqual(rc, 2)
        self.assertEqual(json.loads(out)["code"], 919)
        self.assertFalse(os.path.exists(self.c.intake))

    def test_scratch_intake_refused(self):
        for var in ("BIG_SCRATCH", "BUILD_SSD"):
            rc, out, _ = self.c.capture(**{var: self.c.dir})
            self.assertEqual(rc, 2, var)
            self.assertEqual(json.loads(out)["name"], "scratch_intake_refused")
        self.assertFalse(os.path.exists(self.c.intake))

    def test_dead_url_source_gone_with_mirror(self):
        rc, out, _ = self.c.capture(index="gone.html")
        self.assertEqual(rc, 5)
        r = self.c.row()
        self.assertEqual((r["status"], r["file_count"], r["mirror"]), ("SourceGone", 0, f"{self.c.site.url}/mirror/"))
        self.assertFalse(os.path.exists(os.path.join(self.c.intake, "blake3")))  # nothing written in its place
        ev = [e for e in self.c.log() if e["event"] == "source_gone"]
        self.assertEqual(ev[0]["mirror_http_status"], 404)
        rc, out, _ = self.c.check()
        self.assertEqual((rc, json.loads(out)["arm_00a"]), (5, "pass"))

    def test_html_substitution_can_be_repaired_by_recapture(self):
        self.c.variant(replace={"c.csv": b"<html>Download unavailable</html>"})
        rc, out, err = self.c.capture()
        self.assertEqual(rc, 5, out + err)
        row = self.c.row()
        self.assertEqual(row["status"], "Partial")
        self.assertEqual(row["missing"], [self.c.site.url + "/c.csv?x=1"])
        self.assertTrue(any("served_type_mismatch" in e.get("error", "") for e in self.c.log()))
        self.c.site.directory = self.c.site_dir
        self.assertEqual(self.c.capture()[0], 0)
        self.assertEqual(self.c.check()[0], 0)

    def test_replay_requires_successful_terms_fetch(self):
        self.assertEqual(self.c.capture()[0], 0)
        before = readb(self.c.registry)
        self.c.variant(exclude=("terms.html",))
        rc, out, _ = self.c.capture()
        self.assertEqual(rc, 8, out)
        self.assertFalse(json.loads(out)["same"])
        self.assertEqual(readb(self.c.registry), before)

    def test_check_binds_index_paths_and_actual_byte_lengths(self):
        self.assertEqual(self.c.capture()[0], 0)
        for field, value, code, problem in (("path", "new.example/substitute.csv", 5, "neither captured"),
                                            ("byte_len", 123456, 8, "!= archived")):
            with self.subTest(field=field):
                row = self.c.row()
                row["files"][0][field] = value
                row["manifest"] = row["parts"][0]["manifest"] = fa.manifest_digest(row["files"])
                row["byte_total"] = sum(f["byte_len"] for f in row["files"])
                rc, out, err = run("check", "--snapshot-id", "WK0-T", "--intake", self.c.intake,
                                   "--registry", self.c.planted(row))
                self.assertEqual(rc, code, out + err)
                self.assertIn(problem, " ".join(json.loads(out)["problems"]))

    def test_part_manifest_and_row_totals_are_checked(self):
        self.assertEqual(self.c.capture()[0], 0)
        row = self.c.row()
        row["byte_total"] += 1
        row["parts"][0]["manifest"] = "blake3:" + "0" * 64
        rc, out, err = self.c.check(registry=self.c.planted(row))
        self.assertEqual(rc, 8, out + err)
        problems = " ".join(json.loads(out)["problems"])
        self.assertIn("part FX-01 manifest", problems)
        self.assertIn("byte_total", problems)

    def test_resume_repairs_only_frozen_missing_paths(self):
        self.c.variant(replace={"c.csv": b"<html>Temporarily unavailable</html>"})
        self.assertEqual(self.c.capture()[0], 5)
        partial = self.c.row()
        before = readb(self.c.registry)
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 5, out + err)
        self.assertFalse(json.loads(out)["row_rewritten"])
        self.assertEqual(readb(self.c.registry), before)
        # Only the missing file can be downloaded on repair; the original index, terms and all retained files are gone.
        self.c.variant(exclude=("a.xlsx", "b.pdf", "index.html", "terms.html"))
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 0, out + err)
        repaired = self.c.row()
        self.assertEqual(repaired["status"], "Captured")
        self.assertEqual(repaired["prior_manifest"], partial["manifest"])
        for key in ("index_snapshot", "terms_snapshot", "retrieved_utc", "index_count"):
            self.assertEqual(repaired[key], partial[key])
        for entry in partial["files"]:
            self.assertIn(entry, repaired["files"])
        recovered = [f for f in repaired["files"] if "retrieved_utc" in f]
        self.assertEqual([f["path"] for f in recovered], [fa.path_of(partial["missing"][0])])
        self.assertEqual(self.c.check()[0], 0)
        self.assertEqual(self.c.capture("--resume")[0], 2)  # sealed Captured row

    def test_resume_recovers_terms_without_refetching_files(self):
        self.c.variant(exclude=("terms.html",))
        self.assertEqual(self.c.capture("--utc", "2026-01-01T00:00:00Z")[0], 5)
        prior = self.c.row()
        before = readb(self.c.registry)
        self.assertEqual(self.c.check()[0], 5)
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 5, out + err)
        self.assertFalse(json.loads(out)["row_rewritten"])
        self.assertEqual(readb(self.c.registry), before)

        self.c.variant(exclude=("index.html", "a.xlsx", "b.pdf", "c.csv"))
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 0, out + err)
        row = self.c.row()
        for key in ("retrieved_utc", "files", "manifest", "index_snapshot"):
            self.assertEqual(row[key], prior[key])
        self.assertGreater(row["terms_retrieved_utc"], prior["retrieved_utc"])
        self.assertEqual(row["terms_snapshot"], row["parts"][0]["terms_snapshot"])
        self.assertEqual(self.c.check()[0], 0)

    def test_resume_keeps_recovered_terms_while_files_are_still_missing(self):
        self.c.variant(exclude=("terms.html", "b.pdf"))
        self.assertEqual(self.c.capture()[0], 5)
        self.c.variant(exclude=("index.html", "a.xlsx", "b.pdf", "c.csv"))
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 5, out + err)
        partial = self.c.row()
        self.assertEqual(partial["missing"], [self.c.site.url + "/b.pdf"])
        self.assertTrue(partial["terms_snapshot"])
        self.c.variant(exclude=("index.html", "a.xlsx", "terms.html", "c.csv"))
        rc, out, err = self.c.capture("--resume")
        self.assertEqual(rc, 0, out + err)
        for key in ("terms_snapshot", "terms_retrieved_utc"):
            self.assertEqual(self.c.row()[key], partial[key])
        self.assertEqual(self.c.check()[0], 0)

    def test_resume_rejects_missing_previously_frozen_terms(self):
        self.c.variant(exclude=("b.pdf",))
        self.assertEqual(self.c.capture()[0], 5)
        row = self.c.row()
        terms_hex = row["terms_snapshot"][7:]
        incomplete = os.path.join(self.c.dir, "incomplete_intake")
        shutil.copytree(self.c.intake, incomplete, ignore=lambda _, names: [n for n in names if n == terms_hex])
        before = readb(self.c.registry)
        rc, out, err = self.c.capture("--resume", "--intake", incomplete)
        self.assertEqual(rc, 5, out + err)
        self.assertEqual(json.loads(out)["name"], "partial_capture_unverified")
        self.assertEqual(readb(self.c.registry), before)

    def test_resume_migrates_legacy_file_times_to_registry_row(self):
        self.c.variant(exclude=("b.pdf",))
        self.assertEqual(self.c.capture()[0], 5)
        prior = self.c.row()
        retained = prior["files"][0]
        retained["retrieved_utc"] = "2026-01-01T00:00:00Z"
        registry = self.c.planted(prior)
        self.c.variant(exclude=("index.html", "a.xlsx", "terms.html", "c.csv"))
        rc, out, err = self.c.capture("--resume", "--registry", registry)
        self.assertEqual(rc, 0, out + err)

        with open(registry, "rb") as fh:
            stored = tomllib.load(fh)["snapshot"][0]
        self.assertTrue(all(set(f) == {"path", "byte_len", "blake3", "part"} for f in stored["files"]))
        times = {r["path"]: r["retrieved_utc"] for r in stored["file_retrievals"]}
        self.assertEqual(set(times), {retained["path"], fa.path_of(self.c.site.url + "/b.pdf")})
        self.assertEqual(times[retained["path"]], retained["retrieved_utc"])
        expanded = fa.load_registry(registry)[0]
        self.assertEqual({f["path"]: f["retrieved_utc"] for f in expanded["files"] if "retrieved_utc" in f}, times)
        self.assertEqual(self.c.check(registry=registry)[0], 0)

        # Publishing a different snapshot preserves the sealed row on disk.
        fa.publish_snapshots(registry, [{"snapshot_id": "ZZ", "files": []}], {"ZZ": None})
        with open(registry, "rb") as fh:
            self.assertEqual(tomllib.load(fh)["snapshot"][0], stored)

    def test_resume_refuses_corrupted_retained_evidence(self):
        self.c.variant(replace={"c.csv": b"<html>Not available</html>"})
        self.assertEqual(self.c.capture()[0], 5)
        row = self.c.row()
        row["parts"][0]["manifest"] = "blake3:" + "0" * 64
        registry = self.c.planted(row)
        before = readb(registry)
        rc, out, err = self.c.capture("--resume", "--registry", registry)
        self.assertEqual(rc, 8, out + err)
        self.assertEqual(json.loads(out)["code"], 505)
        self.assertEqual(readb(registry), before)

    def test_partial_and_planted_captured_short_count(self):
        self.c.variant(exclude=("b.pdf",))
        rc, _, _ = self.c.capture()
        self.assertEqual(rc, 5)
        r = self.c.row()
        self.assertEqual(r["status"], "Partial")
        self.assertTrue(r["missing"][0].endswith("/b.pdf"))
        self.assertEqual(self.c.check()[0], 5)
        r["status"] = r["parts"][0]["status"] = "Captured"
        rc, out, _ = self.c.check(registry=self.c.planted(r))
        self.assertEqual(rc, 5)
        self.assertTrue(any("short count" in p for p in json.loads(out)["problems"]))

    def test_missing_terms_or_rights_fails(self):
        self.assertEqual(self.c.capture()[0], 0)
        honest = self.c.row()
        for key in ("terms_snapshot", "rights_link"):
            r = dict(honest)
            r[key] = ""
            rc, out, _ = self.c.check(registry=self.c.planted(r))
            self.assertEqual(rc, 5, key)
            self.assertTrue(any(key.split("_")[0] in p for p in json.loads(out)["problems"]), key)

    def test_replay_same_bytes_leaves_row_byte_identical(self):
        self.assertEqual(self.c.capture()[0], 0)
        before = readb(self.c.registry)
        rc, out, _ = self.c.capture()
        self.assertEqual(rc, 0, out)
        self.assertTrue(json.loads(out)["same"])
        self.assertEqual(readb(self.c.registry), before)

    def test_replay_changed_object_exits_8_and_never_rewrites(self):
        self.assertEqual(self.c.capture()[0], 0)
        before = readb(self.c.registry)
        self.c.variant(replace={"a.xlsx": readb(os.path.join(self.c.site_dir, "a.xlsx")) + b"reposted"})
        rc, out, _ = self.c.capture()
        res = json.loads(out)
        self.assertEqual((rc, res["same"], res["added_or_changed"], res["row_rewritten"]), (8, False, 1, False))
        self.assertEqual(readb(self.c.registry), before)
        sup = os.path.join(self.c.evidence, "supplementary")
        self.assertTrue(any(os.path.exists(os.path.join(sup, d, "manifest.blake3")) for d in os.listdir(sup)))

    def test_boundary_zero_byte_and_duplicate_bytes(self):
        self.c.variant(extra={"z.csv": b"", "b_copy.pdf": readb(os.path.join(self.c.site_dir, "b.pdf"))},
                       index_append='<a href="z.csv">z</a> <a href="b_copy.pdf">b copy</a>\n')
        self.assertEqual(self.c.capture()[0], 0)
        files = {f["path"].rsplit("/", 1)[1]: f for f in self.c.row()["files"]}
        self.assertEqual(files["z.csv"]["byte_len"], 0)
        self.assertEqual(files["b.pdf"]["blake3"], files["b_copy.pdf"]["blake3"])  # both entries kept
        self.assertEqual(self.c.check()[0], 0)

    def test_metamorphic(self):
        self.assertEqual(self.c.capture()[0], 0)
        rc1, out1, _ = self.c.check()
        moved = os.path.join(self.c.dir, "intake_copy")
        shutil.copytree(self.c.intake, moved)
        rc2, out2, _ = self.c.check(intake=moved)
        self.assertEqual((rc1, rc2, out1), (0, 0, out2))  # same digests from another directory
        r = self.c.row()
        self.assertEqual(fa.manifest_digest(list(reversed(r["files"]))), r["manifest"])  # order-independent
        victim = r["files"][0]["blake3"]
        bad = os.path.join(self.c.dir, "intake_flipped")
        shutil.copytree(self.c.intake, bad, ignore=lambda d, names: [n for n in names if n == victim])
        data = bytearray(readb(fa.blob_path(self.c.intake, victim)))
        data[0] ^= 1  # one flipped byte, written into the new copy only
        with open(fa.blob_path(bad, victim), "wb") as fh:
            fh.write(bytes(data))
        rc, out, _ = self.c.check(intake=bad)
        self.assertEqual(rc, 8)
        self.assertIn(r["files"][0]["path"], " ".join(json.loads(out)["problems"]))

    def test_calendar_escalation(self):
        self.c.variant(exclude=("c.csv",))
        self.assertEqual(self.c.capture()[0], 5)
        rc, out, _ = self.c.check("--escalate-on", "2026-12-24", "--today", "2026-12-25")
        self.assertTrue(any(p.startswith("calendar") for p in json.loads(out)["problems"]))
        rc, _, _ = run("escalate", "--snapshot-id", "WK0-T", "--registry", self.c.registry, "--evidence", self.c.evidence,
                       "--deadline", "2026-12-31")
        self.assertEqual(rc, 0)
        esc = json.load(open(os.path.join(self.c.evidence, "escalation.json")))
        self.assertEqual((esc["to_role"], len(esc["gap_list"])), ("owner", 1))
        rc, out, _ = self.c.check("--escalate-on", "2026-12-24", "--today", "2026-12-25")
        self.assertFalse(any(p.startswith("calendar") for p in json.loads(out)["problems"]))
        self.assertEqual(rc, 5)  # still Partial: never labelled complete


def publish_after_barrier(registry, row, expected, barrier):
    barrier.wait(timeout=30)
    fa.publish_snapshots(registry, [row], {row["snapshot_id"]: expected})


class RegistryPublication(unittest.TestCase):
    def test_concurrent_distinct_and_competing_snapshot_updates(self):
        registry = os.path.join(WORK, "concurrent_registry", "snapshots.toml")
        seed = {"snapshot_id": "seed", "files": [], "status": "Partial", "generation": 0}
        fa.publish_snapshots(registry, [seed], {"seed": None})
        os.chmod(registry, 0o640)
        original_mode = stat.S_IMODE(os.stat(registry).st_mode)
        ctx = multiprocessing.get_context("spawn")
        barrier = ctx.Barrier(4)
        # Both contenders computed from the same Partial row. Exactly one can replace it.
        updates = [(dict(seed, generation=i), seed) for i in (1, 2)]
        updates += [({"snapshot_id": sid, "files": [], "status": "Partial"}, None) for sid in ("a", "b")]
        workers = [ctx.Process(target=publish_after_barrier, args=(registry, row, prior, barrier))
                   for row, prior in updates]
        for worker in workers:
            worker.start()
        for worker in workers:
            worker.join(timeout=60)
        self.assertEqual(sorted(w.exitcode for w in workers[:2]), [0, 5])
        self.assertEqual([w.exitcode for w in workers[2:]], [0, 0])
        final = {r["snapshot_id"]: r for r in fa.load_registry(registry)}
        self.assertEqual(set(final), {"seed", "a", "b"})
        self.assertIn(final["seed"]["generation"], (1, 2))
        self.assertEqual(stat.S_IMODE(os.stat(registry).st_mode), original_mode)

    def test_failed_replacement_cleans_its_private_temp_file(self):
        parent = os.path.join(WORK, "failed_atomic_publish")
        path = os.path.join(parent, "occupied")
        os.makedirs(path)
        with self.assertRaises(OSError):
            fa.write_text_atomic(path, "cannot replace a directory")
        self.assertEqual(os.listdir(parent), ["occupied"])
        self.assertTrue(os.path.isdir(path))

    def test_conflicting_batch_leaves_every_row_untouched(self):
        registry = os.path.join(WORK, "conflict_registry", "snapshots.toml")
        row = {"snapshot_id": "known", "files": [], "status": "Partial"}
        fa.publish_snapshots(registry, [row], {"known": None})
        before = readb(registry)
        with self.assertRaises(fa.Refusal):
            fa.publish_snapshots(registry, [row, dict(row, snapshot_id="other")], {"known": None, "other": None})
        self.assertEqual(readb(registry), before)


class Fixtures(unittest.TestCase):
    """The committed fixtures: the honest three-file manifest passes; each planted manifest fails."""

    def check(self, name, base="honest"):
        reg = os.path.join(FIX, name if name.endswith(".toml") else f"{base}/archive_snapshots.toml")
        return run("check", "--snapshot-id", "WK0-T", "--intake", os.path.join(FIX, base, "intake"), "--registry", reg)

    def test_honest_passes(self):
        self.assertEqual(self.check("honest", base="honest_typed")[0], 0)

    def test_pre_signature_set_fails_on_its_placeholder(self):
        # honest/ (written 2026-11-29) archived site/a.xlsx as placeholder text; the base check now refuses bytes that
        # are not what their name says, so that set fails on exactly that file and nothing else
        code, out, _ = self.check("honest")
        problems = json.loads(out)["problems"]
        self.assertEqual(code, 5)
        self.assertEqual(len(problems), 1, problems)
        self.assertTrue(problems[0].startswith("served_type_mismatch: ") and "a.xlsx: not a xlsx" in problems[0], problems)

    def test_planted_fail(self):
        for name, code in (("planted_flipped_blake3.toml", 8), ("planted_captured_short_count.toml", 5),
                           ("planted_no_terms_snapshot.toml", 5)):
            self.assertEqual(self.check(name)[0], code, name)


def write_fixtures():
    c = Case("fixtures")
    try:
        out = os.path.join(FIX, "honest_typed")  # honest/ and the planted rows stay as committed on 2026-11-29
        targets = [out]
        present = [x for x in targets if os.path.exists(x)]
        if present:  # never overwrite or delete committed fixtures; the operator moves them aside first
            sys.exit("refusing to overwrite existing fixtures; move these aside first: " + ", ".join(present))
        reg = os.path.join(out, "archive_snapshots.toml")
        rc = run("capture", "--snapshot-id", "WK0-T", "--source-id", "FX-01", "--index-url", f"{c.site.url}/index.html",
                 "--terms-url", f"{c.site.url}/terms.html", "--rights-link", "fixture rights row FX-01", "--intake",
                 os.path.join(out, "intake"), "--registry", reg, "--evidence", os.path.join(out, "evidence"),
                 "--delay", "0", "--utc", "2026-11-29T00:00:00Z", *BUDGET)[0]
        assert rc == 0, rc
        for dirpath, _, names in os.walk(out):  # no absolute local paths in committed fixtures
            for name in names:
                if name.endswith((".toml", ".jsonl", ".txt", ".blake3")):
                    fp = os.path.join(dirpath, name)
                    with open(fp, encoding="utf-8") as fh:
                        text = fh.read()
                    if ROOT in text:
                        fa.write_text_atomic(fp, text.replace(ROOT, "<repo>"))
        print("fixtures written under", FIX)
    finally:
        c.site.close()


if __name__ == "__main__":
    if "--write-fixtures" in sys.argv:
        write_fixtures()
    else:
        unittest.main(verbosity=2)
