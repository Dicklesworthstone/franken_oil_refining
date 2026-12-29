#!/usr/bin/env python3
"""RC-07: one forecast round a week on EIA's weekly report, what all rounds together prove so far, and one round a month on EPA's
count of renewable fuel credits (RINs).

  standing_round.py rule   --first-week DAY   writes the claim rule and has both authorities stamp it; once, before the
                                              first round that counts
  standing_round.py open                      registers the next round, each forecast with both timestamps
  standing_round.py open-month                registers the round for the next calendar month on EPA's RIN file
  standing_round.py admit  --commit SHA       after the push: ties the registrations of all rounds to the public commit;
                                              not before a round is whole
  standing_round.py status                    every week since the first: resolved, pending or missed; the wealth of each
                                              account; whether a claim stands. --replay computes every forecast and
                                              baseline again first, which it always does before a claim

  Each takes --ledger DIR, --store DIR and a budget (--cores --mem-gb --wall-min).

`open` takes the newest edition that wpsr_release_host.py has recorded, for the week that ended on a Friday, and asks for
the week two weeks later. That week begins eight days after the Friday. A round that comes later is refused (510) and
stays on the list as missed. `open` also refuses while the source's terms have not been checked within a week.
The rule is in standing_claim.py; the questions and EIA's calendar lie in standing/ below the ledger.

`open-month` takes the newest edition that epa_rins.py has recorded and asks for the first month that has not begun. No claim
rule covers these rounds: they are scored one by one with `wk0_registrations.py score-observed`.
"""
import argparse
import contextlib
import datetime as dt
from fractions import Fraction
import io
import json
import math
import os
import sys
import time
from zoneinfo import ZoneInfo

import epa_rins as epa
import forl_forecast as ff
import monthly_change
import monthly_rin_models as monthly
import standing_claim as claim
import weekly_change
import wk0_registrations as wk
import wk0_rounds as rounds
import wpsr_history_workbook as workbook

EASTERN = ZoneInfo("America/New_York")
WEEK = dt.timedelta(days=7)
LEAD = claim.LEAD_WEEKS * WEEK
SOURCE = "SRC:EIA-03"
CALENDAR_SCHEMA = "forl.forecast.release-calendar.v1"
WEEKLY, MONTHLY = "standing-", "rins-"  # What the names of the rounds begin with.
# Not asked: D7 has too few months, and EPA's first count of D3 has lately been a tenth of its second (docs/forecast/standing_round.md).
FUELS = {"4": "biomass-based diesel", "5": "advanced", "6": "conventional"}
NO_CALENDAR = "EPA names no dates of publication; this is the day after which the question stays open no longer"
TERMS_MAX_AGE = dt.timedelta(days=7)
MARGIN = dt.timedelta(hours=1)


class RuleLedger(ff.Ledger):
    """The rule is stamped and verified by the ledger's own code, like the pre-registration."""

    def body_path(self, rid):
        return self.p("standing", "rule.json")

    def receipt_dir(self, rid):
        return self.p("standing", "receipts")


def read(ledger, name):
    return json.loads(ff.read_bytes(ledger.p("standing", name)))


def utc(moment):
    return moment.astimezone(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


# ---------------------------------------------------------------------------------------------------------------
# The calendar and the questions

def eastern(day, clock="00:00"):
    return dt.datetime.combine(day, dt.time.fromisoformat(clock), tzinfo=EASTERN)


def release_of(calendar, week):
    """When EIA publishes the week that ends on this Friday, by its own schedule; refused beyond what that covers."""
    if calendar.get("schema") != CALENDAR_SCHEMA or week.weekday() != 4:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="expected EIA's release calendar and a Friday")
    if not calendar["first_week"] <= week.isoformat() <= calendar["last_week"]:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, week=week.isoformat(),
                         detail="EIA's recorded calendar does not cover this week: record its current one")
    other = calendar["alternate"].get(week.isoformat())
    if other is not None:
        return eastern(dt.date.fromisoformat(other["date"]), other["time"])
    return eastern(week + dt.timedelta(days=5), calendar["standard"]["time"])


