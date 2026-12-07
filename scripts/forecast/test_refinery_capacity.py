"""EIA-820 long-form census tests. Filing names here are synthetic."""
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from openpyxl import Workbook

import forl_forecast as ff
import refinery_capacity as cap


CAL, STREAM = cap.CDU
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "2"]


def example_rows(year=2026):
    rows = []
    for p in range(1, 6):
        common = ["holding", "820", str(year)[2:], f"synthetic-{p}", "area", "state", f"plant-{p}", str(p)]
        component = "IDLE CAPACITY" if p == 1 else "OPERATING CAPACITY"
        for supply, value in ((CAL, p * 100), (STREAM, p * 110)):
            rows.append([*common, "TOTAL OPERABLE CAPACITY", supply, value])
            rows.append([*common, component, supply, value])
        rows.append([*common, cap.PROJECTED, STREAM, p * 1000])
    rows.append(["holding", "820", str(year)[2:], "synthetic-specialty", "area", "state", "plant-6",
                 "3", "LUBRICANTS", cap.CURRENT_PRODUCTION, 2500])
    return rows


def workbook(rows, header=cap.COLUMNS):
    book = Workbook()
    sheet = book.active
    sheet.append(header)
    for row in rows:
        sheet.append(row)
    stream = io.BytesIO()
    book.save(stream)
    book.close()
    return stream.getvalue()


class Census(unittest.TestCase):
    def test_regions_sum_reconciled_components_and_count_non_cdu_sites(self):
        rows = example_rows()
        result = cap.parse_workbook(workbook(rows), 2026)
        us = result["regions"]["US"]
        self.assertEqual(result["reference_date"], "2026-01-01")
        self.assertEqual((us["census_sites"], us["sites_with_positive_cdu"]), (6, 5))
        self.assertEqual(us[cap.BASES[0]], {"operating": 1400, "idle": 100, "operable": 1500})
        self.assertEqual(us[cap.BASES[1]], {"operating": 1540, "idle": 110, "operable": 1650})
        self.assertEqual(result["regions"]["PADD 3"]["census_sites"], 2)
        self.assertNotIn("synthetic", json.dumps(result))
        self.assertNotIn("plant-", json.dumps(result))

    def test_operating_and_idle_can_coexist_in_a_filing(self):
        rows = example_rows()
        rows[1][-1] = 40
        rows.append([*rows[1][:-3], "OPERATING CAPACITY", CAL, 60])
        result = cap.parse_workbook(workbook(rows), 2026)["regions"]["PADD 1"]
        self.assertEqual(result[cap.BASES[0]], {"idle": 40, "operating": 60, "operable": 100})

    def test_missing_component_basis_and_conflicting_keys_refuse(self):
        for variant in ("component", "total", "stream", "region", "duplicate", "projection_only"):
            rows = example_rows()
            if variant == "component":
                rows[1][-1] -= 1
            elif variant == "total":
                del rows[0]
            elif variant == "stream":
                del rows[2:4]
            elif variant == "region":
                rows[1][7] = "3"
            elif variant == "duplicate":
                rows.append(rows[0])
            else:
                del rows[:4]
            with self.subTest(variant=variant), self.assertRaises(ff.Refused) as ctx:
                cap.parse_workbook(workbook(rows), 2026)
            self.assertEqual(ctx.exception.code, 902)

    def test_drift_invalid_quantity_coverage_period_and_corrupt_payload(self):
        for column, value in ((1, "810"), (2, "25"), (3, None), (7, "6"), (8, "NEW PRODUCT"),
                              (9, "unknown supply"), (10, None), (10, -1), (10, 1.2), (10, "=1+2")):
            rows = example_rows()
            rows[0][column] = value
            with self.subTest(column=column, value=value), self.assertRaises(ff.Refused):
                cap.parse_workbook(workbook(rows), 2026)
        for data in (workbook([r for r in example_rows() if r[7] != "2"]),
                     workbook(example_rows(), [*cap.COLUMNS[:-1], "OTHER"]), b"not an XLSX"):
            with self.assertRaises(ff.Refused):
                cap.parse_workbook(data, 2026)
        for year in (1996, 1998, 2100):
            with self.assertRaises(ff.Refused):
                cap.parse_workbook(workbook(example_rows()), year)

    def test_profile_cli_reports_content_digest_and_enforces_budget(self):
        data = workbook(example_rows())
        with tempfile.TemporaryDirectory() as temp:
            file = Path(temp, "refcap26.xlsx")
            file.write_bytes(data)
            cmd = [sys.executable, cap.__file__, "profile", "--year", "2026", "--xlsx", str(file)]
            self.assertEqual(subprocess.run(cmd, capture_output=True).returncode, 2)
            result = subprocess.run([*cmd, *BUDGET], text=True, capture_output=True, check=True)
            self.assertEqual(json.loads(result.stdout)["blake3"], ff.b3(data))


if __name__ == "__main__":
    unittest.main()
