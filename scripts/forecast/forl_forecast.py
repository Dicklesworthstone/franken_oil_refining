#!/usr/bin/env python3
"""FORL WK0 forecast-ledger skeleton (bead BD-014; plan §10.2, §52.4, §52.7, IW-18, OPEN-DEL-01, OPEN-RET-04).

Subcommands (every job declares its budget, or exits 2 with 919 job_budget_undeclared):
  init        declare the ledger format before the first registration: schema, canonical encoding, the id domain
              tags, the genesis, the imprint hash algorithm, the two TSAs with archived trust anchors, and the
              pinned `openssl ts` oracle;
  register    validate a draft, assign `recorded` and `chain_prev`, write the canonical commitment body and append
              it to the chain. A changed registration is a new record; nothing is ever rewritten;
  timestamp   request an RFC 3161 token over the committed bytes from one TSA, and store the request, the response
              and the certificate chain archived at issuance;
  index       append `{registration id, commit hash}` once a public commit holds the body and its tokens;
  admit       verify every receipt with both verifiers, apply the counting rule, and write the admission envelope
              once (receipt set, timestamp_policy, proven commit time, frozen lead, counted, verdict);
  verify      both verifiers on one registration's receipts (exit 8 on a failure or a disagreement);
  check       the "forecast skeleton receipt verifier": re-verify the chain, every receipt (independent verifier
              and pinned oracle, which must agree) and every envelope, from the archived bytes alone;
  report      write the `forecast` profile lines (one per registration) for evidence.

Exit codes: 0 pass | 2 refused before any work (919, an unpinned oracle, an existing write-once file) | 3 evidence
refusal (510 lookahead_violation subcase `registration`; 213 scoring_contract_missing or
predictive_representation_malformed) | 5 input (506 input_missing_or_unreadable, 902 input_schema_unsupported) |
8 integrity (505 digest_mismatch, a verifier disagreement).

Python 3.11+ stdlib, `b3sum` for BLAKE3, and the pinned `openssl` (FORL_OPENSSL, default `openssl` on PATH).
A git commit time is never used as evidence, and no clock other than the ledger's and the TSAs' is trusted.
"""
import argparse
import contextlib
import datetime as dt
import errno
import functools
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from decimal import Decimal, InvalidOperation

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "archive"))
import forl_archive as fa  # noqa: E402  (budget, refusals, BLAKE3)
import tsp_verify as tv  # noqa: E402

SCHEMA = "forl.forecast.v1"
FORMAT_SCHEMA = "forl.forecast.format.v1"
ENVELOPE_SCHEMA = "forl.forecast.admission.v1"
D_BODY = b"forl.forecast.commitment.v1"
D_ENV = b"forl.forecast.admission.v1"
D_GENESIS = b"forl.forecast.genesis.v1"
UA = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"
TSQ_TYPE = "application/timestamp-query"

# OPEN-RET-04 default (DESIGN, lead): the two authorities mining's forecasts/fy2026/ used (plan §52.4 cites that
# precedent). Different operators and different trust roots. The owner may rule otherwise; a new format then
# declares the new set before any registration that uses it.
DEFAULT_TSAS = [
    {"id": "digicert", "operator": "DigiCert, Inc.", "url": "http://timestamp.digicert.com",
     "anchor_url": "https://cacerts.digicert.com/DigiCertTrustedRootG4.crt", "anchor_name": "DigiCert Trusted Root G4",
     "accuracy_fallback_s": "60",
     "accuracy_source": "DESIGN conservative bound: DigiCert tokens carry no accuracy field and its TSA policy text "
                        "is not archived here; a larger bound only makes the proven commit time later"},
    {"id": "freetsa", "operator": "freetsa.org", "url": "https://freetsa.org/tsr",
     "anchor_url": "https://freetsa.org/files/cacert.pem", "anchor_name": "Free TSA Root CA",
     "accuracy_fallback_s": "60",
     "accuracy_source": "DESIGN conservative bound: FreeTSA tokens carry no accuracy field and its policy text is "
                        "not archived here; a larger bound only makes the proven commit time later"},
]

BODY_FIELDS = {"schema", "axis", "target_series", "resolution", "quantity", "dist", "author", "recorded", "rule",
               "contract", "baseline", "release_due", "visibility", "segment", "condition", "chain_prev",
               "calibration", "imprint_alg"}
OPTIONAL_FIELDS = {"first_availability", "replaces"}
LEDGER_ASSIGNED = {"recorded", "chain_prev", "imprint_alg", "schema", "axis", "calibration"}
NOT_IN_BODY = {"lead", "timestamp_policy", "receipts", "counted", "proven_commit_time"}
CONTRACT_FIELDS = ("representation", "grid", "ordering", "weights", "tails", "interpolation", "support", "atoms",
                   "score_name", "score_version")
RULES = {"CRPS", "WeightedQuantileScore", "Brier", "LogPmf", "RankedProb", "Interval"}
BASELINES = {"Persistence", "SeasonalNaive", "Climatology"}
VINTAGE_RULES = {"FirstRelease", "RevisedAt", "VintageAt", "Final"}
AUTHOR_KINDS = {"ModelVersion", "Agent", "Entrant"}
ROLE_ID = re.compile(r"^[a-z0-9][a-z0-9._:@+-]{0,79}$")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
UTC_RE = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,9})?Z$")
SRC_RE = re.compile(r"^SRC:[A-Z]+-\d+$")


class Refused(Exception):
    def __init__(self, code, name, exit_code, **kw):
        super().__init__(name)
        self.code, self.name, self.exit_code, self.kw = code, name, exit_code, kw

    def record(self):
        return {"refused": True, "code": self.code, "name": self.name, **self.kw}


# ---------------------------------------------------------------------------------------------------------------
# Encoding, identity, time

def canonical(obj):
    """Sorted keys, UTF-8, no insignificant whitespace; decimals must be strings (a float is refused)."""
    def walk(x, path):
        if isinstance(x, float):
            raise Refused(902, "input_schema_unsupported", 5, path=path, detail="a float; decimals are strings")
        if isinstance(x, dict):
            for k, v in x.items():
                if not isinstance(k, str):
                    raise Refused(902, "input_schema_unsupported", 5, path=path, detail="a non-string key")
                walk(v, f"{path}.{k}")
        elif isinstance(x, list):
            for i, v in enumerate(x):
                walk(v, f"{path}[{i}]")
    walk(obj, "$")
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


_DIGESTS = {}


def b3(data):
    """BLAKE3 of these bytes. `b3sum` is asked once for the same content: a round wants a few dozen digests hundreds of times, and
    on a busy machine every start of a program takes seconds."""
    content = hashlib.sha256(data).digest()
    if content not in _DIGESTS:
        _DIGESTS[content] = "blake3:" + fa.b3_bytes(data)
    return _DIGESTS[content]


def commitment_id(body_bytes):
    return b3(D_BODY + body_bytes)


