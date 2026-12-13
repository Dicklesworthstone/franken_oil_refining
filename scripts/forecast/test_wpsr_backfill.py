"""End-to-end publisher-evidence backfill with real parsing and content-addressed storage."""
import contextlib
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import forl_forecast as ff
import test_wpsr_releases as fixtures
import wpsr_backfill as backfill
import wpsr_releases as wpsr


class Backfill(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.ledger, self.store = str(root / "ledger"), str(root / "store")
        self.path = root / "manifest.json"
        self.page1, one = fixtures.fixtures("2030-01-09", "2030-01-04")
        self.page2, two = fixtures.fixtures("2030-01-16", "2030-01-11")
        self.bodies = {**one, **two}
        self.path.write_text(json.dumps({"release_urls": [self.page2, self.page1]}))
        clock = mock.patch.object(ff, "now",
            return_value=dt.datetime(2030, 1, 19, 12, tzinfo=dt.timezone.utc))
        transport = mock.patch.object(wpsr.urllib.request, "urlopen",
            side_effect=lambda req, **kw: fixtures.response(req, self.bodies, **kw))
        clock.start()
        transport.start()
        self.addCleanup(clock.stop)
        self.addCleanup(transport.stop)

    def args(self, operation):
        manifest = [] if operation == "discover" else ["--manifest", str(self.path)]
        return [*manifest, "--ledger", self.ledger, "--store", self.store,
                "--cores", "1", "--mem-gb", "1", "--wall-min", "30"]

    def cli(self, operation, *extra):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = backfill.main([operation, *self.args(operation), *extra])
        return code, json.loads(buf.getvalue())

    def test_plan_bounded_capture_resume_and_full_edition_verification(self):
        code, plan = self.cli("plan", "--limit", "1")
        self.assertEqual(code, 0)
        self.assertEqual((plan["total"], plan["previously_verified"], plan["captured"]), (2, 0, 0))
        self.assertEqual(plan["next_attempts"], [self.page1])
        self.assertEqual(self.cli("capture", "--limit", "1")[1]["remaining"], [self.page2])
        self.assertEqual(len(wpsr.releases(self.ledger, self.store)), 1)
        code, second = self.cli("capture", "--limit", "1")
        self.assertEqual((code, second["captured"], second["remaining"]), (0, 1, []))
        code, again = self.cli("capture")
        self.assertEqual((code, again["attempted"], again["previously_verified"]), (0, 0, 2))
        self.assertEqual(len(wpsr.releases(self.ledger, self.store)), 2)

    def test_partial_tables_are_refetched_as_complete_edition(self):
        wpsr.capture(self.page1, self.ledger, self.store, tables=(2,))
        code, plan = self.cli("plan", "--limit", "1")
        self.assertEqual((code, plan["previously_verified"], plan["next_attempts"]), (0, 0, [self.page1]))
        code, result = self.cli("capture", "--limit", "1")
        self.assertEqual((code, result["captured"]), (0, 1))
        self.assertEqual(len(wpsr.releases(self.ledger, self.store)), 2)
        self.assertEqual(self.cli("plan")[1]["previously_verified"], 1)

    def test_reject_unsafe_or_ambiguous_manifest_before_fetch(self):
        for urls in ([self.page1, self.page1], [self.page1, self.page1.replace("wpsr_2030_01_09.php", "other.php")],
                     ["https://evil.example/2030/edition.php"], []):
            self.path.write_text(json.dumps({"release_urls": urls}))
            code, result = self.cli("capture")
            self.assertEqual((code, result["code"]), (5, 902), result)
            self.assertEqual(len(wpsr.releases(self.ledger, self.store)), 0)
        self.path.write_text('{"release_urls":[],"release_urls":[]}')
        self.assertEqual(self.cli("capture")[1]["code"], 902)

    def test_existing_tampered_source_fails_closed_without_network(self):
        self.cli("capture", "--limit", "1")
        bundle = wpsr.releases(self.ledger, self.store)[0]
        name = bundle["evidence"]["payloads"][0]["blake3"][7:]
        (Path(self.store) / name).write_bytes(b"altered")
        code, refused = self.cli("capture")
        self.assertEqual((code, refused["code"]), (8, 505))

    def test_discover_uses_publisher_links_and_holiday_release_dates(self):
        earlier = "https://www.eia.gov/petroleum/supply/weekly/archive/2026/2026_01_07/wpsr_2026_01_07.php"
        later = "https://www.eia.gov/petroleum/supply/weekly/archive/2026/2026_01_14/wpsr_2026_01_14.php"
        html = ("<h1>Weekly Petroleum Status Report Archives</h1>"
                '<a href="2026/2026_01_14/wpsr_2026_01_14.php">Jan 14</a>'
                '<a href="2026/2026_01_07/wpsr_2026_01_07.php">Jan 7</a>'
                '<a href="https://evil.example/payload">untrusted</a>'
                '<a href="2025/2025_01_08/wpsr_2025_01_08.php">2025</a>').encode()
        clock = dt.datetime(2030, 1, 19, 12, tzinfo=dt.timezone.utc)
        with mock.patch.object(wpsr, "fetch_bytes", return_value=(html, {
                "url": backfill.INDEX_URL, "http_status": 200, "utc": ff.iso(clock)})):
            code, result = self.cli("discover", "--start-year", "2026", "--end-year", "2026")
        self.assertEqual(code, 0, result)
        self.assertEqual(result["release_urls"], [earlier, later])
        self.assertEqual(result["discovery"]["index_blake3"], ff.b3(html))
        self.assertEqual(result["discovery"]["observed_utc"], ff.iso(clock))
        self.path.write_text(json.dumps(result))
        self.assertEqual(backfill.manifest_urls(str(self.path)), [earlier, later])
        changed = dict(result, discovery=dict(result["discovery"], index_url="https://evil.example"))
        self.path.write_text(json.dumps(changed))
        self.assertEqual(self.cli("plan")[1]["code"], 902)
        with mock.patch.object(wpsr, "fetch_bytes", return_value=(html, {
                "url": backfill.INDEX_URL, "http_status": 200, "utc": ff.iso(clock)})):
            self.assertEqual(self.cli("discover", "--start-year", "2027", "--end-year", "2027")[1]["code"], 506)
            self.assertEqual(self.cli("discover", "--start-year", "2031", "--end-year", "2031")[1]["code"], 902)

    def test_resource_budget_and_attempt_limits_are_enforced(self):
        self.assertEqual(backfill.main(["plan", "--manifest", str(self.path),
                                        "--ledger", self.ledger, "--store", self.store]), 2)
        code, refused = self.cli("capture", "--limit", "501")
        self.assertEqual((code, refused["code"]), (5, 902))


if __name__ == "__main__":
    unittest.main()
