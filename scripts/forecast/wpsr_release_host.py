#!/usr/bin/env python3
"""Capture the current WPSR edition from EIA's release host while EIA still serves it.

fetch --ledger DIR --store DIR --cores N --mem-gb N --wall-min N

EIA serves the current edition at https://ir.eia.gov/wpsr/ and overwrites it at the next release. Each request is
answered with a redirect to a link that EIA signs for one interval: it opens at the release instant and closes shortly
before the next release. This adapter requests two files, the consolidated psw02.2.csv and wpsr_legacy.zip, which
holds the same edition in the old table format.

An edition is admitted only if all of these hold, otherwise nothing is indexed:
  - both files carry the same signed interval, and the capture completed inside it;
  - the interval opens on the Eastern date that every row names as its Release_Date;
  - neither file was modified after the interval opened, so these are the bytes first released;
  - one Friday reporting week, earlier than the release;
  - tables 2, 4, 5 and 6 of the old format give exactly the same 20 PADD values as the consolidated file.

What this proves and what it does not: the interval and Last-Modified are the publisher's own statements, retained as
evidence. They are not a cryptographic proof of first publication, and no qualification is asserted. Availability stays
bounded by the whole Eastern release day, exactly as in wpsr_releases.py; the interval never narrows it.
RecordedBySystem uses the completed capture, so a capture made days after the release says so.

The signature in EIA's link is not retained: only the decoded interval is. The client keeps the repository's own
User-Agent. A refusal by the host is reported and never worked around.
"""
import argparse
import base64
import binascii
import datetime as dt
import email.utils
import io
import json
import math
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from decimal import Decimal
from zoneinfo import ZoneInfo

import eia_vintages as eia
import forl_forecast as ff
import wpsr_releases as wpsr

PARSER = "forl.wpsr-release-host@1"
PROVENANCE = "PublisherReleaseWindow"
HOST = "ir.eia.gov"
BASE = f"https://{HOST}/wpsr/"
FILES = {"psw02.2@ir.eia.gov": "psw02.2.csv", "legacy@ir.eia.gov": "wpsr_legacy.zip"}
BASIS = {
    "host": BASE,
    "representation": "Publisher serves the current edition under a signed interval that opens at the release instant",
    "limitation": "Publisher statements retained as evidence; no cryptographic attestation of first publication",
    "current_week_only": True,
}
MAX_MEMBER_BYTES = 4 * 1024 * 1024


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def request(url, opener):
    return opener.open(urllib.request.Request(url, headers={"User-Agent": ff.UA}), timeout=120)


def refuse_fetch(detail, status=None):
    raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=detail, http_status=status)


def interval(location, name):
    """The signed interval of EIA's own link, as {not_before, not_after}. The signature is dropped."""
    parsed = urllib.parse.urlsplit(location)
    if parsed.scheme != "https" or parsed.netloc != HOST or parsed.path != "/secure/wpsr/" + name:
        refuse_fetch("WPSR release host redirected outside its own release area")
    policy = urllib.parse.parse_qs(parsed.query).get("Policy", [])
    try:
        # CloudFront's URL-safe alphabet: "-" for "+", "_" for "=", "~" for "/".
        encoded = policy[0].replace("-", "+").replace("_", "=").replace("~", "/")
        statement, = json.loads(base64.b64decode(encoded, validate=True))["Statement"]
        condition = statement["Condition"]
        start = condition["DateGreaterThan"]["AWS:EpochTime"]
        end = condition["DateLessThan"]["AWS:EpochTime"]
        if type(start) is not int or type(end) is not int or not 0 < start < end:
            raise ValueError
    except (IndexError, KeyError, TypeError, ValueError, binascii.Error):
        wpsr.unsupported("WPSR release link carries no readable signed interval")
    return {"not_before": utc(start), "not_after": utc(end)}


