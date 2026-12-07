"""EIA real HTTP capture, vintages and WK0 consumer regression coverage.

The HTTP fixtures use API-v2 response shapes observed from EIA 2.1.14. The
end-to-end ledger uses BD-014's real local RFC-3161 responders and git repository.
"""
import contextlib
import copy
import datetime as dt
import io
import json
import os
from pathlib import Path
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import tempfile
from decimal import Decimal
import unittest
from unittest import mock
import urllib.parse
import urllib.request

import eia_vintages as eia
import forl_forecast as ff
import test_bd_014 as t14
import test_bd_015 as t15
import wk0_registrations as w

BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "10"]
SERIES = "W_NA_YUP_R30_PER"
URL = "https://api.eia.gov/v2/petroleum/pnp/wiup/data/?frequency=weekly&data%5B0%5D=value&offset=0&length=5000"
MONTHLY = "https://api.eia.gov/v2/petroleum/pnp/inpt/data/?frequency=monthly&data%5B0%5D=value"
IMPORTS = "https://api.eia.gov/v2/crude-oil-imports/data/?frequency=monthly&data%5B0%5D=quantity"


def petroleum(period, value, **extra):
    return {"period": period, "duoarea": "R30", "product": "(NA)", "process": "YUP",
            "series": SERIES, "value": value, "units": "%", **extra}


def payload(rows, frequency="weekly"):
    return json.dumps({"response": {"total": str(len(rows)), "frequency": frequency,
                                   "dateFormat": "YYYY-MM-DD" if frequency == "weekly" else "YYYY-MM", "data": rows},
                       "apiVersion": "2.1.14"}).encode()


def call(*args):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = eia.main([*args, *BUDGET])
    return code, json.loads(output.getvalue())


def setUpModule():
    t14.setUpModule()


def tearDownModule():
    t14.tearDownModule()


