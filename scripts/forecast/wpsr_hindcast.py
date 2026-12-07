#!/usr/bin/env python3
"""Measure a regional WPSR event window against a baseline visible at the decision.

Example case JSON (saved as case.json):
  {"schema":"forl.wpsr.hindcast-window.v1","event":"Harvey/Gulf utilization",
   "series":"PET.W_NA_YUP_R30_PER.W","baseline_week":"2017-08-25",
   "first_week":"2017-09-01","last_week":"2017-09-01",
   "decision_at":"2017-09-01T00:00:00Z","mode":"PubliclyAvailableAtTime"}

  python scripts/forecast/wpsr_hindcast.py --case case.json --ledger forecasts/wk0 \
    --store INPUT_STORE --as-of 2017-09-09T00:00:00Z --cores 1 --mem-gb 1 --wall-min 1

The decision fixes the baseline's vintage. The later as-of cutoff governs outcomes.
RecordedBySystem replays recording order and may concern long-public outcomes.
The digest identifies the analysis window; it does not establish preregistration.
"""
import argparse
from collections import defaultdict
import datetime as dt
from decimal import Decimal
import json
import math
from pathlib import Path
import sys

import forl_forecast as ff
import wpsr_releases as wpsr


CASE_SCHEMA = "forl.wpsr.hindcast-window.v1"
RESULT_SCHEMA = "forl.wpsr.hindcast-response.v1"
FIELDS = {"schema", "event", "series", "baseline_week", "first_week", "last_week", "decision_at", "mode"}


def read_spec(path):
    def unique(pairs):
        obj = {}
        for key, value in pairs:
            if key in obj:
                wpsr.unsupported(f"duplicate JSON field {key}")
            obj[key] = value
        return obj

    try:
        return json.loads(Path(path).read_text(encoding="utf-8"), object_pairs_hook=unique)
    except (OSError, UnicodeError, json.JSONDecodeError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=str(exc)) from exc


def window(case, as_of):
    if not isinstance(case, dict) or set(case) != FIELDS or case["schema"] != CASE_SCHEMA:
        wpsr.unsupported("expected the fields of a WPSR hindcast window v1")
    for key in ("event", "series"):
        value = case[key]
        if not isinstance(value, str) or not value.strip() or any(ord(c) < 32 for c in value):
            wpsr.unsupported(f"nonempty {key} required")
    if case["mode"] not in wpsr.MODES:
        wpsr.unsupported("explicit WPSR vintage mode required")
    weeks = [wpsr.day(case[key]) for key in ("baseline_week", "first_week", "last_week")]
    baseline, first, last = weeks
    if any(week.weekday() != 4 for week in weeks) or not baseline < first <= last:
        wpsr.unsupported("baseline must precede the inclusive outcome window; all dates must be Fridays")
    decision, cutoff = wpsr.instant(case["decision_at"]), wpsr.instant(as_of)
    if not decision <= cutoff <= ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="require decision <= as-of <= now")
    return [str(first + dt.timedelta(days=i)) for i in range(0, (last - first).days + 1, 7)]


def point(inventory, week, cutoff, case):
    edition = wpsr.select_verified(inventory[week], week, cutoff, case["mode"], series=case["series"])
    if edition is None:
        return None
    matches = [row for row in edition["rows"] if row["series"] == case["series"]]
    if len(matches) != 1:
        wpsr.unsupported("edition does not identify one current-week series value")
    return dict(matches[0], **{key: edition[key] for key in
                ("release_label", "release_date", "availability", "captured_utc", "bundle")})


def response(ledger, store, case, as_of):
    weeks = window(case, as_of)
    inventory = defaultdict(list)
    for edition in wpsr.releases(ledger, store):
        inventory[edition["target_week"]].append(edition)
    baseline = point(inventory, case["baseline_week"], case["decision_at"], case)
    if baseline is None:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="baseline series unavailable at decision", week=case["baseline_week"])
    mode = case["mode"]
    decision = wpsr.instant(case["decision_at"])
    identity = ("unit", "region", "observation_kind")
    observations, missing = [], []
    for week in weeks:
        for edition in inventory[week]:
            if not any(row["series"] == case["series"] for row in edition["rows"]):
                continue
            available = (edition["availability"]["earliest"] if mode == "PubliclyAvailableAtTime"
                         else edition["captured_utc"])
            if wpsr.instant(available) <= decision:
                raise ff.Refused(510, "lookahead_violation", 3, week=week,
                                 detail="decision overlaps or follows possible outcome availability")
        observed = point(inventory, week, as_of, case)
        if observed is None:
            missing.append(week)
            continue
        if any(observed[k] != baseline[k] for k in identity):
            wpsr.unsupported("outcome and baseline must measure the same region, unit and quantity")
        delta = Decimal(observed["value"]) - Decimal(baseline["value"])
        observations.append(dict(observed, change_from_baseline=format(delta, "f")))
    extremes = None
    if not missing:
        # Ordered weeks make ties deterministic: retain the first matching week.
        low = min(observations, key=lambda row: Decimal(row["change_from_baseline"]))
        high = max(observations, key=lambda row: Decimal(row["change_from_baseline"]))
        extremes = {key: {"week": row["period"], "change": row["change_from_baseline"]}
                    for key, row in (("minimum_change", low), ("maximum_change", high))}
    return {"schema": RESULT_SCHEMA, "source_id": wpsr.SOURCE, "provenance": wpsr.PROVENANCE,
            "information_set": "publisher release interval" if mode == "PubliclyAvailableAtTime" else "recording-order replay",
            "case": case, "case_digest": ff.b3(ff.canonical(case)), "as_of": as_of,
            "unit": baseline["unit"], "region": baseline["region"], "observation_kind": baseline["observation_kind"],
            "change_unit": "percentage points" if baseline["unit"] == "percent" else baseline["unit"],
            "baseline": baseline, "observations": observations, "missing_reporting_weeks": missing,
            "weeks_requested": len(weeks), "weeks_observed": len(observations), "window_extrema": extremes,
            "qualification_asserted": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("case", "ledger", "store", "as-of"):
        parser.add_argument("--" + flag, required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = response(args.ledger, args.store, read_spec(args.case), args.as_of)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
