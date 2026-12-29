#!/usr/bin/env python3
"""Create successive immutable WK0 question sets from an explicit release schedule.

describe --template FILE
    prints the exact template digest and the cohort that the schedule must cover.
preview|freeze --template FILE --schedule FILE --ledger DIR --store DIR
    verifies the complete next cohort and its archived inputs. Freeze retains the
    template and generated question document under the existing registration lock.

The schedule declares every target week (or F6 calendar month), reporting horizon, release deadline and
cutoff provenance. No release dates or civil-time transitions are inferred.
Creation time is the actual clock; --inputs-as-of cannot backdate a round.
Build, register and replay use the existing WK0 path and its frozen input cutoff.
"""
import argparse
import copy
import datetime as dt
import json
import math
import os
import re
import sys

import eia_vintages as eia
import forl_forecast as ff
import frozen_questions as frozen
import wk0_registrations as wk

SCHEDULE_SCHEMA = "forl.forecast.round-schedule.v1"
ROUND_SCHEMA = "forl.forecast.round.v1"
MARKER = "round"
BOUNDARY_ADJUSTMENT = "utc_boundary_adjustment_seconds"
RELEASE_KEYS = {"questions", "target_week", "horizon", "release_due",
                "release", "cutoff_source", "cutoff_note"}
MONTHLY_RELEASE_KEYS = (RELEASE_KEYS - {"target_week"}) | {"target_month"}
DAY = 86400


def unsupported(detail, **context):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail, **context)


def mismatch(detail, **context):
    raise ff.Refused(505, "digest_mismatch", 8, detail=detail, **context)


def instant(value, field):
    return wk.input_instant(value, field)


def identifier(value):
    return isinstance(value, str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,79}", value)


def text(value, field):
    if not isinstance(value, str) or not value.strip() or any(ord(c) < 32 for c in value):
        unsupported("expected a nonempty, single-line string", field=field)
    return value


def decode(raw):
    try:
        value = json.loads(raw, object_pairs_hook=eia.unique_object)
    except (ValueError, UnicodeError) as exc:
        unsupported("malformed JSON or duplicate object member")
    if not isinstance(value, dict):
        unsupported("expected a JSON object")
    ff.canonical(value)  # Reject noncanonical numerical values such as JSON floats.
    return value


def day(value, field):
    if not isinstance(value, str) or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", value):
        unsupported("expected a YYYY-MM-DD reporting date", field=field)
    try:
        return dt.date.fromisoformat(value)
    except ValueError:
        unsupported("invalid reporting date", field=field)


def weekly_horizon(horizon, target, field):
    if not isinstance(horizon, dict) or set(horizon) != {"start", "end"}:
        unsupported("weekly horizon requires start and end UTC instants", field=field)
    start, end = (instant(horizon[key], f"{field}.{key}") for key in ("start", "end"))
    if not 6 * DAY <= end - start <= 8 * DAY:
        unsupported("weekly horizon must span six to eight days", field=field)
    if not day(horizon["start"][:10], field) <= target <= day(horizon["end"][:10], field):
        unsupported("target reporting date is outside its horizon", field=field)
    return start, end