def envelope_id(env_bytes):
    return b3(D_ENV + env_bytes)


def genesis_id(ledger_name):
    return b3(D_GENESIS + ledger_name.encode("utf-8"))


def now():
    """The ledger clock. Tests replace this function; nothing else assigns `recorded`."""
    return dt.datetime.now(dt.timezone.utc)


def iso(t):
    return t.strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def epoch(s):
    if not isinstance(s, str) or not UTC_RE.match(s):
        raise ValueError(f"not a UTC instant: {s!r}")
    main, _, frac = s[:-1].partition(".")
    t = dt.datetime.strptime(main, "%Y-%m-%dT%H:%M:%S").replace(tzinfo=dt.timezone.utc)
    return Decimal(int(t.timestamp())) + (Decimal("0." + frac) if frac else 0)


def dec(s, path):
    if not isinstance(s, str):
        raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="decimals are strings")
    try:
        v = Decimal(s)
    except InvalidOperation:
        raise Refused(213, "predictive_representation_malformed", 3, path=path, detail=f"not a decimal: {s!r}")
    if not v.is_finite():
        raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="not finite")
    return v


def write_once(path, data):
    """Under its name the file is whole or not there, whenever the program is killed or the disk is full."""
    folder = os.path.dirname(path)
    os.makedirs(folder, exist_ok=True)
    fd, stage = tempfile.mkstemp(prefix=".pending-", dir=folder)
    try:
        with os.fdopen(fd, "wb") as fh:
            os.chmod(stage, 0o644)
            fh.write(data)
        os.link(stage, path)
    except FileExistsError:
        raise Refused(902, "write_once_exists", 2, path=path, hint="no edit path exists: a change is a new record") from None
    finally:
        os.unlink(stage)


