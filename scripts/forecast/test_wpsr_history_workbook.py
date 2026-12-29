#!/usr/bin/env python3
"""RC-07: the weekly history workbook as a model input, and every planted fault it must refuse.

The workbooks are real XLS bytes, written here cell by cell. Only the HTTP transport and the clock are replaced.
"""
import copy
import datetime as dt
import io
import json
from pathlib import Path
import struct
import unittest
from unittest import mock
import zipfile

import forl_forecast as ff
import test_wk0_rounds as round_test
import test_wpsr_release_host as host_test
import wk0_registrations as wk
import wk0_rounds as rounds
import wpsr_history_workbook as wb
import wpsr_release_host as host
import wpsr_releases as wr

LAST = dt.date.fromisoformat(host_test.WEEK)
WEEKS = [LAST - dt.timedelta(days=7 * back) for back in range(379, -1, -1)]
NAMES = ("East Coast", "Midwest", "Gulf Coast", "Rocky Mountain", "West Coast")


def record(kind, body):
    return struct.pack("<HH", kind, len(body)) + body


def xls(sheets):
    """A BIFF8 workbook: {name: {(row, column): text, number or date}}."""
    start = lambda kind: record(0x809, struct.pack("<HHHHII", 0x600, kind, 0, 1997, 0, 6))  # noqa: E731
    styles = b"".join(record(0xE0, struct.pack("<HHHBBBBIiH", 0, form, 0, 0, 0, 0, 0, 0, 0, 0)) for form in (0, 14))
    bodies = {}
    for name, cells in sheets.items():
        rows = []
        for (r, c), value in sorted(cells.items()):
            if isinstance(value, str):
                rows.append(record(0x204, struct.pack("<HHHHB", r, c, 0, len(value), 0) + value.encode("latin-1")))
            elif isinstance(value, dt.date):
                rows.append(record(0x203, struct.pack("<HHHd", r, c, 1, (value - dt.date(1899, 12, 30)).days)))
            else:
                rows.append(record(0x203, struct.pack("<HHHd", r, c, 0, float(value))))
        bodies[name] = start(0x10) + b"".join(rows) + record(0x0A, b"")
    head = start(5) + record(0x42, struct.pack("<H", 1200)) + record(0x22, struct.pack("<H", 0)) + styles
    size = len(head) + sum(4 + 8 + len(name) for name in bodies) + 4
    table = b""
    for name, body in bodies.items():
        table += record(0x85, struct.pack("<iBBBB", size, 0, 0, len(name), 0) + name.encode("latin-1"))
        size += len(body)
    return head + table + record(0x0A, b"") + b"".join(bodies.values())


def value(number, padd, week):
    """The last week equals the release tables of test_wpsr_releases; the others only have to be told apart."""
    if week == LAST:
        return 90 + padd if number == 2 else (10 + padd) * 1000 + 123
    age = (LAST - week).days // 7
    return round(80 + padd + (age * 7 % 61) / 10, 1) if number == 2 else (10 + padd) * 1000 + number * 10 + age * 37 % 501


def cells(average=False, weeks=WEEKS):
    """The two sheets as EIA writes them: titles, source keys, headings, then one row a week."""
    out = {}
    for sheet, title in (("Data 2", "Data 2: Inputs and Utilization"), ("Data 6", "Data 6: Stocks")):
        page = {(0, 0): "Back to Contents", (0, 1): title, (1, 0): "Sourcekey", (2, 0): "Date"}
        page.update({(3 + r, 0): week for r, week in enumerate(weeks)})
        column = 1
        for number in (n for n in wr.TABLES if wb.SHEETS[n][0] == sheet):
            for padd in range(1, 6):
                _, _, quantity, unit, _ = wb.SHEETS[number]
                page[1, column] = wr.series(number, padd)[4:-2]
                page[2, column] = f"{'4-Week Avg' if average else 'Weekly'} {NAMES[padd - 1]} (PADD {padd}) {quantity}  {unit}"
                page.update({(3 + r, column): value(number, padd, week) for r, week in enumerate(weeks)})
                column += 1
        out[sheet] = page
    return out


def archive(sheets=None, member=wb.MEMBER, tables=None):
    stream = io.BytesIO(tables or host_test.legacy())
    with zipfile.ZipFile(stream, "a") as book:
        book.writestr(member, xls(sheets or cells()))
    return stream.getvalue()


