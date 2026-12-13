#!/usr/bin/env python3
"""Capture, replay and compare CER-CA11 monthly pipeline flow and capacity.

fetch --pipeline mainline|keystone|trans-mountain|line9 retains one official
CSV and its pinned dictionary. as-of selects the latest completed capture;
history --period YYYY-MM tracks source revisions without filling missing data.
utilization reports only explicitly supported complete product partitions at
one capacity point. Reported capacity differences are not physical spare
capacity, and pipeline flows are not inferred refinery receipts.
"""
import argparse
import csv
import datetime as dt
from decimal import Decimal, InvalidOperation, ROUND_HALF_EVEN, localcontext
from fractions import Fraction
import io
import json
import math
import os
import re
import sys

import cer_apportionment as cer_io
import eia_vintages as archive
import forl_forecast as ff

SOURCE = "SRC:CA-11"
FORMAT = "cer-throughput-csv"
PARSER = "forl.cer-throughput@1"
BASE_URL = "https://www.cer-rec.gc.ca/open/energy/throughput-capacity/"
DICTIONARY_URL = BASE_URL + "oil-pipeline-data-dictionary.csv"
DICTIONARY_DIGEST = "blake3:68810277648b2d6cf58869285f0c758a3c3f81fbf719aa51b7dc0b5274330fc8"
CATALOGUE_URL = "https://open.canada.ca/data/en/dataset/dc343c43-a592-4a27-8ee7-c77df56afb34"
LICENCE_URL = "https://open.canada.ca/en/open-government-licence-canada/"
UNIT = "1000 m3/d"
PREFIX = ("Date", "Month", "Year", "Company", "Pipeline", "Key Point", "Latitude", "Longitude",
          "Direction Of Flow", "Trade Type", "Product", "Throughput (1000 m3/d)")
SERVICE_COLUMNS = ("Committed Volumes (1000 m3/d)", "Uncommitted Volumes (1000 m3/d)")
SUFFIX = ("Nameplate Capacity (1000 m3/d)", "Available Capacity (1000 m3/d)", "Reason For Variance")
COLUMNS = PREFIX + SUFFIX
SERVICE_SCHEMA = PREFIX + SERVICE_COLUMNS + SUFFIX
DATASETS = {
    "mainline": {"file": "enbridge-mainline-throughput-and-capacity.csv",
                 "pipeline": "Enbridge Canadian Mainline system", "columns": COLUMNS},
    "keystone": {"file": "keystone-throughput-and-capacity.csv",
                 "pipeline": "Keystone pipeline", "columns": SERVICE_SCHEMA},
    "trans-mountain": {"file": "trans-mountain-throughput-and-capacity.csv",
                       "pipeline": "Trans Mountain pipeline", "columns": SERVICE_SCHEMA},
    "line9": {"file": "enbridge-line9-throughput-and-capacity.csv",
              "pipeline": "Enbridge Line 9 pipeline", "columns": COLUMNS},
}
MEASURES = {"Throughput (1000 m3/d)": "throughput",
            "Committed Volumes (1000 m3/d)": "committed_volume",
            "Uncommitted Volumes (1000 m3/d)": "uncommitted_volume",
            "Nameplate Capacity (1000 m3/d)": "nameplate_capacity",
            "Available Capacity (1000 m3/d)": "available_capacity"}
NUMERIC = tuple(MEASURES.values()) + ("latitude", "longitude")
IDENTITY = ("period", "company", "pipeline", "key_point", "direction", "trade_type", "product")
HASKETT = "International boundary at or near Haskett, Manitoba"
LINE9_PRODUCT = "aggregate of heavy, medium, light crude petroleum"
# Each tuple is a disjoint published direction/trade/product slot at one point.
# Unknown or incomplete partitions produce unavailable results, never partial totals.
PARTITIONS = {
    ("mainline", "ex-Gretna"): {
        ("east", "export", "domestic light / ngl"), ("east", "import", "foreign light"),
        ("east", "intracanada", "domestic light / ngl"),
        ("east", "intracanada / export", "domestic heavy")},
    ("mainline", "Into-Sarnia"): {
        ("east", "import", "foreign light"), ("east", "intracanada / export", "domestic heavy"),
        ("east", "intracanada / export", "domestic light / ngl")},
    ("keystone", HASKETT): {("south", "export", "domestic heavy"), ("south", "export", "domestic light")},
    ("line9", "system"): {("east", "intracanada", LINE9_PRODUCT)},
}


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def specification(dataset):
    if not isinstance(dataset, str) or dataset not in DATASETS:
        unsupported("select an explicit CER pipeline dataset")
    return DATASETS[dataset]


