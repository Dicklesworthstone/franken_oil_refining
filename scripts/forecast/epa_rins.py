#!/usr/bin/env python3
"""Versioned EPA monthly RIN generation and renewable-fuel volume snapshots.

fetch captures a selected --edition YYYY-MM (or the latest official edition),
its catalogue link evidence and the complete monthly-production CSV. as-of
selects the newest edition visible by --as-of UTC, then its latest capture.
An older edition downloaded later never displaces a newer visible edition.
history --period YYYY-MM follows those effective snapshots in FirstFetch order.
Optional --d-code selects D3..D7 using the source's exact string code 3..7.

RIN_QUANTITY and BATCH_VOLUME remain distinct published measures. Omitted
months/codes stay absent, blank cells stay missing, and zero is an explicit zero.
These are reported generation quantities, not net generation or credit prices.
All commands require --ledger, --store, --cores, --mem-gb and --wall-min.
"""
import argparse
import calendar
import csv
import datetime as dt
import io
import json
import math
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from html.parser import HTMLParser

import cer_apportionment as storage  # Atomic content-addressed retention only.
import eia_vintages as archive
import forl_forecast as ff

SOURCE = "SRC:EPA-23"
FORMAT = "epa-rins-csv"
PARSER = "forl.epa-rins@1"
CATALOGUE_URL = "https://www.epa.gov/fuels-registration-reporting-and-compliance-help/spreadsheet-rin-generation-and-renewable-fuel"
TERMS_URL = "https://www.epa.gov/web-policies-and-procedures/epa-disclaimers"
COLUMNS = ("FUEL_CODE", "RIN_YEAR", "Production Month", "RIN_QUANTITY", "BATCH_VOLUME")
D_CODES = ("3", "4", "5", "6", "7")
MONTHS = {label: i for i, name in enumerate(calendar.month_name) if name
          for label in (name.lower(), name[:3].lower())}
MONTHS["sept"] = 9
MEASURES = {"RIN_QUANTITY": "rin_quantity", "BATCH_VOLUME": "batch_volume"}


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def period_date(value):
    try:
        if not isinstance(value, str) or not re.fullmatch(r"[0-9]{4}-[0-9]{2}", value):
            raise ValueError
        return dt.date.fromisoformat(value + "-01")
    except ValueError:
        unsupported("edition and production periods must be valid YYYY-MM months")


def source_policy():
    return {"source_id": SOURCE, "publisher": "U.S. Environmental Protection Agency",
            "dataset": "Monthly RIN generation and renewable fuel volume production",
            "source_url": CATALOGUE_URL, "tier": "A", "redistribution": "RA", "obligations": [],
            "rights_basis": "SRC:EPA-23 source catalogue: US federal work; public domain (17 USC 105); no key",
            "terms_url": TERMS_URL,
            "attribution": "Source: U.S. EPA, EPA Moderated Transaction System, monthly RIN generation "
                           "and renewable fuel volume production."}


def report(schema):
    return {"schema": schema, "source_id": SOURCE, "catalogue_url": CATALOGUE_URL, "parser": PARSER,
            "source_policy": source_policy(), "availability_basis": "FirstFetch",
            "observation_kind": "ReportedRinGeneration", "qualification_asserted": False}


def edition_from_url(url):
    if not isinstance(url, str):
        unsupported("EPA monthly snapshot requires a concrete official URL")
    parsed = urllib.parse.urlsplit(url)
    match = re.fullmatch(r"/(?:system/files/other-files|sites/default/files)/[0-9]{4}-[0-9]{2}/"
                         r"rindata[_-]([A-Za-z]+)([0-9]{4})(?:_0)?\.csv", parsed.path)
    if (parsed.scheme != "https" or parsed.netloc != "www.epa.gov" or parsed.query or parsed.fragment
            or not match or match[1].lower() not in MONTHS):
        unsupported("expected an official monthly rindata CSV path")
    edition = f"{match[2]}-{MONTHS[match[1].lower()]:02d}"
    period_date(edition)
    return edition


