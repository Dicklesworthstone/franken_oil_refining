#!/usr/bin/env python3
"""CER regional run measures, dictionary evidence and historical archive reads."""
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

import cer_runs as cer
import forl_forecast as ff
from test_cer_apportionment import Response

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "cer_runs"
DICTIONARY = (FIXTURES / "dictionary.csv").read_bytes()
SAMPLE = (FIXTURES / "sample.csv").read_bytes()
T1 = dt.datetime(2026, 12, 5, 12, tzinfo=dt.timezone.utc)
T2, T3 = T1 + dt.timedelta(days=1), T1 + dt.timedelta(days=2)


def quote(period="2026-11-17", region="Ontario", **updates):
    date = dt.date.fromisoformat(period)
    row = {"Week End": date.strftime("%m/%d/%Y"),
           "Week End Last Year": (date - dt.timedelta(days=364)).strftime("%m/%d/%Y"), "Region": region,
           "Crude Volumes For The Week": "65.720", "Percent Of Capacity": "95.910",
           "4 Week Average": "64.990", "4 Week Average Last Year": "64.970", "YTD Average": "60.050",
           "YTD Average Last Year": "61.420", "Unit": "thousand cubic metres per day"}
    return dict(row, **updates)


def payload(rows):
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=cer.COLUMNS, quoting=csv.QUOTE_ALL)
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode()


class RunsFixture(unittest.TestCase):
    """Archive fixture shared with F3 integration; no inherited test methods."""
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-cer-runs-")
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
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener(data, **kwargs)) as fetch:
            receipt = cer.fetch_input(self.ledger, self.store)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list], [cer.DICTIONARY_URL, cer.DATA_URL])
        return receipt

    def read(self, cutoff=T3, **selection):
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


