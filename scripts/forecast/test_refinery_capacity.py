"""EIA-820 long-form census tests. Filing names here are synthetic."""
import datetime as dt
import io
import json
import subprocess
import sys
import tempfile
import unittest
import urllib.request
from unittest import mock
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


def table_text():
    header = ["Table 1. Number and Capacity of Operable Petroleum Refineries by PAD District and State as of January 1, 2026",
              "Atmospheric Crude Oil Distillation Capacity", "Calendar Day    Stream Day",
              "Total Operating Idle   Total Operating Idle    Total Operating Idle"]
    for p, roman in enumerate(("I", "II", "III", "IV", "V"), 1):
        count = 2 if p == 3 else 1
        op = 0 if p == 1 else 1
        idle = 1 - op
        values = (count, count-idle, idle, 100*p, 100*p*op, 100*p*idle, 110*p, 110*p*op, 110*p*idle)
        header.append("PAD District " + roman + "   " + "  ".join(map(str, values)))
    header.append("U.S. Total   6  5  1   1,500  1,400  100   1,650  1,540  110")
    return "\n".join(header)


def text_pdf(text):
    """Small deterministic single-page PDF for the actual Poppler CLI regression."""
    stream = "BT /F1 7 Tf 10 750 Td 14 TL\n"
    for line in text.splitlines():
        stream += "(" + line.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)") + ") Tj T*\n"
    stream += "ET\n"
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1100 800] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
               "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>",
               f"<< /Length {len(stream)} >>\nstream\n{stream}endstream"]
    document = "%PDF-1.4\n"
    offsets = [0]
    for i, obj in enumerate(objects, 1):
        offsets.append(len(document))
        document += f"{i} 0 obj\n{obj}\nendobj\n"
    xref = len(document)
    document += f"xref\n0 {len(offsets)}\n0000000000 65535 f \n"
    document += "".join(f"{offset:010} 00000 n \n" for offset in offsets[1:])
    document += f"trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    return document.encode("ascii")


