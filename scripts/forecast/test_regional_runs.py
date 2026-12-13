"""Regional crude-run allocation under stock, capacity and aggregate constraints."""
import contextlib
import copy
from fractions import Fraction
import io
import json
from pathlib import Path
import tempfile
import unittest

import regional_runs as runs
import forl_forecast as ff


def cohort(capacity="3000", supply="120"):
    return {"capacity_bbl_per_calendar_day": capacity, "utilization_ceiling": "1",
            "opening_stock": "0", "closing_stock": ["0", supply], "delivered_imports": supply,
            "domestic_receipts": "0", "transfers_in": "0", "transfers_out": "0", "losses": "0"}


def proxy(observed, weight="1", slope="1", intercept="0"):
    return dict(slope=slope, intercept=intercept, observed=observed, weight=weight)


def case(*rows, control="90", period="2024-09"):
    return dict(schema=runs.SCHEMA, period=period, region="PADD 3", unit="thousand barrels",
                regional_charge=control, cohorts=list(rows))


class RegionalRuns(unittest.TestCase):
    def test_weighted_optimum_and_sharp_physical_bounds(self):
        a, b = cohort("2000"), cohort()
        a["proxies"], b["proxies"] = [proxy("1/2")], [proxy("2", weight="4")]
        declared = case(a, b)
        original = copy.deepcopy(declared)
        fit = runs.solve(declared)
        self.assertEqual(declared, original)
        self.assertEqual(fit["status"], "Feasible")
        self.assertEqual(fit["weighted_squared_error"], "1/5")
        first, second = fit["cohorts"]
        self.assertEqual([first["selected_charge"], second["selected_charge"]], ["27", "63"])
        self.assertEqual(first["proxy_residuals"], ["2/5"])
        self.assertEqual(second["proxy_residuals"], ["1/10"])
        self.assertEqual(first["feasible_charge"], {"min": "0", "max": "60"})
        self.assertEqual(second["feasible_charge"], {"min": "30", "max": "90"})
        self.assertEqual([c["stock_flow_witness"]["closing_stock"] for c in (first, second)], ["93", "57"])

    def test_multiple_proxies_reversed_slope_and_unmeasured_cohorts(self):
        a, b, c = cohort(), cohort(), cohort()
        a["proxies"] = [proxy("7", slope="2", intercept="3"), proxy("1", slope="-1", intercept="3")]
        fitted = runs.solve(case(a, b, c))
        self.assertEqual([v["selected_charge"] for v in fitted["cohorts"]], ["60", "30", "0"])
        self.assertEqual(fitted["weighted_squared_error"], "0")
        b["capacity_bbl_per_calendar_day"] = c["capacity_bbl_per_calendar_day"] = "0"
        constrained = runs.solve(case(a, b, c))
        self.assertEqual(constrained["weighted_squared_error"], "5")

    def test_turnaround_stores_imports_while_other_cohort_charges(self):
        a, b = cohort("0", "1000"), cohort("12000", "20")
        a["closing_stock"] = "1000"
        b["opening_stock"], b["closing_stock"] = "80", "10"
        report = runs.solve(case(a, b))
        self.assertEqual(report["fit_basis"], "FeasibleWitnessOnly")
        self.assertEqual([v["selected_charge"] for v in report["cohorts"]], ["0", "90"])
        self.assertEqual(report["cohorts"][0]["stock_flow_witness"]["delivered_imports"], "1000")

    def test_calendar_days_capacity_utilization_and_regional_infeasibility(self):
        a = cohort("1000")
        a["utilization_ceiling"] = "1/2"
        for month, max_run in (("2023-02","14"), ("2024-02","29/2"), ("2024-01","31/2")):
            with self.subTest(month=month):
                r = runs.solve(case(a, control="20", period=month))
                self.assertEqual(r["feasible_regional_charge"], {"min": "0", "max": max_run})
                self.assertEqual(Fraction(r["discrepancy_volume"]), 20-Fraction(max_run))
        a["closing_stock"] = "0"
        self.assertEqual(runs.solve(case(a))["reason"], "CohortStockAndCapacityConflict")

    def test_both_signs_of_regional_discrepancy(self):
        a = cohort()
        a["closing_stock"] = ["70", "80"]
        for control, gap in (("10", "30"), ("60", "10")):
            with self.subTest(control=control):
                r = runs.solve(case(a, control=control))
                self.assertEqual(r["reason"], "RegionalChargeOutsideFeasibleRange")
                self.assertEqual(r["discrepancy_volume"], gap)

    def test_invalid_assumptions_and_cli(self):
        for key, value in (("utilization_ceiling", 1.0), ("proxies", [proxy("1", "0")]), ("proxies", {})):
            r = cohort()
            r[key] = value
            with self.assertRaises(ff.Refused):
                runs.solve(case(r))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "case.json"
            path.write_text(json.dumps(case(cohort())))
            capture = io.StringIO()
            with contextlib.redirect_stdout(capture):
                self.assertEqual(runs.main(["--case", str(path), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            self.assertEqual(json.loads(capture.getvalue())["cohorts"][0]["selected_charge"], "90")


if __name__ == "__main__":
    unittest.main()
