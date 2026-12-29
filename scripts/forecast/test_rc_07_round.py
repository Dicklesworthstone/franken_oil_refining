#!/usr/bin/env python3
"""RC-07: one standing round from the stamped rule to its score, and the faults that must not slip through.

Real parts: the ledger, git with a bare origin, two RFC 3161 authorities (openssl) on this machine, the XLS and CSV
bytes. Replaced: EIA's host, and the clock once the outcome is out. The tokens carry the machine's own time, so the
weeks are counted from today.
"""
import argparse
import contextlib
import copy
import datetime as dt
import io
import json
import math
import os
from pathlib import Path
import resource
import unittest
from unittest import mock

import forl_forecast as ff
import standing_claim as claim
import standing_claim_power as power
import standing_round as standing
import test_bd_014 as t14
import test_bd_015 as t15
import test_wpsr_history_workbook as history_test
import test_wpsr_release_host as host_test
import wk0_registrations as wk
import wk0_rounds as rounds
import wpsr_release_host as host

DAY = dt.timedelta(days=1)
STANDING = Path(wk.LEDGER, "standing")
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "20"]


def setUpModule():
    t14.setUpModule()


def tearDownModule():
    t14.tearDownModule()


def stored(name):
    return json.loads((STANDING / name).read_bytes())


class CalendarAndQuestions(unittest.TestCase):
    def test_releases_by_eias_schedule(self):
        calendar = stored("calendar.json")
        for week, release in (("2027-01-08", "2027-01-13T15:30:00Z"), ("2027-01-15", "2027-01-21T17:00:00Z"),
                              ("2027-03-12", "2027-03-17T14:30:00Z"), ("2027-05-28", "2027-06-03T16:00:00Z"),
                              ("2026-12-11", "2026-12-16T15:30:00Z")):
            self.assertEqual(standing.utc(standing.release_of(calendar, dt.date.fromisoformat(week))), release)
        for week, code in (("2028-01-21", 506), ("2027-01-07", 902)):
            with self.assertRaises(ff.Refused) as refusal:
                standing.release_of(calendar, dt.date.fromisoformat(week))
            self.assertEqual(refusal.exception.code, code)

    def test_the_template_is_round_1_with_another_source_and_another_model(self):
        first = json.loads(Path(wk.LEDGER, "questions.json").read_bytes())
        template = stored("template.json")
        self.assertEqual(standing.template(first), template)
        old = {q["series"]: q for q in first["questions"]}
        self.assertEqual(len(template["questions"]), 11)
        for q in template["questions"]:
            before = old[q["series"]]
            changed = {key for key in {*q, *before} if q.get(key) != before.get(key)}
            self.assertLessEqual(changed, {"qid", "inputs", "input_urls", "input_format", "cutoff_pinned_utc",
                                           "entrant"})
            self.assertNotEqual(q["qid"], before["qid"])

    def test_every_week_of_the_calendar_makes_a_valid_schedule(self):
        template, calendar = stored("template.json"), stored("calendar.json")
        week, seen = dt.date(2027, 1, 8), 0
        while week.isoformat() <= calendar["last_week"]:
            plan = standing.schedule(template, "blake3:" + "0" * 64, calendar, week, "2026-12-28T00:00:00Z")
            declared = rounds.schedule_document(json.dumps(plan).encode())
            made = rounds.generate(template, declared, "2026-12-28T00:00:00Z", "blake3:" + "1" * 64,
                                   json.loads(Path(wk.LEDGER, "preregistration", "preregistration.json").read_bytes()))
            self.assertEqual({q["target_week"] for q in made["questions"]}, {week.isoformat()})
            seen += 1
            week += standing.WEEK
        self.assertEqual(seen, 54)


class Digest(unittest.TestCase):
    def test_the_same_bytes_are_digested_once_and_other_bytes_never_share_a_digest(self):
        first, second = b"RC-07 one", b"RC-07 two"
        with mock.patch.object(ff.fa, "b3_bytes", wraps=ff.fa.b3_bytes) as asked:
            told = [ff.b3(first), ff.b3(second), ff.b3(bytes(bytearray(first))), ff.b3(second)]
        self.assertEqual(asked.call_count, 2)
        self.assertEqual(told, [*["blake3:" + ff.fa.b3_bytes(data) for data in (first, second)]] * 2)