def source_url(dataset):
    return BASE_URL + specification(dataset)["file"]


def month(value):
    try:
        if not isinstance(value, str) or not re.fullmatch(r"[0-9]{4}-[0-9]{2}", value):
            raise ValueError
        return dt.date.fromisoformat(value + "-01")
    except ValueError:
        unsupported("reporting period must be a valid YYYY-MM month")


def number(value, field, *, signed=False):
    if value == "":
        return None
    if (not isinstance(value, str) or len(value) > 128
            or not re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?", value)):
        unsupported("invalid CER numerical value in " + field)
    try:
        parsed = Decimal(value)
        if not parsed.is_finite() or abs(parsed.as_tuple().exponent) > 1000 or (not signed and parsed < 0):
            raise InvalidOperation
    except InvalidOperation:
        unsupported("invalid CER numerical value in " + field)
    return value


def source_policy():
    return {"source_id": SOURCE, "publisher": "Canada Energy Regulator",
            "dataset": "Pipeline Throughput and Capacity Data (Guide BB)",
            "source_url": CATALOGUE_URL, "tier": "A", "redistribution": "RA",
            "obligations": ["at:SRC:CA-11"], "licence": "Open Government Licence - Canada",
            "licence_url": LICENCE_URL,
            "attribution": "Contains information licensed under the Open Government Licence – Canada."}


def report(schema, dataset):
    return {"schema": schema, "source_id": SOURCE, "dataset": dataset, "url": source_url(dataset),
            "parser": PARSER, "source_policy": source_policy(), "availability_basis": "FirstFetch",
            "unit": UNIT, "observation_kind": "PipelineThroughputAndCapacity", "qualification_asserted": False}


def identity(row):
    return tuple(row[field] for field in IDENTITY)


def parse_payload(data, dictionary, dataset):
    spec = specification(dataset)
    if ff.b3(dictionary) != DICTIONARY_DIGEST:
        unsupported("CER oil-pipeline dictionary differs from the versioned parser")
    try:
        records = list(csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True))
    except (UnicodeError, csv.Error):
        unsupported("malformed CER pipeline CSV")
    if not records or tuple(records[0]) != spec["columns"]:
        unsupported("CER pipeline columns differ from the dataset's versioned schema")
    rows, seen = [], set()
    for cells in records[1:]:
        if len(cells) != len(spec["columns"]):
            unsupported("CER pipeline record has the wrong number of columns")
        raw = dict(zip(spec["columns"], cells))
        period = raw["Date"][:7]
        date = month(period)
        if (raw["Date"] != date.isoformat() or raw["Year"] != f"{date.year:04d}"
                or raw["Month"] != str(date.month)):
            unsupported("CER Date, Month and Year must identify the same calendar month")
        if not raw["Company"].strip() or not raw["Key Point"].strip() or raw["Pipeline"].strip() != spec["pipeline"]:
            unsupported("CER company, key point or pipeline identity is invalid for this dataset")
        row = {"period": period, "reported_date": raw["Date"], "reported_month": raw["Month"],
               "reported_year": raw["Year"], "company": raw["Company"], "pipeline": raw["Pipeline"].strip(),
               "pipeline_raw": raw["Pipeline"], "key_point": raw["Key Point"],
               "direction": raw["Direction Of Flow"], "trade_type": raw["Trade Type"], "product": raw["Product"],
               "reason_for_variance": raw["Reason For Variance"], "unit": UNIT, "dataset": dataset,
               "source_policy": source_policy(), "observation_kind": "PipelineThroughputAndCapacity"}
        for column, field in MEASURES.items():
            row[field] = number(raw[column], column) if column in raw else None
        row["published_measures"] = [field for column, field in MEASURES.items() if column in raw]
        for column, field, bound in (("Latitude", "latitude", 90), ("Longitude", "longitude", 180)):
            row[field] = number(raw[column], column, signed=True)
            if row[field] is not None and not -bound <= Decimal(row[field]) <= bound:
                unsupported("CER coordinate is outside its geographical range")
        key = identity(row)
        if key in seen:
            unsupported("duplicate CER month/company/pipeline/point/direction/trade/product identity")
        seen.add(key)
        rows.append(row)
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER pipeline CSV has no records")
    return dict(report("forl.cer.throughput.v1", dataset), rows=sorted(rows, key=identity))