class ApiParsing(unittest.TestCase):
    def test_weekly_monthly_imports_preserve_meaning(self):
        row = eia.parse_payload(payload([petroleum("2026-11-20", "96.0")]), URL, "SRC:EIA-03")["rows"][0]
        self.assertEqual((row["value"], row["unit"]), ("96.0", "%"))
        monthly = eia.parse_payload(payload([petroleum("2026-09", "123", units="MBBL/D")], "monthly"),
                                    MONTHLY, "SRC:EIA-04")["rows"][0]
        self.assertEqual(monthly["observation_kind"], "PeriodAverageDailyRate")
        imported = {"period": "2026-09", "originId": "CTY_CA", "originType": "CTY",
                    "destinationId": "001", "destinationType": "PP", "gradeId": "HEV",
                    "quantity": "1000", "quantity-units": "thousand barrels"}
        row = eia.parse_payload(payload([imported], "monthly"), IMPORTS, "SRC:EIA-09")["rows"][0]
        self.assertEqual(row["dimensions"]["destinationId"], "001")
        self.assertEqual(row["observation_kind"], "ImportedReceiptsByCustomsMonth")
        self.assertEqual(row["value"], "1000")

    def test_weekly_selector_is_bound_to_forecast_identity_and_units(self):
        q = t15.question(input_urls=[URL], eia_series=SERIES, eia_units="%")
        data = payload([petroleum("2026-11-20", "96.0")])
        self.assertEqual(str(eia.weekly_series(data, q)[0][1]), "96.0")
        for change in ({"series": "PET.OTHER.W"}, {"unit": "thousand barrels"}, {"eia_units": "MBBL"}):
            with self.assertRaises(ff.Refused):
                eia.weekly_series(data, dict(q, **change))

    def test_indexed_and_repeated_facets_form_a_union(self):
        rows = [petroleum("2026-11-20", "90", duoarea="R10", series="A"),
                petroleum("2026-11-20", "91", duoarea="R20", series="B")]
        for keys in [("facets[duoarea][]", "facets[duoarea][]"),
                     ("facets[duoarea][0]", "facets[duoarea][1]")]:
            url = URL + "&" + urllib.parse.urlencode([(keys[0], "R10"), (keys[1], "R20")])
            self.assertEqual(len(eia.parse_payload(payload(rows), url, "SRC:EIA-03")["rows"]), 2)

    def test_query_date_bounds_cover_calendar_prefixes_and_reject_wrong_periods(self):
        data = payload([petroleum("2026-11-20", "90"), petroleum("2026-11-27", "91")])
        for bounds in ("start=2026&end=2026", "start=2026-11&end=2026-11",
                       "start=2026-11-20&end=2026-11-27"):
            self.assertEqual(len(eia.parse_payload(data, URL + "&" + bounds, "SRC:EIA-03")["rows"]), 2)
        monthly = payload([petroleum("2026-01", "90"), petroleum("2026-12", "91")], "monthly")
        self.assertEqual(len(eia.parse_payload(monthly, MONTHLY + "&start=2026&end=2026", "SRC:EIA-04")["rows"]), 2)
        for bounds in ("start=2026-11-21", "end=2026-11-26", "start=2026-13", "end=2026-11-31",
                       "start=2026-12&end=2026-11", "start=2026&start=2027"):
            with self.subTest(bounds=bounds), self.assertRaises(ff.Refused) as caught:
                eia.parse_payload(data, URL + "&" + bounds, "SRC:EIA-03")
            self.assertEqual(caught.exception.code, 902)

    def test_incomplete_duplicate_schema_or_wrong_source_refuses(self):
        valid = json.loads(payload([petroleum("2026-11-20", "96.0")]))
        variants = []
        changed = copy.deepcopy(valid)
        changed["response"]["total"] = "5001"
        variants.append(changed)
        changed = copy.deepcopy(valid)
        changed["response"]["data"] *= 2
        changed["response"]["total"] = "2"
        variants.append(changed)
        changed = copy.deepcopy(valid)
        changed["response"]["data"][0]["value"] = 96.0
        variants.append(changed)
        changed = copy.deepcopy(valid)
        del changed["response"]["data"][0]["series"]
        variants.append(changed)
        for changed in variants:
            with self.assertRaises(ff.Refused) as caught:
                eia.parse_payload(json.dumps(changed).encode(), URL, "SRC:EIA-03")
            self.assertEqual(caught.exception.code, 902)
        with self.assertRaises(ff.Refused):
            eia.query(URL.replace("/pnp/wiup/", "/pri/spt/"), "SRC:EIA-03")
        with self.assertRaises(ff.Refused):
            eia.query(MONTHLY.replace("/pnp/inpt/", "/pri/spt/"), "SRC:EIA-04")


