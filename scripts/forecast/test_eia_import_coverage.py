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

    def test_revision_attributes_company_and_aggregate_changes_with_unknown_geography(self):
        self.prepare([row(3, PORT_PADD=None, PCOMP_PADD=None, QUANTITY=12)])
        old = self.report()
        # If only the publisher changes its total, unresolved geography cancels exactly.
        a = old["comparisons"]["entry"]["regions"]["PADD 3"]
        revised = coverage.difference(a["published_quantity"] + 10, a["company_assigned_quantity"], 12, 30)
        r = coverage.revision(a, revised, True)
        self.assertEqual((r["published_change"], r["company_assigned_change"], r["coverage_residual_change"]), (10, 0, 10))
        self.capture("company", workbook([row(1, PORT_PADD=3, PCOMP_PADD=3, QUANTITY=48642),
                                          row(2, PORT_PADD=2, PCOMP_PADD=3, QUANTITY=3140),
                                          row(3, PORT_PADD=None, PCOMP_PADD=None, QUANTITY=8)]), LATE)
        new = self.report(LATE)
        delta = coverage.changes(old, new)
        entry = delta["comparisons"]["entry"]
        self.assertTrue(delta["company_workbook_changed"])
        self.assertFalse(entry["aggregate_workbook_changed"])
        self.assertEqual(entry["company_unassigned_padd_change"], -4)
        gulf = entry["regions"]["PADD 3"]
        self.assertEqual((gulf["published_change"], gulf["company_assigned_change"], gulf["published_minus_assigned_change"]),
                         (0, 2, -2))
        self.assertIsNone(gulf["coverage_residual_change"])
        self.assertEqual(gulf["coverage_residual_change_bounds"], {"min": -10, "max": 10})

    def test_revision_handles_published_appearance_and_withdrawal(self):
        a = coverage.difference(None, 12, 0, 30)
        b = coverage.difference(17, 14, 0, 30)
        self.assertEqual(coverage.revision(a, b, False)["observation_change"], "Appeared")
        withdrawn = coverage.revision(b, a, False)
        self.assertEqual((withdrawn["observation_change"], withdrawn["published_change"]), ("Withdrawn", None))
        self.assertEqual(coverage.revision(a, a, True)["observation_change"], "StillUnavailable")

    def test_cli_replays_two_vintages_of_same_month(self):
        self.prepare()
        self.capture("company", workbook([row(1, PORT_PADD=3, PCOMP_PADD=3, QUANTITY=48643),
                                          row(2, PORT_PADD=2, PCOMP_PADD=3, QUANTITY=3140)]), LATE)
        args = ["--period", PERIOD, "--as-of", LATE, "--baseline-as-of", EARLY, "--ledger", str(self.ledger),
                "--store", str(self.store), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args), 0)
            result = json.loads(out.getvalue())
        change = result["revision_since"]["comparisons"]["entry"]["regions"]["PADD 3"]
        self.assertEqual((change["company_assigned_change"], change["published_change"], change["coverage_residual_change"]),
                         (3, 0, -3))
        args[args.index(EARLY)] = LATE
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args), 5)
            self.assertEqual(json.loads(out.getvalue())["code"], 902)

    def test_capture_cli_fetches_controls_then_replays_without_network(self):
        data = workbook([row(PORT_PADD=3, PCOMP_PADD=3, QUANTITY=100)])
        def download(url, **kwargs):
            if url == company.source_url(PERIOD):
                payload, stamp = data, EARLY
            else:
                key = next(b for b in psm.URLS if psm.URLS[b] == url)
                payload, stamp = (FIXTURES / (key + ".xls")).read_bytes(), LATE
            return payload, dict(url=url, http_status=200, time_basis="response_complete", utc=stamp, response_headers={})
        args = ["--capture", "--period", PERIOD, "--ledger", str(self.ledger), "--store", str(self.store),
                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        with mock.patch.object(archive.transport, "fetch_bytes", side_effect=download) as fetch:
            with contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(coverage.main(args), 0)
                online = json.loads(out.getvalue())
            self.assertEqual(fetch.call_count, 3)
        self.assertEqual(online["as_of"], LATE)
        self.assertEqual(set(online["fetch_receipts"]), {"company", "entry", "processing"})
        self.assertEqual(online["selected_revisions_since_fetch"], [])
        replay = self.report(LATE)
        self.assertEqual(online["comparisons"], replay["comparisons"])
        self.assertEqual(online["company_archive"], replay["company_archive"])

    def test_capture_records_concurrent_revision_visible_at_joint_cutoff(self):
        original = workbook([row(PORT_PADD=3, PCOMP_PADD=3, QUANTITY=10)])
        replacement = workbook([row(PORT_PADD=3, PCOMP_PADD=3, QUANTITY=13)])
        def download(url, **kwargs):
            if url == company.source_url(PERIOD):
                payload, stamp = original, EARLY
            else:
                self.capture("company", replacement, "2026-12-01T12:00:00Z")
                payload, stamp = (FIXTURES / "entry.xls").read_bytes(), LATE
            return payload, dict(url=url, http_status=200, time_basis="response_complete", utc=stamp, response_headers={})
        with mock.patch.object(archive.transport, "fetch_bytes", side_effect=download):
            report = coverage.capture_and_compare(self.ledger, self.store, PERIOD, "entry")
        self.assertEqual(report["company_crude_total"], 13)
        self.assertEqual(report["selected_revisions_since_fetch"], ["company"])
        self.assertNotEqual(report["company_archive"]["blake3"], report["fetch_receipts"]["company"]["blake3"])

    def test_cli_reads_captures_and_enforces_budget(self):
        self.prepare()
        args = ["--period", PERIOD, "--as-of", EARLY, "--ledger", str(self.ledger), "--store", str(self.store)]
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args), 2)
            self.assertEqual(json.loads(out.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(coverage.main(args + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            self.assertEqual(json.loads(out.getvalue())["comparisons"]["entry"]["regions"]["PADD 3"]["coverage_residual"], 3)


if __name__ == "__main__":
    unittest.main()
