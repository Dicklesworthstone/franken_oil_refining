#!/usr/bin/env python3
"""Dictionary-bound CER regional refinery crude-run vintages (SRC:CA-13).

fetch retains the fixed official weekly CSV and data dictionary together.
as-of selects one complete FirstFetch snapshot by --as-of UTC; optional
--period YYYY-MM-DD and --region select published week-ending observations.
history requires --period and traces all published measures across captures.
All commands require --ledger, --store, --cores, --mem-gb and --wall-min.

Runs and published averages stay in thousand cubic metres per day; utilization
stays in percent, including valid values above 100. Historical rows in a current
download do not prove an earlier vintage. No forecast or gate is qualified here.
"""
import argparse
import csv
import datetime as dt
import io
import json
import math
import os
import re
import sys
from decimal import Decimal, InvalidOperation

import cer_apportionment as cer_io  # Shared CER HTTP/CAS mechanics, not its schema or source policy.
import eia_vintages as archive
import forl_forecast as ff

SOURCE = "SRC:CA-13"
BASE_URL = "https://www.cer-rec.gc.ca/open/imports-exports/"
DATA_URL = BASE_URL + "crude-runs-weekly.csv"
DICTIONARY_URL = BASE_URL + "crude-runs-data-dictionary.csv"
FORMAT = "cer-runs-csv"
PARSER = "forl.cer-runs@1"
DICTIONARY_DIGEST = "blake3:83f89a81dc89eefb9a9d22d168de2c35cd87cea7a9eb54cb4570acf957b086a2"
COLUMNS = ("Week End", "Week End Last Year", "Region", "Crude Volumes For The Week", "Percent Of Capacity",
           "4 Week Average", "4 Week Average Last Year", "YTD Average", "YTD Average Last Year", "Unit")
REGIONS = ("Ontario", "Quebec & Eastern Canada", "Western Canada")
RATE_UNIT = "thousand cubic metres per day"
MEASURES = {"Crude Volumes For The Week": "crude_runs", "Percent Of Capacity": "percent_of_capacity",
            "4 Week Average": "four_week_average", "4 Week Average Last Year": "four_week_average_last_year",
            "YTD Average": "ytd_average", "YTD Average Last Year": "ytd_average_last_year"}
DECIMAL = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?\Z")


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def source_policy():
    return {"source_id": SOURCE, "publisher": "Canada Energy Regulator", "dataset": "Refinery Crude Runs in Canada",
            "source_url": DATA_URL, "tier": "A", "redistribution": "RA", "obligations": ["at:" + SOURCE],
            "licence": "Open Government Licence - Canada",
            "licence_url": "https://open.canada.ca/en/open-government-licence-canada/",
            "attribution": "Contains information licensed under the Open Government Licence – Canada. "
                           "Source: Canada Energy Regulator."}


def report(schema):
    return {"schema": schema, "source_id": SOURCE, "url": DATA_URL, "dictionary_url": DICTIONARY_URL,
            "parser": PARSER, "source_policy": source_policy(), "availability_basis": "FirstFetch",
            "observation_kind": "RegionalRefineryCrudeRuns", "qualification_asserted": False}


def period_date(value):
    try:
        if not isinstance(value, str) or not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", value):
            raise ValueError
        return dt.date.fromisoformat(value)
    except ValueError:
        unsupported("period must be a valid YYYY-MM-DD week-ending date")


def publisher_date(value, field):
    try:
        if not re.fullmatch(r"[0-9]{2}/[0-9]{2}/[0-9]{4}", value):
            raise ValueError
        month, day, year = (int(part) for part in value.split("/"))
        return dt.date(year, month, day).isoformat()
    except ValueError:
        unsupported("invalid CER MM/DD/YYYY date in " + field)


def identity(row):
    return row["period"], row["region"]


