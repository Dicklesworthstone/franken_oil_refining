"""Replay publisher yield rows, regional identity, suppression and processing gain sign."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_workbook_archive as archive
import forl_forecast as ff
import refinery_yields as yields


# Compact BIFF extract of the PADD 3 publisher workbook, retaining source headers,
# the January 1993 and September 2026 observations. Use no network at test time.
FIXTURE = Path(__file__).resolve().parents[2] / "tests/fixtures/refinery_yields/gulf-coast.xls"
STAMP = "2026-12-01T00:00:00Z"


class RegionalYields(unittest.TestCase):
    def setUp(self):
        clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.ledger, self.store = Path(tmp.name) / "ledger", Path(tmp.name) / "store"

    def put(self, stamp=STAMP, suffix=b""):
        response = {"url": yields.source_url("PADD 3"), "http_status": 200, "time_basis": "response_complete",
                    "utc": stamp, "response_headers": {}}
        with mock.patch.object(archive.transport, "fetch_bytes", return_value=(FIXTURE.read_bytes() + suffix, response)):
            return yields.fetch(self.ledger, self.store, "PADD 3")

    def read(self, first="2026-09", last="2026-09", cutoff=STAMP):
        return yields.as_of(self.ledger, self.store, "PADD 3", first, last, cutoff)

    def test_actual_product_slate_rounding_and_signed_control(self):
        receipt = self.put()
        report = self.read()
        self.assertEqual(report["archive"], receipt)
        row = report["months"][0]
        self.assertEqual(row["product_yields_pct"]["motor_gasoline"], "42.5")
        self.assertEqual(row["product_yields_pct"]["distillate"], "32.6")
        self.assertEqual(row["processing_gain_pct"], "5.4")
        self.assertEqual(row["published_gain_negative_loss_positive_pct"], "-5.4")
        self.assertEqual(row["reported_product_count"], 16)
        self.assertEqual(row["reported_product_sum_pct"], "105.7")
        self.assertEqual(row["product_sum_minus_gain_minus_100_pp"], "0.3")
        self.assertEqual(row["yield_basis"], "CrudeHydrogenOtherHydrocarbonsNetUnfinished")

    def test_missing_historical_yields_retain_separate_control(self):
        self.put()
        january, missing = self.read("1993-01", "1993-02")["months"]
        self.assertIsNone(january["product_yields_pct"]["hydrocarbon_gas_liquids"])
        self.assertEqual(january["processing_gain_pct"], "6.3")
        self.assertIsNone(january["reported_product_sum_pct"])
        self.assertEqual(january["yield_basis"], "CrudeAndNetUnfinished")
        self.assertEqual(missing["reported_product_count"], 0)
        self.assertIsNone(missing["processing_gain_pct"])

    def test_replay_first_fetch_revisions_and_tampered_payload(self):
        original = self.put()
        later = self.put("2026-12-02T00:00:00Z", b"revised")
        self.assertNotEqual(original["blake3"], later["blake3"])
        self.assertEqual(self.read()["archive"]["blake3"], original["blake3"])
        self.assertEqual(self.read(cutoff=later["utc"])["archive"]["blake3"], later["blake3"])
        with self.assertRaises(ff.Refused) as caught:
            self.read(cutoff="2026-11-30T23:59:59Z")
        self.assertEqual(caught.exception.code, 510)
        (self.store / original["blake3"][7:]).write_bytes(b"broken")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 505)

    def test_refuse_invalid_region_payload_and_lookahead(self):
        for region, data in (("PADD 2", FIXTURE.read_bytes()), ("US", b"broken")):
            with self.assertRaises(ff.Refused) as caught:
                yields.read_workbook(data, region)
            self.assertEqual(caught.exception.code, 902)
        self.put("2026-09-30T00:00:00Z")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 510)

    def test_padd_four_publisher_exceptions(self):
        columns = yields.columns("PADD 4")
        self.assertEqual(columns["MLURY_R40_0"][0], "lubricants")
        self.assertNotIn("MLURYP43", columns)
        self.assertEqual(columns["MPGRYP43"][1], "Rocky Mountains (PADD 4) Refinery Processing Gain (Percent)")

    def test_command_line_budget_and_replay(self):
        self.put()
        args = ["as-of", "--region", "PADD 3", "--ledger", str(self.ledger), "--store", str(self.store),
                "--as-of", STAMP, "--start", "2026-09", "--end", "2026-09"]
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args), 2)
        self.assertEqual(json.loads(output.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
        self.assertEqual(json.loads(output.getvalue())["months"][0]["reported_product_count"], 16)


if __name__ == "__main__":
    unittest.main()
