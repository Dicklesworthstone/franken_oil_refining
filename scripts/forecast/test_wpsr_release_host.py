#!/usr/bin/env python3
"""EIA release-host capture: signed interval, first-release identity, and every planted fault it must refuse.

The HTTP transport and the clock are replaced. Parsing, hashing, storage and re-verification use the real code.
"""
import base64
import contextlib
import csv
import datetime as dt
import email.message
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import urllib.error
import zipfile

import forl_forecast as ff
import test_wpsr_releases as fixture
import wpsr_backfill as backfill
import wpsr_history as history
import wpsr_release_host as host
import wpsr_releases as wr

RELEASE, WEEK = fixture.RELEASE, fixture.WEEK
OPENS = dt.datetime(2030, 1, 9, 15, 30, tzinfo=dt.timezone.utc)
CLOSES = dt.datetime(2030, 1, 16, 14, 20, tzinfo=dt.timezone.utc)
CAPTURED = dt.datetime(2030, 1, 11, 12, tzinfo=dt.timezone.utc)
MODIFIED = "Wed, 09 Jan 2030 14:39:18 GMT"


def consolidated(value=None, release=RELEASE, week=WEEK):
    stream = io.StringIO()
    writer = csv.writer(stream)
    writer.writerow(["Release_Date", "Date", "Description", "Sourcekey", "Frequency", "Value", "Units", "Suppression_Flag"])
    for number in wr.TABLES:
        for padd in range(1, 6):
            key = wr.series(number, padd)[4:-2]
            unit = "percent" if number == 2 else "thousand barrels"
            exact = value or (str(90 + padd) if number == 2 else f"{10 + padd}123.0")
            writer.writerow([release, week, "Publisher series", key, "Weekly", exact, unit, ""])
            writer.writerow([release, week, "Publisher series", key, "4-Week", "9999", unit, ""])
    return stream.getvalue().encode()


def legacy(week=WEEK, omit=None):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w") as book:
        for number in wr.TABLES:
            if number != omit:
                book.writestr(f"table{number}.csv", fixture.make_table(number, week))
    return stream.getvalue()


class Response:
    status = 200

    def __init__(self, data, modified=MODIFIED, length=None):
        self.data = data
        self.headers = {"Content-Length": str(len(data) if length is None else length), "Content-Type": "text/csv",
                        "Last-Modified": modified, "ETag": '"fixture"'}

    def read(self, size=None):
        return self.data if size is None else self.data[:size]

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False


class Host:
    """EIA's release host: a redirect to a signed link, then the bytes."""

    def __init__(self):
        self.files = {"psw02.2.csv": consolidated(), "wpsr_legacy.zip": legacy()}
        self.window = {name: (OPENS, CLOSES) for name in self.files}
        self.modified = {name: MODIFIED for name in self.files}
        self.refuse, self.location, self.length, self.agents = None, None, None, []

    def link(self, name):
        start, end = (int(t.timestamp()) for t in self.window[name])
        policy = json.dumps({"Statement": [{"Resource": "https://ir.eia.gov/secure/wpsr/*", "Condition": {
            "DateLessThan": {"AWS:EpochTime": end}, "DateGreaterThan": {"AWS:EpochTime": start}}}]})
        encoded = base64.b64encode(policy.encode()).decode().replace("+", "-").replace("=", "_").replace("/", "~")
        return f"https://ir.eia.gov/secure/wpsr/{name}?Policy={encoded}&Signature=SECRET&Key-Pair-Id=K"

    def __call__(self, url, opener):
        name = url.split("?")[0].rsplit("/", 1)[1]
        if url.startswith(host.BASE):
            headers = email.message.Message()
            if self.refuse:
                raise urllib.error.HTTPError(url, self.refuse, "refused", headers, None)
            headers["Location"] = self.location or self.link(name)
            raise urllib.error.HTTPError(url, 302, "Found", headers, None)
        return Response(self.files[name], self.modified[name], self.length)


