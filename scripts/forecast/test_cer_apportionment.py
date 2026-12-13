#!/usr/bin/env python3
"""CER constraints: real publisher records, retained evidence and historical reads."""
import contextlib
import csv
import datetime as dt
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

import cer_apportionment as cer
import forl_forecast as ff

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "cer_apportionment"
DICTIONARY = (FIXTURES / "dictionary.csv").read_bytes()
SAMPLE = (FIXTURES / "sample.csv").read_bytes()
T1 = dt.datetime(2026, 12, 5, 12, tzinfo=dt.timezone.utc)
T2, T3, T4 = (T1 + dt.timedelta(days=i) for i in (1, 2, 3))


def quote(period="2026-09", **updates):
    year, month = period.split("-")
    row = {"Date": period + "-01", "Month": str(int(month)), "Year": year,
           "Company": "Trans Mountain Pipeline ULC", "Pipeline": "Trans Mountain pipeline", "Key Point": "system",
           "Latitude": "", "Longitude": "", "Original Nominations (1000 m3/d)": "43.0",
           "Accepted Nominations (1000 m3/d)": "", "Apportionment Percentage": "0.19"}
    return dict(row, **updates)


def payload(rows, columns=cer.COLUMNS):
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=columns)
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode()


class Response:
    status = 200

    def __init__(self, url, data, after_read=None):
        self.url, self.data, self.after_read = url, data, after_read
        self.headers = {"Content-Length": str(len(data)), "Last-Modified": "Mon, 02 Jan 2006 00:00:00 GMT"}

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False

    def read(self, size):
        if self.after_read:
            self.after_read(self.url)
        return self.data[:size]

    def geturl(self):
        return self.url


