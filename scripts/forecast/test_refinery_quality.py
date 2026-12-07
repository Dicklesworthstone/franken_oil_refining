"""Replay PSM crude-quality observations through a real HTTP capture, CAS, ledger and CLI."""
import copy
import datetime as dt
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest import mock

import eia_vintages as eia
import forl_forecast as ff
import refinery_quality as quality
import test_bd_312_1 as transport


URL = "https://api.eia.gov/v2/petroleum/pnp/crq/data/?frequency=monthly&data[0]=value"
APRIL = dt.datetime(2023, 4, 30, 12, tzinfo=dt.timezone.utc)
JUNE = dt.datetime(2023, 6, 1, tzinfo=dt.timezone.utc)


def gulf_rows():
    # EIA DNav MCRAPP32 and MCRS1P32, January–March 2023.
    rows = []
    for date, gravity, sulfur in (("2023-01", "34.20", "1.17"), ("2023-02", "33.63", "1.24"),
                                  ("2023-03", "33.99", "1.24")):
        for series, proc, unit, value in (("MCRAPP32", "YCG", "D", gravity), ("MCRS1P32", "YCS", "%", sulfur)):
            rows.append({"period": date, "series": series, "product": "EPC0", "process": proc, "duoarea": "R30",
                         "units": unit, "value": value})
    return rows


class RefineryQuality(unittest.TestCase):
    def setUp(self):
        self.archive = transport.HttpCapture()
        self.addCleanup(self.archive.doCleanups)
        self.archive.setUp()

    def capture(self, rows, stamp=APRIL, url=URL):
        self.archive.data = transport.payload(rows, "monthly")
        with mock.patch.object(ff, "now", return_value=stamp):
            code, receipt = transport.call("fetch", *self.archive.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        return receipt

    def report(self, **kwargs):
        args = dict(region="PADD 3", start="2023-01", end="2023-03", cutoff=ff.iso(APRIL), quality_url=URL,
                    store=self.archive.store, ledger=self.archive.ledger)
        return quality.report(**dict(args, **kwargs))

    def test_published_gulf_quality_from_the_cli(self):
        receipt = self.capture(gulf_rows())
        cmd = [sys.executable, quality.__file__, "--region", "PADD 3", "--start", "2023-01", "--end", "2023-02",
               "--quality-url", URL, "--as-of", ff.iso(APRIL), "--store", self.archive.store,
               "--ledger", self.archive.ledger]
        missing = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual((missing.returncode, json.loads(missing.stdout)["code"]), (2, 919))
        run = subprocess.run([*cmd, *transport.BUDGET], capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        report = json.loads(run.stdout)
        self.assertEqual(report["months"][0]["api_gravity"], "34.20")
        self.assertEqual(report["paired_months"], 2)
        self.assertEqual(report["change_first_to_last"], {"api_degrees": "-0.57", "sulfur_percentage_points": "0.07"})
        self.assertEqual(report["months"][1]["change_from_preceding_month"], report["change_first_to_last"])
        self.assertEqual(report["quality_source"]["archive"]["blake3"], receipt["blake3"])

    def test_withheld_absent_and_zero_have_different_meanings(self):
        rows = gulf_rows()
        rows[1]["value"] = "0"
        rows[2]["value"] = "W"
        del rows[3]
        rows[-1]["value"] = "-"
        self.capture(rows)
        report = self.report()
        self.assertEqual(report["paired_months"], 1)
        jan, feb, mar = report["months"]
        self.assertEqual((jan["sulfur_percent"], jan["status"]["sulfur_percent"]), ("0", "Reported"))
        self.assertEqual(feb["status"], {"api_gravity": "Withheld", "sulfur_percent": "Absent"})
        self.assertEqual(mar["status"]["sulfur_percent"], "Unreported")
        self.assertIsNone(mar["change_from_preceding_month"]["api_degrees"])
        self.assertEqual(report["change_first_to_last"], {"api_degrees": "-0.21", "sulfur_percentage_points": None})

    def test_national_series_and_irrelevant_regions(self):
        region = gulf_rows()[:2]
        national = [dict(region[0], duoarea="NUS", series="MCRAPUS2", value="-1.01"),
                    dict(region[1], duoarea="NUS", series="MCRS1US2", value="0.50")]
        self.capture(region + national)
        report = self.report(region="US", end="2023-01")
        self.assertEqual((report["paired_months"], report["months"][0]["api_gravity"]), (1, "-1.01"))
        self.assertEqual(report["quality_source"]["series"], {"api_gravity": "MCRAPUS2", "sulfur_percent": "MCRS1US2"})
        with self.assertRaises(ff.Refused) as caught:
            self.report(region="PADD 1")
        self.assertEqual(caught.exception.code, 506)

    def test_forbid_wrong_dimensions_units_and_impossible_domain(self):
        for index, update in ((0, {"duoarea": "R20"}), (0, {"product": "EPM0"}), (0, {"process": "YCS"}),
                              (0, {"units": "%"}), (0, {"value": "-131.5"}), (1, {"units": "D"}),
                              (1, {"value": "100.01"})):
            with self.subTest(update=update):
                rows = gulf_rows()
                rows[index].update(update)
                snapshot = eia.parse_payload(transport.payload(rows, "monthly"), URL, quality.SOURCE)
                snapshot["archive"] = {"utc": ff.iso(APRIL)}
                with self.assertRaises(ff.Refused) as caught:
                    quality.quality_rows("PADD 3", URL, snapshot, ["2023-01"])
                self.assertEqual(caught.exception.code, 902)

    def test_real_archive_selection_and_payload_authentication(self):
        rows = gulf_rows()
        early = self.capture(rows)
        changed = copy.deepcopy(rows)
        changed[2]["value"] = "33.69"
        late = self.capture(changed, JUNE)
        self.assertEqual(self.report()["months"][1]["api_gravity"], "33.63")
        now = self.report(cutoff=ff.iso(JUNE))
        self.assertEqual(now["months"][1]["api_gravity"], "33.69")
        self.assertEqual(now["quality_source"]["archive"]["blake3"], late["blake3"])
        path = Path(self.archive.store) / early["blake3"][7:]
        path.write_bytes(path.read_bytes() + b"changed")
        with self.assertRaises(ff.Refused) as caught:
            self.report()
        self.assertEqual(caught.exception.code, 505)

    def test_refuse_wrong_table_and_partial_month(self):
        other = URL.replace("pnp/crq", "pnp/inpt2")
        self.capture(gulf_rows(), url=other)
        with self.assertRaises(ff.Refused) as caught:
            self.report(quality_url=other)
        self.assertEqual(caught.exception.code, 902)
        self.capture(gulf_rows(), dt.datetime(2023, 2, 15, tzinfo=dt.timezone.utc))
        for args in ({}, {"end": "2023-04"}, {"cutoff": "2019-01-01T00:00:00Z"}):
            with self.subTest(args=args), self.assertRaises(ff.Refused) as caught:
                self.report(**args)
            self.assertEqual(caught.exception.code, 510)


if __name__ == "__main__":
    unittest.main()
