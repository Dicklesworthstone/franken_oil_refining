#!/usr/bin/env python3
"""Read historical WPSR series exclusively from verified archived-edition captures.

Capture editions with wpsr_releases.py first. This reader joins each edition's
current-week value; comparison columns and current API downloads cannot supply a
missing historical point. The requested selection mode and cutoff are required:
PubliclyAvailableAtTime uses the publisher release interval, while RecordedBySystem
uses the completed capture. Each returned point retains its source bundle and the
published value/unit alongside the normalized observation.

Example (all three resource bounds are required):
  wpsr_history.py --ledger forecasts/wk0 --store INPUT_STORE \
      --series PET.W_NA_YUP_R30_PER.W --as-of 2017-09-01T00:00:00Z \
      --mode PubliclyAvailableAtTime --cores 1 --mem-gb 1 --wall-min 1

Missing reporting weeks remain explicit gaps. This reader never fills or interpolates
them, and its output does not assert calibration or qualification.
"""
import argparse
import datetime as dt
import json
import math
import sys

import forl_forecast as ff
import wpsr_releases as wpsr


SCHEMA = "forl.wpsr.series.v1"


def history(ledger, store, series, as_of, mode, start=None, end=None, unit=None):
    """Verify retained evidence once, then select a vintage for each reporting week."""
    return history_from_verified(wpsr.releases(ledger, store), series, as_of, mode, start, end, unit)


def history_from_verified(bundles, series, as_of, mode, start=None, end=None, unit=None):
    """Reconstruct a series from an already verified, explicitly bounded inventory."""
    if not isinstance(series, str) or not series or any(ord(c) < 32 for c in series):
        wpsr.unsupported("a nonempty publisher series identifier is required")
    cutoff = wpsr.instant(as_of)
    if mode not in wpsr.MODES:
        wpsr.unsupported("historical series requires an explicit WPSR selection mode")
    if cutoff > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="historical series cutoff is in the future")
    first = wpsr.day(start) if start is not None else None
    last = wpsr.day(end) if end is not None else None
    if first is not None and last is not None and first > last:
        wpsr.unsupported("historical series start is after end")
    weeks = sorted({bundle["target_week"] for bundle in bundles
                    if (first is None or wpsr.day(bundle["target_week"]) >= first)
                    and (last is None or wpsr.day(bundle["target_week"]) <= last)})
    observations = []
    visible_editions = False
    identity = None
    for week in weeks:
        selected = wpsr.select_verified(bundles, week, as_of, mode, series=series)
        if selected is None:
            # Distinguish unavailable vintages from a visible edition that lacks
            # this series. Both conditions are errors if no usable point exists.
            visible_editions |= wpsr.select_verified(bundles, week, as_of, mode) is not None
            continue
        matches = [row for row in selected["rows"] if row["series"] == series]
        if len(matches) != 1:
            wpsr.unsupported("selected edition does not identify one current-week series value")
        row = matches[0]
        key = (row["unit"], row["region"], row["observation_kind"])
        if identity is not None and key != identity:
            wpsr.unsupported("historical series unit, region or observation meaning changed")
        identity = key
        if unit is not None and row["unit"] != unit:
            wpsr.unsupported("requested units differ from the verified publisher series")
        observations.append(dict(row, release_label=selected["release_label"],
                                 release_date=selected["release_date"],
                                 availability=selected["availability"],
                                 captured_utc=selected["captured_utc"], bundle=selected["bundle"]))
    if not observations:
        if visible_editions:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, series=series,
                             detail="visible archived editions do not contain the requested series")
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed", series=series,
                         detail="no verified reporting-week value is visible in the requested range")
    present = {wpsr.day(row["period"]) for row in observations}
    # Gaps describe reporting weeks, never an inferred release time. Keep explicit
    # requested boundaries, or the observed range when no boundary was supplied.
    lower, upper = first or min(present), last or max(present)
    cursor = lower + dt.timedelta(days=(4 - lower.weekday()) % 7)
    missing = []
    while cursor <= upper:
        if cursor not in present:
            missing.append(cursor.isoformat())
        cursor += dt.timedelta(days=7)
    return {"schema": SCHEMA, "source_id": wpsr.SOURCE, "series": series,
            "as_of": as_of, "mode": mode, "payload_kind": "ObservedPayload",
            "provenance": wpsr.provenance_of(row["table"] for row in observations), "qualification_asserted": False,
            "unit": identity[0], "region": identity[1], "observation_kind": identity[2],
            "count": len(observations), "observations": observations,
            "requested_range": {"start": start, "end": end}, "missing_reporting_weeks": missing}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "series", "as-of"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--mode", choices=wpsr.MODES, required=True)
    parser.add_argument("--start", help="inclusive reporting-week date bound")
    parser.add_argument("--end", help="inclusive reporting-week date bound")
    parser.add_argument("--unit", help="require this exact normalized publisher unit")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0
               for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2,
                             detail="positive cores, memory and wall time required")
        result = history(args.ledger, args.store, args.series, args.as_of, args.mode,
                         args.start, args.end, args.unit)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
