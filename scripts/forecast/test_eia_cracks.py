"""Internal crack indices through real synthetic capture, CAS, grant and as-of paths."""
import contextlib
import copy
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import io
import json
from pathlib import Path
import unittest
from unittest import mock

import eia_cracks as cracks
import eia_market_rights as market
import eia_vintages as eia
import forl_forecast as ff
from test_eia_market_tapes import MarketFixture, NOW, PERIOD, SPOT, T1, T2, quote

SERIES = ("CRUDE", "GASOLINE", "DISTILLATE")
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "5"]


def basket(period=PERIOD, crude="80", gasoline="2.50", distillate="3.00"):
    return [quote(period, crude, series=SERIES[0], product="EPC0", units="Dollars per Barrel"),
            quote(period, gasoline, series=SERIES[1], product="EPM0", units="Dollars per Gallon"),
            quote(period, distillate, series=SERIES[2], product="EPD2D", units="Dollars per Gallon")]


class CrackHistory(MarketFixture):
    def run_case(self, cutoff=None, series=SERIES, **context):
        return cracks.history(SPOT, self.ledger, self.store,
                              cutoff or self.captures[-1]["utc"], *series,
                              **dict(self.context, **context))

    def cli(self, *extra, budget=BUDGET):
        args = ["--url", SPOT, "--ledger", self.ledger, "--store", self.store,
                "--as-of", self.captures[-1]["utc"], "--principal", self.context["principal"],
                "--purpose", self.context["purpose"], "--territory", self.context["territory"]]
        for role, series in zip(cracks.ROLES, SERIES):
            args.extend(["--" + role + "-series", series])
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = cracks.main([*args, *budget, *extra])
        return code, json.loads(output.getvalue())

    def test_plan_benchmark_and_exact_evidence_are_reproducible_without_writes(self):
        receipt = self.capture(basket())
        grant = self.grant()
        before = {str(p): p.read_bytes() for p in self.root.rglob("*") if p.is_file()}
        result = self.run_case()
        self.assertEqual(result, self.run_case())
        self.assertEqual(before, {str(p): p.read_bytes() for p in self.root.rglob("*") if p.is_file()})
        self.assertEqual(result["schema"], "forl.eia.crack-history.v1")
        self.assertEqual(result["archive"]["blake3"], receipt["blake3"])
        self.assertEqual(result["as_of"], receipt["utc"])
        self.assertEqual(result["availability_basis"], "FirstFetch")
        row = result["rows"][0]
        self.assertEqual((row["value"], row["value_encoding"], row["unit"], row["status"]),
                         ("32", "ExactRational", "USD/bbl of crude input", "Computed"))
        self.assertEqual(row["input_capture"], {k: receipt[k] for k in ("blake3", "bytes", "utc")})
        self.assertEqual(row["components"]["gasoline"]["publisher"]["value"], "2.50")
        self.assertEqual(result["derivation"]["selection"]["crude"]["series"], SERIES[0])
        self.assertEqual(result["derivation"]["selection"]["crude"]["dimensions"],
                         row["components"]["crude"]["dimensions"])
        for policy in (result["source_policy"], row["source_policy"], result["coverage"]["source_policy"]):
            self.assertEqual(policy, market.source_policy("SRC:EIA-15"))
            self.assertEqual(policy["visibility"], "Internal")
            self.assertFalse(policy["public_artifact_eligible"])
        self.assertIn(grant["id"], result["use_authorization"]["grant_ids"])
        self.assertFalse(result["qualification_asserted"])
        self.assertEqual((result["coverage"]["dates"], result["coverage"]["computed"],
                          result["coverage"]["gaps"]), (1, 1, 0))

    def test_small_decimal_differences_survive_exact_arithmetic(self):
        self.capture(basket(crude="80.0000000000000000000000000003",
                            gasoline="2.5000000000000000000000000001"))
        self.grant()
        actual = Fraction(self.run_case()["rows"][0]["value"])
        self.assertEqual(actual, Fraction(Decimal("32.0000000000000000000000000025")))
        self.assertNotEqual(actual, Fraction(32))

    def test_numeric_spelling_matches_the_intake_decimal_parser(self):
        self.capture(basket(gasoline="2_.50"))
        self.grant()
        result = self.run_case()
        self.assertEqual(result["rows"][0]["value"], "32")
        self.assertEqual(result["rows"][0]["components"]["gasoline"]["value"], "2_.50")

    def test_negative_prices_and_cracks_are_preserved(self):
        self.capture(basket(crude="100", gasoline="1", distillate="1")
                     + basket("2026-12-01", crude="-40")
                     + basket("2026-12-02", gasoline="-1"))
        self.grant()
        self.assertEqual([row["value"] for row in self.run_case()["rows"]], ["-58", "152", "-66"])

    def test_missing_components_keep_exact_date_union_and_rights(self):
        self.capture(basket()
                     + basket("2026-12-02", gasoline="NA")
                     + basket("2026-12-04")[1:]
                     + [quote("2026-12-06", "999", series="UNRELATED", product="OTHER")])
        self.grant()
        result = self.run_case()
        rows = result["rows"]
        self.assertEqual([row["period"] for row in rows], [PERIOD, "2026-12-02", "2026-12-04"])
        self.assertEqual([row["value"] for row in rows], ["32", None, None])
        self.assertEqual(rows[1]["missing_components"],
                         [{"role": "gasoline", "reason": "PublisherValueMissing"}])
        self.assertEqual(rows[2]["missing_components"],
                         [{"role": "crude", "reason": "ObservationAbsent"}])
        self.assertEqual(rows[1]["components"]["gasoline"]["publisher"]["value"], "NA")
        self.assertIsNone(rows[2]["components"]["crude"])
        self.assertEqual(result["coverage"]["missing_components_by_role"],
                         {"crude": 1, "gasoline": 1, "distillate": 0})
        self.assertEqual((result["coverage"]["computed"], result["coverage"]["gaps"]), (1, 2))
        self.assertTrue(all(row["source_policy"]["visibility"] == "Internal" for row in rows))

    def test_a_globally_absent_requested_series_refuses(self):
        self.capture(basket()[:2])
        self.grant()
        with self.assertRaises(ff.Refused) as caught:
            self.run_case()
        self.assertEqual(caught.exception.code, 506)
        self.assertEqual(caught.exception.kw["missing_series"],
                         [{"role": "distillate", "series": "DISTILLATE"}])

    def test_roles_require_distinct_explicit_series_before_reading(self):
        for selection in (("CRUDE", "CRUDE", "DISTILLATE"), ("", "GASOLINE", "DISTILLATE"),
                          (" CRUDE", "GASOLINE", "DISTILLATE"), ("CRUDE", None, "DISTILLATE")):
            with self.subTest(selection=selection), mock.patch.object(eia, "as_of") as reader:
                with self.assertRaises(ff.Refused) as caught:
                    self.run_case(ff.iso(T1), series=selection)
                self.assertEqual(caught.exception.code, 902)
                reader.assert_not_called()

    def test_series_identity_must_be_unique_and_stable_across_the_capture(self):
        changes = [dict(basket()[0], duoarea="R99"),
                   dict(basket()[0], period="2026-12-01", product="ANOTHER_PRODUCT")]
        for index, changed in enumerate(changes):
            receipt = self.capture(basket() + [changed], at=T1 + dt.timedelta(minutes=index))
            self.grant([receipt], id=f"identity-{index}")
            with self.subTest(changed=changed), self.assertRaises(ff.Refused) as caught:
                self.run_case()
            self.assertEqual(caught.exception.code, 902)

    def test_role_units_cannot_be_silently_converted_or_relabelled(self):
        for index, (role, unit) in enumerate(((0, "Dollars per Gallon"), (1, "$/BBL"),
                                              (2, "Cents per Gallon"), (1, "EUR/gal"))):
            rows = basket()
            rows[role]["units"] = unit
            receipt = self.capture(rows, at=T1 + dt.timedelta(minutes=index))
            self.grant([receipt], id=f"unit-{index}")
            with self.subTest(unit=unit), self.assertRaises(ff.Refused) as caught:
                self.run_case()
            self.assertEqual(caught.exception.code, 902)

    def test_asof_revision_changes_never_rewrite_the_earlier_crack(self):
        early = self.capture(basket(), at=T1)
        later = self.capture(basket(gasoline="3.00"), at=T2)
        self.grant()
        first = self.run_case(early["utc"])
        revised = self.run_case(later["utc"])
        self.assertEqual(first["rows"][0]["value"], "32")
        self.assertEqual(revised["rows"][0]["value"], "46")
        self.assertNotEqual(first["archive"]["blake3"], revised["archive"]["blake3"])
        self.assertEqual(first, self.run_case(early["utc"]))
        with self.assertRaises(ff.Refused) as caught:
            self.run_case(ff.iso(T1 - dt.timedelta(microseconds=1)))
        self.assertEqual(caught.exception.code, 510)

    def test_current_authorization_is_required_and_public_reads_refuse(self):
        self.capture(basket())
        with self.assertRaises(ff.Refused) as caught:
            self.run_case()
        self.assertEqual(caught.exception.code, 508)
        self.grant(id="expired", valid_until=ff.iso(NOW - dt.timedelta(seconds=1)))
        with self.assertRaises(ff.Refused) as caught:
            self.run_case()
        self.assertEqual(caught.exception.code, 508)
        self.grant(id="current")
        for change in ({"principal": "another-desk"}, {"purpose": "Commercial"}, {"territory": "CA"}):
            with self.subTest(change=change), self.assertRaises(ff.Refused) as caught:
                self.run_case(**change)
            self.assertEqual(caught.exception.code, 508)
        with mock.patch.object(eia, "load_locator", side_effect=AssertionError("must not read bytes")):
            with self.assertRaises(ff.Refused) as caught:
                self.run_case(visibility="Public")
            self.assertEqual(caught.exception.code, 513)

    def test_corrupt_payload_or_grant_evidence_cannot_produce_a_crack(self):
        receipt = self.capture(basket())
        grant = self.grant()
        for locator in (receipt, grant["basis"]["evidence"]):
            path = Path(self.store, locator["blake3"][7:])
            original = path.read_bytes()
            try:
                path.write_bytes(b"tampered")
                with self.subTest(locator=locator), self.assertRaises(ff.Refused) as caught:
                    self.run_case()
                self.assertEqual(caught.exception.code, 505)
            finally:
                path.write_bytes(original)

    def test_cli_produces_positive_output_and_enforces_the_budget(self):
        self.capture(basket())
        self.grant()
        code, result = self.cli()
        self.assertEqual(code, 0, result)
        self.assertEqual(result["rows"][0]["value"], "32")
        self.assertEqual(result["use_authorization"]["action"], "Analyze")
        for budget in ([], ["--cores", "nan", "--mem-gb", "1", "--wall-min", "5"],
                       ["--cores", "1", "--mem-gb", "0", "--wall-min", "5"]):
            code, result = self.cli(budget=budget)
            self.assertEqual((code, result["code"]), (2, 919))
        code, result = self.cli("--visibility", "Public")
        self.assertEqual((code, result["code"]), (7, 513))


if __name__ == "__main__":
    unittest.main()
