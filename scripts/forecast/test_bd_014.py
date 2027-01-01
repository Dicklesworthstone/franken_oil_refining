#!/usr/bin/env python3
"""BD-014 tests: the forecast-ledger skeleton and the `forecast skeleton receipt verifier`.

No mocks of the cryptography or of git:
- Local time-stamping authorities are real `openssl ts -reply` responders behind a real HTTP server. They cover RSA,
  ECDSA P-384 and P-256, a second TSA sharing a root, one with a stated accuracy, and one whose certificate expires
  seconds after issuance.
- Commits go to a real git repository with a bare `origin`.
- The real DigiCert and FreeTSA tokens archived by the live e2e run are checked in `RealTokens`, from
  tests/fixtures/bd_014/real/.

Work files go to a fresh tests/.work/bd014-<utc>-<pid>/ directory; nothing is ever deleted. A planted variant is made
in a copy.
"""
import concurrent.futures
import contextlib
import datetime as dt
import hashlib
import http.server
import io
import json
import os
import random
import shutil
import subprocess
import sys
import threading
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import forl_forecast as fl  # noqa: E402
import tsp_verify as tv  # noqa: E402

OPENSSL = os.environ.get("FORL_OPENSSL", "openssl")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_014")
WORK = os.path.join(ROOT, "tests", ".work", f"bd014-{dt.datetime.now(dt.timezone.utc):%Y%m%dT%H%M%SZ}-{os.getpid()}")
with open(os.path.join(FIX, "sample_draft.json"), encoding="utf-8") as _fh:
    DRAFT = json.load(_fh)
BUDGET = {"FORL_JOB_CORES": "1", "FORL_JOB_MEM_GB": "1", "FORL_JOB_WALL_MIN": "10"}
GIT_ID = ["-c", "user.name=forl-test", "-c", "user.email=forl-test@example.invalid"]


def sh(*cmd, cwd=None):
    r = subprocess.run(cmd, capture_output=True, cwd=cwd)
    if r.returncode:
        raise RuntimeError(f"{' '.join(cmd)}: {r.stderr.decode()[-400:]}")
    return r.stdout


# ---------------------------------------------------------------------------------------------------------------
# A local PKI and TSA responders

EXT = """[tsa]
basicConstraints = CA:FALSE
keyUsage = critical, digitalSignature, nonRepudiation
extendedKeyUsage = critical, timeStamping
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid
[tsa_noncrit]
basicConstraints = CA:FALSE
extendedKeyUsage = timeStamping
subjectKeyIdentifier = hash
"""


def keyspec(kind):
    return ["-newkey", "rsa:2048"] if kind == "rsa" else ["-newkey", "ec", "-pkeyopt", f"ec_paramgen_curve:{kind}"]


class PKI:
    def __init__(self, d):
        self.d = d
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "ext.cnf"), "w") as fh:
            fh.write(EXT)
        self.sections = []

    def root(self, name, kind):
        k, c = (os.path.join(self.d, f"{name}.{x}") for x in ("key", "pem"))
        sh(OPENSSL, "req", "-x509", *keyspec(kind), "-nodes", "-keyout", k, "-out", c, "-subj", f"/O=FORL tests/CN={name}",
           "-days", "3650", "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign,cRLSign")
        return k, c

    def tsa(self, name, root, kind, digest="sha256", accuracy=None, not_after=None, ext="tsa"):
        rk, rc = root
        k, csr, c = (os.path.join(self.d, f"{name}.{x}") for x in ("key", "csr", "pem"))
        sh(OPENSSL, "req", "-new", *keyspec(kind), "-nodes", "-keyout", k, "-out", csr, "-subj", f"/O=FORL tests/CN={name}")
        validity = ["-not_after", not_after] if not_after else ["-days", "365"]
        sh(OPENSSL, "x509", "-req", "-in", csr, "-CA", rc, "-CAkey", rk, "-set_serial", str(random.randrange(1, 1 << 60)),
           *validity, "-extfile", os.path.join(self.d, "ext.cnf"), "-extensions", ext, "-out", c)
        with open(os.path.join(self.d, f"{name}.serial"), "w") as fh:
            fh.write("01\n")
        self.sections.append(f"""[ {name} ]
dir = {self.d}
serial = {self.d}/{name}.serial
crypto_device = builtin
signer_cert = {c}
certs = {rc}
signer_key = {k}
signer_digest = {digest}
default_policy = 1.3.6.1.4.1.99999.1
other_policies = 1.3.6.1.4.1.99999.2
digests = sha256, sha384, sha512
{"accuracy = " + accuracy if accuracy else ""}
clock_precision_digits = 0
ordering = no
tsa_name = no
ess_cert_id_chain = no
ess_cert_id_alg = sha256
""")
        self.write_cnf()
        return c

    def write_cnf(self):
        with open(os.path.join(self.d, "tsa.cnf"), "w") as fh:
            fh.write("[ tsa ]\ndefault_tsa = local-a\n\n" + "\n".join(self.sections))


