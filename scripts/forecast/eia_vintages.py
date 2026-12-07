#!/usr/bin/env python3
"""EIA API-v2 petroleum, crude-import and Internal market vintages (BD-312 / BD-062).

fetch --url URL --source-id SRC:EIA-03|SRC:EIA-04|SRC:EIA-09|SRC:EIA-13|SRC:EIA-15|SRC:EIA-17 --ledger DIR --store DIR
      reads EIA_API_KEY from the environment. URLs stored in questions and logs
      omit that key. Each complete response is retained under its BLAKE3 digest
      and indexed in the existing forecast inputs.jsonl. Incomplete paginated
      responses refuse because the API provides no immutable-release token.
as-of --url URL --source-id ID --ledger DIR --store DIR --as-of UTC
      emits the last complete payload captured by that instant. Optional --series,
      --period and repeated --facet FIELD VALUE select normalized observations.
      Monthly imports retain their origin/destination/grade keys and represent
      imported receipts by customs month in thousand barrels. Monthly EIA-13
      ptb/pipe/tb/rail rows identify both the origin and destination PADD;
      netr rows give signed net receipts from other PADDs for one reporting PADD.
      SRC:EIA-15 admits daily pri/spt spot quotes; SRC:EIA-17 admits weekly pri/gnd
      retail prices. Both remain Internal. Spot reads need an evidenced Analyze
      grant for --principal, --purpose and --territory covering the exact query
      and selected payloads. See docs/forecast/market_tapes.md.

history --url URL --source-id ID --ledger DIR --store DIR --period PERIOD --as-of UTC
      traces additions, revisions and disappearances for the selected period across
      complete archive captures. Each change cites the current and previous payload.
      Times describe when this archive observed a change. Equal decimal spellings
      such as 92 and 92.0 count as the same value. Series and facet filters apply.

import-mix --source-id SRC:EIA-09 --period YYYY-MM --as-of UTC
      With --facet destinationType RP --facet destinationId RP_3 (for example),
      read one archived month of refinery-PADD, port-PADD or national receipts.
      Capture CTY and WORLD origins with every grade. Exact country and grade shares
      use total reported imported receipts at that destination as their denominator.
      Country-by-grade cells also report each supplier's share of that grade and
      the grade's share of that supplier's receipts at the selected destination.
      --compare-period YYYY-MM compares an earlier month in the same capture. It
      reports volume and share-point changes and adjusts daily rates for month length.

padd-flows --source-id SRC:EIA-13 --period YYYY-MM --padd R30 --facet product EPC0
      Compute bilateral receipts, shipments and net receipts from one archived
      monthly ptb, pipe, tb or rail table. Complete regional balances require all
      four counterparties on each side; observed subtotals and gaps are explicit.
      --compare-period compares calendar-day rates as well as monthly volumes.
      For ptb (all modes), supply --net-receipts-url with a captured netr URL to
      compare the calculated regional balance with EIA's signed net receipts.
      Each receipt is selected independently at the same as-of instant.
      Add repeatable --component-url captures (pipe, tb, rail) to ptb for each
      counterparty's mode volumes and shares. Complete panels report the signed
      difference between the all-mode volume and the sum of its three modes.

All commands require --cores, --mem-gb and --wall-min. Availability is FirstFetch
at response completion. Every revision remains in the archive. An older valid
period alone supplies no evidence of an earlier release.

WK0 questions opt in with input_format="eia-api-v2", eia_series and eia_units.
Their matching top-level inputs entries use format="eia-api-v2". The existing
fetch, build, replay and observed-scoring commands then use these payloads.
"""
import argparse
import calendar
import contextlib
import datetime as dt
import fcntl
import json
import math
import os
import re
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from decimal import Decimal, InvalidOperation

import eia_import_mix as imports
import eia_market_rights as market
import eia_movements as movements
import forl_forecast as ff

FORMAT = "eia-api-v2"
PARSER = "forl.eia-api-v2@1"
SOURCES = {"SRC:EIA-03": "weekly", "SRC:EIA-04": "monthly", "SRC:EIA-09": "monthly",
           "SRC:EIA-13": "monthly", "SRC:EIA-15": "daily", "SRC:EIA-17": "weekly"}