def append_line(path, obj):
    """The whole line or nothing: half a line would make the file unreadable for good."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    line = (json.dumps(obj, sort_keys=True) + "\n").encode()
    fd = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o666)
    try:
        before = os.fstat(fd).st_size
        written = os.write(fd, line)
        if written != len(line):
            if os.fstat(fd).st_size == before + written:
                os.ftruncate(fd, before)
            raise OSError(errno.ENOSPC, "only a part of the line could be written, and it was taken back", path)
    finally:
        os.close(fd)


def read_jsonl(path):
    if not os.path.isfile(path):
        return []
    with open(path, encoding="utf-8") as fh:
        return [json.loads(l) for l in fh if l.strip()]


def read_bytes(path):
    try:
        with open(path, "rb") as fh:
            return fh.read()
    except OSError:
        raise Refused(506, "input_missing_or_unreadable", 5, path=path)


# ---------------------------------------------------------------------------------------------------------------
# The ledger directory

class Ledger:
    def __init__(self, root):
        self.root = os.path.abspath(root)

    def p(self, *parts):
        return os.path.join(self.root, *parts)

    def format(self):
        return json.loads(read_bytes(self.p("format.json")))

    def entries(self):
        return read_jsonl(self.p("ledger.jsonl"))

    def body_path(self, rid):
        return self.p("registrations", rid.split(":", 1)[1] + ".json")

    def receipt_dir(self, rid):
        return self.p("receipts", rid.split(":", 1)[1])

    def envelope_path(self, rid):
        return self.p("admissions", rid.split(":", 1)[1] + ".json")

    def event(self, **kw):
        append_line(self.p("events.jsonl"), {"utc": iso(now()), **kw})

    def imprint_alg_at(self, seq):
        """The imprint algorithm in force for ledger position `seq`: the declared one, or the last recorded change
        that starts at or before it."""
        alg = self.format()["imprint_alg"]
        for ch in read_jsonl(self.p("imprint_alg_changes.jsonl")):
            if ch["from_seq"] <= seq:
                alg = ch["alg"]
        return alg

    def tsa(self, tsa_id):
        for t in self.format()["tsas"]:
            if t["id"] == tsa_id:
                return t
        raise Refused(902, "input_schema_unsupported", 5, detail=f"TSA {tsa_id!r} is not declared in format.json")

    def anchors(self, tsa_id):
        return tv.pem_certs(read_bytes(self.p(self.tsa(tsa_id)["anchor"])).decode())


# ---------------------------------------------------------------------------------------------------------------
# The pinned oracle

def openssl_bin():
    return os.environ.get("FORL_OPENSSL", "openssl")


def openssl_version():
    return version_of(openssl_bin())


@functools.lru_cache
def version_of(program):
    """Asked once in a process; a program that does not answer is asked again."""
    try:
        return subprocess.run([program, "version"], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError) as e:
        raise Refused(506, "input_missing_or_unreadable", 5, detail=f"openssl: {e}")


def require_pinned_oracle(fmt):
    have = openssl_version()
    if have != fmt["oracle"]["version"]:
        raise Refused("oracle_not_pinned", "oracle_version_mismatch", 2, pinned=fmt["oracle"]["version"], found=have,
                      hint="set FORL_OPENSSL to the pinned openssl build")
    return have


def no_abs_paths(text, *roots):
    """Records never carry an absolute local path: each root prefix becomes `.`; any other absolute path is cut to
    its last two components."""
    for r in sorted({os.path.realpath(x) for x in roots if x} | {os.path.abspath(x) for x in roots if x}, key=len,
                    reverse=True):
        text = text.replace(r.rstrip("/") + "/", "./")
    return re.sub(r"(?<![\w.])/(?:[^/\s'\"]+/)+([^/\s'\"]+/[^/\s'\"]+)", r".../\1", text)


def oracle_verify(tsr_path, data_path, anchor_path, chain_path, at_epoch, cwd=None):
    """The pinned `openssl ts -verify`, run from `cwd` (the ledger root) with relative paths, so its messages name no
    absolute local path."""
    cwd = cwd or os.getcwd()
    rel = lambda p: os.path.relpath(p, cwd)  # noqa: E731
    cmd = [openssl_bin(), "ts", "-verify", "-in", rel(tsr_path), "-data", rel(data_path), "-CAfile", rel(anchor_path)]
    if chain_path and os.path.isfile(chain_path) and os.path.getsize(chain_path):
        cmd += ["-untrusted", rel(chain_path)]
    if at_epoch is not None:
        cmd += ["-attime", str(int(at_epoch))]
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=cwd)
    text = (r.stdout + r.stderr).strip()
    ok = r.returncode == 0 and "Verification: OK" in text
    return {"verified": ok, "exit": r.returncode,
            "detail": no_abs_paths(text.splitlines()[-1], cwd, os.getcwd()) if text else ""}


# ---------------------------------------------------------------------------------------------------------------
# Validation

def _need(obj, keys, path, code=902, name="input_schema_unsupported", exit_code=5):
    if not isinstance(obj, dict):
        raise Refused(code, name, exit_code, path=path, detail="expected an object")
    miss = [k for k in keys if k not in obj]
    if miss:
        raise Refused(code, name, exit_code, path=path, missing=miss)


def check_author(author):
    _need(author, ("kind", "id"), "$.author")
    if author["kind"] not in AUTHOR_KINDS or not isinstance(author["id"], str) or not ROLE_ID.match(author["id"]) \
            or EMAIL.search(author["id"]) or set(author) - {"kind", "id"}:
        raise Refused(902, "author_not_role", 5, path="$.author",
                      hint="the author is ModelVersion, Agent or Entrant with a lower-case role or entrant id; "
                           "never a personal name or address")


def check_no_personal_data(obj, path="$"):
    if isinstance(obj, dict):
        for k, v in obj.items():
            check_no_personal_data(v, f"{path}.{k}")
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            check_no_personal_data(v, f"{path}[{i}]")
    elif isinstance(obj, str) and EMAIL.search(obj):
        raise Refused(902, "personal_data_refused", 5, path=path, detail="an e-mail address")


def check_dist(d):
    path = "$.dist"
    if not isinstance(d, dict) or "kind" not in d:
        raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="no kind")
    k = d["kind"]
    if k == "abstain":
        if set(d) != {"kind"}:
            raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="abstain has no values")
    elif k == "quantiles":
        _need(d, ("levels", "values"), path, 213, "predictive_representation_malformed", 3)
        lv = [dec(x, f"{path}.levels[{i}]") for i, x in enumerate(d["levels"])]
        vs = [dec(x, f"{path}.values[{i}]") for i, x in enumerate(d["values"])]
        if len(lv) != len(vs) or len(lv) < 2:
            raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="levels and values differ")
        if lv[0] != Decimal("0.05") or lv[-1] != Decimal("0.95") or any(b <= a for a, b in zip(lv, lv[1:])):
            raise Refused(213, "predictive_representation_malformed", 3, path=path,
                          detail="levels must rise strictly from 0.05 to 0.95")
        if any(b < a for a, b in zip(vs, vs[1:])):
            raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="crossing quantiles")
    elif k == "bernoulli":
        p = dec(d.get("p"), f"{path}.p")
        if not 0 <= p <= 1:
            raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="p outside [0, 1]")
    elif k == "categorical":
        _need(d, ("partition", "pmf"), path, 213, "predictive_representation_malformed", 3)
        if not isinstance(d["pmf"], dict) or not d["pmf"]:
            raise Refused(213, "predictive_representation_malformed", 3, path=path, detail="empty pmf")
        ps = [dec(v, f"{path}.pmf.{c}") for c, v in d["pmf"].items()]
        if any(p < 0 for p in ps) or sum(ps) != 1:
            raise Refused(213, "predictive_representation_malformed", 3, path=path,
                          detail=f"the pmf sums to {sum(ps)}, not 1")
    else:
        raise Refused(213, "predictive_representation_malformed", 3, path=path, detail=f"unknown kind {k!r}")


def validate_body(body, fmt):
    """Every check that needs only the body. Raises Refused with the plan's code."""
    if not isinstance(body, dict):
        raise Refused(902, "input_schema_unsupported", 5, detail="the body is not an object")
    if body.get("schema") != SCHEMA:
        raise Refused(902, "input_schema_unsupported", 5, schema=body.get("schema"), supported=SCHEMA)
    if "contract" not in body or not isinstance(body["contract"], dict) or \
            [f for f in CONTRACT_FIELDS if f not in body["contract"]]:
        miss = list(CONTRACT_FIELDS) if not isinstance(body.get("contract"), dict) else \
            [f for f in CONTRACT_FIELDS if f not in body["contract"]]
        raise Refused(213, "scoring_contract_missing", 3, missing=miss)
    extra = set(body) - BODY_FIELDS - OPTIONAL_FIELDS
    if extra & NOT_IN_BODY:
        raise Refused(902, "input_schema_unsupported", 5, fields=sorted(extra & NOT_IN_BODY),
                      detail="lead, timestamp_policy, receipts, counted and the proven time live in the envelope")
    if extra:
        raise Refused(902, "input_schema_unsupported", 5, fields=sorted(extra), detail="unknown fields")
    _need(body, sorted(BODY_FIELDS), "$")
    canonical(body)  # refuses floats
    check_no_personal_data(body)
    check_author(body["author"])
    if body["axis"] != "Utc" or body["calibration"] != "uncalibrated":
        raise Refused(902, "input_schema_unsupported", 5, detail="axis must be Utc and calibration `uncalibrated`")
    if body["imprint_alg"] not in tv.HASH_OID or body["imprint_alg"] == "sha1":
        raise Refused(902, "input_schema_unsupported", 5, path="$.imprint_alg", detail="unsupported imprint algorithm")
    _need(body["target_series"], ("observable", "series", "propkey", "support", "family", "instance"), "$.target_series")
    _need(body["resolution"], ("source_id", "release", "release_date", "vintage_rule"), "$.resolution")
    if not SRC_RE.match(str(body["resolution"]["source_id"])):
        raise Refused(902, "input_schema_unsupported", 5, path="$.resolution.source_id", detail="not an SRC: id")
    vr = body["resolution"]["vintage_rule"]
    if not (isinstance(vr, dict) and vr.get("kind") in VINTAGE_RULES):
        raise Refused(902, "input_schema_unsupported", 5, path="$.resolution.vintage_rule")
    _need(body["quantity"], ("quantity", "unit", "aggregation", "region", "horizon"), "$.quantity")
    _need(body["quantity"]["horizon"], ("start", "end"), "$.quantity.horizon")
    rule = body["rule"]
    if not (isinstance(rule, dict) and rule.get("name") in RULES):
        raise Refused(902, "input_schema_unsupported", 5, path="$.rule", allowed=sorted(RULES))
    if rule["name"] == "LogPmf":
        _need(rule, ("partition", "p_min"), "$.rule")
    if rule["name"] == "Interval":
        _need(rule, ("alpha",), "$.rule")
    b = body["baseline"]
    if not (isinstance(b, dict) and (b.get("kind") in BASELINES or (b.get("kind") == "Named" and b.get("id")))):
        raise Refused(902, "input_schema_unsupported", 5, path="$.baseline")
    if body["visibility"] not in ("Public", "Internal"):
        raise Refused(902, "input_schema_unsupported", 5, path="$.visibility")
    check_dist(body["dist"])
    for f in ("recorded", "release_due"):
        try:
            epoch(body[f])
        except ValueError as e:
            raise Refused(902, "input_schema_unsupported", 5, path=f"$.{f}", detail=str(e))
    for f in ("start", "end"):
        try:
            epoch(body["quantity"]["horizon"][f])
        except ValueError as e:
            raise Refused(902, "input_schema_unsupported", 5, path=f"$.quantity.horizon.{f}", detail=str(e))
    if "first_availability" in body:
        epoch(body["first_availability"])