def utc(epoch):
    return dt.datetime.fromtimestamp(epoch, dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def fetch_file(name):
    url = BASE + name
    try:
        opener = urllib.request.build_opener(NoRedirect)
        try:
            with request(url, opener) as response:
                refuse_fetch("WPSR release host answered without its signed release link", response.status)
        except urllib.error.HTTPError as exc:
            exc.close()
            if exc.code != 302:
                refuse_fetch("WPSR release host refused the request", exc.code)
            location = exc.headers.get("Location") or ""
        window = interval(location, name)
        with request(location, opener) as response:
            status = response.status
            length = response.headers.get("Content-Length")
            data = response.read(wpsr.MAX_BYTES + 1)
            headers = {key: response.headers.get(key) for key in ("Last-Modified", "ETag", "Content-Type")}
        completed = ff.iso(ff.now())
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        refuse_fetch("WPSR release host fetch failed", getattr(exc, "code", None))
    if status != 200 or len(data) > wpsr.MAX_BYTES:
        refuse_fetch("WPSR release host response was oversized or unsuccessful", status)
    if length is not None and (not length.isdigit() or int(length) != len(data)):
        refuse_fetch("incomplete WPSR release host response", status)
    return data, {"url": url, "http_status": status, "utc": completed, "time_basis": "response_complete",
                  "response_headers": headers, "release_interval": window}


def legacy_rows(data, week):
    rows = []
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as book:
            for number in wpsr.TABLES:
                info = book.getinfo(f"table{number}.csv")
                if info.file_size > MAX_MEMBER_BYTES:
                    wpsr.unsupported("oversized table in the WPSR legacy archive")
                rows.extend(wpsr.parse_table(book.read(info), number, week))
    except (zipfile.BadZipFile, KeyError, RuntimeError, EOFError):
        wpsr.unsupported("WPSR legacy archive lacks a readable table 2, 4, 5 or 6")
    return rows


def derived(payloads):
    """Recompute the edition from retained bytes and receipts alone. payloads: {table: (data, receipt)}."""
    if set(payloads) != set(FILES):
        wpsr.unsupported("release-host bundle must hold the consolidated file and the legacy archive")
    windows = {json.dumps(receipt.get("release_interval"), sort_keys=True) for _, receipt in payloads.values()}
    if len(windows) != 1:
        wpsr.ambiguous("WPSR files carry different release intervals")
    window = json.loads(windows.pop())
    if not isinstance(window, dict) or set(window) != {"not_before", "not_after"}:
        wpsr.unsupported("WPSR release interval is missing")
    opened, closes = wpsr.instant(window["not_before"]), wpsr.instant(window["not_after"])
    for name, (_, receipt) in payloads.items():
        if receipt.get("url") != BASE + FILES[name]:
            wpsr.unsupported("WPSR release-host payload identity changed")
        if not opened <= wpsr.instant(receipt["utc"]) < closes:
            wpsr.ambiguous("WPSR capture completed outside the publisher's release interval")
        try:
            modified = email.utils.parsedate_to_datetime(receipt["response_headers"]["Last-Modified"])
        except (TypeError, ValueError):
            wpsr.unsupported("WPSR release-host payload has no modification time")
        if modified > dt.datetime.fromtimestamp(float(opened), dt.timezone.utc):
            wpsr.ambiguous("WPSR file was modified after its release, so it is not proven to be the first release")
    release = dt.datetime.fromtimestamp(float(opened), ZoneInfo("America/New_York")).date()
    data = payloads["psw02.2@ir.eia.gov"][0]
    weeks = {row[1] for row in wpsr.csv_rows(data)[1:] if row}
    if len(weeks) != 1:
        wpsr.unsupported("WPSR consolidated file names more than one reporting week")
    week = wpsr.day(weeks.pop())
    if week >= release or week.weekday() != 4:
        wpsr.unsupported("WPSR release date and Friday reporting week disagree")
    rows = wpsr.parse_consolidated(data, release.isoformat(), week.isoformat())
    old = {row["series"]: Decimal(row["value"]) for row in legacy_rows(payloads["legacy@ir.eia.gov"][0], week.isoformat())}
    if {row["series"]: Decimal(row["value"]) for row in rows} != old:
        wpsr.ambiguous("WPSR consolidated and legacy tables disagree")
    # A row names the payload it came from, so that every report can cite the right file.
    rows = [dict(row, table="psw02.2@ir.eia.gov") for row in rows]
    return {"release_date": release.isoformat(), "release_label": "WPSR:" + release.isoformat(),
            "target_week": week.isoformat(), "tables": sorted(wpsr.TABLES),
            "availability": wpsr.availability(release.isoformat()),
            "rows": sorted(rows, key=lambda row: row["series"]),
            "revision_check": {"status": "UnmodifiedSinceRelease", "scope": "both files, publisher's modification time",
                               "release_interval": window, "legacy_values_equal": len(old)}}


def capture(ledger, store):
    fetched = {name: fetch_file(file) for name, file in FILES.items()}
    computed = derived(fetched)
    completed = ff.iso(ff.now())
    receipts = []
    for name, (data, receipt) in fetched.items():
        receipts.append({**receipt, "table": name, **wpsr.put(data, store)})
    bundle = {"schema": wpsr.SCHEMA, "parser": PARSER, "source_id": wpsr.SOURCE, "captured_utc": completed,
              "payload_kind": "ObservedPayload", "provenance": PROVENANCE, "binding_verified": True,
              "qualification_asserted": False, "policy_basis": BASIS, "evidence": {"payloads": receipts}, **computed}
    locator = wpsr.put(ff.canonical(bundle), store)
    entry = {"bundle_blake3": locator["blake3"], "bytes": locator["bytes"],
             **{key: bundle[key] for key in ("source_id", "release_date", "release_label", "target_week", "captured_utc")}}
    eia.append_receipt(os.path.join(ledger, wpsr.INDEX), entry)
    return {**bundle, "bundle": locator}


def verify(bundle, store):
    """Called by wpsr_releases.verify_entries for a bundle with this module's provenance."""
    expected = {"schema": wpsr.SCHEMA, "parser": PARSER, "source_id": wpsr.SOURCE, "payload_kind": "ObservedPayload",
                "provenance": PROVENANCE, "binding_verified": True, "qualification_asserted": False, "policy_basis": BASIS}
    if any(bundle.get(key) != value for key, value in expected.items()):
        wpsr.unsupported("WPSR release-host bundle provenance or parser contract differs")
    evidence = bundle.get("evidence")
    if not isinstance(evidence, dict) or set(evidence) != {"payloads"} or not isinstance(evidence["payloads"], list):
        wpsr.unsupported("WPSR release-host evidence set is incomplete")
    payloads = {}
    for receipt in evidence["payloads"]:
        data = wpsr.verify_receipt(receipt, store, bundle.get("captured_utc"))
        if receipt.get("table") in payloads:
            wpsr.unsupported("duplicate WPSR release-host payload")
        payloads[receipt.get("table")] = (data, receipt)
    computed = derived(payloads)
    if any(bundle.get(key) != value for key, value in computed.items()):
        raise ff.Refused(505, "digest_mismatch", 8, detail="WPSR release-host data differs from its retained evidence")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch",))
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0 for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        print(json.dumps(capture(args.ledger, args.store), sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
