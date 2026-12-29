#!/usr/bin/env python3
"""BD-015: the first public forecast registrations in the WK0 ledger (IW-18; plan §10.2, §10.3, §52.4, §49.8).

BD-014's `forl_forecast.py` owns the body schema, the hash chain, the RFC 3161 client, both verifiers, admission
(INV-RET-06, 510, the frozen lead class) and the counting rule. This module adds what BD-015 owns:

  eligibility   the §52.4 / §49.8 eligibility of a frozen question and its count lane (public, internal or none);
                Pending when no cutoff can be pinned before admission (X2 #16) or F8 has no ST-25 `Analyze` basis
  fetch         archive each baseline input once: the bytes go content-addressed outside git (FORL_FORECAST_INPUTS),
                and a locator row (URL, UTC, HTTP status, bytes, BLAKE3, source, rights) goes to inputs.jsonl
  prereg        the KILL-RET-LEDGER precondition (§10.10): the recurring public-aggregate families, the lead classes
                and one primary baseline per family and lead class, written and stamped by both TSAs before any forecast
  build         from the archived inputs only: each companion baseline and the entrant forecast as quantile drafts
                A new question may pin input_format="wpsr-archive-series" and input_manifest from
                wpsr_model_inputs.py freeze. Its explicit historical selection and immutable bundle inventory
                feed the same models; assembly time is retained and never backdates registration.
                input_format="wpsr-history-workbook" reads EIA's own weekly history out of the newest release-host
                edition recorded by inputs_as_of; it needs no key and no page of www.eia.gov.
                Native F3 questions use input_format="cer-runs-csv", exact CER region/series and unit="%".
                Their completed CSV and pinned dictionary remain bound through registration and replay.
  retain-questions  retain the exact --questions document for future rounds, including an older legacy set before
                replacing questions.json. Build and register retain their active set automatically. Question ids
                may repeat unchanged across rounds; a changed definition requires a new id.
  register      per question, the baselines first, then the forecast naming their registration ids; each one is
                registered in the ledger and stamped by both TSAs
  submit        register an external forecast against an admitted template and its frozen question and companions.
                --submission JSON has schema "forl.forecast.submission.v1", template (registration id),
                author ({kind, id}), model (description), and dist (the registered quantile grid or abstain).
                Follow with the ledger's timestamp, index and admit commands. Exact retries return the original id.
  replay        recompute registered distributions from the frozen questions and the cited local archive bytes
  score-observed  compute paired CRPS for --registration from the earliest numeric observation in completed local
                archive fetches by --as-of (UTC, defaults to now). Verified dated WPSR current-week editions can
                resolve FirstRelease under the publisher archive contract; ordinary API fetches cannot.
  scorecard-observed  report every public WK0 F1–F3 or monthly F6 entrant registration and the mean paired CRPS by author, family,
                lead class, model horizon, unit, score version, outcome basis and companion. Report coverage and PIT
                for unique author fills. The common-question comparison uses the same admitted model templates for every
                visible author, splitting by lead, region, primary baseline and outcome basis. Missing or abstained forecasts
                use that template's baseline on observed questions. Ambiguous fills withhold the complete mean.
                A frozen question can pin a 32-byte hex pit_seed for randomized PIT at atoms.
  compare-entrants  compare two versions on the same offered questions with --authors CANDIDATE REFERENCE
                (each Kind:id). Report both authors' matched fills and the observed full cohort completed at
                the primary baseline. Quarterly contributions and leave-one-target-quarter-out results are
                descriptive sensitivity checks. --as-of and --release-mode apply as in scorecard-observed.
  record-observed  append a verified descriptive scorecard and its evidence fingerprints to immutable history.
  score-history   read and verify prior scorecards, optionally requiring a retained --expected-head anchor.
  count         the counted total by family, visibility and lead class, from the admission envelopes, with the
                early-release exclusion applied (first_availability.jsonl and verified WPSR release bounds)

Every job declares cores, memory and wall time, or refuses with 919 (exit 2). Authors are roles or model ids only.
Exit codes: 0 pass | 2 refused before any work | 3 an eligibility or count refusal | 5 input | 8 integrity.
"""
import argparse
import datetime as dt
import html
import http.client
import json
import os
import re
import subprocess
import sys
import time
import urllib.request
from decimal import ROUND_HALF_EVEN, Decimal
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import forl_forecast as ff  # noqa: E402
import observed_score_history as score_history  # noqa: E402
import wk0_calibration as calibration  # noqa: E402
import eia_vintages as eia  # noqa: E402
import cer_runs as cer  # noqa: E402
import wk0_import_shares as imports  # noqa: E402
import epa_rins as epa  # noqa: E402
import monthly_rin_models as monthly  # noqa: E402
import wk0_submissions as submissions  # noqa: E402
import frozen_questions  # noqa: E402
import wpsr_release_host as wpsr_host  # noqa: E402
import wpsr_releases as wpsr  # noqa: E402
import wpsr_model_inputs as wpsr_inputs  # noqa: E402
import wpsr_history_workbook as workbook  # noqa: E402
import monthly_change  # noqa: E402
import weekly_change  # noqa: E402

LEDGER = os.path.join(REPO, "forecasts", "wk0")
FF = os.path.join(HERE, "forl_forecast.py")
INPUT_STORE = os.environ.get("FORL_FORECAST_INPUTS", "/Users/Shared/forl-archive/forecast-inputs")
UA = ff.UA
# Formats whose own adapter selects and verifies the archived bytes.
NATIVE_FORMATS = (cer.FORMAT, epa.FORMAT, imports.FORMAT, workbook.FORMAT)
LEVELS = [f"{Decimal(i) / 100:.2f}" for i in range(5, 100, 5)]  # q05 .. q95, 19 levels
HISTORY_YEARS = 5
TSAS = ("digicert", "freetsa")
RELEASE_MODES = ("RecordedBySystem", "PubliclyAvailableAtTime")
GRANT_FILE = "use_grants.jsonl"  # BD-375 writes the ST-25 `Analyze` basis here; absent means F8 is Pending
TERMS_FILE = "source_terms.jsonl"  # resolver terms-page snapshots: a `classification` row, then `check` rows
# The terms page each registered resolver is classified under (§49.4, §49.9). A family's resolver is added here before
# its first registration.
TERMS = {
    "SRC:EIA-03": "https://www.eia.gov/about/copyrights_reuse.php",
    "SRC:EIA-08": "https://www.eia.gov/about/copyrights_reuse.php",
    "SRC:CA-13": "https://open.canada.ca/en/open-government-licence-canada",
    "SRC:EPA-23": "https://www.epa.gov/web-policies-and-procedures/epa-disclaimers",
}

# §52.4 families. `named` marks the §49.8 named inputs; only those families enter BD-015's public count.
FAMILIES = {
    "F1": {"name": "PADD utilization", "source": "SRC:EIA-03", "visibility": "Public", "named": True,
           "cadence": "weekly", "rule": "CRPS", "baselines": ["Persistence", "SeasonalNaive"]},
    "F2": {"name": "PADD stocks (crude, gasoline, distillate)", "source": "SRC:EIA-03", "visibility": "Public",
           "named": True, "cadence": "weekly", "rule": "CRPS", "baselines": ["Persistence", "SeasonalNaive"]},
    "F3": {"name": "CER weekly crude-run utilization by region", "source": "SRC:CA-13", "visibility": "Public",
           "named": True, "cadence": "weekly, monthly file", "rule": "CRPS", "baselines": ["Persistence"]},
    "F4": {"name": "EIA-814 heavy and sour import share by PADD", "source": "SRC:EIA-08", "visibility": "Public",
           "named": False, "cadence": "monthly", "rule": "CRPS", "baselines": ["Persistence"]},
    "F5": {"name": "FIRMS flaring-night counts by PADD or state", "source": "SRC:GEO-09", "visibility": "Public",
           "named": True, "cadence": "daily, aggregated", "rule": "LogPmf", "baselines": ["Climatology"]},
    "F6": {"name": "EMTS RIN generation by D-code", "source": "SRC:EPA-23", "visibility": "Public", "named": True,
           "cadence": "monthly [U]", "rule": "CRPS", "baselines": ["SeasonalNaive"]},
    "F4s": {"name": "F4 for named sites", "source": "SRC:EIA-08", "visibility": "Internal", "named": False},
    "F7": {"name": "1-4 week crack quantiles", "source": "SRC:EIA-15", "visibility": "Internal", "named": False},
    "F7r": {"name": "PADD retail gasoline and diesel", "source": "SRC:EIA-17", "visibility": "Internal",
            "named": False},
    "F8": {"name": "30-day TCEQ event counts", "source": "SRC:ST-25", "visibility": "Internal", "named": True},
    "F9": {"name": "long-horizon judgmental (C125, C126)", "source": None, "visibility": "Internal", "named": False},
}
PUBLIC_COUNT_FAMILIES = ("F1", "F2", "F3", "F5", "F6")
SCORABLE_FAMILIES = ("F1", "F2", "F3", "F4", "F6")
# Rights that admit `Analyze` for baseline inputs (FE-37). A `tu` source admits only Fetch and Retain.
RIGHTS = {
    "SRC:EIA-03": "US federal public domain (EIA); history pages need no key",
    "SRC:EIA-08": "US federal public domain (EIA)",
    "SRC:CA-13": "Open Government Licence - Canada; attribution: Canada Energy Regulator",
    "SRC:GEO-09": "NASA open data; cite NASA LANCE FIRMS; free map key",
    "SRC:EPA-23": "public domain, 17 U.S.C. 105",
}
AGGREGATE_KINDS = ("national", "PADD", "state", "province_ge3")
FIRMS_ALLOWED = ("VIIRS_NOAA20_NRT", "VIIRS_NOAA21_NRT")  # §48.17: S-NPP ceased 2026-11-02; Terra MODIS ends 12-01
CUTOFF_SOURCES = ("published_schedule", "declared")
BUDGET_FLAGS = ["--cores", "1", "--mem-gb", "1", "--wall-min", "20"]

CONTRACT = {
    "representation": "quantiles",
    "grid": LEVELS,
    "ordering": "ascending; non-crossing",
    "weights": "uniform",
    "tails": "no extrapolation: probability 0.05 at or below q05 and 0.05 at or above q95, as point masses at q05 "
             "and q95",
    "interpolation": "piecewise linear between adjacent registered quantiles",
    "support": "[0, inf)",
    "atoms": [],
    "score_name": "CRPS of the registered quantile completion (tails and interpolation as above)",
    "score_version": "1",
}


# ---------------------------------------------------------------------------------------------------------------
# Eligibility (pure; the tests plant every refusal here)

def changed_terms(source_id, terms):
    """Return the classification whose digest differs from the latest snapshot of this source."""
    rows = [row for row in terms if row.get("source_id") == source_id]
    classification = next((row for row in reversed(rows) if row.get("kind") == "classification"), None)
    if classification and rows[-1]["text_blake3"] != classification["text_blake3"]:
        return classification
    return None


def eligibility(q, grants=(), terms=()):
    """{status: eligible | pending | refused, lane: public | internal | none, code, name, subcase, exit, reasons}.

    `grants` are BD-375's recorded use grants (use_grants.jsonl); `terms` are the resolver terms-page snapshots
    (source_terms.jsonl), the first row per source being the classification."""
    fam = FAMILIES.get(q.get("family"))
    reasons = []

    def out(status, lane, code=None, name=None, subcase=None, exit_code=0):
        return {"qid": q.get("qid"), "family": q.get("family"), "status": status, "lane": lane, "code": code,
                "name": name, "subcase": subcase, "exit": exit_code, "reasons": reasons}

    if fam is None:
        reasons.append(f"family {q.get('family')!r} is not a §52.4 family")
        return out("refused", "none", 902, "input_schema_unsupported", "unknown_family", 5)
    if q.get("family") == "F8" and not any(g.get("source_id") == "SRC:ST-25" and "Analyze" in g.get("uses", [])
                                           for g in grants):
        reasons.append("F8 waits for BD-375's ST-25 `Analyze` basis: no entry and no climatology baseline is computed")
        return out("pending", "none", None, "st25_analyze_basis_missing")
    if fam["source"] is not None and q.get("source_id") != fam["source"]:
        reasons.append(f"{q.get('family')} resolves on {fam['source']}, not {q.get('source_id')}")
        return out("refused", "none", 902, "input_schema_unsupported", "resolver_not_family_source", 5)
    vis = q.get("visibility")
    if fam["visibility"] == "Internal" and vis != "Internal":
        reasons.append(f"{q.get('family')} is Internal: the strictest source visibility applies (§52.4)")
        return out("refused", "none", 513, "publication_guard_refused", "internal_family", 7)
    if vis == "Public" and q.get("region_kind") not in AGGREGATE_KINDS:
        reasons.append("publication guard (OPEN-RET-01): only national, PADD, state or >= 3-refiner province "
                       "aggregates are public; a site-named question is Internal")
        return out("refused", "none", 513, "publication_guard_refused", "not_an_aggregate", 7)
    src = q.get("source_id")
    granted = any(g.get("source_id") == src and "Analyze" in g.get("uses", []) for g in grants)
    if q.get("family") != "F9" and src not in RIGHTS and not granted:
        reasons.append(f"{src}: no `Analyze` basis for the baseline inputs (FE-37)")
        return out("refused", "none", 508, "licence_taint", "use_grant_missing", 7)
    cls = changed_terms(src, terms)
    if cls:
        reasons.append(f"{src}: the terms page changed since it was classified ({cls['utc']}); use is refused "
                       "until it is re-classified")
        return out("refused", "none", 514, "source_terms_changed", None, 7)
    if q.get("family") == "F5":
        sats = set(q.get("satellites", []))
        if not sats or not sats <= set(FIRMS_ALLOWED):
            reasons.append(f"F5 uses VIIRS NOAA-20/21 only; got {sorted(sats)} (S-NPP ended 2026-11-02 and Terra "
                           "MODIS ends 2026-12-01, §48.17)")
            return out("refused", "none", 902, "input_schema_unsupported", "satellite_excluded", 5)
    if not q.get("baselines"):
        reasons.append("no companion baseline (§10.3)")
        return out("refused", "none", 213, "calibration_required", "scoring_contract_missing", 3)
    if not q.get("contract", True):
        reasons.append("no ScoringContract")
        return out("refused", "none", 213, "calibration_required", "scoring_contract_missing", 3)
    cs = q.get("cutoff_source")
    if cs == "observed_update":
        reasons.append("release_due was taken from an update observed after admission: the question is not frozen")
        return out("refused", "none", 510, "lookahead_violation", "registration", 3)
    if not q.get("release_due") or cs not in CUTOFF_SOURCES or not q.get("cutoff_pinned_utc"):
        reasons.append("no pinned cutoff (X2 #16): the question is not frozen and no entry is registered")
        return out("pending", "none", None, "no_pinned_cutoff")
    if ff.epoch(q["cutoff_pinned_utc"]) >= ff.epoch(q["release_due"]):
        reasons.append("the cutoff was pinned at or after release_due")
        return out("refused", "none", 510, "lookahead_violation", "registration", 3)
    if vis == "Internal":
        reasons.append("Internal: stored, outside the public count")
        return out("eligible", "internal")
    if not fam["named"] or q.get("family") not in PUBLIC_COUNT_FAMILIES:
        reasons.append(f"{q.get('family')} is not a §49.8 named input: it may be registered but does not count")
        return out("eligible", "none")
    return out("eligible", "public")


# ---------------------------------------------------------------------------------------------------------------
# Inputs: fetch once, archive outside git, record the locator

def fetch_input(url, source_id, store, log_path, input_format=None):
    if input_format == imports.FORMAT:
        return imports.capture_url(url, source_id, log_path, store)
    if input_format == epa.FORMAT:
        if url != epa.CATALOGUE_URL or source_id != epa.SOURCE:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="native F6 fetch requires the EPA monthly catalogue")
        return epa.fetch_input(os.path.dirname(log_path), store)
    if input_format == cer.FORMAT:
        if (url != cer.DATA_URL or source_id != cer.SOURCE or os.path.basename(log_path) != "inputs.jsonl"):
            raise ff.Refused(902, "input_schema_unsupported", 5,
                             detail="native CER capture requires the fixed CA-13 URL and input index")
        return cer.fetch_input(os.path.dirname(log_path), store)
    if input_format == eia.FORMAT:
        return eia.fetch_input(url, source_id, store, log_path)
    if input_format is not None:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="unknown input format")
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=120) as r:
        status, data = r.status, r.read()
    # The payload can only enter a decision's information set after its final byte arrives.
    utc = ff.iso(ff.now())
    digest = ff.b3(data)
    os.makedirs(store, exist_ok=True)
    path = os.path.join(store, digest.split(":", 1)[1])
    if not os.path.exists(path):
        ff.write_once(path, data)
    row = {"url": url, "utc": utc, "time_basis": "response_complete", "http_status": status, "bytes": len(data), "blake3": digest,
           "source_id": source_id, "rights": RIGHTS.get(source_id), "store": "FORL_FORECAST_INPUTS (outside git)"}
    eia.append_receipt(log_path, row)
    return row


