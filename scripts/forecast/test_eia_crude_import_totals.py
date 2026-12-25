"""Exercise workbook identity, geographic alignment and observed-vintage replay.

The XLS fixtures are small extracts of EIA's entry and processing series retaining
publisher headers, real values and blanks from the first and last two monthly rows
of the September 2026 edition. Source URLs are defined in the application.
"""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_crude_import_totals as totals
import eia_workbook_archive as archive
import forl_forecast as ff


FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/eia_import_geography"
STAMP = "2026-12-01T00:00:00Z"


class ImportGeography(unittest.TestCase):
    def setUp(self):
        clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.ledger = Path(temp.name) / "ledger"
        self.store = Path(temp.name) / "store"

    def put(self, basis, stamp=STAMP, extra=b""):
        url = totals.URLS[basis]
        data = (FIXTURES / (basis + ".xls")).read_bytes() + extra
        response = dict(url=url, http_status=200, time_basis="response_complete", utc=stamp, response_headers={})
        with mock.patch.object(archive.transport, "fetch_bytes", return_value=(data, response)):
            return totals.fetch(self.ledger, self.store, basis)

    def test_distinct_padd_definitions_and_independent_national_total(self):
        first, second = self.put("entry"), self.put("processing")
        r = totals.compare(self.ledger, self.store, STAMP, "2026-09")
        self.assertEqual(r["national_reported"], 190532)
        self.assertEqual(r["regions"]["PADD 3"], dict(entry=48643, processing=51785, processing_minus_entry=3142))
        self.assertEqual([r["regions"][p]["processing_minus_entry"] for p in totals.PADDS], [0,-1007,3142,-2671,536])
        self.assertEqual(r["reconciliation"]["processing"], dict(five_padd_sum=190532, national_minus_padds=0))
        self.assertEqual(r["entry_archive"]["blake3"], first["blake3"])
        self.assertEqual(r["processing_archive"]["blake3"], second["blake3"])

    def test_early_history_keeps_missing_padds(self):
        self.put("entry")
        o = totals.as_of(self.ledger, self.store, STAMP, "1920-01", "entry")
        self.assertEqual(o["quantities"]["US"], 6294)
        self.assertIsNone(o["quantities"]["PADD 2"])
        with self.assertRaises(ff.Refused) as caught:
            totals.as_of(self.ledger, self.store, STAMP, "1919-01", "entry")
        self.assertEqual(caught.exception.code, 506)

    def test_reject_swapped_or_malformed_workbook_without_indexing(self):
        for data in ((FIXTURES / "entry.xls").read_bytes(), b"not a monthly workbook"):
            with mock.patch.object(archive.transport, "fetch_bytes", return_value=(data, {})):
                with self.assertRaises(ff.Refused) as caught:
                    totals.fetch(self.ledger, self.store, "processing")
                self.assertEqual(caught.exception.code, 902)
        self.assertFalse((self.ledger / "inputs.jsonl").exists())

    def test_cutoff_revisions_tie_and_verified_bytes(self):
        a = self.put("entry")
        b = self.put("entry", "2026-12-02T00:00:00Z", b"later edition")
        self.assertNotEqual(a["blake3"], b["blake3"])
        self.assertEqual(totals.as_of(self.ledger, self.store, STAMP, "2026-09", "entry")["archive"], a)
        self.put("entry", b["utc"], b"different edition at the same instant")
        for cutoff, code in ((b["utc"], 505), ("2026-11-30T23:59:59Z", 510)):
            with self.assertRaises(ff.Refused) as caught:
                totals.as_of(self.ledger, self.store, cutoff, "2026-09", "entry")
            self.assertEqual(caught.exception.code, code)
        (self.store / a["blake3"][7:]).write_bytes(b"bad")
        with self.assertRaises(ff.Refused) as caught:
            totals.as_of(self.ledger, self.store, STAMP, "2026-09", "entry")
        self.assertEqual(caught.exception.code, 505)

    def test_old_capture_cannot_know_a_later_month(self):
        self.put("entry", "2026-09-15T00:00:00Z")
        with self.assertRaises(ff.Refused) as caught:
            totals.as_of(self.ledger, self.store, STAMP, "2026-09", "entry")
        self.assertEqual(caught.exception.code, 510)

    def test_cli_uses_both_archives_and_validates_budget(self):
        for basis in totals.URLS:
            self.put(basis)
        args = ["compare","--as-of",STAMP,"--period","2026-09","--ledger",str(self.ledger),"--store",str(self.store)]
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(totals.main(args), 2)
            self.assertEqual(json.loads(output.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(totals.main(args + ["--cores","1","--mem-gb","1","--wall-min","1"]), 0)
            self.assertEqual(json.loads(output.getvalue())["regions"]["PADD 4"]["processing_minus_entry"], -2671)


if __name__ == "__main__":
    unittest.main()
