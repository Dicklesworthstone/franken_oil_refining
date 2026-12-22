#!/usr/bin/env python3
"""Capture and select publisher-archived WPSR current-week observations.

fetch --release-url HTTPS_EIA_ARCHIVE_PAGE --ledger DIR --store DIR
as-of --target-week YYYY-MM-DD --as-of UTC --mode PubliclyAvailableAtTime|RecordedBySystem

An edition is bound to the official dated page, its release/reporting-week labels,
and the exact CSV payloads that page links. Only the current-week column is used:
later comparison columns can contain corrections to older estimates. Legacy
tables 2/4/5/6 and the consolidated psw02.2.csv format are supported. Stock tables
published in million barrels are converted exactly to thousand barrels.

PublisherArchivedCurrentWeek trusts EIA's representation of its dated original
editions. It is not a cryptographic proof of unchanged first publication, and it
makes no qualification assertion. The captured policy and current revision
notice are retained; applicable correction notices and conflicting captures fail
closed. Last-Modified is retained but never supplies release availability.
ReleaseCalendar conservatively bounds availability by the entire Eastern release
day. Public visibility uses its upper bound; pre-release forecast admission must
use its lower bound. RecordedBySystem uses the completed capture timestamp.

The index can also hold editions that wpsr_release_host.py captured from EIA's release
host, with provenance PublisherReleaseWindow. That module re-verifies them; selection,
conflict checks and availability bounds are the same for both.
"""
import argparse
import contextlib
import csv
import datetime as dt
import fcntl
import io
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
from html.parser import HTMLParser
from zoneinfo import ZoneInfo

import eia_vintages as eia
import forl_forecast as ff

SCHEMA = "forl.wpsr.release.v1"
PARSER = "forl.wpsr-archive@1"
SOURCE = "SRC:EIA-03"
PROVENANCE = "PublisherArchivedCurrentWeek"
MODES = ("PubliclyAvailableAtTime", "RecordedBySystem")
INDEX = "wpsr_releases.jsonl"
POLICY_URL = "https://www.eia.gov/tools/faqs/faq.php?id=1398&t=6"
NOTICE_URL = "https://www.eia.gov/petroleum/supply/weekly/includes/revision-notice.php"
ERRATA_URL = "https://www.eia.gov/petroleum/supply/weekly/pdf/appendix_e.pdf"
POLICY_BASIS = {
    "faq_url": POLICY_URL,
    "errata_url": ERRATA_URL,
    "representation": "Publisher represents dated WPSR editions as original, ordinarily unrevised estimates",
    "limitation": "Publisher archive binding; no cryptographic attestation of first publication",
    "current_week_only": True,
}
TABLES = (2, 4, 5, 6)
MONTH = r"(?:January|February|March|April|May|June|July|August|September|October|November|December)"
DATE_LABEL = MONTH + r"\s+\d{1,2},\s+\d{4}"
ARCHIVE_RE = re.compile(r"/petroleum/supply/weekly/archive/(\d{4})/(\d{4}_\d{2}_\d{2})/wpsr_(\d{4}_\d{2}_\d{2})\.php")
MAX_BYTES = 20 * 1024 * 1024


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def ambiguous(detail):
    raise ff.Refused(510, "lookahead_violation", 3, subcase="release_ambiguous", detail=detail)


def day(value):
    try:
        if not isinstance(value, str) or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", value):
            raise ValueError
        return dt.date.fromisoformat(value)
    except ValueError:
        unsupported("invalid release or reporting-week date")


def instant(value):
    try:
        return ff.epoch(value)
    except (ValueError, TypeError):
        unsupported("invalid WPSR capture or cutoff UTC instant")