class CERCrudeRuns(RunsFixture):
    def test_real_source_retains_all_measures_units_regions_and_reference_dates(self):
        result = cer.parse_payload(SAMPLE, DICTIONARY)
        self.assertEqual(len(result["rows"]), 8)
        self.assertEqual({row["region"] for row in result["rows"]}, set(cer.REGIONS))
        latest = next(row for row in result["rows"] if row["period"] == "2026-11-17" and row["region"] == "Ontario")
        self.assertEqual({key: latest[key] for key in cer.MEASURES.values()},
                         {"crude_runs": "65.720", "percent_of_capacity": "95.910", "four_week_average": "64.990",
                          "four_week_average_last_year": "64.970", "ytd_average": "60.050", "ytd_average_last_year": "61.420"})
        self.assertEqual(latest["week_end_last_year"], "2025-11-18")
        early = next(row for row in result["rows"] if row["period"] == "1990-01-16")
        self.assertEqual(early["week_end_last_year"], "1990-01-02")
        self.assertEqual(early["percent_of_capacity"], "100.820")
        self.assertIn("105.760", [row["percent_of_capacity"] for row in result["rows"]])
        for row in result["rows"]:
            self.assertEqual(row["rate_unit"], "thousand cubic metres per day")
            self.assertEqual(row["capacity_unit"], "%")
            self.assertEqual(row["observation_kind"], "RegionalRefineryCrudeRuns")
            self.assertEqual(row["source_policy"]["obligations"], ["at:SRC:CA-13"])
        self.assertFalse(result["qualification_asserted"])

    def test_missing_cells_and_missing_weeks_remain_missing(self):
        one = quote(**{"Percent Of Capacity": "", "YTD Average": "", "Week End Last Year": ""})
        two = quote("2026-12-01", **{"Crude Volumes For The Week": "0.000", "Percent Of Capacity": "0.000"})
        self.capture(payload([one, two]))
        result = self.read(region="Ontario")
        self.assertEqual([row["period"] for row in result["rows"]], ["2026-11-17", "2026-12-01"])
        self.assertIsNone(result["rows"][0]["percent_of_capacity"])
        self.assertIsNone(result["rows"][0]["ytd_average"])
        self.assertIsNone(result["rows"][0]["week_end_last_year"])
        self.assertEqual(result["rows"][1]["crude_runs"], "0.000")
        self.assert_refused(506, self.read, period="2026-11-24")

    def test_identity_and_determinism_keep_regions_separate(self):
        rows = [quote(region=region, **{"Percent Of Capacity": str(90 + i)}) for i, region in enumerate(cer.REGIONS)]
        self.capture(payload(list(reversed(rows))))
        self.assertEqual(cer.parse_payload(payload(rows), DICTIONARY), cer.parse_payload(payload(rows[::-1]), DICTIONARY))
        for i, region in enumerate(cer.REGIONS):
            selected = self.read(period="2026-11-17", region=region)["rows"]
            self.assertEqual(len(selected), 1)
            self.assertEqual(selected[0]["percent_of_capacity"], str(90 + i))
        self.assert_refused(902, self.read, region="Canada")
        self.assert_refused(902, cer.parse_payload, payload(rows + [rows[0]]), DICTIONARY)

    def test_capture_waits_for_both_responses_and_retains_complete_evidence(self):
        def arrives(url):
            self.clock += dt.timedelta(seconds=11 if url == cer.DICTIONARY_URL else 19)
        receipt = self.capture(after_read=arrives)
        self.assertEqual(receipt["utc"], ff.iso(T1 + dt.timedelta(seconds=30)))
        self.assertEqual(receipt["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
        for locator, data in ((receipt, SAMPLE), (receipt["dictionary"], DICTIONARY)):
            self.assertEqual(cer.archive.load_locator(locator, self.store), data)
        self.assert_refused(510, self.read, T1 + dt.timedelta(seconds=29))
        result = self.read(T1 + dt.timedelta(seconds=30))
        self.assertEqual(result["archive"], receipt)
        self.assertEqual(result["availability_basis"], "FirstFetch")
        self.assertEqual(len(result["rows"]), 8)

    def test_old_observations_are_not_backdated_and_future_captures_are_isolated(self):
        first = self.capture(payload([quote("1990-01-09")]), at=T2)
        self.assert_refused(510, self.read, T1, period="1990-01-09")
        later = self.capture(payload([quote("1990-01-09", **{"Percent Of Capacity": "92"})]), at=T3)
        self.assertEqual(self.read(T2)["archive"], first)
        Path(self.store, later["blake3"][7:]).write_bytes(b"corrupt future object")
        self.assertEqual(self.read(T2)["rows"][0]["percent_of_capacity"], "95.910")
        self.assert_refused(505, self.read, T3)

    def test_history_tracks_each_native_measure_and_published_reference_date(self):
        raw = quote()
        first = self.capture(payload([raw]), at=T1)
        for i, column in enumerate(cer.MEASURES, 1):
            raw = dict(raw, **{column: str(50 + i)})
            self.capture(payload([raw]), at=T1 + dt.timedelta(minutes=i))
        raw = dict(raw, **{"Week End Last Year": "11/19/2025"})
        self.capture(payload([raw]), at=T1 + dt.timedelta(minutes=7))
        result = cer.history(self.ledger, self.store, ff.iso(T2), "2026-11-17", region="Ontario")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared"] + ["Revised"] * 7)
        self.assertEqual(result["changes"][0]["capture"]["blake3"], first["blake3"])
        for i, field in enumerate(cer.MEASURES.values(), 1):
            change = result["changes"][i]
            self.assertEqual(change["after"][field], str(50 + i))
            self.assertNotEqual(change["before"][field], change["after"][field])
            self.assertEqual(change["capture"]["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
            self.assertEqual(change["source_policy"], cer.source_policy())
        self.assertEqual(result["changes"][-1]["after"]["week_end_last_year"], "2025-11-19")

    def test_history_preserves_missingness_disappearance_and_decimal_equivalence(self):
        self.capture(payload([quote()]), at=T1)
        self.capture(payload([quote(**{"Percent Of Capacity": "95.9100"})]), at=T1 + dt.timedelta(minutes=1))
        missing = self.capture(payload([quote(**{"Percent Of Capacity": ""})]), at=T2)
        self.capture(payload([quote("2026-11-24")]), at=T3)
        result = cer.history(self.ledger, self.store, ff.iso(T3), "2026-11-17")
        self.assertEqual(result["captures_considered"], 4)
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared", "Revised", "Disappeared"])
        self.assertIsNone(result["changes"][1]["after"]["percent_of_capacity"])
        self.assertEqual(result["changes"][2]["previous_capture"]["blake3"], missing["blake3"])
        self.assertIsNone(result["changes"][2]["after"])
        self.assert_refused(506, self.read, T3, period="2026-11-17")

    def test_direct_forecast_locator_verification_requires_source_and_descriptor(self):
        receipt = self.capture()
        self.assertEqual(cer.verified_capture([dict(receipt, inputs_as_of=receipt["utc"])], self.store)["rows"],
                         self.read()["rows"])
        for change, code in (({"source_id": "SRC:CA-12"}, 902), ({"url": cer.DICTIONARY_URL}, 902),
                             ({"format": "legacy"}, 902), ({"parser": "forl.cer-runs@99"}, 902),
                             ({"utc": "1990-01-01"}, 902), ({"dictionary": None}, 902),
                             ({"payload_kind": "ReconstructedLatest"}, 510), ({"availability_basis": "PublisherTimestamp"}, 510),
                             ({"source_policy": {}}, 505), ({"rows": 999}, 505), ({"bytes": True}, 902)):
            with self.subTest(change=change):
                self.assert_refused(code, cer.verified_capture, [dict(receipt, **change)], self.store)
        self.assert_refused(902, cer.verified_capture, [], self.store)
        self.assert_refused(902, cer.verified_capture, [receipt, dict(receipt, utc=ff.iso(T2))], self.store)

    def test_descriptor_and_csv_reverification_no_fallback_and_legacy_coexistence(self):
        first = self.capture(at=T1)
        native = self.capture(at=T2)
        legacy = dict(native, format="legacy", utc=ff.iso(T3), dictionary=None)
        self.rewrite(first, native, legacy)
        self.assertEqual(self.read(T3)["archive"], native)
        for locator in (native, native["dictionary"]):
            path = Path(self.store, locator["blake3"][7:])
            data = path.read_bytes()
            path.write_bytes(data + b"changed")
            self.assert_refused(505, self.read)
            self.assert_refused(505, cer.verified_capture, [native], self.store)
            path.write_bytes(data)
        self.rewrite(first, dict(native, parser="wrong"))
        self.assert_refused(902, self.read, T2)
        self.assertEqual(self.read(T1)["archive"], first)
        self.rewrite(dict(native, blake3="blake3:" + "0" * 64))
        self.assert_refused(506, self.read)

    def test_dictionary_changes_units_dates_and_nonfinite_values_refuse(self):
        for update in ({"Unit": "barrels per day"}, {"Region": "Ontario "}, {"Week End": "2026-11-17"},
                       {"Week End Last Year": "02/30/2025"}, {"Percent Of Capacity": "nan"},
                       {"Percent Of Capacity": "-1"}, {"Crude Volumes For The Week": "-1"},
                       {"YTD Average": "Infinity"}, {"4 Week Average": "1e99999999999999999999999"}):
            with self.subTest(update=update):
                self.assert_refused(902, cer.parse_payload, payload([quote(**update)]), DICTIONARY)
        self.assert_refused(902, cer.parse_payload, SAMPLE, DICTIONARY + b"\n")
        self.assert_refused(902, cer.parse_payload, SAMPLE.replace(b"YTD Average", b"Annual Average"), DICTIONARY)
        self.assert_refused(902, cer.parse_payload, SAMPLE + b"bad,row\n", DICTIONARY)
        self.assert_refused(506, cer.parse_payload, payload([]), DICTIONARY)
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener(dictionary=DICTIONARY + b"\n")):
            self.assert_refused(902, cer.fetch_input, self.ledger, self.store)
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())

    def test_retries_conflicting_ties_and_read_only_determinism(self):
        first = self.capture()
        self.capture(at=T2)
        self.assertEqual(len(list(Path(self.store).iterdir())), 2)
        before = {p: p.read_bytes() for p in self.root.rglob("*") if p.is_file()}
        self.assertEqual(ff.canonical(self.read()), ff.canonical(self.read()))
        self.assertEqual(before, {p: p.read_bytes() for p in self.root.rglob("*") if p.is_file()})
        self.capture(payload([quote()]), at=T2)
        self.assert_refused(505, self.read)
        self.assertEqual(self.read(T1)["archive"], first)

    def test_positive_cli_fetch_reads_history_and_budget_validation(self):
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener()):
            code, receipt = self.cli("fetch")
        self.assertEqual(code, 0)
        self.assertEqual(receipt["rows"], 8)
        for command in ("as-of", "history"):
            run = subprocess.run([sys.executable, str(Path(cer.__file__)), command, "--ledger", self.ledger,
                                  "--store", self.store, "--as-of", ff.iso(T1), "--period", "2026-11-17",
                                  "--region", "Ontario", "--cores", "1", "--mem-gb", "1", "--wall-min", "5"],
                                 capture_output=True, text=True, env=dict(os.environ))
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            result = json.loads(run.stdout)
            row = result["rows"][0] if command == "as-of" else result["changes"][0]["after"]
            self.assertEqual(row["percent_of_capacity"], "95.910")
            self.assertEqual(row["crude_runs"], "65.720")
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen") as fetch:
            for flags in ([], ["--cores", "0", "--mem-gb", "1", "--wall-min", "1"],
                          ["--cores", "1", "--mem-gb", "nan", "--wall-min", "1"],
                          ["--cores", "1", "--mem-gb", "1", "--wall-min", "inf"]):
                code, result = self.cli("fetch", *flags, budget=False)
                self.assertEqual((code, result["code"]), (2, 919))
            fetch.assert_not_called()
        for command, args in (("as-of", []), ("history", ["--as-of", ff.iso(T1)]),
                              ("as-of", ["--as-of", ff.iso(T1), "--period", "2026-11"]),
                              ("fetch", ["--as-of", ff.iso(T1)])):
            code, result = self.cli(command, *args)
            self.assertEqual((code, result["code"]), (5, 902))


if __name__ == "__main__":
    unittest.main()
