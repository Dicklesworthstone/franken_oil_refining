"""Exercise movement direction, units, archive visibility and regional coverage."""
from contextlib import redirect_stdout
from io import BytesIO, StringIO
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_vintages as eia
import forl_forecast as ff


SOURCE = "SRC:EIA-13"
BASE = "https://api.eia.gov/v2/petroleum/move/"
QUERY = "/data/?frequency=monthly&data%5B0%5D=value"


def row(area="R10-R20", value="959", process="TNR", period="2017-08", **changes):
    return dict(dict(period=period, duoarea=area, product="EPC0", process=process,
                     series=f"series-{area}", value=value, units="MBBL"), **changes)


def payload(rows):
    return json.dumps({"response": {"frequency": "monthly", "total": str(len(rows)), "data": rows}}).encode()


class MovementTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.url = BASE + "ptb" + QUERY

    def cli(self, command, *args):
        buf = StringIO()
        with redirect_stdout(buf):
            rc = eia.main([command, "--source-id", SOURCE, "--url", self.url,
                           "--store", str(self.root / "store"), "--ledger", str(self.root / "ledger"),
                           "--cores", "1", "--mem-gb", "1", "--wall-min", "1", *args])
        return rc, json.loads(buf.getvalue())

    def capture(self, rows):
        data = payload(rows)
        response = BytesIO(data)
        response.status = 200
        response.headers = {"Content-Length": str(len(data))}
        with mock.patch.dict(os.environ, {"EIA_API_KEY": "DEMO_KEY"}), mock.patch.object(
                eia.urllib.request, "urlopen", return_value=response):
            rc, receipt = self.cli("fetch")
        self.assertEqual(rc, 0, receipt)
        return receipt

    def test_archived_receipts_are_destination_first_and_cutoff_bound(self):
        receipt = self.capture([row(), row("R20-R10", "0"), row("R30-R20", "W")])
        rc, out = self.cli("as-of", "--as-of", receipt["utc"])
        self.assertEqual(rc, 0, out)
        pairs = {(r["origin_padd"], r["destination_padd"]): r for r in out["rows"]}
        self.assertEqual(pairs["R20", "R10"]["value"], "959")
        self.assertEqual(pairs["R10", "R20"]["value"], "0")
        self.assertIsNone(pairs["R20", "R30"]["value"])
        self.assertEqual(out["archive"]["blake3"], receipt["blake3"])
        self.assertEqual(self.cli("as-of", "--as-of", "2017-09-01T00:00:00Z")[1]["code"], 510)

    def test_route_modes_signed_net_receipts_and_scope(self):
        for table, proc in (("ptb", "TNR"), ("tb", "BMV"), ("pipe", "LMV"), ("rail", "RAIL")):
            url = BASE + table + QUERY
            obs, = eia.parse_payload(payload([row(process=proc)]), url, SOURCE)["rows"]
            self.assertEqual(obs["observation_kind"], "MonthlyInterPaddReceipts")
            self.assertEqual(obs["unit"], "MBBL")
            with self.assertRaises(ff.Refused):
                eia.parse_payload(payload([row(value="-1", process=proc)]), url, SOURCE)
        net, = eia.parse_payload(payload([row("R20-Z0P", "-784", "VNR")]), BASE+"netr"+QUERY, SOURCE)["rows"]
        self.assertEqual((net["reporting_padd"], net["value"]), ("R20", "-784"))
        self.assertNotIn("origin_padd", net)
        for bad in (row(units="MBBL/D"), row(process="VNR"), row("R10-R10"), row("R20-Z0P")):
            with self.assertRaises(ff.Refused):
                eia.parse_payload(payload([bad]), self.url, SOURCE)
        with self.assertRaises(ff.Refused):
            eia.query(BASE + "imp" + QUERY, SOURCE)

    def flows(self, receipt, *args):
        return self.cli("padd-flows", "--as-of", receipt["utc"], "--period", "2017-09", "--facet",
                        "product", "EPC0", "--padd", "R30", *args)

    def test_complete_balances_compare_calendar_months_without_double_counting(self):
        # Synthetic bilateral volumes; the later month has fewer days but equal daily receipts.
        rows = []
        for period, days in (("2017-08", 31), ("2017-09", 30)):
            for peer in ("R10", "R20", "R40", "R50"):
                rows.extend([row("R30-" + peer, str(days * 2), period=period),
                             row(peer + "-R30", str(days), period=period)])
        self.url = BASE + "tb" + QUERY
        for r in rows:
            r["process"] = "BMV"
        rows.append(row("R1X-R30", "9999", process="BMV", period="2017-09"))
        receipt = self.capture(rows)
        rc, out = self.flows(receipt, "--compare-period", "2017-08")
        self.assertEqual(rc, 0, out)
        self.assertEqual((out["mode"], out["regional_balance"]["received"]["quantity_kbbl"]), ("tanker_barge", "240"))
        self.assertEqual(out["regional_balance"]["net_received"], {"quantity_kbbl": "120", "daily_rate_kbbl_per_day": "4"})
        self.assertEqual(out["change"]["regional_balance"]["received"], {"quantity_kbbl": "-8", "daily_rate_kbbl_per_day": "0"})
        self.assertEqual(out["change"]["counterparties"][0]["net_received"]["quantity_kbbl"], "-1")

    def test_partial_balances_preserve_gaps_and_true_zero(self):
        receipt = self.capture([row("R30-R20", "60", period="2017-09"), row("R20-R30", "0", period="2017-09"),
                                row("R30-R50", "W", period="2017-09"), row("R30-R20", "155", period="2017-08")])
        rc, out = self.flows(receipt, "--compare-period", "2017-08")
        self.assertEqual(rc, 0, out)
        pairs = {p["counterparty_padd"]: p for p in out["counterparties"]}
        self.assertEqual(pairs["R20"]["net_received"]["quantity_kbbl"], "60")
        self.assertEqual((pairs["R10"]["received"]["status"], pairs["R50"]["received"]["status"]),
                         ("absent_from_capture", "value_unavailable"))
        balance = out["regional_balance"]
        self.assertEqual(balance["received"]["reported_subtotal"]["quantity_kbbl"], "60")
        self.assertIsNone(balance["received"]["quantity_kbbl"])
        self.assertIsNone(balance["net_received"]["quantity_kbbl"])
        self.assertIsNone(out["change"]["counterparties"][1]["net_received"]["quantity_kbbl"])
        self.assertEqual(out["change"]["counterparties"][1]["received"]["daily_rate_kbbl_per_day"], "-3")