class CERApportionment(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-cer-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.clock = T1
        clock = mock.patch.object(ff, "now", side_effect=lambda: self.clock)
        clock.start()
        self.addCleanup(clock.stop)

    def opener(self, data=SAMPLE, dictionary=DICTIONARY, after_read=None):
        bodies = {cer.DATA_URL: data, cer.DICTIONARY_URL: dictionary}
        return lambda request, **kwargs: Response(request.full_url, bodies[request.full_url], after_read)

    def capture(self, data=SAMPLE, at=T1, **kwargs):
        self.clock = at
        with mock.patch.object(cer.urllib.request, "urlopen", side_effect=self.opener(data, **kwargs)) as fetch:
            receipt = cer.fetch_input(self.ledger, self.store)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list], [cer.DICTIONARY_URL, cer.DATA_URL])
        return receipt

    def read(self, cutoff=T4, **selection):
        return cer.as_of(self.ledger, self.store, ff.iso(cutoff), **selection)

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
            code = cer.main(argv)
        return code, json.loads(stream.getvalue())

    def test_real_records_keep_fractional_encoding_units_and_missing_nominations(self):
        result = cer.parse_payload(SAMPLE, DICTIONARY)
        self.assertEqual(len(result["rows"]), 8)
        early = next(row for row in result["rows"] if row["period"] == "2006-01")
        self.assertEqual(early["apportionment_fraction"], "0.19")
        self.assertEqual(early["original_nominations"], "43.0")
        self.assertIsNone(early["accepted_nominations"])
        self.assertEqual(early["nominations_unit"], "1000 m3/d")
        self.assertEqual(early["apportionment_unit"], "fraction of nominated volume")
        unknown = next(row for row in result["rows"] if row["period"] == "2011-07")
        self.assertIsNone(unknown["original_nominations"])
        self.assertIsNone(unknown["accepted_nominations"])
        self.assertEqual(unknown["apportionment_fraction"], "0.25")
        mainline = next(row for row in result["rows"] if row["period"] == "2026-09" and row["company"] == "Enbridge Pipelines Inc.")
        self.assertEqual(mainline["original_nominations"], mainline["accepted_nominations"])
        self.assertIsNone(mainline["apportionment_fraction"])
        self.assertIsNone(mainline["latitude"])
        self.assertTrue(mainline["pipeline"].endswith("\r\n"))
        zero = next(row for row in result["rows"] if row["key_point"] == "Zama")
        self.assertEqual((zero["apportionment_fraction"], zero["original_nominations"]), ("0.0", "0.0"))
        self.assertEqual(zero["longitude"], "-118.852")
        for row in result["rows"]:
            self.assertEqual(row["observation_kind"], "PipelineNominationConstraint")
            self.assertEqual(row["source_policy"]["obligations"], ["at:SRC:CA-12"])
            self.assertIn("Open Government Licence", row["source_policy"]["attribution"])
        self.assertFalse(result["qualification_asserted"])

    def test_exact_identity_does_not_merge_lines_or_trim_publisher_names(self):
        one = quote(**{"Pipeline": "Mainline\r\n", "Key Point": "Kerrobert - Line 1"})
        two = quote(**{"Pipeline": "Mainline\r\n", "Key Point": "Kerrobert - Line 2/3"})
        self.capture(payload([two, one]))
        result = self.read(period="2026-09", pipeline="Mainline\r\n", key_point="Kerrobert - Line 1")
        self.assertEqual(len(result["rows"]), 1)
        self.assertEqual(result["rows"][0]["pipeline"], "Mainline\r\n")
        self.assert_refused(506, self.read, pipeline="Mainline")
        self.assertEqual(cer.parse_payload(payload([one, two]), DICTIONARY),
                         cer.parse_payload(payload([two, one]), DICTIONARY))

    def test_fetch_retains_both_bodies_and_records_completion_after_final_byte(self):
        def arrives(url):
            self.clock += dt.timedelta(seconds=17 if url == cer.DICTIONARY_URL else 29)
        receipt = self.capture(after_read=arrives)
        self.assertEqual(receipt["utc"], ff.iso(T1 + dt.timedelta(seconds=46)))
        self.assertEqual(receipt["availability_basis"], "FirstFetch")
        self.assertEqual(receipt["payload_kind"], "ObservedPayload")
        self.assertEqual(receipt["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
        for loc, expected in ((receipt, SAMPLE), (receipt["dictionary"], DICTIONARY)):
            self.assertEqual(cer.archive.load_locator(loc, self.store), expected)
        self.assertEqual(len(list(Path(self.store).iterdir())), 2)
        self.assert_refused(510, self.read, T1 + dt.timedelta(seconds=45))
        self.assertEqual(len(self.read(T1 + dt.timedelta(seconds=46))["rows"]), 8)
        self.assertEqual(cer.archive.read_receipts(str(Path(self.ledger, "inputs.jsonl"))), [receipt])

    def test_retries_verify_existing_objects_and_reads_leave_archive_unchanged(self):
        first = self.capture()
        second = self.capture(at=T2)
        self.assertEqual(first["blake3"], second["blake3"])
        self.assertEqual(len(list(Path(self.store).iterdir())), 2)
        before = {p: p.read_bytes() for p in self.root.rglob("*") if p.is_file()}
        one, two = self.read(T2), self.read(T2)
        self.assertEqual(ff.canonical(one), ff.canonical(two))
        self.assertEqual(before, {p: p.read_bytes() for p in self.root.rglob("*") if p.is_file()})
        path = Path(self.store, first["blake3"][7:])
        path.write_bytes(b"corrupt retained object")
        self.assert_refused(505, self.capture, at=T3)
        self.assertEqual(path.read_bytes(), b"corrupt retained object")
        self.assertEqual(len(cer.archive.read_receipts(str(Path(self.ledger, "inputs.jsonl")))), 2)

    def test_old_dates_do_not_backdate_capture_and_future_corruption_is_isolated(self):
        self.capture(payload([quote("2006-01")]), at=T2)
        self.assert_refused(510, self.read, T1, period="2006-01")
        later = self.capture(payload([quote("2006-01", **{"Apportionment Percentage": "0.25"})]), at=T3)
        self.assertEqual(self.read(T2, period="2006-01")["rows"][0]["apportionment_fraction"], "0.19")
        Path(self.store, later["blake3"][7:]).write_bytes(b"corrupt future object")
        self.assertEqual(self.read(T2, period="2006-01")["rows"][0]["apportionment_fraction"], "0.19")
        self.assert_refused(505, self.read, T3, period="2006-01")

    def test_history_tracks_missingness_revisions_disappearance_and_both_evidence_locators(self):
        first = self.capture(payload([quote()]), at=T1)
        equivalent = self.capture(payload([quote(**{"Apportionment Percentage": "0.1900"})]), at=T2)
        revised = self.capture(payload([quote(**{"Apportionment Percentage": "", "Accepted Nominations (1000 m3/d)": "34.83"})]), at=T3)
        gone = self.capture(payload([quote("2026-10")]), at=T4)
        history = cer.history(self.ledger, self.store, ff.iso(T4), "2026-09")
        self.assertEqual(history["captures_considered"], 4)
        self.assertEqual([row["change"] for row in history["changes"]], ["Appeared", "Revised", "Disappeared"])
        appearance, revision, disappearance = history["changes"]
        self.assertEqual(appearance["capture"]["blake3"], first["blake3"])
        self.assertIsNone(appearance["previous_capture"])
        self.assertIsNone(revision["before"]["accepted_nominations"])
        self.assertEqual(revision["after"]["accepted_nominations"], "34.83")
        self.assertIsNone(revision["after"]["apportionment_fraction"])
        self.assertEqual(revision["previous_capture"]["blake3"], equivalent["blake3"])
        self.assertEqual(disappearance["previous_capture"]["blake3"], revised["blake3"])
        self.assertEqual(disappearance["capture"]["blake3"], gone["blake3"])
        self.assertIsNone(disappearance["after"])
        for change in history["changes"]:
            self.assertEqual(change["capture"]["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
            self.assertEqual(change["source_policy"], cer.source_policy())
        early = cer.history(self.ledger, self.store, ff.iso(T2), "2026-09")
        self.assertEqual(len(early["changes"]), 1)
        self.assert_refused(506, self.read, T4, period="2026-09")

    def test_schema_changes_duplicate_identity_nonfinite_and_percent_rescaling_refuse(self):
        for update in ({"Date": "2026-09-02"}, {"Month": "10"}, {"Year": "2025"},
                       {"Company": ""}, {"Apportionment Percentage": "19"},
                       {"Apportionment Percentage": "-0.1"}, {"Latitude": "91"},
                       {"Original Nominations (1000 m3/d)": "nan"}, {"Longitude": "Infinity"},
                       {"Original Nominations (1000 m3/d)": "-1"},
                       {"Accepted Nominations (1000 m3/d)": "-1"},
                       {"Original Nominations (1000 m3/d)": "1e999999999999999999999999"}):
            with self.subTest(update=update):
                self.assert_refused(902, cer.parse_payload, payload([quote(**update)]), DICTIONARY)
        for data in (payload([quote(), quote()]), payload([quote()]).replace(b"1000 m3/d", b"barrels"),
                     payload([quote()]) + b"bad,row\n", b"\xff", b""):
            self.assert_refused(902, cer.parse_payload, data, DICTIONARY)
        self.assert_refused(506, cer.parse_payload, payload([]), DICTIONARY)
        self.assert_refused(902, cer.parse_payload, SAMPLE, DICTIONARY.replace(b"Percent", b"Percentage"))

    def test_dictionary_and_payload_corruption_are_both_reverified(self):
        receipt = self.capture()
        for locator in (receipt, receipt["dictionary"]):
            path = Path(self.store, locator["blake3"][7:])
            original = path.read_bytes()
            path.write_bytes(original + b" ")
            self.assert_refused(505, self.read)
            self.assert_refused(505, cer.history, self.ledger, self.store, ff.iso(T4), "2006-01")
            path.write_bytes(original)
        missing = dict(receipt, blake3="blake3:" + "0" * 64)
        self.rewrite(missing)
        self.assert_refused(506, self.read)

    def test_missing_observed_evidence_wrong_parser_and_attribution_cannot_fall_back(self):
        first = self.capture(at=T1)
        current = self.capture(at=T2)
        for change, code in (({"payload_kind": "ReconstructedLatest"}, 510), ({"availability_basis": "PublisherTimestamp"}, 510),
                             ({"parser": "forl.cer-apportionment@99"}, 902), ({"dictionary": None}, 902),
                             ({"source_policy": {}}, 505), ({"rows": 999}, 505), ({"bytes": True}, 902)):
            with self.subTest(change=change):
                self.rewrite(first, dict(current, **change))
                self.assert_refused(code, self.read, T2)
                self.assertEqual(len(self.read(T1)["rows"]), 8)

    def test_conflicting_simultaneous_captures_refuse(self):
        self.capture(payload([quote()]), at=T1)
        self.capture(payload([quote(**{"Apportionment Percentage": "0.25"})]), at=T1)
        self.assert_refused(505, self.read)
        self.assert_refused(505, cer.history, self.ledger, self.store, ff.iso(T4), "2026-09")

    def test_http_failures_and_changed_dictionary_never_publish_receipts(self):
        with mock.patch.object(cer.urllib.request, "urlopen", side_effect=urllib.error.URLError("unavailable")):
            self.assert_refused(506, cer.fetch_input, self.ledger, self.store)
        for failure in ("length", "redirect", "status"):
            def respond(request, **kwargs):
                response = Response(request.full_url, DICTIONARY)
                if failure == "length":
                    response.headers["Content-Length"] = str(len(DICTIONARY) + 1)
                elif failure == "redirect":
                    response.url = "https://example.invalid/file.csv"
                else:
                    response.status = 404
                return response
            with self.subTest(failure=failure), mock.patch.object(cer.urllib.request, "urlopen", side_effect=respond):
                self.assert_refused(506, cer.fetch_input, self.ledger, self.store)
        with mock.patch.object(cer.urllib.request, "urlopen", side_effect=self.opener(dictionary=DICTIONARY + b"\n")):
            self.assert_refused(902, cer.fetch_input, self.ledger, self.store)
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())

    def test_positive_cli_fetch_as_of_history_and_budget_refusals(self):
        with mock.patch.object(cer.urllib.request, "urlopen", side_effect=self.opener()):
            code, capture = self.cli("fetch")
        self.assertEqual(code, 0)
        self.assertEqual(capture["rows"], 8)
        for command in ("as-of", "history"):
            result = subprocess.run([sys.executable, str(Path(cer.__file__)), command, "--ledger", self.ledger,
                                     "--store", self.store, "--as-of", ff.iso(T1), "--period", "2006-01",
                                     "--company", "Trans Mountain Pipeline ULC", "--cores", "1", "--mem-gb", "1",
                                     "--wall-min", "5"], capture_output=True, text=True, env=dict(os.environ))
            self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
            output = json.loads(result.stdout)
            value = output["rows"][0] if command == "as-of" else output["changes"][0]["after"]
            self.assertEqual(value["apportionment_fraction"], "0.19")
        with mock.patch.object(cer.urllib.request, "urlopen") as fetch:
            for flags in ([], ["--cores", "0", "--mem-gb", "1", "--wall-min", "1"],
                          ["--cores", "1", "--mem-gb", "nan", "--wall-min", "1"],
                          ["--cores", "1", "--mem-gb", "1", "--wall-min", "inf"]):
                code, result = self.cli("fetch", *flags, budget=False)
                self.assertEqual((code, result["code"]), (2, 919))
            fetch.assert_not_called()
        for command, args in (("as-of", []), ("history", ["--as-of", ff.iso(T1)]),
                              ("as-of", ["--as-of", ff.iso(T1), "--period", "2026-13"]),
                              ("fetch", ["--as-of", ff.iso(T1)])):
            code, result = self.cli(command, *args)
            self.assertEqual((code, result["code"]), (5, 902))


if __name__ == "__main__":
    unittest.main()
