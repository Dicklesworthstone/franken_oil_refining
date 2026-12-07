"""Exact multi-period stock-flow envelopes and a jointly feasible witness."""
import copy
from fractions import Fraction
import itertools
import json
from pathlib import Path
import subprocess
import sys
import unittest

import crude_stock_flow as sf
import test_bd_312_1 as transport
import forl_forecast as ff


CASE = Path(__file__).resolve().parents[2] / "tests/fixtures/crude_stock_flow/turnaround.json"


class StockFlow(unittest.TestCase):
    def setUp(self):
        self.case = sf.read_case(CASE)

    def test_turnaround_receipts_carry_to_later_charge(self):
        a, b = sf.reconcile(self.case)["months"]
        self.assertEqual(a["flows"]["charge"], {"min": "0", "max": "0"})
        self.assertEqual(a["closing_stock"], {"min": "1000", "max": "1000"})
        self.assertEqual(b["flows"]["charge"], {"min": "1000", "max": "1000"})
        self.assertEqual(b["charge_thousand_barrels_per_day"]["min"], "250/7")
        self.assertEqual((a["days"], b["days"]), (31, 28))

    def test_backward_constraints_and_witness_agree_with_enumeration(self):
        self.case["opening_stock"] = ["0", "2"]
        for m in self.case["months"]:
            m.update(delivered_imports=["0", "2"], domestic_receipts=["0", "1"],
                     charge=["0", "3"], transfers_out="1", closing_stock=["0", "3"])
        self.case["months"][1]["closing_stock"] = "3"
        result = sf.reconcile(self.case)
        trajectories = []
        for initial in range(3):
            for first, second in itertools.product(itertools.product(range(3), range(2), range(4)), repeat=2):
                a = initial + first[0] + first[1] - first[2] - 1
                if 0 <= a <= 3 and a + second[0] + second[1] - second[2] - 1 == 3:
                    trajectories.append(((initial, a, *first), (a, 3, *second)))
        self.assertTrue(trajectories)
        for i, month in enumerate(result["months"]):
            for j, k in enumerate(("opening_stock", "closing_stock", "delivered_imports", "domestic_receipts", "charge")):
                domain = month[k] if k in ("opening_stock", "closing_stock") else month["flows"][k]
                values = [path[i][j] for path in trajectories]
                self.assertEqual(domain, {"min": str(min(values)), "max": str(max(values))})
            net_supply = [path[i][2] + path[i][3] - 1 for path in trajectories]
            self.assertEqual(month["net_supply_excluding_charge"],
                             {"min": str(min(net_supply)), "max": str(max(net_supply))})
            w = {k: Fraction(v) for k, v in month["feasible_path"].items()}
            self.assertEqual(w["closing_stock"], w["opening_stock"] + sum(w[k] for k in sf.IN) - sum(w[k] for k in sf.OUT))
        self.assertEqual(result["months"][0]["feasible_path"]["closing_stock"],
                         result["months"][1]["feasible_path"]["opening_stock"])

    def test_contradiction_reports_first_month_and_quantified_gap(self):
        self.case["months"][1]["charge"] = "1100.5"
        result = sf.reconcile(self.case)
        self.assertEqual(result["status"], "Infeasible")
        self.assertEqual(result["first_infeasible_month"], "2023-02")
        self.assertEqual(result["minimum_discrepancy"], "201/2")
        self.assertNotIn("months", result)

    def test_invalid_cases_refuse_without_silently_filling_flows(self):
        for mutate in (lambda c: c["months"][0].pop("losses"),
                       lambda c: c.update(unit="bbl/day"), lambda c: c.update(opening_stock="-1"),
                       lambda c: c["months"][0].update(charge=["7", "2"]),
                       lambda c: c["months"][1].update(period="2023-03"),
                       lambda c: c["months"][0].update(transfers_in=1.2)):
            case = copy.deepcopy(self.case)
            mutate(case)
            with self.assertRaises(ff.Refused) as caught:
                sf.reconcile(case)
            self.assertEqual(caught.exception.code, 902)

    def test_cli(self):
        cmd = [sys.executable, sf.__file__, "--case", str(CASE)]
        result = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual((result.returncode, json.loads(result.stdout)["code"]), (2, 919))
        result = subprocess.run(cmd + ["--cores","1","--mem-gb","1","--wall-min","1"], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["status"], "Feasible")