def question(number, padd, **changes):
    q = copy.deepcopy(next(q for q in round_test.ORIGINAL if q["series"] == wr.series(number, padd)))
    q.update(input_format=wb.FORMAT, input_urls=[wb.URL], inputs_as_of=ff.iso(host_test.CAPTURED))
    return dict(q, **changes)


class HistoryWorkbook(host_test.ReleaseHost):
    """The host, the clock and the empty ledger of the release-host tests."""

    def capture(self, sheets=None, **more):
        self.host.files["wpsr_legacy.zip"] = archive(sheets, **more)
        code, bundle = self.run_main()
        self.assertEqual(code, 0, bundle)
        return bundle

    def read(self, q):
        q = wk.resolve_inputs(q, self.ledger, store=self.store)
        return q, wk.parse_source(q, wk.load_input(q["inputs"][0]["blake3"], self.store), store=self.store)

    def refuse(self, code, operation):
        with self.assertRaises(ff.Refused) as failure:
            operation()
        self.assertEqual(failure.exception.code, code, failure.exception.record())
        return failure.exception.record()

    def test_every_series_is_read_from_its_weekly_sheet(self):
        averages = {name + "0": page for name, page in cells(average=True).items()}
        self.capture({**cells(), **averages})
        for number, padd in ((2, 1), (2, 5), (4, 2), (5, 3), (6, 3)):
            _, series = self.read(question(number, padd))
            self.assertEqual([week for week, _ in series], WEEKS)
            self.assertEqual([float(v) for _, v in series], [value(number, padd, week) for week in WEEKS])

    def test_only_an_edition_recorded_by_the_cutoff_is_read(self):
        self.capture()
        early = question(2, 1, qid="early")
        early["inputs_as_of"] = ff.iso(host_test.CAPTURED - dt.timedelta(seconds=1))
        self.assertEqual(self.refuse(510, lambda: self.read(early))["subcase"], "vintage_not_observed")
        q, _ = self.read(question(2, 1))
        self.assertEqual(q["inputs"][0]["edition"]["target_week"], host_test.WEEK)
        self.assertTrue(wk.input_binding_matches(question(2, 1), q["inputs"]))
        # Without a cutoff the newest edition would slip in: the round has to name one.
        open_end = question(2, 1)
        del open_end["inputs_as_of"]
        self.refuse(902, lambda: self.read(open_end))

    def test_a_question_on_another_series_region_unit_or_address_is_refused(self):
        self.capture()
        for change in ({"series": "PET.WCRFPUS2.W"}, {"region": "PADD 2"}, {"unit": "thousand barrels"}, {"family": "F2"},
                       {"vintage_rule": "Latest"}, {"input_urls": ["https://www.eia.gov/x"]}):
            self.refuse(902, lambda: self.read(dict(question(2, 1), **change)))

    def test_planted_faults_of_the_workbook_are_refused(self):
        weeks = WEEKS[-70:]

        def swap(sheet, at, new):
            def change(pages):
                if new is None:
                    del pages[sheet][at]
                else:
                    pages[sheet][at] = new
            return change

        def drop_week(pages):
            """One Friday is missing: every later row moves up."""
            for r in range(40, 3 + len(weeks)):
                for c in range(0, 6):
                    old = pages["Data 2"].pop((r, c))
                    if r > 40:
                        pages["Data 2"][r - 1, c] = old

        heading = "Weekly East Coast (PADD 1) Percent Utilization of Refinery Operable Capacity (Percent)"
        faults = {
            "a four-week average below the same key": swap("Data 2", (2, 1), heading.replace("Weekly", "4-Week Avg")),
            "another region": swap("Data 2", (2, 1), heading.replace("PADD 1", "PADD 2")),
            "another unit": swap("Data 2", (2, 1), heading.replace("(Percent)", "(Thousand Barrels)")),
            "a source key twice": swap("Data 2", (1, 2), "W_NA_YUP_R10_PER"),
            "another title": swap("Data 6", (0, 1), "Data 6: Imports"),
            "a hole in the series": swap("Data 2", (60, 1), None),
            "a word instead of a number": swap("Data 2", (60, 1), "NA"),
            "a missing week": drop_week,
            "a Thursday": swap("Data 2", (60, 0), weeks[57] - dt.timedelta(days=1)),
            "a value finer than EIA publishes": swap("Data 6", (60, 1), 11123.4),
            "a negative stock": swap("Data 6", (60, 1), -5),
        }
        for name, fault in faults.items():
            pages = cells(weeks=weeks)
            fault(pages)
            with self.subTest(name), mock.patch.dict(wb._PARSED, clear=True):
                self.refuse(902, lambda: wb.table(archive(pages), host_test.WEEK))
        good = archive(cells(weeks=weeks))
        self.assertEqual(len(wb.table(good, host_test.WEEK)), 20)
        for name, bad, week in (("an edition of another week", good, "2030-01-11"),
                                ("no weekly history in the archive", archive(cells(weeks=weeks), member="psw10.xls"), host_test.WEEK),
                                ("no archive", b"not an archive", host_test.WEEK),
                                ("no sheet of stocks", archive({"Data 2": cells(weeks=weeks)["Data 2"]}), host_test.WEEK)):
            with self.subTest(name):
                self.refuse(902, lambda: wb.table(bad, week))

    def test_the_newest_week_must_equal_the_release_tables(self):
        pages = cells()
        pages["Data 6"][2 + len(WEEKS), 1] = 11124
        self.capture(pages)
        # The changed series is not the one that is asked for: the whole workbook is in doubt.
        record = self.refuse(510, lambda: self.read(question(2, 1)))
        self.assertIn("PET.WCESTP11.W", record["detail"])

    def test_altered_evidence_is_caught(self):
        self.capture()
        q, _ = self.read(question(4, 2))
        path = Path(self.store, q["inputs"][0]["blake3"][7:])
        path.chmod(0o644)
        path.write_bytes(path.read_bytes()[:-1] + b"x")
        self.refuse(505, lambda: self.read(question(4, 2)))
        self.refuse(505, lambda: wk.verify_input_vintage(q, self.ledger, self.store))

    def test_a_round_is_frozen_and_modelled_from_the_workbook_alone(self):
        self.capture()
        # The round rests on a policy that was registered beforehand, as in test_wk0_rounds.
        round_test.write_json(Path(self.ledger, "format.json"), {"ledger": "round-fixture"})
        body = ff.canonical(wk.prereg_doc(ff.iso(host_test.CAPTURED - dt.timedelta(days=9))))
        ff.write_once(wk.PreregLedger(self.ledger).body_path("x"), body)
        ff.append_line(str(Path(self.ledger, "preregistration", "proof.jsonl")), {"blake3": ff.b3(body)})
        template = []
        for number, padd in ((2, 3), (4, 2)):
            q = question(number, padd, qid=f"weekly-{number}-{padd}", target_week=host_test.WEEK,
                         horizon=round_test.horizon(LAST))
            template.append({k: v for k, v in q.items() if k != "inputs_as_of"})
        path = round_test.write_json(self.root / "template.json", {"questions": template})
        plan = round_test.write_json(self.root / "schedule.json", round_test.schedule_for(
            path, advance=14, cutoff=ff.iso(host_test.CAPTURED)))
        frozen = rounds.freeze_round(self.ledger, str(path), str(plan), self.store)
        questions = json.loads(Path(frozen["questions_path"]).read_bytes())["questions"]
        self.assertEqual({q["target_week"] for q in questions}, {"2030-01-18"})
        for q in questions:
            q = wk.resolve_inputs(q, self.ledger, store=self.store)
            wk.verify_input_vintage(q, self.ledger, self.store)
            models = wk.archived_models(q, self.store, (), (), {}, ledger=self.ledger)
            number, padd = wb.SERIES[q["series"]]
            self.assertEqual(float(models["Persistence"]["point"]), value(number, padd, LAST))
            self.assertEqual(models["Entrant"]["anchor_week"], host_test.WEEK)
            self.assertEqual(models["Entrant"]["horizon_weeks"], 2)
            # An input is never the outcome: that is the current week of a verified release.
            self.assertIsNone(wk.first_observed(q, ff.Ledger(self.ledger), self.store, ff.epoch("2031-01-01T00:00:00Z")))

    def test_a_question_cannot_be_frozen_with_a_wrong_address(self):
        q = question(2, 3, target_week=host_test.WEEK, horizon=round_test.horizon(LAST), input_urls=[host.BASE + "psw00.xlsx"])
        with self.assertRaises(ff.Refused) as failure:
            rounds.template_document(ff.canonical({"questions": [q]}))
        self.assertEqual(failure.exception.code, 902)


# Only this file's own tests run here; the release-host tests run in their own file.
for name in [n for n in dir(host_test.ReleaseHost) if n.startswith("test_")]:
    setattr(HistoryWorkbook, name, None)

if __name__ == "__main__":
    unittest.main()