class ReleaseHost(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-wpsr-host-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.host = Host()
        for target, name, value in ((host, "request", self.host),):
            patch = mock.patch.object(target, name, side_effect=value)
            patch.start()
            self.addCleanup(patch.stop)
        self.clock = mock.patch.object(ff, "now", return_value=CAPTURED)
        self.clock.start()
        self.addCleanup(self.clock.stop)

    def run_main(self, *extra):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = host.main(["fetch", "--ledger", self.ledger, "--store", self.store,
                              "--cores", "1", "--mem-gb", "1", "--wall-min", "1", *extra])
        return code, json.loads(out.getvalue())

    def refused(self, code):
        result, record = self.run_main()
        self.assertNotEqual(result, 0)
        self.assertEqual(record["code"], code, record)
        self.assertFalse((self.root / "ledger" / wr.INDEX).exists(), "a refused capture must not be indexed")
        return record

    def test_capture_round_trip_is_reverified_and_says_when_we_saw_it(self):
        code, bundle = self.run_main()
        self.assertEqual(code, 0, bundle)
        self.assertEqual(bundle["provenance"], "PublisherReleaseWindow")
        self.assertEqual((bundle["release_label"], bundle["target_week"]), ("WPSR:" + RELEASE, WEEK))
        self.assertEqual(len(bundle["rows"]), 20)
        self.assertEqual(bundle["revision_check"]["release_interval"],
                         {"not_before": "2030-01-09T15:30:00Z", "not_after": "2030-01-16T14:20:00Z"})
        # The interval never narrows the conservative calendar bounds.
        self.assertEqual(bundle["availability"], wr.availability(RELEASE))
        public = wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(public["bundle"], bundle["bundle"])
        self.assertIsNone(wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "RecordedBySystem"))
        self.assertIsNotNone(wr.select(self.ledger, self.store, WEEK, "2030-01-11T12:00:00Z", "RecordedBySystem"))

    def test_the_link_signature_is_never_retained(self):
        self.assertEqual(self.run_main()[0], 0)
        for path in self.root.rglob("*"):
            if path.is_file():
                self.assertNotIn(b"SECRET", path.read_bytes(), path.name)

    def test_a_refusal_by_the_host_is_reported_and_nothing_is_indexed(self):
        self.host.refuse = 403
        self.assertEqual(self.refused(506)["http_status"], 403)

    def test_a_redirect_elsewhere_is_refused(self):
        self.host.location = "https://example.org/secure/wpsr/psw02.2.csv?Policy=x"
        self.refused(506)

    def test_a_link_without_a_readable_interval_is_refused(self):
        self.host.location = "https://ir.eia.gov/secure/wpsr/psw02.2.csv?Policy=bm90IGpzb24_"
        self.refused(902)

    def test_a_truncated_response_is_refused(self):
        self.host.length = 1
        self.refused(506)

    def test_a_file_modified_after_the_release_is_not_a_first_release(self):
        self.host.modified["psw02.2.csv"] = "Thu, 10 Jan 2030 09:00:00 GMT"
        self.assertEqual(self.refused(510)["subcase"], "release_ambiguous")

    def test_a_capture_outside_the_interval_is_refused(self):
        self.host.window = {name: (OPENS, CAPTURED) for name in self.host.files}
        self.refused(510)

    def test_files_from_two_editions_are_refused(self):
        self.host.window["wpsr_legacy.zip"] = (OPENS - dt.timedelta(days=7), CLOSES)
        self.refused(510)

    def test_a_release_date_that_differs_from_the_interval_is_refused(self):
        self.host.files["psw02.2.csv"] = consolidated(release="2030-01-10")
        self.refused(902)

    def test_disagreeing_tables_are_refused(self):
        self.host.files["psw02.2.csv"] = consolidated(value="91")
        self.refused(510)

    def test_a_missing_legacy_table_is_refused(self):
        self.host.files["wpsr_legacy.zip"] = legacy(omit=6)
        self.refused(902)

    def test_altered_evidence_and_forged_values_are_caught_on_reading(self):
        code, bundle = self.run_main()
        self.assertEqual(code, 0)
        payload = Path(self.store, bundle["evidence"]["payloads"][0]["blake3"][7:])
        original = payload.read_bytes()
        payload.chmod(0o644)
        payload.write_bytes(original.replace(b"91", b"92", 1))
        with self.assertRaises(ff.Refused):
            wr.releases(self.ledger, self.store)
        payload.write_bytes(original)
        self.assertEqual(len(wr.releases(self.ledger, self.store)), 1)
        forged = {k: v for k, v in bundle.items() if k != "bundle"}
        forged["rows"] = [dict(row, value="1") for row in forged["rows"]]
        locator = wr.put(ff.canonical(forged), self.store)
        entry = {"bundle_blake3": locator["blake3"], "bytes": locator["bytes"],
                 **{k: forged[k] for k in ("source_id", "release_date", "release_label", "target_week", "captured_utc")}}
        with self.assertRaises(ff.Refused) as caught:
            wr.verify_entries([entry], self.store)
        self.assertEqual(caught.exception.code, 505)

    def test_the_dated_page_and_the_release_host_must_agree(self):
        self.assertEqual(self.run_main()[0], 0)
        page, bodies = fixture.fixtures()
        reply = lambda request, **kwargs: fixture.response(request, bodies)  # noqa: E731
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=reply):
            wr.capture(page, self.ledger, self.store)
        both = wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(len(both["rows"]), 20)
        clash = next(url for url in bodies if url.endswith("table6.csv"))
        bodies[clash] = bodies[clash].replace(b"11.123", b"11.124")
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=reply):
            wr.capture(page, self.ledger, self.store, tables=(6,))
        with self.assertRaises(ff.Refused) as caught:
            wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(caught.exception.code, 510)

    def test_reports_name_the_real_origin_and_backfill_ignores_it(self):
        self.assertEqual(self.run_main()[0], 0)
        bundles = wr.releases(self.ledger, self.store)
        report = history.history_from_verified(bundles, wr.series(4, 3), "2030-01-11T12:00:00Z", "RecordedBySystem")
        self.assertEqual(report["provenance"], "PublisherReleaseWindow")
        self.assertEqual(wr.provenance_of(["table4"]), "PublisherArchivedCurrentWeek")
        self.assertEqual(wr.provenance_of([]), "PublisherArchivedCurrentWeek")
        self.assertEqual(wr.provenance_of(["table4", "psw02.2@ir.eia.gov"]),
                         "PublisherArchivedCurrentWeek+PublisherReleaseWindow")
        self.assertEqual(backfill.complete_urls(bundles, {fixture.fixtures()[0]}, wr.TABLES), {})

    def test_an_undeclared_budget_is_refused(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = host.main(["fetch", "--ledger", self.ledger, "--store", self.store])
        self.assertEqual((code, json.loads(out.getvalue())["code"]), (2, 919))


if __name__ == "__main__":
    unittest.main()