class Responder(http.server.BaseHTTPRequestHandler):
    pki = None
    count = [0]
    unavailable = set()

    def do_POST(self):
        section = self.path.strip("/")
        n = int(self.headers.get("Content-Length", 0))
        q = self.rfile.read(n)
        self.count[0] += 1
        base = os.path.join(self.pki.d, f"req-{self.count[0]}-{section}")
        with open(base + ".tsq", "wb") as fh:
            fh.write(q)
        if section == "malformed" or section in self.unavailable:
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"service temporarily unavailable")
            return
        r = subprocess.run([OPENSSL, "ts", "-reply", "-config", os.path.join(self.pki.d, "tsa.cnf"), "-section", section,
                            "-queryfile", base + ".tsq", "-out", base + ".tsr"], capture_output=True)
        if r.returncode:
            self.send_response(500)
            self.end_headers()
            return
        with open(base + ".tsr", "rb") as fh:
            body = fh.read()
        self.send_response(200)
        self.send_header("Content-Type", "application/timestamp-reply")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *a):
        pass


S = {}


def setUpModule():
    os.environ.update(BUDGET)
    tv.curve_self_test()
    pki = PKI(os.path.join(WORK, "pki"))
    ra, rb, rc = pki.root("root-a", "rsa"), pki.root("root-b", "P-384"), pki.root("root-c", "P-256")
    pki.tsa("local-a", ra, "rsa")
    pki.tsa("local-a2", ra, "rsa")  # a second TSA under root A: not independent of local-a
    pki.tsa("local-b", rb, "P-384", digest="sha384")
    pki.tsa("local-c", rc, "P-256", accuracy="secs:60")
    soon = (dt.datetime.now(dt.timezone.utc) + dt.timedelta(seconds=20)).strftime("%Y%m%d%H%M%SZ")
    pki.tsa("local-x", rb, "P-384", digest="sha384", not_after=soon)  # expires seconds after issuance
    pki.tsa("local-wrong", rc, "P-256")  # signs under root C, but its declared anchor is root A: never verifies
    Responder.pki = pki
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Responder)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    S.update(pki=pki, srv=srv, port=srv.server_address[1], roots={"a": ra[1], "b": rb[1], "c": rc[1]})


def tearDownModule():
    S["srv"].shutdown()
    S["srv"].server_close()


def tsas_file(d, names):
    roots = {"local-a": ("a", "Test Operator A"), "local-a2": ("a", "Test Operator A"), "local-b": ("b", "Test Operator B"),
             "local-c": ("c", "Test Operator C"), "local-x": ("b", "Test Operator X"), "local-wrong": ("a", "Test Operator W")}
    out = [{"id": n, "operator": roots[n][1], "url": f"http://127.0.0.1:{S['port']}/{n}",
            "anchor_file": S["roots"][roots[n][0]], "anchor_name": n, "accuracy_fallback_s": "2",
            "accuracy_source": "test declaration"} for n in names]
    p = os.path.join(d, "tsas.json")
    with open(p, "w") as fh:
        json.dump(out, fh)
    return p


# ---------------------------------------------------------------------------------------------------------------
# Helpers

def cli(ledger, *args):
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        code = fl.main(["--ledger", ledger, *args])
    lines = [l for l in buf.getvalue().splitlines() if l.strip()]
    return code, (json.loads(lines[-1]) if lines else {})


_n = [0]


class Env:
    """A git repository with a bare origin, holding one ledger."""

    def __init__(self, tsas=("local-a", "local-b", "local-a2", "local-c", "local-x", "local-wrong")):
        while True:  # skip numbers a second copy of this module took (test_bd_015 imports it as `test_bd_014`)
            _n[0] += 1
            self.d = os.path.join(WORK, f"case-{_n[0]:03d}")
            if not os.path.exists(self.d):
                break
        self.origin, self.repo = os.path.join(self.d, "origin.git"), os.path.join(self.d, "repo")
        os.makedirs(self.d)
        sh("git", "init", "-q", "--bare", "-b", "main", self.origin)
        sh("git", "init", "-q", "-b", "main", self.repo)
        sh("git", "-C", self.repo, "remote", "add", "origin", self.origin)
        self.ledger = os.path.join(self.repo, "forecasts", "wk0")
        code, out = cli(self.ledger, "init", "--ledger-name", "forecasts/wk0", "--tsas", tsas_file(self.d, tsas))
        assert code == 0, out
        self.commit_push([self.ledger], "format")

    def commit_push(self, paths, msg):
        sh("git", "-C", self.repo, "add", *paths)
        sh("git", "-C", self.repo, *GIT_ID, "commit", "-q", "-m", msg)
        sh("git", "-C", self.repo, "push", "-q", "origin", "main")
        return sh("git", "-C", self.repo, "rev-parse", "HEAD").decode().strip()

    def draft(self, **changes):
        d = json.loads(json.dumps(DRAFT))
        for k, v in changes.items():
            if v is None:
                d.pop(k, None)
            else:
                d[k] = v
        _n[0] += 1
        p = os.path.join(self.d, f"draft-{_n[0]}.json")
        with open(p, "w") as fh:
            json.dump(d, fh)
        return p

    def register(self, **changes):
        code, out = cli(self.ledger, "register", self.draft(**changes))
        assert code == 0, out
        return out["id"]

    def stamp(self, rid, *tsas):
        for t in tsas:
            code, out = cli(self.ledger, "timestamp", rid, "--tsa", t)
            assert code == 0, out

    def publish(self, rid):
        h = self.commit_push([self.ledger], f"registration {rid[:20]}")
        code, out = cli(self.ledger, "index", rid, h)
        assert code == 0, out
        return h

    def env(self, rid):
        with open(fl.Ledger(self.ledger).envelope_path(rid), "rb") as fh:
            return json.loads(fh.read())

    def copy(self):
        """A copy of the whole case for a planted variant (the original stays as it was)."""
        k = 1
        while os.path.exists(d := f"{self.d}-copy{k}"):  # named after its own case, so two module copies never collide
            k += 1
        shutil.copytree(self.d, d, symlinks=True)
        c = object.__new__(Env)
        c.d, c.origin, c.repo = d, os.path.join(d, "origin.git"), os.path.join(d, "repo")
        c.ledger = os.path.join(c.repo, "forecasts", "wk0")
        sh("git", "-C", c.repo, "remote", "set-url", "origin", c.origin)
        return c