def load_input(digest, store):
    if not isinstance(digest, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", digest):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="invalid input digest", digest=digest)
    data = ff.read_bytes(os.path.join(store, digest.split(":", 1)[1]))
    observed = ff.b3(data)
    if observed != digest:
        raise ff.Refused(505, "digest_mismatch", 8, expected=digest, observed=observed)
    return data


MONTHS = {m: i for i, m in enumerate(["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov",
                                      "Dec"], 1)}


def parse_eia_leaf(data):
    """The weekly table of an EIA dnav history page: [(week-ending date, Decimal)]."""
    text = data.decode("utf-8", errors="replace")
    out, year, month = [], None, None
    for row in re.findall(r"<tr>(.*?)</tr>", text, re.S):
        m = re.search(r"<td class='B6'>(?:&nbsp;)*\s*(\d{4})-([A-Z][a-z]{2})</td>", row)
        if not m:
            continue
        year, month = int(m.group(1)), MONTHS[m.group(2)]
        for md, val in re.findall(r"<td class='B5'>(\d{2}/\d{2})&nbsp;</td>\s*<td class='B3'>([^<]*)</td>", row):
            v = html.unescape(val).replace("\xa0", "").replace(",", "").strip()
            if not v or not re.match(r"^-?\d+(\.\d+)?$", v):
                continue
            mm, dd = int(md[:2]), int(md[3:])
            y = year + (1 if mm < month and month == 12 else 0) - (1 if mm > month and month == 1 else 0)
            out.append((dt.date(y, mm, dd), Decimal(v)))
    out.sort()
    if len({d for d, _ in out}) != len(out):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="duplicate week in an EIA history page")
    return out


def pinned_input_manifest(q):
    """Validate a question's explicit derived-input identity, independently of its model output."""
    loc = q.get("input_manifest")
    if (not isinstance(loc, dict) or set(loc) != wpsr_inputs.LOCATOR_KEYS
            or q.get("family") not in ("F1", "F2") or q.get("source_id") != wpsr.SOURCE
            or q.get("vintage_rule", "FirstRelease") != "FirstRelease"
            or q.get("input_urls") not in (None, [])):
        raise ff.Refused(902, "input_schema_unsupported", 5,
                         detail="WPSR model input requires one explicit manifest for an F1 or F2 question")
    expected = {"source_id": wpsr.SOURCE, "format": wpsr_inputs.FORMAT, "parser": wpsr_inputs.PARSER,
                "artifact_kind": wpsr_inputs.ARTIFACT_KIND, "time_basis": "derived_assembly"}
    if any(loc[key] != value for key, value in expected.items()):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="frozen manifest parser or provenance differs")
    selection = loc["selection"]
    wpsr_inputs.validate_selection(selection)
    if ("inputs_as_of" in q and input_instant(q["inputs_as_of"], "inputs_as_of")
            != input_instant(selection["as_of"], "input_manifest.selection.as_of")):
        raise ff.Refused(505, "digest_mismatch", 8,
                         detail="derived input selection differs from the question's frozen cutoff")
    kind = "ReportedPercent" if q["family"] == "F1" else "PeriodEndStock"
    if (any(selection[key] != q.get(key) for key in ("series", "unit", "region"))
            or selection["observation_kind"] != kind):
        raise ff.Refused(902, "input_schema_unsupported", 5,
                         detail="derived input series, units, region or observation meaning differs from question")
    if (input_instant(loc["utc"], "input_manifest.utc") > ff.epoch(ff.iso(ff.now()))
            or input_instant(selection["as_of"], "input_manifest.selection.as_of") > input_instant(loc["utc"], "input_manifest.utc")):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="derived input assembly or selection cutoff is in the future")
    return loc


def input_binding_matches(q, inputs):
    if not isinstance(inputs, list) or not inputs or any(not isinstance(row, dict) for row in inputs):
        return False
    if q.get("input_format") == wpsr_inputs.FORMAT:
        return ff.canonical(inputs) == ff.canonical([q.get("input_manifest")])
    if "inputs_as_of" in q:
        try:
            cutoff = input_instant(q["inputs_as_of"], "inputs_as_of")
            if any(row.get("time_basis") != "response_complete"
                   or input_instant(row.get("inputs_as_of"), "inputs_as_of") != cutoff
                   or input_instant(row.get("utc"), "utc") > cutoff for row in inputs):
                return False
        except ff.Refused:
            return False
    if q.get("input_format") == epa.FORMAT:
        return (q.get("input_urls") == [epa.CATALOGUE_URL] and len(inputs) == 1
                and inputs[0].get("source_id") == epa.SOURCE and inputs[0].get("format") == epa.FORMAT
                and isinstance(inputs[0].get("catalogue"), dict)
                and inputs[0]["catalogue"].get("url") == epa.CATALOGUE_URL)
    return ([row.get("url") for row in inputs] == q.get("input_urls")
            and inputs[0].get("source_id") == q.get("source_id"))


def registered_manifest(body, q):
    """An information cutoff cannot substitute for actual source or manifest availability."""
    if q.get("input_format") in NATIVE_FORMATS:
        inputs = body["segment"].get("inputs")
        if not input_binding_matches(q, inputs):
            raise ff.Refused(505, "digest_mismatch", 8, detail="registered native input differs from its question")
        for loc in inputs:
            verify_source_format(q, loc)
            if (input_instant(loc.get("utc"), "input.utc") > input_instant(loc.get("inputs_as_of"), "inputs_as_of")
                    or input_instant(loc.get("inputs_as_of"), "inputs_as_of") > ff.epoch(body["recorded"])):
                raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                                 detail="native input cutoff or capture is after registration")
        return
    if q.get("input_format") != wpsr_inputs.FORMAT:
        return
    loc = pinned_input_manifest(q)
    if not input_binding_matches(q, body["segment"]["inputs"]):
        raise ff.Refused(505, "digest_mismatch", 8, detail="registered inputs differ from frozen manifest")
    if input_instant(loc["utc"], "input_manifest.utc") > ff.epoch(body["recorded"]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                         detail="derived model input was assembled after registration")


def validate_cer_question(q):
    """Bind native CA-13 utilization to its exact public region and source measure."""
    region = q.get("cer_region")
    if (q.get("family") != "F3" or q.get("source_id") != cer.SOURCE
            or not isinstance(region, str) or region not in cer.REGIONS
            or q.get("region") != region or q.get("unit") != "%" or q.get("aggregation") != "weekly"
            or q.get("series") != f"CER crude-runs-weekly.csv; Region={region}; Percent Of Capacity"
            or q.get("input_urls") != [cer.DATA_URL]):
        raise ff.Refused(902, "input_schema_unsupported", 5,
                         detail="native F3 requires exact CER utilization series, region, weekly aggregation and % unit")


def cer_series(q, data, store, cache=None, *, complete=True):
    """Reuse the single dictionary-bound source parser; never reparse native CSV independently."""
    validate_cer_question(q)
    inputs = q.get("inputs")
    if store is None or not isinstance(inputs, list) or len(inputs) != 1 or not isinstance(inputs[0], dict):
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="native CER verification requires its retained capture and dictionary store")
    loc = inputs[0]
    verify_source_format(q, loc)
    if len(data) != loc.get("bytes") or ff.b3(data) != loc.get("blake3"):
        raise ff.Refused(505, "digest_mismatch", 8, detail="native CER bytes differ from the selected capture")
    cache = {} if cache is None else cache
    key = ("cer-runs-capture", ff.canonical(loc))
    if key not in cache:
        cache[key] = cer.verified_capture([loc], store)
    selected = [row for row in cache[key]["rows"] if row["region"] == q["cer_region"]]
    if not selected:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER region has no observations")
    missing = [row["period"] for row in selected if row["percent_of_capacity"] is None]
    if complete and missing:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="CER utilization contains missing observations", missing_reporting_weeks=missing)
    if any(row["capacity_unit"] != q["unit"] for row in selected):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="CER utilization unit differs from its question")
    series = sorted((dt.date.fromisoformat(row["period"]), Decimal(row["percent_of_capacity"]))
                    for row in selected if row["percent_of_capacity"] is not None)
    if (any(day.weekday() != 1 or not value.is_finite() or value < 0 for day, value in series)
            or len({day for day, _ in series}) != len(series)):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="CER utilization is not a unique finite Tuesday series")
    if complete and any((later[0] - earlier[0]).days != 7 for earlier, later in zip(series, series[1:])):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="CER utilization has missing reporting weeks")
    # The publisher reports utilization above 100%; there is deliberately no upper cap.
    return series


def validate_epa_question(q):
    """Bind F6 to reported generation of one D-code, never to fuel gallons."""
    code = q.get("d_code")
    if (q.get("family") != "F6" or q.get("source_id") != epa.SOURCE
            or not isinstance(code, str) or code not in ("3", "4", "5", "6", "7")
            or q.get("series") != f"D{code}" or q.get("region") != "US" or q.get("region_kind") != "national"
            or q.get("unit") != "RINs" or q.get("quantity") != "Count" or q.get("aggregation") != "monthly"
            or q.get("visibility") != "Public" or q.get("vintage_rule") != "FirstRelease"
            or q.get("input_format") != epa.FORMAT or q.get("input_urls") != [epa.CATALOGUE_URL]
            or type(q.get("decimals")) is not int or q["decimals"] != 0
            or "target_week" in q or "horizon_weeks" in q):
        raise ff.Refused(902, "input_schema_unsupported", 5,
                         detail="native F6 requires one EPA D-code, US national monthly reported generation, RINs and decimals=0")
    target = monthly.month(q.get("target_month"))
    _, end = monthly.validate_horizon(q.get("horizon"), target)
    if input_instant(q.get("release_due"), "release_due") <= end:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="monthly release cutoff must follow the full reporting month")


def epa_series(q, data, store, cache=None, *, complete=True):
    """Read the shared catalogue-bound parser, preserving the exact count series."""
    validate_epa_question(q)
    inputs = q.get("inputs")
    if store is None or not isinstance(inputs, list) or len(inputs) != 1 or not isinstance(inputs[0], dict):
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="native EPA verification requires the retained CSV and catalogue store")
    loc = inputs[0]
    verify_source_format(q, loc)
    if len(data) != loc.get("bytes") or ff.b3(data) != loc.get("blake3"):
        raise ff.Refused(505, "digest_mismatch", 8, detail="native EPA bytes differ from the selected capture")
    cache = {} if cache is None else cache
    key = ("epa-rin-capture", ff.canonical(loc))
    if key not in cache:
        cache[key] = epa.verified_capture([loc], store)
    selected = [row for row in cache[key]["rows"] if row["d_code"] == q["d_code"]]
    if any(row["rin_unit"] != q["unit"] or row["period"][:4] != row["rin_year"] for row in selected):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="EPA RIN unit or production year differs")
    series = sorted((monthly.month(row["period"]), Decimal(row["rin_quantity"]))
                    for row in selected if row["rin_quantity"] is not None)
    if complete:
        if not selected or not series or series[-1][0] != monthly.month(loc["edition"]):
            raise ff.Refused(506, "input_missing_or_unreadable", 5,
                             detail="EPA D-code lacks a numeric observation for the selected edition month")
        monthly.history(series, series[-1][0])
    return series


def target_field(question):
    return "target_month" if question.get("family") in ("F4", "F6") else "target_week"


def horizon_field(family):
    return "horizon_months" if family in ("F4", "F6") else "horizon_weeks"


# FORL's later models, which a question has to name, and the families that each can answer (RC-07).
NAMED_MODELS = {weekly_change.MODEL["id"]: (weekly_change.MODEL, ("F1", "F2", "F3")),
                monthly_change.MODEL["id"]: (monthly_change.MODEL, ("F6",))}


def entrant_author(of):
    """FORL's own forecaster for a question, or for the segment of a registration. The questions of a standing round name it (RC-07)."""
    family = of["family"]
    if "entrant" in of:
        model, families = NAMED_MODELS.get(of["entrant"], (None, ()))
        if family not in families:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="the question names no model that FORL has for it")
        return model
    if family == "F4":
        return imports.MODEL
    return monthly.ENTRANT if family == "F6" else ENTRANT


def baseline_author(family, kind):
    return monthly.BASELINE if family == "F6" and kind == "SeasonalNaive" else BASELINE_AUTHOR.get(kind)


def parse_source(q, data, ledger=None, store=None, cache=None):
    """Parse the source representation frozen in the question."""
    if q.get("input_format") == wpsr_inputs.FORMAT:
        loc = pinned_input_manifest(q)
        if ledger is None or store is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5,
                             detail="derived input verification requires its ledger and raw evidence store")
        if len(data) != loc["bytes"] or ff.b3(data) != loc["blake3"]:
            raise ff.Refused(505, "digest_mismatch", 8, detail="derived input bytes differ from frozen locator")
        cache = {} if cache is None else cache
        key = ("wpsr-model-input", ff.canonical(loc))
        if key not in cache:
            cache[key] = wpsr_inputs.verify(loc, ledger, store)
        report = cache[key]
        if (any(report[key] != q[key] for key in ("series", "unit", "region"))
                or report["observation_kind"] != loc["selection"]["observation_kind"]):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="verified historical series identity differs")
        if report["missing_reporting_weeks"]:
            raise ff.Refused(506, "input_missing_or_unreadable", 5,
                             detail="missing reporting weeks in frozen model history",
                             missing_reporting_weeks=report["missing_reporting_weeks"])
        series = [(dt.date.fromisoformat(row["period"]), Decimal(row["value"])) for row in report["observations"]]
        if (not series or len({day for day, _ in series}) != len(series)
                or any(not value.is_finite() or value < 0 for _, value in series)
                or any((later[0] - earlier[0]).days != 7 for earlier, later in zip(series, series[1:]))):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="derived model series is not a finite weekly grid")
        return series
    if q.get("input_format") == eia.FORMAT:
        return eia.weekly_series(data, q)
    if q.get("input_format") == imports.FORMAT:
        if store is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="F4 requires the archived workbook store")
        inputs = q.get("inputs")
        if not inputs or ff.b3(data) != inputs[0].get("blake3") or len(data) != inputs[0].get("bytes"):
            raise ff.Refused(505, "digest_mismatch", 8, detail="F4 bytes differ from the selected edition")
        cache = {} if cache is None else cache
        for loc in inputs:
            if loc["blake3"] not in cache:
                cache[loc["blake3"]] = load_input(loc["blake3"], store)
        return imports.history(q, cache)
    if q.get("input_format") == epa.FORMAT:
        return epa_series(q, data, store, cache)
    if q.get("input_format") == cer.FORMAT:
        return cer_series(q, data, store, cache)
    if q.get("input_format") == workbook.FORMAT:
        if store is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="weekly history requires the archive store")
        return workbook.history(q, data, store)
    if q.get("input_format") is not None:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="unknown question input format")
    return parse_cer_runs(data, q["cer_region"]) if q.get("cer_region") else parse_eia_leaf(data)


def verify_source_format(q, loc):
    if loc.get("format") != q.get("input_format"):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="archive format differs from frozen question")
    if q.get("input_format") == wpsr_inputs.FORMAT:
        if ff.canonical(loc) != ff.canonical(pinned_input_manifest(q)):
            raise ff.Refused(505, "digest_mismatch", 8, detail="input differs from question's frozen derived manifest")
    elif q.get("input_format") == cer.FORMAT:
        validate_cer_question(q)
        if (loc.get("source_id") != cer.SOURCE or loc.get("url") != cer.DATA_URL
                or loc.get("parser") != cer.PARSER):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="native CER capture identity differs")
        if (loc.get("time_basis") != "response_complete" or loc.get("availability_basis") != "FirstFetch"
                or loc.get("payload_kind") != "ObservedPayload" or loc.get("http_status") != 200):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="native CER input lacks completed-payload vintage evidence")
        descriptor = loc.get("dictionary")
        if (not isinstance(descriptor, dict) or descriptor.get("url") != cer.DICTIONARY_URL
                or descriptor.get("blake3") != cer.DICTIONARY_DIGEST or descriptor.get("http_status") != 200):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="native CER input lacks its pinned dictionary")
    elif q.get("input_format") == imports.FORMAT:
        imports.validate(q)
        imports.verify_locator(q, loc)
    elif q.get("input_format") == workbook.FORMAT:
        workbook.validate(q)
        workbook.verify_locator(loc)
    elif q.get("input_format") == epa.FORMAT:
        validate_epa_question(q)
        if loc.get("source_id") != epa.SOURCE or loc.get("parser") != epa.PARSER:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="native EPA capture identity differs")
        if (loc.get("time_basis") != "response_complete" or loc.get("availability_basis") != "FirstFetch"
                or loc.get("payload_kind") != "ObservedPayload" or loc.get("http_status") != 200):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="native EPA input lacks completed-payload vintage evidence")
        descriptor = loc.get("catalogue")
        if (not isinstance(descriptor, dict) or descriptor.get("url") != epa.CATALOGUE_URL
                or descriptor.get("http_status") != 200):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="native EPA input lacks its catalogue binding")
        monthly.month(loc.get("edition"))
    elif q.get("input_format") == eia.FORMAT:
        if (loc.get("parser") != eia.PARSER or loc.get("time_basis") != "response_complete" or
                loc.get("availability_basis") != "FirstFetch" or loc.get("payload_kind") != "ObservedPayload" or
                loc.get("http_status") != 200):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="API input lacks completed-payload vintage evidence")