class CatalogueLinks(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.links, self.href, self.words = [], None, []

    def handle_starttag(self, tag, attrs):
        if tag == "a":
            self.href, self.words = dict(attrs).get("href"), []

    def handle_data(self, data):
        if self.href is not None:
            self.words.append(data)

    def handle_endtag(self, tag):
        if tag == "a" and self.href is not None:
            self.links.append((self.href, " ".join("".join(self.words).split())))
            self.href = None


def parse_catalogue(data):
    parser = CatalogueLinks()
    try:
        parser.feed(data.decode("utf-8-sig"))
        parser.close()
    except (UnicodeError, ValueError):
        unsupported("malformed EPA monthly catalogue")
    editions = {}
    for href, label in parser.links:
        url = urllib.parse.urljoin(CATALOGUE_URL, href)
        match = re.search(r"RIN generation and renewable fuel volume production by month from "
                          r"([A-Za-z]+) ([0-9]{4})(?:\b|$)", label, re.IGNORECASE)
        # Either the name or the label makes it an edition. If the other one does not fit, the page is refused: skipping the link
        # would pass an older edition off as the newest.
        if not match and not urllib.parse.urlsplit(url).path.rsplit("/", 1)[-1].startswith("rindata"):
            continue
        edition = edition_from_url(url)
        if (not match or match[1].lower() not in MONTHS
                or edition != f"{match[2]}-{MONTHS[match[1].lower()]:02d}"):
            unsupported("EPA catalogue label does not identify the linked monthly edition")
        if edition in editions and editions[edition] != url:
            unsupported("EPA catalogue contains conflicting links for one edition")
        editions[edition] = url
    if not editions:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="EPA catalogue contains no monthly production exports")
    return editions


def identity(row):
    return row["period"], row["d_code"]


def parse_payload(data, edition):
    period_date(edition)
    try:
        records = list(csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True))
    except (UnicodeError, csv.Error):
        unsupported("malformed EPA monthly production CSV")
    if not records or tuple(records[0]) != COLUMNS:
        unsupported("EPA monthly production columns differ from the versioned parser")
    rows, seen = [], set()
    for cells in records[1:]:
        if len(cells) != len(COLUMNS):
            unsupported("EPA monthly production record has the wrong number of columns")
        raw = dict(zip(COLUMNS, cells))
        if (raw["FUEL_CODE"] not in D_CODES or not re.fullmatch(r"[0-9]{4}", raw["RIN_YEAR"])
                or not re.fullmatch(r"[1-9]|1[0-2]", raw["Production Month"])):
            unsupported("invalid EPA D-code, RIN year or production month")
        period = f"{raw['RIN_YEAR']}-{int(raw['Production Month']):02d}"
        period_date(period)
        if period < "2010-07" or period > edition:
            unsupported("production month lies outside the EPA series or after the named edition")
        row = {"period": period, "d_code": raw["FUEL_CODE"], "rin_year": raw["RIN_YEAR"],
               "production_month": raw["Production Month"], "rin_unit": "RINs", "batch_volume_unit": "gallons",
               "observation_kind": "ReportedRinGeneration", "source_policy": source_policy()}
        for column, field in MEASURES.items():
            value = raw[column]
            if value and not re.fullmatch(r"[0-9]{1,32}", value):
                unsupported("EPA published counts and volumes must be unsigned decimal integers or blank")
            row[field] = value or None
        key = identity(row)
        if key in seen:
            unsupported("duplicate EPA D-code/RIN-year/production-month identity")
        seen.add(key)
        rows.append(row)
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="EPA monthly production CSV contains no observations")
    if max(row["period"] for row in rows) != edition:
        unsupported("EPA monthly CSV does not reach its named reporting edition")
    return dict(report("forl.epa.rins.v1"), edition=edition, rows=sorted(rows, key=identity))


def download(url, limit):
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": ff.UA}), timeout=120) as response:
            data, status = response.read(limit + 1), response.status
            length, final_url = response.headers.get("Content-Length"), response.geturl()
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="EPA fetch failed", url=url,
                         http_status=getattr(exc, "code", None)) from None
    if (status != 200 or final_url != url or len(data) > limit
            or (length is not None and (not length.isdigit() or int(length) != len(data)))):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="incomplete or redirected EPA response", url=url)
    return data


def completion_stamp(edition, completed):
    try:
        stamp = ff.epoch(completed)
    except ValueError:
        unsupported("EPA receipt requires a valid UTC completion instant")
    if edition >= completed[:7]:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="EPA reporting edition must be a completed month before capture")
    return stamp


