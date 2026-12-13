#!/usr/bin/env python3
"""Read-only release monitoring over verified WPSR archive evidence (BD-316 slice).

Supply an explicit publisher schedule, including the UTC expected instant and
grace for every reporting week. No weekly date, holiday shift or grace is inferred.
The report reconstructs overdue and recovery intervals at --as-of, identifies
affected questions, and keeps partial-table arrivals separate. It never fetches,
registers forecasts, changes source health, or writes to the archive.

RecordedBySystem measures this archive's readiness at capture completion.
PubliclyAvailableAtTime preserves the publisher's whole-day availability bounds;
an interval straddling a deadline cannot establish whether publication was late.
An absent capture means NotObserved, never proof that a publisher did not publish.
"""
import argparse
import datetime as dt
import json
import math
import os
import re
import sys
from decimal import Decimal, ROUND_FLOOR
from zoneinfo import ZoneInfo

import eia_vintages as eia
import forl_forecast as ff
import frozen_questions
import wpsr_releases as wpsr


SCHEDULE_SCHEMA = "forl.wpsr.watch-schedule.v1"
SCHEMA = "forl.wpsr.watchdog.v1"
SCHEDULE_URL = "https://www.eia.gov/petroleum/supply/weekly/schedule.php"
MAX_RELEASES = 10000
MAX_DOCUMENT_BYTES = 4 * 1024 * 1024
MAX_CAPTURE_ENTRIES = 10000
MAX_QUESTIONS = 10000
STATUSES = ("NotYetDue", "AwaitingRelease", "Overdue", "AvailabilityUncertain",
            "OnTime", "Recovered", "ObservedTimingUncertain")
SERIES_TABLE = {wpsr.series(table, padd): table for table in wpsr.TABLES for padd in range(1, 6)}


def invalid_schedule(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, subcase="registry_load_rejected", detail=detail)


def read_document(path):
    """Bound the supplied configuration before parsing it; never follow remote URLs."""
    try:
        with open(path, "rb") as source:
            raw = source.read(MAX_DOCUMENT_BYTES + 1)
    except OSError as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, path=str(path)) from exc
    if len(raw) > MAX_DOCUMENT_BYTES:
        wpsr.unsupported("watchdog input document exceeds 4 MiB")
    return raw


def utc_text(value):
    """Format exact epoch seconds without a float or loss of subsecond precision."""
    whole = value.to_integral_value(rounding=ROUND_FLOOR)
    try:
        stamp = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc) + dt.timedelta(seconds=int(whole))
    except (OverflowError, ValueError):
        invalid_schedule("expected release plus grace is outside the UTC calendar")
    tail = format(value - whole, "f").partition(".")[2].rstrip("0")
    return stamp.strftime("%Y-%m-%dT%H:%M:%S") + ("." + tail if tail else "") + "Z"


def seconds_text(value):
    text = format(value, "f")
    return text.rstrip("0").rstrip(".") if "." in text else text


def identifier(value):
    return isinstance(value, str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.:-]{0,127}", value) is not None