def parse_cer_runs(data, region):
    """CER crude-runs-weekly.csv: [(week-ending date, percent of capacity)] for one region."""
    import csv
    import io
    rows = csv.DictReader(io.StringIO(data.decode("utf-8-sig")))
    out = []
    for r in rows:
        if r.get("Region") != region or not r.get("Percent Of Capacity"):
            continue
        mm, dd, yy = (int(x) for x in r["Week End"].split("/"))
        out.append((dt.date(yy, mm, dd), Decimal(r["Percent Of Capacity"])))
    out.sort()
    return out


# ---------------------------------------------------------------------------------------------------------------
# Models (computed only from data available at the anchor)

def qtile(xs, p):
    """Hyndman-Fan type 7 quantile of a sorted list."""
    n = len(xs)
    h = (n - 1) * p
    lo = int(h)
    hi = min(lo + 1, n - 1)
    return xs[lo] + (xs[hi] - xs[lo]) * (h - lo)


def quantiles(point, errors, decimals):
    es = sorted(errors)
    q = Decimal(1).scaleb(-decimals)
    vals = []
    for lv in LEVELS:
        v = point + qtile(es, Decimal(lv))
        v = max(v, Decimal(0)).quantize(q, rounding=ROUND_HALF_EVEN)
        vals.append(v)
    for i in range(1, len(vals)):  # rounding never crosses, but keep the grid non-decreasing by construction
        vals[i] = max(vals[i], vals[i - 1])
    return [str(v) for v in vals]


def models(series, anchor, target, step_days, decimals):
    """Persistence, seasonal-naive and the entrant (a seasonal random walk) with empirical error quantiles.

    `series` is [(date, value)] on a fixed weekly grid; `anchor` is the last available week, `target` the forecast
    week. Errors come from the last HISTORY_YEARS of history before the anchor, using only weeks <= anchor."""
    val = dict(series)
    h = (target - anchor).days // step_days
    if (target - anchor).days % step_days or h < 1:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="target is not on the anchor's weekly grid")
    year = dt.timedelta(days=364)
    wk = dt.timedelta(days=step_days)
    start = anchor - dt.timedelta(days=365 * HISTORY_YEARS)
    weeks = [d for d, _ in series if start <= d <= anchor]
    pers, seas, ent = [], [], []
    for t in weeks:
        th = t + h * wk
        if th > anchor or th not in val:
            continue
        pers.append(val[th] - val[t])
        if th - year in val:
            seas.append(val[th] - val[th - year])
        if t - year in val and th - year in val:
            ent.append((val[th] - val[t]) - (val[th - year] - val[t - year]))
    if min(len(pers), len(seas), len(ent)) < 100:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="fewer than 100 historical errors")
    if anchor not in val or target - year not in val or anchor - year not in val:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="anchor or last-year weeks missing")
    p_pers = val[anchor]
    p_seas = val[target - year]
    p_ent = val[anchor] + (val[target - year] - val[anchor - year])
    meta = {"anchor_week": anchor.isoformat(), "target_week": target.isoformat(), "horizon_weeks": h,
            "history": f"{weeks[0].isoformat()} to {anchor.isoformat()}", "errors": len(pers)}
    return {
        "Persistence": {"point": str(p_pers), "values": quantiles(p_pers, pers, decimals), "n": len(pers),
                        "method": f"last value at the anchor plus empirical quantiles of {h}-week changes", **meta},
        "SeasonalNaive": {"point": str(p_seas), "values": quantiles(p_seas, seas, decimals), "n": len(seas),
                          "method": "the value 52 weeks before the target plus empirical quantiles of 52-week "
                                    "differences", **meta},
        "Entrant": {"point": str(p_ent), "values": quantiles(p_ent, ent, decimals), "n": len(ent),
                    "method": f"seasonal random walk: last value plus last year's {h}-week change over the same "
                              f"weeks; empirical quantiles of its own historical errors; uncalibrated", **meta},
    }


# ---------------------------------------------------------------------------------------------------------------
# Drafts

ENTRANT = {"kind": "ModelVersion", "id": "forl-wk0-seasonal-rw:v1"}
BASELINE_AUTHOR = {"Persistence": {"kind": "ModelVersion", "id": "forl-baseline-persistence:v1"},
                   "SeasonalNaive": {"kind": "ModelVersion", "id": "forl-baseline-seasonal-naive:v1"},
                   "Climatology": {"kind": "ModelVersion", "id": "forl-baseline-climatology:v1"}}


def draft(q, role, model, author, baseline, prereg, questions_digest):
    fam = FAMILIES[q["family"]]
    return {
        "target_series": {"observable": q["observable"], "series": q["series"], "propkey": q["propkey"],
                          "support": q["support"], "family": f"{q['family']} {fam['name']}",
                          "instance": q["instance"]},
        "resolution": {"source_id": q["source_id"], "release": q["release"], "release_date": q["release_due"][:10],
                       "vintage_rule": {"kind": q.get("vintage_rule", "FirstRelease")}},
        "quantity": {"quantity": q["quantity"], "unit": q["unit"], "aggregation": q["aggregation"],
                     "region": q["region"], "horizon": q["horizon"]},
        "dist": {"kind": "quantiles", "levels": LEVELS, "values": model["values"]},
        "author": author,
        "rule": {"name": q.get("rule", fam.get("rule", "CRPS"))},
        "contract": CONTRACT,
        "baseline": baseline,
        "release_due": q["release_due"],
        "visibility": q["visibility"],
        "segment": {"family": q["family"], "question": q["qid"], "role": role, "lead_class_intended": "Forecast",
                    "region": q["region"], "region_kind": q["region_kind"], "cutoff_source": q["cutoff_source"],
                    "cutoff_pinned_utc": q["cutoff_pinned_utc"],
                    "rights": RIGHTS.get(q["source_id"], "a recorded `Analyze` use grant (use_grants.jsonl, BD-375)"),
                    "preregistration": prereg, "questions": questions_digest,
                    "model": {k: model[k] for k in (monthly.MODEL_FIELDS if q["family"] == "F6" else
                                                     imports.MODEL_FIELDS if q["family"] == "F4" else
                                                     ("method", "point", "n", "anchor_week", "target_week",
                                                      "horizon_weeks", "history"))},
                    "inputs": q["inputs"], **({"entrant": q["entrant"]} if "entrant" in q else {})},
        "condition": {"kind": "Unconditional"},
    }


# ---------------------------------------------------------------------------------------------------------------
# The ledger tool, driven through its CLI so every call is the same code path the e2e and the check use

def ff_cli(ledger, *args):
    r = subprocess.run([sys.executable, FF, "--ledger", ledger, *BUDGET_FLAGS, *args], capture_output=True, text=True,
                       cwd=REPO)
    try:
        out = json.loads(r.stdout.strip().splitlines()[-1]) if r.stdout.strip() else {}
    except json.JSONDecodeError:
        out = {"raw": r.stdout[-400:]}
    return r.returncode, out, r.stderr[-400:]


class PreregLedger(ff.Ledger):
    """The pre-registration reuses the ledger's TSAs, anchors, request code and both verifiers."""

    def body_path(self, rid):
        return self.p("preregistration", "preregistration.json")

    def receipt_dir(self, rid):
        return self.p("preregistration", "receipts")


def prereg_doc(written_utc):
    fams = []
    for fid in ("F1", "F2", "F3", "F4", "F5", "F6"):
        f = FAMILIES[fid]
        primary = "SeasonalNaive" if "SeasonalNaive" in f["baselines"] else f["baselines"][0]
        fams.append({"family": fid, "name": f["name"], "resolver": f["source"], "cadence": f["cadence"],
                     "rule": f["rule"], "baselines_listed": f["baselines"],
                     "primary_baseline": {"Forecast": primary, "Nowcast": primary}})
    return {
        "schema": "forl.forecast.preregistration.v1",
        "imprint_alg": "sha256",
        "ledger": "forecasts/wk0",
        "rule": "KILL-RET-LEDGER (§10.10): before forecast registration, the recurring public-aggregate families, "
                "lead classes and one primary baseline per family and lead class are registered from §10.3 "
                "(seasonal-naive where §10.3 lists it; otherwise that family's listed baseline)",
        "lead_classes": ["Forecast", "Nowcast"],
        "families": fams,
        "not_in_this_test": {
            "F7, F7r, F8": "Internal families; not public aggregates",
            "F9": "one-off event questions do not enter the KILL-RET-LEDGER test (R4-cod_1-18)",
            "F10, F11": "public only on source admission; a later pre-registration adds them before their first "
                        "forecast",
        },
        "author": {"kind": "Agent", "id": "forl-lead"},
        "written_utc": written_utc,
    }


def require_prereg_pair(authorities):
    if len({row[0] for row in authorities}) != len(authorities) or not ff.independent_pair(authorities):
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="pre-registration requires two independent TSAs with distinct ids, operators and roots")


def signed_prereg(L, data, tsas):
    """Derive every timing and identity field from the archived requests, responses, roots and body."""
    ff.require_pinned_oracle(L.format())
    digest = ff.b3(data)
    receipts, verified, authorities, bounds = [], [], [], []
    for tid in tsas:
        tsa = L.tsa(tid)
        request = ff.read_bytes(os.path.join(L.receipt_dir(digest), tid + ".tsq"))
        v = ff.verify_receipt(L, digest, tid, data, json.loads(data)["imprint_alg"])
        if not (v["verified"] and v["agree"]) or v["anchor_spki_sha256"] != tsa["anchor_spki_sha256"]:
            raise ff.Refused(505, "digest_mismatch", 8, tsa=tid, detail="pre-registration timestamp or root failed")
        authorities.append((tid, tsa["operator"], v["anchor_spki_sha256"]))
        bound = ff.latest_issuance(v, tsa)
        bounds.append(ff.epoch(bound["latest_issuance"]))
        receipts.append({"tsa": tid, "gen_time": v["gen_time"], "tsr_blake3": v["token_blake3"],
                         "tsq_blake3": ff.b3(request), "operator": tsa["operator"],
                         "anchor_spki_sha256": v["anchor_spki_sha256"], **bound})
        verified.append({k: v[k] for k in ("tsa", "verified", "agree", "gen_time")})
    require_prereg_pair(authorities)
    return {"schema": "forl.forecast.preregistration-proof.v2", "preregistration": "preregistration/preregistration.json",
            "blake3": digest, "receipts": receipts, "verified": verified,
            "proven_commit_time": ff.tv.epoch_to_iso(max(bounds))}


def cmd_prereg(a):
    L = PreregLedger(a.ledger)
    path = L.body_path("x")
    proof_path = L.p("preregistration", "proof.jsonl")
    if os.path.exists(proof_path):
        raise ff.Refused(902, "write_once_exists", 2, path=os.path.relpath(proof_path, REPO))
    if L.entries():
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                         detail="a forecast is already registered: the precondition must come first")
    tsas = list(TSAS) if a.tsas is None else a.tsas
    declared = [L.tsa(t) for t in tsas]
    require_prereg_pair([(t["id"], t["operator"], t["anchor_spki_sha256"]) for t in declared])
    if os.path.exists(path):
        data = ff.read_bytes(path)
        original = json.loads(data)
        if original != prereg_doc(original.get("written_utc")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="unfinished pre-registration differs from declared protocol")
    else:
        data = (json.dumps(prereg_doc(ff.iso(ff.now())), indent=1, sort_keys=True, ensure_ascii=False) + "\n").encode()
        ff.write_once(path, data)
    rid = ff.b3(data)
    directory = L.receipt_dir(rid)
    if os.path.isdir(directory) and any(f[:-4] not in tsas for f in os.listdir(directory) if f.endswith(".tsr")):
        raise ff.Refused(505, "digest_mismatch", 8, detail="requested TSA set omits an archived receipt")
    for tsa in tsas:
        if not os.path.exists(os.path.join(directory, tsa + ".tsr")):
            ff.cmd_timestamp(argparse.Namespace(id=rid, tsa=tsa, url=None), L)
            time.sleep(1)
    out = signed_prereg(L, data, tsas)
    ff.write_once(proof_path, ff.canonical(out) + b"\n")
    return out


def prereg_binding(L):
    """The numerical replay uses only the frozen body and its recorded BLAKE3."""
    rows = ff.read_jsonl(L.p("preregistration", "proof.jsonl"))
    if not rows:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no pre-registration proof")
    if len(rows) != 1 or not isinstance(rows[0], dict):
        raise ff.Refused(505, "digest_mismatch", 8, detail="expected one frozen pre-registration proof")
    row = rows[0]
    data = ff.read_bytes(L.body_path("x"))
    if row.get("blake3") != ff.b3(data):
        raise ff.Refused(505, "digest_mismatch", 8, detail="pre-registration bytes differ from proof")
    return row, data


def prereg_proven(ledger):
    L = PreregLedger(ledger)
    row, data = prereg_binding(L)
    receipts = row.get("receipts")
    if not isinstance(receipts, list) or any(not isinstance(r, dict) or not isinstance(r.get("tsa"), str)
                                             for r in receipts):
        raise ff.Refused(505, "digest_mismatch", 8, detail="invalid pre-registration receipt list")
    tsas = [r["tsa"] for r in receipts]
    directory = L.receipt_dir("x")
    archived = {f[:-4] for f in os.listdir(directory) if f.endswith(".tsr")} if os.path.isdir(directory) else set()
    if set(tsas) != archived:
        raise ff.Refused(505, "digest_mismatch", 8, detail="pre-registration receipt inventory differs from proof")
    proven = signed_prereg(L, data, tsas)
    if "schema" in row:
        equal = ff.canonical(proven) == ff.canonical(row)
    else:
        # The original proof recorded the two token digests and unconditional fallback bounds.
        # Verify that historical statement exactly, then return the timing derived from the tokens.
        legacy_receipts = [{k: r[k] for k in ("tsa", "gen_time", "tsr_blake3")} for r in proven["receipts"]]
        old_bound = max(ff.epoch(r["gen_time"]) + Decimal(L.tsa(r["tsa"])["accuracy_fallback_s"])
                        for r in legacy_receipts)
        legacy = {"preregistration": row.get("preregistration"), "blake3": proven["blake3"],
                  "receipts": legacy_receipts, "verified": proven["verified"],
                  "proven_commit_time": ff.tv.epoch_to_iso(old_bound)}
        location = legacy["preregistration"]
        equal = (isinstance(location, str)
                 and location.split("/")[-2:] == ["preregistration", "preregistration.json"]
                 and ff.canonical(legacy) == ff.canonical(row))
    if not equal:
        raise ff.Refused(505, "digest_mismatch", 8, detail="pre-registration proof differs from verified evidence")
    return proven


def cmd_verify_prereg(a):
    out = prereg_proven(a.ledger)
    L = ff.Ledger(a.ledger)
    first = min((json.loads(ff.read_bytes(L.body_path(e["id"])))["recorded"] for e in L.entries()),
                default=None, key=ff.epoch)
    out["first_recorded"] = first
    if first is not None and ff.epoch(first) <= ff.epoch(out["proven_commit_time"]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                         detail="a forecast was recorded before the pre-registration's latest possible issuance", **out)
    return out


def validate_question_policy(q, policy):
    """Additional periods use the existing recurring policy, without changing its frozen primaries."""
    family = next((row for row in policy["families"] if row["family"] == q["family"]), None)
    if (family is None or q["source_id"] != family["resolver"]
            or q.get("rule", FAMILIES[q["family"]].get("rule", "CRPS")) != family["rule"]
            or set(q["baselines"]) != set(family["baselines_listed"])
            or len(q["baselines"]) != len(set(q["baselines"]))
            or any(q.get("primary_baseline") != family["primary_baseline"][lead]
                   for lead in policy["lead_classes"])):
        raise ff.Refused(213, "scoring_contract_missing", 3, question=q["qid"],
                         detail="question changes the frozen preregistration policy")


def prepare_questions(a, registering=False):
    """Validate the active document and policy before retaining bytes or issuing any drafts."""
    sets = frozen_questions.QuestionSets(a.ledger, a.questions)
    if sets.current_digest is None:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, path=a.questions)
    grants, terms = run_inputs(a.ledger)
    rows = [(q, eligibility(q, grants, terms)) for q in sets.current_questions
            if not registering or not a.only or q["qid"] in a.only]
    eligible = [q for q, result in rows if result["status"] == "eligible"]
    proof = None
    if eligible:
        proof, raw = prereg_binding(PreregLedger(a.ledger))
        if registering:
            proof = cmd_verify_prereg(a)
            if ff.epoch(proof["proven_commit_time"]) >= ff.epoch(ff.iso(ff.now())):
                raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                                 detail="the pre-registration's latest possible issuance is not yet in the past",
                                 wait_until=proof["proven_commit_time"])
        for q in eligible:
            validate_question_policy(q, json.loads(raw))
            if q.get("input_format") == cer.FORMAT:
                validate_cer_question(q)
            if q.get("family") == "F4" or q.get("input_format") == imports.FORMAT:
                imports.validate(q)
            if q.get("family") == "F6" or q.get("input_format") == epa.FORMAT:
                validate_epa_question(q)
        sets = frozen_questions.freeze(a.ledger, a.questions, expected=sets.current_digest)
    return sets, proof, grants, terms, rows


