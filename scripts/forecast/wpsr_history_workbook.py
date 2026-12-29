#!/usr/bin/env python3
"""RC-07: EIA's own weekly history, read from the archive that wpsr_release_host.py keeps of every edition.

EIA's web pages refuse the repository's client, and its data interface wants a key. The release host does neither. The
file wpsr_legacy.zip, which is captured there every week, holds psw09.xls: every weekly series since 1982, with the
revisions EIA had made by that release. A question reads its history from it with

  "input_format": "wpsr-history-workbook", "input_urls": ["https://ir.eia.gov/wpsr/wpsr_legacy.zip"]

and the round's inputs_as_of. The input is the newest edition that this archive had recorded by then. Its release-host
evidence is verified again each time, and nothing here fetches anything.

A workbook is refused unless
  - each of the 20 PADD series stands once on its weekly sheet, under the heading that names its region and unit. The
    sheets of four-week averages repeat the same source keys, so a key alone does not identify a column;
  - its weeks are Fridays without a gap, from the first value to the edition's own reporting week;
  - for that week all 20 values equal those of the release tables, which the capture had checked against each other.

Reading the publisher's XLS format requires Python xlrd.
"""
import datetime as dt
import io
import json
import os
import zipfile
from decimal import Decimal

import eia_vintages as eia
import forl_forecast as ff
import wpsr_release_host as host
import wpsr_releases as wpsr

FORMAT = "wpsr-history-workbook"
PARSER = "forl.wpsr-history-workbook@1"
PAYLOAD = "legacy@ir.eia.gov"
URL = host.BASE + host.FILES[PAYLOAD]
MEMBER = "psw09.xls"
MAX_MEMBER_BYTES = 64 * 1024 * 1024
# Table of the release -> (sheet, its title, what the heading says between region and unit, unit in the heading, unit)
SHEETS = {2: ("Data 2", "Data 2: Inputs and Utilization", "Percent Utilization of Refinery Operable Capacity",
              "(Percent)", "percent"),
          4: ("Data 6", "Data 6: Stocks", "Ending Stocks excluding SPR of Crude Oil", "(Thousand Barrels)",
              "thousand barrels"),
          5: ("Data 6", "Data 6: Stocks", "Ending Stocks of Total Gasoline", "(Thousand Barrels)", "thousand barrels"),
          6: ("Data 6", "Data 6: Stocks", "Ending Stocks of Distillate Fuel Oil", "(Thousand Barrels)",
              "thousand barrels")}
SERIES = {wpsr.series(number, padd): (number, padd) for number in wpsr.TABLES for padd in range(1, 6)}
WEEK = dt.timedelta(days=7)
_PARSED = {}


def validate(q):
    """Is this a question that the workbook can answer?"""
    number, padd = SERIES.get(q.get("series"), (None, None))
    if (number is None or q.get("source_id") != wpsr.SOURCE or q.get("family") != ("F1" if number == 2 else "F2")
            or q.get("region") != f"PADD {padd}" or q.get("unit") != SHEETS[number][4]
            or q.get("vintage_rule") != "FirstRelease" or q.get("input_urls") != [URL]):
        wpsr.unsupported("the weekly history workbook answers F1 and F2 questions on its own 20 PADD series only")


def select(ledger, store, cutoff):
    """The newest edition that this archive had recorded by the cutoff, as an input locator."""
    editions = {}
    for entry in eia.read_receipts(os.path.join(ledger, wpsr.INDEX)):
        if wpsr.instant(entry.get("captured_utc")) > wpsr.instant(cutoff):
            continue
        raw = eia.load_locator({"blake3": entry.get("bundle_blake3"), "bytes": entry.get("bytes")}, store)
        if json.loads(raw).get("provenance") == host.PROVENANCE:
            editions.setdefault(entry["target_week"], []).append(entry)
    if not editions:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no edition of the release host was recorded by the input cutoff")
    bundles = wpsr.verify_entries(editions[max(editions)], store)
    receipts = [next(r for r in b["evidence"]["payloads"] if r["table"] == PAYLOAD) for b in bundles]
    if len({receipt["blake3"] for receipt in receipts}) != 1:
        wpsr.ambiguous("one reporting week was captured with two different archives")
    receipt, bundle = min(zip(receipts, bundles), key=lambda pair: wpsr.instant(pair[0]["utc"]))
    return {**{key: receipt[key] for key in ("url", "utc", "time_basis", "http_status", "blake3", "bytes")},
            "source_id": wpsr.SOURCE, "format": FORMAT, "parser": PARSER, "payload_kind": "ObservedPayload",
            "edition": {"release_label": bundle["release_label"], "target_week": bundle["target_week"],
                        "bundle": bundle["bundle"]}}


