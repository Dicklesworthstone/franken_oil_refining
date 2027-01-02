#!/usr/bin/env python3
"""BD-002 cases for scripts/archive/forl_archive.py `stores` and `dryrun` (the store designation and its dry run).

Every case runs the real tool in a subprocess against registries and store directories it builds itself; nothing is
mocked. Run:   python3 scripts/archive/test_bd_002.py
Work files go to a fresh tests/.work/bd_002/<run>/ per run (gitignored). The cases never delete or overwrite a file.

The positive dry run needs two stores on two different filesystems, because two directories on one filesystem are
correctly refused as one device. Set FORL_TEST_SECOND_FS to a writable directory on another filesystem that is not
temporary storage (an external disk, say) to run it; without it that case is skipped and says so.
"""
import json
import os
import subprocess
import sys
import time
import tomllib
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
WORK = os.path.join(ROOT, "tests", ".work", "bd_002", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.1", "--wall-min", "2"]
SECOND_FS = os.environ.get("FORL_TEST_SECOND_FS", "")
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402


def env(**extra):
    e = {k: v for k, v in os.environ.items()
         if k not in ("BIG_SCRATCH", "BUILD_SSD", "FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")}
    e.update(extra)
    return e


def run(*args, **envx):
    p = subprocess.run([sys.executable, TOOL, *args], capture_output=True, text=True, env=env(**envx))
    return p.returncode, p.stdout, p.stderr


def url(path):
    return "file://" + os.path.realpath(path)


def marked(root, sid):
    """Puts a marker into a store and gives what the registry records about it."""
    path = os.path.join(root, fa.STORE_SENTINEL)
    with open(path, "x", encoding="utf-8") as fh:
        fh.write(f"store {sid} of this case\n")
    return {"sentinel_blake3": "blake3:" + fa.b3_files([path])[path]}


def store(sid, path, device, media, offsite, owner="operator", **extra):
    return {"store_id": sid, "locator": url(path), "device_id": device, "media": media, "offsite": offsite,
            "owner_role": owner, **extra}


class Case:
    """One fresh directory holding an intake, store directories and registries; every file is created new."""
    n = 0

    def __init__(self, name):
        Case.n += 1
        self.dir = os.path.join(WORK, f"{Case.n:02d}-{name}")
        os.makedirs(self.dir)
        self.intake = os.path.join(self.dir, "intake")
        os.makedirs(self.intake)
        self.k = 0

    def path(self, name, make=True):
        p = os.path.join(self.dir, name)
        if make:
            os.makedirs(p)
        return p

    def registry(self, designation, rows=()):
        self.k += 1
        p = os.path.join(self.dir, f"registry-{self.k}.toml")
        with open(p, "x", encoding="utf-8") as fh:
            fh.write(fa.dump_registry(list(rows), designation))
        return p

    def designation(self, stores, intake=None, od=None):
        return {"open_data_03": od or {"status": "default", "decide_by": "2026-12-15", "adr": ""},
                "intake": url(intake or self.intake), "stores": stores}

    def honest(self):
        """A mounted on-site store and an off-site store that is not mounted here: valid as a designation."""
        return [store("S1", self.path("onsite"), "dev-onsite-01", "hdd", False),
                store("S2", self.path("offsite", make=False), "dev-offsite-01", "ssd", True)]

    def stores(self, designation, **envx):
        rc, out, err = run("stores", "--registry", self.registry(designation), **envx)
        return rc, json.loads(out), err


class StoreDesignation(unittest.TestCase):
    def test_honest_designation_passes(self):
        c = Case("honest")
        rc, out, err = c.stores(c.designation(c.honest()))
        self.assertEqual(rc, 0, out)
        self.assertTrue(out["designation_ok"])
        self.assertEqual([(s["store_id"], s["reachable"]) for s in out["stores"]], [("S1", True), ("S2", False)])
        self.assertIn("output blake3:", err)

    def test_output_is_reproducible(self):
        c = Case("repro")
        reg = c.registry(c.designation(c.honest()))
        o1, o2 = os.path.join(c.dir, "out1.json"), os.path.join(c.dir, "out2.json")
        self.assertEqual(run("stores", "--registry", reg, "--output", o1)[0], 0)
        self.assertEqual(run("stores", "--registry", reg, "--output", o2)[0], 0)
        with open(o1, "rb") as a, open(o2, "rb") as b:
            self.assertEqual(a.read(), b.read())

    def test_scratch_intake_refused(self):
        for var in ("BIG_SCRATCH", "BUILD_SSD"):
            c = Case(f"scratch-intake-{var}")
            rc, out, _ = c.stores(c.designation(c.honest()), **{var: c.intake})
            self.assertEqual((rc, out["code"], out["name"]), (5, 506, "scratch_store_designated"), var)
            self.assertEqual(out["fix"], {"kind": "SupplyInput", "field": "store_locator"})

    def test_temporary_intake_refused(self):
        c = Case("tmp-intake")
        rc, out, _ = c.stores(c.designation(c.honest(), intake="/tmp/forl-intake-not-created"))
        self.assertEqual((rc, out["name"]), (5, "scratch_store_designated"))

    def test_scratch_store_refused(self):
        c = Case("scratch-store")
        stores = c.honest()
        rc, out, _ = c.stores(c.designation(stores), BIG_SCRATCH=os.path.join(c.dir, "onsite"))
        self.assertEqual((rc, out["code"], out["name"]), (5, 506, "scratch_store_designated"))
        self.assertIn("store S1", out["problems"][0]["detail"])

    def test_insufficient_designations_refused(self):
        def variant(name, mutate):
            c = Case(name)
            stores = c.honest()
            mutate(stores)
            return c.stores(c.designation(stores))

        cases = {
            "single store": lambda s: s.pop(),
            "no store": lambda s: s.clear(),
            "same device": lambda s: s[1].update(device_id="dev-onsite-01"),
            "same medium": lambda s: s[1].update(media="HDD"),
            "no off-site copy": lambda s: s[1].update(offsite=False),
            "not operator-owned": lambda s: s[1].update(owner_role="vendor"),
        }
        for name, mutate in cases.items():
            rc, out, _ = variant(name.replace(" ", "-"), mutate)
            self.assertEqual((rc, out["code"], out["name"]), (5, 506, "store_designation_insufficient"), name)
            self.assertFalse(out["designation_ok"], name)

    def test_two_folders_on_one_filesystem_are_one_device(self):
        c = Case("same-fs")
        stores = [store("S1", c.path("a"), "dev-a", "hdd", False), store("S2", c.path("b"), "dev-b", "ssd", True)]
        rc, out, _ = c.stores(c.designation(stores))
        self.assertEqual((rc, out["name"]), (5, "store_designation_insufficient"))
        self.assertTrue(any("one filesystem" in p["detail"] for p in out["problems"]), out["problems"])

    def test_malformed_designation_rejected(self):
        c = Case("malformed")
        good = c.honest()
        bad = {
            "no table": None,
            "unknown status": c.designation(good, od={"status": "pending", "decide_by": "2026-12-15"}),
            "default without date": c.designation(good, od={"status": "default"}),
            "ruled without adr": c.designation(good, od={"status": "ruled", "decide_by": "2026-12-15", "adr": ""}),
            "intake not a file locator": {**c.designation(good), "intake": "s3://bucket/intake"},
            "store missing offsite": c.designation([{k: v for k, v in good[0].items() if k != "offsite"}, good[1]]),
            "unknown store key": c.designation([{**good[0], "colour": "blue"}, good[1]]),
            "store locator not a file locator": c.designation([good[0], {**good[1], "locator": "s3://bucket/forl"}]),
            "duplicate store id": c.designation([good[0], {**good[1], "store_id": "S1"}]),
        }
        for name, d in bad.items():
            reg = os.path.join(c.dir, f"bad-{name.replace(' ', '-')}.toml")
            with open(reg, "x", encoding="utf-8") as fh:
                fh.write(fa.dump_registry([], d))
            rc, out, _ = run("stores", "--registry", reg)
            res = json.loads(out)
            self.assertEqual((rc, res["code"], res["name"]), (5, 902, "registry_load_rejected"), name)

    def test_unparseable_registry_rejected(self):
        c = Case("unparseable")
        reg = os.path.join(c.dir, "broken.toml")
        with open(reg, "x", encoding="utf-8") as fh:
            fh.write("[designation\n")
        rc, out, _ = run("stores", "--registry", reg)
        self.assertEqual((rc, json.loads(out)["code"]), (5, 902))

    def test_sentinel_checked_when_mounted(self):
        c = Case("sentinel")
        stores = c.honest()
        with open(os.path.join(c.dir, "onsite", fa.STORE_SENTINEL), "x", encoding="utf-8") as fh:
            fh.write("store S1, device dev-onsite-01\n")
        right = fa.b3_files([os.path.join(c.dir, "onsite", fa.STORE_SENTINEL)])
        right = next(iter(right.values()))
        stores[0]["sentinel_blake3"] = "blake3:" + right
        rc, out, _ = c.stores(c.designation(stores))
        self.assertEqual((rc, out["stores"][0]["sentinel"]), (0, "match"))
        stores[0]["sentinel_blake3"] = "0" * 64
        rc, out, _ = c.stores(c.designation(stores))
        self.assertEqual((rc, out["code"], out["name"], out["stores"][0]["sentinel"]),
                         (8, 505, "digest_mismatch", "mismatch"))

    def test_designation_survives_a_registry_rewrite(self):
        """A capture or merge rewrites the registry from its rows; the [designation] table must come through as is."""
        c = Case("survives-merge")
        d = c.designation(c.honest())
        row = {"snapshot_id": "WK0-T1", "source_ids": ["FX-01"], "url": "https://example.invalid/", "status": "Partial",
               "missing": ["index:fixture"], "manifest": fa.manifest_digest([]), "files": [],
               "parts": [{"part": "FX-01", "manifest": fa.manifest_digest([]), "terms_snapshot": "", "status": "Partial"}]}
        main = c.registry(d, [row])
        side = c.registry(None, [{**row, "snapshot_id": "WK0-T2"}])
        rc, out, err = run("merge", "--source", side, "--registry", main)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(fa.load_designation(main), d)
        self.assertEqual(sorted(r["snapshot_id"] for r in fa.load_registry(main)), ["WK0-T1", "WK0-T2"])
        self.assertEqual(run("stores", "--registry", main)[0], 0)


class DryRun(unittest.TestCase):
    def small(self, c):
        p = os.path.join(c.dir, "dryrun-input.txt")
        with open(p, "x", encoding="utf-8") as fh:
            fh.write("FORL BD-002 dry run: one small file.\n")
        return p

    def test_budget_undeclared(self):
        c = Case("dry-budget")
        reg = c.registry(c.designation(c.honest()))
        rc, out, _ = run("dryrun", "--registry", reg, "--file", self.small(c))
        self.assertEqual((rc, json.loads(out)["code"]), (2, 919))
        self.assertFalse(os.path.exists(os.path.join(c.dir, "onsite", "forl-dryrun")))

    def test_refuses_before_copying_when_designation_fails(self):
        c = Case("dry-bad-designation")
        stores = [store("S1", c.path("a"), "dev-a", "hdd", False), store("S2", c.path("b"), "dev-b", "ssd", True)]
        rc, out, _ = run("dryrun", "--registry", c.registry(c.designation(stores)), "--file", self.small(c), *BUDGET)
        self.assertEqual((rc, json.loads(out)["name"]), (5, "store_designation_insufficient"))
        self.assertFalse(os.path.exists(os.path.join(c.dir, "a", "forl-dryrun")))

    def test_unmounted_store_refused(self):
        c = Case("dry-unmounted")
        rc, out, _ = run("dryrun", "--registry", c.registry(c.designation(c.honest())), "--file", self.small(c),
                         *BUDGET)
        res = json.loads(out)
        self.assertEqual((rc, res["code"], res["name"], res["stores"]), (5, 506, "store_unreachable", ["S2"]))
        self.assertFalse(os.path.exists(os.path.join(c.dir, "onsite", "forl-dryrun")))

    @unittest.skipUnless(SECOND_FS, "FORL_TEST_SECOND_FS is not set: no second filesystem for the positive dry run")
    def test_two_filesystems_copy_and_rehash_equal(self):
        c = Case("dry-two-fs")
        remote = os.path.join(SECOND_FS, "forl-bd002-test", os.path.basename(WORK), os.path.basename(c.dir))
        os.makedirs(remote)
        self.assertNotEqual(os.stat(remote).st_dev, os.stat(c.dir).st_dev, "FORL_TEST_SECOND_FS is on this filesystem")
        stores = [store("S1", c.path("onsite"), "dev-onsite-01", "hdd", False),
                  store("S2", remote, "dev-offsite-01", "ssd", True)]
        src = self.small(c)

        # Two folders on two disks prove nothing yet: one may be left over from a mount that is gone.
        stores[0].update(marked(os.path.join(c.dir, "onsite"), "S1"))
        for extra in ({}, {"sentinel_blake3": "0" * 64}):
            rc, out, _ = run("dryrun", "--registry", c.registry(c.designation([stores[0], {**stores[1], **extra}])), "--file", src, *BUDGET)
            res = json.loads(out)
            self.assertEqual((rc, res["name"]), (8, "digest_mismatch") if extra else (5, "store_unreachable"), out)
            self.assertFalse(os.path.exists(os.path.join(remote, "forl-dryrun")))
        stores[1].update(marked(remote, "S2"))
        reg = c.registry(c.designation(stores))
        rc, out, err = run("dryrun", "--registry", reg, "--file", src, *BUDGET)
        res = json.loads(out)
        self.assertEqual(rc, 0, out + err)
        want = next(iter(fa.b3_files([src]).values()))
        self.assertEqual([(s["store_id"], s["action"], s["blake3"], s["equal"]) for s in res["stores"]],
                         [("S1", "written", want, True), ("S2", "written", want, True)])
        for root in (os.path.join(c.dir, "onsite"), remote):
            with open(os.path.join(root, "forl-dryrun", want), "rb") as fh, open(src, "rb") as orig:
                self.assertEqual(fh.read(), orig.read())
        rc, out, _ = run("dryrun", "--registry", reg, "--file", src, *BUDGET)  # a rerun re-hashes, never rewrites
        self.assertEqual((rc, [s["action"] for s in json.loads(out)["stores"]]), (0, ["present", "present"]))

        # A planted wrong copy in a fresh store is reported and left untouched.
        c2 = Case("dry-two-fs-planted")
        remote2 = os.path.join(SECOND_FS, "forl-bd002-test", os.path.basename(WORK), os.path.basename(c2.dir))
        os.makedirs(os.path.join(remote2, "forl-dryrun"))
        planted = os.path.join(remote2, "forl-dryrun", want)
        with open(planted, "x", encoding="utf-8") as fh:
            fh.write("not the dry-run file\n")
        stores2 = [store("S1", c2.path("onsite"), "dev-onsite-01", "hdd", False),
                   store("S2", remote2, "dev-offsite-01", "ssd", True, **marked(remote2, "S2"))]
        stores2[0].update(marked(os.path.join(c2.dir, "onsite"), "S1"))
        rc, out, _ = run("dryrun", "--registry", c2.registry(c2.designation(stores2)), "--file", src, *BUDGET)
        res = json.loads(out)
        self.assertEqual((rc, res["code"], res["name"]), (8, 505, "digest_mismatch"))
        self.assertEqual([s["equal"] for s in res["stores"]], [True, False])
        with open(planted, encoding="utf-8") as fh:
            self.assertEqual(fh.read(), "not the dry-run file\n")


class RowRules(unittest.TestCase):
    """The rows that `forl-registry`'s parser is held to as well (xtask/tests/bd_032.rs, archive_row_rules): one record names the bytes
    and the verdict, and each side judges the same bytes."""

    # A row may name a store of its own, which stands on the machine that captured it. The rows are judged here, not the stores.
    @mock.patch.object(fa, "valid_intake", lambda path, create: os.path.realpath(path))
    def test_published_rows_have_the_recorded_verdict(self):
        with open(os.path.join(ROOT, "tests", "fixtures", "bd_032", "bd002_crosscheck.jsonl"), encoding="utf-8") as fh:
            head, *records = [json.loads(line) for line in fh]
        self.assertEqual(head["checker_blake3"], "blake3:" + fa.b3_files([TOOL])[TOOL])
        self.assertEqual(len(records), 5)
        for record in records:
            path = os.path.join(ROOT, record["fixture"])
            self.assertEqual(record["fixture_blake3"], "blake3:" + fa.b3_files([path])[path])
            with open(path, "rb") as fh:
                rows = tomllib.load(fh)["snapshot"]
            ids = [row["snapshot_id"] for row in rows]
            seen = []
            for row in rows:
                found = fa.inspect_snapshot(row, Case("rows").intake, duplicate=ids.count(row["snapshot_id"]) > 1)["problems"]
                seen.append({"snapshot_id": row["snapshot_id"], "problems_902": [p for p in found if p.startswith("902 ")]})
            self.assertEqual(seen, record["rows"], record["fixture"])


if __name__ == "__main__":
    os.makedirs(WORK)
    unittest.main(verbosity=2)