def load_schedule(path):
    raw = read_document(path)
    try:
        schedule = json.loads(raw, object_pairs_hook=eia.unique_object)
    except (ValueError, UnicodeError):
        invalid_schedule("watchdog schedule must be strict UTF-8 JSON")
    if (not isinstance(schedule, dict) or set(schedule) != {"schema", "source_id", "calendar", "releases"}
            or schedule["schema"] != SCHEDULE_SCHEMA or schedule["source_id"] != wpsr.SOURCE):
        invalid_schedule("watchdog requires an explicit WPSR schedule with the declared schema")
    calendar = schedule["calendar"]
    if (not isinstance(calendar, dict) or set(calendar) != {"id", "source_url"}
            or not identifier(calendar["id"]) or calendar["source_url"] != SCHEDULE_URL):
        invalid_schedule("calendar requires an id and the official WPSR publisher schedule URL")
    rows = schedule["releases"]
    if not isinstance(rows, list) or not 1 <= len(rows) <= MAX_RELEASES:
        invalid_schedule("watchdog schedule requires 1 to 10000 explicit releases")
    seen, normalized = set(), []
    for row in rows:
        if (not isinstance(row, dict)
                or set(row) != {"target_week", "expected_utc", "grace_seconds", "tables", "consumers"}):
            invalid_schedule("every release must declare its reporting week, expected UTC, grace, tables and consumers")
        week = wpsr.day(row["target_week"])
        expected = wpsr.instant(row["expected_utc"])
        # The publisher schedule expresses civil instants at whole-second precision.
        if expected != expected.to_integral_value():
            invalid_schedule("expected release UTC must have whole-second precision")
        expected_utc = utc_text(expected)
        date = dt.datetime.strptime(expected_utc, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=dt.timezone.utc)
        if week.weekday() != 4 or week >= date.astimezone(ZoneInfo("America/New_York")).date():
            invalid_schedule("reporting week must be a Friday before the expected Eastern release day")
        if row["target_week"] in seen:
            invalid_schedule("a reporting week has more than one declared schedule")
        seen.add(row["target_week"])
        grace, tables, consumers = row["grace_seconds"], row["tables"], row["consumers"]
        if type(grace) is not int or grace < 0:
            invalid_schedule("grace_seconds must be explicitly declared as a nonnegative integer")
        deadline = utc_text(expected + grace)
        if (not isinstance(tables, list) or not tables or len(tables) > len(wpsr.TABLES)
                or any(type(table) is not int or table not in wpsr.TABLES for table in tables)
                or len(set(tables)) != len(tables)):
            invalid_schedule("tables must be distinct supported WPSR table numbers (2, 4, 5, 6)")
        if (not isinstance(consumers, list) or len(consumers) > MAX_QUESTIONS
                or any(not identifier(consumer) for consumer in consumers)
                or len(set(consumers)) != len(consumers)):
            invalid_schedule("consumers must be distinct nonempty identifiers")
        normalized.append(dict(row, expected_utc=expected_utc, deadline_utc=deadline,
                               tables=sorted(tables), consumers=sorted(consumers)))
    normalized.sort(key=lambda row: (row["expected_utc"], row["target_week"]))
    return {"calendar": calendar, "releases": normalized}, {
        "schema": SCHEDULE_SCHEMA, "blake3": ff.b3(raw), "bytes": len(raw),
        "basis": "OperatorDeclaredPublisherSchedule", "calendar": calendar,
        "publisher_schedule_independently_verified": False,
    }


def question_dependencies(ledger, path, scheduled):
    """Use the exact supplied document, also checking any retained frozen definitions."""
    if path is None:
        return {}, {"scope": "NotSupplied", "document": None, "matched": [], "uncovered": []}
    raw = read_document(path)
    try:
        json.loads(raw, object_pairs_hook=eia.unique_object)
    except (ValueError, UnicodeError):
        wpsr.unsupported("watchdog question document must be strict UTF-8 JSON")
    sets = frozen_questions.QuestionSets(ledger, path)
    if sets.current_digest != ff.b3(raw):
        raise ff.Refused(505, "digest_mismatch", 8, detail="question document changed during watchdog read")
    if len(sets.current_questions) > MAX_QUESTIONS:
        wpsr.unsupported("watchdog question document exceeds 10000 questions")
    dependencies, matched, uncovered = {}, [], []
    for question in sets.current_questions:
        qid = question["qid"]
        if question.get("source_id") != wpsr.SOURCE:
            uncovered.append({"qid": qid, "reason": "SourceOutsideWatchScope"})
            continue
        week, series = question.get("target_week"), question.get("series")
        wpsr.day(week)
        table = SERIES_TABLE.get(series) if isinstance(series, str) else None
        if table is None and isinstance(series, str):
            table = SERIES_TABLE.get("PET." + series + ".W")
        if week not in scheduled:
            reason = "ReportingWeekNotScheduled"
        elif table is None:
            reason = "SeriesOutsideWatchScope"
        elif table not in scheduled[week]["tables"]:
            reason = "TableNotMonitored"
        else:
            dependencies.setdefault((week, table), []).append(qid)
            matched.append(qid)
            continue
        uncovered.append({"qid": qid, "reason": reason})
    return dependencies, {"scope": "SuppliedQuestionDocument",
                          "document": {"blake3": sets.current_digest, "bytes": len(raw)},
                          "matched": sorted(matched), "uncovered": sorted(uncovered, key=lambda row: row["qid"])}