def draft_question_binding(sets, q, directory):
    """A cumulative document retains an existing question's original immutable build binding."""
    path = os.path.join(directory, f"baseline-{q['primary_baseline']}.json")
    if not os.path.exists(path):
        return sets.current_digest, None
    body = json.loads(ff.read_bytes(path))
    segment = body["segment"]
    digest = segment["questions"]
    original = sets.resolve(digest, q["qid"])
    if ff.canonical(original) != ff.canonical(q) or segment["question"] != q["qid"]:
        raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"], detail="draft question definition changed")
    return digest, segment["inputs"]


def cmd_retain_questions(a):
    sets = frozen_questions.freeze(a.ledger, a.questions)
    return {"retained": sets.current_digest, "questions": len(sets.current_questions),
            "question_sets": sets.documents()}


def input_instant(value, field):
    try:
        return ff.epoch(value)
    except ValueError as exc:
        raise ff.Refused(902, "input_schema_unsupported", 5, field=field, detail=str(exc)) from exc


def resolve_inputs(q, ledger, as_of=None, store=None):
    """Resolve the frozen manifest, or select completed archive fetches for each input URL."""
    if "inputs_as_of" in q:
        frozen_cutoff = input_instant(q["inputs_as_of"], "inputs_as_of")
        if frozen_cutoff > ff.epoch(ff.iso(ff.now())):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="question's frozen input cutoff is in the future")
        if as_of is not None and input_instant(as_of, "inputs_as_of") != frozen_cutoff:
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                             detail="build cutoff differs from the question's frozen input cutoff")
        as_of = q["inputs_as_of"]
    if q.get("input_format") == wpsr_inputs.FORMAT:
        loc = pinned_input_manifest(q)
        if as_of is not None and input_instant(as_of, "inputs_as_of") != input_instant(loc["selection"]["as_of"], "selection.as_of"):
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                             detail="build cutoff differs from the question's frozen manifest selection")
        return dict(q, inputs=[loc])
    if q.get("input_format") == epa.FORMAT:
        validate_epa_question(q)
        current = ff.iso(ff.now())
        cutoff = current if as_of is None else as_of
        if input_instant(cutoff, "inputs_as_of") > ff.epoch(current):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="native EPA information cutoff is in the future")
        selected = epa.select_capture(epa.visible_captures(ledger, cutoff))
        if not selected:
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="no completed EPA monthly capture is visible by the cutoff")
        loc = dict(selected[0])
        if any(other != selected[0] for other in selected[1:]):
            raise ff.Refused(505, "digest_mismatch", 8,
                             detail="conflicting EPA archive payloads at the same edition and completion")
        verify_source_format(q, loc)
        loc["inputs_as_of"] = as_of or loc["utc"]
        return dict(q, inputs=[loc])
    if q.get("input_format") == workbook.FORMAT:
        workbook.validate(q)
        if as_of is None or store is None:
            raise ff.Refused(902, "input_schema_unsupported", 5,
                             detail="weekly history requires the round's frozen inputs_as_of and the archive store")
        return dict(q, inputs=[dict(workbook.select(ledger, store, as_of), inputs_as_of=as_of)])
    native_cer = q.get("input_format") == cer.FORMAT
    native_company = q.get("family") == "F4"
    if native_company:
        imports.validate(q)
        if as_of is None:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="F4 requires frozen inputs_as_of")
    if native_cer:
        validate_cer_question(q)
    cutoff = None if as_of is None else input_instant(as_of, "inputs_as_of")
    if (native_cer or native_company) and cutoff is not None and cutoff > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="native information cutoff is in the future")
    by_url = {url: [] for url in q["input_urls"]}
    for row in eia.read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if row["url"] in by_url:
            # A native receipt never substitutes for legacy evidence at the same rolling-file URL.
            if (q.get("source_id") == cer.SOURCE or native_company) and row.get("format") != q.get("input_format"):
                continue
            if native_company and row.get("source_id") != imports.SOURCE:
                continue
            by_url[row["url"]].append(row)

    if as_of is None and q.get("input_format") in (eia.FORMAT, cer.FORMAT):
        completed = [row["utc"] for rows in by_url.values() for row in rows
                     if row.get("time_basis") == "response_complete" and row.get("format") == q["input_format"]
                     and input_instant(row.get("utc"), "utc") <= ff.epoch(ff.iso(ff.now()))]
        if not completed:
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="no completed native-format fetch is visible yet")
        as_of = max(completed, key=lambda stamp: input_instant(stamp, "utc"))
        cutoff = input_instant(as_of, "inputs_as_of")
    out = []
    for url in q["input_urls"]:
        candidates = by_url[url]
        if not candidates:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, url=url, detail="not fetched: run `fetch` first")
        if cutoff is None:
            # Preserve unbounded builds from WK0 archives, whose timestamps marked request start.
            row = candidates[-1]
        else:
            visible = []
            for candidate in candidates:
                if candidate.get("time_basis") == "response_complete":
                    instant = input_instant(candidate["utc"], "utc")
                    if instant <= cutoff:
                        visible.append((instant, candidate))
            if not visible:
                raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed", url=url,
                                 inputs_as_of=as_of, detail="no completed fetch is evidenced by the cutoff")
            latest = max(instant for instant, _ in visible)
            tied = [candidate for instant, candidate in visible if instant == latest]
            row = tied[0]
            fields = ("blake3", "bytes", "source_id")
            if native_company:
                fields += ("format", "parser", "availability_basis", "payload_kind", "time_basis", "http_status")
            if native_cer:
                fields += ("format", "parser", "availability_basis", "payload_kind", "time_basis", "http_status",
                           "dictionary", "rows", "source_policy")
            if any(any(other.get(key) != row.get(key) for key in fields) for other in tied[1:]):
                raise ff.Refused(505, "digest_mismatch", 8, url=url, utc=row["utc"],
                                 detail="conflicting archive payloads at the same fetch completion")
        verify_source_format(q, row)
        locator = dict(row) if (native_cer or native_company) else {k: row[k] for k in ("url", "utc", "blake3", "bytes", "source_id")}
        if row.get("format") == eia.FORMAT:
            locator.update({k: row[k] for k in ("format", "parser", "availability_basis", "payload_kind", "time_basis", "http_status")})
        if cutoff is not None:
            locator.update(time_basis="response_complete", inputs_as_of=as_of)
        out.append(locator)
    return dict(q, inputs=out)


def run_inputs(ledger):
    """The run-time inputs eligibility reads: BD-375's use grants and the resolver terms snapshots."""
    return ff.read_jsonl(os.path.join(ledger, GRANT_FILE)), ff.read_jsonl(os.path.join(ledger, TERMS_FILE))


def terms_text_digest(data):
    """The BLAKE3 of a terms page's visible text: scripts, styles and markup dropped, whitespace collapsed."""
    t = data.decode("utf-8", errors="replace")
    t = re.sub(r"(?is)<(script|style|noscript)[^>]*>.*?</\1>", " ", t)
    t = re.sub(r"(?s)<!--.*?-->", " ", t)
    t = html.unescape(re.sub(r"<[^>]+>", " ", t))
    return ff.b3(re.sub(r"\s+", " ", t).strip().encode())


def saved_page(path, source_id, a):
    """A terms page that a person opened and saved, for a source whose site answers people but not this program.

    It counts from the time of the file, so a page that was saved long ago does not pass for a new reading."""
    data, seen = ff.read_bytes(path), dt.datetime.fromtimestamp(os.stat(path).st_mtime, dt.timezone.utc)
    if data.lstrip(b"\xef\xbb\xbf \t\r\n")[:1] != b"<":
        raise ff.Refused(902, "input_schema_unsupported", 5, source_id=source_id,
                         detail="the file is not an HTML page: save the page as HTML only (in Safari: Page Source)")
    earlier = [row["utc"] for row in run_inputs(a.ledger)[1] if row["source_id"] == source_id]
    if seen > ff.now() or any(seen <= dt.datetime.fromisoformat(utc) for utc in earlier):
        raise ff.Refused(902, "input_schema_unsupported", 5, source_id=source_id, saved=ff.iso(seen),
                         detail="the page has to be newer than the last recorded look at it, and not from the future")
    digest = ff.b3(data)
    kept = os.path.join(a.store, digest.split(":", 1)[1])
    if not os.path.exists(kept):
        ff.write_once(kept, data)
    return {"utc": ff.iso(seen), "blake3": digest, "read_by": "a person's browser; the time is that of the saved file"}


def cmd_terms(a):
    """Snapshot each resolver's terms page: `--classify` records the classification, otherwise a check row.

    `--source` asks for one page only, so that a new source is classified without classifying the others anew. With `--page` that page
    comes from a file that a person saved. A page that cannot be read keeps nobody from reading the next one. It is named at the end, and
    the command is refused."""
    if a.source is not None and a.source not in TERMS:
        raise ff.Refused(902, "input_schema_unsupported", 5, source_id=a.source, detail="no terms page is known for this source")
    if a.page is not None and a.source is None:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="--page needs --source: whose terms does the page hold?")
    rows, unread = [], {}
    for src, url in sorted(TERMS.items()):
        if a.source not in (None, src):
            continue
        try:
            loc = (saved_page(a.page, src, a) if a.page is not None
                   else fetch_input(url, src, a.store, os.path.join(a.ledger, "inputs.jsonl")))
        except (OSError, http.client.HTTPException) as exc:
            unread[src] = f"{url}: {exc}"
            continue
        row = {"source_id": src, "url": url, "utc": loc["utc"], "kind": "classification" if a.classify else "check",
               "blake3": loc["blake3"], "text_blake3": terms_text_digest(load_input(loc["blake3"], a.store)),
               "rights": RIGHTS.get(src)}
        if "read_by" in loc:
            row["read_by"] = loc["read_by"]
        ff.append_line(os.path.join(a.ledger, TERMS_FILE), row)
        rows.append(row)
        time.sleep(1)
    _, terms = run_inputs(a.ledger)
    changed = [r["source_id"] for r in rows if changed_terms(r["source_id"], terms)]
    if changed:
        raise ff.Refused(514, "source_terms_changed", 7, sources=changed, unread=unread, rows=rows)
    if unread:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, unread=unread, rows=rows,
                         detail="the terms of these sources were not read; those in `rows` were, and are recorded")
    return {"terms": rows, "never_classified": [r["source_id"] for r in rows if not classified(r["source_id"], terms)]}


def classified(source_id, terms):
    """Is there a snapshot that a later look at the page can be compared with?"""
    return any(row["source_id"] == source_id and row["kind"] == "classification" for row in terms)


def require_analyze(src, grants, terms=()):
    """FE-37: an input is analyzed only under a rights basis that admits `Analyze` (508 before any byte is read)."""
    if changed_terms(src, terms):
        raise ff.Refused(514, "source_terms_changed", 7, source_id=src)
    if src in RIGHTS or any(g.get("source_id") == src and "Analyze" in g.get("uses", []) for g in grants):
        return
    raise ff.Refused(508, "licence_taint", 7, subcase="use_grant_missing", source_id=src,
                     detail="no `Analyze` basis recorded for this source")


def cmd_first_availability(a):
    """Record a discovered first availability of a question's outcome (e.g. an early CER update). The count then
    excludes every registration of that question whose proven commit time is at or after it (510, §10.2)."""
    if not (a.question and a.utc and a.source_url):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="need --question, --utc and --source-url")
    ff.epoch(a.utc)
    row = {"question": a.question, "first_availability_utc": a.utc, "source_url": a.source_url,
           "recorded_utc": ff.iso(ff.now())}
    ff.append_line(os.path.join(a.ledger, "first_availability.jsonl"), row)
    return row


def named_model(q, compute):
    """What the model that a question names makes of the series. Too short a history is a missing input."""
    try:
        return compute()
    except (ValueError, ZeroDivisionError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, question=q["qid"], detail=str(exc)) from exc


def archived_models(q, store, grants, terms, cache, ledger=None):
    """Reproduce the three WK0 models from their declared archive bytes and report missing inputs by digest."""
    inputs = q["inputs"]
    if not input_binding_matches(q, inputs):
        raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"], detail="inputs differ from the frozen question")
    derived = q.get("input_format") == wpsr_inputs.FORMAT
    cutoff = inputs[0]["selection"]["as_of"] if derived else inputs[0].get("inputs_as_of")
    for loc in inputs:
        verify_source_format(q, loc)
        if not derived and loc.get("inputs_as_of") != cutoff:
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"], detail="inputs have different as-of cutoffs")
        if not derived and cutoff is not None and (loc.get("time_basis") != "response_complete" or
                                                   input_instant(loc["utc"], "utc") > input_instant(cutoff, "inputs_as_of")):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed", url=loc["url"])
        require_analyze(loc["source_id"], grants, terms)
        digest = loc["blake3"]
        if digest not in cache:
            cache[digest] = load_input(digest, store)
        if len(cache[digest]) != loc["bytes"]:
            raise ff.Refused(505, "digest_mismatch", 8, digest=digest, detail="archive length differs from locator")
    data = cache[inputs[0]["blake3"]]
    series = parse_source(q, data, ledger=ledger, store=store, cache=cache)
    if not series:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, question=q["qid"], detail="no observations in series")
    if q.get("input_format") == epa.FORMAT:
        if (cutoff is None or ff.epoch(monthly.horizon(series[-1][0])["end"])
                > input_instant(cutoff, "inputs_as_of")):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                             detail="EPA capture contains a reporting month that had not ended by the input cutoff")
        anchor, target = series[-1][0], monthly.month(q["target_month"])
        made = monthly.models(series, anchor, target, q["decimals"])
        if entrant_author(q) == monthly_change.MODEL:
            made["Entrant"] = named_model(q, lambda: monthly_change.model(series, anchor, target))
        return made
    if cutoff is not None and series[-1][0] > dt.date.fromisoformat(cutoff[:10]):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="observation", inputs_as_of=cutoff,
                         detail="archive contains an observation for a week after the input cutoff")
    if q["family"] == "F4":
        return imports.forecast(series, q["target_month"], q["decimals"], LEVELS)
    anchor, target = series[-1][0], dt.date.fromisoformat(q["target_week"])
    made = models(series, anchor, target, 7, q["decimals"])
    if entrant_author(q) == weekly_change.MODEL:
        made["Entrant"] = named_model(q, lambda: weekly_change.model(series, anchor, target, 7, q["decimals"], LEVELS))
    return made


def verify_input_vintage(q, ledger, store=None, cache=None):
    """Reverify pinned publisher evidence or independently re-select a completed fetch vintage."""
    inputs = q["inputs"]
    if "inputs_as_of" in q and not input_binding_matches(q, inputs):
        raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                         detail="build inputs differ from the question's frozen input binding")
    if q.get("input_format") == wpsr_inputs.FORMAT:
        if not input_binding_matches(q, inputs):
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                             detail="build differs from the question's frozen manifest")
        loc = pinned_input_manifest(q)
        if store is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5,
                             detail="derived input verification requires its raw evidence store")
        cache = {} if cache is None else cache
        if loc["blake3"] not in cache:
            cache[loc["blake3"]] = load_input(loc["blake3"], store)
        parse_source(q, cache[loc["blake3"]], ledger=ledger, store=store, cache=cache)
        return
    native = q.get("input_format") in NATIVE_FORMATS
    if not native and not any("inputs_as_of" in row or "time_basis" in row for row in inputs):
        return
    cutoff = inputs[0].get("inputs_as_of")
    if cutoff is None or resolve_inputs(q, ledger, cutoff, store)["inputs"] != inputs:
        raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                         detail="frozen vintage differs from the completed fetches in the archive index")
    if native:
        if store is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5,
                             detail="native replay requires the complete retained source evidence store")
        cache = {} if cache is None else cache
        digest = inputs[0]["blake3"]
        if digest not in cache:
            cache[digest] = load_input(digest, store)
        parse_source(q, cache[digest], ledger=ledger, store=store, cache=cache)


def model_drafts(q, models, prereg, questions_digest):
    files = {}
    for kind in q["baselines"]:
        baseline = {"kind": kind, "role": "companion", "primary": kind == q["primary_baseline"]}
        files[f"baseline-{kind}.json"] = draft(q, "baseline", models[kind], baseline_author(q["family"], kind),
                                              baseline, prereg, questions_digest)
    files["entrant.json"] = dict(models["Entrant"], inputs=q["inputs"], questions=questions_digest,
                                 preregistration=prereg)
    return files


