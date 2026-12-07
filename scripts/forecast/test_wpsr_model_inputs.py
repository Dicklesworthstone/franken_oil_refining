#!/usr/bin/env python3
"""Derived manifests retain a raw-evidence inventory and stable historical inputs."""
import contextlib
import copy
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

import eia_vintages as eia
import forl_forecast as ff
import test_wpsr_history as historical
import test_wpsr_releases as source_tests
import wpsr_history as wh
import wpsr_model_inputs as bridge
import wpsr_releases as wr

SERIES = "PET.W_NA_YUP_R30_PER.W"
AS_OF = "2017-09-09T00:00:00Z"
ASSEMBLED = dt.datetime(2026, 12, 3, 12, tzinfo=dt.timezone.utc)
LATER = ASSEMBLED + dt.timedelta(days=1)


def cli(*args):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = bridge.main(list(args))
    return code, json.loads(output.getvalue())


class ManifestInputs(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="forl-wpsr-manifest-", dir="/dev/shm")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        provenance = json.loads((historical.FIXTURES / "provenance.json").read_text())
        receipts = {entry["url"]: entry for entry in provenance["files"]}
        def response(request, **kwargs):
            return historical.PublisherResponse(receipts[request.full_url])
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=response):
            for stamp, clock in (("2017_08_30", historical.FIRST_CAPTURE),
                                 ("2017_09_07", historical.SECOND_CAPTURE)):
                url = next(url for url, row in receipts.items() if row["path"] == stamp + "/edition.html")
                with mock.patch.object(ff, "now", return_value=clock):
                    wr.capture(url, self.ledger, self.store)
        self.clock = mock.patch.object(ff, "now", return_value=ASSEMBLED)
        self.clock.start()
        self.addCleanup(self.clock.stop)

    def freeze(self, **kwargs):
        return bridge.freeze(self.ledger, self.store, SERIES, AS_OF, "PubliclyAvailableAtTime", **kwargs)

    def raw_manifest(self, loc):
        return json.loads(eia.load_locator(loc, self.store))

    def changed_manifest(self, original, mutate):
        manifest = copy.deepcopy(self.raw_manifest(original))
        mutate(manifest)
        return bridge.locator(manifest, wr.put(ff.canonical(manifest), self.store))

    def capture_synthetic(self, release, week):
        # Explicit synthetic transport fixture; publisher identity/parser/CAS are real.
        page, bodies = source_tests.fixtures(release, week)
        with mock.patch.object(ff, "now", return_value=LATER), mock.patch.object(
                wr.urllib.request, "urlopen", side_effect=lambda request, **kwargs: source_tests.response(request, bodies)):
            return wr.capture(page, self.ledger, self.store)

    def args(self):
        return ["--ledger", self.ledger, "--store", self.store,
                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]

    def test_historical_public_input_is_derived_now_and_replays_real_harvey_bytes(self):
        loc = self.freeze()
        self.assertEqual(loc["artifact_kind"], "DerivedInputManifest")
        self.assertEqual((loc["format"], loc["parser"]), (bridge.FORMAT, bridge.PARSER))
        self.assertEqual(loc["utc"], ff.iso(ASSEMBLED))
        self.assertGreater(ff.epoch(loc["utc"]), ff.epoch(loc["selection"]["as_of"]))
        self.assertEqual(loc["time_basis"], "derived_assembly")
        self.assertNotIn("payload_kind", loc)
        self.assertNotIn("http_status", loc)
        self.assertNotIn("url", loc)
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())
        raw = self.raw_manifest(loc)
        self.assertEqual(raw["source_entries"], eia.read_receipts(str(Path(self.ledger, wr.INDEX))))
        self.assertEqual(raw["assembled_utc"], raw["inventory_snapshot_utc"])
        report = bridge.verify(loc, self.ledger, self.store)
        self.assertEqual([(row["period"], row["value"]) for row in report["observations"]],
                         [("2017-08-25", "96.0"), ("2017-09-01", "63.4")])
        self.assertEqual(report["manifest"]["selection"], loc["selection"])
        self.assertEqual(report["missing_reporting_weeks"], [])
        self.assertEqual((report["region"], report["unit"], report["observation_kind"]),
                         ("PADD 3", "percent", "ReportedPercent"))
        self.assertNotIn("payload_kind", report)
        self.assertFalse(report["qualification_asserted"])

    def test_recorded_information_mode_uses_raw_capture_times_not_manifest_assembly(self):
        with self.assertRaises(ff.Refused) as caught:
            bridge.freeze(self.ledger, self.store, SERIES, AS_OF, "RecordedBySystem")
        self.assertEqual(caught.exception.code, 510)
        loc = bridge.freeze(self.ledger, self.store, SERIES, ff.iso(historical.FIRST_CAPTURE), "RecordedBySystem")
        report = bridge.verify(loc, self.ledger, self.store)
        self.assertEqual(report["count"], 1)
        self.assertEqual(report["observations"][0]["value"], "96.0")
        self.assertGreater(ff.epoch(loc["utc"]), ff.epoch(loc["selection"]["as_of"]))

    def test_later_capture_of_older_edition_does_not_expand_frozen_history(self):
        loc = self.freeze()
        before = bridge.verify(loc, self.ledger, self.store)
        self.capture_synthetic("2017-08-23", "2017-08-18")
        with mock.patch.object(ff, "now", return_value=LATER):
            after = bridge.verify(loc, self.ledger, self.store)
            current = wh.history(self.ledger, self.store, SERIES, AS_OF, "PubliclyAvailableAtTime")
        self.assertEqual(after, before)
        self.assertEqual((after["count"], current["count"]), (2, 3))
        self.assertEqual(len(self.raw_manifest(loc)["source_entries"]), 2)

    def test_known_conflict_and_forged_delta_week_refuse_without_replacing_inputs(self):
        loc = self.freeze()
        self.capture_synthetic("2017-08-30", "2017-08-25")
        with mock.patch.object(ff, "now", return_value=LATER), self.assertRaises(ff.Refused) as caught:
            bridge.verify(loc, self.ledger, self.store)
        self.assertEqual((caught.exception.code, caught.exception.kw["subcase"]), (510, "release_ambiguous"))
        # The delta's declared week cannot conceal the conflicting raw edition.
        path = Path(self.ledger, wr.INDEX)
        records = eia.read_receipts(str(path))
        records[-1]["target_week"] = "2017-08-11"
        path.write_text("".join(json.dumps(row) + "\n" for row in records))
        with mock.patch.object(ff, "now", return_value=LATER), self.assertRaises(ff.Refused) as caught:
            bridge.verify(loc, self.ledger, self.store)
        self.assertEqual(caught.exception.code, 902)

    def test_source_prefix_and_raw_artifacts_remain_required(self):
        loc = self.freeze()
        path = Path(self.ledger, wr.INDEX)
        original = path.read_bytes()
        records = eia.read_receipts(str(path))
        path.write_text("".join(json.dumps(row) + "\n" for row in reversed(records)))
        with self.assertRaises(ff.Refused) as caught:
            bridge.verify(loc, self.ledger, self.store)
        self.assertEqual(caught.exception.code, 505)
        path.write_bytes(original)
        bundle = wr.verify_entries(records[:1], self.store)[0]
        raw = Path(self.store, bundle["evidence"]["payloads"][0]["blake3"][7:])
        raw.write_bytes(b"corrupt archived publisher bytes")
        with self.assertRaises(ff.Refused) as caught:
            bridge.verify(loc, self.ledger, self.store)
        self.assertEqual(caught.exception.code, 505)

    def test_rehashed_manifest_cannot_change_selection_units_or_raw_binding(self):
        loc = self.freeze()
        changes = [
            lambda m: m["selected_bundles"].pop(),
            lambda m: m["selection"].update(region="PADD 2"),
            lambda m: m.update(history_blake3="blake3:" + "0" * 64),
        ]
        for mutate in changes:
            with self.subTest(mutate=mutate):
                forged = self.changed_manifest(loc, mutate)
                with self.assertRaises(ff.Refused) as caught:
                    bridge.verify(forged, self.ledger, self.store)
                self.assertEqual(caught.exception.code, 505)
        for changed in (dict(loc, artifact_kind="ObservedPayload"), dict(loc, parser="unknown@1"),
                        dict(loc, http_status=200), dict(loc, source_id="SRC:EIA-04")):
            with self.subTest(changed=changed), self.assertRaises(ff.Refused) as caught:
                bridge.verify(changed, self.ledger, self.store)
            self.assertEqual(caught.exception.code, 902)
        forged = self.changed_manifest(loc, lambda m: m["selection"].update(unit="thousand barrels"))
        with self.assertRaises(ff.Refused):
            bridge.verify(forged, self.ledger, self.store)
        for key in ("unit", "region", "observation_kind"):
            forged = copy.deepcopy(loc)
            forged["selection"][key] = {"malformed": True}
            with self.subTest(field=key), self.assertRaises(ff.Refused) as caught:
                bridge.verify(forged, self.ledger, self.store)
            self.assertEqual(caught.exception.code, 902)

    def test_manifest_assembly_and_snapshot_cannot_be_backdated_or_future_dated(self):
        loc = self.freeze()
        changes = [
            lambda m: m.update(assembled_utc="2017-09-10T00:00:00Z", inventory_snapshot_utc="2017-09-10T00:00:00Z"),
            lambda m: m.update(assembled_utc=ff.iso(LATER)),
            lambda m: m.update(inventory_snapshot_utc=ff.iso(LATER)),
            lambda m: m["selection"].update(as_of=ff.iso(LATER)),
        ]
        for mutate in changes:
            with self.subTest(mutate=mutate):
                forged = self.changed_manifest(loc, mutate)
                with self.assertRaises(ff.Refused) as caught:
                    bridge.verify(forged, self.ledger, self.store)
                self.assertEqual(caught.exception.code, 510)
        with mock.patch.object(ff, "now", return_value=historical.FIRST_CAPTURE), self.assertRaises(ff.Refused):
            self.freeze()

    def test_cli_freeze_and_native_inspect_preserve_locator_and_require_budget(self):
        code, loc = cli("freeze", "--series", SERIES, "--as-of", AS_OF,
                        "--mode", "PubliclyAvailableAtTime", *self.args())
        self.assertEqual(code, 0, loc)
        path = self.root / "input-locator.json"
        path.write_text(json.dumps(loc))
        command = [sys.executable, str(Path(bridge.__file__)), "inspect", "--locator", str(path), *self.args()]
        process = subprocess.run(command, capture_output=True, text=True, env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
        self.assertEqual(process.returncode, 0, process.stdout + process.stderr)
        report = json.loads(process.stdout)
        self.assertEqual((report["count"], report["artifact_kind"]), (2, bridge.ARTIFACT_KIND))
        self.assertEqual(report["manifest"]["blake3"], loc["blake3"])
        code, refused = cli("inspect", "--locator", str(path), "--as-of", AS_OF, *self.args())
        self.assertEqual((code, refused["code"]), (5, 902))
        code, refused = cli("freeze", "--ledger", self.ledger, "--store", self.store)
        self.assertEqual((code, refused["code"]), (2, 919))


if __name__ == "__main__":
    unittest.main()

