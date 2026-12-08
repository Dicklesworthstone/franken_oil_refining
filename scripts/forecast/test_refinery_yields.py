"""Replay publisher yield rows, regional identity, suppression and processing gain sign."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_workbook_archive as archive
import forl_forecast as ff
import refinery_yields as yields


# Compact BIFF extract of the PADD 3 publisher workbook, retaining source headers,
# the January 1993 and September 2026 observations. Use no network at test time.
FIXTURE = Path(__file__).resolve().parents[2] / "tests/fixtures/refinery_yields/gulf-coast.xls"
STAMP = "2026-12-01T00:00:00Z"


class RegionalYields(unittest.TestCase):
    def setUp(self):
        clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.ledger, self.store = Path(tmp.name) / "ledger", Path(tmp.name) / "store"

    def put(self, stamp=STAMP, suffix=b""):
        response = {"url": yields.source_url("PADD 3"), "http_status": 200, "time_basis": "response_complete",
                    "utc": stamp, "response_headers": {}}
        with mock.patch.object(archive.transport, "fetch_bytes", return_value=(FIXTURE.read_bytes() + suffix, response)):
            return yields.fetch(self.ledger, self.store, "PADD 3")

    def read(self, first="2026-09", last="2026-09", cutoff=STAMP):
        return yields.as_of(self.ledger, self.store, "PADD 3", first, last, cutoff)

    def test_actual_product_slate_rounding_and_signed_control(self):
        receipt = self.put()
        report = self.read()
        self.assertEqual(report["archive"], receipt)
        row = report["months"][0]
        self.assertEqual(row["product_yields_pct"]["motor_gasoline"], "42.5")
        self.assertEqual(row["product_yields_pct"]["distillate"], "32.6")
        self.assertEqual(row["processing_gain_pct"], "5.4")
        self.assertEqual(row["published_gain_negative_loss_positive_pct"], "-5.4")
        self.assertEqual(row["reported_product_count"], 16)
        self.assertEqual(row["reported_product_sum_pct"], "105.7")
        self.assertEqual(row["product_sum_minus_gain_minus_100_pp"], "0.3")
        self.assertEqual(row["yield_basis"], "CrudeHydrogenOtherHydrocarbonsNetUnfinished")

    def test_missing_historical_yields_retain_separate_control(self):
        self.put()
        january, missing = self.read("1993-01", "1993-02")["months"]
        self.assertIsNone(january["product_yields_pct"]["hydrocarbon_gas_liquids"])
        self.assertEqual(january["processing_gain_pct"], "6.3")
        self.assertIsNone(january["reported_product_sum_pct"])
        self.assertEqual(january["yield_basis"], "CrudeAndNetUnfinished")
        self.assertEqual(missing["reported_product_count"], 0)
        self.assertIsNone(missing["processing_gain_pct"])

    def test_replay_first_fetch_revisions_and_tampered_payload(self):
        original = self.put()
        later = self.put("2026-12-02T00:00:00Z", b"revised")
        self.assertNotEqual(original["blake3"], later["blake3"])
        self.assertEqual(self.read()["archive"]["blake3"], original["blake3"])
        self.assertEqual(self.read(cutoff=later["utc"])["archive"]["blake3"], later["blake3"])
        with self.assertRaises(ff.Refused) as caught:
            self.read(cutoff="2026-11-30T23:59:59Z")
        self.assertEqual(caught.exception.code, 510)
        (self.store / original["blake3"][7:]).write_bytes(b"broken")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 505)

    def test_refuse_invalid_region_payload_and_lookahead(self):
        for region, data in (("PADD 2", FIXTURE.read_bytes()), ("US", b"broken")):
            with self.assertRaises(ff.Refused) as caught:
                yields.read_workbook(data, region)
            self.assertEqual(caught.exception.code, 902)
        self.put("2026-09-30T00:00:00Z")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 510)

    def test_padd_four_publisher_exceptions(self):
        columns = yields.columns("PADD 4")
        self.assertEqual(columns["MLURY_R40_0"][0], "lubricants")
        self.assertNotIn("MLURYP43", columns)
        self.assertEqual(columns["MPGRYP43"][1], "Rocky Mountains (PADD 4) Refinery Processing Gain (Percent)")

    def test_command_line_budget_and_replay(self):
        self.put()
        args = ["as-of", "--region", "PADD 3", "--ledger", str(self.ledger), "--store", str(self.store),
                "--as-of", STAMP, "--start", "2026-09", "--end", "2026-09"]
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args), 2)
        self.assertEqual(json.loads(output.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
        self.assertEqual(json.loads(output.getvalue())["months"][0]["reported_product_count"], 16)


    def calibration_case(self):
        row = self.read()["months"][0]
        inputs = dict.fromkeys(yields.MODERN_INPUTS, "0")
        inputs.update(crude="85", hydrogen="2", other_hydrocarbons="6", net_unfinished_oils="7",
                      natural_gas_liquids="4", fuel_ethanol="6", other_oxygenates="3",
                      net_motor_gasoline_blend="-1", net_aviation_gasoline_blend="0.2", renewables_except_ethanol="1.4")
        products = dict(row["product_yields_pct"])
        # Independent rounding leaves products 0.3 pp above the processing control.
        products.update(motor_gasoline="54.5", aviation_gasoline="0.3", distillate="34.0")
        return {"schema": "forl.regional.yield-calibration-case.v1", "region": "PADD 3",
                "tolerance_pp": {k: "0.3" if k == yields.GAIN else "0" for k in yields.METRICS},
                "months": {"2026-09": {"inputs_kbbl": inputs, "net_product_kbbl": products}},
                "hindcasts": [{"start": "2027-01", "end": "2027-03", "as_of": "2026-12-08T00:00:00Z"}]}

    def test_calibration_cli_uses_adjusted_net_products_and_exact_tolerances(self):
        self.put()
        case = self.calibration_case()
        path = self.ledger.parent / "model.json"
        path.write_text(json.dumps(case))
        args = ["calibrate", "--case", str(path), "--region", "PADD 3", "--start", "2026-09", "--end", "2026-09",
                "--as-of", STAMP, "--ledger", str(self.ledger), "--store", str(self.store),
                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args), 0)
        result = json.loads(output.getvalue())
        month = result["months"][0]
        self.assertEqual(month["modeled_yield_base_kbbl"], "100")
        self.assertEqual([month["comparisons"][k]["residual_pp"] for k in ("motor_gasoline", "aviation_gasoline", "distillate")],
                         ["0", "0", "0"])
        self.assertEqual(month["comparisons"]["processing_gain"]["residual_pp"], "3/10")
        self.assertEqual(result["status"], "WithinTolerance")
        case["tolerance_pp"][yields.GAIN] = "0.29"
        path.write_text(json.dumps(case))
        with contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(yields.main(args), 3)
        result2 = json.loads(output.getvalue())
        self.assertEqual(result2["outside_tolerance"], [["2026-09", "processing_gain"]])
        self.assertEqual(result["window_blake3"], result2["window_blake3"])
        self.assertNotEqual(result["case_blake3"], result2["case_blake3"])

    def test_legacy_basis_and_unpublished_control_are_distinct_from_zero(self):
        self.put()
        observed = self.read("1993-01", "1993-01")
        inputs = dict(crude="80", net_unfinished_oils="20", natural_gas_liquids="5",
                      other_hydrocarbons_and_oxygenates="3", net_motor_gasoline_blend="-2")
        products = dict.fromkeys(yields.PRODUCTS, "0")
        products.update(motor_gasoline="50", aviation_gasoline="5", kerosene="-1")
        model = {"inputs_kbbl": inputs, "net_product_kbbl": products}
        base, net = yields.model_volumes("1993-01", model)
        self.assertEqual((base, net["motor_gasoline"], net["aviation_gasoline"], net["kerosene"]), (100, 44, 5, -1))
        case = self.calibration_case()
        case.update(months={"1993-01": model}, tolerance_pp=dict.fromkeys(yields.METRICS, "100"))
        report = yields.evaluate(observed, case)
        self.assertEqual(report["status"], "IncompleteCoverage")
        self.assertIn(["1993-01", "hydrocarbon_gas_liquids"], report["unavailable"])
        self.assertEqual(report["months"][0]["comparisons"]["hydrocarbon_gas_liquids"]["residual_pp"], None)
        inputs.update(crude="0", net_unfinished_oils="-10")
        with self.assertRaises(ff.Refused):
            yields.model_volumes("1993-01", model)

    def test_no_calibration_on_scored_months_or_past_a_hindcast_decision(self):
        self.put()
        report = self.read()
        for h in ({"start": "2026-09", "end": "2026-12", "as_of": STAMP},
                  {"start": "2027-01", "end": "2027-02", "as_of": "2026-11-01T00:00:00Z"},
                  {"start": "2027-01", "end": "2027-03", "as_of": "2027-02-01T00:00:00Z"}):
            with self.subTest(h=h):
                case = self.calibration_case()
                case["hindcasts"].append(h)
                with self.assertRaises(ff.Refused) as caught:
                    yields.evaluate(report, case)
                self.assertEqual(caught.exception.code, 510)

    def test_only_complete_single_region_cases_with_signed_net_inputs(self):
        self.put()
        for replace in ("region", "month", "product", "input", "invalid_quantity", "missing_tolerance"):
            with self.subTest(replace=replace):
                case = self.calibration_case()
                model = case["months"]["2026-09"]
                if replace == "region":
                    case["region"] = "US"
                elif replace == "month":
                    case["months"]["2026-10"] = model
                elif replace == "product":
                    del model["net_product_kbbl"]["kerosene"]
                elif replace == "input":
                    model["inputs_kbbl"]["crude"] = "-1"
                elif replace == "invalid_quantity":
                    model["inputs_kbbl"]["crude"] = 100.0
                else:
                    del case["tolerance_pp"]["kerosene"]
                with self.assertRaises(ff.Refused):
                    yields.evaluate(self.read(), case)


    def ensemble_case(self):
        inputs1, inputs2 = (dict.fromkeys(yields.MODERN_INPUTS, "0") for _ in range(2))
        inputs1["crude"], inputs2["crude"] = "50", "150"
        net1, net2 = (dict.fromkeys(yields.PRODUCTS, "0") for _ in range(2))
        net1["motor_gasoline"], net2["motor_gasoline"] = "25", "52.5"
        return {"schema": "forl.regional.yield-ensemble-case.v1", "region": "PADD 3",
                "configurations": ["A", "B"], "tolerance_pp": dict(dict.fromkeys(yields.METRICS, "500"), motor_gasoline="0"),
                "months": {"2026-09": {"A": {"inputs_kbbl": inputs1, "net_product_kbbl": net1},
                                      "B": {"inputs_kbbl": inputs2, "net_product_kbbl": net2}}},
                "hindcasts": [{"start": "2027-01", "end": "2027-02", "as_of": "2026-12-08T00:00:00Z"}]}

    def test_fit_unequal_denominators_and_nonzero_interval_endpoints(self):
        self.put()
        case = self.ensemble_case()
        path = self.ledger.parent / "ensemble.json"
        path.write_text(json.dumps(case))
        with contextlib.redirect_stdout(io.StringIO()) as output:
            status = yields.main(["fit", "--region", "PADD 3", "--start", "2026-09", "--end", "2026-09",
                                  "--as-of", STAMP, "--case", str(path), "--ledger", str(self.ledger),
                                  "--store", str(self.store), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        self.assertEqual(status, 0)
        report = json.loads(output.getvalue())
        self.assertEqual(report["feasible_weight"], {"min": "3/4", "max": "3/4"})
        self.assertEqual(report["endpoint_witnesses"][0]["months"][0]["yield_basis_kbbl"], "75")
        self.assertEqual(report["endpoint_witnesses"][0]["months"][0]["modeled_pct"]["motor_gasoline"], "85/2")
        case["tolerance_pp"]["motor_gasoline"] = "2.5"
        fit = yields.fit_ensemble(self.read(), case)
        self.assertEqual(fit["feasible_weight"], {"min": "3/5", "max": "6/7"})
        self.assertEqual([v["months"][0]["modeled_pct"]["motor_gasoline"] for v in fit["endpoint_witnesses"]], ["40", "45"])

    def test_fit_requires_one_weight_across_months_and_all_products(self):
        self.put()
        case = self.ensemble_case()
        report = self.read()
        # A second synthetic month individually fits a different weight.
        import copy
        october = copy.deepcopy(report["months"][0])
        october["period"], october["product_yields_pct"]["motor_gasoline"] = "2026-10", "35"
        report["months"].append(october)
        case["months"]["2026-10"] = copy.deepcopy(case["months"]["2026-09"])
        fit = yields.fit_ensemble(report, case)
        self.assertEqual(fit["status"], "Infeasible")
        self.assertEqual(fit["binding_constraints"]["minimum"]["period"], "2026-09")
        self.assertEqual(fit["binding_constraints"]["maximum"]["period"], "2026-10")
        case["tolerance_pp"]["processing_gain"] = "0"
        failed = yields.fit_ensemble(self.read(), {**case, "months": {"2026-09": case["months"]["2026-09"]}})
        self.assertEqual(failed["status"], "Infeasible")
        self.assertEqual(failed["conflicting_constraint"]["metric"], "processing_gain")

    def test_partial_or_no_observations_and_scored_window_guard(self):
        self.put()
        case = self.ensemble_case()
        obs = self.read()
        obs["months"][0]["product_yields_pct"]["motor_gasoline"] = None
        fit = yields.fit_ensemble(obs, case)
        self.assertEqual(fit["status"], "IncompleteCoverage")
        self.assertEqual(fit["unavailable"], [["2026-09", "motor_gasoline"]])
        self.assertEqual(fit["feasible_weight"], {"min": "0", "max": "1"})
        obs["months"][0] = yields.observed_month("2026-09", {})
        self.assertEqual(yields.fit_ensemble(obs, case)["observed_comparisons"], 0)
        for h, code in (([], 902), ([{"start":"2026-09", "end":"2026-11", "as_of":STAMP}], 510)):
            case["hindcasts"] = h
            with self.assertRaises(ff.Refused) as caught:
                yields.fit_ensemble(obs, case)
            self.assertEqual(caught.exception.code, code)


if __name__ == "__main__":
    unittest.main()