def horizon(week):
    """The reporting week: seven days, from Saturday to Friday, in the time of EIA's office."""
    return eastern(week - dt.timedelta(days=6)), eastern(week + dt.timedelta(days=1))


def template(first_round):
    """Round 1's eleven questions on the weekly report, asked of the weekly history workbook instead of web pages, and of a better model."""
    questions = []
    for q in first_round["questions"]:
        if q["family"] not in ("F1", "F2"):
            continue
        q = {key: value for key, value in q.items() if key not in ("inputs", "input_urls", "cutoff_pinned_utc")}
        questions.append(dict(q, qid=q["qid"].replace("-2026-12-11", "-weekly"), input_format=workbook.FORMAT,
                              input_urls=[workbook.URL], entrant=weekly_change.MODEL["id"]))
    return {"schema": "forl.forecast.questions.v1", "ledger": first_round["ledger"],
            "note": "Template of the standing weekly round (RC-07): never registered itself. Every round advances its "
                    "week and pins its own cutoff.", "questions": questions}


def schedule(document, digest, calendar, week, inputs_as_of):
    """The explicit schedule that wk0_rounds.py wants, for one week and all questions."""
    return schedule_due(document, digest, week, inputs_as_of, utc(release_of(calendar, week)),
                        f"EIA's WPSR schedule as archived {calendar['source']['captured_utc']} ({calendar['source']['blake3']})")


def schedule_due(document, digest, week, inputs_as_of, due, note):
    begins, ends = horizon(week)
    old = dt.date.fromisoformat(document["questions"][0]["target_week"])
    shifted = {side: int((moment - (dt.datetime.fromisoformat(document["questions"][0]["horizon"][side])
                                    + (week - old))).total_seconds())
               for side, moment in (("start", begins), ("end", ends))}
    release = {"questions": sorted(q["qid"] for q in document["questions"]), "target_week": week.isoformat(),
               "horizon": {"start": utc(begins), "end": utc(ends)}, "release_due": due,
               "release": f"WPSR for the week ending {week}, first release", "cutoff_source": "published_schedule",
               "cutoff_note": note, rounds.BOUNDARY_ADJUSTMENT: shifted}
    return {"schema": rounds.SCHEDULE_SCHEMA, "round_id": round_id(week), "template_blake3": digest,
            "inputs_as_of": inputs_as_of, "releases": [release]}


def round_id(week):
    return WEEKLY + week.isoformat()


def month_template(first_round):
    """Three questions on EPA's monthly file, one for each class of credit that it counts nearly in full at once."""
    base = dt.date(2026, 12, 1)
    questions = [{"qid": f"F6-D{code}-monthly", "family": "F6", "visibility": "Public", "source_id": epa.SOURCE, "region": "US",
                  "region_kind": "national", "d_code": code, "series": "D" + code, "observable": f"Reported monthly RIN generation, {fuel}",
                  "propkey": "rin_generation", "support": f"US D{code} reported generation during one calendar month",
                  "instance": "month " + monthly.label(base), "release": "EPA's monthly production file, first edition with the month",
                  "release_due": monthly.horizon(monthly.shift(base, 4))["start"], "vintage_rule": "FirstRelease", "cutoff_source": "declared",
                  "cutoff_note": NO_CALENDAR, "target_month": monthly.label(base), "horizon": monthly.horizon(base), "quantity": "Count",
                  "unit": "RINs", "aggregation": "monthly", "decimals": 0, "baselines": ["SeasonalNaive"], "primary_baseline": "SeasonalNaive",
                  "input_format": epa.FORMAT, "input_urls": [epa.CATALOGUE_URL], "entrant": monthly_change.MODEL["id"]}
                 for code, fuel in FUELS.items()]
    return {"schema": "forl.forecast.questions.v1", "ledger": first_round["ledger"],
            "note": "Template of the monthly RIN round (RC-07): never registered itself. Every round advances its month and pins its own cutoff.",
            "questions": questions}