def cutoff_of(body):
    c = epoch(body["release_due"])
    if "first_availability" in body:
        c = min(c, epoch(body["first_availability"]))
    return c


# ---------------------------------------------------------------------------------------------------------------
# Commands

def cmd_init(a, L):
    if os.path.exists(L.p("format.json")):
        raise Refused(902, "write_once_exists", 2, path=L.p("format.json"),
                      hint="a format is declared once; an imprint algorithm change is a recorded change")
    tsas = []
    declared = json.loads(read_bytes(a.tsas)) if a.tsas else DEFAULT_TSAS
    for t in declared:
        raw = read_bytes(t["anchor_file"]) if t.get("anchor_file") else fetch(t["anchor_url"])
        certs = tv.pem_certs(raw.decode()) if b"BEGIN CERTIFICATE" in raw else [tv.Cert(raw)]
        if len(certs) != 1 or certs[0].subject != certs[0].issuer:
            raise Refused(902, "input_schema_unsupported", 5, detail=f"{t['id']}: the anchor is not one root")
        c = certs[0]
        rel = f"tsa/{t['id']}/anchor.pem"
        write_once(L.p(rel), tv.cert_pem(c.raw).encode())
        cross = system_root_cross_check(c, t["anchor_name"]) if t.get("anchor_url") else {"source": "local", "equal": None}
        tsas.append({**{k: t[k] for k in ("id", "operator", "url", "accuracy_fallback_s", "accuracy_source")},
                     "anchor": rel, "anchor_source": t.get("anchor_url") or "local file (tests)",
                     "anchor_retrieved_utc": iso(now()),
                     "anchor_cert_sha256": hashlib.sha256(c.raw).hexdigest(), "anchor_spki_sha256": c.spki_digest(),
                     "anchor_blake3": b3(tv.cert_pem(c.raw).encode()), "anchor_cross_check": cross})
    name = a.ledger_name or os.path.relpath(L.root, os.getcwd())
    fmt = {
        "schema": FORMAT_SCHEMA, "ledger": name, "declared_utc": iso(now()),
        "body_schema": SCHEMA, "canonical_encoding": "JSON with sorted keys, UTF-8, separators ',' and ':', no "
        "insignificant whitespace; decimals are strings and a float is refused",
        "id": {"hash": "BLAKE3", "domain": D_BODY.decode(), "form": "blake3(domain || canonical body)"},
        "envelope_id": {"hash": "BLAKE3", "domain": D_ENV.decode()},
        "genesis": genesis_id(name), "genesis_rule": "blake3('forl.forecast.genesis.v1' || ledger name)",
        "imprint_alg": "sha256",
        "imprint_rule": "RFC 3161 TSAs do not take BLAKE3, so each token's imprint is the SHA-256 of the exact "
                        "committed body bytes; the BLAKE3 id is recorded beside it. A change is appended to "
                        "imprint_alg_changes.jsonl before the first registration that uses it.",
        "tsas": tsas, "tsa_rule": "OPEN-RET-04 default (DESIGN): two authorities with different operators and "
                                  "different trust roots, as mining's forecasts/fy2026/ used",
        "oracle": {"tool": "openssl ts -verify", "version": openssl_version()},
        "counting_rule": "counted iff two verified receipts from independent TSAs (different id, operator and anchor) "
                         "cover the commitment, its public commit hash is indexed, it was admitted before its "
                         "cutoff, and its imprint algorithm is the one in force; one verified receipt plus a commit "
                         "hash is SingleTsaPlusGit, reported as weaker and never counted",
        "timestamp_policy_labels": ["TwoIndependentTsa", "SingleTsaPlusGit", "Insufficient"],
    }
    write_once(L.p("format.json"), (json.dumps(fmt, indent=2, sort_keys=True) + "\n").encode())
    L.event(event="format_declared", format_blake3=b3(read_bytes(L.p("format.json"))), genesis=fmt["genesis"])
    return {"format": os.path.relpath(L.p("format.json")), "genesis": fmt["genesis"], "tsas": [t["id"] for t in tsas]}


def system_root_cross_check(cert, name):
    """A second source for an anchor: the macOS system root store, when present. Recorded, never required."""
    store = "/System/Library/Keychains/SystemRootCertificates.keychain"
    if not os.path.exists(store):
        return {"source": "none available", "equal": None}
    r = subprocess.run(["security", "find-certificate", "-a", "-c", name, "-p", store], capture_output=True, text=True)
    found = tv.pem_certs(r.stdout) if r.returncode == 0 else []
    return {"source": "macOS SystemRootCertificates", "equal": any(c.raw == cert.raw for c in found) if found else None}


def fetch(url, data=None, ctype=None, timeout=60):
    req = urllib.request.Request(url, data=data, headers={"User-Agent": UA, **({"Content-Type": ctype} if ctype else {})})
    last = None
    for attempt in range(3):
        try:
            with urllib.request.urlopen(req, timeout=timeout) as r:
                return r.read()
        except Exception as e:  # noqa: BLE001  (recorded and retried; the caller logs the final failure)
            last = e
            if hasattr(e, "close"):
                e.close()
    raise Refused(506, "input_missing_or_unreadable", 5, url=url, detail=f"{type(last).__name__}: {last}")


@contextlib.contextmanager
def registration_lock(L, exclusive):
    """Lock the stable format inode so first registration needs no pre-existing index or lock-file cleanup."""
    path = L.p("format.json")
    try:
        lock = open(path, "rb+" if os.name == "nt" and exclusive else "rb")
    except OSError as exc:
        raise Refused(506, "input_missing_or_unreadable", 5, path=path) from exc
    with lock:
        if os.name == "nt":
            import msvcrt
            # Windows byte-range locks are mandatory. Lock beyond the immutable format bytes.
            lock.seek(0, os.SEEK_END)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK if exclusive else msvcrt.LK_RLCK, 1)
        else:
            import fcntl
            fcntl.flock(lock.fileno(), fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH)
        yield  # Closing the descriptor releases either kernel lock, including on exceptions.


def cmd_register(a, L):
    draft = json.loads(read_bytes(a.draft))
    finish_interrupted(L)
    with registration_lock(L, exclusive=True):
        return append_registration(L, draft)


def unlisted(L, entries):
    """The registration files that the chain does not list."""
    folder = L.p("registrations")
    files = os.listdir(folder) if os.path.isdir(folder) else []
    return sorted({"blake3:" + name[:-5] for name in files if name.endswith(".json")} - {entry["id"] for entry in entries})


def finish_interrupted(L):
    """A program killed between a body and its line in the chain leaves a file that the chain does not list. If it is the next link, the
    line is written now, and its id is returned. Anything else is refused, because nobody can tell what it was."""
    if not unlisted(L, L.entries()):
        return None
    with registration_lock(L, exclusive=True):
        entries = L.entries()
        loose = unlisted(L, entries)
        if not loose:
            return None
        data = read_bytes(L.body_path(loose[0]))
        head = entries[-1]["id"] if entries else L.format()["genesis"]
        if len(loose) > 1 or commitment_id(data) != loose[0] or json.loads(data).get("chain_prev") != head:
            raise Refused(505, "digest_mismatch", 8, files=loose, detail="registration files that the chain does not list and that are not its next link")
        enter_chain(L, loose[0], data, len(entries) + 1)
        return loose[0]


