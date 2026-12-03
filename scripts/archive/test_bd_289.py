#!/usr/bin/env python3
"""BD-289's "durable copies evidence check": scripts/archive/forl_archive.py `copy` (the WK0 captures copied into the
counted durable stores and re-hashed there).

Every case runs the real tool in a subprocess on real bytes: a ten-row registry, a content-addressed intake and two
stores on two filesystems, all built here. Nothing is mocked. Run:   python3 scripts/archive/test_bd_289.py
Work files go to a fresh tests/.work/bd_289/<run>/ (gitignored). The cases never delete a file: a "missing" store
object is renamed away, and a planted byte is written in place.

BD-002's designation check refuses two counted stores on one filesystem, so the second store needs its own. On macOS
the module mounts a small HFS+ sparse image (no root needed) for it, with ownership honoured (`-owners on`; macOS
mounts a user-attached image with ownership ignored by default), and a second image mounted with ownership ignored
(`noowners`) as the planted store that cannot hold the quarantine boundary; both are detached at the end. Elsewhere,
set FORL_BD289_SECOND_FS to a directory on another filesystem (the `noowners` case is then skipped, and says so).
With FORL_BD289_CONTROLS=FILE the run writes the planted and honest results as JSON (scripts/e2e/
bd_289_durable_copies.sh does this).

What green does not prove: a second identity is never run here, so the quarantine isolation is shown by the modes,
owner, mount options and ACLs the boundary rests on, not by a denied read from another account. The real stores,
the off-site medium and the second-machine re-hash (BD-038) are outside these cases.
"""
import json
import os
import signal
import stat
import subprocess
import sys
import time
import tomllib
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "scripts", "archive", "forl_archive.py")
WORK = os.path.join(ROOT, "tests", ".work", "bd_289", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
BUDGET = ["--cores", "1", "--mem-gb", "0.5", "--wall-min", "5"]
UTC = "2026-12-03T12:00:00Z"
FIXTURE_ID = "forl-bd038-fixture-verifier"  # the identifier BD-038's tests declare; pinned on both sides
FIXTURE_DIGEST = "blake3:ca71b7b872281dce471c771625d4de5dbade978a0bab6804767e6c756d2a82ce"
sys.path.insert(0, os.path.dirname(TOOL))
import forl_archive as fa  # noqa: E402

SOURCES = {1: ["EPA-21", "EPA-22"], 2: ["EPA-11"], 3: ["EPA-15"], 4: ["EPA-17"], 5: ["GEO-02", "EIA-25"],
           6: ["FED-14"], 7: ["FED-31"], 8: ["ST-01"], 9: ["CA-03", "CA-26", "ASY-12", "ASY-15"], 10: ["FED-25"]}
RESULTS = {"planted": [], "honest": None}
MOUNTS = {}  # name -> mount point
SECOND_FS = None


def env(**extra):
    e = {k: v for k, v in os.environ.items()
         if k not in ("BIG_SCRATCH", "BUILD_SSD", "FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")}
    e.update(extra)
    return e


def mount_image(name, *opts):
    """Create and attach a small HFS+ sparse image at WORK/<name>; return the mount point."""
    img, mnt = os.path.join(WORK, f"{name}.sparseimage"), os.path.join(WORK, name)
    os.makedirs(mnt)
    subprocess.run(["hdiutil", "create", "-quiet", "-size", "512m", "-fs", "HFS+", "-volname", name, "-type", "SPARSE",
                    img[:-len(".sparseimage")]], check=True, capture_output=True)
    subprocess.run(["hdiutil", "attach", "-quiet", "-nobrowse", *opts, "-mountpoint", mnt, img], check=True,
                   capture_output=True)
    MOUNTS[name] = mnt
    return mnt


def setUpModule():
    global SECOND_FS
    os.makedirs(WORK)
    with open(os.path.join(WORK, "machine-id.txt"), "w") as fh:
        fh.write(FIXTURE_ID + "\n")
    if sys.platform == "darwin":
        SECOND_FS = mount_image("fs-b", "-owners", "on")  # macOS mounts a user image with ownership ignored by default
        mount_image("fs-noowners", "-owners", "off")
    else:
        SECOND_FS = os.environ.get("FORL_BD289_SECOND_FS")
        if not SECOND_FS or os.stat(SECOND_FS).st_dev == os.stat(WORK).st_dev:
            raise RuntimeError("set FORL_BD289_SECOND_FS to a directory on a filesystem other than the work "
                               "directory's: two counted stores on one filesystem are refused by design")
        SECOND_FS = os.path.join(SECOND_FS, os.path.basename(WORK))
        os.makedirs(SECOND_FS)


def tearDownModule():
    for mnt in MOUNTS.values():
        subprocess.run(["hdiutil", "detach", "-quiet", mnt], capture_output=True)
    out = os.environ.get("FORL_BD289_CONTROLS")
    if out:
        os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
        with open(out, "w") as fh:
            json.dump(RESULTS, fh, sort_keys=True, indent=1)


class Case:
    """One fresh directory: an intake, two empty stores on two filesystems, and ten honest rows to edit."""
    n = 0

    def __init__(self, name, big=None):
        Case.n += 1
        self.name = name
        self.dir = os.path.join(WORK, f"{Case.n:02d}-{name}")
        self.intake = os.path.join(self.dir, "intake")
        os.makedirs(self.intake)
        self.a = os.path.join(self.dir, "store-a")
        self.b = os.path.join(SECOND_FS, f"{Case.n:02d}-{name}", "store-b")
        os.makedirs(self.a)
        os.makedirs(self.b)
        self.registry = os.path.join(self.dir, "registries", "archive_snapshots.toml")
        self.log = os.path.join(self.dir, "evidence", "copies.jsonl")
        self.receipts = os.path.join(self.dir, "evidence")
        self.designation = {
            "open_data_03": {"status": "default", "decide_by": "2026-12-15", "adr": ""},
            "intake": "file://" + os.path.realpath(self.intake),
            "stores": [self.store("store-a", self.a, "disk-a", "hdd", False),
                       self.store("store-b", self.b, "disk-b", "ssd", True)]}
        self.big = big
        self.rows = [self.row(n) for n in range(1, 11)]

    @staticmethod
    def store(sid, path, device, media, offsite):
        return {"store_id": sid, "locator": "file://" + os.path.realpath(path), "device_id": device, "media": media,
                "offsite": offsite, "owner_role": "operator"}

    def put(self, data, intake=None):
        return fa.store(intake or self.intake, data)

    def file(self, sid, part, i, intake=None):
        data = (f"FORL BD-289 fixture {sid} {part} file {i}\n" * (i + 3)).encode()
        path = f"example.invalid/{sid.lower()}/{part.lower().replace(':', '-')}/f{i}.bin"
        return {"path": path, "byte_len": len(data), "blake3": self.put(data, intake), "part": part}

    def row(self, n):
        sid = f"WK0-{n:02d}"
        parts = SOURCES[n]
        files = [self.file(sid, p, i) for p in parts for i in range(2)]
        if self.big and sid == "WK0-10":  # one large object, sorted first, for the interrupted copy
            data = os.urandom(self.big)
            files.append({"path": "example.invalid/a-big.bin", "byte_len": len(data), "blake3": self.put(data),
                          "part": parts[0]})
        terms = "blake3:" + self.put(f"{sid} terms page\n".encode())
        r = {"snapshot_id": sid, "source_ids": parts, "url": f"https://example.invalid/{sid.lower()}/",
             "retrieved_utc": "2026-11-30T03:00:00Z", "status": "Captured", "missing": [], "index_kind": "explicit",
             "terms_url": f"https://example.invalid/{sid.lower()}/terms", "terms_snapshot": terms,
             "rights_link": "Appendix I " + ", ".join(f"SRC:{p}" for p in parts),
             "intake": "file://" + os.path.realpath(self.intake), "stores": [],
             "files": files, "parts": [{"part": p, "terms_snapshot": terms, "status": "Captured", "missing": []}
                                       for p in parts]}
        return self.seal(r)

    def seal(self, r):
        r["index_snapshot"] = "blake3:" + self.put(json.dumps(
            {"objects": [{"url": "https://" + f["path"]} for f in r["files"]]}, sort_keys=True).encode())
        r["index_count"] = len(r["files"])
        r["file_count"] = len(r["files"])
        r["byte_total"] = sum(f["byte_len"] for f in r["files"])
        r["manifest"] = fa.manifest_digest(r["files"])
        for p in r["parts"]:
            pf = [f for f in r["files"] if f["part"] == p["part"]]
            p["manifest"] = r["manifest"] if len(pf) == len(r["files"]) else fa.manifest_digest(pf)
        return r

    def get(self, sid):
        return next(r for r in self.rows if r["snapshot_id"] == sid)

    def quarantine_part(self, sid="WK0-02", name="local:EIP-FOIA-RY2024"):
        """Add a quarantine-only part held in its own intake (WK0-02's FOIA set; FE-37)."""
        q = os.path.join(self.dir, "quarantine-intake")
        os.makedirs(q, exist_ok=True)
        r = self.get(sid)
        terms = "blake3:" + self.put(b"FOIA terms: tu\n", q)
        r["files"] += [self.file(sid, name, i, intake=q) for i in range(2)]
        r["parts"].append({"part": name, "terms_snapshot": terms, "status": "Captured", "missing": [],
                           "intake": "file://" + os.path.realpath(q), "quarantine": True})
        return self.seal(r)

    def quarantine_row(self, sid="WK0-08"):
        """Rebuild a row whose every object is quarantine-only, in its own intake (WK0-08, ST-01; FE-37)."""
        q = os.path.join(self.dir, "quarantine-intake")
        os.makedirs(q, exist_ok=True)
        main, self.intake = self.intake, q
        n = int(sid[-2:])
        r = self.row(n)
        self.intake = main
        r["quarantine"] = True
        self.rows[n - 1] = r
        return r

    def write(self, rows=None):
        os.makedirs(os.path.dirname(self.registry), exist_ok=True)
        with open(self.registry, "w") as fh:
            fh.write(fa.dump_registry(self.rows if rows is None else rows, self.designation))

    def run(self, *extra, environ=None, budget=True, machine=True, rehash=False):
        args = [sys.executable, TOOL, "copy", "--registry", self.registry, "--log", self.log,
                "--receipts", self.receipts, "--output", os.path.join(self.dir, f"out-{time.time_ns()}.json"),
                "--utc", UTC]
        if machine:
            args += ["--machine-id-source", "file:" + os.path.join(WORK, "machine-id.txt")]
        if rehash:
            args.append("--rehash-only")
        p = subprocess.run(args + (BUDGET if budget else []) + list(extra), capture_output=True, text=True,
                           env=environ or env())
        try:
            out = json.loads(p.stdout)
        except json.JSONDecodeError:
            out = {"stdout": p.stdout}
        out["_stderr"] = p.stderr
        return p.returncode, out

    def rows_now(self):
        with open(self.registry, "rb") as fh:
            return {r["snapshot_id"]: r for r in tomllib.load(fh)["snapshot"]}

    def obj(self, store, hexd, q=False):
        return fa.blob_path(os.path.join(store, "quarantine") if q else store, hexd)

    def objects_in(self, store):
        out = []
        for d, _, fs in os.walk(store):
            out += [os.path.join(d, f) for f in fs if ".staging" not in d]
        return out


def read_bytes(path):
    with open(path, "rb") as fh:
        return fh.read()


def read_text(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def read_json(path):
    return json.loads(read_text(path))


def read_lines(path):
    return [json.loads(x) for x in read_text(path).splitlines()]


def planted(case, rc, out, expect_exit, needle):
    ok = rc == expect_exit and any(needle in p for p in out.get("problems", []) + [json.dumps(out)])
    RESULTS["planted"].append({"case": case, "exit": rc, "refused": rc != 0, "named": ok})
    return ok


def flip_byte(path):
    os.chmod(path, 0o644)
    with open(path, "r+b") as fh:
        b = fh.read(1)
        fh.seek(0)
        fh.write(bytes([b[0] ^ 1]))
    os.chmod(path, 0o444)


class Honest(unittest.TestCase):
    def test_ten_rows_copy_into_two_stores_and_rehash_equal(self):
        c = Case("honest")
        c.write()
        before = read_bytes(c.registry)
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        rows = c.rows_now()
        for r in c.rows:
            self.assertEqual(rows[r["snapshot_id"]]["stores"], ["store-a", "store-b"])
            for f in r["files"]:
                for s in (c.a, c.b):
                    p = c.obj(s, f["blake3"])
                    self.assertEqual(fa.b3_files([p])[p], f["blake3"])
                    self.assertEqual(os.path.getsize(p), f["byte_len"])
                    self.assertEqual(stat.S_IMODE(os.stat(p).st_mode), 0o444)
            for s in (c.a, c.b):  # the metadata objects travel with the row
                for k in ("terms_snapshot", "index_snapshot"):
                    self.assertTrue(os.path.isfile(c.obj(s, r[k][7:])), (s, k))
        # only `stores` changed: every other field of every row, and the designation, parse back identical
        old = tomllib.loads(before.decode())
        new = tomllib.loads(read_text(c.registry))
        self.assertEqual(old["designation"], new["designation"])
        for o, n in zip(old["snapshot"], new["snapshot"]):
            self.assertEqual({k: v for k, v in o.items() if k != "stores"}, {k: v for k, v in n.items() if k != "stores"})
        changed = [ln for ln in new_lines(before, c.registry)]
        self.assertTrue(changed and all(ln.startswith("stores = ") for ln in changed), changed)
        # one archive-profile line per row and store, and one receipt per store
        lines = read_lines(c.log)
        self.assertEqual(len(lines), 20)
        for ln in lines:
            self.assertEqual(ln["http_status"], "n/a")
            self.assertEqual(ln["manifest_rehashed"], ln["manifest_committed"])
            self.assertTrue(ln["counted"] and ln["store_locator"].startswith("file://"))
        for s in ("store-a", "store-b"):
            rec = read_json(os.path.join(c.receipts, f"receipt_{s}.json"))
            self.assertEqual(rec["machine_identity"], FIXTURE_DIGEST)
            self.assertEqual(len(rec["rows"]), 10)
            self.assertTrue(all(x["counted"] and x["rehash"] == "equal" for x in rec["rows"]))
            path = os.path.join(c.receipts, f"receipt_{s}.json")
            self.assertEqual(out["receipts"][path], "blake3:" + fa.b3_files([path])[path])
        RESULTS["honest"] = {"exit": rc, "counted": out["counted"], "copy_ok": out["copy_ok"]}

    def test_rerun_is_idempotent_and_a_renamed_store_keeps_every_digest(self):
        c = Case("idempotent")
        c.write()
        self.assertEqual(c.run()[0], 0)
        f = c.rows[0]["files"][0]
        p = c.obj(c.a, f["blake3"])
        ino, mtime = os.stat(p).st_ino, os.stat(p).st_mtime_ns
        reg = read_bytes(c.registry)
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        self.assertFalse(out["registry_written"])
        self.assertEqual(read_bytes(c.registry), reg)  # no duplicate locator
        self.assertTrue(all(set(r["actions"]) == {"present"} for r in out["rows"]), out["rows"][0]["actions"])
        self.assertEqual((os.stat(p).st_ino, os.stat(p).st_mtime_ns), (ino, mtime))  # nothing rewritten
        # metamorphic: renaming a store directory changes no file digest
        moved = c.a + "-renamed"
        os.rename(c.a, moved)
        c.designation["stores"][0] = c.store("store-a", moved, "disk-a", "hdd", False)
        with open(c.registry, "rb") as fh:
            rows = tomllib.load(fh)["snapshot"]
        c.write(rows)
        rc, again = c.run(rehash=True)
        self.assertEqual(rc, 0, again)
        first = {(x["snapshot_id"], x["store_id"]): x["manifest_rehashed"] for x in out["rows"]}
        self.assertEqual({(x["snapshot_id"], x["store_id"]): x["manifest_rehashed"] for x in again["rows"]}, first)

    def test_source_gone_row_copies_its_metadata_record_and_no_substitute(self):
        c = Case("source-gone")
        r = c.get("WK0-07")
        attempts = "blake3:" + c.put(b'{"mirror_tried": "https://mirror.example.invalid/wk0-07/", "status": 404}\n')
        r.update(status="SourceGone", last_seen="2026-11-01", missing=["https://" + f["path"] for f in r["files"]],
                 mirror_attempts=attempts, files=[])
        r["parts"][0].update(status="SourceGone", missing=r["missing"])
        r.pop("index_snapshot")
        c.seal(r)
        c.write()
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        now = c.rows_now()["WK0-07"]
        self.assertEqual(now["status"], "SourceGone")
        self.assertEqual(now["files"], [])
        for s in (c.a, c.b):
            self.assertTrue(os.path.isfile(c.obj(s, attempts[7:])))  # the mirror-attempt log
            self.assertTrue(os.path.isfile(c.obj(s, r["terms_snapshot"][7:])))
        held = {os.path.basename(p) for p in c.objects_in(c.a)}
        expected = {f["blake3"] for x in c.rows for f in x["files"]} | {
            h for x in c.rows for k, v in x.items() if k not in ("files", "parts", "manifest")
            for h in fa._digests_in(v) if os.path.isfile(fa.blob_path(c.intake, h))}
        self.assertEqual(held, expected)  # nothing but the registered objects: no substitute

    def test_source_gone_mirror_bytes_are_copied_with_their_provenance(self):
        c = Case("mirror")
        r = c.get("WK0-07")
        r.update(status="SourceGone", last_seen="2026-11-01", mirror="https://mirror.example.invalid/wk0-07/")
        r["parts"][0].update(status="SourceGone", mirror=r["mirror"])
        c.seal(r)
        c.write()
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        self.assertEqual(c.rows_now()["WK0-07"]["mirror"], r["mirror"])
        for f in r["files"]:
            for s in (c.a, c.b):
                self.assertTrue(os.path.isfile(c.obj(s, f["blake3"])))

    def test_partial_row_copies_the_present_files_and_keeps_missing(self):
        c = Case("partial")
        r = c.get("WK0-04")
        gone = r["files"].pop()
        r.update(status="Partial", missing=["https://" + gone["path"]])
        r["parts"][0].update(status="Partial", missing=r["missing"])
        c.seal(r)
        r["index_count"] += 1
        c.write()
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        now = c.rows_now()["WK0-04"]
        self.assertEqual((now["status"], now["missing"]), ("Partial", r["missing"]))
        self.assertEqual(now["stores"], ["store-a", "store-b"])
        self.assertFalse(os.path.exists(c.obj(c.a, gone["blake3"])))

    def test_multi_part_row_copies_both_parts(self):
        c = Case("multi-part")
        c.write()
        rc, out = c.run("--snapshot-id", "WK0-05")
        self.assertEqual(rc, 0, out)
        r = c.get("WK0-05")
        self.assertEqual({f["part"] for f in r["files"]}, {"GEO-02", "EIA-25"})
        for f in r["files"]:
            self.assertTrue(os.path.isfile(c.obj(c.b, f["blake3"])))
        self.assertEqual(c.rows_now()["WK0-05"]["stores"], ["store-a", "store-b"])
        self.assertEqual(c.rows_now()["WK0-04"]["stores"], [])  # rows not asked for are untouched

    def test_quarantine_parts_land_in_an_owner_only_subtree(self):
        c = Case("quarantine")
        c.quarantine_part()
        q = c.quarantine_row()
        c.write()
        rc, out = c.run()
        self.assertEqual(rc, 0, out)
        r = c.get("WK0-02")
        for s in (c.a, c.b):
            qd = os.path.join(s, "quarantine")
            st = os.stat(qd)
            self.assertEqual((stat.S_IMODE(st.st_mode), st.st_uid), (0o700, os.geteuid()))
            self.assertEqual(fa._extended_acl(qd), [])
            self.assertNotIn("noowners", fa._mount_options(qd))
            for f in r["files"]:
                inq = f["part"] == "local:EIP-FOIA-RY2024"
                self.assertTrue(os.path.isfile(c.obj(s, f["blake3"], q=inq)), f["path"])
                self.assertFalse(os.path.exists(c.obj(s, f["blake3"], q=not inq)), f["path"])
                if inq:
                    self.assertEqual(stat.S_IMODE(os.stat(c.obj(s, f["blake3"], q=True)).st_mode), 0o400)
            for f in q["files"]:  # a quarantine row: every object in the subtree, none outside it
                self.assertTrue(os.path.isfile(c.obj(s, f["blake3"], q=True)))
                self.assertFalse(os.path.exists(c.obj(s, f["blake3"])))
        self.assertEqual(out["quarantine_boundary"], {"store-a": "enforced", "store-b": "enforced"})


class Planted(unittest.TestCase):
    def test_flipped_byte_in_store_b_is_named(self):
        c = Case("flipped-byte")
        c.write()
        self.assertEqual(c.run()[0], 0)
        f = sorted(c.get("WK0-06")["files"], key=lambda f: f["path"])[1]
        flip_byte(c.obj(c.b, f["blake3"]))
        rc, out = c.run(rehash=True)
        self.assertTrue(planted("flipped byte in store B", rc, out, 8, f"store store-b, snapshot WK0-06"), out)
        msg = next(p for p in out["problems"] if "505" in p)
        self.assertIn(f["path"], msg)
        self.assertEqual(out["code"], 505)

    def test_flipped_byte_in_a_part_names_the_part(self):
        c = Case("flipped-part")
        c.write()
        self.assertEqual(c.run()[0], 0)
        f = next(f for f in c.get("WK0-05")["files"] if f["part"] == "EIA-25")
        flip_byte(c.obj(c.a, f["blake3"]))
        rc, out = c.run(rehash=True)
        self.assertTrue(planted("flipped byte in part EIA-25", rc, out, 8, "(part EIA-25)"), out)

    def test_missing_file_in_store_a_is_named(self):
        c = Case("missing-file")
        c.write()
        self.assertEqual(c.run()[0], 0)
        f = c.get("WK0-03")["files"][0]
        p = c.obj(c.a, f["blake3"])
        os.rename(p, p + ".moved-away")
        rc, out = c.run(rehash=True)
        self.assertTrue(planted("missing file in store A", rc, out, 5, f"first {f['path']}"), out)

    def test_intake_corruption_refuses_the_row_before_any_copy(self):
        c = Case("intake-corruption")
        c.write()
        f = c.get("WK0-09")["files"][0]
        flip_byte(fa.blob_path(c.intake, f["blake3"]))
        rc, out = c.run()
        self.assertTrue(planted("intake byte flipped", rc, out, 8, "WK0-09 intake: 505 digest_mismatch"), out)
        held = {os.path.basename(p) for s in (c.a, c.b) for p in c.objects_in(s)}
        self.assertFalse({x["blake3"] for x in c.get("WK0-09")["files"]} & held)  # nothing of the row copied
        self.assertEqual(c.rows_now()["WK0-09"]["stores"], [])
        self.assertEqual(c.rows_now()["WK0-08"]["stores"], ["store-a", "store-b"])
        line = next(x for x in read_lines(c.log) if x["snapshot_id"] == "WK0-09")
        self.assertEqual(line["route_to"], "BD-012")

    def test_scratch_stores_are_refused_by_name(self):
        for var in ("BIG_SCRATCH", "BUILD_SSD"):
            c = Case(f"scratch-{var.lower()}")
            c.write()
            before = read_bytes(c.registry)
            rc, out = c.run(environ=env(**{var: c.a}))
            self.assertTrue(planted(f"store under ${var}", rc, out, 5, "scratch_store_designated"), out)
            self.assertIn("store-a", json.dumps(out["problems"]))
            self.assertEqual(c.objects_in(c.a) + c.objects_in(c.b), [])
            self.assertEqual(read_bytes(c.registry), before)

    def test_insufficient_designations_are_refused(self):
        cases = {
            "single store": lambda d: d["stores"].pop(),
            "same medium": lambda d: d["stores"][1].update(media="hdd"),
            "both on site": lambda d: d["stores"][1].update(offsite=False),
            "not operator-owned": lambda d: d["stores"][1].update(owner_role="vendor"),
        }
        for label, edit in cases.items():
            c = Case(label.replace(" ", "-"))
            edit(c.designation)
            c.write()
            rc, out = c.run()
            self.assertTrue(planted(label, rc, out, 5, "store_designation_insufficient"), (label, out))
            self.assertEqual(c.objects_in(c.a) + c.objects_in(c.b), [])
        c = Case("one-filesystem")
        other = os.path.join(c.dir, "store-b-same-fs")
        os.makedirs(other)
        c.designation["stores"][1] = c.store("store-b", other, "disk-b", "ssd", True)
        c.write()
        rc, out = c.run()
        self.assertTrue(planted("two stores on one filesystem", rc, out, 5, "mounted on one filesystem"), out)

    def test_an_existing_object_with_other_bytes_is_never_overwritten(self):
        c = Case("existing-differs")
        c.write()
        f = c.get("WK0-01")["files"][0]
        p = c.obj(c.b, f["blake3"])
        os.makedirs(os.path.dirname(p))
        with open(p, "wb") as fh:
            fh.write(b"not the archived bytes\n")
        rc, out = c.run()
        self.assertTrue(planted("store object with other bytes", rc, out, 8, "never overwritten"), out)
        self.assertEqual(read_bytes(p), b"not the archived bytes\n")
        self.assertEqual(c.rows_now()["WK0-01"]["stores"], ["store-a"])  # store A's copy still counts

    def test_interrupted_copy_leaves_only_staging_and_the_rerun_completes(self):
        c = Case("interrupted", big=256 << 20)
        c.write()
        big = next(f for f in c.get("WK0-10")["files"] if f["path"].endswith("a-big.bin"))
        other = c.get("WK0-06")["files"][0]  # a pre-existing corrupt final object in store B, not a staging file
        pb = c.obj(c.b, other["blake3"])
        os.makedirs(os.path.dirname(pb))
        with open(pb, "wb") as fh:
            fh.write(b"corrupt\n")
        args = [sys.executable, TOOL, "copy", "--registry", c.registry, "--machine-id-source",
                "file:" + os.path.join(WORK, "machine-id.txt"), "--log", c.log, *BUDGET]
        proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env())
        staging = os.path.join(c.a, ".staging")
        caught = False
        deadline = time.time() + 120
        while time.time() < deadline and proc.poll() is None:
            names = os.listdir(staging) if os.path.isdir(staging) else []
            if any(n.startswith(big["blake3"]) and os.path.getsize(os.path.join(staging, n)) > 0 for n in names):
                os.kill(proc.pid, signal.SIGKILL)
                caught = True
                break
            time.sleep(0.0005)
        proc.wait()
        self.assertTrue(caught, "the copy finished before it could be interrupted; raise the object size")
        self.assertFalse(os.path.exists(c.obj(c.a, big["blake3"])))  # no final name for the interrupted object
        self.assertTrue(os.listdir(staging))
        self.assertEqual(c.rows_now()["WK0-10"]["stores"], [])
        rc, out = c.run()
        self.assertTrue(planted("pre-existing corrupt final object", rc, out, 8, "never overwritten"), out)
        p = c.obj(c.a, big["blake3"])
        self.assertEqual(fa.b3_files([p])[p], big["blake3"])
        self.assertEqual(read_bytes(pb), b"corrupt\n")
        self.assertTrue(out["staging_left_by_earlier_runs"]["store-a"])
        self.assertIn("store-a", c.rows_now()["WK0-10"]["stores"])
        rec = read_json(os.path.join(c.receipts, "receipt_store-a.json"))
        self.assertTrue(rec["staging_left_by_earlier_runs"])

    def test_a_store_that_cannot_hold_the_quarantine_boundary_refuses_the_part(self):
        c = Case("quarantine-symlink")
        c.quarantine_part()
        c.write()
        os.symlink(c.dir, os.path.join(c.b, "quarantine"))  # the subtree would escape the store
        rc, out = c.run()
        self.assertTrue(planted("quarantine subtree is a symbolic link", rc, out, 5,
                                "store store-b cannot hold the quarantine boundary"), out)
        self.assertIn("local:EIP-FOIA-RY2024", json.dumps(out["problems"]))
        self.assertEqual(c.rows_now()["WK0-02"]["stores"], ["store-a"])
        self.assertEqual(c.rows_now()["WK0-03"]["stores"], ["store-a", "store-b"])

    @unittest.skipUnless(sys.platform == "darwin", "needs an HFS+ image mounted with ownership ignored (macOS)")
    def test_a_filesystem_that_ignores_ownership_refuses_the_part(self):
        c = Case("quarantine-noowners")
        c.quarantine_part()
        nb = os.path.join(MOUNTS["fs-noowners"], f"{Case.n:02d}", "store-b")
        os.makedirs(nb)
        c.designation["stores"][1] = c.store("store-b", nb, "disk-b", "ssd", True)
        c.write()
        rc, out = c.run()
        self.assertTrue(planted("store mounted noowners", rc, out, 5, "ownership ignored (noowners)"), out)
        r = c.get("WK0-02")
        for f in r["files"]:
            if f["part"] == "local:EIP-FOIA-RY2024":
                self.assertFalse(os.path.exists(c.obj(nb, f["blake3"], q=True)))
        self.assertEqual(c.rows_now()["WK0-02"]["stores"], ["store-a"])

    def test_a_second_row_refuses_before_any_copy(self):
        c = Case("duplicate-row")
        c.write(c.rows + [c.get("WK0-05")])
        rc, out = c.run()
        self.assertTrue(planted("second WK0-05 row", rc, out, 5, "a second WK0-05 row"), out)
        self.assertEqual(out["code"], 902)
        self.assertEqual(c.objects_in(c.a) + c.objects_in(c.b), [])

    def test_a_missing_row_is_named_and_the_others_copy(self):
        c = Case("missing-row")
        c.write([r for r in c.rows if r["snapshot_id"] != "WK0-05"])
        rc, out = c.run()
        self.assertTrue(planted("no WK0-05 row", rc, out, 5, "no WK0-05 row"), out)
        self.assertEqual(len(out["counted"]), 9)

    def test_no_budget_or_no_machine_identity_is_refused_before_any_work(self):
        c = Case("no-budget")
        c.write()
        before = read_bytes(c.registry)
        rc, out = c.run(budget=False)
        self.assertTrue(planted("no job budget", rc, out, 2, "job_budget_undeclared"), out)
        rc, out = c.run(machine=False)
        self.assertTrue(planted("no machine identity", rc, out, 2, "machine_identity_undeclared"), out)
        self.assertEqual(c.objects_in(c.a) + c.objects_in(c.b), [])
        self.assertEqual(read_bytes(c.registry), before)
        self.assertFalse(os.path.exists(c.log))


class Identity(unittest.TestCase):
    def test_machine_digest_matches_the_pinned_vector(self):
        # xtask archive verify (BD-038) pins the same identifier to the same digest: Digest32::of(MACHINE_TAG, id)
        self.assertEqual(fa.machine_digest(FIXTURE_ID), FIXTURE_DIGEST)
        self.assertNotEqual(fa.machine_digest("another machine"), FIXTURE_DIGEST)


def new_lines(before, path):
    old = before.decode().splitlines()
    new = read_text(path).splitlines()
    assert len(old) == len(new), "the rewrite added or dropped lines"
    return [n for o, n in zip(old, new) if o != n]


if __name__ == "__main__":
    unittest.main(verbosity=1)