class Page(HTMLParser):
    def __init__(self, data):
        super().__init__(convert_charrefs=True)
        self.links, self.parts, self.skip = [], [], 0
        self.blocks, self.block_parts = [], []
        try:
            self.feed(data.decode("utf-8-sig"))
            self.close()
            self.boundary()
        except (UnicodeError, ValueError):
            unsupported("invalid UTF-8 release evidence page")

    def handle_starttag(self, tag, attrs):
        if tag in {"p", "div", "section", "article", "li", "br", "h1", "h2", "h3", "h4", "h5", "h6"}:
            self.boundary()
        if tag in {"script", "style"}:
            self.skip += 1
        if tag == "a":
            href = dict(attrs).get("href")
            if href:
                self.links.append(href)

    def handle_endtag(self, tag):
        if tag in {"p", "div", "section", "article", "li", "br", "h1", "h2", "h3", "h4", "h5", "h6"}:
            self.boundary()
        if tag in {"script", "style"} and self.skip:
            self.skip -= 1

    def handle_data(self, data):
        if not self.skip:
            self.parts.append(data)
            self.block_parts.append(data)

    def boundary(self):
        text = " ".join(" ".join(self.block_parts).split())
        if text:
            self.blocks.append(text)
        self.block_parts = []

    @property
    def text(self):
        return " ".join(" ".join(self.parts).split())


def page_url(value):
    if not isinstance(value, str):
        unsupported("archive page URL must be a string")
    parsed = urllib.parse.urlsplit(value)
    match = ARCHIVE_RE.fullmatch(parsed.path)
    if (parsed.scheme != "https" or parsed.netloc != "www.eia.gov" or parsed.query
            or parsed.fragment or not match or match[2] != match[3] or match[1] != match[2][:4]):
        unsupported("expected the official dated HTTPS EIA WPSR archive page")
    release = day(match[2].replace("_", "-"))
    return release, urllib.parse.urljoin(value, "./")


def availability(release):
    eastern = ZoneInfo("America/New_York")
    start = dt.datetime.combine(day(release), dt.time(), eastern)
    end = dt.datetime.combine(day(release) + dt.timedelta(days=1), dt.time(), eastern)
    return {"earliest": ff.iso(start.astimezone(dt.timezone.utc)),
            "latest": ff.iso(end.astimezone(dt.timezone.utc)), "basis": "ReleaseCalendar"}


def parse_page(data, url, tables=TABLES):
    release, base = page_url(url)
    parsed = Page(data)
    text = parsed.text
    if "Weekly Petroleum Status Report Archives" not in text:
        unsupported("dated page is not identified as a WPSR archive")
    weeks = re.findall(r"(?:Data for )?week ending\s+(" + DATE_LABEL + ")", text, re.I)
    dates = re.findall(r"Release Date:\s*(" + DATE_LABEL + ")", text, re.I)
    if len(set(weeks)) != 1 or len(set(dates)) != 1:
        unsupported("archive page lacks unique release/reporting-week labels")
    try:
        week = dt.datetime.strptime(weeks[0], "%B %d, %Y").date()
        labelled_release = dt.datetime.strptime(dates[0], "%B %d, %Y").date()
    except ValueError:
        unsupported("invalid date label on archive page")
    if labelled_release != release or week >= release or week.weekday() != 4:
        unsupported("archive URL, release date and Friday reporting week disagree")
    if not isinstance(tables, (list, tuple)):
        unsupported("WPSR table selection must be a list")
    requested = tuple(tables)
    if not requested or any(type(n) is not int or n not in TABLES for n in requested) or len(set(requested)) != len(requested):
        unsupported("supported WPSR tables are 2, 4, 5 and 6")
    links = {urllib.parse.urljoin(url, href) for href in parsed.links}
    # A current/dynamic endpoint linked by an archive page cannot bind old bytes.
    def linked(name):
        choices = [link for link in links if link.startswith(base)
                   and urllib.parse.urlsplit(link).query == "" and not urllib.parse.urlsplit(link).fragment
                   and link[len(base):] in {"csv/" + name, "download/" + name, name}]
        if len(choices) > 1:
            ambiguous("archive page links multiple distinct payloads for one table")
        return choices[0] if choices else None
    modern = linked("psw02.2.csv")
    if modern:
        payloads = [{"table": "psw02.2", "url": modern}]
    else:
        payloads = []
        for number in sorted(requested):
            link = linked(f"table{number}.csv")
            if not link:
                unsupported(f"archive page does not bind table{number}.csv inside its dated edition")
            payloads.append({"table": f"table{number}", "url": link})
    return {"release_date": release.isoformat(), "target_week": week.isoformat(),
            "release_label": "WPSR:" + release.isoformat(), "tables": sorted(requested),
            "payloads": payloads, "page_text": text}