def enter_chain(L, rid, data, seq):
    body, sha256 = json.loads(data), hashlib.sha256(data).hexdigest()
    append_line(L.p("ledger.jsonl"), {"seq": seq, "id": rid, "sha256": sha256})
    L.event(event="registered", id=rid, seq=seq, chain_prev=body["chain_prev"], recorded=body["recorded"],
            imprint_alg=body["imprint_alg"], body_sha256=sha256)


def append_registration(L, draft, before=None):
    """`before`: the moment by which it must be recorded, for a caller that takes nothing once the period has begun."""
    fmt = L.format()
    assigned = sorted(set(draft) & LEDGER_ASSIGNED)
    if assigned:
        raise Refused(902, "input_schema_unsupported", 5, fields=assigned, detail="the ledger assigns these fields")
    ents = L.entries()
    loose = unlisted(L, ents)
    if loose:  # Past it the chain would go on, and it could never be entered.
        raise Refused(505, "digest_mismatch", 8, files=loose, detail="an entry was cut off: register again, which finishes it first")
    seq = len(ents) + 1
    body = dict(draft, schema=SCHEMA, axis="Utc", calibration="uncalibrated", imprint_alg=L.imprint_alg_at(seq),
                chain_prev=ents[-1]["id"] if ents else fmt["genesis"], recorded=iso(now()))
    validate_body(body, fmt)
    if before is not None and epoch(body["recorded"]) >= epoch(before):
        raise Refused(510, "lookahead_violation", 3, subcase="registration", recorded=body["recorded"], begins=before,
                      detail="the period has begun: nothing more is registered for it")
    if epoch(body["recorded"]) >= cutoff_of(body):
        raise Refused(510, "lookahead_violation", 3, subcase="registration", recorded=body["recorded"],
                      cutoff=min(body["release_due"], body.get("first_availability", body["release_due"])))
    if "replaces" in body and not any(e["id"] == body["replaces"] for e in ents):
        raise Refused(902, "input_schema_unsupported", 5, path="$.replaces", detail="names no earlier record")
    data = canonical(body)
    rid = commitment_id(data)
    write_once(L.body_path(rid), data)
    enter_chain(L, rid, data, seq)
    return {"id": rid, "seq": seq, "recorded": body["recorded"], "path": os.path.relpath(L.body_path(rid))}


def cmd_timestamp(a, L):
    fmt = L.format()
    require_pinned_oracle(fmt)
    t = L.tsa(a.tsa)
    bpath = L.body_path(a.id)
    data = read_bytes(bpath)
    body = json.loads(data)
    d = L.receipt_dir(a.id)
    tsq, tsr = os.path.join(d, f"{a.tsa}.tsq"), os.path.join(d, f"{a.tsa}.tsr")
    os.makedirs(d, exist_ok=True)

    def not_yet_sealed():
        if os.path.exists(tsr):
            raise Refused(902, "write_once_exists", 2, path=tsr)
        if os.path.exists(L.envelope_path(a.id)):
            raise Refused(902, "write_once_exists", 2, path=L.envelope_path(a.id),
                          hint="it is admitted with the stamps that it had; another one would contradict its envelope")

    with tempfile.TemporaryDirectory(prefix=".pending-tsa-", dir=L.root) as stage:
        candidate = os.path.join(stage, f"{a.tsa}.tsr")
        query = os.path.join(stage, f"{a.tsa}.tsq")
        chain_path = os.path.join(stage, f"{a.tsa}.chain.pem")
        # All retries (including concurrent ones) must use the original request nonce.
        with registration_lock(L, exclusive=True):
            not_yet_sealed()
            if not os.path.exists(tsq):
                subprocess.run([openssl_bin(), "ts", "-query", "-data", bpath, f"-{body['imprint_alg']}",
                                "-cert", "-out", query], check=True, capture_output=True)
                os.link(query, tsq)
            else:
                os.link(tsq, query)
        q = read_bytes(query)
        requested = iso(now())
        try:
            resp = fetch(a.url or t["url"], data=q, ctype=TSQ_TYPE)
        except Refused as e:
            L.event(event="tsa_unreachable", id=a.id, tsa=a.tsa, requested_utc=requested, **e.kw)
            raise
        rec = {"tsa": a.tsa, "url": a.url or t["url"], "requested_utc": requested, "received_utc": iso(now()),
               "tsq_blake3": b3(q), "tsr_blake3": b3(resp)}
        write_once(candidate, resp)
        try:
            tok = tv.Token(resp)
            chain = "".join(tv.cert_pem(c.raw) for c in tok.certs).encode()
            write_once(chain_path, chain)
            rec.update(chain_blake3=b3(chain), certs=len(tok.certs), gen_time=tv.epoch_to_iso(tok.gen_time))
        except (tv.DerError, IndexError, ValueError, KeyError) as e:
            rec["parse_error"] = f"{type(e).__name__}: {e}"
        checked = verify_receipt(L, a.id, a.tsa, data, body["imprint_alg"], receipt_dir=stage)
        if not checked["verified"] or "parse_error" in rec:
            # Preserve the exact failed response for audit without making it an issued receipt.
            rejected = os.path.join(d, "rejected", a.tsa, rec["tsr_blake3"][7:] + ".bin")
            os.makedirs(os.path.dirname(rejected), exist_ok=True)
            try:
                os.link(candidate, rejected)
            except FileExistsError:
                if read_bytes(rejected) != resp:
                    raise Refused(505, "digest_mismatch", 8, id=a.id, tsa=a.tsa)
            reason = rec.get("parse_error") or checked["reason"]
            L.event(event="tsa_rejected", id=a.id, **rec, verifier=checked["verifier"],
                    oracle=checked["oracle"], reason=reason)
            raise Refused(505, "digest_mismatch", 8, id=a.id, tsa=a.tsa, detail=reason,
                          rejected_blake3=rec["tsr_blake3"])

        meta = os.path.join(stage, f"{a.tsa}.json")
        write_once(meta, (json.dumps(rec, indent=2, sort_keys=True) + "\n").encode())
        with registration_lock(L, exclusive=True):
            not_yet_sealed()  # It may have been admitted while the authority answered.
            # The .tsr is the publication point. Recover unfinished sidecars only while it is absent.
            os.replace(chain_path, os.path.join(d, f"{a.tsa}.chain.pem"))
            os.replace(meta, os.path.join(d, f"{a.tsa}.json"))
            os.link(candidate, tsr)
            L.event(event="timestamped", id=a.id, **rec)
    return rec


