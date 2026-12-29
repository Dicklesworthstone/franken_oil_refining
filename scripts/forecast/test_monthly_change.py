#!/usr/bin/env python3
"""RC-07: the monthly line on EPA's credits (`monthly_change.py`) and the round that registers it.

Real parts of the round: the ledger, git with a bare origin, two RFC 3161 authorities (openssl) on this machine, the CSV bytes. Replaced: EPA's host."""
import contextlib
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import io
import json
import os
from pathlib import Path
import random
import sys
import tempfile
import unittest
from unittest import mock
import urllib.error

sys.path.insert(0, str(Path(__file__).resolve().parent))

import epa_rins as epa  # noqa: E402
import forl_forecast as ff  # noqa: E402
import monthly_change as change  # noqa: E402
import monthly_rin_models as monthly  # noqa: E402
from round1_scores import crps  # noqa: E402
import standing_round as standing  # noqa: E402
import test_bd_014 as t14  # noqa: E402
import test_bd_015 as t15  # noqa: E402
import test_epa_rin_forecasts as rins  # noqa: E402
import test_epa_rins as source  # noqa: E402
import wk0_registrations as wk  # noqa: E402

ANCHOR, H = dt.date(2026, 10, 1), 3


def noise(months, seed=5):
    """Whole numbers around a million that wander, come back and have a season."""
    draw, value, out = random.Random(seed), 0, []
    for month in range(months):
        value = value * 7 // 10 + draw.randint(-40_000, 40_000)
        out.append(1_000_000 + value + 9_000 * (month % 12))
    return out


def dated(values, anchor=ANCHOR):
    return [(monthly.shift(anchor, i - len(values) + 1), Decimal(value)) for i, value in enumerate(values)]


class Line(unittest.TestCase):
    def test_the_six_numbers_of_a_month_by_hand(self):
        """The square of the month's number: every mean below can be worked out on paper."""
        v = [Fraction(i * i) for i in range(100)]
        s = 60
        last, before = 51**2 - 48**2, 39**2 - 36**2
        self.assertEqual(change.row(v, s, H), (1, last, Fraction(last + before, 2), 60**2 - Fraction(sum(i * i for i in range(49, 61)), 12),
                                               60**2 - 48**2, 60**2 - 59**2))
        self.assertIsNone(change.row(v, 23, H))
        self.assertIsNotNone(change.row(v, 24, H))

    def test_no_other_line_has_a_smaller_loss(self):
        """The line minimizes the squared errors plus the ridge's part. A step to either side of any coefficient makes that larger."""
        values = noise(130)
        v, t = [Fraction(x) for x in values], 129
        point, _, n = change.predict(values, H, ["0.50"])
        months = range(24, t - H + 1)
        self.assertEqual(n, len(months))
        rows = [change.row(v, s, H) for s in months]
        moved = [v[s + H] - v[s] for s in months]
        a = [[sum(x[i] * x[j] for x in rows) * (Fraction(11, 10) if i == j > 0 else 1) for j in range(6)] for i in range(6)]
        line = change.weekly_change.solve(a, [sum(x[i] * y for x, y in zip(rows, moved)) for i in range(6)])
        self.assertEqual(point, v[t] + sum(c * x for c, x in zip(line, change.row(v, t, H))))

        def loss(c):
            return (sum((y - sum(p * z for p, z in zip(c, x))) ** 2 for x, y in zip(rows, moved))
                    + sum(p * p * sum(x[i] ** 2 for x in rows) / 10 for i, p in enumerate(c) if i))
        best = loss(line)
        for i in range(6):
            for step in (Fraction(1, 1000), Fraction(-1, 1000)):
                self.assertGreater(loss([p + step * (j == i) for j, p in enumerate(line)]), best)

    def test_nothing_after_the_anchor_moves_it_and_the_anchor_does(self):
        series, target = dated(noise(140)), monthly.shift(ANCHOR, H - 10)
        anchor = series[129][0]
        before = change.model(series[:130], anchor, target)
        self.assertEqual(before, change.model(series, anchor, target))
        other = [(day, value + 50_000 * (day == anchor)) for day, value in series]
        self.assertNotEqual(before["values"], change.model(other, anchor, target)["values"])
        values = [int(value) for value in before["values"]]
        self.assertEqual((values, len(values)), (sorted(values), len(monthly.LEVELS)))

    def test_a_missing_month_is_no_zero_and_ends_the_history(self):
        series, target = dated(noise(130)), monthly.shift(ANCHOR, H)
        gap = series[:40] + series[41:]
        self.assertEqual(change.model(gap, ANCHOR, target), change.model(series[41:], ANCHOR, target))
        for name, rows, asked in (("too short", series[-(24 + change.LEAST + H - 1):], target), ("no later month", series, ANCHOR),
                                  ("more than a year", series, monthly.shift(ANCHOR, 13)), ("no anchor", series[:-1], target)):
            with self.subTest(name), self.assertRaises(ValueError):
                change.model(rows, ANCHOR, asked)
        self.assertEqual(change.model(series[-(24 + change.LEAST + H):], ANCHOR, target)["n"], change.LEAST)


