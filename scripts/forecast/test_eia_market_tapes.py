"""Synthetic market payloads through capture, CAS, scoped grants and vintage replay.

No fixture grants real access or carries third-party prices. The base fixture is
shared with analytical consumer tests and intentionally has no test methods.
"""
import contextlib
import copy
import datetime as dt
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_vintages as eia
import forl_forecast as ff

SPOT_ID = "SRC:EIA-15"
RETAIL_ID = "SRC:EIA-17"
SPOT = "https://api.eia.gov/v2/petroleum/pri/spt/data/?frequency=daily&data%5B0%5D=value"
RETAIL = "https://api.eia.gov/v2/petroleum/pri/gnd/data/?frequency=weekly&data%5B0%5D=value"
NOW = dt.datetime(2026, 12, 7, 12, tzinfo=dt.timezone.utc)
T1, T2 = NOW - dt.timedelta(days=2), NOW - dt.timedelta(days=1)
PERIOD = "2026-11-30"
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]


def quote(period=PERIOD, value="80", **extra):
    return {"period": period, "value": value, "series": "RWTC",
            "duoarea": "YCUOK", "product": "EPC0", "process": "PF4",
            "units": "Dollars per Barrel", **extra}


def payload(rows, frequency="daily"):
    return json.dumps({"apiVersion": "2.1.14", "response": {
        "frequency": frequency, "dateFormat": "YYYY-MM-DD",
        "total": str(len(rows)), "data": rows}}).encode()


class Response(io.BytesIO):
    def __init__(self, data):
        super().__init__(data)
        self.status = 200
        self.headers = {"Content-Length": str(len(data))}


