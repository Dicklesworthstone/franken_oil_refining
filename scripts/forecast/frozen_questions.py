"""Exact, immutable question documents shared by successive forecast rounds.

A registration pins the BLAKE3 of the original document bytes and a question id.
Formatting is part of that document commitment; an unchanged question may occur in
several documents, but an id can never acquire a different definition in one ledger.
"""
import json
import os
import re
import tempfile

import forl_forecast as ff


DIRECTORY = "question_sets"
DIGEST = re.compile(r"blake3:[0-9a-f]{64}")


def archive_path(ledger, digest):
    if not isinstance(digest, str) or not DIGEST.fullmatch(digest):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="invalid question-document digest")
    ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
    return ledger.p(DIRECTORY, digest[7:] + ".json")


class QuestionSets:
    """Verified snapshot of retained documents plus an optional legacy current file.

    Publication is atomic. Callers combining this snapshot with ledger entries hold
    the registration lock while reading both so a new registration cannot outrun it.
    """

    def __init__(self, ledger, current_path=None):
        self.ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
        self._documents = {}
        self._definitions = {}
        self.current_digest = None
        self.current_questions = []
        directory = self.ledger.p(DIRECTORY)
        if os.path.exists(directory):
            if not os.path.isdir(directory):
                raise ff.Refused(506, "input_missing_or_unreadable", 5, path=directory)
            for name in sorted(os.listdir(directory)):
                if not re.fullmatch(r"[0-9a-f]{64}\.json", name):
                    raise ff.Refused(505, "digest_mismatch", 8, detail="unexpected question archive member", path=name)
                self._add(ff.read_bytes(os.path.join(directory, name)), "blake3:" + name[:-5])
        if current_path is not None and os.path.lexists(current_path):
            raw = ff.read_bytes(current_path)
            self.current_digest = self._add(raw)
            self.current_questions = list(self._documents[self.current_digest][1].values())

    def _add(self, raw, expected=None):
        digest = ff.b3(raw)
        if expected is not None and digest != expected:
            raise ff.Refused(505, "digest_mismatch", 8, expected=expected, observed=digest,
                             detail="retained question document differs from its commitment")
        if digest in self._documents:
            return digest
        try:
            doc = json.loads(raw)
            questions = doc["questions"]
            if not isinstance(questions, list):
                raise ValueError("questions must be a list")
            definitions = {}
            for q in questions:
                qid = q["qid"]
                if (not isinstance(qid, str) or not qid or qid in (".", "..")
                        or any(c in qid for c in "/\\\x00") or re.match(r"^[A-Za-z]:", qid)
                        or any(ord(c) < 32 for c in qid) or qid in definitions):
                    raise ValueError("question ids must be unique, nonempty path components")
                encoded = ff.canonical(q)
                if qid in self._definitions and self._definitions[qid] != encoded:
                    raise ff.Refused(505, "digest_mismatch", 8, question=qid,
                                     detail="question id has a different frozen definition; use a new id")
                definitions[qid] = q
        except (KeyError, TypeError, ValueError, UnicodeError) as exc:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="invalid frozen question document") from exc
        self._definitions.update({qid: ff.canonical(q) for qid, q in definitions.items()})
        self._documents[digest] = (raw, definitions)
        return digest

    def resolve(self, digest, qid):
        archive_path(self.ledger, digest)  # Validate before using a caller-supplied digest.
        if digest not in self._documents:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, digest=digest,
                             detail="frozen question document missing; retain its exact original bytes")
        questions = self._documents[digest][1]
        if qid not in questions:
            raise ff.Refused(505, "digest_mismatch", 8, digest=digest, question=qid,
                             detail="question absent from the committed document")
        return questions[qid]

    def documents(self):
        return [{"digest": digest, "bytes": len(raw)} for digest, (raw, _) in sorted(self._documents.items())]


def retain(sets, digest, before_publish=None):
    """Publish a validated document while the caller holds the registration lock."""
    if digest not in sets._documents:
        raise ff.Refused(505, "digest_mismatch", 8, detail="question document was not validated")
    ledger = sets.ledger
    target = archive_path(ledger, digest)
    if not os.path.exists(target):
        os.makedirs(os.path.dirname(target), exist_ok=True)
        ff.fa._fsync_dir(ledger.root)
        raw = sets._documents[digest][0]
        # Stage outside the archive inventory and expose only a complete, flushed object.
        with tempfile.NamedTemporaryFile(dir=ledger.root) as staging:
            staging.write(raw)
            staging.flush()
            os.fsync(staging.fileno())
            if before_publish is not None:
                before_publish()
            os.link(staging.name, target)
            ff.fa._fsync_dir(os.path.dirname(target))
    return target


def freeze(ledger, path, expected=None):
    """Retain exact bytes once, serializing conflicting ids with other freezes/registrations."""
    ledger = ledger if isinstance(ledger, ff.Ledger) else ff.Ledger(ledger)
    with ff.registration_lock(ledger, exclusive=True):
        ff.read_bytes(path)  # A missing active input is an error, unlike the optional legacy read fallback.
        sets = QuestionSets(ledger, path)
        digest = sets.current_digest
        if digest is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, path=path)
        if expected is not None and digest != expected:
            raise ff.Refused(505, "digest_mismatch", 8, detail="active question document changed during validation")
        retain(sets, digest)
        return sets