def verify_receipt(L, rid, tsa_id, body_bytes, imprint_alg, data_path=None, receipt_dir=None):
    """Both verifiers over the archived bytes. The receipt counts only when both say verified."""
    d = receipt_dir or L.receipt_dir(rid)
    tsr = os.path.join(d, f"{tsa_id}.tsr")
    tok_raw = read_bytes(tsr)
    chain_path = os.path.join(d, f"{tsa_id}.chain.pem")
    chain = tv.pem_certs(read_bytes(chain_path).decode()) if os.path.isfile(chain_path) else []
    tsq_path = os.path.join(d, f"{tsa_id}.tsq")
    tsq = read_bytes(tsq_path) if os.path.isfile(tsq_path) else None
    ours = tv.verify(tok_raw, body_bytes, L.anchors(tsa_id), chain, imprint_alg, tsq)
    at = Decimal(ours["gen_time_epoch"]) if ours.get("gen_time_epoch") else None
    oracle = oracle_verify(tsr, data_path or L.body_path(rid), L.p(L.tsa(tsa_id)["anchor"]), chain_path, at, cwd=L.root)
    agree = ours["verified"] == oracle["verified"]
    return {"tsa": tsa_id, "token_blake3": b3(tok_raw), "token_sha256": hashlib.sha256(tok_raw).hexdigest(),
            "gen_time": ours.get("gen_time"), "accuracy_s": ours.get("accuracy_s"), "imprint_alg": ours.get("imprint_alg"),
            "policy": ours.get("policy"), "signature_alg": ours.get("signature_alg"),
            "anchor_spki_sha256": ours.get("anchor_spki_sha256"), "verifier": ours["verified"],
            "verifier_reason": ours["reason"], "oracle": oracle["verified"], "oracle_detail": oracle["detail"],
            "agree": agree, "verified": ours["verified"] and oracle["verified"],
            "reason": "" if ours["verified"] and oracle["verified"] else
            ("verifier and oracle disagree" if not agree else ours["reason"] or oracle["detail"])}


def cmd_verify(a, L):
    """Both verifiers on every receipt of one registration, over its body or over `--data` (e.g. a flipped copy).
    Exit 8 when any receipt fails or the verifiers disagree; with --expect-fail, exit 8 when any receipt verifies."""
    require_pinned_oracle(L.format())
    body = json.loads(read_bytes(L.body_path(a.id)))
    data_path = a.data or L.body_path(a.id)
    data = read_bytes(data_path)
    d = L.receipt_dir(a.id)
    out = []
    for tid in sorted(f[:-4] for f in os.listdir(d) if f.endswith(".tsr")):
        r = verify_receipt(L, a.id, tid, data, body["imprint_alg"], data_path=data_path)
        out.append({k: r[k] for k in ("tsa", "verified", "verifier", "oracle", "agree", "reason", "gen_time",
                                      "token_blake3")})
    L.event(event="verified", id=a.id, data=no_abs_paths(os.path.relpath(data_path, L.root), L.root), data_blake3=b3(data),
            expect_fail=a.expect_fail, receipts=out)
    bad = [r for r in out if not r["agree"] or (r["verified"] if a.expect_fail else not r["verified"])]
    if bad or not out:
        raise Refused(505, "digest_mismatch", 8, id=a.id, receipts=out, expect_fail=a.expect_fail)
    return {"id": a.id, "receipts": out, "expect_fail": a.expect_fail}


def public_commit(commit, remote, branch, paths, root):
    """True when `commit` is reachable from the remote-tracking branch and holds `paths` with their current bytes."""
    def git(*args, **kw):
        return subprocess.run(["git", "-C", root, *args], capture_output=True, **kw)
    if git("cat-file", "-e", f"{commit}^{{commit}}").returncode:
        return False, "commit not found"
    if git("merge-base", "--is-ancestor", commit, f"refs/remotes/{remote}/{branch}").returncode:
        return False, f"commit is not on {remote}/{branch}"
    top = git("rev-parse", "--show-toplevel", text=True).stdout.strip()
    for p in paths:
        rel = os.path.relpath(os.path.realpath(p), os.path.realpath(top))
        got = git("show", f"{commit}:{rel}")
        if got.returncode or got.stdout != read_bytes(p):
            return False, f"commit does not hold {rel} as archived"
    return True, ""


def committed_paths(L, rid):
    d = L.receipt_dir(rid)
    toks = sorted(os.path.join(d, f) for f in os.listdir(d) if f.endswith(".tsr")) if os.path.isdir(d) else []
    return [L.body_path(rid)] + toks


def cmd_index(a, L):
    ok, why = public_commit(a.commit, a.remote, a.branch, committed_paths(L, a.id), L.root)
    if not ok:
        raise Refused(505, "digest_mismatch", 8, id=a.id, commit=a.commit, detail=why)
    if any(r["id"] == a.id for r in read_jsonl(L.p("commit_index.jsonl"))):
        raise Refused(902, "write_once_exists", 2, id=a.id, hint="one commit hash per registration")
    rec = {"id": a.id, "commit": a.commit, "remote": f"{a.remote}/{a.branch}"}
    append_line(L.p("commit_index.jsonl"), rec)
    L.event(event="indexed", **rec)
    return rec


def latest_issuance(receipt, tsa):
    """Use the signed accuracy whenever the token declares one (§52.4)."""
    if receipt["accuracy_s"] is None:
        accuracy, source = tsa["accuracy_fallback_s"], tsa["accuracy_source"]
    else:
        accuracy, source = receipt["accuracy_s"], "token"
    seconds = Decimal(accuracy)
    if not seconds.is_finite() or seconds < 0:
        raise Refused(902, "input_schema_unsupported", 5, detail="a TSA accuracy bound must be finite and nonnegative")
    return {"accuracy_used_s": accuracy, "accuracy_source": source,
            "latest_issuance": tv.epoch_to_iso(epoch(receipt["gen_time"]) + seconds)}


def independent_pair(authorities):
    """At least two authorities must differ in TSA id, operator and root key."""
    return any(a[0] != b[0] and a[1] != b[1] and a[2] != b[2]
               for i, a in enumerate(authorities) for b in authorities[i + 1:])