def publish_drafts(ledger, directory, files):
    """Expose a complete new question together and allow exact retries of an existing build."""
    import tempfile
    parent = os.path.dirname(directory)
    os.makedirs(parent, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as staging:
        bundle = os.path.join(staging, "drafts")
        for name, body in files.items():
            ff.write_once(os.path.join(bundle, name), (json.dumps(body, indent=1, sort_keys=True) + "\n").encode())
        with ff.registration_lock(ff.Ledger(ledger), exclusive=True):
            if not os.path.exists(directory):
                os.rename(bundle, directory)
                return
            # Check every existing draft before filling gaps from an interrupted older build.
            missing = []
            for name, body in files.items():
                path = os.path.join(directory, name)
                if not os.path.exists(path):
                    missing.append(name)
                elif json.loads(ff.read_bytes(path)) != body:
                    raise ff.Refused(505, "digest_mismatch", 8, path=path, detail="existing draft is from another build")
            for name in missing:
                os.link(os.path.join(bundle, name), os.path.join(directory, name))


def cmd_build(a):
    sets, pr, grants, terms, questions = prepare_questions(a)
    out_dir = os.path.join(a.ledger, "drafts")
    built, skipped = [], []
    cache = {}
    for q, e in questions:
        if e["status"] != "eligible":
            skipped.append(e)
            continue
        qd = os.path.join(out_dir, q["qid"])
        digest, original_inputs = draft_question_binding(sets, q, qd)
        if digest != sets.current_digest and original_inputs is not None:
            q = dict(q, inputs=original_inputs)
            verify_input_vintage(q, a.ledger, a.store, cache)
        else:
            q = resolve_inputs(q, a.ledger, a.inputs_as_of, a.store)
        m = archived_models(q, a.store, grants, terms, cache, ledger=a.ledger)
        publish_drafts(a.ledger, qd, model_drafts(q, m, pr["blake3"], digest))
        built.append({"qid": q["qid"], "questions_digest": digest,
                      "retained_build": digest != sets.current_digest,
                      **({key: m["Entrant"][key] for key in ("anchor_month", "target_month", "horizon_months")}
                         if q["family"] in ("F4", "F6") else
                         {"anchor": m["Entrant"]["anchor_week"], "target": m["Entrant"]["target_week"]}),
                      **{k: {"point": v["point"], "q05": v["values"][0], "q50": v["values"][9], "q95": v["values"][-1],
                             "n": v["n"]} for k, v in m.items()}})
        if q.get("input_format") == wpsr_inputs.FORMAT:
            built[-1]["input_manifest"] = q["input_manifest"]
    return {"built": built, "skipped": skipped}


def cmd_register(a):
    sets, pr, grants, terms, questions = prepare_questions(a, registering=True)
    L = ff.Ledger(a.ledger)
    ff.finish_interrupted(L)
    archive_cache = {}
    done = {}  # resume map: "<qid>/forecast" or "<qid>/baseline:<kind>" -> registration id
    for e in L.entries():
        body = json.loads(ff.read_bytes(L.body_path(e["id"])))
        seg = body["segment"]
        role = "forecast" if seg["role"] == "forecast" else f"baseline:{body['baseline']['kind']}"
        expected_author = (entrant_author(seg) if role == "forecast"
                           else baseline_author(seg["family"], body["baseline"]["kind"]))
        if body["author"] != expected_author or "submission" in seg:
            continue
        done[f"{seg['question']}/{role}"] = e["id"]
    results = []
    for q, e in questions:
        if e["status"] != "eligible":
            results.append(e)
            continue
        qd = os.path.join(a.ledger, "drafts", q["qid"])
        digest, _ = draft_question_binding(sets, q, qd)
        m = json.loads(ff.read_bytes(os.path.join(qd, "entrant.json")))
        drafts = {kind: json.loads(ff.read_bytes(os.path.join(qd, f"baseline-{kind}.json")))
                  for kind in q["baselines"]}
        # Legacy entrant files carry only model values. Their sibling baseline drafts pin the same build.
        seg = drafts[q["primary_baseline"]]["segment"]
        binding = {"inputs": seg["inputs"], "questions": digest, "preregistration": pr["blake3"]}
        if (not input_binding_matches(q, binding["inputs"])
                or any(key in m and m[key] != val for key, val in binding.items())
                or any(d["segment"].get("question") != q["qid"] or d["baseline"]["kind"] != kind
                       or any(d["segment"].get(key) != val for key, val in binding.items())
                       for kind, d in drafts.items())):
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"], detail="drafts disagree with frozen build")
        q = dict(q, inputs=binding["inputs"])
        verify_input_vintage(q, a.ledger, a.store, archive_cache)
        if q.get("input_format") == wpsr_inputs.FORMAT or (q["inputs"] and "inputs_as_of" in q["inputs"][0]):
            # Rebuild all unsigned drafts before committing even the first companion.
            models = archived_models(q, a.store, grants, terms, archive_cache, ledger=a.ledger)
            expected = model_drafts(q, models, pr["blake3"], digest)
            if (m != expected["entrant.json"] or
                    any(body != expected[f"baseline-{kind}.json"] for kind, body in drafts.items())):
                raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"],
                                 detail="bounded drafts differ from the selected archive model outputs")
        for loc in q["inputs"]:
            require_analyze(loc["source_id"], grants, terms)
        derived_context = ({"question": q, "store": a.store}
                           if q.get("input_format") in (wpsr_inputs.FORMAT, *NATIVE_FORMATS) else None)
        ids, before = {}, q["horizon"]["start"] if getattr(a, "before_start", False) else None
        for kind in q["baselines"]:
            ids[kind] = register_one(a.ledger, os.path.join(qd, f"baseline-{kind}.json"),
                                     done.get(f"{q['qid']}/baseline:{kind}"), results,
                                     derived_context=derived_context, expected_draft=drafts[kind], before=before)
        b = {"kind": q["primary_baseline"], "primary": q["primary_baseline"], "registrations": ids}
        fd = draft(q, "forecast", m, entrant_author(q), b, pr["blake3"], digest)
        fpath = os.path.join(qd, "forecast.json")
        if not os.path.exists(fpath):
            ff.write_once(fpath, (json.dumps(fd, indent=1, sort_keys=True) + "\n").encode())
        elif json.loads(ff.read_bytes(fpath)) != fd:
            raise ff.Refused(505, "digest_mismatch", 8, question=q["qid"], detail="existing forecast draft differs")
        register_one(a.ledger, fpath, done.get(f"{q['qid']}/forecast"), results,
                     derived_context=derived_context, expected_draft=fd, before=before)
    failed = [row for row in results if "tsa" in row and row["exit"] != 0]
    if failed:
        first = failed[0]
        reason = first["detail"]
        raise ff.Refused(reason.get("code", 506), reason.get("name", "input_missing_or_unreadable"),
                         first["exit"], detail="timestamping incomplete; retry register on the same ledger",
                         results=results)
    return {"results": results}


def register_one(ledger, draft_path, existing, results, derived_context=None, expected_draft=None, before=None):
    """Register a draft once and stamp it with both TSAs; resumable (an existing id or token is not redone)."""
    rid = existing
    if existing is not None:
        body_bytes = ff.read_bytes(ff.Ledger(ledger).body_path(existing))
        body = json.loads(body_bytes)
        if (ff.commitment_id(body_bytes) != existing or
                {k: v for k, v in body.items() if k not in ff.LEDGER_ASSIGNED} != json.loads(ff.read_bytes(draft_path))):
            raise ff.Refused(505, "digest_mismatch", 8, id=existing, detail="registered body differs from draft")
    if rid is None:
        if derived_context is not None:
            q, store = derived_context["question"], derived_context["store"]
            L = ff.Ledger(ledger)
            # A previous companion's TSA calls may take minutes. Capture and
            # each new append share this lock, so re-audit historical conflicts
            # now; never carry the earlier command's cached proof into admission.
            with ff.registration_lock(L, exclusive=True):
                verify_input_vintage(q, ledger, store)
                body = json.loads(ff.read_bytes(draft_path))
                if body != expected_draft or not input_binding_matches(q, body["segment"]["inputs"]):
                    raise ff.Refused(505, "digest_mismatch", 8, detail="bound-input draft changed after model verification")
                # Concurrent exact retries can reach this point with stale
                # resume maps. Reuse a committed body instead of duplicating it.
                for entry in L.entries():
                    raw = ff.read_bytes(L.body_path(entry["id"]))
                    original = json.loads(raw)
                    if {key: value for key, value in original.items() if key not in ff.LEDGER_ASSIGNED} != body:
                        continue
                    if ff.commitment_id(raw) != entry["id"]:
                        raise ff.Refused(505, "digest_mismatch", 8, id=entry["id"])
                    rid = entry["id"]
                    break
                if rid is None:
                    checked_at = ff.iso(ff.now())
                    earlier = [row["first_availability_utc"] for row in ff.read_jsonl(L.p("first_availability.jsonl"))
                               if row["question"] == q["qid"]]
                    if q.get("input_format") in NATIVE_FORMATS:
                        observed = first_observed(q, L, store, ff.epoch(checked_at))
                        if observed is not None:
                            earlier.append(observed[1]["utc"])
                    official = first_release(q, L, store, checked_at, "RecordedBySystem")
                    if official is not None:
                        earlier.append(official[1]["availability"]["earliest"])
                    if earlier and min(map(ff.epoch, earlier)) <= ff.epoch(checked_at):
                        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                                         detail="the verified outcome was available before registration")
                    rid = ff.append_registration(L, body, before)["id"]
        elif before is not None:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--before-start needs a question with a native input format")
        else:
            code, out, err = ff_cli(ledger, "register", draft_path)
            if code != 0:
                raise ff.Refused(out.get("code", 902), out.get("name", "register_failed"), code, draft=draft_path,
                                 detail=out or err)
            rid = out["id"]
    L = ff.Ledger(ledger)
    for tsa in TSAS:
        if os.path.exists(os.path.join(L.receipt_dir(rid), f"{tsa}.tsr")):
            # Earlier clients archived even rejected tokens in the final slot.
            ff.require_pinned_oracle(L.format())
            data = ff.read_bytes(L.body_path(rid))
            receipt = ff.verify_receipt(L, rid, tsa, data, json.loads(data)["imprint_alg"])
            if not receipt["verified"]:
                results.append({"id": rid, "tsa": tsa, "exit": 8,
                                "detail": {"code": 505, "name": "digest_mismatch", "reason": receipt["reason"],
                                           "hint": "historical final receipt is immutable"}})
            continue
        code, out, err = ff_cli(ledger, "timestamp", rid, "--tsa", tsa)
        results.append({"id": rid, "tsa": tsa, "exit": code, "gen_time": out.get("gen_time"),
                        "detail": None if code == 0 else (out or {"stderr": err})})
        time.sleep(1)
    results.append({"id": rid, "draft": os.path.relpath(draft_path, REPO)})
    return rid


def cmd_replay(a):
    """Recompute a registered WK0 model, including rounding and its full quantile grid, without fetching new data."""
    proof, policy = prereg_binding(PreregLedger(a.ledger))
    prereg = proof["blake3"]
    grants, terms = run_inputs(a.ledger)
    ledger = ff.Ledger(a.ledger)
    rows, external, seen, cache, rebuilt = [], [], set(), {}, {}
    with ff.registration_lock(ledger, exclusive=False):
        entries = ledger.entries()
        sets = frozen_questions.QuestionSets(ledger, a.questions)
    positions = {entry["id"]: entry["seq"] for entry in entries}
    for entry in entries:
        rid = entry["id"]
        data = ff.read_bytes(ledger.body_path(rid))
        if ff.commitment_id(data) != rid:
            raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="registration body differs from commitment")
        body = json.loads(data)
        segment = body["segment"]
        qid = segment["question"]
        if a.only and qid not in a.only:
            continue
        question_digest = segment["questions"]
        question = sets.resolve(question_digest, qid)
        validate_question_policy(question, json.loads(policy))
        registered_manifest(body, question)
        if segment["preregistration"] != prereg:
            raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="frozen questions or preregistration differ")
        if "submission" in segment:
            marker = segment["submission"]
            template_id = marker.get("template") if isinstance(marker, dict) else None
            if not isinstance(template_id, str) or template_id not in positions or positions[template_id] >= entry["seq"]:
                raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="template must be an earlier registration")
            raw = ff.read_bytes(ledger.body_path(template_id))
            template = json.loads(raw)
            if ff.commitment_id(raw) != template_id or template["author"] != entrant_author(template["segment"]):
                raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="submission template differs")
            submissions.verify(body, template)
            external.append({"id": rid, "template": template_id,
                             "distribution_blake3": ff.b3(ff.canonical(body["dist"]))})
            continue
        q = dict(question, inputs=segment["inputs"])
        key = (qid, ff.canonical(q["inputs"]))
        if key not in rebuilt:
            verify_input_vintage(q, a.ledger, a.store, cache)
            rebuilt[key] = archived_models(q, a.store, grants, terms, cache, ledger=a.ledger)
        role = segment["role"]
        method = body["baseline"]["kind"] if role == "baseline" else "Entrant"
        if (role not in ("baseline", "forecast") or method not in rebuilt[key]
                or (role == "baseline" and (method not in q["baselines"] or method not in BASELINE_AUTHOR))):
            raise ff.Refused(902, "input_schema_unsupported", 5, id=rid, detail="unsupported WK0 model")
        author = (baseline_author(q["family"], method) if role == "baseline" else entrant_author(q))
        expected = draft(q, role, rebuilt[key][method], author, body["baseline"], prereg, question_digest)
        different = sorted(k for k, v in expected.items() if body.get(k) != v)
        if different:
            raise ff.Refused(505, "digest_mismatch", 8, id=rid, question=qid, fields=different,
                             detail="registered forecast differs from archive replay")
        rows.append({"id": rid, "question": qid, "model": method,
                     "distribution_blake3": ff.b3(ff.canonical(body["dist"]))})
        seen.add(qid)
    if not rows or set(a.only or ()) - seen:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no matching registration",
                         missing=sorted(set(a.only or ()) - seen))
    return {"replayed": len(rows), "questions": len(seen), "registrations": rows,
            "external_submissions_verified": external}


def companion_exclusion(body, regs, envelopes, first_seen, lead="Forecast"):
    """Require the frozen question's own admitted companion for each required comparison."""
    comp = body["baseline"].get("registrations") or {}
    if not comp or any(rid not in regs for rid in comp.values()):
        return "213 scoring_contract_missing: no registered companion baseline"
    family = FAMILIES.get(body["segment"].get("family"), {})
    primary = body["baseline"].get("primary", body["baseline"]["kind"])
    if not set(family.get("baselines", ())).issubset(comp) or primary not in comp or primary != body["baseline"]["kind"]:
        return "213 scoring_contract_missing: required companion or primary baseline missing"
    for method, rid in comp.items():
        companion = regs[rid]
        baseline = companion["baseline"]
        seg = companion["segment"]
        if (seg.get("role") != "baseline" or baseline.get("kind") != method
                or baseline.get("role") != "companion" or baseline.get("primary") != (method == primary)
                or any(seg.get(k) != body["segment"].get(k) for k in
                       ("question", "family", "questions", "preregistration", "cutoff_source", "cutoff_pinned_utc"))
                or any(companion[k] != body[k] for k in
                       ("target_series", "resolution", "quantity", "contract", "rule", "condition",
                        "release_due", "visibility"))):
            return "213 scoring_contract_missing: companion does not match the registered question and method"
        env = envelopes[rid]
        if not env or not env["counted"]:
            return "a companion baseline is not counted (receipts or commit hash missing)"
        if env["lead"] != lead:
            return f"a companion baseline is not {lead}-class"
        if first_seen and ff.epoch(env["proven_commit_time"]) >= ff.epoch(first_seen["first_availability_utc"]):
            return "510 lookahead_violation (registration): companion at or after the observed first availability"
    return None