def numeric(value):
    try:
        if not isinstance(value, str) or not re.fullmatch(r"[+-]?(?:(?:\d+|\d{1,3}(?:,\d{3})+)(?:\.\d*)?|\.\d+)", value.strip()):
            raise InvalidOperation
        result = Decimal(value.replace(",", "").strip())
        if not result.is_finite() or result < 0:
            raise InvalidOperation
        return result
    except InvalidOperation:
        unsupported("required WPSR observation is suppressed or not a finite nonnegative decimal")


def series(number, padd):
    key = {2: f"W_NA_YUP_R{padd}0_PER", 4: f"WCESTP{padd}1",
           5: f"WGTSTP{padd}1", 6: f"WDISTP{padd}1"}[number]
    return "PET." + key + ".W"


def observation(number, padd, value, week, table, published_unit):
    parsed = numeric(value)
    parts = parsed.as_tuple()
    normalized = Decimal((parts.sign, parts.digits, parts.exponent + 3)) if published_unit == "million barrels" else parsed
    return {"series": series(number, padd), "period": week, "value": format(normalized, "f"),
            "unit": "percent" if number == 2 else "thousand barrels", "region": f"PADD {padd}",
            "observation_kind": "ReportedPercent" if number == 2 else "PeriodEndStock",
            "table": table, "published_value": value.strip(), "published_unit": published_unit}


def csv_rows(data):
    try:
        # Historical federal CSV files contain cp1252 en dashes as suppression flags.
        try:
            text = data.decode("utf-8-sig")
        except UnicodeDecodeError:
            text = data.decode("cp1252")
        rows = list(csv.reader(io.StringIO(text), strict=True))
    except (UnicodeError, csv.Error):
        unsupported("malformed WPSR CSV")
    if not rows:
        unsupported("empty WPSR CSV")
    return rows


def parse_table(data, number, week):
    if type(number) is not int or number not in TABLES:
        unsupported("unsupported WPSR legacy table")
    rows = csv_rows(data)
    offset = 2 if number in {2, 5} else 1
    expected = ["STUB_1", "STUB_2"] if offset == 2 else ["STUB_1"]
    if rows[0][:offset] != expected or len(rows[0]) <= offset:
        unsupported("WPSR legacy table stub columns changed")
    try:
        column = dt.datetime.strptime(rows[0][offset], "%m/%d/%y").date()
    except ValueError:
        unsupported("WPSR current-week column is not a recognized publisher date")
    if column != day(week):
        unsupported("WPSR current-week column differs from its archive reporting week")
    marker = {2: "Percent Utilization", 4: "Commercial (Excluding SPR)",
              5: "Total Motor Gasoline", 6: "Distillate Fuel Oil"}[number]
    starts = [i for i, row in enumerate(rows[1:], 1) if len(row) > offset and row[offset - 1].strip() == marker]
    if len(starts) != 1:
        unsupported("required WPSR current-week section is missing or repeated")
    result, seen = [], set()
    for row in rows[starts[0] + 1:]:
        if not row or all(not field.strip() for field in row):
            continue
        if len(row) != len(rows[0]):
            unsupported("WPSR table row width differs from header")
        label = row[offset - 1].strip()
        match = re.search(r"\(PADD ([1-5])\)$", label)
        if not match:
            if label in {"Cushing", "Alaska In-Transit"} or re.search(r"\(PADD 1[A-C]\)$", label):
                continue
            break
        padd = int(match[1])
        if padd in seen:
            unsupported("duplicate PADD observation in WPSR current-week section")
        seen.add(padd)
        result.append(observation(number, padd, row[offset], week, f"table{number}",
                                  "percent" if number == 2 else "million barrels"))
    if seen != {1, 2, 3, 4, 5}:
        unsupported("WPSR table does not contain all five PADD observations")
    return result