def fetch_input(ledger, store, dataset):
    url = source_url(dataset)
    dictionary = cer_io.download(DICTIONARY_URL, 65536)
    data = cer_io.download(url, 32 * 1024 * 1024)
    completed = ff.iso(ff.now())
    parsed = parse_payload(data, dictionary, dataset)
    completed_periods(parsed, completed)
    row = {"source_id": SOURCE, "dataset": dataset, "url": url, "format": FORMAT, "parser": PARSER,
           "utc": completed, "time_basis": "response_complete", "availability_basis": "FirstFetch",
           "payload_kind": "ObservedPayload", "http_status": 200, **cer_io.retain(data, store),
           "dictionary": dict(cer_io.retain(dictionary, store), url=DICTIONARY_URL, http_status=200),
           "rows": len(parsed["rows"]), "source_policy": source_policy(), "store": "FORL_FORECAST_INPUTS (outside git)"}
    archive.append_receipt(os.path.join(ledger, "inputs.jsonl"), row)
    return row


def completed_periods(parsed, completed):
    if any(row["period"] >= completed[:7] for row in parsed["rows"]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="CER reporting months must be complete before the capture month")


def validate_receipt(row):
    if not isinstance(row, dict) or (row.get("source_id"), row.get("format"), row.get("parser")) != (SOURCE, FORMAT, PARSER):
        unsupported("CER pipeline receipt source, format or parser differs")
    if row.get("url") != source_url(row.get("dataset")):
        unsupported("CER dataset and concrete source URL differ")
    try:
        instant = ff.epoch(row.get("utc"))
    except ValueError:
        unsupported("CER receipt requires a valid UTC completion instant")
    if (row.get("time_basis") != "response_complete" or row.get("availability_basis") != "FirstFetch"
            or row.get("payload_kind") != "ObservedPayload" or row.get("http_status") != 200):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="CER receipt lacks observed-payload completion evidence")
    descriptor = row.get("dictionary")
    if (not isinstance(descriptor, dict) or descriptor.get("url") != DICTIONARY_URL
            or descriptor.get("blake3") != DICTIONARY_DIGEST or descriptor.get("http_status") != 200):
        unsupported("CER receipt lacks its pinned oil-pipeline dictionary")
    if any(type(item.get("bytes")) is not int or item["bytes"] <= 0 for item in (row, descriptor)):
        unsupported("CER archive byte counts must be positive integers")
    if row.get("source_policy") != source_policy():
        raise ff.Refused(505, "digest_mismatch", 8, detail="CER source policy differs from its classification")
    return instant


def visible_captures(ledger, cutoff, dataset):
    source_url(dataset)
    try:
        instant = ff.epoch(cutoff)
    except ValueError:
        unsupported("as-of must be a UTC instant")
    captures = {}
    for row in archive.read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if row.get("source_id") != SOURCE or row.get("format") != FORMAT or row.get("dataset") != dataset:
            continue
        try:
            stamp = ff.epoch(row.get("utc"))
        except ValueError:
            unsupported("invalid CER completion instant in capture index")
        if stamp <= instant:
            validate_receipt(row)
            captures.setdefault(stamp, []).append(row)
    if not captures:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no completed CER pipeline capture exists by the cutoff")
    return captures