class MarketFixture(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="forl-market-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.ledger = str(self.root / "ledger")
        self.store = str(self.root / "cas")
        Path(self.ledger).mkdir()
        Path(self.store).mkdir()
        self.context = {"principal": "research-desk", "purpose": "Research", "territory": "US"}
        self.time = NOW
        clock = mock.patch.object(ff, "now", side_effect=lambda: self.time)
        clock.start()
        self.addCleanup(clock.stop)
        credential = mock.patch.dict(os.environ, {"EIA_API_KEY": "synthetic-market-test-key"})
        credential.start()
        self.addCleanup(credential.stop)
        self.captures = []
        self.grant_number = 0
        self.evidence = self.keep(b"SYNTHETIC TEST ONLY: research-desk may Analyze specified synthetic payloads in US.")

    def keep(self, data):
        digest = ff.b3(data)
        (Path(self.store) / digest[7:]).write_bytes(data)
        return {"blake3": digest, "bytes": len(data)}

    def capture(self, rows=None, *, source=SPOT_ID, url=None, at=T1, data=None):
        url = url or (SPOT if source == SPOT_ID else RETAIL)
        data = data if data is not None else payload(
            [quote()] if rows is None else rows, "daily" if source == SPOT_ID else "weekly")
        before = self.time
        self.time = at
        try:
            with mock.patch.object(eia.urllib.request, "urlopen", return_value=Response(data)):
                receipt = eia.fetch_input(url, source, self.store, str(Path(self.ledger) / "inputs.jsonl"))
        finally:
            self.time = before
        self.captures.append(receipt)
        return receipt

    def grant(self, captures=None, **updates):
        captures = self.captures if captures is None else captures
        self.grant_number += 1
        grant = {"schema": "forl.eia.market-use-grant.v1", "id": f"synthetic-grant-{self.grant_number}",
                 "source_id": SPOT_ID, "grantee": self.context["principal"],
                 "purpose": self.context["purpose"], "territory": self.context["territory"],
                 "query_url": SPOT,
                 "payloads": [{key: receipt[key] for key in ("blake3", "bytes")} for receipt in captures],
                 "actions": ["Analyze"], "valid_from": ff.iso(NOW - dt.timedelta(days=10)),
                 "valid_until": ff.iso(NOW + dt.timedelta(days=10)),
                 "basis": {"kind": "WrittenConsent", "evidence": dict(self.evidence)}, **updates}
        ff.append_line(str(Path(self.ledger) / "use_grants.jsonl"), grant)
        return grant

    def read(self, cutoff=None, *, source=SPOT_ID, url=None, **context):
        return eia.as_of(url or (SPOT if source == SPOT_ID else RETAIL), source,
                         self.ledger, self.store,
                         cutoff or self.captures[-1]["utc"], **dict(self.context, **context))

    def history(self, cutoff=None, *, source=SPOT_ID, url=None, period=PERIOD, **context):
        return eia.history(url or (SPOT if source == SPOT_ID else RETAIL), source,
                           self.ledger, self.store, cutoff or self.captures[-1]["utc"],
                           period, None, [], **dict(self.context, **context))

    def write_grants(self, rows):
        path = Path(self.ledger) / "use_grants.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in rows))

    def assert_internal(self, report, family="F7"):
        policy = report["source_policy"]
        self.assertEqual(policy["visibility"], "Internal")
        self.assertEqual(policy["family"], family)
        self.assertFalse(policy["public_artifact_eligible"])
        self.assertFalse(policy["public_forecast_eligible"])


class Parsing(unittest.TestCase):
    def test_daily_negative_price_and_missing_sessions_are_preserved(self):
        rows = [quote("2020-04-17", "18.31"), quote("2020-04-20", "-37.63"),
                quote("2020-04-21", "NA")]
        result = eia.parse_payload(payload(rows), SPOT, SPOT_ID)
        self.assertEqual([row["period"] for row in result["rows"]], [row["period"] for row in rows])
        self.assertEqual([row["value"] for row in result["rows"]], ["18.31", "-37.63", None])
        self.assertEqual(result["rows"][1]["publisher"], rows[1])
        self.assertTrue(all(row["frequency"] == "daily" and row["observation_kind"] == "DailySpotPrice"
                            for row in result["rows"]))
        self.assertEqual(result["rows"][0]["unit"], "Dollars per Barrel")
        obligations = result["source_policy"]["obligations"]
        self.assertTrue({"ThirdPartyValues", "NoRawRedistribution", "NoDerivedRedistribution"}.issubset(obligations))

    def test_retail_is_an_internal_weekly_price_with_its_original_unit(self):
        row = quote(value="3.129", units="Dollars per Gallon", series="EMM_EPM0_PTE_R30_DPG")
        result = eia.parse_payload(payload([row], "weekly"), RETAIL, RETAIL_ID)
        self.assertEqual(result["source_id"], RETAIL_ID)
        self.assertEqual(result["rows"][0]["unit"], row["units"])
        self.assertEqual(result["rows"][0]["observation_kind"], "WeeklyRetailPrice")
        self.assertEqual(result["source_policy"]["family"], "F7r")
        self.assertEqual(result["source_policy"]["visibility"], "Internal")
        # Intake preserves publisher units; a particular analysis validates its own units.
        other = eia.parse_payload(payload([dict(row, units="publisher-specific unit")], "weekly"), RETAIL, RETAIL_ID)
        self.assertEqual(other["rows"][0]["unit"], "publisher-specific unit")

    def test_source_cannot_be_relabelled_or_change_its_route_or_frequency(self):
        for url, source in [(SPOT, RETAIL_ID), (RETAIL, SPOT_ID), (SPOT, "SRC:EIA-03"),
                            (SPOT.replace("daily", "weekly"), SPOT_ID),
                            (RETAIL.replace("weekly", "daily"), RETAIL_ID)]:
            with self.subTest(url=url, source=source), self.assertRaises(ff.Refused) as caught:
                eia.query(url, source)
            self.assertEqual(caught.exception.code, 902)
        with self.assertRaises(ff.Refused):
            eia.parse_payload(payload([quote()], "weekly"), SPOT, SPOT_ID)

    def test_invalid_price_payloads_cannot_enter_the_archive(self):
        variants = [[quote(value="NaN")], [quote(value="Infinity")], [quote(value=80.0)],
                    [quote("2026-02-30")], [quote(units=None)], [quote(), quote()]]
        for rows in variants:
            with self.subTest(rows=rows), self.assertRaises(ff.Refused) as caught:
                eia.parse_payload(payload(rows), SPOT, SPOT_ID)
            self.assertEqual(caught.exception.code, 902)
        body = json.loads(payload([quote()]))
        body["response"]["total"] = "5001"
        with self.assertRaises(ff.Refused):
            eia.parse_payload(json.dumps(body).encode(), SPOT, SPOT_ID)

    def test_market_support_does_not_admit_public_wk0_models(self):
        for source, url, frequency in [(SPOT_ID, SPOT, "daily"), (RETAIL_ID, RETAIL, "weekly")]:
            q = {"family": "F1", "source_id": source, "input_urls": [url], "eia_series": "RWTC",
                 "eia_units": "Dollars per Barrel", "series": "PET.W_NA_YUP_R30_PER.W", "unit": "percent"}
            with self.subTest(source=source), self.assertRaises(ff.Refused) as caught:
                eia.weekly_series(payload([quote()], frequency), q)
            self.assertEqual(caught.exception.code, 902)


class MarketArchive(MarketFixture):
    def test_spot_capture_is_not_an_analysis_grant(self):
        receipt = self.capture([quote(value="-37.63")])
        self.assertEqual(receipt["url"], SPOT)
        self.assertNotIn("synthetic-market-test-key", json.dumps(receipt))
        self.assertEqual(receipt["availability_basis"], "FirstFetch")
        self.assertEqual(receipt["source_policy"]["visibility"], "Internal")
        with mock.patch.object(eia, "load_locator", side_effect=AssertionError("price bytes read without permission")):
            with self.assertRaises(ff.Refused) as caught:
                self.read()
        self.assertEqual(caught.exception.code, 508)
        # The legacy source-only flag is deliberately not an evidenced, scoped grant.
        self.write_grants([{"source_id": SPOT_ID, "uses": ["Analyze"]}])
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 508)

    def test_exact_grant_allows_negative_spot_read_with_bound_evidence(self):
        receipt = self.capture([quote(value="-37.63")])
        self.grant()
        before = {str(p.relative_to(self.root)): p.read_bytes() for p in self.root.rglob("*") if p.is_file()}
        result = self.read()
        after = {str(p.relative_to(self.root)): p.read_bytes() for p in self.root.rglob("*") if p.is_file()}
        self.assertEqual(before, after)
        self.assertEqual(result["rows"][0]["value"], "-37.63")
        self.assertEqual(result["archive"]["blake3"], receipt["blake3"])
        self.assertEqual(result["availability_basis"], "FirstFetch")
        self.assert_internal(result)
        self.assertEqual(result["rows"][0]["source_policy"], result["source_policy"])
        self.assertTrue(result["use_authorization"])

    def test_grants_cannot_be_borrowed_or_widened(self):
        receipt = self.capture()
        grant = self.grant()
        for override in ({"principal": "another-desk"}, {"purpose": "Commercial"}, {"territory": "CA"}):
            with self.subTest(override=override), self.assertRaises(ff.Refused) as caught:
                self.read(**override)
            self.assertEqual(caught.exception.code, 508)
        for update in ({"query_url": SPOT + "&length=5000"},
                       {"payloads": [{"blake3": "blake3:" + "0" * 64, "bytes": receipt["bytes"]}]},
                       {"payloads": [{"blake3": receipt["blake3"], "bytes": receipt["bytes"] + 1}]}):
            self.write_grants([dict(grant, **update)])
            with self.subTest(update=update), self.assertRaises(ff.Refused) as caught:
                self.read()
            self.assertEqual(caught.exception.code, 508)

    def test_historical_cutoff_does_not_revive_expired_grant(self):
        receipt = self.capture()
        self.grant(valid_until=ff.iso(T2))
        with self.assertRaises(ff.Refused) as caught:
            self.read(receipt["utc"])
        self.assertEqual(caught.exception.code, 508)

    def test_revision_history_requires_each_prior_payload(self):
        first = self.capture([quote(value="80")])
        last = self.capture([quote(value="81")], at=T2)
        grant = self.grant([last])
        self.assertEqual(self.read()["rows"][0]["value"], "81")
        with self.assertRaises(ff.Refused) as caught:
            self.history()
        self.assertEqual(caught.exception.code, 508)
        self.write_grants([dict(grant, payloads=[{k: r[k] for k in ("blake3", "bytes")} for r in (first, last)])])
        report = self.history()
        self.assertEqual([row["change"] for row in report["changes"]], ["Appeared", "Revised"])
        self.assertEqual(report["changes"][-1]["before"]["value"], "80")
        self.assertEqual(report["changes"][-1]["after"]["value"], "81")
        self.assertEqual(self.read(first["utc"])["rows"][0]["value"], "80")
        self.assert_internal(report)
        self.assertEqual(report["changes"][-1]["before"]["source_policy"], report["source_policy"])
        self.assertEqual(report["changes"][-1]["after"]["source_policy"], report["source_policy"])

    def test_equal_numeric_spelling_is_unchanged_but_unit_change_is_a_revision(self):
        self.capture([quote(value="2.10", units="Dollars per Gallon")], source=RETAIL_ID)
        self.capture([quote(value="2.1", units="Dollars per Gallon")], source=RETAIL_ID, at=T2)
        history = self.history(source=RETAIL_ID)
        self.assertEqual(len(history["changes"]), 1)
        self.assertEqual(history["captures_considered"], 2)
        self.capture([quote(value="2.1", units="Cents per Gallon")], source=RETAIL_ID, at=NOW)
        last = self.history(source=RETAIL_ID)["changes"][-1]
        self.assertEqual(last["change"], "Revised")
        self.assertEqual((last["before"]["unit"], last["after"]["unit"]),
                         ("Dollars per Gallon", "Cents per Gallon"))

    def test_missing_or_modified_permission_evidence_refuses(self):
        self.capture()
        self.grant()
        path = Path(self.store) / self.evidence["blake3"][7:]
        original = path.read_bytes()
        path.write_bytes(b"X" + original[1:])
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 505)
        path.rename(path.with_suffix(".withheld"))
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 506)

    def test_public_request_refuses_before_network_or_archive_reads(self):
        self.capture()
        self.grant()
        with mock.patch.object(eia.urllib.request, "urlopen", side_effect=AssertionError("network used")), \
                mock.patch.object(eia, "read_receipts", side_effect=AssertionError("archive read")):
            for source, url in ((SPOT_ID, SPOT), (RETAIL_ID, RETAIL)):
                calls = [lambda: eia.fetch_input(url, source, self.store, str(Path(self.ledger) / "inputs.jsonl"),
                                                visibility="Public"),
                         lambda: self.read(source=source, visibility="Public"),
                         lambda: self.history(source=source, visibility="Public")]
                for run in calls:
                    with self.subTest(source=source, run=run), self.assertRaises(ff.Refused) as caught:
                        run()
                    self.assertEqual(caught.exception.code, 513)

    def test_rewritten_receipt_cannot_drop_market_policy(self):
        receipt = self.capture()
        self.grant()
        changed = dict(receipt)
        changed.pop("source_policy")
        path = Path(self.ledger) / "inputs.jsonl"
        path.write_text(json.dumps(changed) + "\n")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 505)

    def test_website_terms_change_flags_review_without_revoking_written_consent(self):
        self.capture()
        self.grant()
        rows = [{"source_id": SPOT_ID, "kind": "classification", "utc": ff.iso(T1),
                 "text_blake3": "blake3:" + "a" * 64},
                {"source_id": SPOT_ID, "kind": "check", "utc": ff.iso(T2),
                 "text_blake3": "blake3:" + "b" * 64}]
        for row in rows:
            ff.append_line(str(Path(self.ledger) / "source_terms.jsonl"), row)
        result = self.read()
        self.assertEqual(result["terms_review"]["status"], "ReviewRequired")
        self.assertFalse(result["terms_review"]["permission_revoked"])

    def test_duplicate_grant_members_refuse_instead_of_reinterpreting_authority(self):
        self.capture()
        grant = self.grant()
        encoded = json.dumps(grant)
        duplicate = encoded.replace('"grantee": "research-desk"',
                                    '"grantee": "another-desk", "grantee": "research-desk"')
        self.assertNotEqual(encoded, duplicate)
        (Path(self.ledger) / "use_grants.jsonl").write_text(duplicate + "\n")
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 902)

    def test_malformed_versioned_grants_and_conflicting_ids_refuse(self):
        self.capture()
        grant = self.grant()
        for update in ({"valid_until": None}, {"actions": ["Fit"]}, {"grantee": "*"},
                       {"territory": "*"}, {"extra": "ignored?"},
                       {"basis": {"kind": "PublishedTerms", "evidence": self.evidence}}):
            self.write_grants([dict(grant, **update)])
            with self.subTest(update=update), self.assertRaises(ff.Refused) as caught:
                self.read()
            self.assertEqual(caught.exception.code, 902)
        self.write_grants([grant, dict(grant, purpose="Commercial")])
        with self.assertRaises(ff.Refused) as caught:
            self.read()
        self.assertEqual(caught.exception.code, 505)

    def test_separate_grants_can_cover_a_history_without_widening_either(self):
        first = self.capture([quote(value="80")])
        second = self.capture([quote(value="82")], at=T2)
        self.grant([first])
        self.grant([second])
        result = self.history()
        self.assertEqual(result["captures_considered"], 2)
        self.assertEqual(result["changes"][-1]["after"]["value"], "82")
        self.assert_internal(result)

    def test_expiry_during_permission_evidence_verification_refuses(self):
        self.capture()
        expiry = NOW + dt.timedelta(seconds=1)
        self.grant(valid_until=ff.iso(expiry))
        read = eia.load_locator

        def advance_after_evidence(locator, store):
            data = read(locator, store)
            if locator["blake3"] == self.evidence["blake3"]:
                self.time = expiry
            return data

        with mock.patch.object(eia, "load_locator", side_effect=advance_after_evidence):
            with self.assertRaises(ff.Refused) as caught:
                self.read()
        self.assertEqual(self.time, expiry)
        self.assertEqual(caught.exception.code, 508)

    def test_market_cli_passes_exact_grant_context(self):
        receipt = self.capture([quote(value="82")])
        self.grant()
        args = ["as-of", "--url", SPOT, "--source-id", SPOT_ID, "--ledger", self.ledger,
                "--store", self.store, "--as-of", receipt["utc"], "--principal", "research-desk",
                "--purpose", "Research", "--territory", "US", *BUDGET]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = eia.main(args)
        self.assertEqual(code, 0, output.getvalue())
        self.assertEqual(json.loads(output.getvalue())["rows"][0]["value"], "82")
        args[args.index("US")] = "CA"
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = eia.main(args)
        self.assertEqual(code, 7, output.getvalue())
        self.assertEqual(json.loads(output.getvalue())["code"], 508)

    def test_retail_positive_capture_asof_and_revisions(self):
        first = self.capture([quote(value="3.129", units="Dollars per Gallon")], source=RETAIL_ID)
        last = self.capture([quote(value="3.119", units="Dollars per Gallon")], source=RETAIL_ID, at=T2)
        early, later = self.read(first["utc"], source=RETAIL_ID), self.read(last["utc"], source=RETAIL_ID)
        self.assertEqual(early["rows"][0]["value"], "3.129")
        self.assertEqual(later["rows"][0]["value"], "3.119")
        self.assertEqual(early["source_policy"]["tier"], "TierA")
        self.assert_internal(later, "F7r")
        report = self.history(source=RETAIL_ID)
        self.assertEqual(report["changes"][-1]["change"], "Revised")
        self.assertEqual(report["changes"][-1]["previous_capture"]["blake3"], first["blake3"])
        self.assert_internal(report, "F7r")


if __name__ == "__main__":
    unittest.main()
