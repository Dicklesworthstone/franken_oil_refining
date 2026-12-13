#!/usr/bin/env python3
"""CER source-native monthly flows, replay and matching capacity partitions."""
import contextlib
import csv
import datetime as dt
from fractions import Fraction
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import cer_throughput as cer
import forl_forecast as ff
from test_cer_apportionment import Response

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "cer_throughput"
DICTIONARY = (FIXTURES / "dictionary.csv").read_bytes()
SAMPLES = {key: (FIXTURES / (key + ".csv")).read_bytes() for key in cer.DATASETS}
T1 = dt.datetime(2026, 12, 5, 12, tzinfo=dt.timezone.utc)
T2, T3 = T1 + dt.timedelta(days=1), T1 + dt.timedelta(days=2)


def records(dataset):
    return list(csv.DictReader(io.StringIO(SAMPLES[dataset].decode("utf-8-sig"), newline="")))


def payload(dataset, rows):
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=cer.DATASETS[dataset]["columns"])
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode("utf-8-sig")


def date_row(row, period):
    year, month = period.split("-")
    return dict(row, Date=period + "-01", Year=year, Month=str(int(month)))


class ThroughputFixture(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="forl-cer-throughput-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.clock = T1
        patch = mock.patch.object(ff, "now", side_effect=lambda: self.clock)
        patch.start()
        self.addCleanup(patch.stop)

    def opener(self, dataset, data=None, dictionary=DICTIONARY, after_read=None):
        bodies = {cer.DICTIONARY_URL: dictionary, cer.source_url(dataset): SAMPLES[dataset] if data is None else data}
        return lambda request, **kwargs: Response(request.full_url, bodies[request.full_url], after_read)

    def capture(self, dataset="line9", data=None, at=T1, **kwargs):
        self.clock = at
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen",
                               side_effect=self.opener(dataset, data, **kwargs)) as fetch:
            receipt = cer.fetch_input(self.ledger, self.store, dataset)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list],
                         [cer.DICTIONARY_URL, cer.source_url(dataset)])
        return receipt

    def read(self, dataset="line9", cutoff=T3, **filters):
        return cer.as_of(self.ledger, self.store, ff.iso(cutoff), dataset, **filters)

    def use(self, dataset="line9", cutoff=T3, **filters):
        return cer.utilization(self.ledger, self.store, ff.iso(cutoff), dataset, **filters)

    def refuse(self, code, fn, *args, **kwargs):
        with self.assertRaises(ff.Refused) as failure:
            fn(*args, **kwargs)
        self.assertEqual(failure.exception.code, code, failure.exception.record())

    def rewrite(self, *receipts):
        Path(self.ledger, "inputs.jsonl").write_text("".join(json.dumps(row) + "\n" for row in receipts))

    def cli(self, command, dataset="line9", *args, budget=True):
        argv = [command, "--pipeline", dataset, "--ledger", self.ledger, "--store", self.store, *args]
        if budget:
            argv += ["--cores", "1", "--mem-gb", "1", "--wall-min", "5"]
        stream = io.StringIO()
        with contextlib.redirect_stdout(stream):
            code = cer.main(argv)
        return code, json.loads(stream.getvalue())


