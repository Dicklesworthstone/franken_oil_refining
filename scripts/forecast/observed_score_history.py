"""Append-only snapshots of the verified WK0 descriptive scorecard (BD-132, partial).

The scorecard retains its observation and qualification labels. Each record binds
the frozen questions, scoring code, and ledger evidence used by the readout.
Historical reads verify the saved records and their chain. A caller can supply a
previously retained head to require that anchor in the chain.
"""
import json
import os
import re
import tempfile

import forl_forecast as ff

SCHEMA = "forl.forecast.observed-scores.v1"
DIRECTORY = "observed_scores"
DOMAIN = b"forl.forecast.observed-scores.v1\0"
NAME = re.compile(r"^(\d{12})-([0-9a-f]{64})\.json$")
SOURCES = ("format.json", "ledger.jsonl", "commit_index.jsonl", "imprint_alg_changes.jsonl",
           "inputs.jsonl", "first_availability.jsonl", "source_terms.jsonl", "use_grants.jsonl")
SOURCE_DIRS = ("registrations", "admissions", "receipts", "tsa")
CODE = ("wk0_registrations.py", "forl_forecast.py", "tsp_verify.py", "wk0_calibration.py",
        "eia_vintages.py", "wk0_submissions.py", "observed_score_history.py")


def genesis():
    return ff.b3(DOMAIN + b"genesis")


def record_id(raw):
    return ff.b3(DOMAIN + raw)


def fingerprint(root, paths):
    digests = ff.fa.b3_files(paths)
    if len(digests) != len(paths):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="score evidence changed while being read")
    return {os.path.relpath(path, root).replace(os.sep, "/"): "blake3:" + digest
            for path, digest in sorted(digests.items())}


def evidence_state(ledger, questions):
    """A reproducible frontier, including receipt contents and mutable use constraints."""
    paths = [ledger.p(name) for name in SOURCES if os.path.isfile(ledger.p(name))]
    for name in SOURCE_DIRS:
        for directory, _, files in os.walk(ledger.p(name)):
            paths.extend(os.path.join(directory, name) for name in files)
    here = os.path.dirname(os.path.abspath(__file__))
    code = [os.path.join(here, name) for name in CODE if os.path.isfile(os.path.join(here, name))]
    raw = ff.read_bytes(questions)
    try:
        text = raw.decode("utf-8")
        json.loads(text)
    except (UnicodeError, ValueError) as exc:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="invalid frozen question document") from exc
    return {"questions_blake3": ff.b3(raw), "questions_bytes": len(raw),
            "ledger_files": fingerprint(ledger.root, paths), "scorer_files": fingerprint(here, code)}


def report_digest(report):
    # Advancing the read instant alone does not create another score. The retained
    # record still states the original as_of, and a change in evidence appends.
    stable = dict(report)
    stable.pop("as_of", None)
    stable["registrations"] = [{k: v for k, v in row.items() if k != "as_of"}
                               for row in report["registrations"]]
    return ff.b3(ff.canonical(stable))


def read_records(ledger, expected_head=None):
    """Caller holds the registration lock. Unpublished private staging files are ignored."""
    directory = ledger.p(DIRECTORY)
    names = sorted(os.listdir(directory)) if os.path.isdir(directory) else []
    records, latest = [], {}
    previous = genesis()
    for name in names:
        if name.startswith(".pending-"):
            continue
        match = NAME.fullmatch(name)
        if match is None:
            raise ff.Refused(505, "digest_mismatch", 8, detail="unexpected score-history file", file=name)
        raw = ff.read_bytes(os.path.join(directory, name))
        rid = "blake3:" + match[2]
        try:
            item = json.loads(raw)
            scope = item["evidence"]["questions_blake3"]
            valid = (record_id(raw) == rid and ff.canonical(item) == raw
                     and item["schema"] == SCHEMA and type(item["seq"]) is int
                     and item["seq"] == len(records) + 1 == int(match[1])
                     and item["previous"] == previous and item["supersedes"] == latest.get(scope)
                     and re.fullmatch(r"blake3:[0-9a-f]{64}", scope) is not None
                     and report_digest(item["report"]) == item["report_blake3"])
            ff.epoch(item["recorded_utc"])
            ff.epoch(item["report"]["as_of"])
        except (KeyError, TypeError, ValueError, ff.Refused) as exc:
            raise ff.Refused(505, "digest_mismatch", 8, file=name, detail="malformed score history") from exc
        if not valid:
            raise ff.Refused(505, "digest_mismatch", 8, file=name, detail="score record or chain differs")
        records.append(dict(item, id=rid))
        latest[scope] = previous = rid
    if expected_head is not None and expected_head not in {genesis(), *(r["id"] for r in records)}:
        raise ff.Refused(505, "digest_mismatch", 8, expected_head=expected_head,
                         detail="the retained score-history anchor is absent")
    return records


def publish_record(ledger, name, raw):
    """Link a fully synced private file into the chain without replacing an existing record."""
    directory = ledger.p(DIRECTORY)
    os.makedirs(directory, exist_ok=True)
    ff.fa._fsync_dir(ledger.root)
    fd, stage = tempfile.mkstemp(prefix=".pending-", dir=directory)
    try:
        with os.fdopen(fd, "wb") as fh:
            fh.write(raw)
            fh.flush()
            os.fsync(fh.fileno())
        os.link(stage, os.path.join(directory, name))
        ff.fa._fsync_dir(directory)
    except FileExistsError as exc:
        raise ff.Refused(505, "digest_mismatch", 8, detail="score-history position already occupied") from exc
    except OSError as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="could not publish score record") from exc
    finally:
        os.unlink(stage)


def record(a, scorecard):
    ledger = ff.Ledger(a.ledger)
    with ff.registration_lock(ledger, exclusive=False):
        evidence = evidence_state(ledger, a.questions)
    # The scorer acquires its own shared lock while reading registration entries.
    report = scorecard(a)
    digest = report_digest(report)
    with ff.registration_lock(ledger, exclusive=True):
        if evidence_state(ledger, a.questions) != evidence:
            raise ff.Refused(902, "input_schema_unsupported", 5,
                             detail="scoring inputs changed during the readout; retry")
        records = read_records(ledger, a.expected_head)
        scope = evidence["questions_blake3"]
        prior = next((r for r in reversed(records) if r["evidence"]["questions_blake3"] == scope), None)
        head = records[-1]["id"] if records else genesis()
        if prior is not None and prior["report_blake3"] == digest and prior["evidence"] == evidence:
            return {"appended": False, "head": head, "requested_as_of": report["as_of"], "record": prior}
        item = {"schema": SCHEMA, "seq": len(records) + 1, "previous": head,
                "supersedes": prior["id"] if prior else None, "recorded_utc": ff.iso(ff.now()),
                "evidence": evidence, "report_blake3": digest, "report": report}
        raw = ff.canonical(item)
        rid = record_id(raw)
        publish_record(ledger, f"{item['seq']:012d}-{rid[7:]}.json", raw)
        return {"appended": True, "head": rid, "requested_as_of": report["as_of"], "record": dict(item, id=rid)}


def history(a):
    ledger = ff.Ledger(a.ledger)
    with ff.registration_lock(ledger, exclusive=False):
        records = read_records(ledger, a.expected_head)
    return {"schema": SCHEMA, "head": records[-1]["id"] if records else genesis(),
            "verification": "stored_record_integrity", "records": records}