def compute_admission(L, rid, remote, branch):
    """The envelope as a pure function of the archived files (the check recomputes it)."""
    fmt = L.format()
    ents = L.entries()
    seq = next((e["seq"] for e in ents if e["id"] == rid), None)
    if seq is None:
        raise Refused(506, "input_missing_or_unreadable", 5, id=rid, detail="not in ledger.jsonl")
    data = read_bytes(L.body_path(rid))
    if commitment_id(data) != rid:
        raise Refused(505, "digest_mismatch", 8, id=rid, expected=rid, observed=commitment_id(data))
    body = json.loads(data)
    validate_body(body, fmt)
    reasons = []
    alg_ok = body["imprint_alg"] == L.imprint_alg_at(seq)
    if not alg_ok:
        reasons.append(f"imprint algorithm {body['imprint_alg']} is not {L.imprint_alg_at(seq)}, the one in force")
    d = L.receipt_dir(rid)
    tsa_ids = sorted(f[:-4] for f in os.listdir(d) if f.endswith(".tsr")) if os.path.isdir(d) else []
    receipts = []
    for tid in tsa_ids:
        r = verify_receipt(L, rid, tid, data, body["imprint_alg"])
        t = L.tsa(tid)
        if r["verified"]:
            r.update(latest_issuance(r, t))
        receipts.append(r)
    verified = [r for r in receipts if r["verified"]]
    authorities = [(r["tsa"], L.tsa(r["tsa"])["operator"], r["anchor_spki_sha256"]) for r in verified]
    if any(len(set(column)) < len(authorities) for column in zip(*authorities)):
        reasons.append("receipts from one TSA, operator or trust root count once")
    for r in receipts:
        if not r["verified"]:
            reasons.append(f"receipt {r['tsa']} does not count: {r['reason']}")
    idx = [x for x in read_jsonl(L.p("commit_index.jsonl")) if x["id"] == rid]
    commit = idx[0]["commit"] if idx else None
    public = False
    if commit:
        public, why = public_commit(commit, remote, branch, committed_paths(L, rid), L.root)
        if not public:
            reasons.append(f"commit hash {commit[:12]} does not count: {why}")
    else:
        reasons.append("no public commit hash is indexed")
    if independent_pair(authorities):
        policy = "TwoIndependentTsa"
    elif authorities and public:
        policy = "SingleTsaPlusGit"
    else:
        policy = "Insufficient"
    if policy == "SingleTsaPlusGit":
        reasons.append("SingleTsaPlusGit is the weaker guarantee and is never counted")
    proven = max([epoch(body["recorded"])] + [epoch(r["latest_issuance"]) for r in verified])
    cutoff = cutoff_of(body)
    late = proven >= cutoff
    if late:
        reasons.append("510 lookahead_violation (registration): the proven commit time is at or after the cutoff")
    lead = "Forecast" if proven < epoch(body["quantity"]["horizon"]["start"]) else "Nowcast"
    counted = policy == "TwoIndependentTsa" and public and not late and alg_ok
    env = {"schema": ENVELOPE_SCHEMA, "commitment_id": rid, "seq": seq, "receipts": receipts,
           "timestamp_policy": policy, "proven_commit_time": tv.epoch_to_iso(proven), "cutoff": tv.epoch_to_iso(cutoff),
           "lead": lead, "counted": counted, "commit_hash": commit if public else None,
           "verdict": "refused: 510 lookahead_violation (registration)" if late else
           ("counted" if counted else "stored, not counted"), "reasons": reasons,
           "oracle_version": fmt["oracle"]["version"], "verifier": "scripts/forecast/tsp_verify.py"}
    return env, late


def cmd_admit(a, L):
    require_pinned_oracle(L.format())
    with registration_lock(L, exclusive=True):  # No stamp arrives between the reading of the stamps and the envelope.
        if os.path.exists(L.envelope_path(a.id)):
            raise Refused(902, "write_once_exists", 2, path=L.envelope_path(a.id), hint="an envelope is written once")
        env, late = compute_admission(L, a.id, a.remote, a.branch)
        env["admitted_utc"] = iso(now())
        data = canonical(env)
        write_once(L.envelope_path(a.id), data)
    L.event(event="admitted", id=a.id, envelope=envelope_id(data), timestamp_policy=env["timestamp_policy"],
            counted=env["counted"], lead=env["lead"], proven_commit_time=env["proven_commit_time"],
            reasons=env["reasons"], receipts=[{k: r[k] for k in ("tsa", "verified", "reason", "agree")}
                                              for r in env["receipts"]])
    out = {"id": a.id, "envelope": envelope_id(data), **{k: env[k] for k in
           ("timestamp_policy", "counted", "lead", "proven_commit_time", "verdict", "reasons")}}
    if late:
        raise Refused(510, "lookahead_violation", 3, subcase="registration", **out)
    return out


def cmd_check(a, L):
    """The `forecast skeleton receipt verifier`."""
    problems, regs = [], []
    fmt = L.format()
    try:
        require_pinned_oracle(fmt)
    except Refused as e:
        problems.append({"code": e.code, "name": e.name, **e.kw})
        return finish(a, problems, regs, 2)
    integrity = False
    prev = fmt["genesis"]
    listed = set()
    # Snapshot membership under the writer lock. Expensive receipt verification runs after releasing it.
    with registration_lock(L, exclusive=False):
        entries = L.entries()
        reg_dir = L.p("registrations")
        on_disk = ({"blake3:" + f[:-5] for f in os.listdir(reg_dir) if f.endswith(".json")}
                   if os.path.isdir(reg_dir) else set())
    for expected_seq, e in enumerate(entries, 1):
        rid, seq = e["id"], e.get("seq")
        listed.add(rid)
        try:
            data = read_bytes(L.body_path(rid))
        except Refused:
            problems.append({"code": 506, "name": "input_missing_or_unreadable", "seq": seq, "id": rid,
                             "detail": "registration file missing: a removed record breaks the chain here"})
            integrity = True
            break
        got = commitment_id(data)
        body = json.loads(data)
        if got != rid:
            problems.append({"code": 505, "name": "digest_mismatch", "seq": seq, "link": "id",
                             "expected": rid, "observed": got, "detail": "an altered record"})
            integrity = True
            break
        if canonical(body) != data:
            problems.append({"code": 505, "name": "digest_mismatch", "seq": seq, "id": rid, "detail": "not canonical"})
            integrity = True
        if body.get("chain_prev") != prev:
            problems.append({"code": 505, "name": "digest_mismatch", "seq": seq, "id": rid, "link": "chain_prev",
                             "expected": prev, "observed": body.get("chain_prev"),
                             "detail": "the first bad link: a removed, reordered or inserted record"})
            integrity = True
            break
        if type(seq) is not int or seq != expected_seq:
            problems.append({"code": 505, "name": "digest_mismatch", "id": rid, "link": "seq",
                             "expected": expected_seq, "observed": seq})
            integrity = True
            break
        sha256 = hashlib.sha256(data).hexdigest()
        if sha256 != e.get("sha256"):
            problems.append({"code": 505, "name": "digest_mismatch", "id": rid, "link": "sha256",
                             "expected": sha256, "observed": e.get("sha256")})
            integrity = True
            break
        if fmt["declared_utc"] >= body["recorded"]:
            problems.append({"seq": seq, "id": rid, "detail": "registered before the format was declared"})
        prev = rid
        reg = {"seq": seq, "id": rid}
        if os.path.exists(L.envelope_path(rid)):
            stored = json.loads(read_bytes(L.envelope_path(rid)))
            try:
                env, _ = compute_admission(L, rid, a.remote, a.branch)
            except Refused as r:
                problems.append({"id": rid, **r.record()})
                integrity = integrity or r.exit_code == 8
                regs.append(reg)
                continue
            for r in env["receipts"]:
                if not r["agree"]:
                    problems.append({"code": 505, "name": "verifier_disagreement", "id": rid, "tsa": r["tsa"],
                                     "verifier": r["verifier"], "verifier_reason": r["verifier_reason"],
                                     "oracle": r["oracle"], "oracle_detail": r["oracle_detail"]})
                    integrity = True
            for k in ("timestamp_policy", "counted", "lead", "proven_commit_time", "commit_hash", "cutoff"):
                if stored.get(k) != env[k]:
                    problems.append({"code": 505, "name": "digest_mismatch", "id": rid, "field": k,
                                     "expected": env[k], "observed": stored.get(k),
                                     "detail": "the stored envelope does not match the archived bytes"})
                    integrity = True
            if [(r["tsa"], r["verified"], r["token_blake3"]) for r in stored.get("receipts", [])] != \
                    [(r["tsa"], r["verified"], r["token_blake3"]) for r in env["receipts"]]:
                problems.append({"code": 505, "name": "digest_mismatch", "id": rid, "field": "receipts",
                                 "detail": "the envelope's receipt set does not match the archived tokens"})
                integrity = True
            reg.update(envelope=envelope_id(read_bytes(L.envelope_path(rid))),
                       **{k: env[k] for k in ("timestamp_policy", "counted", "lead", "proven_commit_time")},
                       receipts=[{k: r[k] for k in ("tsa", "verified", "verifier", "oracle", "reason", "gen_time")}
                                 for r in env["receipts"]])
        regs.append(reg)
    for rid in sorted(on_disk - listed):
        problems.append({"code": 505, "name": "digest_mismatch", "id": rid,
                         "detail": "a registration file the chain does not list"})
        integrity = True
    return finish(a, problems, regs, 8 if integrity else (5 if problems else 0))


