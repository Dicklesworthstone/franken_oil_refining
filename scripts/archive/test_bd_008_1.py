"""BD-008.1 checks for the staged DataLumos inventory and its quarantine manifest."""
import contextlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from openpyxl import Workbook

import forl_archive as fa
import hifld_capture as hc


def page(pid, version=1):
    return f"https://www.datalumos.org/datalumos/project/{pid}/version/V{version}/view"


class HifldImport(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.stage = self.root / "staged"
        self.stage.mkdir()
        self.inventory = self.stage / "index.xlsx"
        self.write_inventory()
        (self.stage / "terms.html").write_bytes(b"test terms")
        self.delivery_file = self.stage / "files.json"
        self.deliveries = {}
        for i, family in enumerate(["optional", "optional", "refinery", "pol_terminal", "pipeline"], 1):
            pid = 100 + i
            terms = page(pid).replace("/view", "/download/terms")
            files = [{"kind": "terms", "path": "terms.html", "url": terms, "byte_len": 10}]
            for name, kind in [("cols.txt", "schema"), ("part-a.csv", "data"), ("part-b.csv", "data")]:
                payload = f"{pid}".encode()
                path = f"{pid}-{name}"
                (self.stage / path).write_bytes(payload)
                files.append({"kind": kind, "path": path, "byte_len": len(payload),
                              "url": f"{page(pid)}?path=/datalumos/{pid}/fcr:versions/V1/{name}&type=file"})
            self.deliveries[str(i)] = {"family": family, "files": files}

    def write_inventory(self, count=5, duplicate=False):
        wb = Workbook()
        sheet = wb.active
        sheet.title = "Layers"
        sheet.append(["ID", "Title", "Project"])
        for i in range(1, count + 1):
            sheet.append([1 if duplicate else i, f"Fixture layer {i}", "record"])
            sheet.cell(i + 1, 3).hyperlink = page(100 + i)
        wb.save(self.inventory)
        wb.close()

    def run_import(self, expected=5, optional=6, inventory_only=False):
        self.delivery_file.write_text(json.dumps(self.deliveries))
        # Temporary storage is confined to this fixture; production scratch exclusion
        # and quarantine ownership enforcement have their own archive-core tests.
        intake = self.root / "intake"
        intake.mkdir(exist_ok=True)
        args = ["--inventory", str(self.inventory), "--sheet", "Layers", "--id-column", "ID",
                "--title-column", "Title", "--project-column", "Project", "--intake", str(intake),
                "--terms", str(self.stage / "terms.html"), "--terms-url", page(241367).replace("/view", "/download/terms"),
                "--deliveries", str(self.delivery_file), "--optional-bytes", str(optional),
                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        if inventory_only:
            i = args.index("--deliveries")
            del args[i:i + 2]
        buf = io.StringIO()
        with patch.object(hc, "EXPECTED_LAYERS", expected), patch.object(fa, "valid_intake", return_value=str(intake)), \
                patch.object(fa, "_mount_options", return_value=["rw"]), patch.object(fa, "_extended_acl", return_value=[]), \
                contextlib.redirect_stdout(buf):
            rc = hc.main(args)
        outcome = json.loads(buf.getvalue())
        return rc, json.loads(Path(outcome["report"]).read_bytes()), intake / fa.QUARANTINE_DIR

    def test_catalogue_full_layer_budget_and_rehash(self):
        rc, report, q = self.run_import()
        self.assertEqual(rc, 0)
        self.assertEqual(report["status"], "declared_deliveries_complete")
        self.assertEqual(report["optional_budget_exclusions"], ["2"])
        self.assertEqual(report["delivery_gaps"], {})
        self.assertEqual(report["optional_bytes_used"], 6)
        self.assertEqual(report["layers"][1]["data_status"], "over_budget")
        self.assertEqual([f["kind"] for f in report["layers"][1]["files"]], ["schema", "terms"])
        self.assertEqual(report["layers"][4]["data_status"], "staged_data_retained")
        self.assertTrue(all(layer["project_url"] == page(101 + i) for i, layer in enumerate(report["layers"])))
        self.assertEqual(report["manifest"], fa.manifest_digest(report["files"]))
        for f in report["files"]:
            hexd = f["blake3"]
            path = fa.blob_path(q, hexd)
            self.assertEqual(fa.b3_files([path])[path], hexd)
            self.assertEqual(os.path.getsize(path), f["byte_len"])
        rc, again, _ = self.run_import()
        self.assertEqual(again["manifest"], report["manifest"])

    def test_missing_sibling_never_consumes_a_partial_optional_layer(self):
        (self.stage / "101-part-b.csv").unlink()
        rc, report, _ = self.run_import()
        self.assertEqual(rc, 5)
        first, second = report["layers"][:2]
        self.assertEqual(first["data_status"], "missing_files")
        self.assertEqual(len(first["missing"]), 1)
        self.assertFalse(any(f["kind"] == "data" for f in first["files"]))
        self.assertEqual(second["data_status"], "staged_data_retained")

    def test_inventory_count_and_unclassified_layers(self):
        del self.deliveries["4"]
        rc, report, _ = self.run_import(expected=415)
        self.assertEqual(rc, 5)
        self.assertEqual(report["inventory_count"], 5)
        self.assertEqual(report["layers"][3]["data_status"], "inventory_only")
        self.assertIsNone(report["layers"][3]["family"])

    def test_415_publisher_rows_are_complete_only_for_the_requested_mode(self):
        self.write_inventory(count=415)
        # The production denominator is 415, even when only five layers have
        # staged files. An explicitly empty delivery catalogue is a delivery run.
        for deliveries, inventory_only, rc, status, gaps in [
            ({}, True, 0, "inventory_complete", 0),
            ({}, False, 5, "partial", 415),
            (self.deliveries, False, 5, "partial", 410),
        ]:
            self.deliveries = deliveries
            actual, report, _ = self.run_import(expected=415, inventory_only=inventory_only)
            self.assertEqual((actual, report["status"], len(report["delivery_gaps"])), (rc, status, gaps))
            if gaps:
                self.assertEqual(report["delivery_gaps"]["415"], ["unclassified"])

    def test_delivery_requires_per_layer_metadata_and_each_petroleum_family(self):
        self.deliveries["2"]["files"] = [f for f in self.deliveries["2"]["files"] if f["kind"] != "schema"]
        self.deliveries["3"]["files"] = [f for f in self.deliveries["3"]["files"] if f["kind"] != "terms"]
        self.deliveries["4"]["files"] = [f for f in self.deliveries["4"]["files"] if f["kind"] != "data"]
        self.deliveries["5"]["family"] = "optional"
        rc, report, _ = self.run_import()
        self.assertEqual(rc, 5)
        self.assertEqual(report["missing_families"], ["pipeline"])
        self.assertEqual(report["delivery_gaps"]["2"], ["missing_schema"])
        self.assertEqual(report["delivery_gaps"]["3"], ["missing_terms", "missing_petroleum_data"])
        self.assertEqual(report["delivery_gaps"]["4"], ["missing_petroleum_data"])

    def test_rejects_wrong_version_foreign_project_escape_and_duplicate_id(self):
        layers = {"1": {"project_url": page(101)}}
        row = self.deliveries["1"]["files"][0]
        for replacement in ({"url": page(102).replace("/view", "/download/terms")},
                            {"url": page(101, 2).replace("/view", "/download/terms")}, {"path": "../outside"}):
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                hc.checked_files({"1": {"family": "refinery", "files": [{**row, **replacement}]}}, layers, self.stage)
        self.write_inventory(duplicate=True)
        with self.assertRaises(ValueError):
            hc.read_inventory(self.inventory, "Layers", ["ID", "Title", "Project"])


if __name__ == "__main__":
    unittest.main()

