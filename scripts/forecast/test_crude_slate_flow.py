"""Exact regional two-origin inventories, charged blend and marginal bounds."""
import contextlib
import copy
from fractions import Fraction
import io
import json
from pathlib import Path
import tempfile
import unittest

import crude_slate_flow as slate
import forl_forecast as ff


def point(value):
    return {"min": str(value), "max": str(value)}


def month(period, total_stock, charge, imported, domestic, *, gravity=None, sulfur=None):
    return {"period": period, "closing_stock": {"total": total_stock}, "charge": charge,
            "quality": {"api_gravity": gravity, "sulfur_percent": sulfur},
            "imported": {"delivered_imports": imported, "transfers_in": "0", "transfers_out": "0", "losses": "0"},
            "domestic": {"domestic_receipts": domestic, "transfers_in": "0", "transfers_out": "0", "losses": "0"}}


def case(months, opening="0"):
    return {"schema": slate.SCHEMA, "region": "PADD 3", "unit": "thousand barrels",
            "opening_stock": {"total": opening},
            "assays": {"imported": {"api_gravity": "10", "sulfur_percent": "2"},
                       "domestic": {"api_gravity": "45.375", "sulfur_percent": "0.2"}},
            "tolerances": {"api_degrees": "0.005", "sulfur_percentage_points": "0"}, "months": months}


class SlateFlow(unittest.TestCase):
    def test_restart_draws_stored_imports_through_later_domestic_blend(self):
        c = case([month("2024-01", "10", "0", ["0", "10"], ["0", "10"], gravity="100", sulfur="70"),
                  month("2024-02", "0", "20", "0", ["0", "20"], gravity="25.72", sulfur="1.2")])
        before = copy.deepcopy(c)
        r = slate.solve(c)
        self.assertEqual(c, before)
        jan, feb = r["months"]
        self.assertEqual(jan["imported"]["delivered_imports"], point(10))
        self.assertEqual(jan["closing_stock"]["domestic"], point(0))
        self.assertIsNone(jan["imported_share_of_positive_charge"])
        self.assertIsNone(jan["feasible_path"]["api_gravity"])
        self.assertEqual(feb["feasible_path"]["imported"]["charge"], "10")
        self.assertEqual(feb["domestic"]["domestic_receipts"], point(10))
        self.assertEqual(feb["feasible_path"]["sulfur_percent"], "6/5")
        self.assertEqual(feb["imported_share_of_positive_charge"], point("1/2"))
        self.assertFalse(r["gate_eligible"])

    def test_component_inventory_can_rule_out_an_aggregate_feasible_month(self):
        c = case([month("2024-01", "10", "0", "0", "10"),
                  month("2024-02", "0", "10", "0", "0", gravity="10")])
        r = slate.solve(c)
        self.assertEqual((r["status"], r["reason"], r["first_infeasible_month"]),
                         ("Infeasible", "IncompatibleImportedInventory", "2024-02"))
        self.assertLess(Fraction(r["reachable_imported_stock"]["max"]), 0)

    def test_interval_charge_and_quality_force_joint_net_supply_and_component_draws(self):
        c = case([month("2024-03", "0", ["0", "100"], ["3", "8"], ["5", "11"], sulfur="1.2")])
        m = slate.solve(c)["months"][0]
        self.assertEqual(m["charge"], {"min": "10", "max": "16"})
        for origin, flow in slate.RECEIPTS.items():
            self.assertEqual(m[origin][flow], {"min": "5", "max": "8"})
            self.assertEqual(m[origin]["charge"], {"min": "5", "max": "8"})
        self.assertEqual(m["imported_share_of_positive_charge"], point("1/2"))
        self.assertEqual(m["feasible_path"]["charge"], "10")

    def test_negative_net_supplies_and_individual_transfer_loss_bounds(self):
        c = case([month("2024-01", "0", "3", "0", ["0", "3"])], "10")
        c["opening_stock"]["imported"] = "10"
        m = c["months"][0]
        m["imported"].update(transfers_out=["0", "6"], losses=["1", "3"])
        r = slate.solve(c)["months"][0]
        self.assertEqual(r["imported"]["transfers_out"], {"min": "4", "max": "6"})
        self.assertEqual(r["imported"]["charge"], {"min": "1", "max": "3"})
        self.assertEqual(r["domestic"]["domestic_receipts"], {"min": "0", "max": "2"})
        for origin, receipts in slate.RECEIPTS.items():
            w = {k: Fraction(v) for k, v in r["feasible_path"][origin].items()}
            self.assertEqual(w["opening_stock"] + w[receipts] + w["transfers_in"]-w["transfers_out"]-w["losses"]-w["charge"],
                             w["closing_stock"])

    def test_unknown_quality_and_indistinguishable_assays_do_not_manufacture_information(self):
        c = case([month("2024-07", "0", "6", ["0","6"], ["0","6"])])
        for eq in (False, True):
            with self.subTest(eq=eq):
                if eq:
                    c["assays"]["domestic"] = c["assays"]["imported"]
                    c["months"][0]["quality"].update(api_gravity="10", sulfur_percent="2")
                m = slate.solve(c)["months"][0]
                self.assertEqual(m["imported_share_of_positive_charge"], {"min":"0","max":"1"})
                self.assertEqual(m["domestic"]["domestic_receipts"], {"min":"0","max":"6"})

    def test_conflicting_reported_properties_allow_only_shutdown(self):
        c = case([month("2024-01", "0", ["0","10"], ["0","10"], ["0","10"], gravity="10", sulfur="0.2")])
        r = slate.solve(c)["months"][0]
        self.assertEqual(r["charge"], point(0))
        self.assertIsNone(r["imported_share_of_positive_charge"])
        c["months"][0]["charge"] = ["1","10"]
        self.assertEqual(slate.solve(c)["reason"], "IncompatibleMonthlyFlowsChargeOrQuality")

    def test_future_inventory_intersects_early_receipts_and_both_marginal_share_endpoints(self):
        c = case([month("2024-01", "20", "10", ["0","30"], ["0","30"]),
                  month("2024-02", "0", "20", "0", "0", sulfur="1.2")])
        m, second = slate.solve(c)["months"]
        self.assertEqual(m["closing_stock"]["imported"], point(10))
        self.assertEqual(second["opening_stock"]["domestic"], point(10))
        self.assertEqual(m["imported"]["delivered_imports"], {"min":"10","max":"20"})
        self.assertEqual(m["domestic"]["domestic_receipts"], {"min":"10","max":"20"})

    def test_json_cli_and_schema_validation(self):
        c = case([month("2024-01", "0", "2", "1", "1")])
        with tempfile.TemporaryDirectory() as root:
            path = Path(root)/"case.json"
            path.write_text(json.dumps(c))
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                self.assertEqual(slate.main(["--case", str(path), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            self.assertEqual(json.loads(output.getvalue())["months"][0]["imported"]["charge"], point(1))
        for edit in (lambda c: c.update(region="SITE"), lambda c: c["months"][0].update(charge=[1,2]),
                     lambda c: c["assays"]["imported"].update(api_gravity="-132"),
                     lambda c: c["months"][0]["imported"].pop("losses"),
                     lambda c: c["months"].append(dict(c["months"][0], period="2024-03"))):
            bad = copy.deepcopy(c)
            edit(bad)
            with self.subTest(bad=bad), self.assertRaises(ff.Refused):
                slate.solve(bad)


if __name__ == "__main__":
    unittest.main()