def verify_question_binding(body, q):
    """Validate the target fields shared by model forecasts and externally supplied distributions."""
    registered_manifest(body, q)
    if q.get("family") == "F4" or q.get("input_format") == imports.FORMAT:
        imports.validate(q)
    if q.get("family") == "F6" or q.get("input_format") == epa.FORMAT:
        validate_epa_question(q)
    segment = body["segment"]
    if "inputs_as_of" in q and not input_binding_matches(q, segment.get("inputs")):
        raise ff.Refused(505, "digest_mismatch", 8,
                         detail="registered inputs differ from the question's frozen input cutoff")
    family = FAMILIES.get(q["family"], {})
    expected = {
        "target_series": {"observable": q["observable"], "series": q["series"], "propkey": q["propkey"],
                          "support": q["support"], "family": f"{q['family']} {family.get('name', '')}",
                          "instance": q["instance"]},
        "resolution": {"source_id": q["source_id"], "release": q["release"], "release_date": q["release_due"][:10],
                       "vintage_rule": {"kind": q.get("vintage_rule", "FirstRelease")}},
        "quantity": {"quantity": q["quantity"], "unit": q["unit"], "aggregation": q["aggregation"],
                     "region": q["region"], "horizon": q["horizon"]},
        "release_due": q["release_due"], "visibility": q["visibility"],
        "rule": {"name": q.get("rule", family.get("rule", "CRPS"))}, "contract": CONTRACT,
        "condition": {"kind": "Unconditional"},
    }
    if (any(body.get(key) != value for key, value in expected.items())
            or any(segment.get(key) != q.get(key) for key in
                   ("family", "region", "region_kind", "cutoff_source", "cutoff_pinned_utc"))
            or segment.get("question") != q["qid"]
            or (target_field(q) in q and segment["model"].get(target_field(q)) != q[target_field(q)])):
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="registered target differs from frozen question")
    if q["family"] == "F4":
        model = segment.get("model", {})
        expected_months = monthly.distance(monthly.month(q["target_month"]), monthly.month(q["history_months"][-1]))
        if (type(model.get("horizon_months")) is not int or model["horizon_months"] != expected_months
                or "target_week" in model or "horizon_weeks" in model):
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="F4 horizon differs from its frozen history")
    if q["family"] == "F6":
        model = segment.get("model", {})
        h = model.get("horizon_months")
        if (type(h) is not int or not 1 <= h <= monthly.SEASONAL_MONTHS
                or "target_week" in model or "horizon_weeks" in model):
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="monthly model horizon is invalid")
        named = segment.get("role") == "forecast" and entrant_author(segment) == monthly_change.MODEL
        if "submission" not in segment and (model.get("version") != (monthly_change.VERSION if named else monthly.VERSION)
                or monthly.distance(monthly.month(q["target_month"]), monthly.month(model.get("anchor_month"))) != h):
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="monthly model version or calendar horizon differs")
    baseline = body["baseline"]
    if segment.get("role") == "forecast":
        valid = (set(baseline.get("registrations") or {}) == set(q["baselines"])
                 and baseline.get("kind") == q["primary_baseline"]
                 and baseline.get("primary") == q["primary_baseline"])
    else:
        valid = (segment.get("role") == "baseline" and baseline.get("role") == "companion"
                 and baseline.get("kind") in q["baselines"]
                 and baseline.get("primary") == (baseline.get("kind") == q["primary_baseline"]))
    if not valid:
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="companions differ from the frozen baseline set")


def cmd_count(a):
    """Counted `Forecast`-class public entries by family and lead class, from the admission envelopes."""
    L = ff.Ledger(a.ledger)
    with ff.registration_lock(L, exclusive=False):
        entries = L.entries()
        sets = frozen_questions.QuestionSets(L, a.questions)
    fa = {}  # the earliest recorded first availability per question binds (§52.4, INV-RET-06)
    for r in ff.read_jsonl(L.p("first_availability.jsonl")):
        q0 = fa.get(r["question"])
        if q0 is None or ff.epoch(r["first_availability_utc"]) < ff.epoch(q0["first_availability_utc"]):
            fa[r["question"]] = r
    rows, by = [], {}
    release_cache, read_at = {}, ff.iso(ff.now())
    regs, envelopes = {}, {}
    grants, terms = run_inputs(a.ledger)
    oracle_checked = False
    for e in entries:
        rid = e["id"]
        data = ff.read_bytes(L.body_path(rid))
        if ff.commitment_id(data) != rid:
            raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="registered body differs from its commitment")
        regs[rid] = json.loads(data)
        path = L.envelope_path(rid)
        if os.path.exists(path):
            if not oracle_checked:
                ff.require_pinned_oracle(L.format())
                oracle_checked = True
            envelopes[rid] = scoring_admission(L, rid)
        else:
            envelopes[rid] = None
    for rid, body in regs.items():
        seg = body.get("segment", {})
        env = envelopes[rid]
        fam = seg.get("family")
        why = []
        if fam not in FAMILIES:
            e = eligibility({"qid": seg.get("question"), "family": fam}, grants, terms)
        else:
            q = sets.resolve(seg.get("questions"), seg.get("question"))
            e = eligibility(q, grants, terms)
            if q.get("input_format") == epa.FORMAT:
                observed = first_observed(q, L, getattr(a, "store", INPUT_STORE), ff.epoch(read_at))
                if observed is not None:
                    earliest = observed[1]["utc"]
                    old = fa.get(q["qid"])
                    if old is None or ff.epoch(earliest) < ff.epoch(old["first_availability_utc"]):
                        fa[q["qid"]] = {"question": q["qid"], "first_availability_utc": earliest}
            official = first_release(q, L, getattr(a, "store", INPUT_STORE), read_at, "RecordedBySystem", release_cache)
            if official is not None:
                earliest = official[1]["availability"]["earliest"]
                old = fa.get(q["qid"])
                if old is None or ff.epoch(earliest) < ff.epoch(old["first_availability_utc"]):
                    fa[q["qid"]] = {"question": q["qid"], "first_availability_utc": earliest}
            try:
                verify_question_binding(body, q)
            except ff.Refused as exc:
                why.append(f"{exc.code} {exc.name}: registered target differs from frozen question")
        counted = bool(env and env.get("counted"))
        if not env:
            why.append("not admitted")
        elif not env["counted"]:
            why.append(f"not counted: {env['verdict']}")
        lead = env["lead"] if env else None
        if lead != "Forecast":
            why.append(f"lead class {lead}")
        if seg.get("role") != "forecast":
            why.append("a companion baseline, not an entrant forecast")
        if e["lane"] != "public":
            why.append(f"eligibility lane {e['lane']} ({e['status']})")
        if seg.get("role") == "forecast":
            reason = companion_exclusion(body, regs, envelopes, fa.get(seg.get("question")))
            if reason:
                why.append(reason)
        if env and seg.get("question") in fa and ff.epoch(env["proven_commit_time"]) >= \
                ff.epoch(fa[seg["question"]]["first_availability_utc"]):
            why.append("510 lookahead_violation (registration): at or after the observed first availability")
        ok = counted and not why
        rows.append({"id": rid, "question": seg.get("question"), "family": fam, "role": seg.get("role"),
                     "visibility": body["visibility"], "lead": lead, "counted": ok,
                     "author": body["author"]["id"], "abstain": body["dist"]["kind"] == "abstain", "why": why})
        if ok:
            k = (fam, lead)
            by[k] = by.get(k, 0) + 1
    total = sum(by.values())
    fams = sorted({f for f, _ in by})
    report = {"counted_total": total, "distinct_public_families": len(fams), "families": fams,
              "by_family_and_lead": [{"family": f, "lead": lc, "n": n} for (f, lc), n in sorted(by.items())],
              "abstentions": {}, "registrations": rows,
              "target": ">= 10 counted Forecast-class public registrations across >= 3 families",
              "meets_target": total >= 10 and len(fams) >= 3}
    for r in rows:
        if r["role"] == "forecast":
            report["abstentions"].setdefault(r["author"], 0)
            report["abstentions"][r["author"]] += int(r["abstain"])
    return report


def completed_grid(body):
    """Validate the registered WK0 completion before using its quantiles."""
    dist = body["dist"]
    if (body["rule"] != {"name": "CRPS"} or body["contract"] != CONTRACT
            or dist.get("kind") != "quantiles" or dist.get("levels") != LEVELS):
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="expected the registered WK0 CRPS completion")
    ff.check_dist(dist)
    values = [Fraction(v) for v in dist["values"]]
    if values[0] < 0:
        raise ff.Refused(213, "predictive_representation_malformed", 3, detail="quantile below registered support")
    if body.get("segment", {}).get("family") == "F4" and values[-1] > 1:
        raise ff.Refused(213, "predictive_representation_malformed", 3, detail="F4 share exceeds one")
    return [Fraction(p) for p in LEVELS], values


def grid_crps(levels, values, outcome):
    """Integrate the completed CDF, including atoms at its two endpoints."""
    y = Fraction(outcome)
    total = max(values[0] - y, y - values[-1], Fraction(0))
    for lo, hi, p, q in zip(values, values[1:], levels, levels[1:]):
        if lo == hi:
            continue
        # The CDF is linear from p to q. Integrate F² below y and (1-F)² above y.
        split = min(hi, max(lo, y))
        mid = p + (q - p) * (split - lo) / (hi - lo)
        total += (split - lo) * (p * p + p * mid + mid * mid) / 3
        a, b = 1 - mid, 1 - q
        total += (hi - split) * (a * a + a * b + b * b) / 3
    return total


def completed_grid_crps(body, outcome):
    return grid_crps(*completed_grid(body), outcome)


def first_epa_observed(q, ledger, store, as_of, edition=None):
    """First numeric target in the effective EPA edition visible at each actual fetch, or in the captures of one edition only.

    A later backfill of an older edition cannot displace a newer edition already
    observed. Edition labels select source precedence, never publication times.
    """
    validate_epa_question(q)
    whole = int(as_of)
    fraction = Decimal(str(as_of)) - whole
    cutoff = dt.datetime.fromtimestamp(whole, dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
    cutoff += (format(fraction, "f")[1:] if fraction else "") + "Z"
    frontier = {}
    previous = None
    target = monthly.month(q["target_month"])
    for instant, group in sorted(epa.visible_captures(ledger.root, cutoff).items()):
        group = [row for row in group if edition in (None, row["edition"])]
        if not group:
            continue
        frontier[instant] = group
        selected = epa.select_capture(frontier)
        identity = ff.canonical(selected)
        if identity == previous:
            continue
        previous = identity
        loc = selected[0]
        # Verify the entire tie together; one inconsistent retained catalogue
        # or CSV cannot be hidden behind the first receipt in the group.
        epa.verified_capture(selected, store)
        data = load_input(loc["blake3"], store)
        series = epa_series(dict(q, inputs=[loc]), data, store, complete=False)
        hits = [value for period, value in series if period == target]
        if not hits:
            continue
        if len(hits) != 1 or not hits[0].is_finite() or hits[0] < 0:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="ambiguous or invalid RIN observation")
        if input_instant(loc["utc"], "utc") < input_instant(q["horizon"]["end"], "horizon.end"):
            raise ff.Refused(510, "lookahead_violation", 3, detail="RIN target appears before its reporting month ends")
        return hits[0], dict(loc)
    return None


def first_observed(q, ledger, store, as_of):
    """Earliest completed archive fetch containing the numeric target by the replay instant."""
    if q.get("input_format") == imports.FORMAT:
        return imports.first_edition(q, ledger, store, as_of)
    if q.get("input_format") == epa.FORMAT:
        return first_epa_observed(q, ledger, store, as_of)
    if q.get("input_format") in (wpsr_inputs.FORMAT, workbook.FORMAT):
        # Neither is an outcome receipt: a WPSR outcome is the current week of a release that first_release verifies.
        return None
    target = dt.date.fromisoformat(q["target_week"])
    url = q["input_urls"][0]
    candidates = {}
    for loc in eia.read_receipts(ledger.p("inputs.jsonl")):
        if loc.get("artifact_kind") == wpsr_inputs.ARTIFACT_KIND or loc.get("format") == wpsr_inputs.FORMAT:
            continue
        if loc.get("url") == url and loc.get("time_basis") == "response_complete":
            if q.get("source_id") == cer.SOURCE and loc.get("format") != q.get("input_format"):
                continue
            instant = input_instant(loc.get("utc"), "utc")
            if instant <= as_of:
                candidates.setdefault(instant, []).append(loc)
    for instant, group in sorted(candidates.items()):
        loc = group[0]
        if any(row.get("source_id") != q["source_id"] or row.get("http_status") != 200 for row in group):
            raise ff.Refused(902, "input_schema_unsupported", 5, url=url, detail="unverified resolver fetch")
        fields = ("blake3", "bytes")
        if q.get("input_format") == cer.FORMAT:
            fields += ("format", "parser", "availability_basis", "payload_kind", "time_basis", "http_status",
                       "dictionary", "rows", "source_policy")
        if any(any(row.get(key) != loc.get(key) for key in fields) for row in group):
            raise ff.Refused(505, "digest_mismatch", 8, url=url, utc=loc["utc"], detail="conflicting fetch records")
        verify_source_format(q, loc)
        data = load_input(loc.get("blake3"), store)
        if len(data) != loc.get("bytes"):
            raise ff.Refused(505, "digest_mismatch", 8, digest=loc["blake3"], detail="resolver archive length differs")
        try:
            if q.get("input_format") == cer.FORMAT:
                series = cer_series(dict(q, inputs=[loc]), data, store, complete=False)
            else:
                series = parse_source(q, data)
        except (ValueError, ArithmeticError, KeyError) as exc:
            raise ff.Refused(902, "input_schema_unsupported", 5, url=url, detail="malformed resolver series") from exc
        if not series:
            if q.get("input_format") == cer.FORMAT:
                continue  # A verified region whose values are all missing has no numeric outcome yet.
            raise ff.Refused(902, "input_schema_unsupported", 5, url=url, detail="empty or unrecognized resolver series")
        hits = [value for date, value in series if date == target]
        if not hits:
            continue
        if len(hits) != 1 or not hits[0].is_finite() or hits[0] < 0:
            raise ff.Refused(902, "input_schema_unsupported", 5, url=url, detail="ambiguous or invalid target observation")
        if instant < input_instant(q["horizon"]["end"], "horizon.end"):
            raise ff.Refused(510, "lookahead_violation", 3, url=url, detail="target appears before the observed period ends")
        evidence = (dict(loc) if q.get("input_format") == cer.FORMAT else
                    {k: loc[k] for k in ("source_id", "url", "blake3", "bytes", "utc", "time_basis")})
        return hits[0], evidence
    return None


def first_release(q, ledger, store, as_of, mode, cache=None):
    """Resolve only the current-week field of a verified, dated publisher WPSR edition.

    The source adapter verifies page-to-payload identity and the publisher's archive
    and correction policy. This is publisher evidence, not cryptographic proof of
    first publication. Visibility and prerelease admission use opposite ends of its
    conservative availability interval.
    """
    if (q.get("source_id") != "SRC:EIA-03" or q.get("family") not in ("F1", "F2")
            or q.get("vintage_rule") != "FirstRelease" or not isinstance(q.get("target_week"), str)):
        return None
    key = (q["target_week"], q["series"], as_of, mode)
    if cache is None:
        cache = {}
    if key not in cache:
        if "verified_bundles" not in cache:
            cache["verified_bundles"] = wpsr.releases(ledger.root, store)
        cache[key] = wpsr.select_verified(cache["verified_bundles"], q["target_week"], as_of, mode, series=q["series"])
    edition = cache[key]
    if edition is None:
        return None
    if (edition.get("source_id") != q["source_id"] or edition.get("target_week") != q["target_week"]
            or edition.get("payload_kind") != "ObservedPayload"
            or edition.get("provenance") not in (wpsr.PROVENANCE, wpsr_host.PROVENANCE)
            or edition.get("binding_verified") is not True):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="WPSR edition does not establish the frozen first-release target")
    hits = [row for row in edition["rows"] if row["series"] == q["series"]]
    if not hits:
        return None  # The source parser has not admitted this particular series.
    if len(hits) != 1:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="ambiguous first-release series")
    row = hits[0]
    kind = "ReportedPercent" if q["family"] == "F1" else "PeriodEndStock"
    if (row["period"] != q["target_week"] or row["unit"] != q["unit"] or row["region"] != q["region"]
            or row["observation_kind"] != kind):
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="first-release field differs from frozen question")
    try:
        value = Decimal(row["value"])
        availability = edition["availability"]
        earliest = input_instant(availability["earliest"], "availability.earliest")
        latest = input_instant(availability["latest"], "availability.latest")
        captured = input_instant(edition["captured_utc"], "captured_utc")
        visible = latest if mode == "PubliclyAvailableAtTime" else captured
        if (mode not in RELEASE_MODES or availability["basis"] != "ReleaseCalendar" or earliest > latest
                or not value.is_finite() or value < 0):
            raise ValueError("invalid first-release observation")
    except (KeyError, TypeError, ValueError, ArithmeticError) as exc:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="invalid first-release observation") from exc
    if visible > input_instant(as_of, "as_of") or earliest < input_instant(q["horizon"]["end"], "horizon.end"):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                         detail="first-release evidence is outside the scoring information set")
    locator = {"source_id": edition["source_id"], **edition["bundle"], "utc": edition["captured_utc"],
               "release_label": edition["release_label"], "release_date": edition["release_date"],
               "availability": availability, "payload_kind": edition["payload_kind"],
               "provenance": edition["provenance"], "selection_mode": mode,
               "table": row["table"], "published_value": row["published_value"],
               "published_unit": row["published_unit"]}
    return value, locator


def scoring_admission(ledger, rid):
    if not os.path.exists(ledger.envelope_path(rid)):
        raise ff.Refused(213, "scoring_contract_missing", 3, id=rid, detail="registration has not been admitted")
    stored = json.loads(ff.read_bytes(ledger.envelope_path(rid)))
    env, _ = ff.compute_admission(ledger, rid, "origin", "main")
    fields = ("commitment_id", "lead", "proven_commit_time", "counted", "timestamp_policy", "commit_hash", "cutoff")
    if any(stored.get(k) != env[k] for k in fields) or any(not r["agree"] for r in env["receipts"]):
        raise ff.Refused(505, "digest_mismatch", 8, id=rid, detail="admission differs from archived evidence")
    return env


def decimal_text(fraction):
    return str(Decimal(fraction.numerator) / Decimal(fraction.denominator))