def parse_consolidated(data, release, week, tables=TABLES):
    rows = csv_rows(data)
    header = ["Release_Date", "Date", "Description", "Sourcekey", "Frequency", "Value", "Units", "Suppression_Flag"]
    if rows[0] != header:
        unsupported("WPSR consolidated CSV schema changed")
    wanted = {series(number, padd)[4:-2]: (number, padd) for number in tables for padd in range(1, 6)}
    found, output = set(), []
    for row in rows[1:]:
        if not row:
            continue
        if len(row) != len(header) or row[0] != release:
            unsupported("consolidated payload release identity differs from the archive")
        key = row[3]
        if key not in wanted or row[4] != "Weekly":
            continue
        if row[1] != week or key in found:
            unsupported("consolidated current-week series is missing, repeated or from another week")
        number, padd = wanted[key]
        unit = "percent" if number == 2 else "thousand barrels"
        if row[6] != unit or row[7].strip():
            unsupported("consolidated current-week units changed or value is suppressed")
        found.add(key)
        output.append(observation(number, padd, row[5], week, "psw02.2", unit))
    if found != set(wanted):
        unsupported("consolidated payload lacks required current-week PADD series")
    return output


def applicable_notice(page, release, week):
    """Keep dated notice sections and their following undated explanation together.

    A yearless date inherits the most recent explicit year, or the single year
    named by this notice. A differently dated paragraph starts a new section;
    its unchanged-table assurance cannot exempt an applicable correction.
    """
    wanted = {day(release), day(week)}
    labels = re.findall(DATE_LABEL, page.text, re.I)
    years = {int(re.search(r"\d{4}$", label)[0]) for label in labels}
    context_year = next(iter(years)) if len(years) == 1 else None
    pattern = r"\b(" + MONTH + r")\s+(\d{1,2})(?!\d)(?:,?\s+(\d{4}))?"
    selected, active = [], False
    for block in page.blocks:
        labels = list(re.finditer(pattern, block, re.I))
        iso_dates = re.findall(r"\b\d{4}-\d{2}-\d{2}\b", block)
        explicit_years = {int(label[3]) for label in labels if label[3]}
        explicit_years.update(int(value[:4]) for value in iso_dates)
        if len(explicit_years) == 1:
            context_year = next(iter(explicit_years))
        if labels or iso_dates:
            active = any(value in {date.isoformat() for date in wanted} for value in iso_dates)
            for label in labels:
                month = dt.datetime.strptime(label[1], "%B").month
                year = int(label[3]) if label[3] else context_year
                active |= any(date.month == month and date.day == int(label[2])
                              and (year is None or date.year == year) for date in wanted)
        if active:
            selected.append(block)
    return " ".join(selected)


def correction_context(page_text, notice_data, policy_data, release, week):
    policy = Page(policy_data).text
    if not re.search(r"never revise the data published in the WPSR", policy, re.I):
        unsupported("publisher non-revision policy changed; archive contract needs review")
    notice_page = Page(notice_data)
    notice = notice_page.text
    if "Weekly Petroleum Status Report Revision Notice" not in notice:
        unsupported("publisher correction context is unavailable or changed")
    dated_labels = re.findall(DATE_LABEL, notice, re.I)
    iso_dates = re.findall(r"\b\d{4}-\d{2}-\d{2}\b", notice)
    if (not dated_labels and not iso_dates
            and re.search(r"\b(?:corrected|correction|revised|replaced|errors?|erroneous|updated)\b", notice, re.I)):
        ambiguous("publisher correction notice has no identifiable dated scope")
    try:
        for label in dated_labels:
            dt.datetime.strptime(label, "%B %d, %Y")
        for value in iso_dates:
            dt.date.fromisoformat(value)
    except ValueError:
        ambiguous("publisher correction notice contains an invalid date")
    # Ignore an unrelated current notice and a navigation-only 'Revision/Correction' link.
    applicable = applicable_notice(notice_page, release, week)
    related = bool(applicable)
    changed = re.search(r"\b(?:corrected|revised|replaced|updated|erroneous)\b", page_text, re.I)
    table_unchanged = (re.search(r"(?:not the data tables|data tables (?:were |are )?(?:unchanged|not affected))",
                                applicable, re.I)
                       or re.search(r"accurately reported in our data tables", applicable, re.I))
    measures = r"(?:data|tables?|values?|inventor(?:y|ies)|stocks?)"
    changes = r"(?:corrected|revised|replaced)"
    # Recognize both 'corrected the crude oil data' and 'the data were corrected'.
    numeric_correction = re.search(r"\b(?:" + measures + r"\b[^.;!?]{0,100}\b" + changes
                                   + r"|" + changes + r"\b[^.;!?]{0,100}\b" + measures
                                   + r"|(?:corrections?|revisions?)\s+(?:to|of)\s+(?:the\s+)?" + measures + r")\b",
                                   applicable, re.I)
    if changed or (related and (not table_unchanged or numeric_correction)):
        ambiguous("publisher correction context makes original numeric edition ambiguous")
    return {"status": "NumericTablesUnchanged" if related else "NoApplicableCurrentNotice",
            "scope": "dated archive page and captured current revision notice",
            "publisher_archive_representation": True}