class Backtest(unittest.TestCase):
    def test_a_forecast_sees_its_own_edition_and_is_scored_on_the_first_count(self):
        """Four editions in a row. Each counts its newest month at a quarter of what the next one says."""
        target = dt.date(2026, 10, 1)
        anchor, later = monthly.shift(target, -2), monthly.shift(target, 1)
        final, seen, folder = dict(dated(noise(110), later)), {}, Path(tempfile.mkdtemp())
        for month in (anchor, monthly.shift(anchor, 1), target, later):
            seen[month] = [(day, Decimal(int(value / 4 if day == month else value))) for day, value in final.items() if day <= month]
            (folder / f"{monthly.label(month)}.csv").write_bytes(rins.payload(seen[month]))
        (folder / "2019-05.csv").write_bytes(b"some,other,columns\n1,2,3\n")
        found = change.backtest(folder, "2026-09", "2026-10", 2, codes=("4",))
        self.assertEqual(found["editions_not_read"], ["2019-05"])
        row = found["series"]["D4"]
        self.assertEqual((row["months"], row["left_out"], row["from"]), (1, ["2026-09"], "2026-10"))
        made = monthly.models(seen[anchor], anchor, target)
        grids = {"FORL's model": change.model(seen[anchor], anchor, target)["values"], "SeasonalNaive": made["SeasonalNaive"]["values"],
                 "FORL's old model": made["Entrant"]["values"]}

        def told(outcome):
            lost = {who: float(crps(monthly.LEVELS, grid, str(outcome))) for who, grid in grids.items()}
            return {who: round(lost[who] / lost["SeasonalNaive"], 4) for who in grids}
        self.assertEqual({who: row[who] for who in grids}, told(dict(seen[target])[target]))
        self.assertNotEqual({who: row[who] for who in grids}, told(final[target]))