class ObservedRun:
    """Shared frozen questions, archive cutoff and verified bodies for one descriptive readout."""

    def __init__(self, a):
        now = ff.iso(ff.now())
        self.as_of = a.as_of or now
        self.release_mode = getattr(a, "release_mode", None) or "RecordedBySystem"
        if self.release_mode not in RELEASE_MODES:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="unknown release selection mode")
        self.instant = input_instant(self.as_of, "as_of")
        if self.instant > ff.epoch(now):
            raise ff.Refused(510, "lookahead_violation", 3, detail="observation replay instant is in the future")
        self.ledger = ff.Ledger(a.ledger)
        with ff.registration_lock(self.ledger, exclusive=False):
            self.entries = {entry["id"]: entry for entry in self.ledger.entries()}
            self.question_sets = frozen_questions.QuestionSets(self.ledger, a.questions)
        self.store = a.store
        self.grants, self.terms = run_inputs(a.ledger)
        self.first_available = {}
        for row in ff.read_jsonl(self.ledger.p("first_availability.jsonl")):
            qid = row["question"]
            t = input_instant(row["first_availability_utc"], "first_availability_utc")
            self.first_available[qid] = min(t, self.first_available.get(qid, t))
        self.bodies = {}
        self.observations = {}
        self.releases = {}
        self.admissions = {}
        self.model_inputs = {}

    def body(self, rid):
        if not isinstance(rid, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", rid):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="expected a BLAKE3 registration id")
        if rid not in self.entries:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, id=rid, detail="unknown registration")
        if rid in self.bodies:
            return self.bodies[rid]
        raw = ff.read_bytes(self.ledger.body_path(rid))
        if ff.commitment_id(raw) != rid:
            raise ff.Refused(505, "digest_mismatch", 8, id=rid)
        self.bodies[rid] = json.loads(raw)
        return self.bodies[rid]

    def admission(self, rid, cutoff):
        if not self.admissions:
            ff.require_pinned_oracle(self.ledger.format())
        if rid not in self.admissions:
            self.admissions[rid] = scoring_admission(self.ledger, rid)
        env = self.admissions[rid]
        if ff.epoch(env["proven_commit_time"]) > self.instant:
            raise ff.Refused(510, "lookahead_violation", 3, id=rid, subcase="registration",
                             detail="registration was not proven by the scoring snapshot")
        if ff.epoch(env["proven_commit_time"]) >= min(cutoff, ff.epoch(env["cutoff"])):
            raise ff.Refused(510, "lookahead_violation", 3, id=rid, subcase="registration")
        if not env["counted"]:
            raise ff.Refused(213, "scoring_contract_missing", 3, id=rid, detail="requires a counted admission")
        return env

    def score(self, registration, verify_pending=True):
        body = self.body(registration)
        if ff.epoch(body["recorded"]) > self.instant:
            raise ff.Refused(510, "lookahead_violation", 3, id=registration, subcase="registration",
                             detail="registration was recorded after the scoring snapshot")
        seg = body["segment"]
        if seg.get("role") != "forecast" or seg.get("family") not in SCORABLE_FAMILIES:
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="select a WK0 F1, F2, F3, F4 or F6 entrant registration")
        q = self.question_sets.resolve(seg.get("questions"), seg["question"])
        verify_question_binding(body, q)
        if (body["visibility"] != "Public" or q["visibility"] != "Public"
                or q["family"] != seg["family"] or q["series"] != body["target_series"]["series"]
                or q["source_id"] != body["resolution"]["source_id"] or q["region"] != body["quantity"]["region"]
                or q["unit"] != body["quantity"]["unit"] or q[target_field(q)] != seg["model"][target_field(q)]
                or q["horizon"] != body["quantity"]["horizon"] or q["release_due"] != body["release_due"]
                or q["vintage_rule"] != "FirstRelease" or body["resolution"]["vintage_rule"] != {"kind": "FirstRelease"}
                or body["resolution"]["release"] != q["release"]
                or not input_binding_matches(q, seg["inputs"])):
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="registered target differs from frozen question")
        lane = eligibility(q, self.grants, self.terms)
        if lane["status"] != "eligible" or (lane["lane"] != "public" and q["family"] != "F4"):
            raise ff.Refused(lane["code"] or 513, lane["name"] or "publication_guard_refused", lane["exit"] or 7,
                             detail=lane["reasons"])
        require_analyze(q["source_id"], self.grants, self.terms)
        if q.get("input_format") in (wpsr_inputs.FORMAT, *NATIVE_FORMATS):
            verify_input_vintage(dict(q, inputs=seg["inputs"]), self.ledger.root, self.store, self.model_inputs)
        qid = q["qid"]
        if qid not in self.observations:
            seen = first_observed(q, self.ledger, self.store, self.instant)
            # Whatever this archive saw first ends the time for forecasts. The question about EPA asks for the first count, and only the
            # edition named after the month holds that: a later one, fetched first, has corrected it already.
            self.observations[qid] = seen, (first_epa_observed(q, self.ledger, self.store, self.instant, q["target_month"])
                                            if seen and q.get("input_format") == epa.FORMAT else seen)
        seen, descriptive = self.observations[qid]
        official = first_release(q, self.ledger, self.store, self.as_of, self.release_mode, self.releases)
        observed = official or (descriptive if self.release_mode == "RecordedBySystem" else None)
        pending = "PendingFirstReleaseEvidence" if self.release_mode == "PubliclyAvailableAtTime" else "PendingObservation"
        unresolved = observed is not None and observed[0] is None
        if unresolved:
            observed = None
            pending = "UnresolvedFirstObservedShare"
        report = {"registration": registration, "question": qid, "questions_digest": seg["questions"],
                  "series": q["series"], "as_of": self.as_of, "release_mode": self.release_mode,
                  "unit": q["unit"], target_field(q): q[target_field(q)],
                  "official_resolution": "FirstRelease" if official else "PendingFirstReleaseEvidence",
                  "qualification_asserted": False}
        if q.get("input_format") == wpsr_inputs.FORMAT:
            report["input_manifest"] = q["input_manifest"]
        if official is not None:
            report.update(outcome_basis=official[1]["provenance"], archive=official[1])
        elif observed is not None or unresolved:
            report.update(outcome_basis="FirstObserved", archive=descriptive[1])
        if observed is None and not verify_pending and not os.path.exists(self.ledger.envelope_path(registration)):
            return dict(report, status=pending), {}
        cutoff = input_instant(q["release_due"], "release_due")
        if seen is not None:
            cutoff = min(cutoff, input_instant(seen[1]["utc"], "utc"))
        if official is not None:
            cutoff = min(cutoff, input_instant(official[1]["availability"]["earliest"], "availability.earliest"))
        cutoff = min(cutoff, self.first_available.get(qid, cutoff))
        env = self.admission(registration, cutoff)
        report["lead"] = env["lead"]
        report["lead_hours"] = decimal_text(Fraction(ff.epoch(q["horizon"]["start"])
                                                     - ff.epoch(env["proven_commit_time"])) / 3600)
        if body["dist"]["kind"] == "abstain":
            return dict(report, status="Abstained"), {}
        companions = body["baseline"].get("registrations") or {}
        if (set(companions) != set(q["baselines"]) or body["baseline"].get("primary") != q["primary_baseline"]):
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="companions differ from the frozen baseline set")
        regs = {rid: self.body(rid) for rid in companions.values()}
        envs = {rid: self.admission(rid, cutoff) for rid in regs}
        why = companion_exclusion(body, regs, envs, None, lead=env["lead"])
        if why:
            raise ff.Refused(213, "scoring_contract_missing", 3, detail=why)
        if observed is None:
            return dict(report, status=pending), {}

        value, locator = observed
        levels, values = completed_grid(body)
        loss = grid_crps(levels, values, value)
        intervals, lo, hi, pit = calibration.diagnostics(levels, values, Fraction(value), q)
        report.update({horizon_field(q["family"]): seg["model"][horizon_field(q["family"])],
                       "score_version": body["contract"]["score_version"], "central_interval_contains": intervals})
        report["pit"] = {"left_cdf": decimal_text(lo), "right_cdf": decimal_text(hi),
                         "value": decimal_text(pit) if pit is not None else None,
                         "decile": min(9, int(pit * 10)) if pit is not None else None,
                         "method": ("continuous" if lo == hi else
                                    "registered_seed" if pit is not None else "pending_registered_seed")}
        paired = []
        losses = {}
        for method, rid in sorted(companions.items()):
            base = completed_grid_crps(regs[rid], value)
            losses[method] = (loss, base)
            paired.append({"method": method, "registration": rid, "primary": method == body["baseline"]["primary"],
                           "crps": decimal_text(base), "entrant_minus_baseline": decimal_text(loss - base)})
        return (dict(report, status="DescriptiveFirstRelease" if official else "DescriptiveFirstObserved",
                     outcome_basis=official[1]["provenance"] if official else "FirstObserved",
                     observed=str(value), archive=locator,
                     matched_questions=1, crps=decimal_text(loss), companions=paired), losses)


def cmd_score_observed(a):
    report, _ = ObservedRun(a).score(a.registration, verify_pending=False)
    return report


def cmd_submit(a):
    """Bind an entrant distribution to a verified common question before ledger registration."""
    if not a.submission:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="submit requires --submission")
    try:
        submitted = json.loads(ff.read_bytes(a.submission))
    except (ValueError, UnicodeError) as exc:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="submission must be a JSON object") from exc
    digest = submissions.validate(submitted)
    reserved = {row["id"] for row in [ENTRANT, weekly_change.MODEL, monthly_change.MODEL, *BASELINE_AUTHOR.values(), monthly.ENTRANT, monthly.BASELINE, imports.MODEL]}
    if submitted["author"]["id"] in reserved:
        raise ff.Refused(902, "author_not_role", 5, detail="select an entrant id distinct from built-in model ids")
    run = ObservedRun(argparse.Namespace(**dict(vars(a), as_of=None)))
    template = run.body(submitted["template"])
    if template["author"] != entrant_author(template["segment"]) or "submission" in template["segment"]:
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="template must be an admitted WK0 model forecast")
    template_report, _ = run.score(submitted["template"])
    if template_report["status"] not in ("PendingObservation", "DescriptiveFirstObserved", "DescriptiveFirstRelease"):
        raise ff.Refused(213, "scoring_contract_missing", 3, detail="template must have verified companions")
    proof = cmd_verify_prereg(a)
    if template["segment"]["preregistration"] != proof["blake3"]:
        raise ff.Refused(505, "digest_mismatch", 8, detail="template differs from the verified preregistration")
    body = submissions.draft(submitted, template)
    if body["dist"]["kind"] != "abstain":
        completed_grid(body)
    q = dict(run.question_sets.resolve(body["segment"]["questions"], body["segment"]["question"]),
             inputs=body["segment"]["inputs"])
    verify_input_vintage(q, a.ledger, a.store)
    for locator in q["inputs"]:
        require_analyze(locator["source_id"], run.grants, run.terms)
        if (len(load_input(locator["blake3"], a.store)) != locator["bytes"]
                or input_instant(locator["utc"], "input.utc") > ff.epoch(template["recorded"])):
            raise ff.Refused(505, "digest_mismatch", 8, detail="template input context differs from archived evidence")
    ledger = run.ledger
    with ff.registration_lock(ledger, exclusive=True):
        retained = frozen_questions.QuestionSets(ledger, a.questions)
        if retained.resolve(body["segment"]["questions"], q["qid"]) != run.question_sets.resolve(
                body["segment"]["questions"], q["qid"]):
            raise ff.Refused(505, "digest_mismatch", 8, detail="submission question changed during validation")
        if ff.commitment_id(ff.read_bytes(ledger.body_path(submitted["template"]))) != submitted["template"]:
            raise ff.Refused(505, "digest_mismatch", 8, detail="submission template changed during validation")
        for entry in ledger.entries():
            raw = ff.read_bytes(ledger.body_path(entry["id"]))
            original = json.loads(raw)
            if original.get("segment", {}).get("submission", {}).get("digest") != digest:
                continue
            if ff.commitment_id(raw) != entry["id"]:
                raise ff.Refused(505, "digest_mismatch", 8, id=entry["id"])
            submissions.verify(original, template)
            return {"status": "Registered", "id": entry["id"], "seq": entry["seq"],
                    "submission": digest, "resumed": True}
        if q.get("input_format") in (wpsr_inputs.FORMAT, *NATIVE_FORMATS):
            # Captures publish under this same lock. A newly discovered conflict
            # must be seen at admission, even if template validation just passed.
            verify_input_vintage(q, a.ledger, a.store)
        earlier = [row["first_availability_utc"]
                   for row in ff.read_jsonl(ledger.p("first_availability.jsonl")) if row["question"] == q["qid"]]
        checked_at = ff.iso(ff.now())
        observed = first_observed(q, ledger, a.store, ff.epoch(checked_at))
        if observed is not None:
            earlier.append(observed[1]["utc"])
        # Capture and submit share this lock. Re-read release evidence with a
        # fresh cache: the template readout may predate a newly published edition.
        official = first_release(q, ledger, a.store, checked_at, "RecordedBySystem")
        if official is not None:
            earlier.append(official[1]["availability"]["earliest"])
        if "first_availability" in body:
            earlier.append(body["first_availability"])
        if earlier:
            body["first_availability"] = min(earlier, key=ff.epoch)
        instant = ff.epoch(ff.iso(ff.now()))
        if instant >= ff.cutoff_of(body):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="registration",
                             detail="the submission cutoff has passed")
        lead = "Forecast" if instant < ff.epoch(q["horizon"]["start"]) else "Nowcast"
        if lead != template_report["lead"]:
            raise ff.Refused(213, "scoring_contract_missing", 3, detail="choose a template with this submission's lead class")
        record = ff.append_registration(ledger, body)
    return dict(record, status="Registered", submission=digest, resumed=False)


def cmd_scorecard_observed(a, compared_authors=None):
    """Per-entrant, per-baseline descriptive comparisons on unique matched questions in like strata."""
    run = ObservedRun(a)
    rows = []
    groups = {}
    counts = {}
    by_author = {}
    offers = {}
    submissions_by_author = {}
    excluded_companions = set()
    for rid in run.entries:
        body = run.body(rid)
        seg = body.get("segment", {})
        if (body["visibility"] != "Public" or seg.get("role") != "forecast"
                or seg.get("family") not in SCORABLE_FAMILIES):
            continue
        # Future bodies cannot create participants, questions, or exclusions in a historical scorecard.
        if ff.epoch(body["recorded"]) > run.instant:
            continue
        run.question_sets.resolve(seg.get("questions"), seg["question"])
        try:
            row, losses = run.score(rid)
        except ff.Refused as exc:
            # Keep ineligible submissions in the denominator. Archive, integrity and rights errors stop the readout.
            if exc.code != 213 and not (exc.code == 510 and exc.kw.get("subcase") == "registration"):
                raise
            row = {"registration": rid, "question": seg["question"], "status": "Excluded", "reason": exc.record()}
            losses = {}
        row.update(author=body["author"], family=seg["family"], questions_digest=seg["questions"],
                   release_mode=run.release_mode)
        rows.append(row)
        status = row["status"]
        counts[status] = counts.get(status, 0) + 1
        author_counts = by_author.setdefault((body["author"]["kind"], body["author"]["id"]), {})
        author_counts[status] = author_counts.get(status, 0) + 1
        author = (body["author"]["kind"], body["author"]["id"])
        if status == "Excluded":
            # Only attribute an ineligible attempt to a slot if its body actually names that
            # question's verified primary companion. All exclusions remain in the registration audit.
            baseline = body["baseline"]
            registered = baseline.get("registrations")
            if isinstance(registered, dict) and isinstance(baseline.get("primary"), str):
                companion = registered.get(baseline["primary"])
                if isinstance(companion, str):
                    excluded_companions.add((author, row["question"], companion))
        else:
            primary = body["baseline"]["primary"]
            stratum = (seg["family"], row["lead"], seg["region"], seg["model"][horizon_field(seg["family"])],
                       row["unit"], body["contract"]["score_version"], primary,
                       row.get("outcome_basis", "Pending"))
            slot = (stratum, row["question"])
            companion = body["baseline"]["registrations"][primary]
            pair = losses.get(primary)
            submissions_by_author.setdefault((author, slot), []).append((status, companion, pair))
            # External submissions use a numeric, admitted built-in template with verified companions.
            # Other authors' participation never changes this cohort.
            if body["author"] == entrant_author(seg) and "submission" not in seg and status != "Abstained":
                offers.setdefault(slot, {})[companion] = pair[1] if pair else None
        for method, pair in losses.items():
            key = (body["author"]["kind"], body["author"]["id"], seg["family"], row["lead"],
                   seg["model"][horizon_field(seg["family"])], row["unit"], method, body["contract"]["score_version"],
                   row["outcome_basis"])
            groups.setdefault(key, {}).setdefault(row["question"], []).append(pair)

    if compared_authors:
        for author in compared_authors:
            if author not in by_author:
                raise ff.Refused(506, "input_missing_or_unreadable", 5, author=dict(zip(("kind", "id"), author)),
                                 detail="author has no public forecast registration by this snapshot")
        return {"as_of": run.as_of, "release_mode": run.release_mode, "qualification_asserted": False,
                "candidate": dict(zip(("kind", "id"), compared_authors[0])),
                "reference": dict(zip(("kind", "id"), compared_authors[1])),
                "cohort": "admitted_public_wk0_templates",
                "strata": compare_entrants(compared_authors, offers, submissions_by_author, excluded_companions, rows)}

    summaries = []
    for key, questions in sorted(groups.items()):
        kind, author, family, lead, horizon, unit, method, version, outcome_basis = key
        # Multiple admitted submissions for the same question have no frozen selection rule.
        # Preserve them in registrations, but never let them overweight that question in the comparison.
        pairs = [values[0] for values in questions.values() if len(values) == 1]
        n = len(pairs)
        entrant = sum(pair[0] for pair in pairs)
        baseline = sum(pair[1] for pair in pairs)
        summaries.append({"author": {"kind": kind, "id": author}, "family": family, "lead": lead,
                          horizon_field(family): horizon, "unit": unit, "baseline": method, "score_version": version,
                          "outcome_basis": outcome_basis,
                          "matched_questions": n, "ambiguous_questions": sorted(q for q, v in questions.items() if len(v) > 1),
                          "mean_crps": decimal_text(entrant / n) if n else None,
                          "mean_baseline_crps": decimal_text(baseline / n) if n else None,
                          "mean_entrant_minus_baseline": decimal_text((entrant - baseline) / n) if n else None})
    resolved = sum(row.get("official_resolution") == "FirstRelease" for row in rows)
    resolution = ("FirstRelease" if rows and resolved == len(rows) else
                  "MixedFirstReleaseEvidence" if resolved else "PendingFirstReleaseEvidence")
    return {"as_of": run.as_of, "release_mode": run.release_mode,
            "official_resolution": resolution, "qualification_asserted": False,
            "question_sets": [doc for doc in run.question_sets.documents()
                              if doc["digest"] in {row["questions_digest"] for row in rows}],
            "registrations_considered": len(rows), "by_status": counts,
            "by_author": [{"author": {"kind": kind, "id": name}, "registrations_considered": sum(statuses.values()),
                           "by_status": statuses} for (kind, name), statuses in sorted(by_author.items())],
            "registrations": rows, "comparisons": summaries, "descriptive_calibration": calibration.summarize(rows),
            "common_question_comparisons": common_question_comparisons(by_author, offers, submissions_by_author,
                                                                    excluded_companions)}


