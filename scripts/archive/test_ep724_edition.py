"""Run the STB supplementary archive command against a changing publisher index."""
import io
import json
from pathlib import Path
import subprocess
import sys
import unittest
import zipfile

import ep724_edition as edition
from test_bd_003 import BUDGET, Case, readb


class SupplementaryEditions(unittest.TestCase):
    def setUp(self):
        self.c = Case(self._testMethodName)
        self.addCleanup(self.c.site.close)
        self.c.variant(replace={"b.pdf": b"<html>gone</html>"})
        rc, out, err = self.c.capture("--snapshot-id", "WK0-10", "--source-id", "FED-25",
                                      "--mirror-url", self.c.site.url + "/terms.html")
        self.assertEqual(rc, 5, out + err)
        self.registry = self.c.registry
        self.original = readb(self.registry)
        self.name = "EP724 Consolidated Data through 2026-12-16.xlsx"

    def sweep(self):
        run = subprocess.run([sys.executable, edition.__file__, "--intake", self.c.intake,
                              "--registry", self.registry, "--evidence", self.c.evidence, *BUDGET],
                             capture_output=True, text=True)
        self.assertIn(run.returncode, (0, 5), run.stderr)
        result = json.loads(run.stdout)
        self.assertFalse(result["row_rewritten"])
        self.assertEqual(readb(self.registry), self.original)
        return run.returncode, Path(result["receipt"])

    def test_editions_preserve_the_snapshot_and_each_prior_sweep(self):
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w") as z:
            z.writestr("[Content_Types].xml", "<Types/>")
            z.writestr("xl/workbook.xml", "<workbook/>")
        link = f'<a href="{self.name.replace(" ", "%20")}">All Class I</a>'
        self.c.variant(extra={self.name: buf.getvalue()}, index_append=link)
        rc, first = self.sweep()
        self.assertEqual(rc, 0)
        report = json.loads(first.read_text())
        self.assertEqual(report["status"], "Captured")
        self.assertEqual(len(report["editions"]), 1)
        entry = report["editions"][0]
        self.assertEqual(entry["through_date"], "2026-12-16")
        blob = edition.archive.blob_path(self.c.intake, entry["blake3"])
        self.assertEqual(readb(blob), buf.getvalue())
        self.assertEqual(report["missing"], [])
        self.assertEqual(len(first.with_name("manifest.txt").read_text().splitlines()), 1)

        # Keep the ZIP directory and workbook filenames intact but damage a sheet's bytes.
        damaged = buf.getvalue().replace(b"<workbook/>", b"!workbook/>", 1)
        self.c.variant(extra={self.name: damaged}, index_append=link)
        rc, later = self.sweep()
        self.assertEqual(rc, 5)
        self.assertNotEqual(first, later)
        partial = json.loads(later.read_text())
        self.assertEqual(partial["status"], "Partial")
        self.assertEqual(len(partial["missing"]), 1)
        self.assertNotIn("blake3", partial["editions"][0])
        self.assertEqual(json.loads(first.read_text()), report)

    def test_unrecognized_index_does_not_claim_capture(self):
        rc, receipt = self.sweep()
        self.assertEqual(rc, 5)
        self.assertTrue(json.loads(receipt.read_text())["missing"])


if __name__ == "__main__":
    unittest.main()