PRICE_ROUTES = {"SRC:EIA-15": "/v2/petroleum/pri/spt/data", "SRC:EIA-17": "/v2/petroleum/pri/gnd/data"}
PETROLEUM_KEYS = ("duoarea", "product", "process")
IMPORT_KEYS = ("originId", "originType", "destinationId", "destinationType", "gradeId")
MISSING = {None, "", "NA", "N/A", "--"}


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def query(url, source_id):
    if source_id not in SOURCES:
        unsupported("unsupported EIA source")
    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc != "api.eia.gov" or parsed.fragment:
        unsupported("expected an HTTPS api.eia.gov URL without credentials or fragments")
    path = parsed.path.rstrip("/")
    if source_id in PRICE_ROUTES:
        valid = path == PRICE_ROUTES[source_id]
        measure = "value"
    elif source_id == "SRC:EIA-09":
        valid = path == "/v2/crude-oil-imports/data"
        measure = "quantity"
    else:
        route = re.fullmatch(r"/v2/petroleum/([a-z0-9-]+/[a-z0-9-]+)/data", path)
        weekly_routes = {"sum/sndw", "pnp/wiup", "stoc/wstk", "move/wkly", "move/wimpc", "cons/wpsup"}
        if source_id == "SRC:EIA-13":
            valid = bool(route) and route[1] in {"move/" + table for table in movements.TABLES}
        elif source_id == "SRC:EIA-03":
            valid = bool(route) and route[1] in weekly_routes
        else:
            valid = bool(route) and route[1].split("/")[0] in {"pnp", "sum", "stoc"}
        measure = "value"
    if not valid:
        unsupported("route does not match the EIA source")
    params = urllib.parse.parse_qs(parsed.query, keep_blank_values=True)
    if any(k.lower() == "api_key" for k in params):
        unsupported("supply the API key through EIA_API_KEY")
    if params.get("frequency") != [SOURCES[source_id]]:
        unsupported("query frequency does not match the source")
    data = params.get("data[0]", params.get("data[]"))
    if data != [measure] or any(re.fullmatch(r"data\[[1-9][0-9]*\]", k) for k in params):
        unsupported("query must request exactly one supported measure")
    if params.get("offset", ["0"]) != ["0"]:
        unsupported("offset captures cannot establish a complete payload vintage")
    return parsed, params, measure


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            unsupported("duplicate JSON member in EIA response")
        result[key] = value
    return result


def text_field(row, field):
    value = row.get(field)
    if not isinstance(value, str) or not value or any(ord(c) < 32 for c in value):
        unsupported(f"missing or non-string EIA field {field}")
    return value


def period_date(period, frequency):
    if not isinstance(period, str):
        unsupported("period must be a string")
    try:
        if frequency == "monthly" and re.fullmatch(r"\d{4}-\d{2}", period):
            return dt.date.fromisoformat(period + "-01")
        if frequency in ("weekly", "daily") and re.fullmatch(r"\d{4}-\d{2}-\d{2}", period):
            return dt.date.fromisoformat(period)
    except ValueError:
        pass
    unsupported("invalid period for EIA frequency")


def date_bound(params, name):
    """EIA year and month filters include every period in the named calendar interval."""
    values = params.get(name)
    if values is None:
        return None
    if len(values) != 1 or not re.fullmatch(r"\d{4}(?:-\d{2}(?:-\d{2})?)?", values[0]):
        unsupported(f"invalid EIA {name} date bound")
    fields = [int(value) for value in values[0].split("-")]
    year = fields[0]
    month = fields[1] if len(fields) > 1 else (1 if name == "start" else 12)
    try:
        day = fields[2] if len(fields) > 2 else (1 if name == "start" else calendar.monthrange(year, month)[1])
        return dt.date(year, month, day)
    except ValueError:
        unsupported(f"invalid EIA {name} date bound")


def contains_credential(value, credential):
    if isinstance(value, str):
        return credential in value
    if isinstance(value, dict):
        return any(contains_credential(item, credential) for pair in value.items() for item in pair)
    if isinstance(value, list):
        return any(contains_credential(item, credential) for item in value)
    return False


