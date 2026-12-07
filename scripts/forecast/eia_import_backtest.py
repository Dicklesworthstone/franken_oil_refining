#!/usr/bin/env python3
"""Evaluate a monthly persistence benchmark for EIA-814 regional import-quality shares.

For each target month, decide at 00:00 UTC --lead-days before the month begins.
Use the most recent earlier report month visible at that instant and the latest
capture of that month visible then. Evaluate the target against its first
observed monthly workbook captured by --as-of. Complete observed shares can
be issued and scored independently for heavy, sour, and heavy-and-sour crude.

  python scripts/forecast/eia_import_backtest.py --first-month 2025-01 --last-month 2025-06 \
    --lead-days 1 --region 'PADD 3' --basis processing --heavy-below-api 22 --sour-above-pct 1 \
    --as-of 2025-11-01T00:00:00Z --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

FirstFetch timestamps govern every observation. This offline benchmark produces
no forecast registrations. Errors are in fractions of reported crude volume.
"""
import argparse
import datetime as dt
from fractions import Fraction
import json
import math
from pathlib import Path
import re
import sys

import eia_company_imports as company
import eia_vintages as archive
import forl_forecast as ff


METRICS = ("heavy", "sour", "heavy_and_sour")
EDITION = re.compile(re.escape(company.LANDING) + r"archive/([0-9]{4})/\1_([0-9]{2})/data/import\.xlsx")


def month_number(day):
    return day.year * 12 + day.month - 1


def schedule(first_month, last_month, lead_days, as_of):
    first = month_number(archive.period_date(first_month, "monthly"))
    last = month_number(archive.period_date(last_month, "monthly"))
    if last < first or type(lead_days) is not int or lead_days < 1:
        company.unsupported("provide an ordered monthly window and a positive whole-day lead")
    try:
        cutoff = ff.epoch(as_of)
    except (TypeError, ValueError):
        company.unsupported("evaluation cutoff must be a UTC instant")
    if cutoff > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="evaluation cutoff is in the future")
    rows = []
    for number in range(first, last + 1):
        year, month = divmod(number, 12)
        day = dt.date(year, month + 1, 1)
        try:
            decision = day - dt.timedelta(days=lead_days)
        except OverflowError:
            company.unsupported("decision falls outside the supported calendar")
        origin = decision.isoformat() + "T00:00:00Z"
        if ff.epoch(origin) > cutoff:
            raise ff.Refused(510, "lookahead_violation", 3, detail="decision falls after the evaluation cutoff")
        rows.append((day.isoformat()[:7], origin))
    return rows


def captures_by_month(ledger, last_month, as_of):
    """Read one ledger snapshot; retain eligible source instants, including revisions."""
    months = {}
    cutoff = ff.epoch(as_of)
    for receipt in archive.read_receipts(Path(ledger, "inputs.jsonl")):
        if (receipt.get("source_id"), receipt.get("format")) != (company.SOURCE, company.workbooks.FORMAT):
            continue
        url = receipt.get("url")
        match = EDITION.fullmatch(url) if isinstance(url, str) else None
        if match is None:
            continue
        period = match[1] + "-" + match[2]
        if company.source_url(period) != url or period > last_month:
            continue
        try:
            stamp = ff.epoch(receipt.get("utc"))
        except (TypeError, ValueError):
            company.unsupported("invalid EIA-814 capture completion time")
        if stamp <= cutoff:
            months.setdefault(period, {})[stamp] = receipt["utc"]
    return months


def backtest(ledger, store, first_month, last_month, lead_days, as_of, region, basis, heavy_below_api, sour_above_pct):
    origins = schedule(first_month, last_month, lead_days, as_of)
    if region not in (*company.PADD, "US") or basis not in ("processing", "entry"):
        company.unsupported("select US or PADD and specify the entry or processing geography")
    company.declared_cut(heavy_below_api, "API")
    company.declared_cut(sour_above_pct, "sulfur")
    captures = captures_by_month(ledger, last_month, as_of)
    cache = {}

    def snapshot(period, stamp):
        key = period, stamp
        if key not in cache:
            evidence = company.quality_as_of(ledger, store, captures[period][stamp], period, region, basis,
                                              heavy_below_api, sour_above_pct)
            cache[key] = {"period": period, "utc": evidence["archive"]["utc"], "blake3": evidence["archive"]["blake3"],
                          "reported_crude_receipts": evidence["reported_crude_receipts"], "shares": evidence["shares"]}
        return cache[key]

    totals = {metric: {"requested": len(origins), "issued": 0, "resolved_outcomes": 0, "scored": 0,
                       "absolute_error_sum": Fraction()} for metric in METRICS}
    rows = []
    for target, decision in origins:
        deadline = ff.epoch(decision)
        periods = [period for period, editions in captures.items() if period < target and min(editions) <= deadline]
        anchor = max(periods) if periods else None
        before = snapshot(anchor, max(t for t in captures[anchor] if t <= deadline)) if anchor else None
        after = snapshot(target, min(captures[target])) if target in captures else None
        scores = {}
        for metric in METRICS:
            predicted = before["shares"][metric]["share_of_all_receipts"] if before else None
            observed = after["shares"][metric]["share_of_all_receipts"] if after else None
            forecast_status = "Issued" if predicted is not None else "AnchorShareUnresolved" if before else "NoVisibleHistory"
            outcome_status = "Resolved" if observed is not None else "TargetShareUnresolved" if after else "TargetNotCaptured"
            error = None
            total = totals[metric]
            total["issued"] += int(predicted is not None)
            total["resolved_outcomes"] += int(observed is not None)
            if predicted is not None and observed is not None:
                error = abs(Fraction(observed) - Fraction(predicted))
                total["absolute_error_sum"] += error
                total["scored"] += 1
            scores[metric] = {"forecast_status": forecast_status, "outcome_status": outcome_status,
                              "forecast_share": predicted, "observed_share": observed,
                              "absolute_error": str(error) if error is not None else None}
        horizon = (month_number(archive.period_date(target, "monthly")) -
                   month_number(archive.period_date(anchor, "monthly"))) if anchor else None
        rows.append({"target_month": target, "decision_at": decision, "model_horizon_months": horizon,
                     "anchor": before, "outcome": after, "metrics": scores})
    for metrics in totals.values():
        error_sum = metrics.pop("absolute_error_sum")
        metrics["mean_absolute_error"] = str(error_sum / metrics["scored"]) if metrics["scored"] else None
    return {"schema": "forl.eia.import-quality-backtest.v1", "model": "PointPersistence", "source_id": company.SOURCE,
            "as_of": as_of, "lead_days": lead_days, "region": region, "geography": basis, "share_unit": "fraction",
            "heavy_api_gravity_below": heavy_below_api, "sour_sulfur_weight_pct_above": sour_above_pct,
            "availability_basis": "FirstFetch", "outcome_basis": "FirstObservedPayload",
            "qualification_asserted": False, "publication_authorized": False, "metrics": totals, "origins": rows}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for key in ("ledger", "store", "first-month", "last-month", "as-of", "region", "basis", "heavy-below-api",
                "sour-above-pct"):
        parser.add_argument("--" + key, required=True)
    parser.add_argument("--lead-days", type=int, required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        report = backtest(args.ledger, args.store, args.first_month, args.last_month, args.lead_days, args.as_of,
                          args.region, args.basis, args.heavy_below_api, args.sour_above_pct)
        print(json.dumps(report, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