class Round(unittest.TestCase):
    def setUp(self):
        self.case = t15.Case(tsas=("local-a", "local-b"))
        self.ledger, self.store = self.case.ledger, str(Path(self.case.e.d, "store"))
        self.today = ff.now()
        local = self.today.astimezone(standing.EASTERN).date()
        self.newest = local - DAY * ((local.weekday() - 5) % 7 + 1)
        self.week = self.newest + standing.LEAD
        self.begins = standing.horizon(self.week)[0].astimezone(dt.timezone.utc)  # The ledger's clock tells UTC.
        if self.begins - self.today < dt.timedelta(minutes=10):
            self.skipTest("the reporting week changes within ten minutes")
        self.host = host_test.Host()
        for target, name, new in ((host, "request", self.host), (wk, "TSAS", ("local-a", "local-b"))):
            patch = mock.patch.object(target, name, new)
            patch.start()
            self.addCleanup(patch.stop)

    def run_job(self, *args, at=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), mock.patch.object(ff, "now", (lambda: at) if at else ff.now):
            code = standing.main([*args, "--ledger", self.ledger, "--store", self.store, *BUDGET])
        return code, json.loads(out.getvalue())

    def ok(self, *args, at=None):
        code, out = self.run_job(*args, at=at)
        self.assertEqual(code, 0, out)
        return out

    def refused(self, expected, *args, at=None):
        code, out = self.run_job(*args, at=at)
        self.assertNotEqual(code, 0, out)
        self.assertEqual(out["code"], expected, out)
        return out

    def capture(self, week, at):
        """EIA publishes this week's edition; the archive records it at this moment."""
        opens = at - dt.timedelta(minutes=1)
        release = opens.astimezone(standing.EASTERN).date().isoformat()
        weeks = [week - standing.WEEK * back for back in range(379, -1, -1)]
        with mock.patch.object(history_test, "LAST", week):
            book = history_test.archive(history_test.cells(weeks=weeks), tables=host_test.legacy(week.isoformat()))
        self.host.files = {"psw02.2.csv": host_test.consolidated(release=release, week=week.isoformat()),
                           "wpsr_legacy.zip": book}
        self.host.window = {name: (opens, opens + 7 * DAY) for name in self.host.files}
        stamp = (opens - dt.timedelta(hours=1)).strftime("%a, %d %b %Y %H:%M:%S GMT")
        self.host.modified = {name: stamp for name in self.host.files}
        with mock.patch.object(ff, "now", lambda: at):
            return host.capture(self.ledger, self.store)

    def terms(self, age, digest="blake3:" + "a" * 64):
        for kind in ("classification", "check"):
            ff.append_line(str(Path(self.ledger, wk.TERMS_FILE)), {
                "source_id": standing.SOURCE, "utc": ff.iso(ff.now() - age), "kind": kind, "text_blake3": digest})

    def files(self):
        return sorted(str(p) for p in Path(self.ledger).rglob("*") if p.is_file() and p.name != "events.jsonl")

    def test_from_the_rule_to_the_score(self):
        self.case.preregister()
        folder = Path(self.ledger, "standing")
        folder.mkdir()
        calendar = dict(stored("calendar.json"), alternate={}, first_week="2020-01-03", last_week="2099-12-25")
        questions = stored("template.json")
        questions["questions"] = [q for q in questions["questions"]
                                  if q["series"] in ("PET.W_NA_YUP_R10_PER.W", "PET.WCESTP31.W")]
        for name, content in (("calendar", calendar), ("template", questions), ("power", {"rows": []})):
            (folder / f"{name}.json").write_text(json.dumps(content))
        self.capture(self.newest, self.today)

        # No round without a stamped rule, and none without a look at the source's terms in the last seven days.
        self.refused(213, "open")
        proof = self.ok("rule", "--first-week", self.week.isoformat())
        self.assertEqual(proof["document"]["claim_when_an_account_reaches"], "40")
        self.refused(902, "rule", "--first-week", self.week.isoformat())
        self.refused(506, "open")
        self.terms(8 * DAY)
        self.refused(506, "open")
        self.terms(DAY)

        # The planted late round: the week has begun. It is refused, nothing is written, and it is listed as missed.
        before = self.files()
        late = self.refused(510, "open", at=self.begins)
        self.assertEqual((late["subcase"], late["period"]), ("registration", self.week.isoformat()))
        self.assertEqual(self.files(), before)
        status = self.ok("status", at=self.begins)
        self.assertEqual([(row["week"], row["state"]) for row in status["weeks"]], [(self.week.isoformat(), "missed")])

        made = self.ok("open")
        self.assertEqual((made["week"], made["questions"], made["registrations"]), (self.week.isoformat(), 2, 6))
        self.assertEqual(self.ok("open")["registrations"], 6)  # A second call finds its work done.
        status = self.ok("status")
        self.assertEqual(status["counts"], {"resolved": 0, "pending": 1, "missed": 0})

        # Nobody records the outcome within three weeks after the end of the week: every question counts as lost, whatever the calendar says.
        due = standing.release_of(calendar, self.week).astimezone(dt.timezone.utc)
        late = standing.horizon(self.week)[1].astimezone(dt.timezone.utc) + 21 * DAY
        moved = dict(calendar, alternate={(self.week + standing.WEEK * n).isoformat(): {"date": "2099-01-01", "time": "12:00"} for n in range(5)})
        (folder / "calendar.json").write_text(json.dumps(moved))
        self.assertEqual(self.ok("status", at=late - dt.timedelta(seconds=1))["weeks"][0]["state"], "pending")
        forgotten = self.ok("status", at=late)
        self.assertEqual(forgotten["weeks"][0]["score"], {"Persistence": "-1.000000", "SeasonalNaive": "-1.000000"})
        self.assertEqual(set(forgotten["weeks"][0]["lost"].values()), {"no outcome was recorded within 21 days"})
        (folder / "calendar.json").write_text(json.dumps(calendar))

        # The outcome is recorded in time, but nobody has admitted the registrations: still lost.
        at = due + dt.timedelta(hours=1)
        self.capture(self.week, at)
        unproven = self.ok("status", at=at)
        self.assertTrue(all("has not been admitted" in why for why in unproven["weeks"][0]["lost"].values()))
        self.assertEqual(unproven["weeks"][0]["score"]["Persistence"], "-1.000000")

        head = self.case.e.commit_push([self.ledger], "a standing round")
        admitted = self.ok("admit", "--commit", head)["rounds"][self.week.isoformat()]
        self.assertEqual(admitted, {"admitted": 6, "counted": 6, "leads": {"Forecast": 6}})
        self.assertEqual(self.ok("admit", "--commit", head)["rounds"], {})
        status = self.ok("status", at=at)
        row = status["weeks"][0]
        self.assertEqual((row["state"], row["account"], row["lost"]), ("resolved", 1, {}))
        # The week after it had begun without a round.
        self.assertEqual([r["state"] for r in status["weeks"][1:]], ["missed"])

        # Before a claim every number that counts is computed again from the archive, and at any other time when it is asked for.
        self.assertFalse(status["replayed"])
        self.assertEqual(dict(self.ok("status", "--replay", at=at), replayed=False), status)
        with mock.patch.object(claim, "claimed", lambda rows: True):
            claimed = self.ok("status", at=at)
        self.assertEqual((claimed["replayed"], claimed["against"]["Persistence"]["claim_stands"]), (True, True))

        # The same scores from the registered numbers, by a scan of all outcomes in floating point.
        bodies = [json.loads(p.read_bytes()) for p in Path(self.ledger, "registrations").iterdir()]
        by_id = {ff.commitment_id(p.read_bytes()): json.loads(p.read_bytes())
                 for p in Path(self.ledger, "registrations").iterdir()}
        outcome = {"PET.W_NA_YUP_R10_PER.W": 91.0, "PET.WCESTP31.W": 13123.0}
        for name in claim.BASELINES:
            scores = []
            for body in bodies:
                if body["segment"]["role"] != "forecast":
                    continue
                mine = [float(v) for v in body["dist"]["values"]]
                other = [float(v) for v in by_id[body["baseline"]["registrations"][name]]["dist"]["values"]]
                y = outcome[body["segment"]["series"] if "series" in body["segment"] else self.series(body)]
                low, high = min(mine[0], other[0]), max(mine[-1], other[-1])
                grid = [low + (high - low) * n / 4000 for n in range(4001)]
                scale = max(power.grid_crps(mine, z) - power.grid_crps(other, z) for z in grid)
                scores.append((power.grid_crps(other, y) - power.grid_crps(mine, y)) / scale)
            expected = sum(scores) / len(scores)
            self.assertAlmostEqual(float(row["score"][name]), expected, delta=2e-3)
            wealth = sum(1 + s / 20 * float(row["score"][name]) for s in range(1, 20)) / 19
            self.assertAlmostEqual(float(status["against"][name]["wealth_of_each_account"][0]), wealth, delta=1e-5)
            # The missed week takes every stake of the other account, 5% to 95% of it: half is left.
            self.assertEqual(status["against"][name]["wealth_of_each_account"][1], "0.500000")
            self.assertFalse(status["against"][name]["claim_stands"])

        # A rule changed after its stamp stops everything.
        document = json.loads((folder / "rule.json").read_bytes())
        planted = copy.deepcopy(document)
        planted["claim_when_an_account_reaches"] = "20"
        (folder / "rule.json").write_text(json.dumps(planted, indent=1, sort_keys=True) + "\n")
        self.refused(505, "status", at=at)

    # What an independent reader found before the first round (evidence/RC-07/NOTES.md): each of these had entered something false for good.

    def prepared(self, first_week=None, series=("PET.W_NA_YUP_R10_PER.W",)):
        """A ledger with these questions, EIA's newest edition, a stamped rule and a fresh look at the terms. Returns the calendar."""
        self.case.preregister()
        folder = Path(self.ledger, "standing")
        folder.mkdir()
        calendar = dict(stored("calendar.json"), alternate={}, first_week="2020-01-03", last_week="2099-12-25")
        questions = stored("template.json")
        questions["questions"] = [q for q in questions["questions"] if q["series"] in series]
        for name, content in (("calendar", calendar), ("template", questions), ("power", {"rows": []})):
            (folder / f"{name}.json").write_text(json.dumps(content))
        self.capture(self.newest, self.today)
        self.ok("rule", "--first-week", (first_week or self.week).isoformat())
        self.terms(DAY)
        return calendar

    def half_stamped(self):
        """`open`, while the second authority does not answer."""
        real = wk.ff_cli

        def outage(ledger, *args):
            if args[0] == "timestamp" and args[-1] == "local-b":
                return 5, {"code": 506, "name": "input_missing_or_unreadable", "detail": "planted: no answer"}, ""
            return real(ledger, *args)
        with mock.patch.object(wk, "ff_cli", outage):
            self.refused(506, "open")
        return self.case.e.commit_push([self.ledger], "half a round")

    def intact(self):
        code, out = t14.cli(self.ledger, "check")
        self.assertEqual(code, 0, out)

    def test_a_round_without_all_stamps_is_finished_before_it_is_admitted(self):
        self.prepared()
        head = self.half_stamped()
        lacks = self.refused(506, "admit", "--commit", head)
        self.assertEqual((lacks["answers_missing"], lacks["stamps_missing"]), (0, 3))
        self.assertEqual(self.ok("open")["registrations"], 3)
        head = self.case.e.commit_push([self.ledger], "the whole round")
        self.assertEqual(self.ok("admit", "--commit", head)["rounds"][self.week.isoformat()],
                         {"admitted": 3, "counted": 3, "leads": {"Forecast": 3}})
        self.intact()

    def test_an_admitted_registration_takes_no_further_stamp(self):
        """Once the week has begun nothing can be finished any more, so the round is admitted as it is, and stays so."""
        self.prepared()
        head = self.half_stamped()
        admitted = self.ok("admit", "--commit", head, at=self.begins)["rounds"][self.week.isoformat()]
        self.assertEqual((admitted["admitted"], admitted["counted"]), (3, 0))
        code, out = t14.cli(self.ledger, "timestamp", ff.Ledger(self.ledger).entries()[0]["id"], "--tsa", "local-b")
        self.assertEqual((code, out["code"]), (2, 902), out)
        self.intact()

    def test_nothing_is_registered_once_the_week_has_begun(self):
        self.prepared()
        self.terms(self.today - (self.begins - dt.timedelta(hours=3)))
        before = self.files()
        self.refused(510, "open", at=self.begins - dt.timedelta(minutes=59))  # It could not be finished.
        self.assertEqual(self.files(), before)

        def entries():
            return ff.Ledger(self.ledger).entries()
        with mock.patch.object(ff, "now", lambda: self.begins - (dt.timedelta(0) if entries() else dt.timedelta(hours=2))):
            self.refused(510, "open")  # The week begins after the first of three entries.
        self.assertEqual(len(entries()), 1)
        self.assertEqual([row["state"] for row in self.ok("status", at=self.begins)["weeks"]], ["missed"])

    def test_an_entry_that_was_cut_off_is_finished_and_a_strange_file_is_refused(self):
        self.prepared()
        with mock.patch.object(ff, "enter_chain", side_effect=KeyboardInterrupt), self.assertRaises(KeyboardInterrupt):
            self.run_job("open")
        self.assertEqual(ff.Ledger(self.ledger).entries(), [])
        code, out = t14.cli(self.ledger, "check")
        self.assertEqual(code, 8, out)
        ledger = ff.Ledger(self.ledger)
        loose = Path(ledger.body_path(ff.unlisted(ledger, [])[0]))
        draft = {key: value for key, value in json.loads(loose.read_bytes()).items() if key not in ff.LEDGER_ASSIGNED}
        with self.assertRaises(ff.Refused) as refusal:  # Past it nothing is entered, or it could never be entered itself.
            ff.append_registration(ledger, draft)
        self.assertEqual((refusal.exception.code, ledger.entries()), (505, []))
        self.assertEqual(self.ok("open")["registrations"], 3)
        self.assertEqual(len(ledger.entries()), 3)
        self.intact()
        with mock.patch.object(ff.os, "link", side_effect=KeyboardInterrupt), self.assertRaises(KeyboardInterrupt):
            ff.append_registration(ledger, draft)  # Killed before the whole body has its name.
        self.intact()
        Path(self.ledger, "registrations", "a" * 64 + ".json").write_text("{}")
        self.refused(505, "open")

    def test_a_missed_week_counts_as_lost_whatever_is_registered_later(self):
        """Otherwise whoever sees that a round goes badly would take it out and let the next one stand for it."""
        running = self.week - standing.WEEK  # It has begun, and nobody has asked about it.
        self.prepared(first_week=running)

        def status(at=None):
            answer = self.ok("status", at=at)
            return ({row["week"]: (row["state"], (row.get("score") or {}).get("Persistence")) for row in answer["weeks"]},
                    answer["against"]["Persistence"]["wealth_of_each_account"])
        lost = {running.isoformat(): ("missed", "-1.000000")}
        self.assertEqual(status(), (lost, ["0.500000", "1"]))
        self.ok("open")
        self.ok("admit", "--commit", self.case.e.commit_push([self.ledger], "the next round"))
        rows, wealth = status()
        self.assertEqual((rows.pop(self.week.isoformat()), rows, wealth), (("pending", None), lost, ["0.500000", "1"]))

    def test_a_round_does_not_disappear_with_its_question_document(self):
        self.prepared()
        made = self.ok("open")
        Path(self.ledger, "question_sets", made["questions_digest"].removeprefix("blake3:") + ".json").rename(Path(self.case.e.d, "aside.json"))
        for job in (("status",), ("open",), ("admit", "--commit", "0" * 40)):
            self.assertEqual(self.refused(505, *job)["digests"], [made["questions_digest"]])

    def test_a_stamp_that_comes_after_the_admission_is_not_filed(self):
        self.prepared()
        head = self.half_stamped()
        ledger, real = ff.Ledger(self.ledger), ff.fetch
        rid = ledger.entries()[0]["id"]

        def slow(*args, **kw):
            answer = real(*args, **kw)
            for job in (("index", rid, head), ("admit", rid)):
                code, out = t14.cli(self.ledger, *job)
                self.assertEqual(code, 0, out)
            return answer
        with mock.patch.object(ff, "fetch", slow), self.assertRaises(ff.Refused) as refusal:
            ff.cmd_timestamp(argparse.Namespace(id=rid, tsa="local-b", url=None), ledger)
        self.assertEqual(refusal.exception.code, 902)
        self.intact()

    def planted(self, document, template=None):
        """Registers this question document with the general tools, as anybody could who may write here. It is a schedule or a whole document."""
        folder = Path(self.case.e.d)
        if "releases" in document:
            (folder / "plan.json").write_text(json.dumps(document))
            path = rounds.freeze_round(ff.Ledger(self.ledger), str(template), str(folder / "plan.json"), self.store)["questions_path"]
        else:
            path = str(folder / "mine.json")
            Path(path).write_bytes(ff.canonical(document) + b"\n")
        with mock.patch.object(wk, "BUDGET_FLAGS", BUDGET):
            for step in ("build", "register"):
                standing.tool(step, "--ledger", self.ledger, "--questions", path, "--store", self.store)

    def plan(self, calendar, week, template):
        raw = Path(template).read_bytes()
        return standing.schedule(json.loads(raw), ff.b3(raw), calendar, week, ff.iso(ff.now()))

    def lost(self, at):
        row = self.ok("status", at=at)["weeks"][0]
        self.assertEqual((row["state"], set(row["score"].values())), ("missed", {"-1.000000"}), row)
        self.assertIn("`open` does not make", row["not_counted"])
        before = self.files()
        self.refused(505, "open")  # A second round for the week would leave two for good.
        self.assertEqual(self.files(), before)

    def test_a_round_with_other_questions_than_the_stamped_ones_is_none(self):
        calendar = self.prepared(series=("PET.W_NA_YUP_R10_PER.W", "PET.WCESTP31.W"))
        easier = Path(self.case.e.d, "easier.json")
        document = json.loads(Path(self.ledger, "standing", "template.json").read_bytes())
        easier.write_text(json.dumps(dict(document, questions=document["questions"][:1])))
        self.planted(self.plan(calendar, self.week, easier), easier)
        self.lost(self.begins)

    def test_a_question_document_that_only_names_the_stamped_questions_is_none(self):
        calendar = self.prepared(series=("PET.W_NA_YUP_R10_PER.W", "PET.WCESTP31.W"))
        template, plan = Path(self.ledger, "standing", "template.json"), Path(self.case.e.d, "plan.json")
        plan.write_text(json.dumps(self.plan(calendar, self.week, template)))
        document = rounds.prepare(ff.Ledger(self.ledger), str(template), str(plan), self.store)[0]
        self.planted(dict(document, questions=document["questions"][:1]))
        self.lost(self.begins)

    def test_a_round_about_another_week_than_its_name_is_none(self):
        """Otherwise one good outcome counts under as many names as one likes."""
        calendar = self.prepared()
        template, after = Path(self.ledger, "standing", "template.json"), self.week + standing.WEEK
        self.ok("open")
        self.planted(dict(self.plan(calendar, self.week, template), round_id=standing.round_id(after)), template)
        rows = self.ok("status", at=standing.horizon(after)[0].astimezone(dt.timezone.utc))["weeks"]
        self.assertEqual([(row["week"], row["state"]) for row in rows], [(self.week.isoformat(), "pending"), (after.isoformat(), "missed")])
        self.assertIn("`open` does not make", rows[1]["not_counted"])

    def test_a_schedule_that_open_did_not_write_is_refused(self):
        calendar = self.prepared()
        template = Path(self.ledger, "standing", "template.json")
        path = Path(self.ledger, "standing", "schedules", self.week.isoformat() + ".json")
        path.parent.mkdir()
        path.write_text(json.dumps(dict(self.plan(calendar, self.week + 2 * standing.WEEK, template), round_id=standing.round_id(self.week))))
        before = self.files()
        self.assertIn("not the one that this command makes", self.refused(505, "open")["detail"])
        self.assertEqual(self.files(), before)

    def test_a_ledger_has_one_rule(self):
        """Otherwise whoever has lost starts again at 1, as often as it takes."""
        self.prepared()
        self.ok("open")
        folder, later = Path(self.ledger, "standing"), self.week + 2 * standing.WEEK
        for name in ("rule.json", "proof.json", "receipts"):
            (folder / name).rename(Path(self.case.e.d, name + ".aside"))
        self.refused(510, "rule", "--first-week", later.isoformat())
        with mock.patch.object(standing, "frozen", lambda ledger: {}):  # Somebody stamps one all the same.
            self.ok("rule", "--first-week", later.isoformat())
        self.assertEqual(self.refused(505, "status")["weeks"], [self.week.isoformat()])

    def test_no_claim_rests_on_numbers_that_the_archive_does_not_give(self):
        """The two baselines are registered 30 points off: any forecast looks good beside them."""
        self.prepared()
        real = wk.archived_models

        def worse(*args, **kw):
            models = copy.deepcopy(real(*args, **kw))
            for name in claim.BASELINES:
                dist = models[name]["dist"] if "dist" in models[name] else models[name]
                dist["values"] = [str(ff.Decimal(str(v)) + 30) for v in dist["values"]]
            return models
        with mock.patch.object(wk, "archived_models", worse):
            self.ok("open")
        self.assertFalse(self.ok("status")["replayed"])
        self.assertIn("differs from archive replay", self.refused(505, "status", "--replay")["detail"])
        with mock.patch.object(claim, "claimed", lambda rows: True):
            self.refused(505, "status")

    def test_a_full_disk_leaves_no_half_file_and_no_half_line(self):
        folder = Path(self.case.e.d, "full")
        ff.append_line(str(folder / "lines.jsonl"), {"n": 1})
        before = (folder / "lines.jsonl").read_bytes()
        write = os.write
        # A disk with room for five bytes more. A limit on the file's size would not do: macOS does not hold an appending handle to it.
        with mock.patch.object(ff.os, "write", lambda fd, data: write(fd, data[:5])), self.assertRaises(OSError):
            ff.append_line(str(folder / "lines.jsonl"), {"n": 2})
        self.assertEqual((folder / "lines.jsonl").read_bytes(), before)
        limit = resource.getrlimit(resource.RLIMIT_FSIZE)
        resource.setrlimit(resource.RLIMIT_FSIZE, (len(before) + 5, limit[1]))
        try:
            with self.assertRaises(OSError):
                ff.write_once(str(folder / "whole.json"), b"x" * 100)
        finally:
            resource.setrlimit(resource.RLIMIT_FSIZE, limit)
        self.assertEqual([p.name for p in folder.iterdir()], ["lines.jsonl"])
        self.assertEqual((folder / "lines.jsonl").read_bytes(), before)
        ff.write_once(str(folder / "whole.json"), b"x")
        with self.assertRaises(ff.Refused):
            ff.write_once(str(folder / "whole.json"), b"y")
        self.assertEqual((folder / "whole.json").read_bytes(), b"x")

    def series(self, body):
        documents = wk.frozen_questions.QuestionSets(self.ledger)
        return documents.resolve(body["segment"]["questions"], body["segment"]["question"])["series"]


class Numbers(unittest.TestCase):
    def test_a_printed_number_is_never_better_than_the_exact_one(self):
        for value, text in ((claim.Fraction(1, 3), "0.333333"), (claim.Fraction(-1, 3), "-0.333334"),
                            (claim.Fraction(-1), "-1.000000"), (claim.Fraction(79999999, 2000000), "39.999999")):
            self.assertEqual(standing.number_text(value), text)
            self.assertLessEqual(float(text), float(value) + 1e-15)
        self.assertEqual(math.floor(claim.REACH), 40)


if __name__ == "__main__":
    unittest.main()
