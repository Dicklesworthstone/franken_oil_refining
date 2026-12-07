#!/usr/bin/env python3
"""WPSR archive binding, current-week parsing, and availability controls."""
import contextlib
import csv
import datetime as dt
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import forl_forecast as ff
import wpsr_releases as wr

POLICY = b"<p>Absent significant errors, omissions, or natural disasters, we never revise the data published in the WPSR.</p>"
NOTICE = b"<h1>Weekly Petroleum Status Report Revision Notice</h1><p>August 28, 2026. Only the summary text was erroneous, not the data tables.</p>"
RELEASE = "2030-01-09"
WEEK = "2030-01-04"
CAPTURED = dt.datetime(2030, 1, 11, 12, tzinfo=dt.timezone.utc)


def make_page(release_date, target_week, tables=wr.TABLES, modern=False):
    release, week = dt.date.fromisoformat(release_date), dt.date.fromisoformat(target_week)
    links = '<a href="download/psw02.2.csv">Consolidated CSV</a>' if modern else "".join(
        f'<a href="csv/table{number}.csv">Table {number} CSV</a>' for number in tables)
    return (f"<h2>Weekly Petroleum Status Report Archives</h2><p>Data for week ending {week:%B %d, %Y}"
            f" | <strong>Release Date:</strong> {release:%B %d, %Y}</p>" + links).encode()


def make_table(number, target_week, values=None):
    values = values or {padd: str(90 + padd) if number == 2 else f"{10 + padd}.123" for padd in range(1, 6)}
    offset = 2 if number in {2, 5} else 1
    header = (["STUB_1", "STUB_2"] if offset == 2 else ["STUB_1"])
    header += [dt.date.fromisoformat(target_week).strftime("%m/%d/%y"), "12/28/29", "Difference"]
    marker = {2: "Percent Utilization", 4: "Commercial (Excluding SPR)",
              5: "Total Motor Gasoline", 6: "Distillate Fuel Oil"}[number]
    prefix = ["Refiner Inputs and Utilization"] if offset == 2 else []
    rows = [header, prefix + [marker, "100.0", "999", "0"]]
    for padd in range(1, 6):
        rows.append(prefix + [f"Region (PADD {padd})", values[padd], "8888", "0"])
    if number == 2:
        rows[3][-1] = "\N{EN DASH} \N{EN DASH}"
    stream = io.StringIO()
    csv.writer(stream).writerows(rows)
    return stream.getvalue().encode("cp1252")


def fixtures(release_date=RELEASE, target_week=WEEK, tables=wr.TABLES):
    stamp = release_date.replace("-", "_")
    page = f"https://www.eia.gov/petroleum/supply/weekly/archive/{release_date[:4]}/{stamp}/wpsr_{stamp}.php"
    base = page.rsplit("/", 1)[0] + "/"
    bodies = {page: make_page(release_date, target_week, tables), wr.POLICY_URL: POLICY, wr.NOTICE_URL: NOTICE}
    bodies.update({base + f"csv/table{number}.csv": make_table(number, target_week) for number in tables})
    return page, bodies


class Response:
    status = 200

    def __init__(self, url, data):
        self.url, self.data = url, data
        self.headers = {"Content-Length": str(len(data)), "Content-Type": "text/plain",
                        "Last-Modified": "Wed, 09 Jan 2030 09:00:00 GMT", "ETag": '"fixture"'}

    def read(self, size=None):
        return self.data if size is None else self.data[:size]

    def geturl(self):
        return self.url

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False


def response(request, bodies, **kwargs):
    url = request.full_url if hasattr(request, "full_url") else request
    return Response(url, bodies[url])


def main(*args):
    stream = io.StringIO()
    with contextlib.redirect_stdout(stream):
        code = wr.main(list(args))
    return code, json.loads(stream.getvalue())