def put(data, store):
    digest = ff.b3(data)
    os.makedirs(store, exist_ok=True)
    dest = os.path.join(store, digest[7:])
    with tempfile.NamedTemporaryFile(dir=store) as stage:
        stage.write(data)
        stage.flush()
        os.fsync(stage.fileno())
        try:
            os.link(stage.name, dest)
        except FileExistsError:
            eia.load_locator({"blake3": digest, "bytes": len(data)}, store)
    ff.fa._fsync_dir(store)
    return {"blake3": digest, "bytes": len(data)}


def fetch_bytes(url, source_name="WPSR"):
    try:
        request = urllib.request.Request(url, headers={"User-Agent": ff.UA})
        with urllib.request.urlopen(request, timeout=120) as response:
            status = response.status
            # Refuse redirects outside this exact edition/context; the observed final URL is retained.
            final_url = response.geturl()
            length = response.headers.get("Content-Length")
            data = response.read(MAX_BYTES + 1)
            headers = {key: response.headers.get(key) for key in ("Last-Modified", "ETag", "Content-Type")}
        completed = ff.iso(ff.now())
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=f"{source_name} evidence fetch failed",
                         http_status=getattr(exc, "code", None)) from None
    if status != 200 or final_url != url or len(data) > MAX_BYTES:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=f"{source_name} fetch was redirected, oversized or unsuccessful")
    if length is not None and (not length.isdigit() or int(length) != len(data)):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=f"incomplete {source_name} HTTP response")
    return data, {"url": url, "http_status": status, "utc": completed, "time_basis": "response_complete",
                  "response_headers": headers}


def derived(page_data, page_address, payload_data, notice_data, policy_data, tables):
    identity = parse_page(page_data, page_address, tables)
    rows = []
    for wanted in identity["payloads"]:
        key = (wanted["table"], wanted["url"])
        if key not in payload_data:
            unsupported("explicitly linked WPSR payload is missing")
        data = payload_data[key]
        if wanted["table"] == "psw02.2":
            rows.extend(parse_consolidated(data, identity["release_date"], identity["target_week"], identity["tables"]))
        else:
            rows.extend(parse_table(data, int(wanted["table"][5:]), identity["target_week"]))
    if set(payload_data) != {(p["table"], p["url"]) for p in identity["payloads"]}:
        unsupported("bundle contains a payload not linked by the dated archive page")
    revision = correction_context(identity["page_text"], notice_data, policy_data,
                                  identity["release_date"], identity["target_week"])
    return {key: identity[key] for key in ("release_date", "release_label", "target_week", "tables")} | {
        "availability": availability(identity["release_date"]),
        "rows": sorted(rows, key=lambda row: row["series"]), "revision_check": revision}


def provenance_of(origins):
    """The provenance label for a report built from these payload tables or URLs. Archive-only reports are unchanged."""
    import wpsr_release_host as host
    labels = {host.PROVENANCE if host.HOST in origin else PROVENANCE for origin in origins}
    return "+".join(sorted(labels)) or PROVENANCE