def parse_payload(data, url, source_id, credential=None):
    """Normalize a complete response, keeping publisher units and identifiers intact."""
    parsed_url, params, measure = query(url, source_id)
    try:
        body = json.loads(data, object_pairs_hook=unique_object)
    except (UnicodeError, ValueError, TypeError) as exc:
        unsupported(f"malformed EIA JSON ({type(exc).__name__})")
    if credential and credential != "DEMO_KEY" and contains_credential(body, credential):
        unsupported("publisher echoed a credential; response was withheld from the archive")
    if not isinstance(body, dict) or body.get("error") or body.get("warnings") or body.get("warning"):
        unsupported("EIA response reports an error or warning")
    response = body.get("response")
    if not isinstance(response, dict) or not isinstance(response.get("data"), list):
        unsupported("EIA response/data array missing")
    frequency = SOURCES[source_id]
    if response.get("frequency") != frequency:
        unsupported("response frequency differs from query")
    total = response.get("total")
    if type(total) is int:
        total = str(total)
    if not isinstance(total, str) or not total.isdigit():
        unsupported("invalid EIA response total")
    rows = response["data"]
    if int(total) != len(rows) or len(rows) > 5000:
        unsupported("incomplete response; narrow the query to fit a single complete release capture")
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="EIA query contains no observations")
    start, end = date_bound(params, "start"), date_bound(params, "end")
    if start is not None and end is not None and start > end:
        unsupported("EIA query date bounds are reversed")
    imports = source_id == "SRC:EIA-09"
    policy = market.source_policy(source_id)
    dimensions = IMPORT_KEYS if imports else PETROLEUM_KEYS
    unit_key = "quantity-units" if imports else "units"
    facets = {}
    for key, allowed in params.items():
        match = re.fullmatch(r"facets\[([A-Za-z0-9_-]+)\]\[\d*\]", key)
        if match:
            facets.setdefault(match[1], set()).update(allowed)
    movement_table = parsed_url.path.rstrip("/").split("/")[-2] if source_id == "SRC:EIA-13" else None
    missing = MISSING | movements.MISSING if movement_table else MISSING
    if source_id == "SRC:EIA-04" and parsed_url.path.rstrip("/") == "/v2/petroleum/pnp/crq/data":
        missing = missing | {"W", "-"}  # PSM crude quality withholding and no-data markers.
    out, seen = [], set()
    for row in rows:
        if not isinstance(row, dict):
            unsupported("EIA observation is not an object")
        period = row.get("period")
        date = period_date(period, frequency)
        if (start is not None and date < start) or (end is not None and date > end):
            unsupported("response contains a period outside the requested date bounds")
        fields = {key: text_field(row, key) for key in dimensions}
        series = None if imports else text_field(row, "series")
        key = (period, series, *fields.values())
        if key in seen:
            unsupported("duplicate period/dimension key in EIA capture")
        seen.add(key)
        unit = text_field(row, unit_key)
        if imports and unit != "thousand barrels":
            unsupported("EIA imported-receipt units changed")
        if measure not in row:
            unsupported("EIA measure column missing")
        value = row[measure]
        if value is not None and not isinstance(value, str):
            unsupported("EIA values must preserve their string decimal representation")
        if value not in missing:
            try:
                finite = Decimal(value).is_finite()
            except InvalidOperation:
                finite = False
            if not finite:
                unsupported("invalid numeric EIA observation")
        if any(row.get(field) not in allowed for field, allowed in facets.items()):
            unsupported("response contains a row outside the requested facets")
        kind = "PublisherReported"
        attributes = {}
        if movement_table:
            attributes, kind = movements.movement(movement_table, fields, None if value in missing else value, unit)
        elif source_id in PRICE_ROUTES:
            kind = "DailySpotPrice" if source_id == "SRC:EIA-15" else "WeeklyRetailPrice"
        elif imports:
            kind = "ImportedReceiptsByCustomsMonth"
        elif "/stoc/" in parsed_url.path:
            kind = "PeriodEndStock"
        elif unit in ("MBBL/D", "thousand barrels per day"):
            kind = "PeriodAverageDailyRate"
        elif unit == "%":
            kind = "ReportedPercent"
        out.append({"period": period, "frequency": frequency, "series": series, "dimensions": fields,
                    "value": None if value in missing else value, "unit": unit,
                    "observation_kind": kind, "publisher": row, **attributes})
        if policy is not None:
            out[-1]["source_policy"] = market.source_policy(source_id)
    out.sort(key=lambda r: (r["period"], r["series"] or "", tuple(r["dimensions"].values())))
    result = {"parser": PARSER, "api_version": body.get("apiVersion"), "source_id": source_id, "rows": out}
    if policy is not None:
        result["source_policy"] = policy
    return result