def template_document(raw):
    document = decode(raw)
    questions = document.get("questions")
    if not isinstance(questions, list) or not questions:
        unsupported("template requires a nonempty questions array")
    known = set()
    for q in questions:
        if not isinstance(q, dict):
            unsupported("each template question must be an object")
        fields = ("qid", "family", "source_id", "series", "observable", "propkey", "support",
                  "quantity", "unit", "aggregation", "region", "region_kind", "visibility")
        for field in fields:
            text(q.get(field), f"question.{field}")
        if q["qid"] in known:
            unsupported("duplicate template question", question=q["qid"])
        known.add(q["qid"])
        if q["family"] not in wk.SCORABLE_FAMILIES or q["source_id"] != wk.FAMILIES[q["family"]]["source"]:
            unsupported("round generation supports WK0 F1, F2, F3 and monthly F4/F6 sources")
        if q["visibility"] != "Public":
            unsupported("round template must describe public aggregates")
        if q["family"] == "F4":
            wk.imports.validate(q)
        elif q["family"] == "F6":
            wk.validate_epa_question(q)
        else:
            target = day(q.get("target_week"), "template.target_week")
            weekly_horizon(q.get("horizon"), target, "template.horizon")
            if target.weekday() != (1 if q["family"] == "F3" else 4):
                unsupported("template reporting weekday differs from its source", question=q["qid"])
        if type(q.get("decimals")) is not int or q["decimals"] < 0:
            unsupported("template requires nonnegative integer decimals", question=q["qid"])
        if q["family"] == "F3":
            text(q.get("cer_region"), "cer_region")
        if q.get("input_format") == wk.wpsr_inputs.FORMAT:
            wk.pinned_input_manifest(q)
        else:
            if q.get("input_format") not in (None, eia.FORMAT, wk.cer.FORMAT, wk.epa.FORMAT, wk.imports.FORMAT,
                                             wk.workbook.FORMAT):
                unsupported("unsupported template input format", question=q["qid"])
            if q.get("input_format") == wk.cer.FORMAT:
                wk.validate_cer_question(q)
            if q.get("input_format") == wk.workbook.FORMAT:
                wk.workbook.validate(q)
            urls = q.get("input_urls")
            if (not isinstance(urls, list) or not urls
                    or any(not isinstance(url, str) or not url for url in urls) or len(set(urls)) != len(urls)):
                unsupported("template requires distinct input URLs", question=q["qid"])
    return document


def schedule_document(raw):
    schedule = decode(raw)
    required = {"schema", "round_id", "template_blake3", "inputs_as_of", "releases"}
    if (set(schedule) - {"input_manifests"} != required
            or schedule.get("schema") != SCHEDULE_SCHEMA or not identifier(schedule.get("round_id"))):
        unsupported("expected a round-schedule v1 with a safe round_id and explicit fields")
    if not isinstance(schedule["template_blake3"], str) or not frozen.DIGEST.fullmatch(schedule["template_blake3"]):
        unsupported("schedule requires the exact template BLAKE3")
    instant(schedule["inputs_as_of"], "inputs_as_of")
    releases = schedule["releases"]
    if not isinstance(releases, list) or not releases:
        unsupported("schedule requires explicit releases")
    used = set()
    for release in releases:
        if not isinstance(release, dict):
            unsupported("release must be an object")
        monthly = "target_month" in release
        required_release = MONTHLY_RELEASE_KEYS if monthly else RELEASE_KEYS
        optional = {BOUNDARY_ADJUSTMENT, "history_months"} if monthly else {BOUNDARY_ADJUSTMENT}
        if set(release) - optional != required_release:
            unsupported("release fields are missing or unknown")
        ids = release["questions"]
        if (not isinstance(ids, list) or not ids or any(not isinstance(qid, str) or not qid for qid in ids)
                or len(ids) != len(set(ids)) or used.intersection(ids)):
            unsupported("each template question must occur exactly once in the schedule")
        used.update(ids)
        release["questions"] = sorted(ids)
        if monthly:
            target = wk.monthly.month(release["target_month"])
            start, end = wk.monthly.validate_horizon(release["horizon"], target)
        else:
            target = day(release["target_week"], "target_week")
            start, end = weekly_horizon(release["horizon"], target, "horizon")
        if instant(release["release_due"], "release_due") <= end:
            unsupported("resolving release must follow the reporting horizon")
        if release["cutoff_source"] not in wk.CUTOFF_SOURCES:
            unsupported("declare a cutoff or cite a published schedule; observed updates cannot set it")
        for field in ("release", "cutoff_note"):
            text(release[field], field)
        adjustment = release.get(BOUNDARY_ADJUSTMENT, {"start": 0, "end": 0})
        if (not isinstance(adjustment, dict) or set(adjustment) != {"start", "end"}
                or any(type(value) is not int or value not in (-3600, 0, 3600) for value in adjustment.values())):
            unsupported(f"{BOUNDARY_ADJUSTMENT} requires start/end integer seconds from -3600, 0, 3600")
        if monthly and any(adjustment.values()):
            unsupported("calendar-month UTC horizons do not admit weekly civil-time boundary adjustments")
        release[BOUNDARY_ADJUSTMENT] = adjustment
    releases.sort(key=lambda row: row["questions"])
    manifests = schedule.setdefault("input_manifests", {})
    if (not isinstance(manifests, dict) or any(not isinstance(key, str) for key in manifests)
            or any(not isinstance(value, dict) for value in manifests.values())):
        unsupported("input_manifests must map template question ids to explicit locators")
    return schedule