def capture(page_address, ledger, store, tables=TABLES):
    page_url(page_address)
    page_data, page_receipt = fetch_bytes(page_address)
    identity = parse_page(page_data, page_address, tables)
    payloads, payload_data = [], {}
    raw = [(page_data, page_receipt)]
    for item in identity["payloads"]:
        data, receipt = fetch_bytes(item["url"])
        receipt["table"] = item["table"]
        payloads.append(receipt)
        payload_data[(item["table"], item["url"])] = data
        raw.append((data, receipt))
    policy_data, policy_receipt = fetch_bytes(POLICY_URL)
    notice_data, notice_receipt = fetch_bytes(NOTICE_URL)
    raw += [(policy_data, policy_receipt), (notice_data, notice_receipt)]
    computed = derived(page_data, page_address, payload_data, notice_data, policy_data, identity["tables"])
    completed = ff.iso(ff.now())
    if instant(completed) < instant(computed["availability"]["earliest"]):
        unsupported("archive claims a release date after the completed capture")
    for data, receipt in raw:
        receipt.update(put(data, store))
    bundle = {"schema": SCHEMA, "parser": PARSER, "source_id": SOURCE, "captured_utc": completed,
              "payload_kind": "ObservedPayload", "provenance": PROVENANCE, "binding_verified": True,
              "qualification_asserted": False, "policy_basis": POLICY_BASIS,
              "evidence": {"page": page_receipt, "payloads": payloads,
                           "policy": policy_receipt, "revision_notice": notice_receipt}, **computed}
    locator = put(ff.canonical(bundle), store)
    entry = {"bundle_blake3": locator["blake3"], "bytes": locator["bytes"],
             **{key: bundle[key] for key in ("source_id", "release_date", "release_label", "target_week", "captured_utc")}}
    eia.append_receipt(os.path.join(ledger, INDEX), entry)
    return {**bundle, "bundle": locator}


def verify_receipt(receipt, store, completed):
    if not isinstance(receipt, dict) or receipt.get("http_status") != 200 or receipt.get("time_basis") != "response_complete":
        unsupported("WPSR evidence lacks a successful completed HTTP receipt")
    if instant(receipt.get("utc")) > instant(completed):
        unsupported("WPSR bundle predates a required evidence capture")
    headers = receipt.get("response_headers")
    if (not isinstance(receipt.get("url"), str) or not isinstance(headers, dict)
            or set(headers) != {"Last-Modified", "ETag", "Content-Type"}
            or any(value is not None and not isinstance(value, str) for value in headers.values())):
        unsupported("WPSR response metadata is missing")
    return eia.load_locator(receipt, store)


def releases(ledger, store):
    """Load and verify every indexed bundle from original retained evidence."""
    return verify_entries(eia.read_receipts(os.path.join(ledger, INDEX)), store)


def verify_entries(entries, store):
    """Verify an immutable source-index snapshot against its retained raw objects."""
    if not isinstance(entries, list) or any(not isinstance(entry, dict) for entry in entries):
        unsupported("WPSR source-index snapshot must contain object records")
    output = []
    for entry in entries:
        locator = {"blake3": entry.get("bundle_blake3"), "bytes": entry.get("bytes")}
        try:
            bundle = json.loads(eia.load_locator(locator, store), object_pairs_hook=eia.unique_object)
        except (ValueError, UnicodeError):
            unsupported("malformed WPSR bundle JSON")
        if not isinstance(bundle, dict):
            unsupported("WPSR bundle is not an object")
        for key in ("source_id", "release_date", "release_label", "target_week", "captured_utc"):
            if entry.get(key) != bundle.get(key):
                unsupported("WPSR index identity differs from its immutable bundle")
        import wpsr_release_host as host
        if bundle.get("provenance") == host.PROVENANCE:
            host.verify(bundle, store)
            output.append({**bundle, "bundle": locator})
            continue
        expected = {"schema": SCHEMA, "parser": PARSER, "source_id": SOURCE, "payload_kind": "ObservedPayload",
                    "provenance": PROVENANCE, "binding_verified": True, "qualification_asserted": False,
                    "policy_basis": POLICY_BASIS}
        if any(bundle.get(key) != value for key, value in expected.items()):
            unsupported("WPSR bundle provenance or installed parser contract differs")
        completed = bundle.get("captured_utc")
        instant(completed)
        evidence = bundle.get("evidence")
        if not isinstance(evidence, dict) or set(evidence) != {"page", "payloads", "policy", "revision_notice"}:
            unsupported("WPSR bundle evidence set is incomplete")
        if (not isinstance(evidence["policy"], dict) or evidence["policy"].get("url") != POLICY_URL
                or not isinstance(evidence["revision_notice"], dict) or evidence["revision_notice"].get("url") != NOTICE_URL
                or not isinstance(evidence["page"], dict) or not isinstance(evidence["payloads"], list)):
            unsupported("WPSR policy or page evidence identity changed")
        page_data = verify_receipt(evidence["page"], store, completed)
        policy_data = verify_receipt(evidence["policy"], store, completed)
        notice_data = verify_receipt(evidence["revision_notice"], store, completed)
        payload_data = {}
        for receipt in evidence["payloads"]:
            data = verify_receipt(receipt, store, completed)
            if not isinstance(receipt.get("table"), str):
                unsupported("WPSR payload table identity is missing")
            key = (receipt.get("table"), receipt.get("url"))
            if key in payload_data:
                unsupported("duplicate WPSR payload evidence")
            payload_data[key] = data
        if not isinstance(bundle.get("tables"), list):
            unsupported("WPSR bundle table selection is missing")
        computed = derived(page_data, evidence["page"].get("url"), payload_data,
                           notice_data, policy_data, bundle["tables"])
        if any(bundle.get(key) != value for key, value in computed.items()):
            raise ff.Refused(505, "digest_mismatch", 8, detail="normalized WPSR data differs from retained publisher evidence")
        if instant(completed) < instant(computed["availability"]["earliest"]):
            unsupported("WPSR release date is later than its capture")
        output.append({**bundle, "bundle": locator})
    return output


