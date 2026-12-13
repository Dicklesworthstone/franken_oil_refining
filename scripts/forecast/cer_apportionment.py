#!/usr/bin/env python3
"""Retain and replay CER monthly pipeline nomination constraints (SRC:CA-12).

fetch downloads the fixed official CSV and its version-pinned data dictionary.
as-of selects the last completed, verified capture; history traces additions,
revisions and disappearances for one month. All commands require --ledger,
--store, --cores, --mem-gb and --wall-min. Reads require --as-of UTC and accept
exact --company, --pipeline and --key-point filters; history requires --period
YYYY-MM. Nomination rates remain 1000 m3/d. Apportionment remains a fraction
of one, despite the publisher's column title "Apportionment Percentage".

This is a rolling-file archive: an old observation date does not establish old
availability. Nothing here derives refinery receipts, pipeline throughput,
shipper allocations, forecast eligibility or gate qualification.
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
import tempfile
import urllib.error
import urllib.request
from decimal import Decimal, InvalidOperation

import eia_vintages as archive
import forl_forecast as ff

SOURCE = "SRC:CA-12"
BASE_URL = "https://www.cer-rec.gc.ca/open/energy/throughput-capacity/"
DATA_URL = BASE_URL + "apportionment.csv"
DICTIONARY_URL = BASE_URL + "oil-pipeline-apportionment-data-dictionary.csv"
FORMAT = "cer-apportionment-csv"
PARSER = "forl.cer-apportionment@1"
DICTIONARY_DIGEST = "blake3:4bf14d4064a7e9e0850d1e0dbec60be737c6b2fc761a43959f32200c4e571edd"
COLUMNS = ("Date", "Month", "Year", "Company", "Pipeline", "Key Point", "Latitude", "Longitude",
           "Original Nominations (1000 m3/d)", "Accepted Nominations (1000 m3/d)", "Apportionment Percentage")
MEASURES = {"Latitude": "latitude", "Longitude": "longitude",
            "Original Nominations (1000 m3/d)": "original_nominations",
            "Accepted Nominations (1000 m3/d)": "accepted_nominations",
            "Apportionment Percentage": "apportionment_fraction"}
DECIMAL = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?\Z")


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def source_policy():
    return {"source_id": SOURCE, "publisher": "Canada Energy Regulator", "dataset": "Oil Pipeline Apportionment",
            "source_url": DATA_URL, "tier": "A", "redistribution": "RA", "obligations": ["at:" + SOURCE],
            "licence": "Open Government Licence - Canada",
            "licence_url": "https://open.canada.ca/en/open-government-licence-canada/",
            "attribution": "Contains information licensed under the Open Government Licence – Canada. "
                           "Source: Canada Energy Regulator."}


def report(schema):
    return {"schema": schema, "source_id": SOURCE, "url": DATA_URL, "dictionary_url": DICTIONARY_URL,
            "parser": PARSER, "source_policy": source_policy(), "availability_basis": "FirstFetch",
            "observation_kind": "PipelineNominationConstraint", "qualification_asserted": False}


def month(period):
    if not isinstance(period, str) or not re.fullmatch(r"[0-9]{4}-[0-9]{2}", period):
        unsupported("period must be YYYY-MM")
    try:
        return dt.date.fromisoformat(period + "-01")
    except ValueError:
        unsupported("invalid calendar month")


def identity(row):
    return tuple(row[k] for k in ("period", "company", "pipeline", "key_point"))


def parse_payload(data, dictionary):
    """Use the published descriptor pinned to this parser; retain decimal spellings."""
    if ff.b3(dictionary) != DICTIONARY_DIGEST:
        unsupported("CER data dictionary changed; a new reviewed parser version is required")
    try:
        records = list(csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True))
    except (UnicodeError, csv.Error):
        unsupported("malformed CER CSV")
    if not records or tuple(records[0]) != COLUMNS:
        unsupported("CER columns differ from the pinned dictionary")
    rows, seen = [], set()
    for cells in records[1:]:
        if len(cells) != len(COLUMNS):
            unsupported("CER record has the wrong number of columns")
        raw = dict(zip(COLUMNS, cells))
        try:
            date = dt.date.fromisoformat(raw["Date"])
            if (date.day != 1 or date.isoformat() != raw["Date"]
                    or str(date.month) != raw["Month"] or str(date.year) != raw["Year"]):
                raise ValueError
        except ValueError:
            unsupported("CER Date, Month and Year do not identify the same calendar month")
        row = {"period": raw["Date"][:7], "company": raw["Company"], "pipeline": raw["Pipeline"],
               "key_point": raw["Key Point"], "observation_kind": "PipelineNominationConstraint",
               "nominations_unit": "1000 m3/d", "apportionment_unit": "fraction of nominated volume",
               "coordinates_unit": "decimal degrees", "source_policy": source_policy()}
        # Some official pipeline strings contain trailing CRLF. They are identity,
        # not formatting to silently trim or collapse into a different series.
        if any(not row[k].strip() for k in ("company", "pipeline", "key_point")):
            unsupported("CER company, pipeline and key point must be present")
        for column, field in MEASURES.items():
            value = raw[column]
            try:
                if value and (not DECIMAL.fullmatch(value) or not Decimal(value).is_finite()):
                    raise InvalidOperation
            except InvalidOperation:
                unsupported("invalid CER decimal in " + column)
            row[field] = value or None
        if any(row[k] is not None and Decimal(row[k]) < 0 for k in ("original_nominations", "accepted_nominations")):
            unsupported("CER nomination rates must be nonnegative")
        for field, low, high in (("latitude", -90, 90), ("longitude", -180, 180),
                                 ("apportionment_fraction", 0, 1)):
            if row[field] is not None and not low <= Decimal(row[field]) <= high:
                unsupported("CER value outside the source encoding range in " + field)
        key = identity(row)
        if key in seen:
            unsupported("duplicate CER company/pipeline/key-point/month identity")
        seen.add(key)
        rows.append(row)
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER CSV contains no observations")
    return dict(report("forl.cer.apportionment.v1"), rows=sorted(rows, key=identity))


def download(url, limit):
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": ff.UA}), timeout=120) as response:
            status, data = response.status, response.read(limit + 1)
            length, final_url = response.headers.get("Content-Length"), response.geturl()
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER fetch failed", url=url,
                         http_status=getattr(exc, "code", None)) from None
    if (status != 200 or final_url != url or len(data) > limit
            or (length is not None and (not length.isdigit() or int(length) != len(data)))):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="incomplete or redirected CER response", url=url)
    return data


def retain(data, store):
    loc = {"blake3": ff.b3(data), "bytes": len(data)}
    os.makedirs(store, exist_ok=True)
    dst = os.path.join(store, loc["blake3"][7:])
    with tempfile.NamedTemporaryFile(dir=store) as stage:
        stage.write(data)
        stage.flush()
        os.fsync(stage.fileno())
        try:
            os.link(stage.name, dst)
        except FileExistsError:
            archive.load_locator(loc, store)
    return loc


def fetch_input(ledger, store):
    dictionary = download(DICTIONARY_URL, 65536)
    data = download(DATA_URL, 32 * 1024 * 1024)
    completed = ff.iso(ff.now())  # Both complete response bodies are now known.
    normalized = parse_payload(data, dictionary)
    descriptor = dict(retain(dictionary, store), url=DICTIONARY_URL, http_status=200)
    row = {"source_id": SOURCE, "url": DATA_URL, "format": FORMAT, "parser": PARSER,
           "utc": completed, "time_basis": "response_complete", "availability_basis": "FirstFetch",
           "payload_kind": "ObservedPayload", "http_status": 200, **retain(data, store),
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
            unsupported("invalid CER completion instant in capture index")
        if stamp <= instant:
            candidates.setdefault(stamp, []).append(row)
    if not candidates:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no completed CER payload and dictionary capture exists by this cutoff")
    return candidates


def verified_capture(tied, store):
    loc = tied[0]
    for row in tied:
        if (row.get("time_basis") != "response_complete" or row.get("http_status") != 200
                or row.get("availability_basis") != "FirstFetch" or row.get("payload_kind") != "ObservedPayload"):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="CER capture lacks observed-payload completion evidence")
        if row.get("parser") != PARSER:
            unsupported("CER receipt requires a different parser version")
        descriptor = row.get("dictionary")
        if not isinstance(descriptor, dict) or descriptor.get("url") != DICTIONARY_URL or descriptor.get("http_status") != 200:
            unsupported("CER receipt lacks the official dictionary locator")
        if any(type(item.get("bytes")) is not int or item["bytes"] <= 0 for item in (row, descriptor)):
            unsupported("CER archive byte counts must be positive integers")
        if row.get("source_policy") != source_policy():
            raise ff.Refused(505, "digest_mismatch", 8, detail="CER receipt attribution differs from source policy")
        if any(row.get(k) != loc.get(k) for k in ("blake3", "bytes", "dictionary", "rows")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting CER captures at one completion instant")
    parsed = parse_payload(archive.load_locator(loc, store), archive.load_locator(loc["dictionary"], store))
    if type(loc.get("rows")) is not int or loc["rows"] != len(parsed["rows"]):
        raise ff.Refused(505, "digest_mismatch", 8, detail="CER row count differs from retained payload")
    return dict(parsed, archive=loc)


def selection(period=None, company=None, pipeline=None, key_point=None):
    if period is not None:
        month(period)
    filters = {k: v for k, v in dict(period=period, company=company, pipeline=pipeline, key_point=key_point).items()
               if v is not None}
    if any(not isinstance(value, str) or not value.strip() for value in filters.values()):
        unsupported("CER selectors must be nonempty exact strings")
    return filters


def matches(row, filters):
    return all(row[k] == v for k, v in filters.items())


def as_of(ledger, store, cutoff, *, period=None, company=None, pipeline=None, key_point=None):
    filters = selection(period, company, pipeline, key_point)
    captures = visible_captures(ledger, cutoff)
    result = verified_capture(captures[max(captures)], store)
    result["rows"] = [row for row in result["rows"] if matches(row, filters)]
    if not result["rows"]:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER observations match the selection")
    return dict(result, as_of=cutoff, selection=filters)


def same_observation(left, right):
    return all((left[k] is None and right[k] is None)
               or (left[k] is not None and right[k] is not None and Decimal(left[k]) == Decimal(right[k]))
               for k in MEASURES.values())


def history(ledger, store, cutoff, period, *, company=None, pipeline=None, key_point=None):
    filters = selection(period, company, pipeline, key_point)
    month(period)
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
            changes.append({"period": key[0], "company": key[1], "pipeline": key[2], "key_point": key[3],
                            "change": change, "before": before, "after": after, "capture": capture,
                            "previous_capture": previous_capture, "source_policy": source_policy()})
        previous, previous_capture = current, capture
    if not changes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER observations match the selection")
    return dict(report("forl.cer.apportionment-history.v1"), period=period, as_of=cutoff, selection=filters,
                captures_considered=len(captures), changes=changes)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch", "as-of", "history"))
    for name in ("ledger", "store"):
        parser.add_argument("--" + name, required=True)
    for name in ("as-of", "period", "company", "pipeline", "key-point"):
        parser.add_argument("--" + name)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        filters = dict(period=args.period, company=args.company, pipeline=args.pipeline, key_point=args.key_point)
        if args.command == "fetch":
            if args.as_of is not None or any(v is not None for v in filters.values()):
                unsupported("fetch captures the current complete official CSV; selection applies to reads")
            result = fetch_input(args.ledger, args.store)
        elif args.command == "as-of":
            result = as_of(args.ledger, args.store, args.as_of, **filters)
        else:
            result = history(args.ledger, args.store, args.as_of, **filters)
        print(json.dumps(result, sort_keys=True, ensure_ascii=False))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
