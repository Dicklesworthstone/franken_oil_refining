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


class ArchivedSlate(unittest.TestCase):
    def setUp(self):
        import test_bd_312_1 as transport
        self.capture = transport.HttpCapture()
        self.addCleanup(self.capture.doCleanups)
        self.capture.setUp()
        self.cutoff = "2024-05-01T00:00:00Z"

    def source(self, route, rows, stamp=None):
        import datetime as dt
        from unittest import mock
        import test_bd_312_1 as transport
        url = f"https://api.eia.gov/v2/petroleum/{route}/data/?frequency=monthly&data[0]=value"
        self.capture.data = transport.payload(rows, "monthly")
        time = dt.datetime.fromisoformat(stamp or self.cutoff)
        with mock.patch.object(ff, "now", return_value=time):
            code, receipt = transport.call("fetch", *self.capture.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        return {"url": url, "blake3": receipt["blake3"]}

    @staticmethod
    def row(period, series, proc, value, units):
        return dict(period=period, duoarea="R30", product="EPC0", process=proc, series=series, value=value, units=units)

    def full_case(self):
        c = case([month("2024-01", "from_refinery_stocks", "from_psm", ["0","10"], ["0","10"]),
                  month("2024-02", "from_refinery_stocks", "from_psm", "0", ["0","20"])])
        c["opening_stock"]["total"] = "from_refinery_stocks"
        for m in c["months"]:
            m["quality"] = "from_psm"
        self.quality_rows = [self.row("2024-01", "MCRAPP32", "YCG", "W", "D"),
                             self.row("2024-02", "MCRAPP32", "YCG", "25.72", "D"),
                             self.row("2024-02", "MCRS1P32", "YCS", "1.2", "%")]
        c["sources"] = {"as_of": self.cutoff, "quality": self.source("pnp/crq", self.quality_rows),
                        "charge": self.source("pnp/inpt2", [self.row(p, "MCRRO_R30_1", "YIY", v, "MBBL") for p,v
                                                           in (("2024-01","0"),("2024-02","20"))]),
                        "stocks": self.source("stoc/ref", [self.row(p, "MCRRSP31", "SKR", v, "MBBL") for p,v
                                                           in (("2023-12","0"),("2024-01","10"),("2024-02","0"))])}
        return c

    def solve(self, c):
        return slate.archive_case(c, self.capture.ledger, self.capture.store)

    def test_common_cutoff_pins_three_controls_and_scopes_suppressed_quality_at_cli(self):
        c = self.full_case()
        path = self.capture.root / "slate.json"
        path.write_text(json.dumps(c))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = slate.main(["--case", str(path), "--ledger", self.capture.ledger, "--store", self.capture.store,
                               "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        r = json.loads(out.getvalue())
        self.assertEqual(code, 0, r)
        self.assertEqual(r["as_of"], self.cutoff)
        self.assertNotEqual(r["case_digest"], r["resolved_case_digest"])
        for name in ("stocks", "quality", "charge"):
            self.assertEqual(r["sources"][name]["archive"]["blake3"], c["sources"][name]["blake3"])
        self.assertEqual(r["sources"]["quality"]["months"][0]["status"],
                         {"api_gravity": "Withheld", "sulfur_percent": "Absent"})
        self.assertEqual(r["months"][0]["imported"]["delivered_imports"], point(10))
        self.assertEqual(r["months"][1]["domestic"]["domestic_receipts"], point(10))
        self.assertEqual(c["months"][0]["quality"], "from_psm")

    def test_revisions_tampering_mixed_cutoff_and_overwriting_declarations(self):
        c = self.full_case()
        modified = [dict(row, value="2") if row["series"] == "MCRS1P32" else row for row in self.quality_rows]
        later = "2024-06-01T00:00:00Z"
        new = self.source("pnp/crq", modified, later)
        self.assertEqual(self.solve(c)["status"], "Feasible")
        def check(bad, expected):
            with self.assertRaises(ff.Refused) as raised:
                self.solve(bad)
            self.assertEqual(raised.exception.code, expected)
        newer = copy.deepcopy(c)
        newer["sources"]["as_of"] = later
        check(newer, 505)
        newer["sources"]["quality"] = new
        self.assertEqual(self.solve(newer)["status"], "Infeasible")
        shadow = copy.deepcopy(c)
        shadow["months"][0]["charge"] = "99"
        check(shadow, 902)
        mixed = copy.deepcopy(c)
        mixed["sources"]["stocks"]["as_of"] = later
        check(mixed, 902)
        early = copy.deepcopy(c)
        early["sources"]["as_of"] = "2024-04-01T00:00:00Z"
        check(early, 510)
        digest = c["sources"]["stocks"]["blake3"]
        (Path(self.capture.store) / digest[7:]).write_bytes(b"altered source")
        check(c, 505)

    def test_lagged_customs_arrivals_feed_joint_inventory_without_reclassifying_charge(self):
        import datetime as dt
        from unittest import mock
        import test_bd_312_1 as transport
        c = self.full_case()
        rows = [dict(period=p, originType=k, originId=origin, destinationType="RP", destinationId="RP_3", gradeId="HSO",
                     quantity=value, **{"quantity-units":"thousand barrels"})
                for p, value in (("2023-12","10"),("2024-01","0")) for k, origin in (("WORLD","WORLD"),("CTY","CTY_CA"))]
        self.capture.data = transport.payload(rows, "monthly")
        with mock.patch.object(ff, "now", return_value=dt.datetime.fromisoformat(self.cutoff)):
            code, receipt = transport.call("fetch", *self.capture.args("SRC:EIA-09", transport.IMPORTS))
        self.assertEqual(code, 0, receipt)
        for m in c["months"]:
            m["imported"]["delivered_imports"] = "from_customs"
        c["sources"]["customs"] = {"url": transport.IMPORTS, "blake3":receipt["blake3"], "lag_weights":["0","1"]}
        r = self.solve(c)
        self.assertEqual(r["status"], "Feasible")
        self.assertEqual(r["sources"]["customs"]["observed_customs_receipts"]["2023-12"], "10")
        self.assertEqual(r["months"][0]["feasible_path"]["imported"]["closing_stock"], "10")
        self.assertEqual(r["months"][1]["feasible_path"]["imported"]["charge"], "10")


class WorkbookJointSlate(unittest.TestCase):
    def setUp(self):
        from test_eia_refinery_controls import RefineryWorkbooks
        self.workbooks = RefineryWorkbooks()
        self.addCleanup(self.workbooks.doCleanups)
        self.workbooks.setUp()

    def test_four_key_free_workbooks_drive_turnaround_and_restart(self):
        from test_eia_refinery_controls import EARLY
        pins = {k: self.workbooks.capture(k)["blake3"] for k in ("stocks", "charge", "sulfur_percent", "api_gravity")}
        c = case([month("2024-01", "from_refinery_stocks", "from_psm", ["0","10"], ["0","10"]),
                  month("2024-02", "from_refinery_stocks", "from_psm", "0", ["0","20"])])
        c["sources"] = {"as_of": EARLY, "refinery_workbooks": pins}
        c["opening_stock"]["total"] = "from_refinery_stocks"
        for m in c["months"]:
            m["quality"] = "from_psm"
        def replay():
            return slate.archive_case(c, self.workbooks.ledger, self.workbooks.store)
        r = replay()
        self.assertEqual(r["status"], "Feasible")
        self.assertEqual(r["months"][1]["domestic"]["domestic_receipts"], point(10))
        self.assertEqual(r["sources"]["refinery_workbooks"]["api_gravity"]["months"]["2024-01"]["status"], "Withheld")
        self.assertEqual(r["sources"]["refinery_workbooks"]["stocks"]["months"]["2023-12"]["value"], "0")
        for metric,digest in pins.items():
            self.assertEqual(r["sources"]["refinery_workbooks"][metric]["archive"]["blake3"], digest)
        c["sources"]["charge"] = {"url": "unused", "blake3": pins["charge"]}
        with self.assertRaises(ff.Refused) as duplicate:
            replay()
        self.assertEqual(duplicate.exception.code, 902)
        del c["sources"]["charge"]
        pins["charge"] = pins["stocks"]
        with self.assertRaises(ff.Refused) as mismatch:
            replay()
        self.assertEqual(mismatch.exception.code, 505)

    def test_covered_processing_imports_with_assumed_custody_share_and_joint_domestic_charge(self):
        from test_company_stock_flow import CompanyStockFlow
        base = CompanyStockFlow()
        self.addCleanup(base.doCleanups)
        base.setUp()
        source = base.case(share="1/2")["company_import_source"]
        source = source.copy()
        cutoff = source.pop("as_of")
        c = case([month("2026-09", "0", "51785", "from_company_coverage", ["0","51785"], sulfur="1.2")])
        c["sources"] = {"as_of": cutoff, "company_imports": source}
        r = slate.archive_case(c, base.ledger, base.store)
        self.assertEqual(r["status"], "Feasible")
        self.assertEqual(r["months"][0]["domestic"]["domestic_receipts"], point("51785/2"))
        self.assertEqual(r["sources"]["company_imports"]["coverage_allocation"], "Unallocated")
        c["sources"]["company_imports"]["refinery_share"] = "infer"
        with self.assertRaises(ff.Refused):
            slate.archive_case(c, base.ledger, base.store)


class DomesticAssaySet(unittest.TestCase):
    def candidates(self, months):
        c = case(months)
        c["assays"]["domestic"] = {"candidates": [
            {"id":"light","api_gravity":"45.375","sulfur_percent":"0.2"},
            {"id":"heavy","api_gravity":"10","sulfur_percent":"1"},
            {"id":"sour","api_gravity":"20","sulfur_percent":"1.5"}]}
        return c

    def test_discrete_assays_preserve_joint_receipts_and_disconnected_ranges(self):
        c = self.candidates([month("2024-01","0","10",["0","10"],["0","10"],sulfur="1.2")])
        r = slate.solve(c)
        self.assertEqual(r["feasible_domestic_assays"], ["light","heavy"])
        self.assertEqual(r["months"][0]["admissible_domestic_receipts"], [point(5),point(8)])
        for key, qty in (("light","5"),("heavy","8")):
            result = r["conditional_results"][key]
            self.assertEqual(result["months"][0]["feasible_path"]["domestic"]["domestic_receipts"], qty)
        self.assertEqual(r["conditional_results"]["sour"]["status"], "Infeasible")

    def test_assay_cannot_switch_between_months(self):
        months = [month("2024-01","0","10","5","5",sulfur="1.2"),
                  month("2024-02","0","10","2","8",sulfur="1.2")]
        r = slate.solve(self.candidates(months))
        self.assertEqual((r["status"],r["first_infeasible_month"]),("Infeasible","2024-02"))
        self.assertEqual(r["conditional_results"]["light"]["first_infeasible_month"], "2024-02")
        self.assertEqual(r["conditional_results"]["heavy"]["first_infeasible_month"], "2024-01")
        for single in months:
            self.assertEqual(slate.solve(self.candidates([single]))["status"], "Feasible")

    def test_overlapping_volumes_merge_but_each_candidate_retains_its_own_witness(self):
        c = self.candidates([month("2024-01","0","10",["0","10"],["0","10"])])
        r = slate.solve(c)
        self.assertEqual(r["months"][0]["admissible_domestic_receipts"], [{"min":"0","max":"10"}])
        self.assertEqual(len(r["conditional_results"]),3)
        c["assays"]["domestic"]["candidates"][1]["id"] = "light"
        with self.assertRaises(ff.Refused):
            slate.solve(c)


if __name__ == "__main__":
    unittest.main()
