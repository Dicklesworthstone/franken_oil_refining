"""Full CLI replay from pinned EIA district charge and stocks into cohort allocation."""
import contextlib
import copy
import io
import json
import unittest

import forl_forecast as ff
import regional_runs as runs
import test_eia_refinery_controls as fixtures
from test_regional_run_window import case, group, month


class RegionalArchiveCase(unittest.TestCase):
    def setUp(self):
        self.inputs = fixtures.RefineryWorkbooks()
        self.addCleanup(self.inputs.doCleanups)
        self.inputs.setUp()
        self.charge = self.inputs.capture("charge")["blake3"]
        self.stock = self.inputs.capture("stocks")["blake3"]
        bound = ["0", "20"]
        self.case = case(month("2024-01", "from_psm", group(bound, bound, "10"), group(bound, bound)),
                         month("2024-02", "from_psm", group(bound, bound), group(bound, bound, "10")))
        self.case["regional_stocks"] = "from_psm"
        self.case["regional_control_source"] = dict(as_of=fixtures.EARLY, charge_digest=self.charge, stock_digest=self.stock)

    def run_cli(self, c):
        path = self.inputs.ledger.parent / "case.json"
        path.write_text(json.dumps(c))
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = runs.main(["--case", str(path), "--ledger", str(self.inputs.ledger),
                                "--store", str(self.inputs.store), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        return status, json.loads(output.getvalue())

    def test_archived_shutdown_then_stock_draw_and_later_revision(self):
        status, r = self.run_cli(self.case)
        self.assertEqual(status, 0)
        self.assertEqual(r["case_digest"], ff.b3(ff.canonical(self.case)))
        self.assertNotEqual(r["physical_case_digest"], r["case_digest"])
        self.assertEqual(r["regional_stocks"], {"opening": "0", "closings": ["10", "0"]})
        self.assertEqual(r["regional_control_source"]["stocks"]["archive"]["blake3"], self.stock)
        self.assertEqual([m["regional_charge"] for m in r["months"]], ["0", "20"])
        self.assertEqual([c["selected_charge"] for c in r["months"][1]["cohorts"]], ["10", "10"])
        revision = self.inputs.capture("charge", fixtures.LATE, "charge-revised")["blake3"]
        self.assertEqual(self.run_cli(self.case)[1], r)
        later = copy.deepcopy(self.case)
        later["regional_control_source"]["as_of"] = fixtures.LATE
        self.assertEqual(self.run_cli(later)[0], 8)
        later["regional_control_source"]["charge_digest"] = revision
        code, report = self.run_cli(later)
        self.assertEqual((code, report["status"]), (3, "Infeasible"))

    def test_pins_early_cutoff_and_observation_markers(self):
        wrong = copy.deepcopy(self.case)
        wrong["regional_control_source"]["stock_digest"] = "blake3:" + "0"*64
        self.assertEqual(self.run_cli(wrong)[0], 8)
        early = copy.deepcopy(self.case)
        early["regional_control_source"]["as_of"] = "2024-04-01T00:00:00Z"
        self.assertEqual(self.run_cli(early)[0], 3)
        mixed = copy.deepcopy(self.case)
        mixed["months"][1]["regional_charge"] = "20"
        self.assertNotEqual(self.run_cli(mixed)[0], 0)

    def test_single_month_fit_with_only_published_charge(self):
        row = self.case["months"][1]
        c = dict(schema=runs.SCHEMA, region="PADD 3", unit="thousand barrels", **row)
        c["regional_control_source"] = dict(as_of=fixtures.EARLY, charge_digest=self.charge)
        code, r = self.run_cli(c)
        self.assertEqual(code, 0)
        self.assertEqual(r["regional_charge"], "20")
        self.assertEqual(r["regional_control_source"]["charge"]["series"], "MCRRO_R30_1")


if __name__ == "__main__":
    unittest.main()