def weekly_series(data, q):
    if q.get("source_id") != "SRC:EIA-03" or q.get("family") not in {"F1", "F2"}:
        unsupported("WK0 API models support the weekly WPSR F1/F2 families")
    series_id, unit = q.get("eia_series"), q.get("eia_units")
    if not isinstance(series_id, str) or not series_id or not isinstance(unit, str) or not unit:
        unsupported("API question must freeze eia_series and eia_units")
    if q.get("series") not in {series_id, "PET." + series_id + ".W"}:
        unsupported("API series differs from the frozen forecast target")
    units = {"%": {"%", "percent"}, "MBBL": {"MBBL", "thousand barrels", "kbbl"}}
    if q.get("unit") not in units.get(unit, {unit}):
        unsupported("API and forecast units differ; this parser performs no unit conversion")
    parsed = parse_payload(data, q["input_urls"][0], q["source_id"])
    rows = [row for row in parsed["rows"] if row["series"] == series_id]
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="requested EIA series is absent")
    if any(row["unit"] != unit for row in rows) or len({row["period"] for row in rows}) != len(rows):
        unsupported("EIA series units or unique-period identity differs from the question")
    return [(period_date(row["period"], "weekly"), Decimal(row["value"])) for row in rows if row["value"] is not None]


def load_locator(loc, store):
    digest = loc.get("blake3")
    if not isinstance(digest, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", digest):
        unsupported("invalid EIA archive digest")
    data = ff.read_bytes(os.path.join(store, digest[7:]))
    if ff.b3(data) != digest or len(data) != loc.get("bytes"):
        raise ff.Refused(505, "digest_mismatch", 8, detail="EIA archive bytes differ from receipt", digest=digest)
    return data


def read_receipts(path):
    """Read one complete snapshot of the append-only capture index."""
    try:
        index = open(path, encoding="utf-8")
    except FileNotFoundError:
        return []
    except OSError:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, path=path)
    with index:
        fcntl.flock(index.fileno(), fcntl.LOCK_SH)
        try:
            rows = [json.loads(line, object_pairs_hook=unique_object) for line in index if line.strip()]
        except ValueError:
            unsupported("malformed capture index")
    if any(not isinstance(row, dict) for row in rows):
        unsupported("capture index contains a non-object record")
    return rows


def append_receipt(log_path, row):
    """Publish the completed capture under the ledger and input-index locks."""
    ledger = ff.Ledger(os.path.dirname(log_path))
    guard = ff.registration_lock(ledger, exclusive=True) if os.path.isfile(ledger.p("format.json")) else contextlib.nullcontext()
    os.makedirs(os.path.dirname(log_path), exist_ok=True)
    with guard, open(log_path, "a", encoding="utf-8") as index:
        fcntl.flock(index.fileno(), fcntl.LOCK_EX)
        index.write(json.dumps(row, sort_keys=True) + "\n")
        index.flush()
        os.fsync(index.fileno())