class HttpCapture(unittest.TestCase):
    def setUp(self):
        owner = self
        self.data = payload([petroleum("2026-11-20", "96.0")])
        self.http_error = False
        self.seen_key = False

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                owner.seen_key = "test-private-api-key" in self.path
                if owner.http_error:
                    self.send_error(503)
                    return
                self.send_response(200)
                self.send_header("Content-Length", str(len(owner.data)))
                self.end_headers()
                self.wfile.write(owner.data)

            def log_message(self, *args):
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        original = urllib.request.urlopen

        def local(request, **kwargs):
            url = urllib.parse.urlsplit(request.full_url)
            if url.netloc != "api.eia.gov":
                return original(request, **kwargs)
            mapped = f"http://127.0.0.1:{self.server.server_address[1]}{url.path}?{url.query}"
            return original(urllib.request.Request(mapped, headers=dict(request.headers)), **kwargs)

        self.patch = mock.patch.object(eia.urllib.request, "urlopen", side_effect=local)
        self.patch.start()
        self.addCleanup(self.patch.stop)
        env = mock.patch.dict(os.environ, {"EIA_API_KEY": "test-private-api-key"})
        env.start()
        self.addCleanup(env.stop)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")

    def args(self, source="SRC:EIA-03", url=URL):
        return ["--source-id", source, "--url", url, "--ledger", self.ledger, "--store", self.store]

    def test_fetch_and_asof_keep_revisions_without_backdating(self):
        self.data = payload([petroleum("2026-01-30", "96.0")])
        april = dt.datetime(2026, 4, 30, 15, tzinfo=dt.timezone.utc)
        june = april + dt.timedelta(days=60)
        with mock.patch.object(ff, "now", return_value=april):
            first = call("fetch", *self.args())
        self.assertEqual(first[0], 0, first)
        self.data = payload([petroleum("2026-01-30", "80.5")])
        with mock.patch.object(ff, "now", return_value=june):
            second = call("fetch", *self.args())
        cutoff = ff.iso(april + dt.timedelta(days=10))
        code, old = call("as-of", *self.args(), "--as-of", cutoff)
        self.assertEqual((code, old["rows"][0]["value"]), (0, "96.0"))
        self.assertEqual(old["archive"]["blake3"], first[1]["blake3"])
        self.assertNotEqual(first[1]["blake3"], second[1]["blake3"])
        early = call("as-of", *self.args(), "--as-of", ff.iso(april - dt.timedelta(seconds=1)))
        self.assertEqual((early[0], early[1]["code"]), (3, 510))
        with open(Path(self.store) / first[1]["blake3"][7:], "ab") as fh:
            fh.write(b"tamper")
        self.assertEqual(call("as-of", *self.args(), "--as-of", cutoff)[0], 8)

    def test_history_tracks_observed_revisions_absence_and_return(self):
        period = "2026-01-30"
        args = [*self.args(), "--period", period, "--series", SERIES, "--facet", "duoarea", "R30"]
        start = dt.datetime(2026, 4, 30, 15, tzinfo=dt.timezone.utc)
        captures = []
        for day, values in enumerate([["90"], ["90.00"], ["91"], ["NA"], [], ["95"]]):
            rows = [petroleum(period, v) for v in values]
            rows.append(petroleum(period, str(day), series="OTHER", duoarea="R10"))
            self.data = payload(rows)
            with mock.patch.object(ff, "now", return_value=start + dt.timedelta(days=day)):
                status, receipt = call("fetch", *self.args())
            self.assertEqual(status, 0, receipt)
            captures.append(receipt)

        status, early = call("history", *args, "--as-of", captures[1]["utc"])
        self.assertEqual(status, 0, early)
        self.assertEqual(early["captures_considered"], 2)
        self.assertEqual([r["change"] for r in early["changes"]], ["Appeared"])
        status, result = call("history", *args, "--as-of", captures[-1]["utc"])
        self.assertEqual(status, 0, result)
        changes = result["changes"]
        self.assertEqual([r["change"] for r in changes],
                         ["Appeared", "Revised", "Revised", "Disappeared", "Appeared"])
        self.assertEqual(changes[1]["before"]["value"], "90.00")
        self.assertEqual(changes[1]["previous_capture"]["blake3"], captures[1]["blake3"])
        self.assertEqual(changes[1]["capture"]["blake3"], captures[2]["blake3"])
        self.assertIsNone(changes[2]["after"]["value"])
        self.assertIsNone(changes[3]["after"])
        self.assertEqual(changes[-1]["after"]["value"], "95")

        # The latest snapshot remains intact; history must still authenticate earlier ones.
        with open(Path(self.store) / captures[0]["blake3"][7:], "ab") as fh:
            fh.write(b"tamper")
        self.assertEqual(call("as-of", *args, "--as-of", captures[-1]["utc"])[0], 0)
        self.assertEqual(call("history", *args, "--as-of", captures[-1]["utc"])[0], 8)

    def test_import_mix_reconciles_country_and_grade_shares_at_each_capture(self):
        args = self.args("SRC:EIA-09", IMPORTS)
        select = ["--period", "2024-01", "--facet", "destinationType", "RP", "--facet", "destinationId", "RP_3"]

        def row(typ, origin, grade, quantity, destination="RP_3"):
            return {"period": "2024-01", "originType": typ, "originId": origin, "gradeId": grade,
                    "destinationType": "RP", "destinationId": destination, "quantity": quantity,
                    "quantity-units": "thousand barrels"}

        rows = [row("CTY", "CTY_CA", "HSO", "80.25"), row("CTY", "CTY_CA", "MED", "11.75"),
                row("CTY", "CTY_MX", "HSO", "8"), row("WORLD", "WORLD", "HSO", "88.25"),
                row("WORLD", "WORLD", "MED", "11.75"), row("OPN", "OPEC", "HSO", "70"),
                row("WORLD", "WORLD", "MED", "123", "RP_1")]
        first = dt.datetime(2024, 4, 1, tzinfo=dt.timezone.utc)

        def capture(day):
            self.data = payload(rows, "monthly")
            with mock.patch.object(ff, "now", return_value=first + dt.timedelta(days=day)):
                code, receipt = call("fetch", *args)
            self.assertEqual(code, 0, receipt)
            return receipt

        capture(0)
        rows[0]["quantity"], rows[3]["quantity"] = "90.25", "98.25"
        second = capture(1)
        code, result = call("import-mix", *args, *select, "--as-of", ff.iso(first))
        self.assertEqual(code, 0, result)
        self.assertEqual(result["total_reported_quantity"], "100")
        self.assertEqual(result["countries"], [{"originId": "CTY_CA", "quantity": "92", "share": "23/25"},
                                               {"originId": "CTY_MX", "quantity": "8", "share": "2/25"}])
        self.assertEqual(result["grades"][0]["share"], "353/400")
        self.assertEqual(result["grades_without_world_row"], ["HSW", "LSO", "LSW"])
        self.assertEqual(result["archive"]["utc"], ff.iso(first))
        self.assertEqual(call("import-mix", *args, *select, "--as-of", second["utc"])[1]["total_reported_quantity"], "110")
        early = call("import-mix", *args, *select, "--as-of", ff.iso(first - dt.timedelta(seconds=1)))
        self.assertEqual((early[0], early[1]["code"]), (3, 510))
        for extra in ("&facets[gradeId][]=HSO", "&facets[originId][]=CTY_CA", "&facets[originType][]=CTY"):
            code, out = call("import-mix", *self.args("SRC:EIA-09", IMPORTS + extra), *select, "--as-of", ff.iso(first))
            self.assertEqual((code, out["code"]), (5, 902), out)
        for day, (value, expected) in enumerate(((None, 506), ("90.26", 902), ("-1", 902)), start=2):
            rows[0]["quantity"] = value
            receipt = capture(day)
            code, result = call("import-mix", *args, *select, "--as-of", receipt["utc"])
            self.assertEqual((code, result["code"]), (5, expected), result)

    def test_import_shift_uses_one_vintage_and_adjusts_for_calendar_days(self):
        args = self.args("SRC:EIA-09", IMPORTS)
        pick = ["--period", "2024-02", "--compare-period", "2024-01", "--facet", "destinationType", "RP",
                "--facet", "destinationId", "RP_3"]

        def row(period, typ, origin, grade, value):
            return {"period": period, "originType": typ, "originId": origin, "gradeId": grade,
                    "destinationType": "RP", "destinationId": "RP_3", "quantity": value,
                    "quantity-units": "thousand barrels"}

        rows = [row("2024-01", "CTY", "CTY_CA", "LSW", "310"), row("2024-01", "WORLD", "WORLD", "LSW", "310"),
                row("2024-02", "CTY", "CTY_CA", "LSW", "116"), row("2024-02", "WORLD", "WORLD", "LSW", "116"),
                row("2024-02", "CTY", "CTY_MX", "HSO", "174"), row("2024-02", "WORLD", "WORLD", "HSO", "174")]
        self.data = payload(rows, "monthly")
        code, receipt = call("fetch", *args)
        self.assertEqual(code, 0, receipt)
        code, result = call("import-mix", *args, *pick, "--as-of", receipt["utc"])
        self.assertEqual(code, 0, result)
        change = result["change"]
        self.assertEqual((change["reported_quantity_change"], change["before_days"], change["after_days"],
                          change["average_daily_rate_change"]), ("-20", 31, 29, "0"))
        ca, mx = change["countries"]
        self.assertEqual((ca["before_quantity"], ca["after_quantity"], ca["share_change_percentage_points"]),
                         ("310", "116", "-60"))
        self.assertEqual((mx["before_quantity"], mx["after_quantity"], mx["share_change_percentage_points"]),
                         (None, "174", "60"))
        self.assertIsNone(change["country_grades"][1]["share_of_grade_change_percentage_points"])
        hso, lsw = change["grades"]
        self.assertEqual((hso["share_change_percentage_points"], lsw["share_change_percentage_points"]), ("60", "-60"))
        self.assertEqual(result["archive"]["blake3"], receipt["blake3"])
        # A zero published total has no composition; preserve volume changes while withholding share changes.
        rows[0]["quantity"] = rows[1]["quantity"] = "0"
        instant = ff.now() + dt.timedelta(seconds=5)
        self.data = payload(rows, "monthly")
        with mock.patch.object(ff, "now", return_value=instant):
            code, receipt = call("fetch", *args)
            self.assertEqual(code, 0, receipt)
            code, result = call("import-mix", *args, *pick, "--as-of", receipt["utc"])
        self.assertEqual(code, 0, result)
        self.assertTrue(all(row["share_change_percentage_points"] is None for row in result["change"]["countries"]))
        self.assertEqual(result["change"]["reported_quantity_change"], "290")

    def test_country_grade_substitution_is_visible_with_unchanged_marginals(self):
        args = self.args("SRC:EIA-09", IMPORTS)
        rows = []
        for month, amounts in [("2024-01", (75, 25, 25, 75)), ("2024-02", (25, 75, 75, 25))]:
            source = [("CTY", "CTY_CA", "HSO"), ("CTY", "CTY_CA", "MED"),
                      ("CTY", "CTY_MX", "HSO"), ("CTY", "CTY_MX", "MED"),
                      ("WORLD", "WORLD", "HSO"), ("WORLD", "WORLD", "MED")]
            for (typ, origin, grade), quantity in zip(source, (*amounts, 100, 100)):
                rows.append({"period": month, "originType": typ, "originId": origin, "gradeId": grade,
                             "destinationType": "RP", "destinationId": "RP_3", "quantity": str(quantity),
                             "quantity-units": "thousand barrels"})
        self.data = payload(rows, "monthly")
        code, receipt = call("fetch", *args)
        self.assertEqual(code, 0, receipt)
        code, result = call("import-mix", *args, "--as-of", receipt["utc"], "--period", "2024-02",
                            "--compare-period", "2024-01", "--facet", "destinationType", "RP",
                            "--facet", "destinationId", "RP_3")
        self.assertEqual(code, 0, result)
        self.assertEqual(result["country_grades"][0], {"originId": "CTY_CA", "gradeId": "HSO", "quantity": "25",
                         "share_of_destination": "1/8", "share_of_grade": "1/4", "share_of_origin": "1/4"})
        change = result["change"]
        self.assertTrue(all(row["share_change_percentage_points"] == "0" for row in change["countries"] + change["grades"]))
        cell = change["country_grades"][0]
        self.assertEqual((cell["originId"], cell["gradeId"], cell["reported_quantity_change"],
                          cell["share_change_percentage_points"], cell["share_of_grade_change_percentage_points"]),
                         ("CTY_CA", "HSO", "-50", "-25", "-50"))

    def test_history_keeps_each_import_origin_and_grade_separate(self):
        period = "2026-09"
        args = self.args("SRC:EIA-09", IMPORTS)
        base = {"period": period, "originId": "CTY_CA", "originType": "CTY",
                "destinationId": "001", "destinationType": "PP", "gradeId": "HEV",
                "quantity": "100", "quantity-units": "thousand barrels"}
        stamp = dt.datetime(2026, 11, 1, tzinfo=dt.timezone.utc)
        for day, value in enumerate(["40", "45"]):
            rows = [dict(base, gradeId="LIGHT", quantity=value), base]
            self.data = payload(rows, "monthly")
            with mock.patch.object(ff, "now", return_value=stamp + dt.timedelta(days=day)):
                status, receipt = call("fetch", *args)
            self.assertEqual(status, 0, receipt)
        status, result = call("history", *args, "--as-of", receipt["utc"], "--period", period)
        self.assertEqual(status, 0, result)
        changes = result["changes"]
        self.assertEqual([(r["dimensions"]["gradeId"], r["change"]) for r in changes],
                         [("HEV", "Appeared"), ("LIGHT", "Appeared"), ("LIGHT", "Revised")])
        self.assertEqual(changes[-1]["before"]["value"], "40")
        self.assertEqual(changes[-1]["after"]["value"], "45")

    def test_secret_failures_and_incomplete_fetch_do_not_enter_index(self):
        self.http_error = True
        code, out = call("fetch", *self.args())
        self.assertEqual((code, out["code"]), (5, 506))
        self.assertNotIn("test-private-api-key", json.dumps(out))
        self.http_error = False
        self.data = self.data[:-1] + b',"request":{"api_key":"test-private-api-key"}}'
        self.assertEqual(call("fetch", *self.args())[0], 5)
        self.data = json.dumps({"response": {"total": "8", "frequency": "weekly",
                                            "data": [petroleum("2026-11-20", "96.0")]}}).encode()
        self.assertEqual(call("fetch", *self.args())[0], 5)
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())

    def test_unicode_escaped_credentials_are_withheld_before_archival(self):
        secret = "test-private-api-key"
        self.data = payload([petroleum("2026-11-20", "96.0", note=secret)])
        self.data = self.data.replace(secret.encode(), b"\\u0074est-private-api-key")
        code, out = call("fetch", *self.args())
        self.assertEqual((code, out["code"]), (5, 902))
        self.assertNotIn(secret, json.dumps(out))
        self.assertFalse(Path(self.ledger, "inputs.jsonl").exists())
        self.assertFalse(Path(self.store).exists())

    def test_asof_requires_observed_capture_metadata_and_installed_parser(self):
        code, receipt = call("fetch", *self.args())
        self.assertEqual(code, 0, receipt)
        cutoff = ff.iso(ff.now())
        for field, value, expected in (("payload_kind", "ReconstructedLatest", 510),
                                       ("availability_basis", "PublisherTimestamp", 510),
                                       ("parser", "unrecognized@1", 902)):
            with self.subTest(field=field):
                ledger = self.root / field
                ledger.mkdir()
                changed = dict(receipt, **{field: value})
                ff.append_line(str(ledger / "inputs.jsonl"), changed)
                with self.assertRaises(ff.Refused) as caught:
                    eia.as_of(URL, "SRC:EIA-03", str(ledger), self.store, cutoff)
                self.assertEqual(caught.exception.code, expected)
        # An incompatible later parser does not invalidate a genuine earlier capture.
        later = dict(receipt, utc=ff.iso(ff.now() + dt.timedelta(days=1)), parser="unrecognized@2")
        ff.append_line(os.path.join(self.ledger, "inputs.jsonl"), later)
        self.assertEqual(eia.as_of(URL, "SRC:EIA-03", self.ledger, self.store, cutoff)["archive"], receipt)

    def test_monthly_asof_cli_exposes_receipts_and_daily_rates(self):
        rows = [{"period": "2026-09", "originId": "CTY_CA", "originType": "CTY", "destinationId": "PP_3",
                 "destinationType": "PP", "gradeId": "HEV", "quantity": "1234", "quantity-units": "thousand barrels"}]
        self.data = payload(rows, "monthly")
        self.assertEqual(call("fetch", *self.args("SRC:EIA-09", IMPORTS))[0], 0)
        code, out = call("as-of", *self.args("SRC:EIA-09", IMPORTS), "--as-of", ff.iso(ff.now()),
                         "--period", "2026-09", "--facet", "originId", "CTY_CA")
        self.assertEqual(code, 0, out)
        self.assertEqual(out["rows"][0]["observation_kind"], "ImportedReceiptsByCustomsMonth")

    def test_wk0_default_build_register_replay_and_first_observed_score(self):
        c = t15.Case()
        c.preregister()
        now = ff.now()
        anchor = now.date() - dt.timedelta(days=(now.weekday() - 4) % 7)
        target = anchor + dt.timedelta(days=14)
        rows = [petroleum((anchor - dt.timedelta(weeks=i)).isoformat(), str(90 + i % 5)) for i in range(300)]
        self.data = payload(rows)
        q = t15.question(input_urls=[URL], input_format=eia.FORMAT, eia_series=SERIES, eia_units="%",
                          decimals=1, target_week=target.isoformat(),
                          horizon={"start": ff.iso(dt.datetime.combine(target - dt.timedelta(days=6), dt.time(), dt.timezone.utc)),
                                   "end": ff.iso(dt.datetime.combine(target + dt.timedelta(days=1), dt.time(), dt.timezone.utc))})
        qpath = Path(c.ledger, "questions.json")
        qpath.write_text(json.dumps({"inputs": [{"url": URL, "source_id": "SRC:EIA-03", "format": eia.FORMAT}],
                                    "questions": [q]}))
        args = ["--ledger", c.ledger, "--store", self.store, "--questions", str(qpath)]
        code, captured = t15.wcli("fetch", *args)
        self.assertEqual(code, 0, captured)
        self.assertTrue(self.seen_key)
        for _ in range(2):
            code, built = t15.wcli("build", *args)
            self.assertEqual((code, len(built.get("built", []))), (0, 1), built)
        with mock.patch.object(w, "TSAS", ("local-a", "local-b")):
            code, registered = t15.wcli("register", *args)
        self.assertEqual(code, 0, registered)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay.get("replayed")), (0, 3), replay)
        # Select the one admitted entrant independent of register's summary format.
        ledger = ff.Ledger(c.ledger)
        for entry in ledger.entries():
            c.e.publish(entry["id"])
            code, admitted = t14.cli(c.ledger, "admit", entry["id"])
            self.assertEqual(code, 0, admitted)
        rid = next(entry["id"] for entry in ledger.entries() if json.loads(ff.read_bytes(ledger.body_path(entry["id"])))["author"] == w.ENTRANT)
        observed_at = dt.datetime.combine(target + dt.timedelta(days=6), dt.time(16), dt.timezone.utc)
        self.data = payload([*rows, petroleum(target.isoformat(), "97.0")])
        with mock.patch.object(ff, "now", return_value=observed_at):
            self.assertEqual(t15.wcli("fetch", *args)[0], 0)
        self.data = payload([*rows, petroleum(target.isoformat(), "80.0")])
        with mock.patch.object(ff, "now", return_value=observed_at + dt.timedelta(days=1)):
            self.assertEqual(t15.wcli("fetch", *args)[0], 0)
        with mock.patch.object(ff, "now", return_value=observed_at + dt.timedelta(days=2)):
            code, scored = t15.wcli("score-observed", *args, "--registration", rid,
                                    "--as-of", ff.iso(ff.now()))
        self.assertEqual(code, 0, scored)
        self.assertEqual(Decimal(scored["observed"]), Decimal("97"))
        self.assertEqual(t15.wcli("replay", *args)[0], 0)
        contents = Path(c.ledger, "inputs.jsonl").read_text()
        self.assertNotIn("test-private-api-key", contents)
        for blob in Path(self.store).iterdir():
            self.assertNotIn(b"test-private-api-key", blob.read_bytes())


if __name__ == "__main__":
    unittest.main()
