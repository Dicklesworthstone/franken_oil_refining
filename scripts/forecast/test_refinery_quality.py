"""Replay PSM crude-quality observations through a real HTTP capture, CAS, ledger and CLI."""
import copy
import datetime as dt
import json
from fractions import Fraction
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import eia_vintages as eia
import forl_forecast as ff
import refinery_quality as quality
import test_bd_312_1 as transport


URL = "https://api.eia.gov/v2/petroleum/pnp/crq/data/?frequency=monthly&data[0]=value"
APRIL = dt.datetime(2023, 4, 30, 12, tzinfo=dt.timezone.utc)
JUNE = dt.datetime(2023, 6, 1, tzinfo=dt.timezone.utc)


def gulf_rows():
    # EIA DNav MCRAPP32 and MCRS1P32, January–March 2023.
    rows = []
    for date, gravity, sulfur in (("2023-01", "34.20", "1.17"), ("2023-02", "33.63", "1.24"),
                                  ("2023-03", "33.99", "1.24")):
        for series, proc, unit, value in (("MCRAPP32", "YCG", "D", gravity), ("MCRS1P32", "YCS", "%", sulfur)):
            rows.append({"period": date, "series": series, "product": "EPC0", "process": proc, "duoarea": "R30",
                         "units": unit, "value": value})
    return rows


