"""Monthly F4 applicability, native model inputs, issuance, replay and resolution."""
import copy
import datetime as dt
import json
from fractions import Fraction
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_company_imports as company
import forl_forecast as ff
import test_eia_company_imports as samples
import wk0_import_shares as f4
import wk0_registrations as wk


def question(target="2026-09", history=("2026-06", "2026-07")):
    q = {"qid": "F4-PADD2-" + target, "family": "F4", "source_id": company.SOURCE,
         "input_format": f4.FORMAT, "history_months": list(history),
         "input_urls": [company.source_url(p) for p in history], "target_month": target,
         "region_kind": "PADD", "region": "PADD 2", "geography": "processing",
         "quality_metric": "heavy_and_sour", "heavy_below_api": "22", "sour_above_pct": "1",
         "decimals": 6, "unit": "fraction", "aggregation": "monthly", "visibility": "Public",
         "vintage_rule": "FirstRelease", "horizon": f4.month_horizon(target),
         "instance": "reporting month " + target, "observable": "reported import volume share",
         "propkey": "heavy_sour_import_share", "support": "[0, 1]", "quantity": "volume fraction",
         "baselines": ["Persistence"], "primary_baseline": "Persistence", "release": "monthly EIA-814",
         "release_due": "2026-12-01T12:00:00Z", "cutoff_source": "declared",
         "cutoff_pinned_utc": "2026-08-15T00:00:00Z", "inputs_as_of": "2026-08-15T00:00:00Z"}
    q["series"] = f4.series_name(q)
    return q


def payload(period, heavy, light, missing=False):
    day = f4.month(period)
    return samples.workbook([
        samples.row(1, QUANTITY=heavy, APIGRAVITY=None if missing else 18, SULFUR=2, RPT_PERIOD=day),
        samples.row(2, QUANTITY=light, APIGRAVITY=30, SULFUR=0.5, RPT_PERIOD=day)])


def capture(ledger, store, period, data, stamp):
    url = company.source_url(period)
    response = {"url": url, "utc": stamp, "http_status": 200, "time_basis": "response_complete",
                "response_headers": {}}
    with mock.patch.object(company.workbooks.transport, "fetch_bytes", return_value=(data, response)):
        return wk.fetch_input(url, company.SOURCE, store, ledger.p("inputs.jsonl"), f4.FORMAT)


