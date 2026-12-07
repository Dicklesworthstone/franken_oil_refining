"""Monthly company-file reporting, using synthetic EIA-814 records."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest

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


if __name__ == "__main__":
    unittest.main()