def first_evidence(candidates, table, cutoff, mode):
    """Each arrival requires this reporting week and actual table evidence, not a new hash."""
    relevant = [bundle for bundle in candidates if table in bundle["tables"]]
    if mode == "RecordedBySystem":
        relevant = [bundle for bundle in relevant if wpsr.instant(bundle["captured_utc"]) <= cutoff]
    else:
        relevant = [bundle for bundle in relevant if wpsr.instant(bundle["availability"]["earliest"]) <= cutoff]
    if not relevant:
        return None
    chosen = min(relevant, key=lambda bundle: (wpsr.instant(bundle["captured_utc"]), bundle["bundle"]["blake3"]))
    interval = (dict(earliest=chosen["captured_utc"], latest=chosen["captured_utc"], basis="FirstFetch")
                if mode == "RecordedBySystem" else chosen["availability"])
    return {"release_label": chosen["release_label"], "release_date": chosen["release_date"],
            "target_week": chosen["target_week"], "bundle": chosen["bundle"],
            "captured_utc": chosen["captured_utc"], "availability": interval,
            "publisher_availability": chosen["availability"]}


def table_status(slot, table, candidates, cutoff, as_of, mode, questions):
    expected, deadline = wpsr.instant(slot["expected_utc"]), wpsr.instant(slot["deadline_utc"])
    evidence = first_evidence(candidates, table, cutoff, mode)
    result = {"table": table, "affected_questions": sorted(questions), "evidence": evidence,
              "stale_interval": None, "delay_seconds": None, "publisher_timing": "Unknown"}
    if evidence is None:
        status = "NotYetDue" if cutoff < expected else "AwaitingRelease" if cutoff <= deadline else "Overdue"
        result["release_evidence"] = "NotObserved"
    else:
        interval = evidence["availability"]
        low, high = wpsr.instant(interval["earliest"]), wpsr.instant(interval["latest"])
        public = evidence["publisher_availability"]
        p_low, p_high = wpsr.instant(public["earliest"]), wpsr.instant(public["latest"])
        result["publisher_timing"] = ("OnTime" if p_high <= deadline else "Late" if p_low > deadline else "Indeterminate")
        if high > cutoff:
            # A dated edition proves a release interval, not a within-day timestamp.
            status = "NotYetDue" if cutoff < expected else "AwaitingRelease" if cutoff <= deadline else "AvailabilityUncertain"
            result["release_evidence"] = "IntervalOnly"
        else:
            result["release_evidence"] = "Observed"
            status = "OnTime" if high <= deadline else "Recovered" if low > deadline else "ObservedTimingUncertain"
            result["delay_seconds"] = {"minimum": seconds_text(max(Decimal(0), low - deadline)),
                                       "maximum": seconds_text(max(Decimal(0), high - deadline))}
            if status == "Recovered":
                result["stale_interval"] = {"after_utc": slot["deadline_utc"], "through_utc": None,
                                             "recovery_availability": interval, "current": False}
    if status == "Overdue":
        result["stale_interval"] = {"after_utc": slot["deadline_utc"], "through_utc": as_of,
                                     "recovery_availability": None, "current": True}
    return dict(result, status=status, stale=status == "Overdue",
                timing_uncertain=status in {"AvailabilityUncertain", "ObservedTimingUncertain"})


def summarize_status(tables):
    present = {row["status"] for row in tables}
    for status in ("Overdue", "AvailabilityUncertain", "AwaitingRelease", "NotYetDue",
                   "ObservedTimingUncertain", "Recovered", "OnTime"):
        if status in present:
            return status
    raise AssertionError("validated schedule has no monitored tables")