def describe(template):
    raw = ff.read_bytes(template)
    document = template_document(raw)
    result = {"schema": SCHEDULE_SCHEMA, "template_blake3": ff.b3(raw),
              "cohort": [{key: q.get(key) for key in ("qid", "family", "source_id", "series", "region", "unit",
                                                   wk.target_field(q), "horizon", "input_format")}
                         for q in document["questions"]],
              "release_fields": sorted(RELEASE_KEYS),
              "optional_release_field": BOUNDARY_ADJUSTMENT,
              "requires_explicit_calendar": True, "qualification_asserted": False}
    if any(q["family"] in ("F4", "F6") for q in document["questions"]):
        result["monthly_release_fields"] = sorted(MONTHLY_RELEASE_KEYS)
    if any(q["family"] == "F4" for q in document["questions"]):
        result["optional_f4_release_fields"] = ["history_months"]
    return result


def verify_inputs(q, ledger, store, frozen_utc, grants, terms, cache):
    resolved = wk.resolve_inputs(q, ledger, store=store)
    if q.get("input_format") == wk.wpsr_inputs.FORMAT:
        if instant(q["input_manifest"]["utc"], "input_manifest.utc") > instant(frozen_utc, "frozen_utc"):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="derived input was assembled after this round's actual creation")
    wk.verify_input_vintage(resolved, ledger, store, cache)
    for loc in resolved["inputs"]:
        wk.require_analyze(loc["source_id"], grants, terms)
        if loc["blake3"] not in cache:
            cache[loc["blake3"]] = wk.load_input(loc["blake3"], store)
        if type(loc["bytes"]) is not int or len(cache[loc["blake3"]]) != loc["bytes"]:
            mismatch("selected input length differs from its locator", question=q["qid"])
    observations = wk.parse_source(resolved, cache[resolved["inputs"][0]["blake3"]],
                                   ledger=ledger, store=store, cache=cache)
    if not observations:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, question=q["qid"], detail="no model observations")
    if q["family"] == "F4":
        # Parsing verifies every declared month, workbook and share against the frozen cutoff.
        return
    if q["family"] == "F6":
        if (instant(wk.monthly.horizon(observations[-1][0])["end"], "reporting_month.end")
                > instant(q["inputs_as_of"], "inputs_as_of")):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                             detail="selected reporting month had not ended by the frozen cutoff")
        lead = wk.monthly.distance(wk.monthly.month(q["target_month"]), observations[-1][0])
        if not 1 <= lead <= wk.monthly.SEASONAL_MONTHS:
            unsupported("F6 target must follow the input anchor by one to twelve calendar months", question=q["qid"])
        return
    if observations[-1][0] > dt.date.fromisoformat(q["inputs_as_of"][:10]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                         detail="selected input contains an observation after the frozen cutoff")
    lead_days = (dt.date.fromisoformat(q["target_week"]) - observations[-1][0]).days
    if lead_days <= 0 or lead_days % 7:
        unsupported("target must follow the selected input anchor by positive whole weeks", question=q["qid"])


