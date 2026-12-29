#!/usr/bin/env python3
"""EPA production quantities, retained catalogue evidence and visible editions."""
import calendar
import contextlib
import datetime as dt
import csv
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
import urllib.error

import epa_rins as epa
import forl_forecast as ff
from test_cer_apportionment import Response

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "epa_rins"
SAMPLE = (FIXTURES / "sample_2026_10.csv").read_bytes()
SEPTEMBER = (FIXTURES / "sample_2026_09.csv").read_bytes()
CATALOGUE = (FIXTURES / "catalogue.html").read_bytes()
T1 = dt.datetime(2026, 12, 5, 12, tzinfo=dt.timezone.utc)
T2, T3, T4 = (T1 + dt.timedelta(days=i) for i in (1, 2, 3))


def edition_url(edition):
    """Synthetic official-shape locator; fixtures never prove historical availability."""
    year, month = map(int, edition.split("-"))
    following_year, following_month = (year + 1, 1) if month == 12 else (year, month + 1)
    return (f"https://www.epa.gov/system/files/other-files/{following_year}-{following_month:02d}/"
            f"rindata_{calendar.month_abbr[month].lower()}{year}.csv")


def catalogue(editions=("2026-09", "2026-10")):
    if not isinstance(editions, dict):
        editions = {edition: edition_url(edition) for edition in editions}
    links = []
    for edition, url in sorted(editions.items()):
        year, month = map(int, edition.split("-"))
        links.append(f'<a href="{url}">RIN generation and renewable fuel volume production by month '
                     f'from {calendar.month_name[month]} {year} (csv)</a>')
    return ("<html><body>" + "\n".join(links) + "</body></html>").encode()


def quote(period="2026-10", d_code="4", **updates):
    year, month = period.split("-")
    row = {"FUEL_CODE": d_code, "RIN_YEAR": year, "Production Month": str(int(month)),
           "RIN_QUANTITY": "757874955", "BATCH_VOLUME": "466668895"}
    return dict(row, **updates)


def payload(rows):
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=epa.COLUMNS)
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode()


class RinsFixture(unittest.TestCase):
    """Shared real capture fixture for F6 integration; no inherited test methods."""
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-epa-rins-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.clock = T1
        clock = mock.patch.object(ff, "now", side_effect=lambda: self.clock)
        clock.start()
        self.addCleanup(clock.stop)

    def opener(self, data=SAMPLE, edition="2026-10", catalogue_data=None, after_read=None):
        catalogue_data = catalogue([edition]) if catalogue_data is None else catalogue_data
        bodies = {epa.CATALOGUE_URL: catalogue_data, edition_url(edition): data}
        return lambda request, **kwargs: Response(request.full_url, bodies[request.full_url], after_read)

    def capture(self, data=SAMPLE, at=T1, edition="2026-10", catalogue_data=None, after_read=None):
        self.clock = at
        with mock.patch.object(epa.urllib.request, "urlopen",
                               side_effect=self.opener(data, edition, catalogue_data, after_read)) as fetch:
            receipt = epa.fetch_input(self.ledger, self.store, edition)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list],
                         [epa.CATALOGUE_URL, edition_url(edition)])
        return receipt

    def read(self, cutoff=T3, **selection):
        return epa.as_of(self.ledger, self.store, ff.iso(cutoff), **selection)

    def rewrite(self, *receipts):
        Path(self.ledger, "inputs.jsonl").write_text("".join(json.dumps(row) + "\n" for row in receipts))

    def assert_refused(self, code, function, *args, **kwargs):
        with self.assertRaises(ff.Refused) as caught:
            function(*args, **kwargs)
        self.assertEqual(caught.exception.code, code, caught.exception.record())
        return caught.exception

    def cli(self, command, *args, budget=True):
        stream = io.StringIO()
        argv = [command, "--ledger", self.ledger, "--store", self.store, *args]
        if budget:
            argv += ["--cores", "1", "--mem-gb", "1", "--wall-min", "5"]
        with contextlib.redirect_stdout(stream):
            code = epa.main(argv)
        return code, json.loads(stream.getvalue())