def slot_fill(author, slot, baselines, submissions_by_author, excluded_companions):
    """Resolve one author's contribution to an observed template; ambiguity never selects a winner."""
    fills = submissions_by_author.get((author, slot), [])
    if len(fills) > 1 or len(baselines) != 1:
        return "ambiguous", None
    companion, baseline = next(iter(baselines.items()))
    if not fills:
        excluded = (author, slot[1], companion) in excluded_companions
        return ("excluded_only" if excluded else "missing"), baseline
    status, named_companion, pair = fills[0]
    if named_companion != companion:
        return "ambiguous", None
    if status == "Abstained":
        return "abstained", baseline
    return "author_filled", pair[0]


def cmd_compare_entrants(a):
    authors = []
    for label in a.authors or ():
        kind, _, ident = label.partition(":")
        ff.check_author({"kind": kind, "id": ident})
        authors.append((kind, ident))
    if len(set(authors)) != 2:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="compare-entrants requires two distinct --authors")
    return cmd_scorecard_observed(a, authors)


def paired_summary(by_quarter, ambiguous=0):
    """Question-weighted paired CRPS, retaining all questions in each target quarter together."""
    n = sum(len(pairs) for pairs in by_quarter.values())
    totals = {quarter: (sum(a for a, _ in pairs), sum(b for _, b in pairs))
              for quarter, pairs in by_quarter.items()}
    left = sum(a for a, _ in totals.values())
    right = sum(b for _, b in totals.values())
    complete = n > 0 and not ambiguous
    quarters = []
    for quarter, (a, b) in sorted(totals.items()) if complete else ():
        count = len(by_quarter[quarter])
        quarters.append({"target_quarter": quarter, "questions": count, "mean_candidate_minus_reference":
                         decimal_text((a - b) / count), "mean_without_quarter":
                         decimal_text((left - right - a + b) / (n - count)) if n > count else None})
    return {"scorable_questions": n,
            "mean_candidate_crps": decimal_text(left / n) if complete else None,
            "mean_reference_crps": decimal_text(right / n) if complete else None,
            "mean_candidate_minus_reference": decimal_text((left - right) / n) if complete else None,
            "quarter_sensitivity": quarters}


def compare_entrants(authors, offers, submissions_by_author, excluded_companions, rows):
    """Join on the exact frozen question within like series, units, lead, horizon and outcome basis."""
    metadata = {row["question"]: (row["series"], target_field(row),
                                    monthly.month(row["target_month"]) if row.get("family") in ("F4", "F6")
                                    else dt.date.fromisoformat(row["target_week"]))
                for row in rows if "series" in row}
    strata = {}
    for slot, baselines in sorted(offers.items()):
        key, question = slot
        series, period_field, target = metadata[question]
        group = strata.setdefault((key, series), {"questions": [], "matched": {}, "completed": {},
                                                  "ambiguous": 0, "pending": 0})
        item = {"question": question, period_field: monthly.label(target) if period_field == "target_month" else target.isoformat()}
        group["questions"].append(item)
        if all(value is None for value in baselines.values()):
            group["pending"] += 1
            item["status"] = "Pending"
            continue
        (left_state, left), (right_state, right) = (
            slot_fill(author, slot, baselines, submissions_by_author, excluded_companions) for author in authors)
        item.update(candidate_fill=left_state, reference_fill=right_state)
        if left is None or right is None:
            group["ambiguous"] += 1
            item["status"] = "Ambiguous"
            continue
        item["status"] = "Observed"
        quarter = f"{target.year}-Q{(target.month - 1) // 3 + 1}"
        group["completed"].setdefault(quarter, []).append((left, right))
        if left_state == right_state == "author_filled":
            group["matched"].setdefault(quarter, []).append((left, right))
    out = []
    for (key, series), group in sorted(strata.items()):
        family, lead, region, horizon, unit, version, method, basis = key
        out.append({"family": family, "series": series, "lead": lead, "region": region, horizon_field(family): horizon,
                    "unit": unit, "score_version": version, "primary_baseline": method, "outcome_basis": basis,
                    "offered_questions": len(group["questions"]), "pending_questions": group["pending"],
                    "ambiguous_questions": group["ambiguous"], "questions": group["questions"],
                    "matched_author_fills": paired_summary(group["matched"]),
                    "baseline_completed": paired_summary(group["completed"], group["ambiguous"])})
    return out


def common_question_comparisons(authors, offers, submissions_by_author, excluded_companions):
    """Compare every visible participant on every verified, public WK0 template stratum.

    A missing or deliberately empty submission takes the pinned primary baseline on observed
    questions. Fill, abstention and ambiguity counts describe observed questions only. A conflict
    between registered fills or offered baselines has no frozen tie-breaker. Keep the question in
    coverage and withhold the full-cohort score.
    """
    strata = {}
    for (key, question), baselines in offers.items():
        strata.setdefault(key, {})[question] = baselines
    summaries = []
    for author in sorted(authors):
        for key, questions in sorted(strata.items()):
            family, lead, region, horizon, unit, version, method, outcome_basis = key
            counts = {"observed": 0, "pending": 0, "author_filled": 0, "baseline_filled": 0,
                      "missing": 0, "abstained": 0, "excluded_only": 0, "ambiguous": 0}
            entrant_total, baseline_total = Fraction(0), Fraction(0)
            for question, baselines in questions.items():
                if all(loss is None for loss in baselines.values()):
                    counts["pending"] += 1
                    continue
                counts["observed"] += 1
                state, loss = slot_fill(author, (key, question), baselines, submissions_by_author, excluded_companions)
                counts[state] += 1
                if loss is None:
                    continue
                if state != "author_filled":
                    counts["baseline_filled"] += 1
                baseline_total += next(iter(baselines.values()))
                entrant_total += loss

            n = counts["observed"]
            complete = n > 0 and counts["ambiguous"] == 0
            summaries.append({"author": {"kind": author[0], "id": author[1]}, "family": family, "lead": lead,
                              "region": region, horizon_field(family): horizon, "unit": unit, "score_version": version,
                              "primary_baseline": method, "outcome_basis": outcome_basis,
                              "offered_questions": len(questions), **counts,
                              "mean_completed_crps": decimal_text(entrant_total / n) if complete else None,
                              "mean_entrant_minus_baseline": decimal_text((entrant_total - baseline_total) / n)
                              if complete else None})
    return summaries


def cmd_evidence(a):
    """evidence/BD-015/forecast.jsonl (the `forecast` profile, one line per registration) and summary.json.

    Each line joins BD-014's report line (tokens, commit hash, resolution, envelope, file digests) with BD-015's
    family, visibility, role, lead, counted-with-reason, baseline ids, contract digest and frozen question."""
    L = ff.Ledger(a.ledger)
    count = cmd_count(a)
    rows = {r["id"]: r for r in count["registrations"]}
    os.makedirs(a.evidence_dir, exist_ok=True)
    report_path = os.path.join(a.evidence_dir, "report.jsonl")
    ff.cmd_report(argparse.Namespace(output=report_path), L)
    with open(report_path, encoding="utf-8") as fh:
        report = [json.loads(x) for x in fh if x.strip()]
    lines = []
    for r in report:
        rid = r["registration_id"]
        body = json.loads(ff.read_bytes(L.body_path(rid)))
        c = rows[rid]
        seg = body["segment"]
        lines.append(dict(r, **{
            "log_profile": "forecast", "bead": "BD-015",
            "family": c["family"], "visibility": c["visibility"], "role": c["role"], "question": c["question"],
            "author": body["author"], "calibration": body["calibration"],
            "counted_bd015": c["counted"], "exclusion_reasons": c["why"],
            "baseline": {"kind": body["baseline"]["kind"], "registrations": body["baseline"].get("registrations")},
            "contract_blake3": ff.b3(ff.canonical(body["contract"])), "rule": body["rule"]["name"],
            "resolution": {"source_id": body["resolution"]["source_id"], "release": body["resolution"]["release"],
                           "vintage_rule": body["resolution"]["vintage_rule"]["kind"]},
            "release_due": body["release_due"], "horizon": body["quantity"]["horizon"],
            "cutoff_source": seg.get("cutoff_source"), "preregistration": seg.get("preregistration"),
            "questions": seg.get("questions"), "score": None}))
    text = "".join(json.dumps(x, sort_keys=True, ensure_ascii=False) + "\n" for x in lines)
    with open(os.path.join(a.evidence_dir, "forecast.jsonl"), "w", encoding="utf-8") as fh:
        fh.write(text)
    summary = {k: count[k] for k in ("counted_total", "distinct_public_families", "families", "by_family_and_lead",
                                     "abstentions", "target", "meets_target")}
    summary.update(registrations=len(lines), baselines=sum(1 for x in lines if x["role"] == "baseline"),
                   forecasts=sum(1 for x in lines if x["role"] == "forecast"),
                   excluded=[{"id": x["registration_id"], "question": x["question"], "role": x["role"],
                              "reasons": x["exclusion_reasons"]} for x in lines if not x["counted_bd015"]],
                   scores_published=0, qualification_asserted=False,
                   forecast_jsonl_blake3=ff.b3(text.encode()))
    stext = json.dumps(summary, sort_keys=True, indent=1, ensure_ascii=False) + "\n"
    with open(os.path.join(a.evidence_dir, "summary.json"), "w", encoding="utf-8") as fh:
        fh.write(stext)
    return dict(summary, summary_blake3=ff.b3(stext.encode()), excluded=len(summary["excluded"]))


def cmd_fetch(a):
    with open(a.questions, encoding="utf-8") as fh:
        qs = json.load(fh)
    rows = []
    for src in qs["inputs"]:
        rows.append(fetch_input(src["url"], src["source_id"], a.store, os.path.join(a.ledger, "inputs.jsonl"), src.get("format")))
        time.sleep(1)
    return {"fetched": rows}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cmd", choices=["submit", "eligibility", "fetch", "terms", "prereg", "verify-prereg", "build", "register",
                                    "count", "evidence", "first-availability", "replay", "score-observed", "scorecard-observed",
                                    "record-observed", "score-history", "retain-questions", "compare-entrants"])
    ap.add_argument("--classify", action="store_true", help="terms: record the classification snapshot")
    ap.add_argument("--source", help="terms: this source's page only")
    ap.add_argument("--page", help="terms: take the page of --source from this file, saved with a browser as HTML only")
    ap.add_argument("--before-start", action="store_true", help="register: refuse each answer whose period has begun")
    ap.add_argument("--question", help="first-availability: the question id")
    ap.add_argument("--utc", help="first-availability: the instant the outcome was first available")
    ap.add_argument("--registration", help="score-observed: the entrant commitment id")
    ap.add_argument("--authors", nargs=2, metavar=("CANDIDATE", "REFERENCE"),
                    help="compare-entrants: two registered author identities in Kind:id form")
    ap.add_argument("--expected-head", help="score history: require this previously retained record in the chain")
    ap.add_argument("--submission", help="submit: JSON containing schema, template, author, model and dist")
    ap.add_argument("--as-of", help="observed scoring: UTC information cutoff (default: now); --release-mode selects recorded or published visibility")
    ap.add_argument("--release-mode", choices=RELEASE_MODES,
                    help="observed scoring: RecordedBySystem (default) or PubliclyAvailableAtTime; the latter requires verified release evidence")
    ap.add_argument("--source-url", help="first-availability: where the early release was observed")
    ap.add_argument("--evidence-dir", default=os.path.join(REPO, "evidence", "BD-015"))
    ap.add_argument("--ledger", default=LEDGER)
    ap.add_argument("--questions", help="active or legacy question document (default: <ledger>/questions.json)")
    ap.add_argument("--store", default=INPUT_STORE)
    ap.add_argument("--inputs-as-of", help="build: completed-fetch cutoff, or require the derived manifest's already-frozen cutoff; repeated questions retain their original build")
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--tsas", nargs="*", help="prereg: the TSAs to stamp with (default: DigiCert and FreeTSA)")
    ap.add_argument("--output")
    for f in ("--cores", "--mem-gb", "--wall-min"):
        ap.add_argument(f)
    a = ap.parse_args(argv)
    if a.questions is None:
        a.questions = os.path.join(a.ledger, "questions.json")
    try:
        if a.authors and a.cmd != "compare-entrants":
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--authors applies to compare-entrants")
        if a.page is not None and a.cmd != "terms":
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--page applies to terms")
        if a.submission and a.cmd != "submit":
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--submission applies to submit")
        if not (a.cores and a.mem_gb and a.wall_min):
            raise ff.Refused(919, "job_budget_undeclared", 2, hint="declare --cores, --mem-gb and --wall-min")
        if a.registration and a.cmd != "score-observed":
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--registration applies to score-observed")
        if a.expected_head and a.cmd not in ("record-observed", "score-history"):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--expected-head applies to score history")
        if a.as_of and a.cmd not in ("score-observed", "scorecard-observed", "record-observed", "compare-entrants"):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--as-of applies to observed scoring")
        if a.release_mode and a.cmd not in ("score-observed", "scorecard-observed", "record-observed", "compare-entrants"):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="--release-mode applies to observed scoring")
        if a.inputs_as_of is not None:
            if a.cmd != "build":
                raise ff.Refused(902, "input_schema_unsupported", 5, detail="--inputs-as-of applies to build")
            input_instant(a.inputs_as_of, "inputs_as_of")
        if a.cmd == "eligibility":
            with open(a.questions, encoding="utf-8") as fh:
                qs = json.load(fh)
            out = {"questions": [eligibility(q, *run_inputs(a.ledger)) for q in qs["questions"]]}
            code = max((q["exit"] for q in out["questions"]), default=0)
        elif a.cmd == "count":
            out = cmd_count(a)
            code = 0 if out["meets_target"] else 3
        elif a.cmd == "evidence":
            out = cmd_evidence(a)
            code = 0 if out["meets_target"] else 3
        else:
            out = {"submit": cmd_submit, "fetch": cmd_fetch, "terms": cmd_terms, "prereg": cmd_prereg, "verify-prereg": cmd_verify_prereg,
                   "build": cmd_build, "register": cmd_register, "replay": cmd_replay,
                   "retain-questions": cmd_retain_questions,
                   "first-availability": cmd_first_availability, "score-observed": cmd_score_observed,
                   "scorecard-observed": cmd_scorecard_observed, "compare-entrants": cmd_compare_entrants,
                   "record-observed": lambda args: score_history.record(args, cmd_scorecard_observed),
                   "score-history": score_history.history}[a.cmd](a)
            code = 0
    except ff.Refused as r:
        out, code = r.record(), r.exit_code
    text = json.dumps(out, sort_keys=True, ensure_ascii=False, indent=1)
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(text + "\n")
    print(text)
    return code


if __name__ == "__main__":
    sys.exit(main())
