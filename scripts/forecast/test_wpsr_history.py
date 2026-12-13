#!/usr/bin/env python3
"""Historical queries against exact publisher artifacts retained around Harvey."""
import datetime as dt
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import forl_forecast as ff
import wpsr_history as wh
import wpsr_releases as wr


FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "wpsr_archive"
UTILIZATION = "PET.W_NA_YUP_R30_PER.W"
CRUDE = "PET.WCESTP31.W"
FIRST_CAPTURE = dt.datetime(2026, 12, 1, 12, tzinfo=dt.timezone.utc)
SECOND_CAPTURE = FIRST_CAPTURE + dt.timedelta(days=1)


class PublisherResponse:
    """Fixture transport; parsing, CAS storage, hashing and rereading stay real."""
    status = 200

    def __init__(self, receipt):
        self.url = receipt["url"]
        self.data = (FIXTURES / receipt["path"]).read_bytes()
        self.headers = {"Content-Length": str(len(self.data)), "Content-Type": receipt["content_type"]}
        if receipt["last_modified"]:
            self.headers["Last-Modified"] = receipt["last_modified"]

    def read(self, size=None):
        return self.data if size is None else self.data[:size]

    def geturl(self):
        return self.url

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False


class HistoricalSeries(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="forl-wpsr-history-", dir="/dev/shm")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        provenance = json.loads((FIXTURES / "provenance.json").read_text())
        self.receipts = {entry["url"]: entry for entry in provenance["files"]}
        self.bundles = []
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=self.response):
            for stamp, captured in (("2017_08_30", FIRST_CAPTURE), ("2017_09_07", SECOND_CAPTURE)):
                url = next(url for url, row in self.receipts.items() if row["path"] == stamp + "/edition.html")
                with mock.patch.object(ff, "now", return_value=captured):
                    self.bundles.append(wr.capture(url, self.ledger, self.store))

    def response(self, request, **kwargs):
        return PublisherResponse(self.receipts[request.full_url if hasattr(request, "full_url") else request])

    def query(self, cutoff="2017-09-09T00:00:00Z", mode="PubliclyAvailableAtTime", **kwargs):
        return wh.history(self.ledger, self.store, kwargs.pop("series", UTILIZATION), cutoff, mode, **kwargs)

    def test_public_hindcast_only_sees_released_current_week_points(self):
        with self.assertRaises(ff.Refused) as caught:
            self.query("2017-08-31T03:59:59Z")
        self.assertEqual(caught.exception.code, 510)
        before_harvey_release = self.query("2017-09-01T00:00:00Z")
        self.assertEqual([(row["period"], row["value"]) for row in before_harvey_release["observations"]],
                         [("2017-08-25", "96.0")])
        boundary = self.query("2017-08-31T04:00:00Z")
        self.assertEqual(boundary["count"], 1)
        after = self.query(end="2017-09-08")
        self.assertEqual([(row["period"], row["value"]) for row in after["observations"]],
                         [("2017-08-25", "96.0"), ("2017-09-01", "63.4")])
        self.assertEqual(after["missing_reporting_weeks"], ["2017-09-08"])
        self.assertFalse(after["qualification_asserted"])
        self.assertEqual(after["provenance"], "PublisherArchivedCurrentWeek")
        self.assertEqual([row["bundle"] for row in after["observations"]],
                         [bundle["bundle"] for bundle in self.bundles])
        self.assertEqual(after["observations"][0]["availability"]["earliest"], "2017-08-30T04:00:00.000000Z")
        self.assertEqual(after["observations"][1]["release_date"], "2017-09-07")

    def test_recorded_queries_respect_each_capture_completion(self):
        with self.assertRaises(ff.Refused) as caught:
            self.query("2017-09-09T00:00:00Z", "RecordedBySystem")
        self.assertEqual(caught.exception.kw["subcase"], "vintage_not_observed")
        one = self.query(ff.iso(FIRST_CAPTURE), "RecordedBySystem")
        two = self.query(ff.iso(SECOND_CAPTURE), "RecordedBySystem")
        self.assertEqual((one["count"], two["count"]), (1, 2))
        self.assertEqual([row["captured_utc"] for row in two["observations"]],
                         [ff.iso(FIRST_CAPTURE), ff.iso(SECOND_CAPTURE)])

    def test_stocks_normalize_exact_units_and_preserve_published_values(self):
        stocks = self.query(series=CRUDE, unit="thousand barrels")
        self.assertEqual(stocks["unit"], "thousand barrels")
        self.assertEqual(stocks["region"], "PADD 3")
        self.assertEqual([row["value"] for row in stocks["observations"]], ["230221", "231950"])
        self.assertEqual([row["published_value"] for row in stocks["observations"]], ["230.221", "231.950"])
        self.assertEqual({row["published_unit"] for row in stocks["observations"]}, {"million barrels"})
        with self.assertRaises(ff.Refused):
            self.query(series=CRUDE, unit="barrels")
        with self.assertRaises(ff.Refused) as caught:
            self.query(series="unknown")
        self.assertEqual(caught.exception.code, 506)

    def test_range_bounds_do_not_fill_uncaptured_reporting_weeks(self):
        bounded = self.query(start="2017-08-18", end="2017-08-30")
        self.assertEqual(bounded["count"], 1)
        self.assertEqual(bounded["missing_reporting_weeks"], ["2017-08-18"])
        with self.assertRaises(ff.Refused):
            self.query(start="2017-09-02", end="2017-09-01")
        with self.assertRaises(ff.Refused) as caught:
            self.query("2999-01-01T00:00:00Z")
        self.assertEqual(caught.exception.code, 510)

    def test_raw_artifact_corruption_refuses_the_query(self):
        receipt = self.bundles[0]["evidence"]["payloads"][0]
        Path(self.store, receipt["blake3"][7:]).write_bytes(b"damaged publisher payload")
        with self.assertRaises(ff.Refused) as caught:
            self.query()
        self.assertEqual(caught.exception.code, 505)

    def test_native_cli_reads_verified_store_and_requires_budget_and_mode(self):
        cmd = [sys.executable, str(Path(wh.__file__)), "--ledger", self.ledger, "--store", self.store,
               "--series", UTILIZATION, "--as-of", "2017-09-09T00:00:00Z"]
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        missing_mode = subprocess.run(cmd, capture_output=True, text=True, env=env)
        self.assertEqual(missing_mode.returncode, 2)
        mode = ["--mode", "PubliclyAvailableAtTime"]
        missing_budget = subprocess.run(cmd + mode, capture_output=True, text=True, env=env)
        self.assertEqual(missing_budget.returncode, 2)
        self.assertEqual(json.loads(missing_budget.stdout)["code"], 919)
        result = subprocess.run(cmd + mode + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"],
                                capture_output=True, text=True, env=env)
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertEqual(json.loads(result.stdout)["count"], 2)


if __name__ == "__main__":
    unittest.main()
