#!/usr/bin/env python3
"""Measure a regional WPSR event window against a baseline visible at the decision.

Example case JSON (saved as case.json):
  {"schema":"forl.wpsr.hindcast-window.v1","event":"Harvey/Gulf utilization",
   "series":"PET.W_NA_YUP_R30_PER.W","baseline_week":"2017-08-25",
   "first_week":"2017-09-01","last_week":"2017-09-01",
   "decision_at":"2017-09-01T00:00:00Z","mode":"PubliclyAvailableAtTime"}

  python scripts/forecast/wpsr_hindcast.py --case case.json --ledger forecasts/wk0 \
    --store INPUT_STORE --as-of 2017-09-09T00:00:00Z --cores 1 --mem-gb 1 --wall-min 1

For the four-week Harvey window, use the case supplied in
  tests/fixtures/wpsr_archive/harvey_padd3_utilization.json
and a scoring cutoff after the final edition, for example 2017-09-30T00:00:00Z.
Add --verify-reference tests/fixtures/wpsr_archive/harvey_padd3_reference.json
to check the four admitted levels against the same publisher CSV bytes. The
September 27 edition triggered a correction refusal and has no reference point.

To compare a precomputed model run, add --replica replica.json. Use the digest
from the event report, observed level units, and the model's own baseline:
  {"schema":"forl.wpsr.hindcast-replica.v1","model":"example-run",
   "case_digest":"<case_digest from the response>","unit":"percent",
   "baseline":{"week":"2017-08-25","value":"95"},
   "observations":[{"week":"2017-09-01","value":"70"}]}

Errors are modeled minus observed changes from their respective baselines; zero
counts as a distinct direction. Complete-window means are exact rational strings.
The comparison accepts retrospective model runs and makes no skill-gate decision.
For utilization, the first weekly reading to regain half the observed trough
loss measures regional recovery. The threshold and loss are exact rational
percentage points. The metric does not interpolate a plant restart date.

The decision fixes the baseline's vintage. The later as-of cutoff governs outcomes.
RecordedBySystem replays recording order and may concern long-public outcomes.
The digest identifies the analysis window; it does not establish preregistration.
"""
import argparse
from collections import defaultdict
import datetime as dt
from decimal import Decimal, localcontext
from fractions import Fraction
import json
import math
from pathlib import Path
import re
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
    table = matches[0]["table"]
    receipts = [p for p in edition["evidence"]["payloads"] if p["table"] == table]
    if len(receipts) != 1:
        wpsr.unsupported("selected observation must identify one originating publisher table")
    source_table = {key: receipts[0][key] for key in ("url", "bytes", "blake3")}
    return dict(matches[0], publisher_table=source_table, **{key: edition[key] for key in
                ("release_label", "release_date", "availability", "captured_utc", "bundle")})


REPLICA_SCHEMA = "forl.wpsr.hindcast-replica.v1"


def difference(value, baseline):
    # Align the decimal positions before subtraction, including a possible carry.
    left, right = Decimal(value), Decimal(baseline)
    with localcontext() as ctx:
        ctx.prec = max(left.adjusted(), right.adjusted()) - min(left.as_tuple().exponent,
                                                               right.as_tuple().exponent) + 2
        return left - right


def level(point, week=None):
    if not isinstance(point, dict) or set(point) != {"week", "value"}:
        wpsr.unsupported("each replica level requires a reporting week and value")
    if wpsr.day(point["week"]).weekday() != 4 or (week is not None and point["week"] != week):
        wpsr.unsupported("replica level does not match the requested reporting week")
    value = point["value"]
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+)?", value):
        wpsr.unsupported("replica levels must be nonnegative decimal strings in observed units")
    return value