def month_schedule(document, digest, month, inputs_as_of):
    release = {"questions": sorted(q["qid"] for q in document["questions"]), "target_month": monthly.label(month), "horizon": monthly.horizon(month),
               "release_due": monthly.horizon(monthly.shift(month, 4))["start"], "release": "EPA's monthly production file, first edition with the month",
               "cutoff_source": "declared", "cutoff_note": NO_CALENDAR}
    return {"schema": rounds.SCHEDULE_SCHEMA, "round_id": MONTHLY + monthly.label(month), "template_blake3": digest,
            "inputs_as_of": inputs_as_of, "releases": [release]}


# ---------------------------------------------------------------------------------------------------------------
# The rule

def cmd_rule(a):
    L, first = RuleLedger(a.ledger), dt.date.fromisoformat(a.first_week)
    path, proof = L.body_path("x"), L.p("standing", "proof.json")
    calendar, questions = read(L, "calendar.json"), read(L, "template.json")["questions"]
    if os.path.exists(proof):
        raise ff.Refused(902, "write_once_exists", 2, detail="the claim rule is stamped; it cannot be changed")
    release_of(calendar, first)
    if frozen(L):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                         detail="a weekly round exists already: the rule comes first, and only a ledger's first rule counts")
    written = json.loads(ff.read_bytes(path))["written_utc"] if os.path.exists(path) else ff.iso(ff.now())
    cohort = {"template": "standing/template.json", "blake3": ff.b3(ff.read_bytes(L.p("standing", "template.json"))),
              "questions": len(questions), "series": sorted(q["series"] for q in questions)}
    source = {"page": calendar["source"], "rule": "names the day on which a week's numbers are due; no score depends on it, and it may be extended"}
    data = (json.dumps(dict(claim.document(written, a.first_week, cohort, source), power=read(L, "power.json")),
                       indent=1, sort_keys=True) + "\n").encode()
    if not os.path.exists(path):
        ff.write_once(path, data)
    elif ff.read_bytes(path) != data:
        raise ff.Refused(505, "digest_mismatch", 8, detail="an unfinished rule differs from the one in the code")
    digest = ff.b3(data)
    for tsa in wk.TSAS:
        if not os.path.exists(os.path.join(L.receipt_dir(digest), tsa + ".tsr")):
            ff.cmd_timestamp(argparse.Namespace(id=digest, tsa=tsa, url=None), L)
            time.sleep(1)
    ff.write_once(proof, ff.canonical(proven(L, data)) + b"\n")
    return rule(L)


def proven(L, data):
    receipts = L.receipt_dir("x")
    tsas = sorted(name[:-4] for name in os.listdir(receipts) if name.endswith(".tsr")) if os.path.isdir(receipts) else []
    out = wk.signed_prereg(L, data, tsas)
    out.pop("preregistration")
    return dict(out, schema="forl.forecast.standing-claim-proof.v1", document="standing/rule.json")


def rule(L):
    """The stamped rule, verified from its bytes and tokens, and the code still the one that it describes."""
    if not os.path.exists(L.p("standing", "proof.json")):
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="no stamped claim rule: run `rule` first")
    data = ff.read_bytes(L.body_path("x"))
    proof = proven(L, data)
    document = json.loads(data)
    now = claim.document(*(document[key] for key in ("written_utc", "first_target_week", "cohort", "calendar")))
    if (ff.canonical(proof) + b"\n" != ff.read_bytes(L.p("standing", "proof.json"))
            or dict(now, power=document["power"]) != document
            or document["cohort"]["blake3"] != ff.b3(ff.read_bytes(L.p("standing", "template.json")))):
        raise ff.Refused(505, "digest_mismatch", 8, detail="the claim rule, its proof, its questions or its code changed")
    return {"blake3": proof["blake3"], "proven_utc": proof["proven_commit_time"], "document": document}


# ---------------------------------------------------------------------------------------------------------------
# A round