def verify_locator(loc):
    edition = loc.get("edition")
    if (loc.get("source_id") != wpsr.SOURCE or loc.get("parser") != PARSER or loc.get("url") != URL
            or not isinstance(edition, dict) or set(edition) != {"release_label", "target_week", "bundle"}):
        wpsr.unsupported("weekly history input is not the release host's archive")
    if (loc.get("time_basis") != "response_complete" or loc.get("payload_kind") != "ObservedPayload"
            or loc.get("http_status") != 200):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="weekly history input lacks completed-payload vintage evidence")


def workbook(data):
    try:
        import xlrd
    except ImportError:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="Python xlrd is required for EIA XLS files")
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            if archive.getinfo(MEMBER).file_size > MAX_MEMBER_BYTES:
                wpsr.unsupported("oversized weekly history workbook")
            raw = archive.read(MEMBER)
        return xlrd, xlrd.open_workbook(file_contents=raw, on_demand=True, logfile=io.StringIO())
    except (zipfile.BadZipFile, KeyError, RuntimeError, EOFError, xlrd.XLRDError):
        wpsr.unsupported("the archive holds no readable weekly history workbook")


def column(xlrd, book, sheet, series, week):
    """[(week, value)] of one series, or a refusal."""
    number, padd = SERIES[series]
    _, title, quantity, unit, _ = SHEETS[number]
    keys = [str(key) for key in sheet.row_values(1)]
    key = series[4:-2]
    if sheet.cell_value(0, 1) != title or keys[0] != "Sourcekey" or keys.count(key) != 1 or sheet.cell_value(2, 0) != "Date":
        wpsr.unsupported(f"{key} does not stand exactly once on the sheet {title!r}")
    at = keys.index(key)
    heading = " ".join(str(sheet.cell_value(2, at)).split())
    if not heading.startswith("Weekly ") or f"(PADD {padd}) {quantity} {unit}" not in heading:
        wpsr.unsupported(f"the heading of {key} names another quantity, region, unit or average: {heading!r}")
    out = []
    for row in range(3, sheet.nrows):
        date, cell = sheet.cell(row, 0), sheet.cell(row, at)
        if cell.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK) and not out:
            continue  # EIA leaves the weeks before a series begins empty.
        if date.ctype != xlrd.XL_CELL_DATE or cell.ctype != xlrd.XL_CELL_NUMBER:
            wpsr.unsupported(f"{key} has a week without a date or without a number in row {row + 1}")
        day = xlrd.xldate_as_datetime(date.value, book.datemode).date()
        value = Decimal(repr(cell.value)).normalize()
        if day.weekday() != 4 or (out and day - out[-1][0] != WEEK):
            wpsr.unsupported(f"{key} is not a gapless series of Fridays at {day}")
        if not value.is_finite() or value < 0 or value.as_tuple().exponent < (-1 if number == 2 else 0):
            wpsr.unsupported(f"{key} has a value that EIA would not publish at {day}: {value}")
        out.append((day, value))
    if not out or out[-1][0].isoformat() != week:
        wpsr.unsupported(f"{key} does not end in the edition's reporting week {week}")
    return out


def table(data, week):
    """Every one of the 20 series of an archive. The result depends on the bytes and the week alone, so it is kept."""
    key = (ff.b3(data), week)
    if key not in _PARSED:
        xlrd, book = workbook(data)
        try:
            sheets = {name: book.sheet_by_name(name) for name in sorted({row[0] for row in SHEETS.values()})}
            _PARSED[key] = {series: column(xlrd, book, sheets[SHEETS[number][0]], series, week)
                            for series, (number, _) in SERIES.items()}
        except (xlrd.XLRDError, IndexError):
            wpsr.unsupported("the weekly history workbook lacks a sheet or its header rows")
        finally:
            book.release_resources()
    return _PARSED[key]


def history(q, data, store):
    """[(week, value)] of the question's series, from the archive its input names."""
    loc, = q["inputs"]
    edition = loc["edition"]
    if ff.b3(data) != loc["blake3"] or len(data) != loc["bytes"]:
        raise ff.Refused(505, "digest_mismatch", 8, detail="weekly history bytes differ from the input locator")
    bundle = json.loads(eia.load_locator(edition["bundle"], store))
    if any(bundle.get(key) != edition[key] for key in ("release_label", "target_week")):
        raise ff.Refused(505, "digest_mismatch", 8, detail="weekly history names another edition than its evidence")
    series = table(data, edition["target_week"])
    released = {row["series"]: Decimal(row["value"]) for row in bundle["rows"]}
    differ = sorted(key for key in SERIES if released.get(key) != series[key][-1][1])
    if differ:
        wpsr.ambiguous(f"the workbook's newest week differs from the release tables: {', '.join(differ)}")
    return list(series[q["series"]])