class NativeF4(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.ledger = ff.Ledger(str(Path(root.name, "ledger")))
        Path(self.ledger.root).mkdir()
        Path(self.ledger.p("format.json")).write_bytes(Path(wk.REPO, "forecasts", "wk0", "format.json").read_bytes())
        self.store = str(Path(root.name, "store"))
        self.q = question()
        self.clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        self.clock.start()
        self.addCleanup(self.clock.stop)
        self.june = self.add("2026-06", 2, 8, "2026-08-10T00:00:00Z")
        self.july = self.add("2026-07", 6, 4, "2026-08-11T00:00:00Z")

    def add(self, period, heavy, light, at, missing=False):
        return capture(self.ledger, self.store, period, payload(period, heavy, light, missing), at)

    def models(self, q=None):
        resolved = wk.resolve_inputs(q or self.q, self.ledger.root)
        return wk.archived_models(resolved, self.store, [], [], {}, ledger=self.ledger.root)

    def test_build_replays_monthly_vintages_and_declared_series(self):
        old = self.models()
        self.assertEqual(old["Persistence"]["values"], ["0.600000"] * 19)
        self.assertEqual(old["Entrant"]["values"], ["0.200000"] * 10 + ["0.600000"] * 9)
        self.assertEqual((old["Entrant"]["anchor_month"], old["Entrant"]["horizon_months"]), ("2026-07", 2))
        self.add("2026-07", 9, 1, "2026-08-16T00:00:00Z")
        self.assertEqual(self.models(), old)
        revised = self.models(dict(self.q, inputs_as_of="2026-08-17T00:00:00Z"))
        self.assertEqual(revised["Persistence"]["point"], "0.900000")
        q = wk.resolve_inputs(self.q, self.ledger.root)
        wk.verify_input_vintage(q, self.ledger.root, self.store)
        drafts = wk.model_drafts(q, old, "pr", "qs")
        segment = drafts["baseline-Persistence.json"]["segment"]
        self.assertEqual([loc["blake3"] for loc in segment["inputs"]], [self.june["blake3"], self.july["blake3"]])
        self.assertEqual(segment["model"]["horizon_months"], 2)
        self.assertNotIn("horizon_weeks", segment["model"])
        self.assertEqual(wk.eligibility(q)["lane"], "none")

    def test_question_identity_geography_visibility_and_missingness(self):
        for changed in ({"visibility": "Internal"}, {"region": "named site"}, {"region_kind": "site"},
                        {"series": "another measure"}, {"heavy_below_api": "23"}, {"geography": "entry"},
                        {"target_month": "2026-07"}, {"input_urls": [company.source_url("2026-07")]},
                        {"history_months": ["2026-07", "2026-07"]}, {"unit": "%"},
                        {"input_format": None}, {"sour_above_pct": "101"}):
            with self.subTest(changed=changed), self.assertRaises(ff.Refused) as ctx:
                self.models(dict(self.q, **changed))
            self.assertEqual(ctx.exception.code, 902)
        self.add("2026-07", 1, 2, "2026-08-12T00:00:00Z", missing=True)
        with self.assertRaises(ff.Refused) as ctx:
            self.models()
        self.assertEqual(ctx.exception.code, 506)

    def test_tampering_conflict_future_cutoffs_and_preobserved_outcome(self):
        original = wk.resolve_inputs(self.q, self.ledger.root)
        for when in ("2026-08-04T00:00:00Z", "2027-01-01T00:00:00Z"):
            with self.assertRaises(ff.Refused) as ctx:
                self.models(dict(self.q, inputs_as_of=when))
            self.assertEqual(ctx.exception.code, 510)
        data = Path(self.store, self.july["blake3"][7:])
        real = data.read_bytes()
        data.write_bytes(b"tamper")
        with self.assertRaises(ff.Refused) as ctx:
            wk.verify_input_vintage(original, self.ledger.root, self.store)
        self.assertEqual(ctx.exception.code, 505)
        data.write_bytes(real)
        self.add("2026-09", 3, 7, "2026-10-10T00:00:00Z", missing=True)
        drafts = wk.model_drafts(original, self.models(), "pr", "qs")
        path = Path(self.ledger.p("baseline.json"))
        draft = drafts["baseline-Persistence.json"]
        path.write_text(json.dumps(draft))
        with self.assertRaises(ff.Refused) as ctx:
            wk.register_one(self.ledger.root, str(path), None, [], derived_context={"question": original,
                            "store": self.store}, expected_draft=draft)
        self.assertEqual(ctx.exception.code, 510)
        self.add("2026-07", 1, 9, self.july["utc"])
        with self.assertRaises(ff.Refused) as ctx:
            wk.verify_input_vintage(original, self.ledger.root, self.store)
        self.assertEqual(ctx.exception.code, 505)

    def test_prospective_question_document_names_explicit_history_and_measure(self):
        ff.now.return_value = dt.datetime(2026, 8, 16, tzinfo=dt.timezone.utc)
        args = ("2026-09", ["2026-06", "2026-07"], "PADD 2", "processing", "heavy_and_sour", "22", "1",
                "2026-08-15T00:00:00Z", "2026-11-15T12:00:00Z", 6)
        doc = f4.new_question(*args)
        generated = doc["questions"][0]
        self.assertEqual(generated["series"], self.q["series"])
        self.assertEqual(doc["frozen_utc"], generated["cutoff_pinned_utc"])
        self.assertEqual([r["url"] for r in doc["inputs"]], self.q["input_urls"])
        self.assertEqual(self.models(generated), self.models())
        self.assertEqual(wk.eligibility(generated)["status"], "eligible")
        with self.assertRaises(ff.Refused) as ctx:
            f4.new_question(*args[:-3], "2026-08-17T00:00:00Z", *args[-2:])
        self.assertEqual(ctx.exception.code, 510)