def tool(command, *extra):
    """One command of wk0_registrations.py, in this process: its answer, or its own refusal."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = wk.main([command, *extra, *wk.BUDGET_FLAGS])
    answer = json.loads(out.getvalue())
    if code:
        raise ff.Refused(answer.pop("code", 506), answer.pop("name", "input_missing_or_unreadable"), code,
                         step=command, **{k: v for k, v in answer.items() if k != "refused"})
    return answer


def bodies(ledger):
    """{id: body} of everything registered."""
    ledger = ff.Ledger(ledger.root)  # A RuleLedger knows only the rule's own body.
    return {entry["id"]: json.loads(ff.read_bytes(ledger.body_path(entry["id"]))) for entry in ledger.entries()}


def frozen(ledger, kind=WEEKLY):
    """{target week or month: (digest, document)} of every round of this kind that was ever frozen."""
    out = {}
    for row in wk.frozen_questions.QuestionSets(ledger).documents():
        path = wk.frozen_questions.archive_path(ledger, row["digest"])
        document = json.loads(ff.read_bytes(path))
        name = (document.get(rounds.MARKER) or {}).get("round_id", "")
        if document["schema"] == rounds.ROUND_SCHEMA and name.startswith(kind):
            label = name.removeprefix(kind)
            if label in out:
                raise ff.Refused(505, "digest_mismatch", 8, period=label, detail="two rounds were frozen for one period; `open` makes only one")
            out[label] = (row["digest"], document)
    named = {body.get("segment", {}).get("questions") for body in bodies(ledger).values()}
    gone = sorted(named - {None} - {row["digest"] for row in wk.frozen_questions.QuestionSets(ledger).documents()})
    if gone:
        raise ff.Refused(505, "digest_mismatch", 8, digests=gone, detail="registrations stand in the chain whose question document is missing")
    return out


def terms_checked(ledger, now, source=SOURCE):
    rows = [row for row in ff.read_jsonl(ledger.p(wk.TERMS_FILE)) if row["source_id"] == source]
    newest = max((dt.datetime.fromisoformat(row["utc"]) for row in rows), default=None)
    if newest is None or not dt.timedelta(0) <= now - newest <= TERMS_MAX_AGE:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, source_id=source,
                         last_checked=utc(newest) if newest else None,
                         detail="the source's terms were not checked in the last seven days: run "
                                "`wk0_registrations.py terms` first")
    if not wk.classified(source, rows):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, source_id=source,
                         detail="nobody has classified the source's terms, so no check can find a change: read the page, then run "
                                "`wk0_registrations.py terms --classify --source` for it")


def cmd_open(a):
    L, now = RuleLedger(a.ledger), ff.now()
    first = rule(L)["document"]["first_target_week"]
    ff.finish_interrupted(ff.Ledger(L.root))
    newest = workbook.select(L.root, a.store, ff.iso(now))["edition"]["target_week"]  # The one that the answers will rest on.
    week = dt.date.fromisoformat(newest) + LEAD
    if week.isoformat() < first:
        raise ff.Refused(902, "input_schema_unsupported", 5, week=week.isoformat(), first=first,
                         detail="the newest recorded edition is older than the first round needs")
    in_time(L, now, horizon(week)[0], week.isoformat(), frozen(L))
    terms_checked(L, now)
    made = enter(L, a.store, "template.json", week.isoformat(), ff.iso(now),
                 lambda document, digest, as_of: schedule(document, digest, read(L, "calendar.json"), week, as_of))
    return {"week": week.isoformat(), "begins": utc(horizon(week)[0]), **made}


def cmd_open_month(a):
    L, now = ff.Ledger(a.ledger), ff.now()
    ff.finish_interrupted(L)
    month = monthly.shift(now.astimezone(dt.timezone.utc).date().replace(day=1), 1)
    in_time(L, now, dt.datetime.fromisoformat(monthly.horizon(month)["start"]), monthly.label(month), frozen(L, MONTHLY))
    terms_checked(L, now, epa.SOURCE)
    # Before anything is written: a schedule pins its cutoff for good, and the model was judged two months ahead only.
    newest, wanted = epa.as_of(L.root, a.store, ff.iso(now)), monthly.label(monthly.shift(month, -monthly_change.AHEAD))
    counted = {row["d_code"] for row in newest["rows"] if row["period"] == wanted and row["rin_quantity"] is not None}
    asked = {q["d_code"] for q in read(L, "monthly_template.json")["questions"]}
    if newest["archive"]["edition"] != wanted or not asked <= counted:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, wanted=wanted, newest=newest["archive"]["edition"],
                         not_counted=sorted(asked - counted), detail="this round rests on EPA's edition two months before the month: fetch it first")
    made = enter(L, a.store, "monthly_template.json", monthly.label(month), ff.iso(now),
                 lambda document, digest, as_of: month_schedule(document, digest, month, as_of))
    return {"month": monthly.label(month), "begins": monthly.horizon(month)["start"], **made}


def in_time(L, now, begins, label, made):
    """A round takes minutes, so none is started in the last hour before its period. One that was started may be finished until then."""
    if now >= begins - (dt.timedelta(0) if label in made else MARGIN):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration", period=label, begins=utc(begins),
                         detail="too late: this round is missed and stays on the list")
    if label in made and not os.path.exists(L.p("standing", "schedules", label + ".json")):
        raise ff.Refused(505, "digest_mismatch", 8, period=label, detail="this period has a round already that `open` did not make")


def enter(L, store, name, label, as_of, plan):
    """Freezes, computes and registers one round. The schedule of a run that stopped half way is taken up again, if it is this one."""
    template, path = L.p("standing", name), L.p("standing", "schedules", label + ".json")
    begun = json.loads(ff.read_bytes(path)) if os.path.exists(path) else None
    raw = ff.read_bytes(template)
    wanted = plan(json.loads(raw), ff.b3(raw), begun["inputs_as_of"] if begun else as_of)
    if begun is None:
        ff.write_once(path, (json.dumps(wanted, indent=1, sort_keys=True) + "\n").encode())
    elif begun != wanted:
        raise ff.Refused(505, "digest_mismatch", 8, period=label, detail="the schedule under this name is not the one that this command makes")
    made = rounds.freeze_round(L, template, path, store)
    common = ("--ledger", L.root, "--questions", made["questions_path"], "--store", store)
    tool("build", *common)
    tool("register", "--before-start", *common)
    mine = registrations(L, made["questions_digest"])
    return {"questions": made["questions"], "questions_digest": made["questions_digest"], "registrations": len(mine),
            "last_recorded": max(body["recorded"] for body in mine.values())}


def registrations(ledger, digest):
    """{id: body} of everything registered for one question document, companions included."""
    return {rid: body for rid, body in bodies(ledger).items() if body.get("segment", {}).get("questions") == digest}


def unfinished(L, document, mine):
    """What a round still lacks: answers, and stamps on those that it has."""
    whole = sum(1 + len(q["baselines"]) for q in document["questions"])
    mine = {rid: body for rid, body in mine.items() if "submission" not in body["segment"]}
    bare = sorted(rid for rid in mine for tsa in wk.TSAS if not os.path.exists(os.path.join(L.receipt_dir(rid), tsa + ".tsr")))
    return {"answers_missing": whole - len(mine), "stamps_missing": len(bare)}


def cmd_admit(a):
    """Admission seals a registration with the stamps that it has. So a round that can still be finished is not admitted before."""
    L, now = ff.Ledger(a.ledger), ff.now()
    ff.finish_interrupted(L)
    out, periods = {}, sorted({**frozen(L), **frozen(L, MONTHLY)}.items())
    for period, (digest, document) in periods:
        lacks = unfinished(L, document, registrations(L, digest))
        if any(lacks.values()) and now < dt.datetime.fromisoformat(document["questions"][0]["horizon"]["start"]):
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, **lacks,
                             detail="the round is not finished: call `open` again, commit and push, then admit")
    for week, (digest, _) in periods:
        for rid in registrations(L, digest):
            if os.path.exists(L.envelope_path(rid)):
                continue
            if not any(row["id"] == rid for row in ff.read_jsonl(L.p("commit_index.jsonl"))):
                ff.cmd_index(argparse.Namespace(id=rid, commit=a.commit, remote="origin", branch="main"), L)
            env = ff.cmd_admit(argparse.Namespace(id=rid, remote="origin", branch="main"), L)
            row = out.setdefault(week, {"admitted": 0, "counted": 0, "leads": {}})
            row["admitted"] += 1
            row["counted"] += env["counted"]
            row["leads"][env["lead"]] = row["leads"].get(env["lead"], 0) + 1
    return {"commit": a.commit, "rounds": out}


# ---------------------------------------------------------------------------------------------------------------
# What it proves so far

def scored(run, q, rid, known):
    """{baseline: x} of one question, or -1 for each with the reason. It never drops a question."""
    lost = {name: Fraction(-1) for name in claim.BASELINES}
    if rid is None:
        return lost, "never registered"
    if not known:
        return lost, f"no outcome was recorded within {claim.RECORDED_WITHIN} days"
    try:
        row, _ = run.score(rid)
    except ff.Refused as refusal:
        if refusal.code != 213 and not (refusal.code == 510 and refusal.kw.get("subcase") == "registration"):
            raise
        return lost, f"{refusal.code} {refusal.kw.get('detail', '')}".strip()
    if row["status"] != "DescriptiveFirstRelease":
        return lost, f"not scored: {row['status']}"
    if row["lead"] != "Forecast":
        return lost, "proven only after its week had begun"
    body = run.body(rid)
    if body["segment"]["model"]["horizon_weeks"] != claim.LEAD_WEEKS:
        return lost, f"its input did not end {claim.LEAD_WEEKS} weeks before its target"
    mine = wk.completed_grid(body)
    return {name: claim.score(mine, wk.completed_grid(run.body(body["baseline"]["registrations"][name])), row["observed"])
            for name in claim.BASELINES}, None


def made_by_open(L, document, week, prereg, policy):
    """Is this the round that `open` makes for the week from the stamped questions? Only its moment, and the day on which EIA means to
    publish, are taken from the document itself. No score depends on them."""
    raw = ff.read_bytes(L.p("standing", "template.json"))
    try:
        given, = document[rounds.MARKER]["schedule"]["releases"]
        plan = schedule_due(json.loads(raw), ff.b3(raw), week, document["inputs_as_of"], given["release_due"], given["cutoff_note"])
        wanted = rounds.generate(rounds.template_document(raw), rounds.schedule_document(json.dumps(plan).encode()),
                                 document["frozen_utc"], prereg, policy)
    except (ff.Refused, KeyError, TypeError, ValueError):
        return False
    return ff.canonical(wanted) == ff.canonical(document)


def cmd_status(a):
    stamped = rule(RuleLedger(a.ledger))
    run = wk.ObservedRun(argparse.Namespace(ledger=a.ledger, store=a.store, questions=None, as_of=a.as_of,
                                            release_mode="RecordedBySystem"))
    L, calendar = run.ledger, read(run.ledger, "calendar.json")
    now = dt.datetime.fromtimestamp(float(run.instant), dt.timezone.utc)
    made = frozen(L)
    proof, policy = wk.prereg_binding(wk.PreregLedger(L.root))
    weeks, results, counted = [], {name: [] for name in claim.BASELINES}, []
    week = first = dt.date.fromisoformat(stamped["document"]["first_target_week"])
    if any(label < first.isoformat() for label in made):
        raise ff.Refused(505, "digest_mismatch", 8, weeks=sorted(label for label in made if label < first.isoformat()),
                         detail="a weekly round is older than the rule: only a ledger's first rule counts")
    while horizon(week)[0] <= now or week.isoformat() in made:
        number = (week - first).days // 7
        row = {"week": week.isoformat(), "account": number % claim.ACCOUNTS + 1}
        digest, document = made.get(week.isoformat(), (None, None))
        if document and not made_by_open(L, document, week, proof["blake3"], json.loads(policy)):
            row["not_counted"], digest, document = "a round stands under this week that `open` does not make", None, None
        document = document or {"questions": []}
        entrants = {body["segment"]["question"]: rid for rid, body in (registrations(L, digest) if digest else {}).items()
                    if body["segment"]["role"] == "forecast" and "submission" not in body["segment"]}
        known = {q["qid"]: wk.first_release(q, L, run.store, run.as_of, run.release_mode, run.releases) is not None
                 for q in document["questions"]}
        counted += entrants
        if not entrants and now < horizon(week)[0]:
            row["state"] = "not registered yet"
        elif not entrants:  # The worst score there is, so that nobody gains by leaving a round out.
            row.update(state="missed", score={name: number_text(Fraction(-1)) for name in claim.BASELINES})
            for name in claim.BASELINES:
                results[name].append((number, Fraction(-1)))
        elif not all(known.values()) and now < horizon(week)[1] + dt.timedelta(days=claim.RECORDED_WITHIN):
            row.update(state="pending", registered=len(entrants), due=utc(release_of(calendar, week)))
        else:
            row.update(state="resolved", registered=len(entrants), lost={})
            each = {name: [] for name in claim.BASELINES}
            for q in document["questions"]:
                points, why = scored(run, q, entrants.get(q["qid"]), known[q["qid"]])
                if why:
                    row["lost"][q["series"]] = why
                for name, x in points.items():
                    each[name].append(x)
            row["score"] = {name: number_text(claim.round_score(xs)) for name, xs in each.items()}
            for name, xs in each.items():
                results[name].append((number, claim.round_score(xs)))
        weeks.append(row)
        week += WEEK
    stands = {name: claim.claimed(rows) for name, rows in results.items()}
    again = bool(counted) and (a.replay or any(stands.values()))
    if again:  # It refuses if one registered number is not what the archived input gives.
        wk.cmd_replay(argparse.Namespace(ledger=a.ledger, store=a.store, questions=None, only=counted))
    states = [row["state"] for row in weeks]
    return {"schema": "forl.forecast.standing-status.v1", "as_of": run.as_of,
            "rule": {key: stamped[key] for key in ("blake3", "proven_utc")},
            "weeks": weeks, "counts": {state: states.count(state) for state in ("resolved", "pending", "missed")},
            "claim_needs": str(claim.REACH), "replayed": again,
            "against": {name: {"wealth_of_each_account": [number_text(path[-1]) if path else "1"
                                                          for path in claim.accounts(rows).values()],
                               "claim_stands": stands[name]} for name, rows in results.items()},
            "round_1_counts": False}


def number_text(value):
    """Six decimals, rounded down, so that no printed number is better than the exact one."""
    whole = math.floor(value * 10**6)
    return f"{'-' if whole < 0 else ''}{abs(whole) // 10**6}.{abs(whole) % 10**6:06d}"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("rule", "open", "open-month", "admit", "status"))
    parser.add_argument("--ledger", default=wk.LEDGER)
    parser.add_argument("--store", default=wk.INPUT_STORE)
    parser.add_argument("--first-week")
    parser.add_argument("--commit")
    parser.add_argument("--as-of")
    parser.add_argument("--replay", action="store_true")
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    a = parser.parse_args(argv)
    needs = {"rule": a.first_week, "admit": a.commit}
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (a.cores, a.mem_gb, a.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if a.command in needs and not needs[a.command]:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail=f"{a.command} needs --first-week or --commit")
        output, code = {"rule": cmd_rule, "open": cmd_open, "open-month": cmd_open_month, "admit": cmd_admit, "status": cmd_status}[a.command](a), 0
    except ff.Refused as refusal:
        output, code = refusal.record(), refusal.exit_code
    print(json.dumps(output, indent=1, sort_keys=True))
    return code


if __name__ == "__main__":
    sys.exit(main())