def fetch_input(ledger, store, edition=None):
    if edition is not None:
        period_date(edition)
    catalogue = download(CATALOGUE_URL, 4 * 1024 * 1024)
    editions = parse_catalogue(catalogue)
    edition = max(editions) if edition is None else edition
    if edition not in editions:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="requested EPA edition is absent from the official catalogue")
    url = editions[edition]
    data = download(url, 32 * 1024 * 1024)
    completed = ff.iso(ff.now())
    completion_stamp(edition, completed)
    parsed = parse_payload(data, edition)
    catalogue_loc = dict(storage.retain(catalogue, store), url=CATALOGUE_URL, http_status=200)
    row = {"source_id": SOURCE, "url": url, "format": FORMAT, "parser": PARSER, "edition": edition,
           "utc": completed, "time_basis": "response_complete", "availability_basis": "FirstFetch",
           "payload_kind": "ObservedPayload", "http_status": 200, **storage.retain(data, store),
           "catalogue": catalogue_loc, "rows": len(parsed["rows"]), "source_policy": source_policy(),
           "store": "FORL_FORECAST_INPUTS (outside git)"}
    archive.append_receipt(os.path.join(ledger, "inputs.jsonl"), row)
    return row


def validate_receipt(row):
    if not isinstance(row, dict) or (row.get("source_id"), row.get("format"), row.get("parser")) != (SOURCE, FORMAT, PARSER):
        unsupported("EPA receipt source, format or parser differs from this adapter")
    if edition_from_url(row.get("url")) != row.get("edition"):
        unsupported("EPA receipt edition differs from its concrete monthly CSV URL")
    stamp = completion_stamp(row["edition"], row.get("utc"))
    if (row.get("time_basis") != "response_complete" or row.get("http_status") != 200
            or row.get("availability_basis") != "FirstFetch" or row.get("payload_kind") != "ObservedPayload"):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="EPA receipt lacks observed-payload completion evidence")
    catalogue = row.get("catalogue")
    if not isinstance(catalogue, dict) or catalogue.get("url") != CATALOGUE_URL or catalogue.get("http_status") != 200:
        unsupported("EPA receipt lacks the official monthly catalogue locator")
    if any(type(item.get("bytes")) is not int or item["bytes"] <= 0 for item in (row, catalogue)):
        unsupported("EPA archive byte counts must be positive integers")
    if row.get("source_policy") != source_policy():
        raise ff.Refused(505, "digest_mismatch", 8, detail="EPA receipt source policy differs from the declared classification")
    return stamp


def visible_captures(ledger, cutoff, *, edition=None):
    if edition is not None:
        period_date(edition)
    try:
        instant = ff.epoch(cutoff)
    except ValueError:
        unsupported("as-of must be a UTC instant")
    captures = {}
    for row in archive.read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if row.get("source_id") != SOURCE or row.get("format") != FORMAT:
            continue
        try:
            stamp = ff.epoch(row.get("utc"))
        except ValueError:
            unsupported("invalid EPA completion instant in capture index")
        if stamp <= instant and (edition is None or row.get("edition") == edition):
            validate_receipt(row)
            captures.setdefault(stamp, []).append(row)
    if not captures:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no completed EPA edition capture exists by this cutoff")
    return captures


def select_capture(captures):
    """Return tied receipts for newest visible edition, then its latest capture."""
    candidates = []
    for stamp, rows in captures.items():
        for row in rows:
            if validate_receipt(row) != stamp:
                unsupported("EPA capture grouping differs from receipt completion")
            candidates.append((row["edition"], stamp, row))
    if not candidates:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed", detail="no eligible EPA capture")
    edition, stamp = max((edition, stamp) for edition, stamp, _ in candidates)
    return [row for current, at, row in candidates if (current, at) == (edition, stamp)]