def parse_payload(data, dictionary):
    """One shared parser for observation reads and dictionary-bound forecast inputs."""
    if ff.b3(dictionary) != DICTIONARY_DIGEST:
        unsupported("CER runs dictionary changed; a new reviewed parser version is required")
    try:
        records = list(csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True))
    except (UnicodeError, csv.Error):
        unsupported("malformed CER crude-runs CSV")
    if not records or tuple(records[0]) != COLUMNS:
        unsupported("CER crude-run columns differ from the pinned dictionary")
    rows, seen = [], set()
    for cells in records[1:]:
        if len(cells) != len(COLUMNS):
            unsupported("CER crude-run record has the wrong number of columns")
        raw = dict(zip(COLUMNS, cells))
        if raw["Region"] not in REGIONS or raw["Unit"] != RATE_UNIT:
            unsupported("CER crude-run region or rate unit differs from the pinned dictionary")
        row = {"period": publisher_date(raw["Week End"], "Week End"), "region": raw["Region"],
               "week_end_last_year": publisher_date(raw["Week End Last Year"], "Week End Last Year")
                   if raw["Week End Last Year"] else None,
               "rate_unit": RATE_UNIT, "capacity_unit": "%", "observation_kind": "RegionalRefineryCrudeRuns",
               "source_policy": source_policy()}
        # The published reference dates in early 1990 are not 52 weeks earlier.
        # Preserve them instead of synthesizing dates or recalculating averages.
        for column, field in MEASURES.items():
            value = raw[column]
            try:
                if value and (not DECIMAL.fullmatch(value) or not Decimal(value).is_finite() or Decimal(value) < 0):
                    raise InvalidOperation
            except InvalidOperation:
                unsupported("invalid nonnegative CER decimal in " + column)
            row[field] = value or None
        # Utilization is literal percent, not a fraction; observed >100 is valid.
        key = identity(row)
        if key in seen:
            unsupported("duplicate CER region/week identity")
        seen.add(key)
        rows.append(row)
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER crude-runs CSV contains no observations")
    return dict(report("forl.cer.runs.v1"), rows=sorted(rows, key=identity))


def fetch_input(ledger, store):
    dictionary = cer_io.download(DICTIONARY_URL, 65536)
    data = cer_io.download(DATA_URL, 32 * 1024 * 1024)
    completed = ff.iso(ff.now())
    normalized = parse_payload(data, dictionary)
    descriptor = dict(cer_io.retain(dictionary, store), url=DICTIONARY_URL, http_status=200)
    row = {"source_id": SOURCE, "url": DATA_URL, "format": FORMAT, "parser": PARSER,
           "utc": completed, "time_basis": "response_complete", "availability_basis": "FirstFetch",
           "payload_kind": "ObservedPayload", "http_status": 200, **cer_io.retain(data, store),
           "dictionary": descriptor, "rows": len(normalized["rows"]), "source_policy": source_policy(),
           "store": "FORL_FORECAST_INPUTS (outside git)"}
    archive.append_receipt(os.path.join(ledger, "inputs.jsonl"), row)
    return row


def visible_captures(ledger, cutoff):
    try:
        instant = ff.epoch(cutoff)
    except ValueError:
        unsupported("as-of must be a UTC instant")
    candidates = {}
    for row in archive.read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if (row.get("source_id"), row.get("format"), row.get("url")) != (SOURCE, FORMAT, DATA_URL):
            continue
        try:
            stamp = ff.epoch(row.get("utc"))
        except ValueError:
            unsupported("invalid CER crude-run completion instant in capture index")
        if stamp <= instant:
            candidates.setdefault(stamp, []).append(row)
    if not candidates:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no completed CER crude-run and dictionary capture exists by this cutoff")
    return candidates