class CustomsBalance(unittest.TestCase):
    def setUp(self):
        # Reuse the real HTTP capture harness, content-addressed store and version selector.
        capture = transport.HttpCapture()
        self.addCleanup(capture.doCleanups)
        capture.setUp()
        self.capture = capture
        self.case = sf.read_case(CASE)
        self.case["opening_stock"] = "0"
        for month in self.case["months"]:
            month.update(delivered_imports="from_customs", closing_stock=["0", "2000"], charge="0")
        self.rows = []
        for period, value in (("2022-12", "60"), ("2023-01", "100"), ("2023-02", "40")):
            for kind, origin in (("CTY", "CTY_CA"), ("WORLD", "WORLD")):
                self.rows.append({"period": period, "originType": kind, "originId": origin, "gradeId": "HSO",
                                  "destinationType": "RP", "destinationId": "RP_3", "quantity": value,
                                  "quantity-units": "thousand barrels"})
        self.publish(self.rows)

    def publish(self, rows):
        self.capture.data = transport.payload(rows, "monthly")
        code, receipt = transport.call("fetch", *self.capture.args("SRC:EIA-09", transport.IMPORTS))
        self.assertEqual(code, 0, receipt)
        self.case["customs_source"] = {"url": receipt["url"], "as_of": receipt["utc"], "blake3": receipt["blake3"],
                                       "lag_weights": ["3/4", "1/4"]}

    def run_model(self):
        return sf.archived_case(self.case, self.capture.ledger, self.capture.store)

    def test_weighted_arrivals_replay_one_vintage_at_the_cli(self):
        case_path = self.capture.root / "case.json"
        case_path.write_text(json.dumps(self.case))
        result = subprocess.run([sys.executable, sf.__file__, "--case", str(case_path), "--store", self.capture.store,
                                 "--ledger", self.capture.ledger, *transport.BUDGET], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        report = json.loads(result.stdout)
        evidence = report["customs_source"]
        self.assertEqual(evidence["observed_customs_receipts"], {"2022-12": "60", "2023-01": "100", "2023-02": "40"})
        self.assertEqual([m["modeled_delivered_imports"] for m in evidence["modeled_deliveries"]], ["90", "55"])
        self.assertEqual(report["months"][1]["closing_stock"], {"min": "145", "max": "145"})
        self.assertEqual(report["case_digest"], ff.b3(ff.canonical(self.case)))
        self.assertNotEqual(report["case_digest"], report["physical_case_digest"])
        self.assertEqual(evidence["archive"]["blake3"], self.case["customs_source"]["blake3"])

    def test_missing_prior_month_and_conflicting_world_total_refuse(self):
        self.publish(self.rows[2:])
        with self.assertRaises(ff.Refused) as caught:
            self.run_model()
        self.assertEqual(caught.exception.code, 506)
        rows = copy.deepcopy(self.rows)
        rows[1]["quantity"] = "75"
        self.publish(rows)
        with self.assertRaises(ff.Refused) as caught:
            self.run_model()
        self.assertEqual(caught.exception.code, 902)

    def test_cutoff_pin_lag_and_delivery_contract_are_enforced(self):
        source = self.case["customs_source"]
        for updates, code in (({"as_of": "2020-01-01T00:00:00Z"}, 510), ({"blake3": "blake3:" + "a"*64}, 505),
                              ({"lag_weights": ["1/2"]}, 902), ({"lag_weights": []}, 902)):
            self.case["customs_source"] = dict(source, **updates)
            with self.subTest(updates=updates), self.assertRaises(ff.Refused) as caught:
                self.run_model()
            self.assertEqual(caught.exception.code, code)
        self.case["customs_source"] = source
        self.case["months"][0]["delivered_imports"] = "99"
        with self.assertRaises(ff.Refused):
            self.run_model()


    def publish_charge(self, rows):
        url = "https://api.eia.gov/v2/petroleum/pnp/inpt2/data/?frequency=monthly&data[0]=value"
        self.capture.data = transport.payload(rows, "monthly")
        code, receipt = transport.call("fetch", *self.capture.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        self.case["charge_source"] = {k: receipt[k] for k in ("url", "blake3")}
        self.case["charge_source"]["as_of"] = receipt["utc"]
        if "customs_source" in self.case:
            self.case["customs_source"]["as_of"] = receipt["utc"]
        for month in self.case["months"]:
            month["charge"] = "from_psm"

    @staticmethod
    def crude_rows(values=("80", "65"), area="R30"):
        return [{"period": period, "product": "EPC0", "process": "YIY", "duoarea": area, "units": "MBBL",
                 "series": f"MCRRO_{area}_1", "value": value}
                for period, value in zip(("2023-01", "2023-02"), values)]

    def test_reconcile_observed_charge_and_lagged_customs_at_one_cutoff(self):
        self.publish_charge(self.crude_rows())
        self.case["months"][1]["closing_stock"] = "0"
        report = self.run_model()
        self.assertEqual(report["status"], "Feasible")
        self.assertEqual([m["feasible_path"]["closing_stock"] for m in report["months"]], ["10", "0"])
        self.assertEqual(report["charge_source"]["observed_charge"], {"2023-01": "80", "2023-02": "65"})
        self.assertEqual(report["charge_source"]["series"], "MCRRO_R30_1")
        mismatched = "2025-01-01T00:00:00Z"
        self.case["customs_source"]["as_of"] = mismatched
        with self.assertRaises(ff.Refused) as caught:
            self.run_model()
        self.assertEqual(caught.exception.code, 902)

    def test_refinery_only_charge_replays_independently_of_customs(self):
        self.case.pop("customs_source")
        for month in self.case["months"]:
            month.update(delivered_imports="0", domestic_receipts=["0", "300000"], closing_stock="0")
        # Gulf Coast refinery-only series, EIA monthly history for January and February 2023.
        self.publish_charge(self.crude_rows(("252976", "224632")))
        report = self.run_model()
        self.assertEqual(report["status"], "Feasible")
        self.assertEqual([m["flows"]["domestic_receipts"]["min"] for m in report["months"]], ["252976", "224632"])
        self.assertEqual(report["charge_source"]["archive"]["blake3"], self.case["charge_source"]["blake3"])
        self.case["months"][0]["domestic_receipts"] = "250000"
        self.assertEqual(self.run_model()["minimum_discrepancy"], "2976")

    def test_charge_refuses_suppressed_or_wrong_series_basis_and_units(self):
        for updates, code in (({"value": "NA"}, 506), ({"units": "MBBL/D"}, 902),
                              ({"process": "YIR"}, 902), ({"series": "MCRRIP31"}, 506),
                              ({"duoarea": "R20"}, 902)):
            rows = self.crude_rows()
            rows[0].update(updates)
            self.publish_charge(rows)
            with self.subTest(updates=updates), self.assertRaises(ff.Refused) as caught:
                self.run_model()
            self.assertEqual(caught.exception.code, code)

    def test_us_charge_selects_national_total_without_summing_subregions(self):
        self.case.pop("customs_source")
        self.case["region"] = "US"
        for month in self.case["months"]:
            month.update(delivered_imports="0", domestic_receipts=["0", "100"], closing_stock="0")
        self.publish_charge(self.crude_rows(("1", "2")) + self.crude_rows(("30", "40"), "NUS"))
        result = self.run_model()
        self.assertEqual(result["charge_source"]["series"], "MCRRO_NUS_1")
        self.assertEqual(result["charge_source"]["observed_charge"], {"2023-01": "30", "2023-02": "40"})

    def publish_stocks(self, periods, *, series="MCRRSP31", process="SKR", table="typ"):
        url = f"https://api.eia.gov/v2/petroleum/stoc/{table}/data/?frequency=monthly&data[0]=value"
        rows = [{"period": p, "product": "EPC0", "process": process, "duoarea": "R30", "units": "MBBL",
                 "series": series, "value": v} for p, v in periods]
        self.capture.data = transport.payload(rows, "monthly")
        code, receipt = transport.call("fetch", *self.capture.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        self.case["stock_source"] = {k: receipt[k] for k in ("url", "blake3")}
        for key in ("stock_source", "customs_source", "charge_source"):
            if key in self.case:
                self.case[key]["as_of"] = receipt["utc"]
        self.case["opening_stock"] = "from_refinery_stocks"
        for month in self.case["months"]:
            month["closing_stock"] = "from_refinery_stocks"

    def test_refinery_stocks_and_charge_reconstruct_gulf_net_supply(self):
        # EIA monthly Gulf Coast series MCRRSP31 (refinery stocks) and MCRRO_R30_1 (net input).
        self.case.pop("customs_source")
        for month in self.case["months"]:
            month.update(delivered_imports=["0", "200000"], domestic_receipts=["0", "300000"])
        self.publish_charge(self.crude_rows(("252976", "224632")))
        self.publish_stocks([("2022-12", "45341"), ("2023-01", "46318"), ("2023-02", "45287")], table="ref")
        result = self.run_model()
        self.assertEqual(result["status"], "Feasible")
        first, second = result["months"]
        for month, stock_change, supply in ((first, "977", "253953"), (second, "-1031", "223601")):
            self.assertEqual(month["stock_change"], {"min": stock_change, "max": stock_change})
            self.assertEqual(month["net_supply_excluding_charge"], {"min": supply, "max": supply})
            self.assertNotEqual(month["flows"]["domestic_receipts"]["min"], month["flows"]["domestic_receipts"]["max"])
        self.assertEqual(result["stock_source"]["opening_observation_period"], "2022-12")
        self.assertEqual(result["stock_source"]["series"], "MCRRSP31")

    def test_three_pinned_archives_flow_through_one_joint_balance(self):
        self.publish_charge(self.crude_rows())
        self.publish_stocks([("2022-12", "8"), ("2023-01", "18"), ("2023-02", "8")])
        result = self.run_model()
        self.assertEqual(result["status"], "Feasible")
        self.assertEqual([m["feasible_path"]["closing_stock"] for m in result["months"]], ["18", "8"])
        for source in ("charge_source", "customs_source", "stock_source"):
            self.assertEqual(result[source]["archive"]["blake3"], self.case[source]["blake3"])
        self.publish_stocks([("2022-12", "8"), ("2023-01", "20"), ("2023-02", "8")])
        self.assertEqual(self.run_model()["minimum_discrepancy"], "2")

    def test_missing_prior_stock_or_another_inventory_boundary_refuses(self):
        rows = [("2023-01", "18"), ("2023-02", "8")]
        for opts, code in (({}, 506), ({"series": "MCRSFP31"}, 506), ({"process": "SAE"}, 902)):
            self.publish_stocks(rows, **opts)
            with self.subTest(opts=opts), self.assertRaises(ff.Refused) as caught:
                self.run_model()
            self.assertEqual(caught.exception.code, code)
        self.case["opening_stock"] = "8"
        with self.assertRaises(ff.Refused) as caught:
            self.run_model()
        self.assertEqual(caught.exception.code, 902)

if __name__ == "__main__":
    unittest.main()