class TableOne(unittest.TestCase):
    def test_two_publisher_formats_reconcile_or_identify_exact_discrepancies(self):
        rows = example_rows()
        data = workbook(rows)
        pdf = text_pdf(table_text())
        with tempfile.TemporaryDirectory() as temp:
            book, table = Path(temp, "refcap26.xlsx"), Path(temp, "table1.pdf")
            book.write_bytes(data)
            table.write_bytes(pdf)
            cmd = [sys.executable, cap.__file__, "audit", "--xlsx", str(book), "--table-pdf", str(table),
                   "--year", "2026", *BUDGET]
            out = json.loads(subprocess.run(cmd, capture_output=True, text=True, check=True).stdout)
            self.assertEqual((out["status"], out["comparisons"], out["differing_measures"]), ("Reconciled", 42, 0))
            self.assertEqual(out["table_1"]["blake3"], ff.b3(pdf))
            self.assertEqual(out["workbook"]["blake3"], ff.b3(data))
            # A ten-barrel omission in one fully balanced filing changes the
            # PADD and national idle and operable columns on the calendar-day basis.
            for i in (0, 1):
                rows[i][-1] -= 10
            book.write_bytes(workbook(rows))
            run = subprocess.run(cmd, capture_output=True, text=True)
            self.assertEqual(run.returncode, 3)
            bad = json.loads(run.stdout)
            self.assertEqual((bad["status"], bad["differing_measures"]), ("Mismatch", 4))
            self.assertEqual(bad["regions"]["PADD 1"]["computed_minus_published"][cap.BASES[0]]["idle"], -10)
            self.assertEqual(bad["regions"]["US"]["computed_minus_published"][cap.BASES[1]]["operable"], 0)

    def test_edition_missing_region_duplicate_and_invalid_number_refuse(self):
        text = table_text()
        wrapped = text.replace("PAD District IV   ", "PAD District IV\n........\n ")
        self.assertEqual(cap.published_table(wrapped, 2026), cap.published_table(text, 2026))
        for altered in (text.replace("January 1, 2026", "January 1, 2025"),
                        text.replace("PAD District II ", "Other region "),
                        text + "\n" + text.splitlines()[-1],
                        text.replace("1,540", "15,40"), text.replace("1,540", "1,541")):
            with self.subTest(altered=altered[-80:]), self.assertRaises(ff.Refused) as caught:
                cap.published_table(altered, 2026)
            self.assertEqual(caught.exception.code, 902)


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

    def test_unit_capacities_keep_product_basis_and_projection_distinct(self):
        rows = example_rows()
        common = rows[10][:8]  # PADD 3
        for product, supply, quantity in (
                ("CAT CRACKING: FRESH FEED", cap.CURRENT_CHARGE_CD, 200),
                ("CAT CRACKING: FRESH FEED", cap.CURRENT_CHARGE_SD, 230),
                ("CAT CRACKING: FRESH FEED", cap.NEXT_CHARGE_SD, 215),
                ("SULFUR (SHORT TONS/DAY)", cap.CURRENT_PRODUCTION, 37),
                ("HYDROGEN (MMCFD)", cap.CURRENT_PRODUCTION, 4),
                ("ALKYLATES", cap.NEXT_PRODUCTION, 0)):
            rows.append([*common, product, supply, quantity])
        data = workbook(rows)
        out = cap.parse_workbook(data, 2026, unit_region="PADD 3")
        by_unit = {(r["product"], r["unit"]): r for r in out["capacities"]}
        cd, sd = [by_unit["CAT CRACKING: FRESH FEED", basis] for basis in cap.BASES]
        self.assertEqual(cd["current"]["sum_reported"], 200)
        self.assertIsNone(cd["projected_next_year"])
        self.assertEqual((sd["current"]["sum_reported"], sd["projected_next_year"]["sum_reported"]), (230, 215))
        self.assertEqual(by_unit["SULFUR (SHORT TONS/DAY)", "short_tons_per_day"]["current"]["sum_reported"], 37)
        self.assertEqual(by_unit["HYDROGEN (MMCFD)", "million_cubic_feet_per_day"]["current"]["sum_reported"], 4)
        alkyl = by_unit["ALKYLATES", cap.BASES[1]]
        self.assertIsNone(alkyl["current"])
        self.assertEqual(alkyl["projected_next_year"], {"reporting_sites": 1, "sum_reported": 0})
        self.assertEqual(alkyl["projection_reference_date"], "2027-01-01")
        self.assertEqual(cap.parse_workbook(data, 2026, unit_region="PADD 2")["capacities"], [])

    def test_production_heading_spelling_variants_represent_the_same_observation(self):
        rows = example_rows()
        rows.append([*rows[-1][:-2], cap.CURRENT_PRODUCTION.replace("steam", "stream"), 333])
        with self.assertRaises(ff.Refused):
            cap.parse_workbook(workbook(rows), 2026, unit_region="US")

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

    def test_legacy_biff_and_xlsx_decode_to_the_same_census_and_unit_vector(self):
        legacy = Path(__file__).resolve().parents[2] / "tests/fixtures/refinery_capacity/synthetic-2023.xls"
        binary, modern = legacy.read_bytes(), workbook(example_rows(2023))
        self.assertTrue(cap.edition_url(2023).endswith("/archive/2023/refcap23.xls"))
        self.assertTrue(cap.edition_url(2024).endswith("/archive/2024/refcap24.xlsx"))
        for region in (None, "US", "PADD 3"):
            a = cap.parse_workbook(binary, 2023, unit_region=region)
            b = cap.parse_workbook(modern, 2023, unit_region=region)
            self.assertNotEqual(a.pop("blake3"), b.pop("blake3"))
            self.assertEqual(a, b)
        with self.assertRaises(ff.Refused) as caught:
            cap.parse_workbook(binary, 2024)
        self.assertEqual(caught.exception.code, 902)
        with self.assertRaises(ff.Refused):
            cap.parse_workbook(binary[:80], 2023)

    def test_profile_cli_reports_content_digest_and_enforces_budget(self):
        data = workbook(example_rows())
        with tempfile.TemporaryDirectory() as temp:
            file = Path(temp, "refcap26.xlsx")
            file.write_bytes(data)
            cmd = [sys.executable, cap.__file__, "profile", "--year", "2026", "--xlsx", str(file)]
            self.assertEqual(subprocess.run(cmd, capture_output=True).returncode, 2)
            result = subprocess.run([*cmd, *BUDGET], text=True, capture_output=True, check=True)
            self.assertEqual(json.loads(result.stdout)["blake3"], ff.b3(data))