def report(schedule_path, ledger, store, as_of, mode, questions=None):
    """Reconstruct one operational readout without modifying any input or retained state."""
    cutoff = wpsr.instant(as_of)
    if mode not in wpsr.MODES:
        wpsr.unsupported("watchdog requires an explicit WPSR availability mode")
    now = wpsr.instant(ff.iso(ff.now()))
    if cutoff > now:
        raise ff.Refused(510, "lookahead_violation", 3, detail="watchdog cutoff is in the future")
    schedule, schedule_ref = load_schedule(schedule_path)
    scheduled = {row["target_week"]: row for row in schedule["releases"]}
    dependencies, coverage = question_dependencies(ledger, questions, scheduled)
    entries = eia.read_receipts(os.path.join(ledger, wpsr.INDEX))
    if len(entries) > MAX_CAPTURE_ENTRIES:
        wpsr.unsupported("watchdog archive snapshot exceeds 10000 capture entries")
    bundles = wpsr.verify_entries(entries, store)
    if any(wpsr.instant(bundle["captured_utc"]) > now for bundle in bundles):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="WPSR archive contains a capture from the future")
    grouped = {}
    for bundle in bundles:
        grouped.setdefault(bundle["target_week"], []).append(bundle)
    releases, stale_questions, uncertain_questions = [], set(), set()
    counts = {status: 0 for status in STATUSES}
    consumers = {}
    for slot in schedule["releases"]:
        week = slot["target_week"]
        candidates = grouped.get(week, [])
        if candidates:
            # Apply the canonical first-release conflict checks to ALL known
            # editions, even if a conflicting capture arrived after this cutoff.
            audit_cutoff = max(candidates, key=lambda bundle: wpsr.instant(bundle["captured_utc"]))["captured_utc"]
            wpsr.select_verified(candidates, week, audit_cutoff, "RecordedBySystem")
        tables = [table_status(slot, table, candidates, cutoff, as_of, mode,
                               dependencies.get((week, table), [])) for table in slot["tables"]]
        status = summarize_status(tables)
        counts[status] += 1
        releases.append({**slot, "status": status, "tables": tables})
        for table in tables:
            if table["stale"]:
                stale_questions.update(table["affected_questions"])
            if table["status"] == "AvailabilityUncertain":
                uncertain_questions.update(table["affected_questions"])
        for consumer in slot["consumers"]:
            consumer_rows = consumers.setdefault(consumer, {"stale_releases": [], "uncertain_releases": []})
            if status == "Overdue":
                consumer_rows["stale_releases"].append(week)
            if status == "AvailabilityUncertain":
                consumer_rows["uncertain_releases"].append(week)
    any_observed = any(table["release_evidence"] == "Observed" for slot in releases for table in slot["tables"])
    health = "Delayed" if counts["Overdue"] else "Unknown" if counts["AvailabilityUncertain"] or not any_observed else "Active"
    return {"schema": SCHEMA, "source_id": wpsr.SOURCE, "as_of": as_of, "mode": mode,
            "scope": "DeclaredWpsrSchedule", "health_basis": "VerifiedArchiveReadiness",
            "schedule": schedule_ref, "monitored_health": health, "qualification_asserted": False,
            "absence_means": "No visible verified capture; publisher nonpublication is not established",
            "archive_frontier": {"entries": len(entries), "blake3": ff.b3(ff.canonical(entries)),
                                 "integrity_scope": "AllCurrentlyRetainedEntries"},
            "release_counts": counts, "releases": releases, "question_coverage": coverage,
            "stale_questions": sorted(stale_questions), "uncertain_questions": sorted(uncertain_questions),
            "consumers": [{"id": consumer, **rows} for consumer, rows in sorted(consumers.items())]}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--schedule", required=True, help="explicit publisher schedule and per-release grace JSON")
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--as-of", required=True)
    parser.add_argument("--mode", required=True, choices=wpsr.MODES)
    parser.add_argument("--questions", help="optional exact question document; retained definitions are also checked")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = report(args.schedule, args.ledger, args.store, args.as_of, args.mode, args.questions)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code
    except OSError as exc:
        print(json.dumps(ff.Refused(506, "input_missing_or_unreadable", 5,
                                   detail="watchdog could not read an input", error=type(exc).__name__).record(), sort_keys=True))
        return 5


if __name__ == "__main__":
    sys.exit(main())