class RefineryQuality(unittest.TestCase):
    def setUp(self):
        self.archive = transport.HttpCapture()
        self.addCleanup(self.archive.doCleanups)
        self.archive.setUp()

    def capture(self, rows, stamp=APRIL, url=URL):
        self.archive.data = transport.payload(rows, "monthly")
        with mock.patch.object(ff, "now", return_value=stamp):
            code, receipt = transport.call("fetch", *self.archive.args("SRC:EIA-04", url))
        self.assertEqual(code, 0, receipt)
        return receipt

    def report(self, **kwargs):
        args = dict(region="PADD 3", start="2023-01", end="2023-03", cutoff=ff.iso(APRIL), quality_url=URL,
                    store=self.archive.store, ledger=self.archive.ledger)
        return quality.report(**dict(args, **kwargs))

    def test_published_gulf_quality_from_the_cli(self):
        receipt = self.capture(gulf_rows())
        cmd = [sys.executable, quality.__file__, "--region", "PADD 3", "--start", "2023-01", "--end", "2023-02",
               "--quality-url", URL, "--as-of", ff.iso(APRIL), "--store", self.archive.store,
               "--ledger", self.archive.ledger]
        missing = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual((missing.returncode, json.loads(missing.stdout)["code"]), (2, 919))
        run = subprocess.run([*cmd, *transport.BUDGET], capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        report = json.loads(run.stdout)
        self.assertEqual(report["months"][0]["api_gravity"], "34.20")
        self.assertEqual(report["paired_months"], 2)
        self.assertEqual(report["change_first_to_last"], {"api_degrees": "-0.57", "sulfur_percentage_points": "0.07"})
        self.assertEqual(report["months"][1]["change_from_preceding_month"], report["change_first_to_last"])
        self.assertEqual(report["quality_source"]["archive"]["blake3"], receipt["blake3"])

    def test_withheld_absent_and_zero_have_different_meanings(self):
        rows = gulf_rows()
        rows[1]["value"] = "0"
        rows[2]["value"] = "W"
        del rows[3]
        rows[-1]["value"] = "-"
        self.capture(rows)
        report = self.report()
        self.assertEqual(report["paired_months"], 1)
        jan, feb, mar = report["months"]
        self.assertEqual((jan["sulfur_percent"], jan["status"]["sulfur_percent"]), ("0", "Reported"))
        self.assertEqual(feb["status"], {"api_gravity": "Withheld", "sulfur_percent": "Absent"})
        self.assertEqual(mar["status"]["sulfur_percent"], "Unreported")
        self.assertIsNone(mar["change_from_preceding_month"]["api_degrees"])
        self.assertEqual(report["change_first_to_last"], {"api_degrees": "-0.21", "sulfur_percentage_points": None})

    def test_national_series_and_irrelevant_regions(self):
        region = gulf_rows()[:2]
        national = [dict(region[0], duoarea="NUS", series="MCRAPUS2", value="-1.01"),
                    dict(region[1], duoarea="NUS", series="MCRS1US2", value="0.50")]
        self.capture(region + national)
        report = self.report(region="US", end="2023-01")
        self.assertEqual((report["paired_months"], report["months"][0]["api_gravity"]), (1, "-1.01"))
        self.assertEqual(report["quality_source"]["series"], {"api_gravity": "MCRAPUS2", "sulfur_percent": "MCRS1US2"})
        with self.assertRaises(ff.Refused) as caught:
            self.report(region="PADD 1")
        self.assertEqual(caught.exception.code, 506)

    def test_forbid_wrong_dimensions_units_and_impossible_domain(self):
        for index, update in ((0, {"duoarea": "R20"}), (0, {"product": "EPM0"}), (0, {"process": "YCS"}),
                              (0, {"units": "%"}), (0, {"value": "-131.5"}), (1, {"units": "D"}),
                              (1, {"value": "100.01"})):
            with self.subTest(update=update):
                rows = gulf_rows()
                rows[index].update(update)
                snapshot = eia.parse_payload(transport.payload(rows, "monthly"), URL, quality.SOURCE)
                snapshot["archive"] = {"utc": ff.iso(APRIL)}
                with self.assertRaises(ff.Refused) as caught:
                    quality.quality_rows("PADD 3", URL, snapshot, ["2023-01"])
                self.assertEqual(caught.exception.code, 902)

    def test_real_archive_selection_and_payload_authentication(self):
        rows = gulf_rows()
        early = self.capture(rows)
        changed = copy.deepcopy(rows)
        changed[2]["value"] = "33.69"
        late = self.capture(changed, JUNE)
        self.assertEqual(self.report()["months"][1]["api_gravity"], "33.63")
        now = self.report(cutoff=ff.iso(JUNE))
        self.assertEqual(now["months"][1]["api_gravity"], "33.69")
        self.assertEqual(now["quality_source"]["archive"]["blake3"], late["blake3"])
        path = Path(self.archive.store) / early["blake3"][7:]
        path.write_bytes(path.read_bytes() + b"changed")
        with self.assertRaises(ff.Refused) as caught:
            self.report()
        self.assertEqual(caught.exception.code, 505)

    def charge(self, values, stamp=APRIL, area="R30"):
        url = URL.replace("pnp/crq", "pnp/inpt2")
        periods = ["2023-01", "2023-02", "2023-03"]
        rows = [dict(period=period, duoarea=area, product="EPC0", process="YIY", units="MBBL",
                     series=f"MCRRO_{area}_1", value=value) for period, value in zip(periods, values)]
        return url, self.capture(rows, stamp, url)

    def test_gulf_blend_comparison_uses_charge_and_calendar_days(self):
        self.capture(gulf_rows())
        url, receipt = self.charge(["252976", "224632", "261306"])
        result = self.report(charge_url=url, split_month="2023-03")
        window = result["equivalent_blend"]
        self.assertEqual(window["charge_thousand_barrels"], "738914")
        self.assertEqual(Fraction(window["mean_daily_charge_thousand_barrels"]), Fraction(738914, 90))
        self.assertEqual(result["charge_source"]["archive"]["blake3"], receipt["blake3"])
        before = result["comparison"]["before"]
        self.assertEqual((before["api_gravity"], before["sulfur_percent"]), ("33.93", "1.20"))
        delta = result["comparison"]["change"]
        self.assertEqual((delta["api_degrees"], delta["sulfur_percentage_points"]), ("0.06", "0.04"))
        self.assertEqual(Fraction(delta["mean_daily_charge_thousand_barrels"]),
                         Fraction(261306, 31) - Fraction(477608, 59))

    def test_conversion_via_density_and_mass_weighted_sulfur(self):
        # Specific gravities 1.0 and 0.8 at equal volume. The pooled density is 0.9.
        rows = gulf_rows()[:4]
        for row, value in zip(rows, ("10", "2", "45.375", "0.2")):
            row["value"] = value
        self.capture(rows)
        url, _ = self.charge(["50", "50"])
        result = self.report(charge_url=url, end="2023-02")
        window = result["equivalent_blend"]
        self.assertEqual(window["api_gravity"], "25.72")
        self.assertEqual(window["sulfur_percent"], "1.20")
        self.assertEqual(window["charge_covered_thousand_barrels"], {"api_gravity": "100", "sulfur_percent": "100"})

    def test_partial_and_zero_volume_windows_do_not_publish_partial_means(self):
        rows = gulf_rows()
        rows[3]["value"] = "W"
        rows[4]["value"] = None
        self.capture(rows)
        url, _ = self.charge(["20", "10", "0"])
        report = self.report(charge_url=url, split_month="2023-03")
        whole = report["equivalent_blend"]
        self.assertIsNone(whole["sulfur_percent"])
        self.assertIsNotNone(whole["api_gravity"])
        self.assertEqual(whole["charge_covered_thousand_barrels"], {"api_gravity": "30", "sulfur_percent": "20"})
        after = report["comparison"]["after"]
        self.assertEqual((after["charge_thousand_barrels"], after["api_gravity"], after["sulfur_percent"]),
                         ("0", None, None))
        self.assertIsNone(report["comparison"]["change"]["api_degrees"])
        self.assertIsNone(report["comparison"]["change"]["sulfur_percentage_points"])

    def test_charge_window_authenticates_both_sources_and_requires_complete_charge(self):
        self.capture(gulf_rows())
        url, _ = self.charge(["20", "30"], JUNE)
        for overrides, code in (({"end": "2023-02"}, 510), ({"cutoff": ff.iso(JUNE)}, 506),
                                ({"split_month": "2023-01"}, 902), ({"split_month": "2023-04"}, 902)):
            with self.subTest(overrides=overrides), self.assertRaises(ff.Refused) as caught:
                self.report(charge_url=url, **overrides)
            self.assertEqual(caught.exception.code, code)

    def slate(self):
        components = [{"id": "heavy", "charge": "50", "api_gravity": "10", "sulfur_percent": "2"},
                      {"id": "light", "charge": "50", "api_gravity": "45.375", "sulfur_percent": "0.2"}]
        return {"schema": "forl.crude.charged-slate.v1", "unit": "thousand barrels", "region": "PADD 3",
                "tolerances": {"charge_thousand_barrels": "1", "api_degrees": "0.01",
                               "sulfur_percentage_points": "0.01"},
                "months": [{"period": "2023-01", "components": components}, {"period": "2023-02", "components": []}]}

    def test_cli_validates_candidate_charge_and_quality_on_their_own_bases(self):
        rows = gulf_rows()[:4]
        for row, value in zip(rows, ("25.72", "1.22", "34.2", "1.2")):
            row["value"] = value
        self.capture(rows)
        url, _ = self.charge(["101", "0"])
        case = self.slate()
        with tempfile.TemporaryDirectory() as temp:
            f = Path(temp) / "slate.json"
            f.write_text(json.dumps(case))
            cmd = [sys.executable, quality.__file__, "--region", "PADD 3", "--start", "2023-01", "--end", "2023-02",
                   "--quality-url", URL, "--charge-url", url, "--slate-case", str(f), "--as-of", ff.iso(APRIL),
                   "--store", self.archive.store, "--ledger", self.archive.ledger, *transport.BUDGET]
            run = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        check = json.loads(run.stdout)["slate_check"]
        self.assertEqual(check["case_digest"], ff.b3(ff.canonical(case)))
        self.assertEqual(check["quality_comparison_basis"], "AssumeReportedQualityRepresentsCharge")
        self.assertEqual(check["outside_tolerance_months"], ["2023-01"])
        self.assertEqual(check["incompletely_compared_months"], ["2023-02"])
        jan, feb = [row["checks"] for row in check["months"]]
        self.assertEqual((jan["charge"]["residual"], jan["charge"]["status"]), ("-1", "WithinTolerance"))
        self.assertEqual(jan["api_gravity"]["modeled"], "463/18")
        self.assertEqual(jan["api_gravity"]["status"], "WithinTolerance")
        self.assertEqual((jan["sulfur_percent"]["residual"], jan["sulfur_percent"]["excess_over_tolerance"]),
                         ("-1/50", "1/100"))
        self.assertEqual((feb["charge"]["status"], feb["api_gravity"]["status"]), ("WithinTolerance", "Unavailable"))

    def test_exact_threshold_precedes_rounding_and_withheld_is_inconclusive(self):
        case = self.slate()
        rows = gulf_rows()[:4]
        rows[0].update(value="25.72")
        rows[1].update(value="W")
        self.capture(rows)
        url, _ = self.charge(["100", "0"])
        # 463/18 displays as 25.72 while the actual difference is 1/450 degree.
        case["tolerances"]["api_degrees"] = "0.002"
        result = self.report(end="2023-02", charge_url=url, slate_case=case)["slate_check"]
        jan = result["months"][0]["checks"]
        self.assertEqual(jan["api_gravity"]["status"], "OutsideTolerance")
        self.assertEqual(jan["api_gravity"]["excess_over_tolerance"], "1/4500")
        self.assertEqual(jan["sulfur_percent"]["status"], "Unavailable")
        self.assertIsNone(jan["sulfur_percent"]["residual"])

    def test_reject_mismatched_or_ambiguous_slate_inputs(self):
        observations = [dict(period="2023-01", charge="100", api_gravity="25.72", sulfur_percent="1.2"),
                        dict(period="2023-02", charge="0", api_gravity=None, sulfur_percent=None)]
        for mutate in (lambda c: c.update(region="US"), lambda c: c.update(unit="barrels per day"),
                       lambda c: c["tolerances"].update(api_degrees=-1),
                       lambda c: c["months"].reverse(),
                       lambda c: c["months"][0]["components"][1].update(id="heavy"),
                       lambda c: c["months"][0]["components"][0].update(api_gravity="-131.5"),
                       lambda c: c["months"][0]["components"][0].update(sulfur_percent="100.1"),
                       lambda c: c["months"][0]["components"][0].update(charge="-1")):
            case = self.slate()
            mutate(case)
            with self.subTest(case=case), self.assertRaises(ff.Refused) as caught:
                quality.check_slate(case, "PADD 3", observations)
            self.assertEqual(caught.exception.code, 902)
        with self.assertRaises(ff.Refused):
            self.report(slate_case=self.slate())

    def endmembers(self):
        return {"schema": "forl.crude.two-endmember.v1", "region": "PADD 3", "first_share_bounds": ["0", "1"],
                "tolerances": {"api_degrees": "0.005", "sulfur_percentage_points": "0"},
                "endmembers": [{"id": "heavy", "api_gravity": "10", "sulfur_percent": "2"},
                               {"id": "light", "api_gravity": "45.375", "sulfur_percent": "0.2"}]}

    def test_inverse_cli_recovers_equal_volume_and_exposes_disjoint_quality_constraints(self):
        rows = gulf_rows()
        for row, value in zip(rows, ("25.72", "1.2", "45.375", "2", "33.99", "1.24")):
            row["value"] = value
        self.capture(rows)
        url, _ = self.charge(["101", "100", "0"])
        with tempfile.TemporaryDirectory() as temp:
            f = Path(temp) / "assays.json"
            f.write_text(json.dumps(self.endmembers()))
            cmd = [sys.executable, quality.__file__, "--region", "PADD 3", "--start", "2023-01", "--end", "2023-03",
                   "--quality-url", URL, "--charge-url", url, "--slate-case", str(f), "--as-of", ff.iso(APRIL),
                   "--store", self.archive.store, "--ledger", self.archive.ledger, *transport.BUDGET]
            run = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        result = json.loads(run.stdout)["endmember_inference"]
        jan, feb, mar = result["months"]
        self.assertEqual(jan["status"], "FeasibleWithBothProperties")
        self.assertEqual(jan["first_share"], {"min": "1/2", "max": "1/2"})
        self.assertEqual(jan["component_charge_thousand_barrels"]["light"], {"min": "101/2", "max": "101/2"})
        self.assertEqual(feb["status"], "IncompatibleUnderDeclaredBasis")
        self.assertTrue(all(feb["first_share_by_property"].values()))
        self.assertIsNone(feb["first_share"])
        self.assertEqual((mar["status"], mar["first_share"]), ("ZeroCharge", None))

    def test_inverse_degenerate_assays_missing_and_declared_bounds(self):
        case = self.endmembers()
        case["endmembers"][1].update(api_gravity="10", sulfur_percent="2")
        case["first_share_bounds"] = ["1/4", "1/2"]
        months = [dict(period="2023-01", charge="100", api_gravity="10", sulfur_percent=None),
                  dict(period="2023-02", charge="100", api_gravity=None, sulfur_percent=None),
                  dict(period="2023-03", charge="100", api_gravity=None, sulfur_percent="3")]
        one, none, contradicted = quality.infer_endmembers(case, "PADD 3", months)["months"]
        self.assertEqual((one["status"], none["status"]), ("FeasibleWithOneProperty", "NoQualityObservation"))
        self.assertEqual(none["first_share"], {"min": "1/4", "max": "1/2"})
        self.assertEqual(one["component_charge_thousand_barrels"]["light"], {"min": "50", "max": "75"})
        self.assertEqual(contradicted["status"], "IncompatibleUnderDeclaredBasis")
        self.assertIsNone(contradicted["first_share_by_property"]["sulfur_percent"])
        for invalid in (["1/2", "1/4"], ["0", "2"]):
            case["first_share_bounds"] = invalid
            with self.assertRaises(ff.Refused):
                quality.infer_endmembers(case, "PADD 3", months)

    def test_inverse_interval_contains_exactly_the_feasible_grid_blends(self):
        case = self.endmembers()
        case["tolerances"].update(api_degrees="6", sulfur_percentage_points="0.4")
        case["first_share_bounds"] = ["1/10", "4/5"]
        observed = {"period": "2023-01", "charge": "100", "api_gravity": "27", "sulfur_percent": "1.1"}
        for members in (case["endmembers"], list(reversed(case["endmembers"]))):
            case["endmembers"] = members
            first, second = members
            interval = quality.infer_endmembers(case, "PADD 3", [observed])["months"][0]["first_share"]
            lo, hi = map(Fraction, (interval["min"], interval["max"]))
            self.assertLess(lo, hi)
            for x in [lo, hi, *(Fraction(i, 100) for i in range(101))]:
                v1, v2 = x, 1 - x
                m1 = v1 * Fraction("141.5") / (Fraction("131.5") + Fraction(first["api_gravity"]))
                m2 = v2 * Fraction("141.5") / (Fraction("131.5") + Fraction(second["api_gravity"]))
                api = Fraction("141.5") / (m1 + m2) - Fraction("131.5")
                sulfur = (m1 * Fraction(first["sulfur_percent"]) + m2 * Fraction(second["sulfur_percent"])) / (m1 + m2)
                feasible = (Fraction("1/10") <= x <= Fraction("4/5") and abs(api - 27) <= 6
                            and abs(sulfur - Fraction("1.1")) <= Fraction("0.4"))
                self.assertEqual(lo <= x <= hi, feasible, (x, lo, hi))

    def test_refuse_wrong_table_and_partial_month(self):
        other = URL.replace("pnp/crq", "pnp/inpt2")
        self.capture(gulf_rows(), url=other)
        with self.assertRaises(ff.Refused) as caught:
            self.report(quality_url=other)
        self.assertEqual(caught.exception.code, 902)
        self.capture(gulf_rows(), dt.datetime(2023, 2, 15, tzinfo=dt.timezone.utc))
        for args in ({}, {"end": "2023-04"}, {"cutoff": "2019-01-01T00:00:00Z"}):
            with self.subTest(args=args), self.assertRaises(ff.Refused) as caught:
                self.report(**args)
            self.assertEqual(caught.exception.code, 510)


if __name__ == "__main__":
    unittest.main()