def utilization_recovery(weeks, changes):
    """Weekly observations bound the first measured recovery of half the trough loss."""
    if any(week not in changes for week in weeks):
        return {"status": "incomplete_window"}
    trough = min(weeks, key=lambda week: changes[week])
    loss = -Fraction(changes[trough])
    if loss <= 0:
        return {"status": "no_observed_decline"}
    # Work with the signed change from baseline. Half of a 32.6 point loss
    # is recovered once the deficit is at most 16.3 points.
    threshold = -loss / 2
    result = {"trough_week": trough, "trough_loss_pp": str(loss),
              "half_recovered_change_pp": str(threshold)}
    previous = trough
    for week in weeks[weeks.index(trough) + 1:]:
        if Fraction(changes[week]) >= threshold:
            return {**result, "status": "crossing_observed", "last_week_below_threshold": previous,
                    "first_week_at_or_above_threshold": week,
                    "days_to_first_observed_crossing": (wpsr.day(week) - wpsr.day(trough)).days}
        previous = week
    return {**result, "status": "unreached_by_window_end", "last_week_below_threshold": previous,
            "days_followed_from_trough": (wpsr.day(previous) - wpsr.day(trough)).days}


def verify_reference(report, reference):
    """Match named reporting weeks to original publisher bytes across independent captures."""
    if (not isinstance(reference, dict) or set(reference) != {"schema", "series", "points"}
            or reference["schema"] != "forl.wpsr.publisher-reference.v1"
            or reference["series"] != report["case"]["series"]
            or not isinstance(reference["points"], list) or not reference["points"]):
        wpsr.unsupported("publisher reference requires the selected series and a nonempty list of points")
    seen = set()
    points = {p["period"]: p for p in [report["baseline"], *report["observations"]]}
    for entry in reference["points"]:
        if not isinstance(entry, dict) or set(entry) != {"week", "value", "publisher_table"}:
            wpsr.unsupported("reference point must specify week, published level and publisher table receipt")
        week = entry["week"]
        if wpsr.day(week).weekday() != 4 or week in seen:
            wpsr.unsupported("reference requires distinct Friday reporting weeks")
        seen.add(week)
        receipt = entry["publisher_table"]
        if (not isinstance(receipt, dict) or set(receipt) != {"url", "bytes", "blake3"}
                or type(receipt["bytes"]) is not int or receipt["bytes"] <= 0
                or not isinstance(receipt["url"], str) or not isinstance(receipt["blake3"], str)
                or not re.fullmatch(r"blake3:[0-9a-f]{64}", receipt["blake3"])):
            wpsr.unsupported("reference point requires a publisher URL, byte length and BLAKE3 digest")
        value = level({"week": week, "value": entry["value"]})
        if week not in points:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, week=week,
                             detail="reference week is absent from the verified response")
        point = points[week]
        if point["publisher_table"] != receipt or Decimal(point["value"]) != Decimal(value):
            raise ff.Refused(505, "digest_mismatch", 8, week=week,
                             detail="verified source table or normalized level differs from the reference")
    return {"reference_digest": ff.b3(ff.canonical(reference)), "weeks_matched": sorted(seen)}