def finish(a, problems, regs, code):
    out = {"check": "forecast skeleton receipt verifier", "ledger": a.ledger, "exit": code, "problems": problems,
           "registrations": regs, "oracle": openssl_version(), "verifier": "scripts/forecast/tsp_verify.py"}
    if a.output:
        os.makedirs(os.path.dirname(os.path.abspath(a.output)), exist_ok=True)
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(out, indent=2, sort_keys=True) + "\n")
    print(json.dumps(out, sort_keys=True))
    raise SystemExit(code)


def cmd_report(a, L):
    lines = []
    idx = {x["id"]: x["commit"] for x in read_jsonl(L.p("commit_index.jsonl"))}
    for e in L.entries():
        rid = e["id"]
        body = json.loads(read_bytes(L.body_path(rid)))
        env = json.loads(read_bytes(L.envelope_path(rid))) if os.path.exists(L.envelope_path(rid)) else None
        files = committed_paths(L, rid)
        d = L.receipt_dir(rid)
        if os.path.isdir(d):
            files += sorted(entry.path for entry in os.scandir(d) if entry.is_file() and not entry.name.endswith(".tsr"))
        if env:
            files.append(L.envelope_path(rid))
        lines.append({
            "registration_id": rid, "seq": e["seq"], "chain_prev": body["chain_prev"], "recorded": body["recorded"],
            "imprint_alg": body["imprint_alg"], "body_sha256": e["sha256"],
            "receipts": [{k: (no_abs_paths(r[k], L.root, os.getcwd()) if isinstance(r.get(k), str) else r.get(k))
                          for k in ("tsa", "token_blake3", "gen_time", "accuracy_s", "accuracy_used_s",
                                    "accuracy_source", "imprint_alg", "verified", "verifier", "verifier_reason",
                                    "oracle", "oracle_detail", "reason")}
                         for r in (env or {}).get("receipts", [])],
            "commit_hash": idx.get(rid), "resolution": {"source_id": body["resolution"]["source_id"],
                                                        "release": body["resolution"]["release"]},
            "score": None, "timestamp_policy": (env or {}).get("timestamp_policy"),
            "counted": (env or {}).get("counted"), "lead": (env or {}).get("lead"),
            "proven_commit_time": (env or {}).get("proven_commit_time"),
            "envelope": envelope_id(read_bytes(L.envelope_path(rid))) if env else None,
            "files": {os.path.relpath(p, L.root): b3(read_bytes(p)) for p in files}})
    text = "".join(json.dumps(x, sort_keys=True) + "\n" for x in lines)
    if a.output:
        os.makedirs(os.path.dirname(os.path.abspath(a.output)), exist_ok=True)
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(text)
    return {"lines": len(lines), "output": a.output}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ledger", required=True, help="the ledger directory, e.g. forecasts/wk0")
    for f in ("--cores", "--mem-gb", "--wall-min"):
        ap.add_argument(f)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("init")
    s.add_argument("--ledger-name")
    s.add_argument("--tsas", help="a JSON list of TSAs (id, operator, url, anchor_url or anchor_file, "
                                  "accuracy_fallback_s, accuracy_source, anchor_name); default: the OPEN-RET-04 pair")
    s = sub.add_parser("register")
    s.add_argument("draft")
    s = sub.add_parser("timestamp")
    s.add_argument("id")
    s.add_argument("--tsa", required=True)
    s.add_argument("--url", help="override the declared TSA URL (tests only point this at a local responder)")
    for name in ("index", "admit", "check"):
        s = sub.add_parser(name)
        if name != "check":
            s.add_argument("id")
        if name == "index":
            s.add_argument("commit")
        s.add_argument("--remote", default=os.environ.get("FORL_PUBLIC_REMOTE", "origin"))
        s.add_argument("--branch", default=os.environ.get("FORL_PUBLIC_BRANCH", "main"))
        if name == "check":
            s.add_argument("--output")
    s = sub.add_parser("verify")
    s.add_argument("id")
    s.add_argument("--data", help="verify the receipts over this file instead of the body (e.g. a flipped copy)")
    s.add_argument("--expect-fail", action="store_true")
    s = sub.add_parser("report")
    s.add_argument("--output")
    a = ap.parse_args(argv)
    try:
        fa.declared_budget(a)
    except fa.Refusal as e:
        return e.code
    L = Ledger(a.ledger)
    try:
        out = {"init": cmd_init, "register": cmd_register, "timestamp": cmd_timestamp, "index": cmd_index,
               "admit": cmd_admit, "check": cmd_check, "report": cmd_report, "verify": cmd_verify}[a.cmd](a, L)
    except SystemExit as e:  # `check` prints its own output and exits with its code
        return e.code
    except Refused as e:
        print(json.dumps(e.record(), sort_keys=True))
        try:
            L.event(event="refused", cmd=a.cmd, **e.record())
        except OSError:
            pass
        return e.exit_code
    print(json.dumps(out, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
