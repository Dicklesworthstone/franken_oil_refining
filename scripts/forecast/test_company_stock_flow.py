"""Feed pinned regional import controls into the physical crude stock-and-charge balance."""
import contextlib
import copy
import datetime as dt
from fractions import Fraction
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import crude_stock_flow as stock
import eia_company_imports as company
import eia_crude_import_totals as totals
import eia_workbook_archive as archive
import forl_forecast as ff
from test_eia_company_imports import row, workbook
from test_eia_crude_import_totals import FIXTURES


AUG, SEP = "2026-08", "2026-09"
AUGUST_PADD3 = 57577  # Published processing-district volume in the retained XLS fixture.
CUTOFF = "2026-12-01T00:00:00Z"


class CompanyStockFlow(unittest.TestCase):
    def setUp(self):
        clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        clock.start()
        self.addCleanup(clock.stop)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.ledger = Path(temp.name) / "ledger"
        self.store = Path(temp.name) / "store"

        def capture(url, data, fetch):
            response = dict(url=url, http_status=200, time_basis="response_complete", utc=CUTOFF, response_headers={})
            with mock.patch.object(archive.transport, "fetch_bytes", return_value=(data, response)):
                return fetch()["blake3"]

        self.company_digests = {}
        for month, period in ((8, AUG), (9, SEP)):
            date = dt.date(2026, month, 1)
            rows = [row(1, RPT_PERIOD=date, PCOMP_PADD=3, QUANTITY=23),
                    row(2, RPT_PERIOD=date, PCOMP_PADD=None, QUANTITY=7,
                        PCOMP_RNAM="UNKNOWN PROCESSOR-IL", PCOMP_SITEID=2378),
                    row(3, RPT_PERIOD=date, PCOMP_PADD=7, QUANTITY=3)]
            self.company_digests[period] = capture(
                company.source_url(period), workbook(rows),
                lambda: company.fetch_input(self.ledger, self.store, period))
        data = (FIXTURES / "processing.xls").read_bytes()
        self.aggregate_digest = capture(totals.URLS["processing"], data,
                                        lambda: totals.fetch(self.ledger, self.store, "processing"))

    def case(self, periods=(SEP,), weights=("1",), share="1", contributing=(SEP,)):
        return {"schema": stock.SCHEMA, "unit": stock.UNIT, "region": "PADD 3", "opening_stock": "0",
                "months": [{"period": p, "closing_stock": ["0", "999999"], "delivered_imports": "from_company_coverage",
                            "domestic_receipts": "0", "transfers_in": "0", "transfers_out": "0",
                            "charge": "0", "losses": "0"} for p in periods],
                "company_import_source": {"as_of": CUTOFF, "company_digests": {p: self.company_digests[p]
                                            for p in contributing}, "aggregate_digest": self.aggregate_digest,
                                          "lag_weights": list(weights), "refinery_share": share}}

    def solve(self, case):
        return stock.archived_case(case, self.ledger, self.store)

    def refused(self, case, code):
        with mock.patch.object(stock, "reconcile", side_effect=AssertionError("must reject before solving")):
            with self.assertRaises(ff.Refused) as caught:
                self.solve(case)
        self.assertEqual(caught.exception.code, code)

    def test_shutdown_stores_assumed_receipts_then_charges_inventory(self):
        case = self.case((AUG, SEP), share="1/2", contributing=(AUG, SEP))
        first, second = case["months"]
        stockpile = Fraction(AUGUST_PADD3, 2)
        draw = stockpile + Fraction(51785, 2)
        first["closing_stock"] = str(stockpile)
        second["closing_stock"] = "0"
        second["charge"] = str(draw)
        original = copy.deepcopy(case)
        report = self.solve(case)
        self.assertEqual(report, self.solve(case))
        self.assertEqual(case, original)
        self.assertEqual(report["status"], "Feasible")
        first_path, second_path = [m["feasible_path"] for m in report["months"]]
        self.assertEqual((first_path["charge"], first_path["closing_stock"]), ("0", str(stockpile)))
        self.assertEqual((second_path["opening_stock"], second_path["charge"], second_path["closing_stock"]),
                         (str(stockpile), str(draw), "0"))
        self.assertEqual(report["company_import_source"]["assumed_refinery_receipts"][SEP], "51785/2")
        self.assertNotEqual(report["case_digest"], report["physical_case_digest"])
        second["charge"] = str(draw + 1)
        failed = self.solve(case)
        self.assertEqual((failed["status"], failed["first_infeasible_month"], failed["minimum_discrepancy"]),
                         ("Infeasible", SEP, "1"))

    def test_cli_fractional_lag_keeps_observed_coverage_separate_from_deliveries(self):
        case = self.case(weights=("1/3", "2/3"), share="3/4", contributing=(AUG, SEP))
        path = self.ledger.parent / "case.json"
        path.write_text(json.dumps(case))
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            code = stock.main(["--case", str(path), "--ledger", str(self.ledger), "--store", str(self.store),
                               "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        self.assertEqual(code, 0, stdout.getvalue())
        result = json.loads(stdout.getvalue())
        evidence = result["company_import_source"]
        self.assertEqual(evidence["region"], "PADD 3")
        self.assertEqual((evidence["basis"], evidence["coverage_allocation"]), ("processing", "Unallocated"))
        selected = evidence["observed_controls"][SEP]
        self.assertEqual(selected["aggregate_archive"]["blake3"], self.aggregate_digest)
        self.assertEqual(selected["company_archive"]["blake3"], self.company_digests[SEP])
        self.assertEqual((selected["company_unassigned_padd"], selected["company_outside_five_padds"],
                          selected["company_unknown_processor_crude_all_regions"]), (7, 3, 7))
        control = selected["regional_coverage"]
        self.assertEqual((control["published_quantity"], control["company_assigned_quantity"]), (51785, 23))
        self.assertEqual(control["residual_bounds"], {"min": 51755, "max": 51762})
        self.assertIsNone(control["coverage_residual"])
        parts = evidence["modeled_deliveries"][0]["components"]
        self.assertEqual([(part["customs_period"], part["weight"], part["delivered_volume"]) for part in parts],
                         [(SEP, "1/3", "51785/4"), (AUG, "2/3", str(Fraction(AUGUST_PADD3, 2)))])
        delivery = str(Fraction(51785, 4) + Fraction(AUGUST_PADD3, 2))
        self.assertEqual(result["months"][0]["feasible_path"]["delivered_imports"], delivery)

    def test_rejects_invalid_scope_weights_pins_and_overlapping_sources(self):
        for field, value in (("refinery_share", "5/4"), ("refinery_share", -1), ("refinery_share", 0.5),
                             ("lag_weights", ["1/2", "1/3"]), ("lag_weights", [1]), ("aggregate_digest", "wrong"),
                             ("company_digests", {}), ("company_digests", self.company_digests)):
            with self.subTest(field=field, value=value):
                case = self.case()
                case["company_import_source"][field] = value
                self.refused(case, 902)
        missing_carry = self.case(weights=("1/2", "1/2"), contributing=(SEP,))
        self.refused(missing_carry, 902)
        case = self.case()
        case["region"] = "US"
        self.refused(case, 902)
        case = self.case()
        case["months"][0]["delivered_imports"] = "from_customs"
        self.refused(case, 902)
        case = self.case()
        case["customs_source"] = {}
        self.refused(case, 902)

    def test_both_pins_and_retained_bytes_are_verified_before_balance(self):
        case = self.case(weights=("1/2", "1/2"), contributing=(AUG, SEP))
        bad = "blake3:" + "0" * 64
        for period in (AUG, SEP):
            mismatch = copy.deepcopy(case)
            mismatch["company_import_source"]["company_digests"][period] = bad
            self.refused(mismatch, 505)
        mismatch = copy.deepcopy(case)
        mismatch["company_import_source"]["aggregate_digest"] = bad
        self.refused(mismatch, 505)
        earlier = copy.deepcopy(case)
        earlier["company_import_source"]["as_of"] = "2026-11-30T23:59:59Z"
        self.refused(earlier, 510)
        for digest in (self.aggregate_digest, self.company_digests[AUG]):
            path = self.store / digest[7:]
            original = path.read_bytes()
            path.write_bytes(b"wrong archive bytes")
            self.refused(case, 505)
            path.write_bytes(original)

    def test_zero_weight_and_zero_share_preserve_which_months_are_observed(self):
        case = self.case(weights=("0", "1"), share="0", contributing=(AUG,))
        report = self.solve(case)
        source = report["company_import_source"]
        self.assertEqual(list(source["observed_controls"]), [AUG])
        self.assertEqual(source["modeled_deliveries"][0]["modeled_delivered_imports"], "0")
        self.assertEqual(report["months"][0]["feasible_path"]["closing_stock"], "0")

    def test_infer_one_share_from_cumulative_balance_and_verify_endpoint_paths(self):
        import eia_import_coverage as coverage
        case = self.case((AUG, SEP), share="infer", contributing=(AUG, SEP))
        case["opening_stock"] = ["0", "3"]
        first, last = case["months"]
        first["domestic_receipts"] = ["0", "2"]
        last.update(charge=["0", "5"], closing_stock=["27345.5", "82016.5"])
        with mock.patch.object(coverage, "coverage", wraps=coverage.coverage) as reads:
            report = self.solve(case)
        self.assertEqual(reads.call_count, 2)  # No archive re-read to build either endpoint.
        self.assertEqual(report["status"], "Feasible")
        self.assertEqual(report["identification"], "PartiallyIdentified")
        self.assertEqual(report["feasible_refinery_share"], {"min": "1/4", "max": "3/4"})
        for side in ("min", "max"):
            window = report["binding_constraints"][side]
            self.assertEqual((window["first_month"], window["last_month"]), (AUG, SEP))
        self.assertEqual(report["case_digest"], ff.b3(ff.canonical(case)))
        evidence = report["company_import_source"]
        self.assertEqual(evidence["full_share_deliveries"][1]["modeled_delivered_imports"], "51785")
        self.assertNotIn("assumed_refinery_receipts", evidence)
        self.assertNotIn("declared_refinery_share", evidence)
        for witness in report["endpoint_witnesses"]:
            candidate = copy.deepcopy(case)
            candidate["company_import_source"]["refinery_share"] = witness["share"]
            fixed = self.solve(candidate)
            self.assertEqual(witness["physical_case_digest"], fixed["physical_case_digest"])
            self.assertEqual(witness["months"],
                             [{"period": m["period"], **m["feasible_path"]} for m in fixed["months"]])
        for share in ("2499/10000", "7501/10000"):
            candidate = copy.deepcopy(case)
            candidate["company_import_source"]["refinery_share"] = share
            self.assertEqual(self.solve(candidate)["status"], "Infeasible")

    def test_shared_fraction_can_be_point_identified_or_conflict_across_months(self):
        case = self.case((AUG, SEP), share="infer", contributing=(AUG, SEP))
        first, last = case["months"]
        first["closing_stock"] = str(Fraction(AUGUST_PADD3, 2))
        last["closing_stock"] = str(Fraction(AUGUST_PADD3 + 51785, 2))
        report = self.solve(case)
        self.assertEqual(report["identification"], "PointIdentified")
        self.assertEqual(report["feasible_refinery_share"], {"min": "1/2", "max": "1/2"})
        self.assertEqual([w["share"] for w in report["endpoint_witnesses"]], ["1/2"])
        # Either month has a solution on its own, but the two required shares differ.
        last["closing_stock"] = str(Fraction(AUGUST_PADD3, 2) + Fraction(3 * 51785, 4))
        conflict = self.solve(case)
        self.assertEqual((conflict["status"], conflict["first_infeasible_month"]), ("Infeasible", SEP))
        self.assertIsNone(conflict["feasible_refinery_share"])
        self.assertEqual(conflict["binding_constraints"]["min"]["required_minimum_share"], "3/4")
        self.assertEqual(conflict["binding_constraints"]["max"]["required_maximum_share"], "1/2")

    def test_zero_imports_leave_share_unidentified_or_reveal_infeasible_stock_change(self):
        case = self.case(share="infer")
        unconstrained = self.solve(case)
        self.assertEqual(unconstrained["identification"], "Unidentified")
        self.assertEqual(unconstrained["feasible_refinery_share"], {"min": "0", "max": "1"})
        del case["company_import_source"]
        month = case["months"][0]
        month.update(delivered_imports="0", domestic_receipts=["0", "5"], closing_stock="5")
        report = stock.infer_common_share(case)
        self.assertEqual(report["identification"], "Unidentified")
        self.assertEqual(report["feasible_refinery_share"], {"min": "0", "max": "1"})
        self.assertEqual([w["share"] for w in report["endpoint_witnesses"]], ["0", "1"])
        month["closing_stock"] = "6"
        failure = stock.infer_common_share(case)
        self.assertEqual((failure["status"], failure["reason"], failure["first_infeasible_month"]),
                         ("Infeasible", "NoDeliveriesInConflictingWindow", SEP))
        self.assertEqual(failure["conflicting_window"]["required_import_volume"], {"min": "1", "max": "6"})

    def test_lagged_carry_in_identifies_share_with_verified_pins(self):
        case = self.case(weights=("1/3", "2/3"), share="infer", contributing=(AUG, SEP))
        full_delivery = Fraction(51785 + 2 * AUGUST_PADD3, 3)
        case["months"][0]["closing_stock"] = str(full_delivery * Fraction(2, 5))
        report = self.solve(case)
        self.assertEqual(report["feasible_refinery_share"], {"min": "2/5", "max": "2/5"})
        self.assertEqual(report["endpoint_witnesses"][0]["months"][0]["delivered_imports"],
                         str(full_delivery * Fraction(2, 5)))
        case["company_import_source"]["company_digests"][AUG] = "blake3:" + "0" * 64
        self.refused(case, 505)

    def test_archived_refinery_stocks_and_charge_constrain_share_at_the_same_cutoff(self):
        case = self.case(share="infer")
        case["opening_stock"] = "from_refinery_stocks"
        case["months"][0].update(closing_stock="from_refinery_stocks", charge="from_psm")
        api = "https://api.eia.gov/v2/petroleum/"
        for key, route in (("charge_source", "pnp/inpt2"), ("stock_source", "stoc/typ")):
            case[key] = {"url": api + route + "/data/?frequency=monthly&data[0]=value",
                         "blake3": "blake3:" + "f" * 64, "as_of": CUTOFF}

        def selection(source, source_id, ledger, store):
            if source is case["stock_source"]:
                series, process, observations = "MCRRSP31", "SKR", [(AUG, "100"), (SEP, "160")]
            else:
                series, process, observations = "MCRRO_R30_1", "YIY", [(SEP, "10297")]
            return {"archive": {"utc": CUTOFF, "blake3": source["blake3"]},
                    "rows": [{"series": series, "dimensions": {"duoarea": "R30", "product": "EPC0", "process": process},
                              "period": period, "value": volume, "unit": "MBBL"} for period, volume in observations]}

        with mock.patch.object(stock, "pinned_capture", side_effect=selection) as select:
            report = self.solve(case)
        self.assertEqual(select.call_count, 2)
        self.assertEqual(report["feasible_refinery_share"], {"min": "1/5", "max": "1/5"})
        path = report["endpoint_witnesses"][0]["months"][0]
        self.assertEqual((path["opening_stock"], path["closing_stock"], path["charge"], path["delivered_imports"]),
                         ("100", "160", "10297", "10357"))


if __name__ == "__main__":
    unittest.main()
