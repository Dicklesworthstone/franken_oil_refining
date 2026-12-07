"""Match company-file crude to the right aggregate geography at a common cutoff."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_import_coverage as coverage
import eia_crude_import_totals as psm
import eia_company_imports as company
import eia_workbook_archive as archive
import forl_forecast as ff
from test_eia_crude_import_totals import FIXTURES
from test_eia_company_imports import row, workbook


PERIOD = "2026-09"
EARLY = "2026-12-01T00:00:00Z"
LATE = "2026-12-02T00:00:00Z"


class Coverage(unittest.TestCase):
    def setUp(self):
        clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.ledger, self.store = Path(temp.name) / "ledger", Path(temp.name) / "store"

    def capture(self, key, data, stamp):
        url = company.source_url(PERIOD) if key == "company" else psm.URLS[key]
        receipt = dict(url=url, http_status=200, time_basis="response_complete", utc=stamp, response_headers={})
        with mock.patch.object(archive.transport, "fetch_bytes", return_value=(data, receipt)):
            if key == "company":
                return company.fetch_input(self.ledger, self.store, PERIOD)
            return psm.fetch(self.ledger, self.store, key)

    def prepare(self, extra=(), processing_time=EARLY):
        rows = [row(1, PORT_PADD=3, PCOMP_PADD=3, QUANTITY=48640),
                row(2, PORT_PADD=2, PCOMP_PADD=3, QUANTITY=3140)]
        self.capture("company", workbook(rows + list(extra)), EARLY)
        for b, cutoff in (("entry", EARLY), ("processing", processing_time)):
            self.capture(b, (FIXTURES / (b + ".xls")).read_bytes(), cutoff)

    def report(self, cutoff=EARLY, basis="both"):
        return coverage.coverage(self.ledger, self.store, cutoff, PERIOD, basis)

    def test_compares_like_geographies_and_retains_known_estimation_gap(self):
        self.prepare()
        result = self.report()
        entry, processing = (result["comparisons"][basis] for basis in ("entry", "processing"))
        self.assertEqual(result["allocation"], "Unallocated")
        self.assertEqual(result["company_crude_total"], 51780)
        for table, assigned, delta in ((entry, 48640, 3), (processing, 51780, 5)):
            item = table["regions"]["PADD 3"]
            self.assertEqual(item["company_assigned_quantity"], assigned)
            self.assertEqual(item["coverage_residual"], delta)
            self.assertEqual(item["residual_bounds"], {"min": delta, "max": delta})
            self.assertEqual(item["coverage_residual_thousand_barrels_per_day"],
                             "1/10" if delta == 3 else "1/6")
        self.assertEqual(entry["national_reported"]["published_quantity"], 190532)
        self.assertNotIn("national_reported", processing)
        self.assertNotEqual(entry["aggregate_archive"]["blake3"], processing["aggregate_archive"]["blake3"])

    def test_unknown_geography_is_bounded_and_territories_stay_separate(self):
        self.prepare([row(3, PORT_PADD=6, PCOMP_PADD=None, QUANTITY=12),
                      row(4, PORT_PADD=None, PCOMP_PADD=7, QUANTITY=7)])
        result = self.report()["comparisons"]
        entry, processing = result["entry"], result["processing"]
        self.assertEqual((entry["company_outside_five_padds"], entry["company_unassigned_padd"]), (12, 7))
        e, p = (table["regions"]["PADD 3"] for table in (entry, processing))
        self.assertEqual(e["residual_bounds"], {"min": -4, "max": 3})
        self.assertEqual(p["residual_bounds"], {"min": -7, "max": 5})
        self.assertIsNone(p["coverage_residual"])
        self.assertEqual(p["status"], "CompanyGeographyUnresolved")

    def test_matched_cutoff_and_source_integrity(self):
        self.prepare(processing_time=LATE)
        self.assertEqual(self.report(basis="entry")["as_of"], EARLY)
        with self.assertRaises(ff.Refused) as caught:
            self.report()
        self.assertEqual(caught.exception.code, 510)
        receipt = self.report(LATE)["company_archive"]
        (self.store / receipt["blake3"][7:]).write_bytes(b"damaged")
        with self.assertRaises(ff.Refused) as caught:
            self.report(LATE)
        self.assertEqual(caught.exception.code, 505)

    def test_negative_zero_missing_and_distinct_denominators(self):
        n = coverage.difference(90, 100, 0, 31)
        self.assertEqual((n["coverage_residual"], n["coverage_residual_share_of_published"]), (-10, "-1/9"))
        z = coverage.difference(0, 0, 0, 28)
        self.assertEqual(z["coverage_residual"], 0)
        self.assertIsNone(z["coverage_residual_share_of_published"])
        m = coverage.difference(None, 100, 0, 28)
        self.assertEqual(m["status"], "PublishedVolumeUnavailable")
        self.assertIsNone(m["residual_bounds"])

    def test_cli_reads_captures_and_enforces_budget(self):
        self.prepare()
        args = ["--period", PERIOD, "--as-of", EARLY, "--ledger", str(self.ledger), "--store", str(self.store)]
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args), 2)
            self.assertEqual(json.loads(out.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            self.assertEqual(json.loads(out.getvalue())["comparisons"]["entry"]["regions"]["PADD 3"]["coverage_residual"], 3)