def compare_replica(report, replica):
    keys = {"schema", "model", "case_digest", "unit", "baseline", "observations"}
    if not isinstance(replica, dict) or set(replica) != keys or replica["schema"] != REPLICA_SCHEMA:
        wpsr.unsupported("expected the fields of a WPSR hindcast replica v1")
    if not isinstance(replica["model"], str) or not replica["model"].strip():
        wpsr.unsupported("replica needs a model or run identifier")
    if replica["case_digest"] != report["case_digest"] or replica["unit"] != report["unit"]:
        wpsr.unsupported("replica case digest or level unit differs from the verified response")
    case = report["case"]
    baseline = level(replica["baseline"], case["baseline_week"])
    if not isinstance(replica["observations"], list):
        wpsr.unsupported("replica observations must be an array of reporting-week levels")
    modeled = {}
    for item in replica["observations"]:
        value = level(item)
        week = item["week"]
        if week in modeled or not case["first_week"] <= week <= case["last_week"]:
            wpsr.unsupported("replica reporting week duplicated or outside the case window")
        modeled[week] = value
    observed = {point["period"]: point for point in report["observations"]}
    weeks = sorted(set(observed) | set(report["missing_reporting_weeks"]))
    results, errors, directions = [], [], []
    for week in weeks:
        obs = observed.get(week)
        model_value = modeled.get(week)
        expected = Decimal(obs["change_from_baseline"]) if obs is not None else None
        predicted = difference(model_value, baseline) if model_value is not None else None
        entry = {"week": week, "observed_value": obs["value"] if obs else None,
                 "modeled_value": model_value, "observed_change": format(expected, "f") if obs else None,
                 "modeled_change": format(predicted, "f") if predicted is not None else None,
                 "change_error": None, "direction_matches": None}
        if expected is not None and predicted is not None:
            error = difference(predicted, expected)
            same_direction = (predicted.compare(0) == expected.compare(0))
            entry.update(change_error=format(error, "f"), direction_matches=same_direction)
            errors.append(Fraction(error))
            directions.append(same_direction)
        results.append(entry)
    summary = None
    if len(errors) == len(weeks):
        summary = {"mean_absolute_change_error": str(sum(map(abs, errors)) / len(errors)),
                   "mean_signed_change_error": str(sum(errors) / len(errors)),
                   "direction_matches": sum(directions), "weeks": len(errors)}
    result = {"model": replica["model"], "replica_digest": ff.b3(ff.canonical(replica)),
            "modeled_baseline": baseline, "baseline_level_error": format(difference(baseline, report["baseline"]["value"]), "f"),
            "change_unit": report["change_unit"], "error_convention": "modeled minus observed",
            "weeks_requested": len(weeks), "weeks_paired": len(errors), "weeks": results,
            "complete_window_summary": summary, "qualification_asserted": False}
    if report["observation_kind"] == "ReportedPercent":
        modeled_changes = {week: difference(value, baseline) for week, value in modeled.items()}
        modeled_recovery = utilization_recovery(weeks, modeled_changes)
        actual = report["utilization_recovery"]
        result["modeled_utilization_recovery"] = modeled_recovery
        if modeled_recovery["status"] == actual["status"] == "crossing_observed":
            result["days_to_crossing_error"] = (modeled_recovery["days_to_first_observed_crossing"]
                                                - actual["days_to_first_observed_crossing"])
    return result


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
        delta = difference(observed["value"], baseline["value"])
        observations.append(dict(observed, change_from_baseline=format(delta, "f")))
    extremes = None
    if not missing:
        # Ordered weeks make ties deterministic: retain the first matching week.
        low = min(observations, key=lambda row: Decimal(row["change_from_baseline"]))
        high = max(observations, key=lambda row: Decimal(row["change_from_baseline"]))
        extremes = {key: {"week": row["period"], "change": row["change_from_baseline"]}
                    for key, row in (("minimum_change", low), ("maximum_change", high))}
    result = {"schema": RESULT_SCHEMA, "source_id": wpsr.SOURCE,
            "provenance": wpsr.provenance_of(row["table"] for row in [baseline, *observations]),
            "information_set": "publisher release interval" if mode == "PubliclyAvailableAtTime" else "recording-order replay",
            "case": case, "case_digest": ff.b3(ff.canonical(case)), "as_of": as_of,
            "unit": baseline["unit"], "region": baseline["region"], "observation_kind": baseline["observation_kind"],
            "change_unit": "percentage points" if baseline["unit"] == "percent" else baseline["unit"],
            "baseline": baseline, "observations": observations, "missing_reporting_weeks": missing,
            "weeks_requested": len(weeks), "weeks_observed": len(observations), "window_extrema": extremes,
            "qualification_asserted": False}
    if baseline["observation_kind"] == "ReportedPercent":
        changes = {row["period"]: Decimal(row["change_from_baseline"]) for row in observations}
        result["utilization_recovery"] = utilization_recovery(weeks, changes)
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("case", "ledger", "store", "as-of"):
        parser.add_argument("--" + flag, required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    parser.add_argument("--verify-reference", help="match specified weeks against exact publisher tables and levels")
    parser.add_argument("--replica", help="compare modeled reporting-week levels to the verified response")
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = response(args.ledger, args.store, read_spec(args.case), args.as_of)
        if args.verify_reference:
            result["reference_check"] = verify_reference(result, read_spec(args.verify_reference))
        if args.replica:
            result["replica_comparison"] = compare_replica(result, read_spec(args.replica))
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