class Terms(unittest.TestCase):
    def test_a_page_that_refuses_keeps_nobody_from_reading_the_next(self):
        ledger = Path(tempfile.mkdtemp())
        read = {"utc": ff.iso(ff.now()), "blake3": "blake3:" + "a" * 64}

        def fetch(url, src, *_):
            if src.startswith("SRC:EIA"):
                raise urllib.error.HTTPError(url, 403, "Forbidden", None, None)
            return read
        with mock.patch.object(wk, "fetch_input", side_effect=fetch), mock.patch.object(wk, "load_input", return_value=b"terms"), \
                mock.patch.object(wk.time, "sleep"), contextlib.redirect_stdout(io.StringIO()) as out:
            code = wk.main(["terms", "--ledger", str(ledger), "--store", str(ledger), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
        answer = json.loads(out.getvalue())
        self.assertEqual((code, answer["code"], sorted(answer["unread"])), (5, 506, ["SRC:EIA-03", "SRC:EIA-08"]))
        self.assertEqual([row["source_id"] for row in ff.read_jsonl(str(ledger / wk.TERMS_FILE))], ["SRC:CA-13", "SRC:EPA-23"])


    def test_one_source_is_classified_without_the_others(self):
        ledger = Path(tempfile.mkdtemp())
        read = {"utc": ff.iso(ff.now()), "blake3": "blake3:" + "a" * 64}
        common = ["--ledger", str(ledger), "--store", str(ledger), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        answers = []
        with mock.patch.object(wk, "fetch_input", return_value=read), mock.patch.object(wk, "load_input", return_value=b"terms"), \
                mock.patch.object(wk.time, "sleep"):
            for args in ((), ("--classify", "--source", "SRC:EPA-23"), (), ("--source", "SRC:EPA-24")):
                with contextlib.redirect_stdout(io.StringIO()) as out:
                    code = wk.main(["terms", *args, *common])
                answers.append((code, json.loads(out.getvalue())))
        self.assertEqual([code for code, _ in answers], [0, 0, 0, 5])
        self.assertEqual([row["source_id"] for row in answers[1][1]["terms"]], ["SRC:EPA-23"])
        self.assertEqual([answer.get("never_classified") for _, answer in answers],
                         [["SRC:CA-13", "SRC:EIA-03", "SRC:EIA-08", "SRC:EPA-23"], [], ["SRC:CA-13", "SRC:EIA-03", "SRC:EIA-08"], None])
        self.assertEqual(answers[3][1]["code"], 902)

    def test_a_person_may_hand_in_the_page_that_a_site_refuses_to_programs(self):
        ledger, store, page = Path(tempfile.mkdtemp()), Path(tempfile.mkdtemp()), Path(tempfile.mkdtemp(), "page.html")
        eia, now, day = "SRC:EIA-03", ff.now(), dt.timedelta(days=1)
        free, other = b"<html><p>Free to use</p></html>", b"<html><p>Ask us first</p></html>"

        def terms(text, age, *more):
            page.write_bytes(text)
            saved = (now - age).timestamp()
            os.utime(page, (saved, saved))
            with mock.patch.object(wk, "fetch_input", side_effect=AssertionError("no site may be asked")), \
                    mock.patch.object(wk.time, "sleep"), contextlib.redirect_stdout(io.StringIO()) as out:
                code = wk.main(["terms", "--page", str(page), *more, "--ledger", str(ledger), "--store", str(store),
                                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"])
            return code, json.loads(out.getvalue()).get("code")

        def refused_round():
            try:
                standing.terms_checked(ff.Ledger(str(ledger)), now, eia)
            except ff.Refused as refusal:
                return refusal.code
        self.assertEqual(terms(free, 30 * day, "--source", eia, "--classify"), (0, None))
        self.assertEqual(terms(free, 8 * day, "--source", eia), (0, None))
        self.assertEqual(refused_round(), 506)  # Handing in an old page today makes it no newer.
        self.assertEqual(terms(free, 1 * day, "--source", eia), (0, None))
        self.assertIsNone(refused_round())
        for name, text, age, more in (("older than the last look", free, 2 * day, ("--source", eia)), ("from the future", free, -day, ("--source", eia)),
                                      ("Safari's archive", b"bplist00 <html>", 0 * day, ("--source", eia)), ("whose page?", free, 0 * day, ())):
            with self.subTest(name):
                self.assertEqual(terms(text, age, *more), (5, 902))
        self.assertEqual(terms(other, 0 * day, "--source", eia), (7, 514))
        rows = ff.read_jsonl(str(ledger / wk.TERMS_FILE))
        self.assertEqual([row["kind"] for row in rows], ["classification", "check", "check", "check"])
        self.assertTrue(all("a person's browser" in row["read_by"] for row in rows))
        self.assertEqual(wk.load_input(rows[-1]["blake3"], str(store)), other)


class Round(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        t14.setUpModule()

    @classmethod
    def tearDownClass(cls):
        t14.tearDownModule()

    def job(self, *args):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code = standing.main([*args, "--ledger", self.ledger, "--store", self.store, "--cores", "1", "--mem-gb", "1", "--wall-min", "20"])
        return code, json.loads(out.getvalue())

    def test_the_template_is_the_one_in_the_ledger_and_names_the_monthly_model(self):
        ledger = Path(wk.LEDGER)
        written = json.loads((ledger / "standing" / "monthly_template.json").read_bytes())
        self.assertEqual(written, standing.month_template(json.loads((ledger / "questions.json").read_bytes())))
        self.assertEqual([q["d_code"] for q in written["questions"]], ["4", "5", "6"])
        self.assertEqual([wk.entrant_author(q) for q in written["questions"]], [change.MODEL] * 3)
        with self.assertRaises(ff.Refused) as refusal:
            wk.entrant_author(dict(written["questions"][0], entrant="forl-weekly-change:v1"))
        self.assertEqual(refusal.exception.code, 902)

    def prepared(self):
        """A ledger with one question of the monthly template and EPA's terms read and classified."""
        self.case = t15.Case(tsas=("local-a", "local-b"))
        self.case.preregister()
        self.ledger, self.store = self.case.ledger, str(Path(self.case.e.d, "store"))
        patch = mock.patch.object(wk, "TSAS", ("local-a", "local-b"))
        patch.start()
        self.addCleanup(patch.stop)
        folder = Path(self.ledger, "standing")
        folder.mkdir()
        template = json.loads(Path(wk.LEDGER, "standing", "monthly_template.json").read_bytes())
        template["questions"] = [q for q in template["questions"] if q["d_code"] == "4"]
        (folder / "monthly_template.json").write_text(json.dumps(template))
        this = ff.now().astimezone(dt.timezone.utc).date().replace(day=1)
        self.anchor, self.target = monthly.shift(this, -1), monthly.shift(this, 1)

    def look_at_terms(self, *kinds):
        for kind in kinds:
            ff.append_line(str(Path(self.ledger, wk.TERMS_FILE)), {"source_id": epa.SOURCE, "utc": ff.iso(ff.now()), "kind": kind,
                                                                   "text_blake3": "blake3:" + "a" * 64})

    def fetch(self, series, at=None):
        """EPA's edition that ends with this series, recorded at this moment."""
        edition = monthly.label(series[-1][0])
        pages = {epa.CATALOGUE_URL: source.catalogue([edition]), source.edition_url(edition): rins.payload(series)}
        with mock.patch.object(ff, "now", (lambda: at) if at else ff.now), \
                mock.patch.object(epa.urllib.request, "urlopen", side_effect=lambda request, **_: source.Response(request.full_url, pages[request.full_url])):
            wk.fetch_input(epa.CATALOGUE_URL, epa.SOURCE, self.store, str(Path(self.ledger, "inputs.jsonl")), epa.FORMAT)

    def test_no_round_without_the_edition_that_it_needs_and_nothing_is_written(self):
        self.prepared()
        self.look_at_terms("classification")
        for edition, code in ((None, 510), (monthly.shift(self.anchor, -1), 506)):  # None at all, and the one before.
            if edition:
                self.fetch(dated(noise(99), edition))
            exit_code, refused = self.job("open-month")
            self.assertEqual(refused.get("code"), code, refused)
            self.assertFalse(Path(self.ledger, "standing", "schedules").exists())
        self.assertEqual((refused["wanted"], refused["newest"]), (monthly.label(self.anchor), monthly.label(monthly.shift(self.anchor, -1))))
        self.fetch(dated(noise(100), self.anchor))
        code, made = self.job("open-month")
        self.assertEqual((code, made.get("registrations")), (0, 2), made)

    def test_the_next_month_is_answered_stamped_admitted_and_scored_on_the_first_count(self):
        self.prepared()
        anchor, target, series = self.anchor, self.target, dated(noise(100), self.anchor)
        self.fetch(series)
        code, refused = self.job("open-month")
        self.assertEqual((code, refused["code"], refused["source_id"]), (5, 506, epa.SOURCE))
        for kind in ("check", "classification"):
            code, refused = self.job("open-month")  # Never read at first, and then never classified.
            self.assertEqual((code, refused["code"]), (5, 506), kind)
            self.look_at_terms(kind)
        for _ in range(2):  # A second call finds its work done.
            code, made = self.job("open-month")
            self.assertEqual((code, made.get("month"), made.get("registrations")), (0, monthly.label(target), 2), made)
        ledger = ff.Ledger(self.ledger)
        bodies = {entry["id"]: json.loads(Path(ledger.body_path(entry["id"])).read_bytes()) for entry in ledger.entries()}
        rid, mine = next((rid, body) for rid, body in bodies.items() if body["segment"]["role"] == "forecast")
        expected = change.model(series, anchor, target)
        self.assertEqual((mine["author"], mine["dist"]["values"]), (change.MODEL, expected["values"]))
        self.assertEqual({key: mine["segment"]["model"][key] for key in monthly.MODEL_FIELDS}, {key: expected[key] for key in monthly.MODEL_FIELDS})
        self.assertEqual(next(body for body in bodies.values() if body is not mine)["author"], monthly.BASELINE)

        questions = str(Path(self.ledger, "question_sets", made["questions_digest"].removeprefix("blake3:") + ".json"))
        common = ("--ledger", self.ledger, "--questions", questions, "--store", self.store)
        code, replay = t15.wcli("replay", *common)
        self.assertEqual((code, replay.get("replayed")), (0, 2), replay)
        with mock.patch.object(change, "model", lambda *args: monthly.models(*args)["Entrant"]):
            code, replay = t15.wcli("replay", *common)
        self.assertEqual((code, replay.get("code")), (8, 505), replay)  # Another model's answer is not taken for this one's.

        code, admitted = self.job("admit", "--commit", self.case.e.commit_push([self.ledger], "a monthly round"))
        self.assertEqual((code, admitted["rounds"]), (0, {monthly.label(target): {"admitted": 2, "counted": 2, "leads": {"Forecast": 2}}}), admitted)

        # The archive misses the edition of the month and sees the next one first, which has corrected the count. That is no first count.
        whole = dated(noise(103), monthly.shift(target, 1))
        first = whole[-2][1]
        whole[-2] = (target, first + 500_000)
        later = dt.datetime.combine(monthly.shift(target, 2), dt.time(12), tzinfo=dt.timezone.utc)

        def score(at):
            with mock.patch.object(ff, "now", lambda: at):
                return t15.wcli("score-observed", *common, "--registration", rid)
        self.fetch(whole, at=later)
        code, row = score(later + dt.timedelta(hours=1))
        self.assertEqual((code, row.get("status")), (0, "PendingObservation"), row)
        self.fetch(whole[:-2] + [(target, first)], at=later + dt.timedelta(hours=2))
        code, row = score(later + dt.timedelta(hours=3))
        self.assertEqual((code, row.get("status"), row.get("observed")), (0, "DescriptiveFirstObserved", str(first)), row)
        grid = [Decimal(value) for value in expected["values"]]
        self.assertAlmostEqual(float(row["crps"]), float(crps(monthly.LEVELS, grid, str(first))), delta=1.0)


if __name__ == "__main__":
    unittest.main()