def fetch_input(url, source_id, store, log_path, *, visibility="Internal"):
    query(url, source_id)
    market.require_internal(source_id, visibility)
    key = os.environ.get("EIA_API_KEY")
    if not key:
        raise ff.Refused(508, "licence_taint", 7, subcase="use_grant_missing", detail="EIA_API_KEY is required")
    request_url = url + ("&" if "?" in url else "?") + urllib.parse.urlencode({"api_key": key})
    try:
        request = urllib.request.Request(request_url, headers={"User-Agent": ff.UA})
        with urllib.request.urlopen(request, timeout=120) as response:
            status, data = response.status, response.read()
            length = response.headers.get("Content-Length")
        completed = ff.iso(ff.now())
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        # URL-bearing exceptions can contain the API key.
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="EIA fetch failed",
                         http_status=getattr(exc, "code", None)) from None
    if status != 200 or (length is not None and (not length.isdigit() or int(length) != len(data))):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="incomplete EIA HTTP response")
    if key.encode() in data and key != "DEMO_KEY":
        unsupported("publisher echoed a credential; response was withheld from the archive")
    normalized = parse_payload(data, url, source_id, credential=key)
    digest = ff.b3(data)
    os.makedirs(store, exist_ok=True)
    dst = os.path.join(store, digest[7:])
    # Publish a whole object atomically; a retry verifies the previously retained bytes.
    with tempfile.NamedTemporaryFile(dir=store) as stage:
        stage.write(data)
        stage.flush()
        os.fsync(stage.fileno())
        try:
            os.link(stage.name, dst)
        except FileExistsError:
            load_locator({"blake3": digest, "bytes": len(data)}, store)
    row = {"url": url, "source_id": source_id, "format": FORMAT, "parser": PARSER,
           "utc": completed, "time_basis": "response_complete", "availability_basis": "FirstFetch",
           "payload_kind": "ObservedPayload", "http_status": status, "bytes": len(data), "blake3": digest,
           "rows": len(normalized["rows"]), "api_version": normalized["api_version"],
           "rights": "US federal public domain (EIA), attribution and API-key obligations",
           "store": "FORL_FORECAST_INPUTS (outside git)"}
    if source_id in PRICE_ROUTES:
        row.update(source_policy=market.source_policy(source_id), rights=market.RIGHTS[source_id])
    append_receipt(log_path, row)
    return row


def visible_captures(url, source_id, ledger, cutoff):
    query(url, source_id)
    try:
        instant = ff.epoch(cutoff)
    except ValueError:
        unsupported("as-of must be a UTC instant")
    candidates = {}
    for row in read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if row.get("url") != url or row.get("source_id") != source_id or row.get("format") != FORMAT:
            continue
        if row.get("time_basis") != "response_complete" or row.get("http_status") != 200:
            continue
        try:
            stamp = ff.epoch(row.get("utc"))
        except ValueError:
            unsupported("invalid fetch completion in archive index")
        if stamp <= instant:
            candidates.setdefault(stamp, []).append(row)
    if not candidates:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no completed EIA payload capture exists by this cutoff")
    return candidates


def verified_capture(tied, store):
    loc = tied[0]
    if any((r.get("blake3"), r.get("bytes")) != (loc.get("blake3"), loc.get("bytes")) for r in tied):
        raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting EIA payloads at one completion instant")
    for row in tied:
        if row.get("payload_kind") != "ObservedPayload" or row.get("availability_basis") != "FirstFetch":
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="selected EIA receipt lacks observed-payload availability evidence")
        if row.get("parser") != PARSER:
            unsupported("selected EIA receipt parser differs from the installed parser")
        if loc["source_id"] in PRICE_ROUTES and (
                row.get("source_policy") != market.source_policy(loc["source_id"])
                or row.get("rights") != market.RIGHTS[loc["source_id"]]):
            raise ff.Refused(505, "digest_mismatch", 8, detail="market receipt policy differs from source restrictions")
    parsed = parse_payload(load_locator(loc, store), loc["url"], loc["source_id"])
    return dict(parsed, archive=loc, availability_basis="FirstFetch")


def as_of(url, source_id, ledger, store, cutoff, *, principal=None, purpose=None, territory=None, visibility="Internal"):
    market.require_internal(source_id, visibility)
    captures = visible_captures(url, source_id, ledger, cutoff)
    authorization = market.authorize_read(source_id, ledger, store, principal, purpose, visibility,
                                          query_url=url, captures=captures[max(captures)], territory=territory)
    result = dict(verified_capture(captures[max(captures)], store), as_of=cutoff)
    return market.label_result(result, source_id, authorization)


def matches(row, series, period, facets):
    return ((series is None or row["series"] == series)
            and (period is None or row["period"] == period)
            and all(row["dimensions"].get(k) == v for k, v in facets))


def same_observation(left, right):
    if left["unit"] != right["unit"] or left["observation_kind"] != right["observation_kind"]:
        return False
    if left["value"] is None or right["value"] is None:
        return left["value"] is right["value"]
    return Decimal(left["value"]) == Decimal(right["value"])


