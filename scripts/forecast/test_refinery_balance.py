"""End-to-end monthly refinery balances against independently dated EIA captures."""
import datetime as dt
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest import mock

import forl_forecast as ff
import refinery_balance as balance
import test_bd_312_1 as transport


BASE = "https://api.eia.gov/v2/petroleum/"
CHARGE_URL = BASE + "pnp/inpt2/data/?frequency=monthly&data[0]=value"
STOCK_URL = BASE + "stoc/typ/data/?frequency=monthly&data[0]=value"
MARCH = dt.datetime(2023, 3, 31, 12, tzinfo=dt.timezone.utc)
MAY = dt.datetime(2023, 5, 31, 12, tzinfo=dt.timezone.utc)


class RefineryBalance(unittest.TestCase):
    def setUp(self):
        self.archive = transport.HttpCapture()
        self.addCleanup(self.archive.doCleanups)
        self.archive.setUp()

    def capture(self, url, series, periods, stamp=MARCH, area="R30"):
        process = "YIY" if url == CHARGE_URL else "SKR"
        rows = [{"period": period, "duoarea": area, "product": "EPC0", "process": process,
                 "series": series, "units": "MBBL", "value": value} for period, value in periods]
        self.archive.data = transport.payload(rows, "monthly")
        with mock.patch.object(ff, "now", return_value=stamp):
            code, receipt = transport.call("fetch", *self.archive.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        return receipt

    def run_report(self, **kwargs):
        args = dict(region="PADD 3", start="2023-01", end="2023-02", cutoff=ff.iso(MARCH),
                    charge_url=CHARGE_URL, stock_url=STOCK_URL, ledger=self.archive.ledger, store=self.archive.store)
        return balance.report(**dict(args, **kwargs))

    def gulf(self):
        # EIA published history, MCRRO_R30_1 and MCRRSP31, in thousand barrels.
        charge = self.capture(CHARGE_URL, "MCRRO_R30_1", [("2023-01", "252976"), ("2023-02", "224632")])
        stocks = self.capture(STOCK_URL, "MCRRSP31", [("2022-12", "45341"), ("2023-01", "46318"), ("2023-02", "45287")])
        return charge, stocks

    def test_cli_gulf_coast_publisher_values_and_provenance(self):
        charge, stocks = self.gulf()
        args = [sys.executable, balance.__file__, "--region", "PADD 3", "--start", "2023-01", "--end", "2023-02",
                "--charge-url", CHARGE_URL, "--stock-url", STOCK_URL, "--ledger", self.archive.ledger,
                "--store", self.archive.store, "--as-of", ff.iso(MARCH)]
        missing_budget = subprocess.run(args, capture_output=True, text=True)
        self.assertEqual((missing_budget.returncode, json.loads(missing_budget.stdout)["code"]), (2, 919))
        cmd = subprocess.run([*args, *transport.BUDGET], capture_output=True, text=True)
        self.assertEqual(cmd.returncode, 0, cmd.stdout + cmd.stderr)
        result = json.loads(cmd.stdout)
        self.assertEqual(result["component_mix_status"], "Unresolved")
        self.assertFalse(result["gate_eligible"])
        jan, feb = result["months"]
        self.assertEqual((jan["stock_change"], feb["stock_change"]), ("977", "-1031"))
        self.assertEqual((jan["net_supply_excluding_charge"], feb["net_supply_excluding_charge"]), ("253953", "223601"))
        self.assertEqual(result["window"], {"opening_stock": "45341", "closing_stock": "45287", "stock_change": "-54",
                                            "charge": "477608", "net_supply_excluding_charge": "477554"})
        self.assertEqual(result["sources"]["stock"]["opening_observation_period"], "2022-12")
        self.assertEqual(result["sources"]["stock"]["archive"]["blake3"], stocks["blake3"])
        self.assertEqual(result["sources"]["charge"]["archive"]["blake3"], charge["blake3"])

    def test_revisions_follow_common_cutoff_and_old_bytes_are_reverified(self):
        charge, _ = self.gulf()
        revised = self.capture(CHARGE_URL, "MCRRO_R30_1", [("2023-01", "252976"), ("2023-02", "225000")], MAY)
        old = self.run_report()
        current = self.run_report(cutoff=ff.iso(MAY))
        self.assertEqual(current["months"][1]["net_supply_excluding_charge"], "223969")
        self.assertEqual(old["months"][1]["net_supply_excluding_charge"], "223601")
        self.assertEqual(current["sources"]["charge"]["archive"]["blake3"], revised["blake3"])
        self.assertEqual(old["sources"]["stock"], dict(current["sources"]["stock"], as_of=ff.iso(MARCH)))
        with (Path(self.archive.store) / charge["blake3"][7:]).open("ab") as f:
            f.write(b"changed bytes")
        with self.assertRaises(ff.Refused) as caught:
            self.run_report()
        self.assertEqual(caught.exception.code, 505)

    def test_missing_preceding_or_interior_month_or_suppression_refuses(self):
        self.gulf()
        for stocks, period, day in (([("2023-01", "1"), ("2023-02", "3")], "2022-12", 0),
                                    ([("2022-12", "1"), ("2023-02", "3")], "2023-01", 1),
                                    ([("2022-12", "1"), ("2023-01", "NA"), ("2023-02", "3")], "2023-01", 2)):
            stamp = MAY + dt.timedelta(days=day)
            self.capture(STOCK_URL, "MCRRSP31", stocks, stamp)
            with self.subTest(period=period, day=day), self.assertRaises(ff.Refused) as caught:
                self.run_report(cutoff=ff.iso(stamp))
            self.assertEqual((caught.exception.code, caught.exception.record()["period"]), (506, period))

    def test_national_negative_net_supply_and_fractional_volumes(self):
        self.capture(STOCK_URL, "MCRRSUS1", [("2022-12", "10.5"), ("2023-01", "1")], area="NUS")
        self.capture(CHARGE_URL, "MCRRO_NUS_1", [("2023-01", "1.25")], area="NUS")
        result = self.run_report(region="US", end="2023-01")
        self.assertEqual(result["months"][0]["stock_change"], "-19/2")
        self.assertEqual(result["window"]["net_supply_excluding_charge"], "-33/4")

    def test_later_second_capture_and_incomplete_month_refuse(self):
        self.capture(STOCK_URL, "MCRRSP31", [("2022-12", "12"), ("2023-01", "11")])
        self.capture(CHARGE_URL, "MCRRO_R30_1", [("2023-01", "40")], MAY)
        for end, cutoff in (("2023-01", MARCH), ("2023-05", MAY)):
            with self.subTest(end=end), self.assertRaises(ff.Refused) as caught:
                self.run_report(end=end, cutoff=ff.iso(cutoff))
            self.assertEqual(caught.exception.code, 510)

    def test_region_period_order_and_query_boundary(self):
        self.gulf()
        for args in ({"start": "2023-03"}, {"start": "0001-01"}, {"end": "2023-13"}, {"region": "R30"},
                     {"stock_url": CHARGE_URL}, {"region": "PADD 4"}):
            with self.subTest(args=args), self.assertRaises(ff.Refused) as caught:
                self.run_report(**args)
            self.assertEqual(caught.exception.code, 506 if args.get("region") == "PADD 4" else 902)


if __name__ == "__main__":
    unittest.main()