class EPAMonthlyRins(RinsFixture):
    def test_real_records_preserve_generation_fuel_volume_and_sparse_d_codes(self):
        result = epa.parse_payload(SAMPLE, "2026-10")
        self.assertEqual(len(result["rows"]), 8)
        self.assertEqual({row["d_code"] for row in result["rows"]}, set(epa.D_CODES))
        row = next(row for row in result["rows"] if epa.identity(row) == ("2026-10", "4"))
        self.assertEqual((row["rin_quantity"], row["batch_volume"]), ("757874955", "466668895"))
        self.assertEqual((row["rin_year"], row["production_month"]), ("2026", "10"))
        for row in result["rows"]:
            self.assertEqual((row["rin_unit"], row["batch_volume_unit"]), ("RINs", "gallons"))
            self.assertEqual(row["source_policy"]["source_id"], "SRC:EPA-23")
            self.assertEqual(row["observation_kind"], "ReportedRinGeneration")
        self.capture()
        self.assertEqual(self.read(d_code="7")["rows"][0]["period"], "2026-01")
        self.assert_refused(506, self.read, period="2026-10", d_code="7")
        self.assertFalse(result["qualification_asserted"])

    def test_literal_zero_blank_cells_and_absent_months_are_distinct(self):
        rows = [quote("2026-08", RIN_QUANTITY="0", BATCH_VOLUME=""),
                quote("2026-10", RIN_QUANTITY="", BATCH_VOLUME="0")]
        self.capture(payload(rows))
        found = self.read(d_code="4")["rows"]
        self.assertEqual([row["period"] for row in found], ["2026-08", "2026-10"])
        self.assertEqual((found[0]["rin_quantity"], found[0]["batch_volume"]), ("0", None))
        self.assertEqual((found[1]["rin_quantity"], found[1]["batch_volume"]), (None, "0"))
        self.assert_refused(506, self.read, period="2026-09")
        self.assert_refused(506, self.read, d_code="3")
        self.assert_refused(902, self.read, d_code=4)
        self.assert_refused(902, self.read, d_code="D4")

    def test_complete_responses_and_catalogue_bytes_define_first_fetch(self):
        def arrives(url):
            self.clock += dt.timedelta(seconds=11 if url == epa.CATALOGUE_URL else 19)
        receipt = self.capture(catalogue_data=CATALOGUE, after_read=arrives)
        self.assertEqual(receipt["utc"], ff.iso(T1 + dt.timedelta(seconds=30)))
        self.assertEqual(receipt["url"], edition_url("2026-10"))
        self.assertEqual(receipt["catalogue"]["url"], epa.CATALOGUE_URL)
        self.assertEqual(epa.archive.load_locator(receipt, self.store), SAMPLE)
        self.assertEqual(epa.archive.load_locator(receipt["catalogue"], self.store), CATALOGUE)
        self.assert_refused(510, self.read, T1 + dt.timedelta(seconds=29))
        result = self.read(T1 + dt.timedelta(seconds=30))
        self.assertEqual(result["archive"], receipt)
        self.assertEqual(result["availability_basis"], "FirstFetch")
        self.assert_refused(510, self.read, dt.datetime(2026, 11, 1, tzinfo=dt.timezone.utc), period="2010-07")

    def test_real_editions_record_revisions_with_both_snapshot_evidence(self):
        older = self.capture(SEPTEMBER, at=T1, edition="2026-09", catalogue_data=CATALOGUE)
        newer = self.capture(SAMPLE, at=T2, catalogue_data=CATALOGUE)
        self.assertEqual(self.read(T1, period="2025-12", d_code="3")["rows"][0]["rin_quantity"], "115329465")
        self.assertEqual(self.read(T2, period="2025-12", d_code="3")["rows"][0]["rin_quantity"], "115840900")
        result = epa.history(self.ledger, self.store, ff.iso(T2), "2025-12", d_code="3")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared", "Revised"])
        change = result["changes"][1]
        self.assertEqual(change["previous_capture"]["blake3"], older["blake3"])
        self.assertEqual(change["capture"]["blake3"], newer["blake3"])
        self.assertEqual(change["capture"]["catalogue"], newer["catalogue"])
        self.assertEqual(change["source_policy"], epa.source_policy())

    def test_late_old_edition_backfill_cannot_rewind_current_observations(self):
        newer = self.capture(at=T1)
        older = self.capture(SEPTEMBER, at=T2, edition="2026-09")
        self.assertEqual(self.read(T2)["archive"], newer)
        self.assertEqual(self.read(T2, edition="2026-09")["archive"], older)
        result = epa.history(self.ledger, self.store, ff.iso(T2), "2025-12", d_code="3")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared"])
        self.assertEqual(result["changes"][0]["after"]["rin_quantity"], "115840900")
        self.assertEqual(result["ignored_older_captures"][0]["blake3"], older["blake3"])
        self.assertEqual(result["captures_considered"], 2)
        self.assertEqual(result["selection_rule"], "NewestVisibleEditionThenLatestCapture")
        explicit = epa.history(self.ledger, self.store, ff.iso(T2), "2025-12", edition="2026-09", d_code="3")
        self.assertEqual(explicit["changes"][0]["after"]["rin_quantity"], "115329465")
        # History verifies the ignored backfill rather than silently accepting corrupt evidence.
        Path(self.store, older["blake3"][7:]).write_bytes(b"broken older payload")
        self.assert_refused(505, epa.history, self.ledger, self.store, ff.iso(T2), "2025-12")

    def test_newest_edition_wins_simultaneous_captures_and_ties_must_agree(self):
        self.capture(SEPTEMBER, at=T1, edition="2026-09")
        newer = self.capture(at=T1)
        self.assertEqual(self.read(T1)["archive"], newer)
        self.assertEqual(len(epa.select_capture(epa.visible_captures(self.ledger, ff.iso(T1)))), 1)
        self.capture(at=T1)
        self.assertEqual(self.read(T1)["archive"], newer)
        self.capture(payload([quote(RIN_QUANTITY="9")]), at=T1)
        self.assert_refused(505, self.read, T1)
        self.assert_refused(505, epa.history, self.ledger, self.store, ff.iso(T1), "2026-10")

    def test_same_edition_revisions_missingness_and_disappearance_are_immutable(self):
        first = self.capture(payload([quote(RIN_QUANTITY="0", BATCH_VOLUME="0")]), at=T1)
        self.capture(payload([quote(RIN_QUANTITY="00", BATCH_VOLUME="000")]), at=T1 + dt.timedelta(minutes=1))
        missing = self.capture(payload([quote(RIN_QUANTITY="", BATCH_VOLUME="8")]), at=T2)
        self.capture(payload([quote(d_code="5")]), at=T3)
        self.assertEqual(epa.archive.load_locator(first, self.store), payload([quote(RIN_QUANTITY="0", BATCH_VOLUME="0")]))
        result = epa.history(self.ledger, self.store, ff.iso(T3), "2026-10", d_code="4")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared", "Revised", "Disappeared"])
        self.assertEqual(result["captures_considered"], 4)
        self.assertIsNone(result["changes"][1]["after"]["rin_quantity"])
        self.assertEqual(result["changes"][1]["after"]["batch_volume"], "8")
        self.assertIsNone(result["changes"][2]["after"])
        self.assertEqual(result["changes"][2]["previous_capture"]["blake3"], missing["blake3"])
        self.assert_refused(506, self.read, T3, d_code="4")

    def test_selected_snapshot_is_rehashed_and_future_captures_are_isolated(self):
        first = self.capture(at=T1)
        later = self.capture(payload([quote(RIN_QUANTITY="9")]), at=T3)
        csv_path = Path(self.store, later["blake3"][7:])
        csv_path.write_bytes(b"future corruption")
        self.assertEqual(self.read(T2)["archive"], first)
        self.assert_refused(505, self.read, T3)
        self.rewrite(first)
        catalogue_path = Path(self.store, first["catalogue"]["blake3"][7:])
        catalogue_path.write_bytes(b"catalogue corruption")
        self.assert_refused(505, self.read)

    def test_reporting_month_must_be_complete_before_the_capture(self):
        receipt = self.capture()
        for completed in ("2026-09-30T23:59:59Z", "2026-10-31T23:59:59Z"):
            with self.subTest(completed=completed):
                self.assert_refused(510, epa.verified_capture, [dict(receipt, utc=completed)], self.store)
        self.assertEqual(epa.verified_capture([dict(receipt, utc="2026-11-01T00:00:00Z")], self.store)["edition"],
                         "2026-10")
        self.clock = dt.datetime(2026, 10, 31, 23, 59, tzinfo=dt.timezone.utc)
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=self.opener()):
            self.assert_refused(510, epa.fetch_input, self.ledger, self.store)
        self.assertEqual(len(epa.archive.read_receipts(str(Path(self.ledger, "inputs.jsonl")))), 1)

    def test_frozen_forecast_locator_verifies_descriptor_and_both_objects(self):
        receipt = self.capture()
        self.assertEqual(epa.verified_capture([dict(receipt, inputs_as_of=receipt["utc"])], self.store)["rows"],
                         self.read()["rows"])
        cases = (({"source_id": "SRC:EPA-22"}, 902), ({"format": "csv"}, 902),
                 ({"parser": "forl.epa-rins@99"}, 902), ({"url": epa.CATALOGUE_URL}, 902),
                 ({"edition": "2026-09"}, 902), ({"utc": "2026-10-01"}, 902),
                 ({"payload_kind": "ReconstructedLatest"}, 510), ({"availability_basis": "PublisherTimestamp"}, 510),
                 ({"catalogue": None}, 902), ({"source_policy": {}}, 505), ({"bytes": True}, 902),
                 ({"rows": 99}, 505), ({"blake3": "blake3:" + "0" * 64}, 506))
        for update, code in cases:
            with self.subTest(update=update):
                self.assert_refused(code, epa.verified_capture, [dict(receipt, **update)], self.store)
        self.assert_refused(902, epa.verified_capture, [], self.store)
        self.assert_refused(902, epa.verified_capture, [receipt, dict(receipt, utc=ff.iso(T2))], self.store)
        wrong_catalogue = dict(epa.storage.retain(catalogue(["2026-09"]), self.store),
                               url=epa.CATALOGUE_URL, http_status=200)
        self.assert_refused(505, epa.verified_capture, [dict(receipt, catalogue=wrong_catalogue)], self.store)

    def test_catalogue_binds_allowed_monthly_links_and_excludes_annual_breakouts(self):
        self.assertEqual(epa.parse_catalogue(CATALOGUE), {month: edition_url(month) for month in ("2026-09", "2026-10")})
        relative = CATALOGUE.replace(b"https://www.epa.gov", b"")
        self.assertEqual(epa.parse_catalogue(relative), epa.parse_catalogue(CATALOGUE))
        early = "https://www.epa.gov/sites/default/files/2017-10/rindata_jan2013.csv"
        self.assertEqual(epa.parse_catalogue(catalogue({"2013-01": early})), {"2013-01": early})
        revised = "https://www.epa.gov/system/files/other-files/2022-08/rindata_Jul2022_0.csv"
        self.assertEqual(epa.parse_catalogue(catalogue({"2022-07": revised})), {"2022-07": revised})
        for old, new in ((b"www.epa.gov", b"example.com"), (b"October 2026", b"September 2026"),
                         (b"rindata_oct2026.csv", b"rindata_oct2026.csv?download=1")):
            self.assert_refused(902, epa.parse_catalogue, CATALOGUE.replace(old, new))
        # EPA named November 2026 with a hyphen, and the reader once skipped it and called October the newest edition.
        hyphen = "https://www.epa.gov/system/files/other-files/2026-12/rindata-nov2026.csv"
        self.assertEqual(max(epa.parse_catalogue(CATALOGUE + catalogue({"2026-11": hyphen})).items()), ("2026-11", hyphen))
        wrong = CATALOGUE.replace(b"rindata_", b"generationbreakout_")
        self.assert_refused(902, epa.parse_catalogue, wrong)  # The label says that it is an edition.
        self.assert_refused(902, epa.parse_catalogue, CATALOGUE + catalogue({"2026-11": hyphen.replace("rindata-", "rins_")}))
        annual = wrong.replace(b"RIN generation and renewable fuel volume production by month from", b"Annual breakout of")
        self.assert_refused(506, epa.parse_catalogue, annual)
        alternate = edition_url("2026-10").replace("/2026-11/", "/2026-12/")
        self.assert_refused(902, epa.parse_catalogue, CATALOGUE + catalogue({"2026-10": alternate}))

    def test_schema_month_identity_and_integer_grammar_are_explicit(self):
        rows = [quote(d_code=code, RIN_QUANTITY=str(i)) for i, code in enumerate(epa.D_CODES)]
        self.assertEqual(epa.parse_payload(payload(rows), "2026-10"), epa.parse_payload(payload(rows[::-1]), "2026-10"))
        self.assert_refused(902, epa.parse_payload, payload(rows + [rows[0]]), "2026-10")
        updates = ({"FUEL_CODE": "D4"}, {"RIN_YEAR": "2027"}, {"Production Month": "0"},
                   {"Production Month": "13"}, {"Production Month": "01"}, {"RIN_YEAR": "2010", "Production Month": "6"},
                   {"RIN_QUANTITY": "-1"}, {"RIN_QUANTITY": "1.0"}, {"RIN_QUANTITY": "NaN"},
                   {"RIN_QUANTITY": "1e9"}, {"RIN_QUANTITY": "9" * 33}, {"BATCH_VOLUME": "1,000"})
        for update in updates:
            with self.subTest(update=update):
                self.assert_refused(902, epa.parse_payload, payload([quote(**update)]), "2026-10")
        self.assert_refused(902, epa.parse_payload, payload([quote("2026-09")]), "2026-10")
        self.assert_refused(902, epa.parse_payload, SAMPLE.replace(b"RIN_QUANTITY", b"Total RINs"), "2026-10")
        self.assert_refused(902, epa.parse_payload, b"\xff", "2026-10")
        self.assert_refused(506, epa.parse_payload, payload([]), "2026-10")
        self.assert_refused(902, epa.period_date, "2026-13")

    def test_fetch_selects_latest_or_explicit_edition_without_arbitrary_urls(self):
        bodies = {epa.CATALOGUE_URL: CATALOGUE, edition_url("2026-10"): SAMPLE,
                  edition_url("2026-09"): SEPTEMBER}
        opener = lambda request, **kwargs: Response(request.full_url, bodies[request.full_url])
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=opener):
            latest = epa.fetch_input(self.ledger, self.store)
            older = epa.fetch_input(self.ledger, self.store, "2026-09")
            self.assert_refused(506, epa.fetch_input, self.ledger, self.store, "2026-08")
        self.assertEqual((latest["edition"], older["edition"]), ("2026-10", "2026-09"))
        self.assertEqual(self.read()["archive"], latest)
        for bad in ("2026-1", "2026-13", "https://example.com/data.csv"):
            self.assert_refused(902, epa.fetch_input, self.ledger, self.store, bad)

    def test_incomplete_http_or_parse_failures_do_not_admit_receipts(self):
        failures = []
        bad_length = Response(epa.CATALOGUE_URL, CATALOGUE)
        bad_length.headers["Content-Length"] = str(len(CATALOGUE) + 1)
        failures.append(bad_length)
        redirected = Response("https://example.com/source", CATALOGUE)
        failures.append(redirected)
        rejected = Response(epa.CATALOGUE_URL, CATALOGUE)
        rejected.status = 403
        failures.append(rejected)
        for response in failures:
            with mock.patch.object(epa.urllib.request, "urlopen", return_value=response):
                self.assert_refused(506, epa.fetch_input, self.ledger, self.store)
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=urllib.error.URLError("offline")):
            self.assert_refused(506, epa.fetch_input, self.ledger, self.store)
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=self.opener(b"wrong schema")):
            self.assert_refused(902, epa.fetch_input, self.ledger, self.store)
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())

    def test_positive_cli_and_budget_refusals(self):
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=self.opener()):
            code, receipt = self.cli("fetch")
        self.assertEqual(code, 0)
        code, result = self.cli("as-of", "--as-of", receipt["utc"], "--d-code", "4", "--period", "2026-10")
        self.assertEqual(code, 0)
        self.assertEqual(result["rows"][0]["rin_quantity"], "757874955")
        command = [sys.executable, str(Path(epa.__file__)), "history", "--ledger", self.ledger, "--store", self.store,
                   "--as-of", receipt["utc"], "--period", "2026-10", "--d-code", "4",
                   "--cores", "1", "--mem-gb", "1", "--wall-min", "5"]
        process = subprocess.run(command, capture_output=True, text=True, check=False,
                                 env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
        self.assertEqual(process.returncode, 0, process.stderr + process.stdout)
        self.assertEqual(json.loads(process.stdout)["changes"][0]["after"]["rin_quantity"], "757874955")
        for command, args, budget, expected in (("fetch", [], False, 919),
                ("fetch", ["--cores", "nan", "--mem-gb", "1", "--wall-min", "1"], False, 919),
                ("fetch", ["--d-code", "4"], True, 902), ("as-of", [], True, 902),
                ("history", ["--as-of", receipt["utc"]], True, 902)):
            with self.subTest(command=command, args=args):
                code, refusal = self.cli(command, *args, budget=budget)
                self.assertNotEqual(code, 0)
                self.assertEqual(refusal["code"], expected)


if __name__ == "__main__":
    unittest.main()