class Parsing(unittest.TestCase):
    def test_legacy_current_week_units_and_percent_above_one_hundred(self):
        for number in wr.TABLES:
            data = make_table(number, WEEK, {padd: "100.2" if number == 2 else "237.861" for padd in range(1, 6)})
            rows = wr.parse_table(data, number, WEEK)
            self.assertEqual(len(rows), 5)
            self.assertEqual({row["period"] for row in rows}, {WEEK})
            third = next(row for row in rows if row["region"] == "PADD 3")
            self.assertEqual(third["value"], "100.2" if number == 2 else "237861")
            self.assertEqual(third["published_unit"], "percent" if number == 2 else "million barrels")
            self.assertNotIn("8888", [row["value"] for row in rows])

    def test_real_harvey_archive_editions_match_known_utilization_and_units(self):
        root = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "wpsr_archive"
        for date, week, expected in (("2017-08-30", "2017-08-25", "96.0"),
                                     ("2017-09-07", "2017-09-01", "63.4")):
            directory = root / date.replace("-", "_")
            url, _ = fixtures(date, week)
            metadata = wr.parse_page((directory / "edition.html").read_bytes(), url)
            self.assertEqual(metadata["target_week"], week)
            rows = [row for table in wr.TABLES
                    for row in wr.parse_table((directory / f"table{table}.csv").read_bytes(), table, week)]
            self.assertEqual(len(rows), 20)
            utilization = next(row for row in rows if row["series"] == "PET.W_NA_YUP_R30_PER.W")
            self.assertEqual(utilization["value"], expected)
            self.assertEqual(utilization["unit"], "percent")
            self.assertEqual({row["published_unit"] for row in rows if row["table"] != "table2"}, {"million barrels"})

    def test_archive_page_and_current_week_must_match_and_link_exact_payload(self):
        page, bodies = fixtures()
        parsed = wr.parse_page(bodies[page], page)
        self.assertEqual((parsed["release_date"], parsed["target_week"]), (RELEASE, WEEK))
        for data, url in ((bodies[page].replace(b"January 09", b"January 10"), page),
                          (bodies[page].replace(b"csv/table2.csv", b"https://ir.eia.gov/wpsr/table2.csv"), page),
                          (bodies[page], page.replace("www.eia.gov", "example.org"))):
            with self.subTest(url=url), self.assertRaises(ff.Refused):
                wr.parse_page(data, url)
        with self.assertRaises(ff.Refused):
            wr.parse_table(make_table(2, "2029-12-28"), 2, WEEK)

    def test_missing_duplicate_and_suppressed_region_refuse(self):
        original = make_table(4, WEEK)
        for data in (original.replace(b"Region (PADD 5)", b"Other"),
                     original.replace(b"Region (PADD 5)", b"Region (PADD 3)"),
                     original.replace(b"13.123", b"NA")):
            with self.subTest(data=data[-80:]), self.assertRaises(ff.Refused):
                wr.parse_table(data, 4, WEEK)

    def test_modern_consolidated_rows_ignore_four_week_comparisons(self):
        stream = io.StringIO()
        writer = csv.writer(stream)
        writer.writerow(["Release_Date", "Date", "Description", "Sourcekey", "Frequency", "Value", "Units", "Suppression_Flag"])
        for number in wr.TABLES:
            for padd in range(1, 6):
                key = wr.series(number, padd)[4:-2]
                units = "percent" if number == 2 else "thousand barrels"
                writer.writerow([RELEASE, WEEK, "Publisher series", key, "Weekly", "100.2", units, ""])
                writer.writerow([RELEASE, WEEK, "Publisher series", key, "4-Week", "9999", units, ""])
        data = stream.getvalue().encode()
        rows = wr.parse_consolidated(data, RELEASE, WEEK)
        self.assertEqual(len(rows), 20)
        self.assertEqual({row["value"] for row in rows}, {"100.2"})
        for changed in (data.replace(b"percent", b"barrels"), data.replace(b"2030-01-04", b"2029-12-28"),
                        data.replace(b"2030-01-09", b"2030-01-10")):
            with self.assertRaises(ff.Refused):
                wr.parse_consolidated(changed, RELEASE, WEEK)

    def test_corrections_are_scoped_and_text_only_notice_can_leave_tables_valid(self):
        unrelated = wr.correction_context("Original archive", NOTICE, POLICY, RELEASE, WEEK)
        self.assertEqual(unrelated["status"], "NoApplicableCurrentNotice")
        targeted = b"<h1>Weekly Petroleum Status Report Revision Notice</h1><p>January 9, 2030: we corrected the crude oil data.</p>"
        with self.assertRaises(ff.Refused) as caught:
            wr.correction_context("Original archive", targeted, POLICY, RELEASE, WEEK)
        self.assertEqual(caught.exception.kw["subcase"], "release_ambiguous")
        text_only = targeted.replace(b"we corrected the crude oil data", b"only the summary text was erroneous, not the data tables")
        self.assertEqual(wr.correction_context("Original archive", text_only, POLICY, RELEASE, WEEK)["status"], "NumericTablesUnchanged")
        with self.assertRaises(ff.Refused):
            wr.correction_context("Data tables corrected after release", NOTICE, POLICY, RELEASE, WEEK)
        with self.assertRaises(ff.Refused):
            wr.correction_context("Original archive", NOTICE, b"Policy changed", RELEASE, WEEK)
        another_year = targeted.replace(b"2030", b"2031")
        self.assertEqual(wr.correction_context("Original archive", another_year, POLICY, RELEASE, WEEK)["status"], "NoApplicableCurrentNotice")

    def test_unrelated_unchanged_tables_notice_cannot_hide_applicable_numeric_correction(self):
        numeric = b"<p>January 9, 2030: we corrected the crude oil data.</p>"
        unchanged = b"<p>August 28, 2026: only the summary text was erroneous, not the data tables.</p>"
        heading = b"<h1>Weekly Petroleum Status Report Revision Notice</h1>"
        for change in (numeric, numeric.replace(b"we corrected the crude oil data", b"the crude oil data were corrected")):
            for notice in (heading + change + unchanged, heading + unchanged + change):
                with self.subTest(notice=notice), self.assertRaises(ff.Refused) as caught:
                    wr.correction_context("Original archive", notice, POLICY, RELEASE, WEEK)
                self.assertEqual(caught.exception.kw["subcase"], "release_ambiguous")
        # Reverse the dates: the other edition's numeric correction does not
        # invalidate an explicitly unchanged applicable edition.
        notice = heading + numeric.replace(b"January 9, 2030", b"August 28, 2026") + unchanged.replace(b"August 28, 2026", b"January 9, 2030")
        self.assertEqual(wr.correction_context("Original archive", notice, POLICY, RELEASE, WEEK)["status"], "NumericTablesUnchanged")
        # Yearless body dates inherit their dated heading, while an unrelated
        # following dated paragraph ends the applicable section.
        notice = (heading + b"<h2>January 10, 2030</h2><p>On January 9, we published a summary error.</p>"
                  b"<p>Only the summary text was erroneous, not the data tables.</p>"
                  + numeric.replace(b"January 9, 2030", b"August 28, 2026"))
        self.assertEqual(wr.correction_context("Original archive", notice, POLICY, RELEASE, WEEK)["status"], "NumericTablesUnchanged")

    def test_undated_or_invalid_dated_correction_scope_refuses(self):
        heading = b"<h1>Weekly Petroleum Status Report Revision Notice</h1>"
        for content in (b"We corrected the crude oil data.",
                        b"On January 9, we corrected the crude oil data.",
                        b"Only the summary text was erroneous, not the data tables.",
                        b"January 99, 2030: we corrected the crude oil data."):
            with self.subTest(content=content), self.assertRaises(ff.Refused) as caught:
                wr.correction_context("Original archive", heading + b"<p>" + content + b"</p>", POLICY, RELEASE, WEEK)
            self.assertEqual(caught.exception.kw["subcase"], "release_ambiguous")