def select_verified(bundles, target_week, as_of, mode, series=None):
    """Select from already verified bundles; do not pass unverified caller JSON."""
    day(target_week)
    cutoff = instant(as_of)
    if mode not in MODES:
        unsupported("WPSR selection requires an explicit availability mode")
    candidates = [bundle for bundle in bundles if bundle["target_week"] == target_week]
    if not candidates:
        return None
    # Any known conflicting edition invalidates first-release identity, even at an earlier cutoff.
    labels = {bundle["release_label"] for bundle in candidates}
    if len(labels) != 1:
        ambiguous("multiple publisher edition labels claim the same reporting week")
    payloads = {}
    for bundle in candidates:
        for receipt in bundle["evidence"]["payloads"]:
            name = receipt["table"]
            identity = (receipt["url"], receipt["blake3"], receipt["bytes"])
            if name in payloads and payloads[name] != identity:
                ambiguous("publisher payload changed for a captured WPSR edition")
            payloads[name] = identity
    visible = [bundle for bundle in candidates
               if instant(bundle["availability"]["latest"] if mode == "PubliclyAvailableAtTime"
                          else bundle["captured_utc"]) <= cutoff]
    if not visible:
        return None
    # A caller can request a subset of legacy tables. Prefer the complete visible
    # capture; contradictory values across old/new format captures are forbidden.
    values = {}
    for bundle in candidates:
        for row in bundle["rows"]:
            key = row["series"]
            value = (Decimal(row["value"]), row["unit"], row["observation_kind"])
            if key in values and values[key] != value:
                ambiguous("captured formats disagree about the edition's current-week values")
            values[key] = value
    if series is not None:
        visible = [bundle for bundle in visible if any(row["series"] == series for row in bundle["rows"])]
        if not visible:
            return None
    chosen = min(visible, key=lambda b: (-len(b["rows"]), instant(b["captured_utc"]), b["bundle"]["blake3"]))
    return {**chosen, "as_of": as_of, "mode": mode}


def select(ledger, store, target_week, as_of, mode, series=None):
    return select_verified(releases(ledger, store), target_week, as_of, mode, series=series)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("fetch", "as-of"))
    parser.add_argument("--release-url")
    parser.add_argument("--target-week")
    parser.add_argument("--series")
    parser.add_argument("--as-of")
    parser.add_argument("--mode", choices=MODES)
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--tables", type=int, nargs="+", default=list(TABLES))
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0 for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "fetch":
            if not args.release_url:
                unsupported("--release-url is required")
            result = capture(args.release_url, args.ledger, args.store, args.tables)
        else:
            if not args.target_week or not args.as_of or not args.mode:
                unsupported("--target-week, --as-of and --mode are required")
            result = select(args.ledger, args.store, args.target_week, args.as_of, args.mode, series=args.series)
            if result is None:
                raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                                 detail="no verified WPSR edition is visible for this week and cutoff")
            if args.series is not None:
                result["rows"] = [row for row in result["rows"] if row["series"] == args.series]
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())