class ObservedEditions(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")

    def capture(self, year, day, rows=None):
        url = cap.edition_url(year)
        data = workbook(example_rows(year) if rows is None else rows)

        class Response(io.BytesIO):
            status = 200
            headers = {"Content-Length": str(len(data))}
            def geturl(self):
                return url

        stamp = dt.datetime.fromisoformat(day + "T16:00:00+00:00")
        with mock.patch.object(ff, "now", return_value=stamp), mock.patch.object(
                urllib.request, "urlopen", return_value=Response(data)) as getter:
            receipt = cap.capture_edition(year, self.ledger, self.store)
        self.assertEqual(getter.call_args.args[0].full_url, url)
        return receipt

    def test_compare_at_one_cutoff_replays_separate_editions_and_components(self):
        old = self.capture(2025, "2025-07-01")
        rows = example_rows(2026)
        for row in rows:
            if row[7] == "3" and row[9] in (CAL, STREAM) and row[8] != cap.PROJECTED:
                row[-1] -= 25
        new = self.capture(2026, "2026-07-01", rows)
        args = [sys.executable, cap.__file__, "compare", "--year", "2026", "--baseline-year", "2025",
                "--ledger", self.ledger, "--store", self.store, "--as-of", "2026-07-02T00:00:00Z", *BUDGET]
        out = json.loads(subprocess.run(args, capture_output=True, text=True, check=True).stdout)
        self.assertEqual(out["regions"]["US"]["change"][cap.BASES[0]], {"idle": 0, "operable": -25, "operating": -25})
        self.assertEqual(out["regions"]["PADD 3"]["change"][cap.BASES[1]]["operating"], -25)
        self.assertEqual(out["regions"]["PADD 1"]["change"]["census_sites"], 0)
        self.assertEqual(out["baseline_archive"]["blake3"], old["blake3"])
        self.assertEqual(out["comparison_archive"]["blake3"], new["blake3"])
        with self.assertRaises(ff.Refused):
            cap.compare_editions(2026, 2025, self.ledger, self.store, "2026-07-02T00:00:00Z")

    def test_realization_matches_stream_plan_and_actual_at_independent_cutoffs(self):
        old = example_rows(2025)
        common = old[10][:8]
        old.extend([[*common, "CAT CRACKING: FRESH FEED", cap.NEXT_CHARGE_SD, 225],
                    [*common, "HYDROGEN (MMCFD)", cap.NEXT_PRODUCTION, 0],
                    [*common, "SULFUR (SHORT TONS/DAY)", cap.NEXT_PRODUCTION, 5]])
        plan = self.capture(2025, "2025-07-01", old)
        revised = [list(row) for row in old]
        revised[-3][-1] = 270
        corrected = self.capture(2025, "2026-07-02", revised)
        new = example_rows(2026)
        common = new[10][:8]
        new.extend([[*common, "CAT CRACKING: FRESH FEED", cap.CURRENT_CHARGE_SD, 250],
                    [*common, "CAT CRACKING: FRESH FEED", cap.CURRENT_CHARGE_CD, 180],
                    [*common, "HYDROGEN (MMCFD)", cap.CURRENT_PRODUCTION, 0]])
        actual = self.capture(2026, "2026-07-04", new)
        args = [sys.executable, cap.__file__, "realization", "--year", "2026", "--plan-as-of", plan["utc"],
                "--as-of", actual["utc"], "--region", "PADD 3", "--ledger", self.ledger, "--store", self.store,
                "--require-prospective", *BUDGET]
        out = json.loads(subprocess.run(args, capture_output=True, text=True, check=True).stdout)
        values = {r["product"]: r for r in out["comparisons"]}
        self.assertEqual(out["plan_selection"], "BeforeTargetDate")
        self.assertEqual(out["plan_archive"]["blake3"], plan["blake3"])
        self.assertEqual(out["outcome_archive"]["blake3"], actual["blake3"])
        self.assertEqual(values["CAT CRACKING: FRESH FEED"]["realized_minus_projected"], 25)
        self.assertEqual(values["HYDROGEN (MMCFD)"]["realized_minus_projected"], 0)
        self.assertEqual(values["SULFUR (SHORT TONS/DAY)"]["status"], "MissingRealizedValue")
        self.assertEqual(values["LUBRICANTS"]["status"], "MissingProjectedValue")
        self.assertIsNone(values["SULFUR (SHORT TONS/DAY)"]["realized_minus_projected"])
        self.assertEqual(values["TOTAL OPERABLE CAPACITY"]["realized_minus_projected"], 330 - 3000)
        self.assertNotIn(cap.BASES[0], {r["unit"] for r in out["comparisons"]})
        replay = cap.realization(2026, "PADD 3", corrected["utc"], actual["utc"], self.ledger, self.store)
        self.assertEqual(replay["plan_selection"], "Retrospective")
        fcc, = [r for r in replay["comparisons"] if r["product"] == "CAT CRACKING: FRESH FEED"]
        self.assertEqual(fcc["realized_minus_projected"], -20)

    def test_realization_distinguishes_late_and_unobserved_plans(self):
        for plan, outcome, prospective, code in (
                ("2026-01-01T00:00:00Z", "2026-07-01T00:00:00Z", True, 510),
                ("2026-07-02T00:00:00Z", "2026-07-01T00:00:00Z", False, 902),
                ("2025-06-02T00:00:00Z", "2026-07-01T00:00:00Z", True, 510)):
            with self.subTest(plan=plan), self.assertRaises(ff.Refused) as caught:
                cap.realization(2026, "US", plan, outcome, self.ledger, self.store, require_prospective=prospective)
            self.assertEqual(caught.exception.code, code)

    def test_units_cli_uses_the_selected_vintage_and_selected_product(self):
        loc = self.capture(2026, "2026-07-01")
        cmd = [sys.executable, cap.__file__, "units", "--region", "PADD 3", "--product", "LUBRICANTS",
               "--year", "2026", "--ledger", self.ledger, "--store", self.store, "--as-of", loc["utc"], *BUDGET]
        out = json.loads(subprocess.run(cmd, capture_output=True, text=True, check=True).stdout)
        self.assertEqual(out["capacities"][0]["current"]["sum_reported"], 2500)
        self.assertEqual(out["archive"]["blake3"], loc["blake3"])
        self.assertEqual(out["selected_product"], "LUBRICANTS")

    def test_january_reference_date_cannot_backdate_a_later_capture(self):
        self.capture(2026, "2026-07-01")
        with self.assertRaises(ff.Refused) as caught:
            cap.observed_edition(2026, self.ledger, self.store, "2026-01-02T00:00:00Z")
        self.assertEqual(caught.exception.code, 510)
        with self.assertRaises(ff.Refused):
            self.capture(2026, "2026-07-02", example_rows(2025))

    def test_later_revision_does_not_change_earlier_comparison_and_bytes_are_verified(self):
        first = self.capture(2026, "2026-07-01")
        new = example_rows(2026)
        new[0][-1] += 8
        new[1][-1] += 8
        later = self.capture(2026, "2026-07-03", new)
        a = cap.observed_edition(2026, self.ledger, self.store, "2026-07-02T12:00:00Z")
        b = cap.observed_edition(2026, self.ledger, self.store, "2026-07-04T12:00:00Z")
        self.assertEqual(a["blake3"], first["blake3"])
        self.assertEqual(b["blake3"], later["blake3"])
        self.assertEqual(b["regions"]["US"][cap.BASES[0]]["idle"] - a["regions"]["US"][cap.BASES[0]]["idle"], 8)
        (Path(self.store) / later["blake3"].split(":")[1]).write_bytes(b"changed")
        with self.assertRaises(ff.Refused) as caught:
            cap.observed_edition(2026, self.ledger, self.store, "2026-07-04T12:00:00Z")
        self.assertEqual(caught.exception.code, 505)


if __name__ == "__main__":
    unittest.main()