class CERPipelineThroughput(ThroughputFixture):
    def test_actual_four_sources_preserve_native_measures_and_full_identity(self):
        for dataset, data in SAMPLES.items():
            with self.subTest(dataset=dataset):
                self.assertTrue(data.startswith(b"\xef\xbb\xbf"))
                parsed = cer.parse_payload(data, DICTIONARY, dataset)
                self.assertGreater(len(parsed["rows"]), 0)
                for row in parsed["rows"]:
                    self.assertEqual(row["unit"], "1000 m3/d")
                    self.assertEqual(row["pipeline"], row["pipeline_raw"].strip())
                    self.assertEqual(row["source_policy"]["obligations"], ["at:SRC:CA-11"])
                self.assertFalse(parsed["qualification_asserted"])
        mainline = cer.parse_payload(SAMPLES["mainline"], DICTIONARY, "mainline")["rows"]
        light = [row for row in mainline if row["key_point"] == "ex-Gretna" and row["product"] == "domestic light / ngl"]
        self.assertEqual({row["trade_type"] for row in light}, {"export", "intracanada"})
        self.assertTrue(all(row["pipeline_raw"].endswith("\r\n") for row in mainline))
        self.assertTrue(all("committed_volume" not in row["published_measures"] for row in mainline))
        self.capture("keystone")
        total, = self.read("keystone", product="total")["rows"]
        self.assertEqual((total["throughput"], total["committed_volume"], total["uncommitted_volume"]),
                         (None, "91.59", "4.98"))
        self.assertEqual(total["available_capacity"], "97.62")

    def test_missing_cells_zero_and_omitted_months_are_not_interchangeable(self):
        base = records("line9")[0]
        first = dict(date_row(base, "2026-07"), **{"Throughput (1000 m3/d)": "", "Available Capacity (1000 m3/d)": "0"})
        last = dict(date_row(base, "2026-09"), **{"Throughput (1000 m3/d)": "0", "Available Capacity (1000 m3/d)": ""})
        self.capture(data=payload("line9", [first, last]))
        rows = self.read()["rows"]
        self.assertEqual([row["period"] for row in rows], ["2026-07", "2026-09"])
        self.assertEqual((rows[0]["throughput"], rows[0]["available_capacity"]), (None, "0"))
        self.assertEqual((rows[1]["throughput"], rows[1]["available_capacity"]), ("0", None))
        self.refuse(506, self.read, period="2026-08")

    def test_completion_time_and_both_retained_objects_define_availability(self):
        def arrives(url):
            self.clock += dt.timedelta(seconds=11 if url == cer.DICTIONARY_URL else 19)
        receipt = self.capture(after_read=arrives)
        self.assertEqual(receipt["utc"], ff.iso(T1 + dt.timedelta(seconds=30)))
        self.assertEqual(cer.archive.load_locator(receipt, self.store), SAMPLES["line9"])
        self.assertEqual(cer.archive.load_locator(receipt["dictionary"], self.store), DICTIONARY)
        self.refuse(510, self.read, cutoff=T1 + dt.timedelta(seconds=29))
        self.assertEqual(self.read(cutoff=T1 + dt.timedelta(seconds=30))["archive"], receipt)
        self.refuse(510, self.read, cutoff=dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc))

    def test_history_tracks_each_rate_and_metadata_with_immutable_evidence(self):
        raw = next(row for row in records("keystone") if row["Product"] == "domestic heavy")
        first = self.capture("keystone", payload("keystone", [raw]))
        for i, column in enumerate(cer.MEASURES, 1):
            raw = dict(raw, **{column: str(50 + i)})
            self.capture("keystone", payload("keystone", [raw]), T1 + dt.timedelta(minutes=i))
        raw = dict(raw, **{"Reason For Variance": "Publisher revision"})
        latest = self.capture("keystone", payload("keystone", [raw]), T2)
        result = cer.history(self.ledger, self.store, ff.iso(T2), "keystone", "2026-09")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared"] + ["Revised"] * 6)
        self.assertEqual(result["changes"][0]["capture"]["blake3"], first["blake3"])
        self.assertEqual(result["changes"][-1]["capture"]["blake3"], latest["blake3"])
        self.assertEqual(result["changes"][-1]["capture"]["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
        self.assertEqual(result["changes"][-1]["after"]["reason_for_variance"], "Publisher revision")
        self.assertNotEqual(cer.archive.load_locator(first, self.store), cer.archive.load_locator(latest, self.store))

    def test_history_keeps_disappearance_missingness_and_numerical_equivalence(self):
        raw = dict(records("line9")[0], **{"Throughput (1000 m3/d)": "45.0"})
        self.capture(data=payload("line9", [raw]))
        self.capture(data=payload("line9", [dict(raw, **{"Throughput (1000 m3/d)": "45.00"})]), at=T1 + dt.timedelta(minutes=1))
        missing = self.capture(data=payload("line9", [dict(raw, **{"Throughput (1000 m3/d)": ""})]), at=T2)
        self.capture(data=payload("line9", [date_row(raw, "2026-01")]), at=T3)
        result = cer.history(self.ledger, self.store, ff.iso(T3), "line9", "2025-12")
        self.assertEqual([row["change"] for row in result["changes"]], ["Appeared", "Revised", "Disappeared"])
        self.assertIsNone(result["changes"][1]["after"]["throughput"])
        self.assertEqual(result["changes"][2]["previous_capture"]["blake3"], missing["blake3"])
        self.refuse(506, self.read, period="2025-12")

    def test_as_of_reverifies_selected_snapshot_and_isolates_other_datasets_and_future(self):
        first = self.capture()
        later = self.capture(data=payload("line9", [dict(records("line9")[0], **{"Throughput (1000 m3/d)": "9"})]), at=T3)
        self.capture("keystone", at=T2)
        Path(self.store, later["blake3"][7:]).write_bytes(b"corrupt future")
        self.assertEqual(self.read(cutoff=T2)["archive"], first)
        self.assertEqual(self.read("keystone", cutoff=T2)["rows"][0]["dataset"], "keystone")
        self.refuse(505, self.read, cutoff=T3)
        self.rewrite(first)
        Path(self.store, first["dictionary"]["blake3"][7:]).write_bytes(b"corrupt dictionary")
        self.refuse(505, self.read)

    def test_receipt_identity_counts_dictionary_and_ties_are_verified(self):
        receipt = self.capture()
        self.assertEqual(cer.verified_capture([dict(receipt, inputs_as_of=receipt["utc"])], self.store)["archive"]["blake3"],
                         receipt["blake3"])
        for update, code in (({"source_id": "SRC:CA-12"}, 902), ({"dataset": "keystone"}, 902),
                ({"parser": "unknown"}, 902), ({"format": "csv"}, 902), ({"dictionary": None}, 902),
                ({"source_policy": {}}, 505), ({"bytes": True}, 902), ({"rows": 2}, 505),
                ({"time_basis": "request_start"}, 510), ({"availability_basis": "PublisherTimestamp"}, 510),
                ({"utc": "2025-12-31T23:59:59Z"}, 510), ({"utc": "2026-01-01"}, 902)):
            with self.subTest(update=update):
                self.refuse(code, cer.verified_capture, [dict(receipt, **update)], self.store)
        self.refuse(902, cer.verified_capture, [], self.store)
        self.refuse(902, cer.verified_capture, [receipt, dict(receipt, utc=ff.iso(T2))], self.store)
        self.capture(data=payload("line9", [dict(records("line9")[0], **{"Throughput (1000 m3/d)": "9"})]))
        self.refuse(505, self.read)

    def test_schema_dictionary_dates_coordinates_and_numeric_grammar_refuse_drift(self):
        raw = records("line9")[0]
        for update in ({"Pipeline": "Other pipeline"}, {"Date": "2025-12-31"}, {"Month": "11"},
                {"Year": "2024"}, {"Company": ""}, {"Latitude": "91"}, {"Longitude": "-181"},
                {"Latitude": "90.000000000000000000000000000000000001"},
                {"Throughput (1000 m3/d)": "-1"}, {"Available Capacity (1000 m3/d)": "NaN"},
                {"Throughput (1000 m3/d)": "1e99999999999999999999999"},
                {"Throughput (1000 m3/d)": "1e1001"}):
            with self.subTest(update=update):
                self.refuse(902, cer.parse_payload, payload("line9", [dict(raw, **update)]), DICTIONARY, "line9")
        self.refuse(902, cer.parse_payload, SAMPLES["line9"], DICTIONARY + b"\n", "line9")
        self.refuse(902, cer.parse_payload, SAMPLES["line9"].replace(b"1000 m3/d", b"barrels/day"), DICTIONARY, "line9")
        self.refuse(902, cer.parse_payload, payload("line9", [raw, dict(raw, Pipeline=raw["Pipeline"].strip())]), DICTIONARY, "line9")
        self.refuse(506, cer.parse_payload, payload("line9", []), DICTIONARY, "line9")
        self.refuse(902, cer.source_url, "https://example.invalid/data.csv")
        self.refuse(902, self.read, period="2026-13")
        exact = dict(raw, **{"Throughput (1000 m3/d)": "1e-1000"})
        self.assertEqual(cer.parse_payload(payload("line9", [exact]), DICTIONARY, "line9")["rows"][0]["throughput"], "1e-1000")

    def test_mainline_complete_products_share_exactly_one_capacity(self):
        self.capture("mainline")
        result = self.use("mainline", period="2026-09")
        gretna = next(row for row in result["rows"] if row["key_point"] == "ex-Gretna")
        expected = sum(map(Fraction, ("58.69292843333333", "7.460098499999999", "59.190714733333344", "318.7655655")))
        self.assertEqual(gretna["status"], "Available")
        self.assertEqual(Fraction(gretna["throughput"]), expected)
        self.assertEqual(Fraction(gretna["available_capacity"]), Fraction("505.863"))
        self.assertEqual(Fraction(gretna["utilization_fraction"]), expected / Fraction("505.863"))
        self.assertEqual((gretna["capacity_count"], gretna["throughput_component_count"]), (1, 4))
        sarnia = next(row for row in result["rows"] if row["key_point"] == "Into-Sarnia")
        self.assertEqual(sarnia["throughput_component_count"], 3)
        self.assertEqual(Fraction(sarnia["available_capacity"]), Fraction("169.772"))
        self.assertFalse(gretna["physical_spare_capacity_asserted"])
        self.assertNotIn("pipeline_total", result)

    def test_keystone_service_totals_are_retained_without_becoming_extra_flow(self):
        self.capture("keystone")
        result, = self.use("keystone", period="2026-09")["rows"]
        self.assertEqual(result["status"], "Available")
        self.assertEqual((result["throughput"], result["service_rows_excluded"]), ("9657/100", 1))
        self.assertEqual(result["throughput_component_count"], 2)
        total = next(row for row in result["components"] if row["product"] == "total")
        self.assertEqual((total["throughput"], total["committed_volume"], total["uncommitted_volume"]),
                         (None, "91.59", "4.98"))

    def test_trans_mountain_system_capacity_is_not_matched_to_outlet_flows(self):
        self.capture("trans-mountain")
        result = self.use("trans-mountain", period="2026-09")
        self.assertEqual({row["key_point"] for row in result["rows"]}, {"system", "Burnaby", "Sumas", "Westridge"})
        for row in result["rows"]:
            self.assertEqual(row["status"], "Unavailable")
            self.assertNotIn("utilization_fraction", row)
            self.assertEqual(row["reason"], "MissingThroughputAtCapacityPoint" if row["key_point"] == "system"
                             else "MissingAvailableCapacity")
        source, = self.read("trans-mountain", period="2026-09", key_point="system")["rows"]
        self.assertEqual((source["committed_volume"], source["uncommitted_volume"], source["available_capacity"]),
                         ("107.6", "19.9", "145.0"))
        april, = self.read("trans-mountain", period="2024-04", key_point="system")["rows"]
        may, = self.read("trans-mountain", period="2024-05", key_point="system")["rows"]
        self.assertEqual((april["product"], april["committed_volume"], april["available_capacity"]),
                         ("", None, "34.0"))
        self.assertEqual((may["product"], may["committed_volume"], may["available_capacity"]),
                         ("total", "62.8", "118.6"))
        self.assertTrue(all(row["status"] == "Unavailable"
                            for row in self.use("trans-mountain")["rows"]))

    def test_incomplete_partition_missing_capacity_conflicts_and_new_categories_stay_unavailable(self):
        original = [row for row in records("mainline") if row["Key Point"] == "ex-Gretna"]
        cases = [(original[:-1], "IncompleteOrAmbiguousProductPartition"),
                 ([dict(original[0], **{"Throughput (1000 m3/d)": ""}), *original[1:]], "MissingThroughput"),
                 ([dict(original[0], **{"Available Capacity (1000 m3/d)": ""}), *original[1:]], "MissingAvailableCapacity"),
                 ([dict(original[0], **{"Available Capacity (1000 m3/d)": "999"}), *original[1:]], "ConflictingAvailableCapacity"),
                 ([dict(original[0], Latitude="40"), *original[1:]], "ConflictingPointCoordinates"),
                 ([*original, dict(original[0], Product="new publisher category")], "IncompleteOrAmbiguousProductPartition")]
        for i, (rows, reason) in enumerate(cases):
            with self.subTest(reason=reason):
                self.capture("mainline", payload("mainline", rows), at=T1 + dt.timedelta(minutes=i))
                row, = self.use("mainline", key_point="ex-Gretna")["rows"]
                self.assertEqual((row["status"], row["reason"]), ("Unavailable", reason))
                self.assertNotIn("utilization_fraction", row)

    def test_reported_utilization_can_exceed_100_and_exact_arithmetic_preserves_small_differences(self):
        raw = records("line9")[0]
        high = dict(raw, **{"Throughput (1000 m3/d)": "100", "Available Capacity (1000 m3/d)": "80"})
        self.capture(data=payload("line9", [high]))
        row, = self.use()["rows"]
        self.assertEqual((row["utilization_percent"], row["reported_capacity_difference"]), ("125.000000", "-20"))
        third = dict(raw, **{"Throughput (1000 m3/d)": "0.1000000000000001", "Available Capacity (1000 m3/d)": "0.3"})
        self.capture(data=payload("line9", [third]), at=T2)
        row, = self.use()["rows"]
        self.assertEqual(Fraction(row["utilization_fraction"]), Fraction("0.1000000000000001") / Fraction("0.3"))
        self.assertNotEqual(Fraction(row["utilization_fraction"]), Fraction(1, 3))
        self.capture(data=payload("line9", [dict(raw, **{"Available Capacity (1000 m3/d)": "0"})]), at=T3)
        self.assertEqual(self.use()["rows"][0]["reason"], "ZeroAvailableCapacity")

    def test_failed_fetch_or_unfinished_period_never_publishes_a_capture(self):
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen",
                               side_effect=self.opener("line9", dictionary=DICTIONARY + b"\n")):
            self.refuse(902, cer.fetch_input, self.ledger, self.store, "line9")
        future = payload("line9", [date_row(records("line9")[0], "2026-12")])
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener("line9", future)):
            self.refuse(510, cer.fetch_input, self.ledger, self.store, "line9")
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())

    def test_positive_cli_reads_utilization_history_and_enforces_budgets(self):
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener("line9")):
            code, receipt = self.cli("fetch")
        self.assertEqual(code, 0)
        code, result = self.cli("utilization", "line9", "--as-of", receipt["utc"], "--period", "2025-12")
        self.assertEqual((code, result["rows"][0]["status"]), (0, "Available"))
        process = subprocess.run([sys.executable, cer.__file__, "history", "--pipeline", "line9",
                                  "--ledger", self.ledger, "--store", self.store, "--as-of", receipt["utc"],
                                  "--period", "2025-12", "--cores", "1", "--mem-gb", "1", "--wall-min", "5"],
                                 capture_output=True, text=True, check=False,
                                 env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
        self.assertEqual(process.returncode, 0, process.stderr + process.stdout)
        self.assertEqual(json.loads(process.stdout)["changes"][0]["change"], "Appeared")
        for command, args, budget, expected in (
                ("fetch", [], False, 919), ("fetch", ["--period", "2025-12"], True, 902),
                ("as-of", [], True, 902), ("history", ["--as-of", receipt["utc"]], True, 902),
                ("utilization", ["--as-of", receipt["utc"], "--product", cer.LINE9_PRODUCT], True, 902),
                ("fetch", ["--cores", "nan", "--mem-gb", "1", "--wall-min", "1"], False, 919)):
            with self.subTest(command=command, args=args):
                code, result = self.cli(command, "line9", *args, budget=budget)
                self.assertNotEqual(code, 0)
                self.assertEqual(result["code"], expected)


if __name__ == "__main__":
    unittest.main()
