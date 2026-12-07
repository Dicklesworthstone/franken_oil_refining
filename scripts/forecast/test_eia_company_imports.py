"""Monthly company-file reporting, using synthetic EIA-814 records."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

from openpyxl import Workbook

import eia_company_imports as company
import forl_forecast as ff


MONTH = "2026-09"
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]


def row(line=1, **changes):
    return {"RPT_PERIOD": dt.date(2026, 9, 30), "R_S_NAME": "Sample importer", "LINE_NUM": line,
            "PROD_CODE": "025", "PROD_NAME": "Crude Oil", "PORT_CODE": "0901", "PORT_CITY": "Entry port",
            "PORT_STATE": "NEW YORK", "PORT_PADD": 1, "GCTRY_CODE": 260, "CNTRY_NAME": "CANADA",
            "QUANTITY": 100, "SULFUR": 1.8, "APIGRAVITY": 23, "PCOMP_RNAM": "Sample processor",
            "PCOMP_SITEID": 353, "PCOMP_SNAM": "Sample facility", "PCOMP_STAT": "IL",
            "STATE_NAME": "ILLINOIS", "PCOMP_PADD": 2, **changes}


def workbook(rows, columns=company.COLUMNS):
    book = Workbook()
    sheet = book.active
    sheet.title = "IMPORTS"
    sheet.append(list(columns))
    for item in rows:
        sheet.append([item.get(key) for key in columns])
    buffer = io.BytesIO()
    book.save(buffer)
    book.close()
    return buffer.getvalue()


def cli(*args):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = company.main(args)
    return code, json.loads(output.getvalue())


class CompanyImports(unittest.TestCase):
    def test_reported_receipts_separate_crude_products_and_geographies(self):
        data = workbook([row(), row(2, QUANTITY=35, PCOMP_RNAM="UNKNOWN PROCESSOR-IL", PCOMP_SITEID=2378),
                         row(3, PROD_CODE="840", PROD_NAME="Unfinished Oils, Heavy Gas Oils", QUANTITY=51,
                             PCOMP_PADD="", PCOMP_SITEID="", PCOMP_STAT="", APIGRAVITY="", SULFUR=""),
                         row(4, PROD_CODE="251", PROD_NAME="Propane/Ngl", QUANTITY=30),
                         row(5, QUANTITY=14, PCOMP_PADD=None, PCOMP_SITEID=None, PORT_PADD=7)])
        report = company.summarize(data, MONTH)
        self.assertEqual(report["unit"], "thousand barrels")
        self.assertEqual(report["observation_kind"], "ImportedReceiptsByCustomsMonth")
        self.assertEqual((report["row_count"], report["crude_row_count"], report["all_products_total"],
                          report["crude_total"]), (5, 3, "230", "149"))
        self.assertEqual(report["crude_by_entry_padd"]["PADD 1"], "135")
        self.assertEqual(report["crude_by_processing_padd"]["PADD 1"], "0")
        self.assertEqual(report["crude_by_processing_padd"]["PADD 2"], "135")
        self.assertEqual(report["unassigned_processing_padd"], "14")
        self.assertEqual(report["outside_five_entry_padd"], "14")
        self.assertEqual(report["placeholder_crude_by_processing_state"], {"IL": "35"})
        self.assertEqual({i["code"]: i["category"] for i in report["products"]},
                         {"025": "Crude", "251": "OtherProduct", "840": "Intermediate"})
        self.assertNotIn("Sample importer", json.dumps(report))
        self.assertNotIn("2378", json.dumps(report))

    def test_publisher_integer_ids_text_precision_and_placeholder_scope(self):
        a, b = list(company.lines(workbook([row(PCOMP_SITEID="00353", GCTRY_CODE="025"),
                                            row(2, PCOMP_RNAM="", PCOMP_SNAM="UNKNOWN PROCESSOR-IL")]), MONTH))
        self.assertEqual((a["port"], a["site"], a["country"]), ("0901", "00353", "025"))
        self.assertEqual((b["placeholder"], b["site"], b["processing_state"], b["country"]), (True, None, "IL", "260"))
        for key, value in (("PORT_CODE", 901), ("GCTRY_CODE", 25), ("PCOMP_SITEID", 353.1),
                           ("PCOMP_SITEID", "353.0"), ("PROD_CODE", 25)):
            with self.subTest(key=key, value=value), self.assertRaises(ff.Refused) as err:
                company.summarize(workbook([row(**{key: value})]), MONTH)
            self.assertEqual(err.exception.code, 511)

    def test_ambiguous_products_bad_period_nonobservations_and_duplicate_rows_refuse(self):
        cases = [([row(PROD_NAME="Unfinished Oils")], 902), ([row(RPT_PERIOD=dt.date(2026, 8, 31))], 902),
                 ([row(), row()], 902), ([row(PORT_PADD=9)], 902), ([row(QUANTITY="W")], 506),
                 ([row(QUANTITY=-2)], 902), ([row(QUANTITY="=1+1")], 902), ([row(SULFUR=101)], 902),
                 ([row(), row(2, RPT_PERIOD=dt.date(2026, 10, 31))], 902), ([], 506)]
        for rows, code in cases:
            with self.subTest(rows=rows), self.assertRaises(ff.Refused) as err:
                company.summarize(workbook(rows), MONTH)
            self.assertEqual(err.exception.code, code)
        with self.assertRaises(ff.Refused) as err:
            company.summarize(workbook([row()], company.COLUMNS[:-1]), MONTH)
        self.assertEqual(err.exception.code, 902)

    def test_only_noncrude_appears_and_missing_measurements_are_not_zero(self):
        with self.assertRaises(ff.Refused):
            company.summarize(b"HTML error", MONTH)
        noncrude = workbook([row(PROD_CODE="510", PROD_NAME="Residual Fuel, Over 1.00% Sulfur", QUANTITY=4)])
        report = company.summarize(noncrude, MONTH)
        self.assertEqual((report["crude_total"], report["all_products_total"]), ("0", "4"))
        item, = company.lines(workbook([row(SULFUR=None, APIGRAVITY=-1)]), MONTH)
        self.assertIsNone(item["sulfur_weight_pct"])
        self.assertEqual(item["api_gravity"], "-1")

    def test_cli_local_workbook_digest_budget_and_missing_file(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root, "import.xlsx")
            args = ["summarize", "--workbook", str(path), "--period", MONTH]
            self.assertEqual(cli(*args)[1]["code"], 919)
            self.assertEqual(cli(*args, *BUDGET)[1]["code"], 506)
            data = workbook([row()])
            path.write_bytes(data)
            code, result = cli(*args, *BUDGET)
            self.assertEqual(code, 0)
            self.assertEqual(result["blake3"], ff.b3(data))
            self.assertFalse(result["source_verified"])


class CapturedImports(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.ledger, self.store = str(Path(directory.name, "ledger")), str(Path(directory.name, "store"))
        self.t1, self.t2 = "2026-11-30T20:00:00Z", "2026-12-01T20:00:00Z"
        self.latest = "2026-12-02T20:00:00Z"
        now = mock.patch.object(ff, "now", return_value=dt.datetime.fromisoformat(self.latest))
        now.start()
        self.addCleanup(now.stop)
        self.args = ["--period", MONTH, "--ledger", self.ledger, "--store", self.store, *BUDGET]

    def capture(self, data, stamp):
        url = company.source_url(MONTH)
        response = {"url": url, "utc": stamp, "time_basis": "response_complete", "http_status": 200}
        with mock.patch.object(company.workbooks.transport, "fetch_bytes", return_value=(data, response)) as fetch:
            ret = cli("fetch", *self.args)
            fetch.assert_called_once_with(url, source_name="EIA workbook")
        return ret

    def test_vintage_first_capture_revision_and_replay(self):
        a = workbook([row(QUANTITY=3)])
        b = workbook([row(QUANTITY=4)])
        ca, ra = self.capture(a, self.t1)
        cb, rb = self.capture(b, self.t2)
        self.assertEqual((ca, cb), (0, 0))
        self.assertEqual(ra["blake3"], ff.b3(a))
        self.assertEqual(rb["source_id"], "SRC:EIA-08")
        for cutoff, expected in ((self.t1, "3"), (self.latest, "4")):
            code, report = cli("as-of", *self.args, "--as-of", cutoff)
            self.assertEqual(code, 0, report)
            self.assertEqual(report["crude_total"], expected)
            self.assertEqual(report["as_of"], cutoff)
            self.assertEqual(report["availability_basis"], "FirstFetch")
        self.assertEqual(cli("as-of", *self.args, "--as-of", "2026-11-29T20:00:00Z")[1]["code"], 510)

    def test_wrong_month_or_tampered_source_never_returns_a_balance(self):
        code, record = self.capture(workbook([row(RPT_PERIOD=dt.date(2026, 8, 31))]), self.t1)
        self.assertEqual((code, record["code"]), (5, 902))
        self.assertEqual(cli("as-of", *self.args, "--as-of", self.latest)[1]["code"], 510)
        code, receipt = self.capture(workbook([row()]), self.t1)
        self.assertEqual(code, 0)
        Path(self.store, receipt["blake3"][7:]).write_bytes(b"wrong bytes")
        self.assertEqual(cli("as-of", *self.args, "--as-of", self.latest)[1]["code"], 505)

    def test_conflicting_tied_and_premature_misdated_capture(self):
        self.capture(workbook([row(QUANTITY=1)]), self.t1)
        self.capture(workbook([row(QUANTITY=2)]), self.t1)
        self.assertEqual(cli("as-of", *self.args, "--as-of", self.latest)[1]["code"], 505)
        with self.assertRaises(ff.Refused) as caught:
            company.fetch_input(self.ledger, self.store, "2026-12")
        self.assertEqual(caught.exception.code, 510)


    def test_quality_by_volume_marginal_and_joint_intervals(self):
        # Only the first line definitely satisfies both thresholds. An unknown assay can
        # qualify the joint event only if its other assay has not already ruled it out.
        data = workbook([row(1, QUANTITY=10, APIGRAVITY=20, SULFUR=1.2),
                         row(2, QUANTITY=20, APIGRAVITY=22, SULFUR=None),
                         row(3, QUANTITY=30, APIGRAVITY=None, SULFUR=1),
                         row(4, QUANTITY=40, APIGRAVITY=None, SULFUR=1.1),
                         row(5, QUANTITY=99, APIGRAVITY=12, SULFUR=1.7, PCOMP_PADD=5),
                         row(6, QUANTITY=1000, PROD_CODE="840", PROD_NAME="Unfinished Oils, Heavy Gas Oils")])
        self.capture(data, self.t1)
        parameters = ["--region", "PADD 2", "--basis", "processing", "--heavy-below-api", "22",
                      "--sour-above-pct", "1"]
        code, result = cli("quality", *self.args, "--as-of", self.latest, *parameters)
        self.assertEqual(code, 0, result)
        self.assertEqual(result["reported_crude_receipts"], "100")
        self.assertEqual(result["crude_row_count"], 4)
        self.assertFalse(result["publication_authorized"])
        shares = result["shares"]
        self.assertEqual(shares["heavy"]["share_bounds_all_receipts"], {"min": "1/10", "max": "4/5"})
        self.assertEqual(shares["sour"]["share_bounds_all_receipts"], {"min": "1/2", "max": "7/10"})
        self.assertEqual(shares["heavy_and_sour"]["share_bounds_all_receipts"], {"min": "1/10", "max": "1/2"})
        self.assertEqual(shares["heavy_and_sour"]["share_of_classifiable_volume"], "1/6")
        self.assertIsNone(shares["heavy_and_sour"]["share_of_all_receipts"])
        self.assertEqual(cli("as-of", *self.args, "--as-of", self.latest, *parameters)[1]["code"], 902)

    def test_quality_uses_selected_geography_and_placeholder_volume(self):
        data = workbook([row(QUANTITY=20, APIGRAVITY=10, PCOMP_RNAM="UNKNOWN PROCESSOR-IL"),
                         row(2, QUANTITY=80, APIGRAVITY=30, PORT_PADD=5, PCOMP_PADD=2),
                         row(3, QUANTITY=100, APIGRAVITY=35, PORT_PADD=6, PCOMP_PADD=None)])
        process = company.quality_shares(data, MONTH, "PADD 2", "processing", "22", "1")
        entry = company.quality_shares(data, MONTH, "PADD 1", "entry", "22", "1")
        national = company.quality_shares(data, MONTH, "US", "entry", "22", "1")
        self.assertEqual(process["unassigned_geography_in_workbook"], "100")
        self.assertEqual(process["placeholder_crude_in_region"], "20")
        self.assertEqual(process["shares"]["heavy"]["share_of_all_receipts"], "1/5")
        self.assertEqual(entry["shares"]["heavy"]["share_of_all_receipts"], "1")
        self.assertEqual(national["outside_five_districts_in_workbook"], "100")
        self.assertEqual(national["reported_crude_receipts"], "100")
        zero = company.quality_shares(data, MONTH, "PADD 4", "processing", "22", "1")
        self.assertEqual(zero["reported_crude_receipts"], "0")
        self.assertIsNone(zero["shares"]["heavy"]["share_bounds_all_receipts"]["min"])

    def test_quality_requires_explicit_cutoffs_and_replays_visible_revision(self):
        self.capture(workbook([row(QUANTITY=1, APIGRAVITY=15)]), self.t1)
        self.capture(workbook([row(QUANTITY=1, APIGRAVITY=32)]), self.t2)
        for cutoff, expected in ((self.t1, "1"), (self.latest, "0")):
            result = company.quality_as_of(self.ledger, self.store, cutoff, MONTH, "PADD 2", "processing", "22", "1")
            self.assertEqual(result["shares"]["heavy_and_sour"]["share_of_all_receipts"], expected)
        for region, basis, api, sulfur in (("PADD 2", "processing", None, "1"), ("US", "entry", "NaN", "1"),
                                            ("US", "entry", "22", "100.1"), ("IL", "entry", "22", "1"),
                                            ("US", None, "22", "1")):
            with self.assertRaises(ff.Refused) as caught:
                company.quality_shares(workbook([row()]), MONTH, region, basis, api, sulfur)
            self.assertEqual(caught.exception.code, 902)


if __name__ == "__main__":
    unittest.main()
