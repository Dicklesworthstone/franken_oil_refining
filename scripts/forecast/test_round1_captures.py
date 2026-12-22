#!/usr/bin/env python3
"""RC-05: the round-1 capture check never calls a missing, late or altered capture good."""
import json
import os
import pathlib
import shutil
import tempfile
import unittest

import forl_forecast as ff
import round1_captures as r1

ROOT = pathlib.Path(__file__).resolve().parents[2]
QUESTIONS = json.loads((ROOT / "forecasts/wk0/questions.json").read_text())["questions"]


class RoundOneCaptures(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-round1-")
        self.addCleanup(temp.cleanup)
        self.ledger = os.path.join(temp.name, "ledger")
        self.store = os.path.join(temp.name, "store")
        os.mkdir(self.ledger)
        os.mkdir(self.store)
        shutil.copy(ROOT / "forecasts/wk0/format.json", self.ledger)
        open(os.path.join(self.ledger, "inputs.jsonl"), "w").close()

    def status(self, as_of, questions=QUESTIONS):
        report = r1.check(questions, self.ledger, self.store, as_of)
        return report["count"], {r["qid"]: r for r in report["rows"]}

    def test_an_empty_archive_is_pending_before_and_missing_after_each_due_time(self):
        self.assertEqual(self.status("2026-12-16T15:29:59Z")[0], {"Captured": 0, "Pending": 14, "Missing": 0})
        self.assertEqual(self.status("2026-12-16T15:30:00Z")[0], {"Captured": 0, "Pending": 3, "Missing": 11})
        self.assertEqual(self.status("2027-01-04T05:00:00Z")[0], {"Captured": 0, "Pending": 0, "Missing": 14})

    def test_the_repository_ledger_holds_the_eleven_wpsr_answers(self):
        store = os.environ.get("FORL_FORECAST_INPUTS")
        if not store:
            self.skipTest("FORL_FORECAST_INPUTS is not set; the archived bytes are outside git")
        report = r1.check(QUESTIONS, str(ROOT / "forecasts/wk0"), store, "2026-12-22T12:40:00Z")
        self.assertEqual(report["count"], {"Captured": 11, "Pending": 3, "Missing": 0})
        rows = {r["qid"]: r for r in report["rows"]}
        self.assertEqual(rows["F1-PADD3-utilization-2026-12-11"]["observed"], "99.4")
        self.assertTrue(all(r["first_sight_claimed"] is False for r in rows.values() if r["status"] == "Captured"))
        before = r1.check(QUESTIONS, str(ROOT / "forecasts/wk0"), store, "2026-12-20T00:00:00Z")
        self.assertEqual(before["count"]["Missing"], 11)

    def test_an_altered_stored_object_stops_the_check(self):
        store = os.environ.get("FORL_FORECAST_INPUTS")
        if not store:
            self.skipTest("FORL_FORECAST_INPUTS is not set; the archived bytes are outside git")
        shutil.copy(ROOT / "forecasts/wk0/wpsr_releases.jsonl", self.ledger)
        entry = json.loads((ROOT / "forecasts/wk0/wpsr_releases.jsonl").read_text().splitlines()[0])
        name = entry["bundle_blake3"].split(":")[1]
        data = bytearray((pathlib.Path(store) / name).read_bytes())
        data[-20] ^= 1
        (pathlib.Path(self.store) / name).write_bytes(data)
        with self.assertRaises(ff.Refused):
            self.status("2026-12-22T12:40:00Z")


if __name__ == "__main__":
    unittest.main()