class Capture(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="forl-wpsr-", dir="/dev/shm")
        self.root = Path(self.temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.page, self.bodies = fixtures()
        self.http = mock.patch.object(wr.urllib.request, "urlopen", side_effect=lambda request, **kwargs: response(request, self.bodies))
        self.clock = mock.patch.object(ff, "now", return_value=CAPTURED)
        self.http.start()
        self.clock.start()
        self.addCleanup(self.http.stop)
        self.addCleanup(self.clock.stop)
        self.addCleanup(self.temp.cleanup)

    def args(self):
        return ["--ledger", self.ledger, "--store", self.store, "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]

    def test_capture_cli_round_trip_keeps_distinct_visibility_modes(self):
        code, bundle = main("fetch", "--release-url", self.page, *self.args())
        self.assertEqual(code, 0, bundle)
        self.assertEqual(len(bundle["rows"]), 20)
        self.assertEqual(bundle["provenance"], "PublisherArchivedCurrentWeek")
        self.assertFalse(bundle["qualification_asserted"])
        self.assertEqual(bundle["availability"], {"earliest": "2030-01-09T05:00:00.000000Z",
                                                  "latest": "2030-01-10T05:00:00.000000Z", "basis": "ReleaseCalendar"})
        self.assertIn("Last-Modified", bundle["evidence"]["payloads"][0]["response_headers"])
        before = "2030-01-10T04:59:59Z"
        self.assertIsNone(wr.select(self.ledger, self.store, WEEK, before, "PubliclyAvailableAtTime"))
        public = wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(public["bundle"], bundle["bundle"])
        self.assertIsNone(wr.select(self.ledger, self.store, WEEK, "2030-01-10T05:00:00Z", "RecordedBySystem"))
        code, recorded = main("as-of", "--target-week", WEEK, "--as-of", ff.iso(CAPTURED),
                              "--mode", "RecordedBySystem", *self.args())
        self.assertEqual((code, recorded["bundle"]), (0, bundle["bundle"]))
        self.assertIsNone(wr.select(self.ledger, self.store, "2029-12-28", ff.iso(CAPTURED), "PubliclyAvailableAtTime"))

    def test_disjoint_partial_captures_select_the_requested_series(self):
        first = wr.capture(self.page, self.ledger, self.store, (2, 4))
        second = wr.capture(self.page, self.ledger, self.store, (5, 6))
        chosen = wr.select(self.ledger, self.store, WEEK, ff.iso(CAPTURED), "RecordedBySystem",
                           series="PET.WGTSTP31.W")
        self.assertEqual(chosen["bundle"], second["bundle"])
        self.assertNotEqual(chosen["bundle"], first["bundle"])
        self.assertIsNone(wr.select(self.ledger, self.store, WEEK, ff.iso(CAPTURED), "RecordedBySystem", series="unknown"))
        code, result = main("as-of", "--target-week", WEEK, "--as-of", ff.iso(CAPTURED),
                            "--mode", "RecordedBySystem", "--series", "PET.WGTSTP31.W", *self.args())
        self.assertEqual((code, len(result["rows"])), (0, 1))

    def test_changed_payload_for_same_edition_cannot_be_hidden_by_cutoff(self):
        original = wr.capture(self.page, self.ledger, self.store)
        key = next(key for key in self.bodies if key.endswith("table2.csv"))
        self.bodies[key] = self.bodies[key].replace(b",93,", b",94,")
        with mock.patch.object(ff, "now", return_value=CAPTURED + dt.timedelta(days=1)):
            wr.capture(self.page, self.ledger, self.store)
        with self.assertRaises(ff.Refused) as caught:
            wr.select(self.ledger, self.store, WEEK, original["captured_utc"], "RecordedBySystem")
        self.assertEqual(caught.exception.kw["subcase"], "release_ambiguous")

    def test_reparsing_raw_evidence_detects_forged_normalized_values_and_missing_payload(self):
        bundle = wr.capture(self.page, self.ledger, self.store)
        original = dict(bundle)
        original.pop("bundle")
        changed = json.loads(json.dumps(original))
        changed["rows"][0]["value"] = "1"
        locator = wr.put(ff.canonical(changed), self.store)
        index = Path(self.ledger, wr.INDEX)
        entry = json.loads(index.read_text())
        entry.update(bundle_blake3=locator["blake3"], bytes=locator["bytes"])
        index.write_text(json.dumps(entry) + "\n")
        with self.assertRaises(ff.Refused) as caught:
            wr.releases(self.ledger, self.store)
        self.assertEqual(caught.exception.code, 505)
        # Restore the authentic manifest, then lose one raw payload.
        entry.update(bundle_blake3=bundle["bundle"]["blake3"], bytes=bundle["bundle"]["bytes"])
        index.write_text(json.dumps(entry) + "\n")
        Path(self.store, bundle["evidence"]["payloads"][0]["blake3"][7:]).unlink()
        with self.assertRaises(ff.Refused):
            wr.releases(self.ledger, self.store)

    def test_redirect_partial_response_and_undeclared_budget_do_not_publish(self):
        def redirected(request, **kwargs):
            result = response(request, self.bodies)
            result.url = "https://example.org/current.csv"
            return result
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=redirected):
            with self.assertRaises(ff.Refused):
                wr.capture(self.page, self.ledger, self.store)
        self.assertFalse(Path(self.ledger, wr.INDEX).exists())
        def partial(request, **kwargs):
            result = response(request, self.bodies)
            result.headers["Content-Length"] = str(len(result.data) + 1)
            return result
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=partial):
            with self.assertRaises(ff.Refused):
                wr.capture(self.page, self.ledger, self.store)
        code, result = main("fetch", "--release-url", self.page, "--ledger", self.ledger, "--store", self.store)
        self.assertEqual((code, result["code"]), (2, 919))
        self.assertFalse(Path(self.ledger, wr.INDEX).exists())


if __name__ == "__main__":
    unittest.main()