def verified_capture(tied, store):
    if not isinstance(tied, list) or not tied:
        unsupported("CER verification requires complete tied capture receipts")
    loc = tied[0]
    first = validate_receipt(loc)
    for other in tied:
        if validate_receipt(other) != first or other["dataset"] != loc["dataset"]:
            unsupported("CER tied receipts must describe one dataset and completion instant")
        if any(other.get(key) != loc.get(key) for key in ("url", "blake3", "bytes", "dictionary", "rows")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting CER captures at one completion instant")
    parsed = parse_payload(archive.load_locator(loc, store),
                           archive.load_locator(loc["dictionary"], store), loc["dataset"])
    if type(loc.get("rows")) is not int or loc["rows"] != len(parsed["rows"]):
        raise ff.Refused(505, "digest_mismatch", 8, detail="CER receipt row count differs from retained CSV")
    completed_periods(parsed, loc["utc"])
    return dict(parsed, archive=loc)


def selection(period=None, key_point=None, company=None, product=None, trade_type=None, direction=None):
    if period is not None:
        month(period)
    filters = {key: value for key, value in locals().items() if value is not None}
    if any(not isinstance(value, str) for value in filters.values()):
        unsupported("CER observation filters must use exact source strings")
    return filters


def matches(row, filters):
    return all(row[key] == value for key, value in filters.items())


def as_of(ledger, store, cutoff, dataset, **filters):
    filters = selection(**filters)
    captures = visible_captures(ledger, cutoff, dataset)
    result = verified_capture(captures[max(captures)], store)
    result["rows"] = [row for row in result["rows"] if matches(row, filters)]
    if not result["rows"]:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER observations match the selection")
    return dict(result, as_of=cutoff, selection=filters)


def same_observation(before, after):
    for key in before:
        left, right = before[key], after[key]
        if key in NUMERIC and left is not None and right is not None:
            if Decimal(left) != Decimal(right):
                return False
        elif left != right:
            return False
    return True


def evidence(loc):
    return {key: loc[key] for key in ("dataset", "url", "utc", "blake3", "bytes", "dictionary")}


def history(ledger, store, cutoff, dataset, period, **filters):
    month(period)
    filters = selection(period=period, **filters)
    captures = visible_captures(ledger, cutoff, dataset)
    previous, previous_capture, changes = {}, None, []
    for stamp in sorted(captures):
        parsed = verified_capture(captures[stamp], store)
        current = {identity(row): row for row in parsed["rows"] if matches(row, filters)}
        capture = evidence(parsed["archive"])
        for key in sorted(previous.keys() | current.keys()):
            before, after = previous.get(key), current.get(key)
            if before is not None and after is not None and same_observation(before, after):
                continue
            changes.append({"identity": dict(zip(IDENTITY, key)),
                            "change": "Appeared" if before is None else "Disappeared" if after is None else "Revised",
                            "before": before, "after": after, "capture": capture,
                            "previous_capture": previous_capture, "source_policy": source_policy()})
        previous, previous_capture = current, capture
    if not changes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no CER observations match the history selection")
    return dict(report("forl.cer.throughput-history.v1", dataset), period=period, as_of=cutoff, selection=filters,
                captures_considered=sum(map(len, captures.values())), changes=changes)


def rational(value):
    return Fraction(Decimal(value))


def decimal_display(value):
    with localcontext() as context:
        context.prec = max(50, len(str(abs(value.numerator))) + len(str(value.denominator)) + 10)
        result = Decimal(value.numerator) / Decimal(value.denominator)
        return format(result.quantize(Decimal("0.000001"), rounding=ROUND_HALF_EVEN), "f")


def utilization(ledger, store, cutoff, dataset, *, period=None, key_point=None, company=None):
    parsed = as_of(ledger, store, cutoff, dataset, period=period, key_point=key_point, company=company)
    groups = {}
    for row in parsed["rows"]:
        key = tuple(row[name] for name in ("period", "company", "pipeline", "key_point"))
        groups.setdefault(key, []).append(row)
    output = []
    for key, rows in sorted(groups.items()):
        result = {**dict(zip(("period", "company", "pipeline", "key_point"), key)),
                  "status": "Unavailable", "unit": UNIT, "capacity_basis": "ReportedAvailableCapacity",
                  "source_policy": source_policy(), "components": rows, "physical_spare_capacity_asserted": False}
        expected = PARTITIONS.get((dataset, key[-1]))
        if expected is None:
            result["reason"] = ("MissingThroughputAtCapacityPoint" if all(row["throughput"] is None for row in rows)
                                else "MissingAvailableCapacity" if all(row["available_capacity"] is None for row in rows)
                                else "UnsupportedProductPartition")
            output.append(result)
            continue
        auxiliary = [row for row in rows if dataset == "keystone"
                     and (row["direction"], row["trade_type"], row["product"]) == ("", "", "total")]
        components = [row for row in rows if row not in auxiliary]
        actual = {(row["direction"], row["trade_type"], row["product"]) for row in components}
        result["expected_partition"] = [list(slot) for slot in sorted(expected)]
        result["missing_partition"] = [list(slot) for slot in sorted(expected - actual)]
        result["unexpected_partition"] = [list(slot) for slot in sorted(actual - expected)]
        reason = None
        if actual != expected or any(row["throughput"] is not None for row in auxiliary):
            reason = "IncompleteOrAmbiguousProductPartition"
        elif any(row["throughput"] is None for row in components):
            reason = "MissingThroughput"
        elif len({(row["latitude"], row["longitude"]) for row in components}) != 1:
            reason = "ConflictingPointCoordinates"
        elif any(row["available_capacity"] is None for row in components):
            reason = "MissingAvailableCapacity"
        else:
            capacities = {rational(row["available_capacity"]) for row in rows if row["available_capacity"] is not None}
            if len(capacities) != 1:
                reason = "ConflictingAvailableCapacity"
            elif not next(iter(capacities)):
                reason = "ZeroAvailableCapacity"
        if reason:
            result["reason"] = reason
        else:
            total = sum((rational(row["throughput"]) for row in components), Fraction())
            capacity = next(iter(capacities))
            ratio = total / capacity
            difference = capacity - total
            result.update(status="Available", throughput=str(total), available_capacity=str(capacity),
                          utilization_fraction=str(ratio), utilization_percent=decimal_display(100 * ratio),
                          reported_capacity_difference=str(difference), capacity_count=1,
                          throughput_component_count=len(components), service_rows_excluded=len(auxiliary))
        output.append(result)
    return dict(report("forl.cer.pipeline-utilization.v1", dataset), as_of=cutoff, archive=parsed["archive"],
                selection=parsed["selection"], rows=output, partition_version="forl.cer.point-products@1",
                interpretation="Reported flow / reported available capacity at one point; no physical spare-capacity inference",
                qualification_asserted=False)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch", "as-of", "history", "utilization"))
    parser.add_argument("--pipeline", required=True, choices=tuple(DATASETS))
    for name in ("ledger", "store"):
        parser.add_argument("--" + name, required=True)
    for name in ("as-of", "period", "key-point", "company", "product", "trade-type", "direction"):
        parser.add_argument("--" + name)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        filters = {name: getattr(args, name) for name in ("period", "key_point", "company", "product", "trade_type", "direction")
                   if getattr(args, name) is not None}
        if args.command == "fetch":
            if filters or args.as_of is not None:
                unsupported("fetch captures a complete dataset; observation filters apply to reads")
            result = fetch_input(args.ledger, args.store, args.pipeline)
        elif args.command == "as-of":
            result = as_of(args.ledger, args.store, args.as_of, args.pipeline, **filters)
        elif args.command == "history":
            period = filters.pop("period", None)
            result = history(args.ledger, args.store, args.as_of, args.pipeline, period, **filters)
        else:
            if any(key in filters for key in ("product", "trade_type", "direction")):
                unsupported("utilization requires an entire point product partition")
            result = utilization(args.ledger, args.store, args.as_of, args.pipeline, **filters)
        print(json.dumps(result, sort_keys=True, ensure_ascii=False))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
