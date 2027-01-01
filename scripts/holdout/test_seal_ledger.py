#!/usr/bin/env python3
"""RC-20.1: the chain of holdout seals, stamped by real local authorities (BD-014's `openssl ts -reply` responders).
No real authority is asked and nothing is written outside tests/.work. The digests in the records are made up."""
import contextlib
import io
import json
import os
import shutil
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(os.path.dirname(HERE), "forecast")]
import seal_ledger as seals  # noqa: E402
import test_bd_014 as harness  # noqa: E402

setUpModule, tearDownModule = harness.setUpModule, harness.tearDownModule


def record(family="open assays: SRC:ASY-15", **changes):
    out = {"format": "forl.holdout.seal.v1", "family": family, "source": "SRC:ASY-15", "vintage": "2026-11-30",
           "precedes": "RC-20.2", "custody": "operator custody store", "id": "sample_id", "withheld_per_mille": "200",
           "samples": "10", "samples_withheld": "2", "records_withheld": "2", "records_released": "8", "authoring_bytes": "99"}
    out.update({name: seals.ff.b3(f"{family} {name}".encode()).split(":")[1] for name in seals.DIGESTS})
    out.update(changes)
    return "".join(f"{name} {value}\n" for name, value in out.items())


class Seals(unittest.TestCase):
    def setUp(self):
        self.use("local-a", "local-b")

    def use(self, *authorities):
        case = harness.Env(authorities)
        self.authorities, self.folder, self.work = case.ledger, os.path.join(case.d, "holdouts"), case.d

    def run_tool(self, *args, folder=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = seals.main(["--folder", folder or self.folder, "--authorities", self.authorities, *args])
        return code, json.loads(out.getvalue().splitlines()[-1])

    def add(self, text):
        path = os.path.join(self.work, "record.txt")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text)
        return self.run_tool("add", path)

    def test_seals_form_a_chain_that_two_authorities_stamped(self):
        code, first = self.add(record())
        self.assertEqual(code, 0, first)
        code, both = self.add(record("another family"))
        self.assertEqual((code, [e["seq"] for e in both["entries"]]), (0, [1, 2]))
        self.assertEqual(self.run_tool("check"), (0, both))
        self.assertEqual(self.run_tool("check", "--before", "2100-01-01T00:00:00Z"), (0, both))
        code, late = self.run_tool("check", "--before", first["entries"][0]["proven"])
        self.assertEqual((code, late["code"]), (3, 510), "a parser written at the moment of the proof came too early")

    def test_a_changed_entry_or_a_missing_link_is_found(self):
        self.assertEqual(self.add(record())[0], 0)
        self.assertEqual(self.add(record("another family"))[0], 0)
        changed = os.path.join(self.work, "changed")
        shutil.copytree(self.folder, changed)
        path = os.path.join(changed, "0001", "seal.json")
        with open(path, "rb") as fh:
            data = fh.read()
        with open(path, "wb") as fh:
            fh.write(data.replace(b"samples_withheld 2", b"samples_withheld 3"))
        self.assertEqual(self.run_tool("check", folder=changed)[0], 8)
        cut = os.path.join(self.work, "cut")
        shutil.copytree(os.path.join(self.folder, "0002"), os.path.join(cut, "0001"))
        code, out = self.run_tool("check", folder=cut)
        self.assertEqual((code, out["detail"]), (8, "the entry is not the chain's next link"))

    def test_an_interrupted_add_is_finished_and_nothing_overtakes_it(self):
        harness.Responder.unavailable.add("local-b")
        try:
            self.assertNotEqual(self.add(record())[0], 0)
        finally:
            harness.Responder.unavailable.discard("local-b")
        self.assertNotEqual(self.run_tool("check")[0], 0, "one stamp is not enough")
        self.assertEqual(self.add(record("another family"))[0], 8)
        code, done = self.add(record())
        self.assertEqual((code, len(done["entries"])), (0, 1))

    def test_a_family_is_sealed_once(self):
        self.assertEqual(self.add(record())[0], 0)
        code, out = self.add(record(samples="20"))
        self.assertEqual((code, out["name"]), (2, "write_once_exists"))

    def test_a_record_with_anything_more_or_less_is_refused_before_it_is_stamped(self):
        lines = record().splitlines(keepends=True)
        for text in (record(salt="00" * 32), "".join(lines[1:]), record() + lines[0], record(samples_withheld="0"),
                     record(commitment="not a digest")):
            self.assertEqual(self.add(text)[0], 5)
            self.assertFalse(os.path.exists(self.folder))

    def test_two_authorities_under_one_root_do_not_count(self):
        self.use("local-a", "local-a2")
        code, out = self.add(record())
        self.assertEqual((code, out["code"]), (5, 506))
        self.assertFalse(os.path.exists(self.folder), "nothing is entered that two authorities cannot prove")


if __name__ == "__main__":
    unittest.main()