class Clock:
    def __init__(self, t):
        self.t = t

    def __enter__(self):
        self.saved = fl.now
        fl.now = lambda: self.t

    def __exit__(self, *a):
        fl.now = self.saved


def body_bytes(e, rid):
    with open(fl.Ledger(e.ledger).body_path(rid), "rb") as fh:
        return fh.read()


# ---------------------------------------------------------------------------------------------------------------

class Ledger(unittest.TestCase):

    def test_happy_path_two_independent_tsas_counted(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        h = e.publish(rid)
        code, out = cli(e.ledger, "admit", rid)
        self.assertEqual(code, 0, out)
        env = e.env(rid)
        self.assertEqual((env["timestamp_policy"], env["counted"], env["lead"], env["commit_hash"]),
                         ("TwoIndependentTsa", True, "Forecast", h))
        for r in env["receipts"]:
            self.assertTrue(r["verifier"] and r["oracle"] and r["agree"], r)
            self.assertEqual(r["accuracy_source"], "test declaration")  # tokens with no accuracy use the declared one
        data = body_bytes(e, rid)
        self.assertEqual(fl.commitment_id(data), rid)
        self.assertNotIn(b'"lead"', data)
        e.commit_push([e.ledger], "admission")
        code, chk = cli(e.ledger, "check")
        self.assertEqual(code, 0, chk)
        self.assertEqual(chk["check"], "forecast skeleton receipt verifier")
        code, rep = cli(e.ledger, "report", "--output", os.path.join(e.d, "forecast.jsonl"))
        # no record carries an absolute local path (OpenSSL's messages name files; the oracle runs from the root)
        for dirpath, _, files in os.walk(e.ledger):
            for f in files:
                with open(os.path.join(dirpath, f), "rb") as fh:
                    blob = fh.read()
                for prefix in (ROOT, os.path.realpath(ROOT), os.path.expanduser("~")):
                    self.assertNotIn(prefix.encode(), blob, os.path.join(dirpath, f))
        with open(os.path.join(e.d, "forecast.jsonl"), "rb") as fh:
            self.assertNotIn(os.path.expanduser("~").encode(), fh.read())
        with open(os.path.join(e.d, "forecast.jsonl")) as fh:
            line = json.loads(fh.readline())
        self.assertEqual((line["registration_id"], line["commit_hash"], line["score"], line["counted"]), (rid, h, None, True))
        self.assertEqual({r["tsa"] for r in line["receipts"]}, {"local-a", "local-b"})

    def test_flipped_byte_fails_verification_and_breaks_the_id(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        e.publish(rid)
        L = fl.Ledger(e.ledger)
        data = bytearray(body_bytes(e, rid))
        data[len(data) // 2] ^= 0x01
        for t in ("local-a", "local-b"):
            with open(os.path.join(L.receipt_dir(rid), f"{t}.tsr"), "rb") as fh:
                tok = fh.read()
            r = tv.verify(tok, bytes(data), L.anchors(t), imprint_alg="sha256")
            self.assertFalse(r["verified"])
            self.assertIn("imprint", r["reason"])
        c = e.copy()
        with open(fl.Ledger(c.ledger).body_path(rid), "wb") as fh:
            fh.write(bytes(data))
        code, out = cli(c.ledger, "admit", rid)
        self.assertEqual((code, out["code"], out["name"]), (8, 505, "digest_mismatch"))
        code, chk = cli(c.ledger, "check")
        self.assertEqual(code, 8)
        self.assertEqual(chk["problems"][0]["link"], "id")
        self.assertEqual(chk["problems"][0]["expected"], rid)

    def test_wrong_tsa_certificate_chain_fails(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        L = fl.Ledger(e.ledger)
        data = body_bytes(e, rid)
        with open(os.path.join(L.receipt_dir(rid), "local-a.tsr"), "rb") as fh:
            tok = fh.read()
        r = tv.verify(tok, data, L.anchors("local-b"), imprint_alg="sha256")
        self.assertFalse(r["verified"])
        o = fl.oracle_verify(os.path.join(L.receipt_dir(rid), "local-a.tsr"), L.body_path(rid),
                             L.p(L.tsa("local-b")["anchor"]), None, None)
        self.assertFalse(o["verified"])

    def test_unverifiable_cms_does_not_count(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        L = fl.Ledger(e.ledger)
        path = os.path.join(L.receipt_dir(rid), "local-b.tsr")
        with open(path, "rb") as fh:
            good = fh.read()
        alg = tv.der_oid(tv.Token(good).sig_alg)  # the SignerInfo's ecdsa-with-SHA* OID, the last one in the token
        i = good.rfind(alg)
        self.assertGreater(i, 0)
        unsupported = bytearray(good)
        unsupported[i + len(alg) - 1] = 0x09  # becomes the unassigned 1.2.840.10045.4.3.9
        # The unassigned signature OID is a genuine differential case: OpenSSL 4.1.0 `ts -verify` ignores the
        # SignerInfo signatureAlgorithm for an EC key and verifies; the independent verifier refuses it. The receipt
        # counts only when both verify, so it does not count, and the check reports the disagreement (exit 8).
        for planted, why, oracle in ((bytes(unsupported), "unsupported", True),
                                     (good[:len(good) * 2 // 3], "unparseable", False)):
            c = e.copy()
            Lc = fl.Ledger(c.ledger)
            with open(os.path.join(Lc.receipt_dir(rid), "local-b.tsr"), "wb") as fh:
                fh.write(planted)
            c.publish(rid)
            code, out = cli(c.ledger, "admit", rid)
            self.assertEqual(code, 0, out)
            env = c.env(rid)
            bad = [r for r in env["receipts"] if r["tsa"] == "local-b"][0]
            self.assertFalse(bad["verified"])
            self.assertFalse(bad["verifier"])
            self.assertEqual((bad["oracle"], bad["agree"]), (oracle, not oracle))
            self.assertIn(why, bad["verifier_reason"])
            self.assertEqual((env["timestamp_policy"], env["counted"]), ("SingleTsaPlusGit", False))
            self.assertTrue(any(r.startswith("receipt local-b does not count") for r in env["reasons"]))
            self.assertEqual(fl.commitment_id(body_bytes(c, rid)), rid)  # the body never changes
            with open(Lc.p("events.jsonl")) as fh:
                ev = [json.loads(l) for l in fh if '"admitted"' in l][-1]
            self.assertIn({"tsa": "local-b", "verified": False, "reason": bad["reason"], "agree": not oracle},
                          ev["receipts"])
            c.commit_push([c.ledger], "admission")
            code, chk = cli(c.ledger, "check")
            self.assertEqual(code, 8 if oracle else 0, chk)
            if oracle:
                self.assertEqual([p["name"] for p in chk["problems"]], ["verifier_disagreement"])

    def test_differential_agreement_and_a_planted_disagreement_fails(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b", "local-c")
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        e.commit_push([e.ledger], "admission")
        code, chk = cli(e.ledger, "check")
        self.assertEqual(code, 0, chk)
        self.assertTrue(all(r["verifier"] == r["oracle"] for r in chk["registrations"][0]["receipts"]))
        saved = tv.verify

        def lying(*a, **k):
            r = saved(*a, **k)
            r["verified"] = not r["verified"]
            return r
        tv.verify = lying
        try:
            code, chk = cli(e.ledger, "check")
        finally:
            tv.verify = saved
        self.assertEqual(code, 8)
        self.assertTrue(any(p.get("name") == "verifier_disagreement" for p in chk["problems"]), chk)

    def test_imprint_algorithm_declared_recorded_and_enforced(self):
        e = Env()
        L = fl.Ledger(e.ledger)
        self.assertEqual(L.format()["imprint_alg"], "sha256")
        rid = e.register()
        self.assertEqual(json.loads(body_bytes(e, rid))["imprint_alg"], "sha256")
        # a hand-made record whose algorithm differs from the declared one, with no change record
        prev = rid
        body = dict(json.loads(body_bytes(e, rid)), imprint_alg="sha512", chain_prev=prev,
                    recorded=fl.iso(fl.now()))
        data = fl.canonical(body)
        rid2 = fl.commitment_id(data)
        fl.write_once(L.body_path(rid2), data)
        fl.append_line(L.p("ledger.jsonl"), {"seq": 2, "id": rid2, "sha256": hashlib.sha256(data).hexdigest()})
        e.stamp(rid2, "local-a", "local-b")
        e.publish(rid2)
        c = e.copy()
        code, out = cli(e.ledger, "admit", rid2)
        env = e.env(rid2)
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("TwoIndependentTsa", False))
        self.assertTrue(any("imprint algorithm sha512" in r for r in env["reasons"]), env["reasons"])
        self.assertTrue(all(r["imprint_alg"] == "sha512" and r["verified"] for r in env["receipts"]))
        # the same record with the change recorded before it counts
        fl.append_line(fl.Ledger(c.ledger).p("imprint_alg_changes.jsonl"),
                       {"from_seq": 2, "alg": "sha512", "reason": "test: a recorded change"})
        c.publish_extra = c.commit_push([c.ledger], "change record")
        code, out = cli(c.ledger, "admit", rid2)
        self.assertTrue(c.env(rid2)["counted"], c.env(rid2)["reasons"])
        # a record with no imprint algorithm at all is refused, never counted
        body3 = {k: v for k, v in body.items() if k != "imprint_alg"}
        with self.assertRaises(fl.Refused) as cm:
            fl.validate_body(body3, L.format())
        self.assertEqual(cm.exception.code, 902)

    def test_one_token_plus_commit_is_single_tsa_plus_git(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a")
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("SingleTsaPlusGit", False))
        self.assertIn("SingleTsaPlusGit is the weaker guarantee and is never counted", env["reasons"])

    def test_two_tokens_without_commit_hash_not_counted(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        self.assertEqual((env["timestamp_policy"], env["counted"], env["commit_hash"]), ("TwoIndependentTsa", False, None))
        self.assertIn("no public commit hash is indexed", env["reasons"])

    def test_unpushed_commit_is_not_public(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        sh("git", "-C", e.repo, "add", e.ledger)
        sh("git", "-C", e.repo, *GIT_ID, "commit", "-q", "-m", "local only")
        h = sh("git", "-C", e.repo, "rev-parse", "HEAD").decode().strip()
        code, out = cli(e.ledger, "index", rid, h)
        self.assertEqual((code, out["code"]), (8, 505))
        self.assertIn("not on origin/main", out["detail"])

    def test_same_root_tsas_are_not_independent(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-a2")
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        self.assertTrue(all(r["verified"] for r in env["receipts"]))
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("SingleTsaPlusGit", False))
        self.assertIn("receipts from one TSA, operator or trust root count once", env["reasons"])

    def test_recorded_equal_to_release_due_is_refused(self):
        e = Env()
        due = "2027-01-13T15:30:00.000000Z"
        with Clock(dt.datetime(2027, 1, 13, 15, 30, tzinfo=dt.timezone.utc)):
            code, out = cli(e.ledger, "register", e.draft(release_due=due))
        self.assertEqual((code, out["code"], out["name"], out["subcase"]), (3, 510, "lookahead_violation", "registration"))
        self.assertEqual(fl.Ledger(e.ledger).entries(), [])

    def test_post_start_receipt_makes_a_nowcast_without_touching_the_body(self):
        e = Env()
        start = fl.iso(fl.now() + dt.timedelta(seconds=30))  # local-c states accuracy 60 s, so its latest time is later
        rid = e.register(quantity=dict(DRAFT["quantity"], horizon={"start": start, "end": "2027-01-09T05:00:00Z"}))
        before = body_bytes(e, rid)
        e.stamp(rid, "local-a", "local-c")
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        self.assertEqual((env["lead"], env["counted"]), ("Nowcast", True))
        c = [r for r in env["receipts"] if r["tsa"] == "local-c"][0]
        self.assertEqual((c["accuracy_s"], c["accuracy_source"]), ("60", "token"))
        self.assertEqual(body_bytes(e, rid), before)
        self.assertTrue(all(r["verified"] for r in env["receipts"]))
        # a record that writes `lead` into the body after issuance fails imprint verification and never counts
        p = e.copy()
        Lp = fl.Ledger(p.ledger)
        planted = fl.canonical(dict(json.loads(before), lead="Forecast"))
        with open(Lp.body_path(rid), "wb") as fh:
            fh.write(planted)
        for t in ("local-a", "local-c"):
            with open(os.path.join(Lp.receipt_dir(rid), f"{t}.tsr"), "rb") as fh:
                self.assertFalse(tv.verify(fh.read(), planted, Lp.anchors(t))["verified"])
        code, chk = cli(p.ledger, "check")
        self.assertEqual(code, 8)
        self.assertEqual(chk["problems"][0]["code"], 505)

    def test_invalid_http_responses_preserve_evidence_and_allow_same_nonce_retry(self):
        e = Env()
        rid = e.register()
        L = fl.Ledger(e.ledger)
        d = L.receipt_dir(rid)
        url = f"http://127.0.0.1:{S['port']}"
        query = None
        for endpoint in ("malformed", "malformed", "local-wrong"):
            code, out = cli(e.ledger, "timestamp", rid, "--tsa", "local-a", "--url", url + "/" + endpoint)
            self.assertEqual((code, out["code"]), (8, 505), out)
            rejected = fl.read_bytes(os.path.join(d, "rejected", "local-a", out["rejected_blake3"][7:] + ".bin"))
            self.assertEqual(fl.b3(rejected), out["rejected_blake3"])
            for suffix in (".tsr", ".json", ".chain.pem"):
                self.assertFalse(os.path.exists(os.path.join(d, "local-a" + suffix)))
            current = fl.read_bytes(os.path.join(d, "local-a.tsq"))
            if query is not None:
                self.assertEqual(current, query)
            query = current
        e.stamp(rid, "local-a", "local-b")
        e.publish(rid)
        self.assertEqual(cli(e.ledger, "admit", rid)[0], 0)
        self.assertTrue(e.env(rid)["counted"])
        self.assertEqual(fl.read_bytes(os.path.join(d, "local-a.tsq")), query)
        report = os.path.join(e.d, "report.jsonl")
        code, out = cli(e.ledger, "report", "--output", report)
        self.assertEqual(code, 0, out)
        result, = fl.read_jsonl(report)
        self.assertTrue(result["counted"])
        self.assertIn(os.path.relpath(os.path.join(d, "local-a.tsr"), L.root), result["files"])
        events = fl.read_jsonl(L.p("events.jsonl"))
        self.assertEqual(sum(x["event"] == "tsa_rejected" for x in events), 3)

    def test_failed_receipt_leaves_single_tsa_and_the_body_unchanged(self):
        e = Env()
        rid = e.register()
        before = body_bytes(e, rid)
        e.stamp(rid, "local-a")
        code, out = cli(e.ledger, "timestamp", rid, "--tsa", "local-wrong")
        self.assertEqual((code, out["code"]), (8, 505))
        # Emulate a pre-validation ledger which stored wrong-anchor responses in the final slot.
        d = fl.Ledger(e.ledger).receipt_dir(rid)
        rejected = os.path.join(d, "rejected", "local-wrong", out["rejected_blake3"][7:] + ".bin")
        os.link(rejected, os.path.join(d, "local-wrong.tsr"))
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        weak = [r for r in env["receipts"] if r["tsa"] == "local-wrong"][0]
        self.assertFalse(weak["verified"])
        self.assertTrue(weak["agree"], weak)
        self.assertIn("chain", weak["verifier_reason"])
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("SingleTsaPlusGit", False))
        self.assertEqual(body_bytes(e, rid), before)
        ok = [r for r in env["receipts"] if r["tsa"] == "local-a"][0]
        self.assertTrue(ok["verified"])

    def test_scoring_contract_and_representation_refusals(self):
        e = Env()
        cases = [({"contract": None}, "scoring_contract_missing"),
                 ({"contract": {"representation": "quantiles"}}, "scoring_contract_missing"),
                 ({"dist": {"kind": "quantiles", "levels": ["0.05", "0.5", "0.95"], "values": ["90", "88", "92"]}},
                  "predictive_representation_malformed"),
                 ({"dist": {"kind": "categorical", "partition": "p1", "pmf": {"a": "0.5", "b": "0.47"}}},
                  "predictive_representation_malformed")]
        for change, name in cases:
            code, out = cli(e.ledger, "register", e.draft(**change))
            self.assertEqual((code, out["code"], out["name"]), (3, 213, name), change)
        self.assertEqual(fl.Ledger(e.ledger).entries(), [])
        code, out = cli(e.ledger, "register", e.draft(dist={"kind": "categorical", "partition": "p1",
                                                             "pmf": {"a": "0.53", "b": "0.47"}}))
        self.assertEqual(code, 0, out)

    def test_concurrent_entrants_extend_one_registration_chain(self):
        e = Env()
        drafts = [e.draft(segment={"entrant": i}) for i in range(8)]
        barrier = threading.Barrier(len(drafts))

        def register(path):
            barrier.wait(timeout=30)
            output = sh(sys.executable, os.path.join(HERE, "forl_forecast.py"),
                        "--ledger", e.ledger, "register", path)
            return json.loads(output)

        with concurrent.futures.ThreadPoolExecutor(len(drafts)) as executor:
            registrations = list(executor.map(register, drafts))
        entries = fl.Ledger(e.ledger).entries()
        self.assertEqual([row["seq"] for row in entries], list(range(1, len(drafts) + 1)))
        self.assertEqual({row["id"] for row in entries}, {row["id"] for row in registrations})
        self.assertEqual(cli(e.ledger, "check")[0], 0)

    def test_check_binds_sequence_and_indexed_body_hash(self):
        e = Env()
        e.register()
        L = fl.Ledger(e.ledger)
        row, = L.entries()
        for field, value in [("seq", 2), ("seq", True), ("sha256", "0" * 64)]:
            with self.subTest(field=field, value=value):
                cp = e.copy()
                with open(fl.Ledger(cp.ledger).p("ledger.jsonl"), "w") as fh:
                    fh.write(json.dumps({**row, field: value}) + "\n")
                code, report = cli(cp.ledger, "check")
                self.assertEqual((code, report["problems"][0]["link"]), (8, field))

    def test_chain_detects_removed_reordered_and_altered_records(self):
        e = Env()
        ids = [e.register() for _ in range(3)]
        code, chk = cli(e.ledger, "check")
        self.assertEqual(code, 0, chk)
        L = fl.Ledger(e.ledger)
        with open(L.p("ledger.jsonl")) as fh:
            lines = fh.readlines()
        # removed: the record and its line are gone, so the next link names the missing id
        c = e.copy()
        Lc = fl.Ledger(c.ledger)
        os.makedirs(os.path.join(c.d, "removed"))
        os.replace(Lc.body_path(ids[1]), os.path.join(c.d, "removed", "r.json"))
        with open(Lc.p("ledger.jsonl"), "w") as fh:
            fh.writelines([lines[0], lines[2]])
        code, chk = cli(c.ledger, "check")
        self.assertEqual(code, 8)
        self.assertEqual((chk["problems"][0]["link"], chk["problems"][0]["expected"], chk["problems"][0]["observed"]),
                         ("chain_prev", ids[0], ids[1]))
        # reordered
        c = e.copy()
        with open(fl.Ledger(c.ledger).p("ledger.jsonl"), "w") as fh:
            fh.writelines([lines[0], lines[2], lines[1]])
        code, chk = cli(c.ledger, "check")
        self.assertEqual((code, chk["problems"][0]["link"]), (8, "chain_prev"))
        # altered
        c = e.copy()
        Lc = fl.Ledger(c.ledger)
        body = json.loads(body_bytes(c, ids[2]))
        body["segment"] = {"kind": "altered"}
        with open(Lc.body_path(ids[2]), "wb") as fh:
            fh.write(fl.canonical(body))
        code, chk = cli(c.ledger, "check")
        self.assertEqual((code, chk["problems"][0]["link"], chk["problems"][0]["expected"]), (8, "id", ids[2]))

    def test_no_edit_path(self):
        e = Env()
        rid = e.register()
        before = body_bytes(e, rid)
        rid2 = e.register(dist=dict(DRAFT["dist"], values=["84.5", "87.5", "89.0", "90.5", "92.5"]),
                          replaces=None)
        self.assertNotEqual(rid, rid2)
        self.assertEqual(body_bytes(e, rid), before)
        rid3 = e.register(replaces=rid)
        self.assertEqual(json.loads(body_bytes(e, rid3))["replaces"], rid)
        with self.assertRaises(fl.Refused) as cm:
            fl.write_once(fl.Ledger(e.ledger).body_path(rid), b"{}")
        self.assertEqual(cm.exception.name, "write_once_exists")
        code, out = cli(e.ledger, "register", e.draft(replaces="blake3:" + "0" * 64))
        self.assertEqual(code, 5)
        e.stamp(rid, "local-a")
        code, out = cli(e.ledger, "timestamp", rid, "--tsa", "local-a")
        self.assertEqual((code, out["name"]), (2, "write_once_exists"))

    def test_canonical_encoding_and_id_properties(self):
        e = Env()
        rid = e.register()
        data = body_bytes(e, rid)
        body = json.loads(data)
        self.assertEqual(fl.canonical(json.loads(fl.canonical(body))), data)
        shuffled = json.dumps(dict(reversed(list(body.items()))), indent=3).encode()
        self.assertEqual(fl.canonical(json.loads(shuffled)), data)
        rnd = random.Random(14)
        for _ in range(12):
            i = rnd.randrange(len(data))
            b = bytearray(data)
            b[i] ^= 1 << rnd.randrange(8)
            self.assertNotEqual(fl.commitment_id(bytes(b)), rid)
        with self.assertRaises(fl.Refused):
            fl.canonical({"x": 0.1})
        self.assertNotEqual(fl.commitment_id(data), fl.envelope_id(data))

    def test_author_must_be_a_role_and_no_personal_data(self):
        e = Env()
        for author in ({"kind": "Agent", "id": "Jane Smith"}, {"kind": "Person", "id": "jsmith"},
                       {"kind": "Agent", "id": "jane@example.org"}):
            code, out = cli(e.ledger, "register", e.draft(author=author))
            self.assertEqual((code, out["name"]), (5, "author_not_role" if "@" not in author["id"] else "personal_data_refused"), author)
        code, out = cli(e.ledger, "register", e.draft(segment={"kind": "x", "contact": "someone@example.org"}))
        self.assertEqual((code, out["name"]), (5, "personal_data_refused"))
        code, out = cli(e.ledger, "register", e.draft(author={"kind": "ModelVersion", "id": "archetype-ensemble@0.1"}))
        self.assertEqual(code, 0, out)
        with open(fl.Ledger(e.ledger).p("events.jsonl")) as fh:
            self.assertNotIn("Jane Smith", fh.read())

    def test_unknown_schema_and_ledger_assigned_fields(self):
        e = Env()
        code, out = cli(e.ledger, "register", e.draft(recorded="2020-01-01T00:00:00Z"))
        self.assertEqual((code, out["code"]), (5, 902))
        code, out = cli(e.ledger, "register", e.draft(lead="Forecast"))
        self.assertEqual((code, out["code"]), (5, 902))
        body = dict(json.loads(fl.canonical(DRAFT)), schema="forl.forecast.v9")
        with self.assertRaises(fl.Refused) as cm:
            fl.validate_body(body, fl.Ledger(e.ledger).format())
        self.assertEqual((cm.exception.code, cm.exception.exit_code), (902, 5))

    def test_missing_anchor_is_506(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-b")
        c = e.copy()
        Lc = fl.Ledger(c.ledger)
        os.makedirs(os.path.join(c.d, "moved"))
        os.replace(Lc.p("tsa", "local-b", "anchor.pem"), os.path.join(c.d, "moved", "anchor.pem"))
        code, out = cli(c.ledger, "admit", rid)
        self.assertEqual((code, out["code"], out["name"]), (5, 506, "input_missing_or_unreadable"))

    def test_certificate_expiring_after_issuance_still_verifies(self):
        e = Env()
        rid = e.register()
        e.stamp(rid, "local-a", "local-x")
        L = fl.Ledger(e.ledger)
        with open(os.path.join(S["pki"].d, "local-x.pem")) as fh:
            x = tv.pem_certs(fh.read())[0]
        wait = float(x.not_after) - time.time() + 1.5
        if wait > 0:
            time.sleep(wait)
        e.publish(rid)
        cli(e.ledger, "admit", rid)
        env = e.env(rid)
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("TwoIndependentTsa", True), env["reasons"])
        tsr = os.path.join(L.receipt_dir(rid), "local-x.tsr")
        now_check = fl.oracle_verify(tsr, L.body_path(rid), L.p(L.tsa("local-x")["anchor"]),
                                     os.path.join(L.receipt_dir(rid), "local-x.chain.pem"), None)
        self.assertFalse(now_check["verified"])  # at today's time the certificate has expired

    def test_budget_undeclared_exits_2(self):
        saved = {k: os.environ.pop(k) for k in BUDGET}
        try:
            r = subprocess.run([sys.executable, os.path.join(HERE, "forl_forecast.py"), "--ledger",
                                os.path.join(WORK, "nobudget"), "check"], capture_output=True, text=True)
        finally:
            os.environ.update(saved)
        self.assertEqual(r.returncode, 2)
        self.assertEqual(json.loads(r.stdout)["code"], 919)

    def test_unpinned_oracle_is_refused(self):
        e = Env()
        rid = e.register()
        os.environ["FORL_OPENSSL"] = os.path.join(WORK, "no-such-openssl")
        try:
            code, out = cli(e.ledger, "timestamp", rid, "--tsa", "local-a")
        finally:
            os.environ.pop("FORL_OPENSSL")
        self.assertEqual((code, out["code"]), (5, 506))
        fmt_path = fl.Ledger(e.ledger).p("format.json")
        c = e.copy()
        with open(fmt_path) as fh:
            fmt = json.load(fh)
        fmt["oracle"]["version"] = "OpenSSL 0.0.0 (a different pin)"
        with open(fl.Ledger(c.ledger).p("format.json"), "w") as fh:
            json.dump(fmt, fh)
        code, out = cli(c.ledger, "timestamp", rid, "--tsa", "local-a")
        self.assertEqual((code, out["name"]), (2, "oracle_version_mismatch"))


class MadeUp(unittest.TestCase):
    """Tokens of made-up authorities, almost all with one thing wrong (make_time_stamp_cases.py). forl-ingest's verifier is held to the same ones."""

    def test_one_thing_wrong_is_enough(self):
        folder = os.path.join(ROOT, "crates", "forl-ingest", "tests", "fixtures", "time_stamps")

        def read(name):
            with open(os.path.join(folder, name), "rb") as fh:
                return fh.read()

        body, held = read("body.txt"), []
        for line in read("cases.tsv").decode().splitlines():
            name, root, verdict, why = line.split("\t")
            token = read(f"{name}.tsr")
            try:
                anchors = [c for c in tv.Token(token).certs if c.spki_digest() == root]
            except (ValueError, IndexError):
                anchors = []
            got = tv.verify(token, body, anchors)
            # P-256 is a curve that only this verifier knows.
            self.assertEqual(got["verified"], verdict == "holds" or name == "other_curve", f"{name}: {why}: {got['reason']}")
            held.append(got["verified"])
        self.assertEqual((sum(held), len(held)), (13, 51))


class RealTokens(unittest.TestCase):
    """The DigiCert and FreeTSA tokens archived by the live e2e run, with their chains, and planted variants."""

    def setUp(self):
        self.d = os.path.join(FIX, "real")
        with open(os.path.join(self.d, "manifest.json")) as fh:
            self.m = json.load(fh)
        with open(os.path.join(self.d, self.m["body"]), "rb") as fh:
            self.body = fh.read()

    def tok(self, name):
        with open(os.path.join(self.d, name), "rb") as fh:
            return fh.read()

    def anchors(self, tsa):
        with open(os.path.join(self.d, self.m["tsas"][tsa]["anchor"])) as fh:
            return tv.pem_certs(fh.read())

    def chain(self, tsa):
        with open(os.path.join(self.d, self.m["tsas"][tsa]["chain"])) as fh:
            return tv.pem_certs(fh.read())

    def oracle(self, name, tsa, data_path=None, anchor_tsa=None):
        t = self.m["tsas"][tsa]
        r = tv.verify(self.tok(name), self.body, self.anchors(tsa), self.chain(tsa))
        at = r.get("gen_time_epoch")
        return fl.oracle_verify(os.path.join(self.d, name), data_path or os.path.join(self.d, self.m["body"]),
                                os.path.join(self.d, self.m["tsas"][anchor_tsa or tsa]["anchor"]),
                                os.path.join(self.d, t["chain"]), None if at is None else int(float(at)))

    def test_manifest_digests(self):
        for name, digest in self.m["files"].items():
            with open(os.path.join(self.d, name), "rb") as fh:
                self.assertEqual("blake3:" + __import__("forl_archive").b3_bytes(fh.read()), digest, name)

    def test_each_real_token_verifies_with_both_verifiers(self):
        for tsa, t in self.m["tsas"].items():
            r = tv.verify(self.tok(t["token"]), self.body, self.anchors(tsa), self.chain(tsa), tsq_raw=self.tok(t["request"]))
            self.assertTrue(r["verified"], (tsa, r))
            self.assertTrue(self.oracle(t["token"], tsa)["verified"], tsa)

    def test_flipped_byte_and_wrong_chain_fail_with_both(self):
        flipped = os.path.join(WORK, "real-flipped.json")
        os.makedirs(WORK, exist_ok=True)
        b = bytearray(self.body)
        b[10] ^= 1
        with open(flipped, "wb") as fh:
            fh.write(bytes(b))
        other = {"digicert": "freetsa", "freetsa": "digicert"}
        for tsa, t in self.m["tsas"].items():
            self.assertFalse(tv.verify(self.tok(t["token"]), bytes(b), self.anchors(tsa), self.chain(tsa))["verified"])
            self.assertFalse(self.oracle(t["token"], tsa, data_path=flipped)["verified"])
            self.assertFalse(tv.verify(self.tok(t["token"]), self.body, self.anchors(other[tsa]))["verified"])
            self.assertFalse(self.oracle(t["token"], tsa, anchor_tsa=other[tsa])["verified"])

    def test_planted_variants_fail_closed(self):
        """Every planted variant is refused by the independent verifier, so its receipt never counts. The oracle's
        result is the one recorded in the manifest; where it accepts (an EC token's SignerInfo signature OID), that is
        the disagreement the check reports."""
        kinds = set()
        for p in self.m["planted"]:
            r = tv.verify(self.tok(p["file"]), self.body, self.anchors(p["tsa"]), self.chain(p["tsa"]))
            o = self.oracle(p["file"], p["tsa"])
            self.assertFalse(r["verified"], p)
            self.assertIn(p["expect"], r["reason"], p)
            self.assertEqual(o["verified"], p["oracle"], p)
            if p["kind"] != "sigoid":
                self.assertFalse(o["verified"], p)
            kinds.add((p["tsa"], p["kind"]))
        self.assertEqual(kinds, {(t, k) for t in self.m["tsas"] for k in ("sigoid", "truncated", "badsig")})


if __name__ == "__main__":
    unittest.main(verbosity=1)