def generate(template, schedule, frozen_utc, preregistration, policy):
    old_questions = {q["qid"]: q for q in template["questions"]}
    named = {qid for release in schedule["releases"] for qid in release["questions"]}
    if named != set(old_questions):
        unsupported("schedule must cover the complete template cohort exactly once",
                    missing=sorted(set(old_questions) - named), unknown=sorted(named - set(old_questions)))
    if set(schedule["input_manifests"]) - set(old_questions):
        unsupported("input manifest names a question outside the template")
    created = instant(frozen_utc, "frozen_utc")
    if instant(schedule["inputs_as_of"], "inputs_as_of") > created:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="input cutoff is after the round's actual creation")
    questions, lineage = [], []
    for release in schedule["releases"]:
        if instant(release["release_due"], "release_due") <= created:
            raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                             detail="release cutoff has elapsed before the new round")
        monthly = "target_month" in release
        for old_id in release["questions"]:
            old = old_questions[old_id]
            if monthly != (old["family"] in ("F4", "F6")):
                unsupported("calendar-month releases apply only to F4 and F6; weekly questions require target_week", question=old_id)
            if monthly:
                target = wk.monthly.month(release["target_month"])
                prior = wk.monthly.month(old["target_month"])
                if wk.monthly.distance(target, prior) <= 0:
                    unsupported("target must advance its template by positive whole calendar months", question=old_id)
                wk.monthly.validate_horizon(release["horizon"], target)
            else:
                target = day(release["target_week"], "target_week")
                prior = day(old["target_week"], "template.target_week")
                advance = (target - prior).days
                if advance <= 0 or advance % 7:
                    unsupported("target must advance its template by a positive whole number of weeks", question=old_id)
                old_endpoints = weekly_horizon(old["horizon"], prior, "template.horizon")
                for key, endpoint in zip(("start", "end"), old_endpoints):
                    if instant(release["horizon"][key], f"horizon.{key}") != (
                            endpoint + advance * DAY + release[BOUNDARY_ADJUSTMENT][key]):
                        unsupported("reporting horizon must preserve the template period; declare civil-time "
                                    "boundary adjustments explicitly", question=old_id)
            q = copy.deepcopy(old)
            q.pop("inputs", None)
            qid = f"{old['family']}-{schedule['round_id']}-" + ff.b3(ff.canonical(
                [schedule["template_blake3"], old_id, schedule["round_id"]]))[7:39]
            q.update(qid=qid, **{wk.target_field(old): release[wk.target_field(old)]},
                     horizon=copy.deepcopy(release["horizon"]),
                     instance=(f"month {release['target_month']}" if monthly else f"week ending {release['target_week']}"),
                     release=release["release"],
                     release_due=release["release_due"], cutoff_source=release["cutoff_source"],
                     cutoff_note=release["cutoff_note"], cutoff_pinned_utc=frozen_utc,
                     inputs_as_of=schedule["inputs_as_of"])
            loc = schedule["input_manifests"].get(old_id)
            if "history_months" in release:
                periods = release["history_months"]
                if old["family"] != "F4" or not isinstance(periods, list) or not periods:
                    unsupported("history_months requires an F4 release and explicit input months", question=old_id)
                q["history_months"] = list(periods)
                q["input_urls"] = [wk.imports.company().source_url(wk.monthly.label(wk.monthly.month(p))) for p in periods]
            if old["family"] == "F4":
                if loc is not None:
                    unsupported("F4 requires native monthly workbooks", question=old_id)
                wk.imports.validate(q)
            if loc is not None:
                q.pop("input_urls", None)
                q.update(input_format=wk.wpsr_inputs.FORMAT, input_manifest=copy.deepcopy(loc))
            elif q.get("input_format") == wk.wpsr_inputs.FORMAT:
                unsupported("a derived-input question needs an explicit manifest in this schedule", question=old_id)
            try:
                wk.validate_question_policy(q, policy)
            except (KeyError, TypeError):
                unsupported("invalid template or preregistration policy", question=old_id)
            questions.append(q)
            lineage.append({"template_question": old_id, "question": qid})
    return {"schema": ROUND_SCHEMA, "frozen_utc": frozen_utc, "inputs_as_of": schedule["inputs_as_of"],
            MARKER: {"round_id": schedule["round_id"], "template_blake3": schedule["template_blake3"],
                     "schedule_blake3": ff.b3(ff.canonical(schedule)), "schedule": schedule,
                     "preregistration_blake3": preregistration, "lineage": lineage},
            "questions": questions}