def verified_capture(tied, store):
    if not isinstance(tied, list) or not tied:
        unsupported("EPA verification requires complete tied capture receipts")
    loc = tied[0]
    first_stamp = validate_receipt(loc)
    for row in tied:
        stamp = validate_receipt(row)
        if stamp != first_stamp or row["edition"] != loc["edition"]:
            unsupported("EPA tied receipts must describe the same edition and completion instant")
        if any(row.get(k) != loc.get(k) for k in ("url", "blake3", "bytes", "catalogue", "rows")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting EPA captures at one completion instant")
    editions = parse_catalogue(archive.load_locator(loc["catalogue"], store))
    if editions.get(loc["edition"]) != loc["url"]:
        raise ff.Refused(505, "digest_mismatch", 8, detail="retained EPA catalogue does not bind the selected edition URL")
    parsed = parse_payload(archive.load_locator(loc, store), loc["edition"])
    if type(loc.get("rows")) is not int or loc["rows"] != len(parsed["rows"]):
        raise ff.Refused(505, "digest_mismatch", 8, detail="EPA row count differs from retained CSV")
    return dict(parsed, archive=loc)


def selection(period=None, d_code=None):
    if period is not None:
        period_date(period)
    if d_code is not None and d_code not in D_CODES:
        unsupported("select an exact D-code string from 3, 4, 5, 6 or 7")
    return {key: value for key, value in dict(period=period, d_code=d_code).items() if value is not None}


def matches(row, filters):
    return all(row[key] == value for key, value in filters.items())


def as_of(ledger, store, cutoff, *, edition=None, period=None, d_code=None):
    filters = selection(period, d_code)
    captures = visible_captures(ledger, cutoff, edition=edition)
    result = verified_capture(select_capture(captures), store)
    result["rows"] = [row for row in result["rows"] if matches(row, filters)]
    if not result["rows"]:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no EPA monthly observations match the selection")
    return dict(result, as_of=cutoff, selection=filters,
                selection_rule="NewestVisibleEditionThenLatestCapture", requested_edition=edition)


def same_observation(left, right):
    return all((left[key] is None and right[key] is None)
               or (left[key] is not None and right[key] is not None and int(left[key]) == int(right[key]))
               for key in MEASURES.values())


def evidence(loc):
    return {key: loc[key] for key in ("edition", "utc", "url", "blake3", "bytes", "catalogue")}


def history(ledger, store, cutoff, period, *, edition=None, d_code=None):
    """Trace effective as-of heads; backfilled older editions never fabricate revisions."""
    filters = selection(period, d_code)
    period_date(period)
    captures = visible_captures(ledger, cutoff, edition=edition)
    visible, snapshots, previous, changes, ignored = {}, {}, {}, [], []
    previous_capture = None
    for stamp in sorted(captures):
        group = captures[stamp]
        for current_edition in sorted({row["edition"] for row in group}):
            tied = [row for row in group if row["edition"] == current_edition]
            snapshots[stamp, current_edition] = verified_capture(tied, store)
        visible[stamp] = group
        selected = select_capture(visible)[0]
        for row in group:
            if row["edition"] < selected["edition"]:
                ignored.append(dict(evidence(row), reason="OlderThanVisibleEdition"))
        capture = evidence(selected)
        if capture == previous_capture:
            continue
        snapshot = snapshots[ff.epoch(selected["utc"]), selected["edition"]]
        current = {identity(row): row for row in snapshot["rows"] if matches(row, filters)}
        for key in sorted(previous.keys() | current.keys()):
            before, after = previous.get(key), current.get(key)
            change = "Appeared" if before is None else "Disappeared" if after is None else "Revised"
            if before is not None and after is not None and same_observation(before, after):
                continue
            changes.append({"period": key[0], "d_code": key[1], "change": change, "before": before, "after": after,
                            "capture": capture, "previous_capture": previous_capture, "source_policy": source_policy()})
        previous, previous_capture = current, capture
    if not changes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no EPA monthly observations match the selection")
    return dict(report("forl.epa.rins-history.v1"), period=period, as_of=cutoff, selection=filters,
                requested_edition=edition, selection_rule="NewestVisibleEditionThenLatestCapture",
                captures_considered=sum(len(group) for group in captures.values()), changes=changes,
                ignored_older_captures=ignored)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch", "as-of", "history"))
    for name in ("ledger", "store"):
        parser.add_argument("--" + name, required=True)
    for name in ("as-of", "edition", "period", "d-code"):
        parser.add_argument("--" + name)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0 for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "fetch":
            if any(value is not None for value in (args.as_of, args.period, args.d_code)):
                unsupported("fetch selects one full EPA edition; production filters apply to reads")
            result = fetch_input(args.ledger, args.store, args.edition)
        elif args.command == "as-of":
            result = as_of(args.ledger, args.store, args.as_of, edition=args.edition, period=args.period, d_code=args.d_code)
        else:
            result = history(args.ledger, args.store, args.as_of, args.period, edition=args.edition, d_code=args.d_code)
        print(json.dumps(result, sort_keys=True, ensure_ascii=False))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
