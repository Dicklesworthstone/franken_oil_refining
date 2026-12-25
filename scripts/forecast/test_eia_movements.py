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

    def test_regional_net_uses_separate_archive_even_when_lanes_are_incomplete(self):
        self.capture([row("R30-R20", "80", period="2017-08"), row("R30-R20", "90", period="2017-09")])
        self.url = BASE + "netr" + QUERY
        net_url = self.url
        net = self.capture([row("R30-Z0P", "-62", "VNR", period="2017-08"),
                            row("R30-Z0P", "60", "VNR", period="2017-09")])
        self.url = BASE + "ptb" + QUERY
        rc, out = self.flows(net, "--compare-period", "2017-08", "--net-receipts-url", net_url)
        self.assertEqual(rc, 0, out)
        check = out["regional_net_check"]
        self.assertEqual(check["status"], "incomplete_directional_coverage")
        self.assertEqual(check["archive"]["blake3"], net["blake3"])
        self.assertNotEqual(check["archive"]["blake3"], out["archive"]["blake3"])
        self.assertEqual(check["published_net_received"]["quantity_kbbl"], "60")
        self.assertIsNone(check["published_minus_calculated"]["quantity_kbbl"])
        self.assertEqual(out["change"]["published_net_received"], {"quantity_kbbl": "122", "daily_rate_kbbl_per_day": "4"})
        # The directional capture existed earlier; the net reading was only seen later.
        self.assertEqual(self.flows(out["archive"], "--net-receipts-url", net_url)[1]["code"], 510)

    def test_net_reconciliation_checks_sign_and_propagates_absent_or_withheld(self):
        rows = [row("R30-"+peer, "30", period="2017-09") for peer in ("R10", "R20", "R40", "R50")]
        rows += [row(peer+"-R30", "60", period="2017-09") for peer in ("R10", "R20", "R40", "R50")]
        self.capture(rows)
        net_url = BASE + "netr" + QUERY
        for published, net_padd, status, residual in [("-120", "R30", "matched", "0"),
                ("-117", "R30", "different", "3"), ("W", "R30", "net_value_unavailable", None),
                ("7", "R10", "net_absent_from_capture", None)]:
            with self.subTest(status=status):
                self.url = net_url
                receipt = self.capture([row(net_padd+"-Z0P", published, "VNR", period="2017-09")])
                self.url = BASE + "ptb" + QUERY
                rc, out = self.flows(receipt, "--net-receipts-url", net_url)
                self.assertEqual(rc, 0, out)
                check = out["regional_net_check"]
                self.assertEqual((check["status"], check["published_minus_calculated"]["quantity_kbbl"]), (status, residual))

    def test_eia_published_midwest_crude_movements(self):
        # Monthly EIA series histories (thousand barrels), retrieved 2026-12-07:
        # https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?f=M&n=PET&s=<series>
        # These are historical observations; test HTTP transport supplies the API envelope.
        observations = (
            ("R20-R10", "MCRMXP2P11", "242", "180"),
            ("R20-R30", "MCRMXP2P31", "31851", "32264"),
            ("R20-R40", "MCRMXP2P41", "19312", "19501"),
            ("R20-R50", "MCRMX_R20-R50_1", "0", "0"),
            ("R10-R20", "MCRMXP1P21", "959", "763"),
            ("R30-R20", "MCRMXP3P21", "40994", "41079"),
            ("R40-R20", "MCRMXP4P21", "6896", "6271"),
            ("R50-R20", "MCRMX_R50-R20_1", "3340", "4215"),
        )
        lanes = []
        for area, series, august, september in observations:
            lanes.extend([row(area, august, series=series), row(area, september, period="2017-09", series=series)])
        self.capture(lanes)
        self.url = BASE + "netr" + QUERY
        net_url = self.url
        receipt = self.capture([row("R20-Z0P", "-784", "VNR", series="MCRNRP21"),
                                row("R20-Z0P", "-384", "VNR", period="2017-09", series="MCRNRP21")])
        self.url = BASE + "ptb" + QUERY
        rc, out = self.cli("padd-flows", "--as-of", receipt["utc"], "--period", "2017-09", "--compare-period", "2017-08",
                           "--facet", "product", "EPC0", "--padd", "R20", "--net-receipts-url", net_url)
        self.assertEqual(rc, 0, out)
        balance = out["regional_balance"]
        self.assertEqual((balance["received"]["quantity_kbbl"], balance["shipped"]["quantity_kbbl"]), ("51945", "52328"))
        check = out["regional_net_check"]
        self.assertEqual((check["status"], check["published_minus_calculated"]["quantity_kbbl"]), ("different", "-1"))
        self.assertEqual(check["comparison_period"]["status"], "matched")
        self.assertEqual(out["change"]["regional_balance"]["net_received"]["quantity_kbbl"], "401")
        self.assertEqual(out["change"]["published_net_received"]["quantity_kbbl"], "400")

    def test_monthly_transport_shifts_from_published_midwest_to_east_coast_receipts(self):
        # Observed API-v2 monthly crude receipts (PADD 2 -> 1, August/September 2017).
        # Each mode is an independently selected publisher capture.
        urls = {}
        for table, process, august, september in (("ptb", "TNR", "959", "763"), ("pipe", "LMV", "181", "190"),
                ("tb", "BMV", "427", "329"), ("rail", "RAIL", "351", "244")):
            self.url = BASE + table + QUERY
            urls[table] = self.url
            receipt = self.capture([row(value=august, process=process), row(value=september, process=process, period="2017-09")])
        self.url = urls["ptb"]
        args = ["padd-flows", "--as-of", receipt["utc"], "--period", "2017-09", "--compare-period", "2017-08",
                "--facet", "product", "EPC0", "--padd", "R20"]
        rc, out = self.cli(*args, "--component-url", urls["pipe"], "--component-url", urls["tb"],
                           "--component-url", urls["rail"])
        self.assertEqual(rc, 0, out)
        point = out["counterparties"][0]["shipped"]
        self.assertEqual(point["mode_reconciliation"], {"status": "matched", "published_minus_components_kbbl": "0"})
        self.assertEqual(point["modes"]["rail"]["share_of_published_all_modes"], "244/763")
        shift = out["change"]["counterparties"][0]["shipped"]
        self.assertEqual(shift["quantity_kbbl"], "-196")
        self.assertEqual({k: v["quantity_kbbl"] for k, v in shift["modes"].items()},
                         {"pipeline": "9", "tanker_barge": "-98", "rail": "-107"})
        rc, partial = self.cli(*args, "--component-url", urls["rail"])
        self.assertEqual(rc, 0, partial)
        point = partial["counterparties"][0]["shipped"]
        self.assertEqual(point["mode_reconciliation"]["status"], "incomplete_modal_coverage")
        self.assertEqual(point["modes"]["pipeline"]["status"], "table_not_selected")
        self.assertEqual(self.cli(*args, "--component-url", urls["rail"], "--component-url", urls["rail"])[1]["code"], 902)

    def test_modal_totals_preserve_zeros_missing_points_and_disagreement(self):
        self.url = BASE + "ptb" + QUERY
        self.capture([row("R30-R20", "0", period="2017-09")])
        flags = []
        for table, process, value in (("pipe", "LMV", "1"), ("tb", "BMV", "0"), ("rail", "RAIL", "0")):
            self.url = BASE + table + QUERY
            receipt = self.capture([row("R30-R20", value, process, period="2017-09")])
            flags.extend(["--component-url", self.url])
        self.url = BASE + "ptb" + QUERY
        rc, out = self.flows(receipt, *flags)
        self.assertEqual(rc, 0, out)
        point = out["counterparties"][1]["received"]
        self.assertEqual(point["mode_reconciliation"], {"status": "different", "published_minus_components_kbbl": "-1"})
        self.assertIsNone(point["modes"]["pipeline"]["share_of_published_all_modes"])
        self.assertEqual(out["counterparties"][1]["shipped"]["mode_reconciliation"]["status"], "all_modes_unavailable")


if __name__ == "__main__":
    unittest.main()