def verified_capture(tied, store):
    """Verify complete locators, including direct callers in forecast build/replay."""
    if not isinstance(tied, list) or not tied or any(not isinstance(row, dict) for row in tied):
        unsupported("CER crude-run verification requires complete capture receipts")
    loc = tied[0]
    for row in tied:
        if (row.get("source_id"), row.get("format"), row.get("url")) != (SOURCE, FORMAT, DATA_URL):
            unsupported("CER crude-run receipt source, format or URL differs from this adapter")
        try:
            stamp = ff.epoch(row.get("utc"))
        except ValueError:
            unsupported("CER crude-run receipt requires a valid completion instant")
        if stamp != ff.epoch(loc["utc"]):
            unsupported("CER tied receipts must describe the same completion instant")
        if (row.get("time_basis") != "response_complete" or row.get("http_status") != 200
                or row.get("availability_basis") != "FirstFetch" or row.get("payload_kind") != "ObservedPayload"):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="CER crude-run receipt lacks observed-payload completion evidence")
        if row.get("parser") != PARSER:
            unsupported("CER crude-run receipt requires a different parser version")
        descriptor = row.get("dictionary")
        if not isinstance(descriptor, dict) or descriptor.get("url") != DICTIONARY_URL or descriptor.get("http_status") != 200:
            unsupported("CER crude-run receipt lacks the official dictionary locator")
        if any(type(item.get("bytes")) is not int or item["bytes"] <= 0 for item in (row, descriptor)):
            unsupported("CER crude-run archive byte counts must be positive integers")
        if row.get("source_policy") != source_policy():
            raise ff.Refused(505, "digest_mismatch", 8, detail="CER crude-run receipt attribution differs from source policy")
        if any(row.get(k) != loc.get(k) for k in ("blake3", "bytes", "dictionary", "rows")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting CER crude-run captures at one completion instant")
    parsed = parse_payload(archive.load_locator(loc, store), archive.load_locator(loc["dictionary"], store))
    if type(loc.get("rows")) is not int or loc["rows"] != len(parsed["rows"]):
        raise ff.Refused(505, "digest_mismatch", 8, detail="CER crude-run count differs from retained payload")
    return dict(parsed, archive=loc)


def selection(period=None, region=None):
    if period is not None:
        period_date(period)
    if region is not None and region not in REGIONS:
        unsupported("select an exact published CER region")
    return {k: v for k, v in dict(period=period, region=region).items() if v is not None}


def matches(row, filters):
    return all(row[k] == v for k, v in filters.items())


def as_of(ledger, store, cutoff, *, period=None, region=None):
    filters = selection(period, region)
    captures = visible_captures(ledger, cutoff)
    result = verified_capture(captures[max(captures)], store)
    result["rows"] = [row for row in result["rows"] if matches(row, filters)]
    if not result["rows"]:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER crude-run observations match the selection")
    return dict(result, as_of=cutoff, selection=filters)


def same_observation(left, right):
    return left["week_end_last_year"] == right["week_end_last_year"] and all(
        (left[k] is None and right[k] is None)
        or (left[k] is not None and right[k] is not None and Decimal(left[k]) == Decimal(right[k]))
        for k in MEASURES.values())


def history(ledger, store, cutoff, period, *, region=None):
    filters = selection(period, region)
    period_date(period)
    captures = visible_captures(ledger, cutoff)
    previous, previous_capture, changes = {}, None, []
    for stamp in sorted(captures):
        snapshot = verified_capture(captures[stamp], store)
        capture = {k: snapshot["archive"][k] for k in ("utc", "blake3", "bytes", "dictionary")}
        current = {identity(row): row for row in snapshot["rows"] if matches(row, filters)}
        for key in sorted(previous.keys() | current.keys()):
            before, after = previous.get(key), current.get(key)
            change = "Appeared" if before is None else "Disappeared" if after is None else "Revised"
            if before is not None and after is not None and same_observation(before, after):
                continue
            changes.append({"period": key[0], "region": key[1], "change": change, "before": before, "after": after,
                            "capture": capture, "previous_capture": previous_capture, "source_policy": source_policy()})
        previous, previous_capture = current, capture
    if not changes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER crude-run observations match the selection")
    return dict(report("forl.cer.runs-history.v1"), period=period, as_of=cutoff, selection=filters,
                captures_considered=len(captures), changes=changes)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch", "as-of", "history"))
    for name in ("ledger", "store"):
        parser.add_argument("--" + name, required=True)
    for name in ("as-of", "period", "region"):
        parser.add_argument("--" + name)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "fetch":
            if any(v is not None for v in (args.as_of, args.period, args.region)):
                unsupported("fetch captures the complete current CER file; selection applies to reads")
            result = fetch_input(args.ledger, args.store)
        elif args.command == "as-of":
            result = as_of(args.ledger, args.store, args.as_of, period=args.period, region=args.region)
        else:
            result = history(args.ledger, args.store, args.as_of, args.period, region=args.region)
        print(json.dumps(result, sort_keys=True, ensure_ascii=False))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