def history(url, source_id, ledger, store, cutoff, period, series, facets, *,
            principal=None, purpose=None, territory=None, visibility="Internal"):
    """Compare adjacent complete captures of exactly one query at FirstFetch time."""
    query(url, source_id)
    market.require_internal(source_id, visibility)
    period_date(period, SOURCES[source_id])
    captures = visible_captures(url, source_id, ledger, cutoff)
    authorization = market.authorize_read(source_id, ledger, store, principal, purpose, visibility,
                                          query_url=url, captures=[row for tied in captures.values() for row in tied],
                                          territory=territory)
    previous = {}
    prior_capture = None
    changes = []
    for stamp in sorted(captures):
        snapshot = verified_capture(captures[stamp], store)
        loc = snapshot["archive"]
        capture = {k: loc[k] for k in ("utc", "blake3", "bytes")}
        current = {}
        for row in snapshot["rows"]:
            if matches(row, series, period, facets):
                key = (row["series"] or "", tuple(sorted(row["dimensions"].items())))
                current[key] = {k: row[k] for k in ("value", "unit", "observation_kind")}
        for key in sorted(previous.keys() | current.keys()):
            before, after = previous.get(key), current.get(key)
            if before is None:
                change = "Appeared"
            elif after is None:
                change = "Disappeared"
            elif same_observation(before, after):
                continue
            else:
                change = "Revised"
            changes.append({"series": key[0] or None, "dimensions": dict(key[1]), "change": change,
                            "before": before, "after": after, "capture": capture, "previous_capture": prior_capture})
        prior_capture, previous = capture, current
    if not changes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no observations match the selection")
    result = {"source_id": source_id, "url": url, "period": period, "as_of": cutoff, "parser": PARSER,
              "availability_basis": "FirstFetch", "captures_considered": len(captures), "changes": changes}
    return market.label_result(result, source_id, authorization)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["fetch", "as-of", "history", "import-mix", "padd-flows"])
    parser.add_argument("--url", required=True)
    parser.add_argument("--source-id", choices=sorted(SOURCES), required=True)
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--as-of")
    parser.add_argument("--series")
    parser.add_argument("--period")
    parser.add_argument("--compare-period")
    parser.add_argument("--padd", choices=movements.DISTRICTS)
    parser.add_argument("--net-receipts-url")
    parser.add_argument("--component-url", action="append", default=[])
    parser.add_argument("--facet", nargs=2, action="append", default=[])
    parser.add_argument("--principal", help="named grantee for third-party spot analysis")
    parser.add_argument("--purpose", choices=market.PURPOSES)
    parser.add_argument("--territory", help="exact territory covered by the Analyze grant")
    parser.add_argument("--visibility", choices=("Internal", "Public"), default="Internal")
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if (args.net_receipts_url or args.component_url) and args.command != "padd-flows":
            unsupported("--net-receipts-url and --component-url apply only to padd-flows")
        if args.padd and args.command != "padd-flows":
            unsupported("--padd applies only to padd-flows")
        if args.compare_period is not None:
            if args.command not in {"import-mix", "padd-flows"}:
                unsupported("--compare-period requires a monthly comparison command")
            period_date(args.compare_period, "monthly")
            if args.period is None or args.compare_period >= args.period:
                unsupported("--compare-period must precede --period")
        if args.command == "fetch":
            out = fetch_input(args.url, args.source_id, args.store, os.path.join(args.ledger, "inputs.jsonl"),
                              visibility=args.visibility)
        elif args.command == "padd-flows":
            if (args.source_id != "SRC:EIA-13" or not args.padd or not args.as_of or not args.period or args.series
                    or len(args.facet) != 1 or args.facet[0][0] != "product" or not args.facet[0][1]):
                unsupported("padd-flows requires EIA-13, --padd, --period, --as-of and one --facet product")
            period_date(args.period, "monthly")
            parsed, _, _ = query(args.url, args.source_id)
            table = parsed.path.rstrip("/").split("/")[-2]
            if table == "netr":
                unsupported("padd-flows requires a directional receipt table")
            snapshot = as_of(args.url, args.source_id, args.ledger, args.store, args.as_of)
            product = args.facet[0][1]
            result = movements.month_balance(snapshot["rows"], args.period, product, args.padd)
            out = {"source_id": args.source_id, "as_of": args.as_of, "archive": snapshot["archive"],
                   "availability_basis": snapshot["availability_basis"], "mode": movements.TABLES[table][1],
                   "padd": args.padd, "product": product, **result}
            if args.compare_period is not None:
                before = movements.month_balance(snapshot["rows"], args.compare_period, product, args.padd)
            if args.component_url:
                if table != "ptb":
                    unsupported("mode attribution requires the all-mode ptb table as the primary capture")
                component_urls = {}
                for url in args.component_url:
                    route, _, _ = query(url, args.source_id)
                    key = route.path.rstrip("/").split("/")[-2]
                    if key not in {"pipe", "tb", "rail"}:
                        unsupported("component URLs must identify pipeline, tanker/barge, or rail movements")
                    mode = movements.TABLES[key][1]
                    if mode in component_urls:
                        unsupported("only one capture URL per constituent mode is allowed")
                    component_urls[mode] = url
                components = {mode: as_of(url, args.source_id, args.ledger, args.store, args.as_of)
                              for mode, url in component_urls.items()}
                out["component_archives"] = {mode: capture["archive"] for mode, capture in components.items()}
                movements.attribute_modes(result, components, product, args.padd)
                if args.compare_period is not None:
                    movements.attribute_modes(before, components, product, args.padd)
            if args.compare_period is not None:
                out["change"] = movements.balance_change(before, result)
            if args.net_receipts_url:
                net_route, _, _ = query(args.net_receipts_url, args.source_id)
                if table != "ptb" or net_route.path.rstrip("/") != "/v2/petroleum/move/netr/data":
                    unsupported("regional net comparison requires all-mode ptb and netr tables")
                net = as_of(args.net_receipts_url, args.source_id, args.ledger, args.store, args.as_of)
                check = movements.net_check(net["rows"], args.period, product, args.padd, result)
                out["regional_net_check"] = dict(check, archive=net["archive"])
                if args.compare_period is not None:
                    prior = movements.net_check(net["rows"], args.compare_period, product, args.padd, before)
                    out["regional_net_check"]["comparison_period"] = dict(prior, period=args.compare_period)
                    changes = {}
                    for key in ("quantity_kbbl", "daily_rate_kbbl_per_day"):
                        delta = movements.difference(check["published_net_received"], prior["published_net_received"], key)
                        changes[key] = str(delta) if delta is not None else None
                    out["change"]["published_net_received"] = changes
        elif args.command == "import-mix":
            if args.source_id != "SRC:EIA-09" or not args.period or not args.as_of or args.series:
                unsupported("import-mix requires EIA-09, --period, --as-of and a destination")
            period_date(args.period, "monthly")
            destination = dict(args.facet)
            if (len(args.facet) != 2 or set(destination) != {"destinationType", "destinationId"}
                    or destination["destinationType"] not in {"RP", "PP", "US"} or not destination["destinationId"]):
                unsupported("select one refinery PADD (RP), port PADD (PP), or US destination with both destination facets")
            _, params, _ = query(args.url, args.source_id)
            imports.validate_query(params)
            snapshot = as_of(args.url, args.source_id, args.ledger, args.store, args.as_of)
            mix = imports.monthly_mix(snapshot["rows"], args.period, destination)
            out = {"source_id": args.source_id, "as_of": args.as_of, "availability_basis": snapshot["availability_basis"],
                   "archive": snapshot["archive"], "parser": snapshot["parser"], "destination": destination,
                   "observation_kind": "ImportedReceiptsByCustomsMonth", "quantity_unit": "thousand barrels",
                   "share_basis": "fraction_of_reported_destination_receipts", **mix}
            if args.compare_period is not None:
                before = imports.monthly_mix(snapshot["rows"], args.compare_period, destination)
                out["change"] = imports.receipt_change(before, mix)
        elif args.command == "history":
            if not args.as_of or not args.period:
                unsupported("history requires --period and --as-of")
            out = history(args.url, args.source_id, args.ledger, args.store, args.as_of,
                          args.period, args.series, args.facet, principal=args.principal, purpose=args.purpose,
                          territory=args.territory, visibility=args.visibility)
        else:
            if not args.as_of:
                unsupported("--as-of is required for vintage selection")
            out = as_of(args.url, args.source_id, args.ledger, args.store, args.as_of,
                        principal=args.principal, purpose=args.purpose, territory=args.territory,
                        visibility=args.visibility)
            out["rows"] = [row for row in out["rows"] if matches(row, args.series, args.period, args.facet)]
            if not out["rows"]:
                raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no observations match the selection")
        print(json.dumps(out, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