def prepare(ledger, template, schedule, store, *, locked=False):
    ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
    if not locked:
        with ff.registration_lock(ledger, exclusive=False):
            return prepare(ledger, template, schedule, store, locked=True)
    template_raw = ff.read_bytes(template)
    original = template_document(template_raw)
    declared = schedule_document(ff.read_bytes(schedule))
    sets = frozen.QuestionSets(ledger)
    source_digest = sets._add(template_raw)
    if source_digest != declared["template_blake3"]:
        mismatch("template bytes differ from the schedule's exact commitment")
    proof, policy_raw = wk.prereg_binding(wk.PreregLedger(ledger.root))
    policy = decode(policy_raw)
    retained = []
    for digest, (raw, _) in sets._documents.items():
        doc = decode(raw)
        marker = doc.get(MARKER)
        if doc.get("schema") == ROUND_SCHEMA and isinstance(marker, dict) and marker.get("round_id") == declared["round_id"]:
            retained.append((digest, raw, doc))
    if len(retained) > 1:
        mismatch("multiple retained documents claim one round identity", round_id=declared["round_id"])
    current = ff.iso(ff.now())
    frozen_utc = retained[0][2].get("frozen_utc") if retained else current
    if instant(frozen_utc, "frozen_utc") > instant(current, "now"):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="retained round's creation time is in the future")
    document = generate(original, declared, frozen_utc, proof["blake3"], policy)
    raw = ff.canonical(document) + b"\n"
    digest = ff.b3(raw)
    if retained and (retained[0][0] != digest or retained[0][1] != raw):
        mismatch("round identity already names different frozen content", round_id=declared["round_id"])
    grants, terms = wk.run_inputs(ledger.root)
    cache = {}
    for q in document["questions"]:
        eligible = wk.eligibility(q, grants, terms)
        if eligible["status"] != "eligible":
            if eligible["code"] is not None:
                raise ff.Refused(eligible["code"], eligible["name"], eligible["exit"],
                                 subcase=eligible["subcase"], detail=eligible["reasons"], question=q["qid"])
            unsupported("generated question lacks a pinned eligible cutoff", question=q["qid"])
        verify_inputs(q, ledger.root, store, frozen_utc, grants, terms, cache)
    sets._add(raw, digest)
    return document, digest, bool(retained), sets


def check_live_cutoffs(document):
    current = instant(ff.iso(ff.now()), "now")
    if current < instant(document["frozen_utc"], "frozen_utc"):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="clock moved backwards during round creation")
    if any(current >= instant(q["release_due"], "release_due") for q in document["questions"]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                         detail="release cutoff elapsed before the new round could be retained")


def result(document, digest, existed, ledger, store, retained):
    path = frozen.archive_path(ledger, digest)
    prefix = [sys.executable, os.path.join(wk.HERE, "wk0_registrations.py")]
    common = ["--ledger", ledger.root, "--questions", path, "--store", store, *wk.BUDGET_FLAGS]
    return {"round_id": document[MARKER]["round_id"], "questions_digest": digest,
            "questions_path": path, "frozen_utc": document["frozen_utc"],
            "inputs_as_of": document["inputs_as_of"], "questions": len(document["questions"]),
            "retained": retained or existed, "reused": existed, "qualification_asserted": False,
            "template_blake3": document[MARKER]["template_blake3"],
            "schedule_blake3": document[MARKER]["schedule_blake3"],
            "question_ids": [q["qid"] for q in document["questions"]],
            "next_commands": {name: [*prefix, name, *common] for name in ("terms", "build", "register")}}


def preview_round(ledger, template, schedule, store):
    ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
    document, digest, existed, _ = prepare(ledger, template, schedule, store)
    return result(document, digest, existed, ledger, store, False)


def freeze_round(ledger, template, schedule, store):
    ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
    with ff.registration_lock(ledger, exclusive=True):
        document, digest, existed, sets = prepare(ledger, template, schedule, store, locked=True)
        if not existed:
            check_live_cutoffs(document)
        frozen.retain(sets, document[MARKER]["template_blake3"])
        if not existed:
            check_live_cutoffs(document)
        frozen.retain(sets, digest, before_publish=None if existed else lambda: check_live_cutoffs(document))
    return result(document, digest, existed, ledger, store, True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("describe", "preview", "freeze"))
    parser.add_argument("--template", required=True)
    for name in ("schedule", "ledger", "store"):
        parser.add_argument("--" + name)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "describe":
            if args.schedule:
                unsupported("describe reads only the template")
            output = describe(args.template)
        else:
            if not all((args.schedule, args.ledger, args.store)):
                unsupported("preview and freeze require --schedule, --ledger and --store")
            operation = freeze_round if args.command == "freeze" else preview_round
            output = operation(args.ledger, args.template, args.schedule, args.store)
        code = 0
    except ff.Refused as exc:
        output, code = exc.record(), exc.exit_code
    print(json.dumps(output, sort_keys=True, indent=1))
    return code


if __name__ == "__main__":
    sys.exit(main())
