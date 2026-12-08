"""Read compact BIFF fixtures with the layout of EIA's single monthly series histories."""
import contextlib
from datetime import datetime, timezone
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_refinery_controls as controls
import forl_forecast as ff


FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "eia_refinery_controls"
EARLY = "2024-05-01T00:00:00Z"
LATE = "2024-06-01T00:00:00Z"


class RefineryWorkbooks(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.ledger = Path(root.name) / "ledger"
        self.store = Path(root.name) / "store"
        clock = mock.patch.object(ff, "now", return_value=datetime(2024, 8, 1, tzinfo=timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)

    def capture(self, metric, stamp=EARLY, filename=None, region="PADD 3"):
        data = (FIXTURES / ((filename or metric)+".xls")).read_bytes()
        url = controls.identity(region, metric)["url"]
        metadata = dict(url=url, utc=stamp, http_status=200, response_headers={}, time_basis="response_complete")
        with mock.patch.object(controls.archive.transport, "fetch_bytes", return_value=(data,metadata)):
            return controls.capture(self.ledger, self.store, region, metric)

    def select(self, metric, cutoff=EARLY, digest=None):
        return controls.select(self.ledger, self.store, cutoff, "PADD 3", "2024-01", "2024-02", metric, digest)

    def test_native_monthly_scope_units_and_missing_property_status(self):
        for metric in controls.METRICS:
            receipt = self.capture(metric)
            report = self.select(metric, digest=receipt["blake3"])
            self.assertEqual(report["archive"], receipt)
            self.assertEqual(report["unit"], controls.METRICS[metric][1])
        self.assertEqual(self.select("charge")["months"]["2024-01"], {"value":"0","status":"Reported"})
        self.assertEqual(self.select("stocks")["months"]["2024-01"]["value"], "10")
        self.assertEqual(self.select("api_gravity")["months"]["2024-01"]["status"], "Withheld")
        self.assertEqual(self.select("sulfur_percent")["months"]["2024-01"]["status"], "Absent")
        self.assertEqual(self.select("sulfur_percent")["months"]["2024-02"]["value"], "1.2")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = controls.main(["as-of", "--start", "2024-01", "--end", "2024-02", "--region", "PADD 3",
                                  "--metric", "all", "--as-of", EARLY, "--ledger", str(self.ledger), "--store", str(self.store),
                                  "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(out.getvalue())["charge"]["series"], "MCRRO_R30_1")

    def test_revisions_first_capture_pins_and_archived_bytes(self):
        early = self.capture("charge")
        late = self.capture("charge", LATE, "charge-revised")
        self.assertEqual(self.select("charge")["months"]["2024-02"]["value"], "20")
        self.assertEqual(self.select("charge", LATE, late["blake3"])["months"]["2024-02"]["value"], "21")
        with self.assertRaises(ff.Refused) as changed:
            self.select("charge", LATE, early["blake3"])
        self.assertEqual(changed.exception.code, 505)
        with self.assertRaises(ff.Refused) as before:
            self.select("charge", "2024-04-01T00:00:00Z")
        self.assertEqual(before.exception.code, 510)
        (self.store / early["blake3"][7:]).write_bytes(b"wrong")
        with self.assertRaises(ff.Refused) as corrupted:
            self.select("charge")
        self.assertEqual(corrupted.exception.code, 505)

    def test_region_metric_frequency_and_unfinished_observations(self):
        data = (FIXTURES / "charge.xls").read_bytes()
        for raw, reg, metric in [(data,"US","charge"),(data,"PADD 3","stocks"),(b"broken","PADD 3","charge"),
                                 (data.replace(b"Monthly", b"Annual "), "PADD 3", "charge")]:
            with self.subTest(region=reg, metric=metric), self.assertRaises(ff.Refused) as err:
                controls.read_series(raw, reg, metric)
            self.assertEqual(err.exception.code, 902)
        self.capture("charge","2024-02-20T00:00:00Z")
        with self.assertRaises(ff.Refused) as premature:
            self.select("charge")
        self.assertEqual(premature.exception.code, 510)

    def test_region_series_identity_and_refinery_only_geography(self):
        self.assertEqual(controls.identity("US","charge")["series"], "MCRRO_NUS_1")
        self.assertEqual(controls.identity("US","stocks")["series"], "MCRRSUS1")
        self.assertEqual(controls.identity("US","sulfur_percent")["series"], "MCRS1US2")
        for district in range(1,6):
            spec = controls.identity(f"PADD {district}","api_gravity")
            self.assertEqual(spec["series"], f"MCRAPP{district}2")
            self.assertTrue(spec["url"].endswith(spec["series"]+"m.xls"))


if __name__ == "__main__":
    unittest.main()
