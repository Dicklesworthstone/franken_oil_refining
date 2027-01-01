#!/usr/bin/env python3
"""An independent RFC 3161 time-stamp token verifier (BD-014; plan §52.4, P1 ruling S2 G03-Q4).

The pinned `openssl ts -verify` is the verifier of record and the differential oracle. This module is the second,
independent implementation: it shares no code with OpenSSL. It is a Python 3.11+ stdlib DER and CMS parser with RSA
PKCS #1 v1.5 and ECDSA (P-256, P-384, P-521) signature checks, and it builds the certificate path itself. BD-049
ports it to `forl-ingest`, and the Rust crate stays [U] until it is admitted.

It fails closed. A token verifies only when every check below passes. Anything it cannot check makes the result
`verified: false` with a named reason, never `true`: an unknown algorithm, a structure that does not parse, a
missing certificate, an unsupported key form.

Checks:
  1. PKIStatus is granted (0) or grantedWithMods (1), and the token is a CMS SignedData over id-ct-TSTInfo.
  2. There is exactly one SignerInfo, and its signed attributes hold the content type and the message digest of
     the TSTInfo bytes.
  3. The ESS signing-certificate attribute (v1 or v2) names the signer certificate's hash, and its serial when
     present.
  4. The signer certificate's key verifies the signature over the DER SET of the signed attributes.
  5. The message imprint uses the declared hash algorithm and equals the hash of the committed bytes.
  6. The nonce equals the request's nonce, when the request is given.
  7. The signer certificate's Extended Key Usage is critical and is exactly id-kp-timeStamping. A Key Usage, if
     present, is digitalSignature and/or nonRepudiation.
  8. A path runs from the signer through CA certificates, each signature verified, to an archived trust anchor.
     Every certificate is valid at genTime, so a certificate that expires after issuance does not break an old
     token. A CA certificate may sign certificates, and at most as many stand below it as it allows. A critical
     extension that is not checked here makes the path unsupported.
"""
import datetime as dt
import hashlib
from decimal import Decimal

# ---------------------------------------------------------------------------------------------------------------
# DER

class DerError(ValueError):
    pass


class Unsupported(ValueError):
    pass


class Node:
    __slots__ = ("tag", "raw", "body", "_kids")

    def __init__(self, tag, raw, body):
        self.tag, self.raw, self.body, self._kids = tag, raw, body, None

    @property
    def constructed(self):
        return bool(self.tag & 0x20)

    @property
    def kids(self):
        if self._kids is None:
            if not self.constructed:
                raise DerError(f"tag 0x{self.tag:02x} is primitive")
            self._kids = parse_all(self.body)
        return self._kids


def _tlv(b, i):
    if i + 2 > len(b):
        raise DerError("truncated header")
    tag = b[i]
    if tag & 0x1F == 0x1F:
        raise DerError("high tag numbers are not used here")
    ln = b[i + 1]
    j = i + 2
    if ln & 0x80:
        n = ln & 0x7F
        if n == 0 or n > 4:
            raise DerError("indefinite or oversized length")
        if j + n > len(b):
            raise DerError("truncated length")
        ln = int.from_bytes(b[j:j + n], "big")
        j += n
    if j + ln > len(b):
        raise DerError("truncated value")
    return Node(tag, bytes(b[i:j + ln]), bytes(b[j:j + ln])), j + ln


def parse(b):
    node, end = _tlv(b, 0)
    if end != len(b):
        raise DerError("trailing bytes")
    return node


def parse_all(b):
    out, i = [], 0
    while i < len(b):
        node, i = _tlv(b, i)
        out.append(node)
    return out


def oid(node):
    if node.tag != 0x06:
        raise DerError("expected OBJECT IDENTIFIER")
    b = node.body
    if not b:
        raise DerError("empty OID")
    parts, v = [], 0
    for c in b:
        v = (v << 7) | (c & 0x7F)
        if not c & 0x80:
            parts.append(v)
            v = 0
    first = parts[0]
    head = [0, first] if first < 40 else [1, first - 40] if first < 80 else [2, first - 80]
    return ".".join(str(x) for x in head + parts[1:])


def integer(node):
    if node.tag != 0x02:
        raise DerError("expected INTEGER")
    return int.from_bytes(node.body, "big", signed=True)


def octets(node):
    if node.tag != 0x04:
        raise DerError("expected OCTET STRING")
    return node.body


def bitstring(node):
    if node.tag != 0x03 or not node.body or node.body[0] != 0:
        raise DerError("expected a BIT STRING with no unused bits")
    return node.body[1:]


def der_len(n):
    if n < 0x80:
        return bytes([n])
    b = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([0x80 | len(b)]) + b


def der(tag, body):
    return bytes([tag]) + der_len(len(body)) + body


def der_oid(dotted):
    nums = [int(x) for x in dotted.split(".")]
    out = bytearray([40 * nums[0] + nums[1]])
    for n in nums[2:]:
        chunk = [n & 0x7F]
        n >>= 7
        while n:
            chunk.append(0x80 | (n & 0x7F))
            n >>= 7
        out += bytes(reversed(chunk))
    return der(0x06, bytes(out))


def _time(node):
    s = node.body.decode("ascii")
    if not s.endswith("Z"):
        raise DerError("time without Z")
    s = s[:-1]
    if node.tag == 0x17:  # UTCTime YYMMDDHHMMSS
        yy = int(s[:2])
        s = str(2000 + yy if yy < 50 else 1900 + yy) + s[2:]
    elif node.tag != 0x18:
        raise DerError("expected a time")
    frac = Decimal(0)
    if "." in s:
        s, f = s.split(".", 1)
        frac = Decimal("0." + f)
    t = dt.datetime.strptime(s, "%Y%m%d%H%M%S").replace(tzinfo=dt.timezone.utc)
    return Decimal(int(t.timestamp())) + frac


def epoch_to_iso(e):
    whole = int(e)
    frac = e - whole
    t = dt.datetime.fromtimestamp(whole, dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
    return t + (str(frac)[1:].rstrip("0") if frac else "") + "Z"


# ---------------------------------------------------------------------------------------------------------------
# Algorithms

HASHES = {"1.3.14.3.2.26": "sha1", "2.16.840.1.101.3.4.2.1": "sha256", "2.16.840.1.101.3.4.2.2": "sha384",
          "2.16.840.1.101.3.4.2.3": "sha512"}
HASH_OID = {v: k for k, v in HASHES.items()}
RSA_SIG = {"1.2.840.113549.1.1.11": "sha256", "1.2.840.113549.1.1.12": "sha384", "1.2.840.113549.1.1.13": "sha512"}
RSA_ENC = "1.2.840.113549.1.1.1"
ECDSA_SIG = {"1.2.840.10045.4.3.2": "sha256", "1.2.840.10045.4.3.3": "sha384", "1.2.840.10045.4.3.4": "sha512"}
EC_KEY = "1.2.840.10045.2.1"
SIG_HASHES = ("sha256", "sha384", "sha512")  # SHA-1 and MD5 signatures are refused (fail closed)

CURVES = {
    "1.2.840.10045.3.1.7": dict(  # P-256
        p=0xffffffff00000001000000000000000000000000ffffffffffffffffffffffff,
        b=0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b,
        gx=0x6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296,
        gy=0x4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5,
        n=0xffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551),
    "1.3.132.0.34": dict(  # P-384
        p=0xfffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffeffffffff0000000000000000ffffffff,
        b=0xb3312fa7e23ee7e4988e056be3f82d19181d9c6efe8141120314088f5013875ac656398d8a2ed19d2a85c8edd3ec2aef,
        gx=0xaa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7,
        gy=0x3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f,
        n=0xffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973),
    "1.3.132.0.35": dict(  # P-521
        p=(1 << 521) - 1,
        b=0x0051953eb9618e1c9a1f929a21a0b68540eea2da725b99b315f3b8b489918ef109e156193951ec7e937b1652c0bd3bb1bf073573df883d2c34f1ef451fd46b503f00,
        gx=0x00c6858e06b70404e9cd9e3ecb662395b4429c648139053fb521f828af606b4d3dbaa14b5e77efe75928fe1dc127a2ffa8de3348b3c1856a429bf97e7e31c2e5bd66,
        gy=0x011839296a789a3bc0045c8a5fb42c7d1bd998f54449579b446817afbd17273e662c97ee72995ef42640c550b9013fad0761353c7086a272c24088be94769fd16650,
        n=0x01fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffa51868783bf2f966b7fcc0148f709a5d03bb5c9b8899c47aebb6fb71e91386409),
}


def _ec_add(P, Q, p):
    if P is None:
        return Q
    if Q is None:
        return P
    if P[0] == Q[0]:
        if (P[1] + Q[1]) % p == 0:
            return None
        lam = (3 * P[0] * P[0] - 3) * pow(2 * P[1], -1, p) % p  # a = -3 on every NIST prime curve
    else:
        lam = (Q[1] - P[1]) * pow(Q[0] - P[0], -1, p) % p
    x = (lam * lam - P[0] - Q[0]) % p
    return x, (lam * (P[0] - x) - P[1]) % p


def _ec_mul2(u1, G, u2, Q, p):
    """u1*G + u2*Q by Shamir's trick."""
    GQ = _ec_add(G, Q, p)
    R = None
    for i in range(max(u1.bit_length(), u2.bit_length()) - 1, -1, -1):
        R = _ec_add(R, R, p)
        b1, b2 = (u1 >> i) & 1, (u2 >> i) & 1
        if b1 and b2:
            R = _ec_add(R, GQ, p)
        elif b1:
            R = _ec_add(R, G, p)
        elif b2:
            R = _ec_add(R, Q, p)
    return R


def _on_curve(c, P):
    x, y = P
    return (y * y - (x * x * x - 3 * x + c["b"])) % c["p"] == 0


def curve_self_test():
    """Each curve's generator is on the curve and has order n. Run by the tests, so a wrong constant cannot pass."""
    for name, c in CURVES.items():
        G = (c["gx"], c["gy"])
        assert _on_curve(c, G), name
        assert _ec_mul2(c["n"], G, 0, G, c["p"]) is None, name


def ecdsa_verify(curve_oid, point, hname, data, sig_der):
    c = CURVES.get(curve_oid)
    if c is None:
        raise Unsupported(f"EC curve {curve_oid}")
    size = (c["p"].bit_length() + 7) // 8
    if len(point) != 1 + 2 * size or point[0] != 4:
        raise Unsupported("EC point is not uncompressed")
    Q = (int.from_bytes(point[1:1 + size], "big"), int.from_bytes(point[1 + size:], "big"))
    if not _on_curve(c, Q):
        return False
    seq = parse(sig_der)
    if seq.tag != 0x30 or len(seq.kids) != 2:
        return False
    r, s = integer(seq.kids[0]), integer(seq.kids[1])
    n = c["n"]
    if not (0 < r < n and 0 < s < n):
        return False
    h = hashlib.new(hname, data).digest()
    e = int.from_bytes(h, "big")
    if len(h) * 8 > n.bit_length():
        e >>= len(h) * 8 - n.bit_length()
    w = pow(s, -1, n)
    X = _ec_mul2(e * w % n, (c["gx"], c["gy"]), r * w % n, Q, c["p"])
    return X is not None and X[0] % n == r


def _digest_info(hname, h, with_null=True):
    alg = der_oid(HASH_OID[hname]) + (b"\x05\x00" if with_null else b"")
    return der(0x30, der(0x30, alg) + der(0x04, h))


def rsa_verify(key_der, hname, data, sig):
    seq = parse(key_der)
    n, e = integer(seq.kids[0]), integer(seq.kids[1])
    k = (n.bit_length() + 7) // 8
    if len(sig) != k or n.bit_length() < 2048:
        return False
    m = pow(int.from_bytes(sig, "big"), e, n)
    em = m.to_bytes(k, "big")
    h = hashlib.new(hname, data).digest()
    for with_null in (True, False):
        t = _digest_info(hname, h, with_null)
        if k < len(t) + 11:
            return False
        if em == b"\x00\x01" + b"\xff" * (k - len(t) - 3) + b"\x00" + t:
            return True
    return False


def verify_signature(spki, sig_alg, digest_alg, data, sig):
    """spki: the parsed SubjectPublicKeyInfo. sig_alg: signature algorithm OID; digest_alg: the hash name to use
    with plain rsaEncryption. Returns True or False; raises Unsupported for anything it cannot check."""
    key_alg = oid(spki.kids[0].kids[0])
    key = bitstring(spki.kids[1])
    if key_alg == RSA_ENC:
        if sig_alg in RSA_SIG:
            hname = RSA_SIG[sig_alg]
        elif sig_alg == RSA_ENC and digest_alg in SIG_HASHES:
            hname = digest_alg
        else:
            raise Unsupported(f"RSA signature algorithm {sig_alg}")
        return rsa_verify(key, hname, data, sig)
    if key_alg == EC_KEY:
        if sig_alg not in ECDSA_SIG:
            raise Unsupported(f"EC signature algorithm {sig_alg}")
        return ecdsa_verify(oid(spki.kids[0].kids[1]), key, ECDSA_SIG[sig_alg], data, sig)
    raise Unsupported(f"public key algorithm {key_alg}")


# ---------------------------------------------------------------------------------------------------------------
# Certificates

EKU = "2.5.29.37"
KU = "2.5.29.15"
BC = "2.5.29.19"
SKI = "2.5.29.14"
TIMESTAMPING = "1.3.6.1.5.5.7.3.8"


class Cert:
    def __init__(self, raw):
        self.raw = raw
        node = parse(raw)
        tbs, alg, sig = node.kids
        self.tbs_raw = tbs.raw
        self.sig_alg = oid(alg.kids[0])
        self.sig = bitstring(sig)
        f = tbs.kids
        i = 1 if f[0].tag == 0xA0 else 0
        self.serial = integer(f[i])
        self.issuer = f[i + 2].raw
        self.not_before, self.not_after = (_time(x) for x in f[i + 3].kids)
        self.subject = f[i + 4].raw
        self.spki = f[i + 5]
        self.ext = {}
        for x in f[i + 6:]:
            if x.tag == 0xA3:
                for e in x.kids[0].kids:
                    if oid(e.kids[0]) in self.ext:
                        raise DerError(f"extension {oid(e.kids[0])} twice")
                    crit = len(e.kids) == 3 and e.kids[1].tag == 0x01 and e.kids[1].body != b"\x00"
                    self.ext[oid(e.kids[0])] = (crit, octets(e.kids[-1]))

    def eku(self):
        if EKU not in self.ext:
            return False, []
        crit, val = self.ext[EKU]
        return crit, [oid(n) for n in parse(val).kids]

    def is_ca(self, below):
        """May it sign the certificate under it, with `below` others between that one and the signer's?"""
        if BC not in self.ext:
            return False
        kids = parse(self.ext[BC][1]).kids
        if not kids or kids[0].tag != 0x01 or kids[0].body == b"\x00":
            return False
        if len(kids) > 1 and integer(kids[1]) < below:
            return False
        if KU not in self.ext:
            return True
        bits = parse(self.ext[KU][1])
        return bits.tag == 0x03 and len(bits.body) > 1 and bool(bits.body[1] & 0x04)  # bit 5, keyCertSign

    def unknown_critical(self):
        return sorted(name for name, (critical, _) in self.ext.items() if critical and name not in (EKU, KU, BC))

    def key_usage_ok_for_tsa(self):
        if KU not in self.ext:
            return True
        bits = parse(self.ext[KU][1])
        val = int.from_bytes(bits.body[1:] or b"\x00", "big") if bits.tag == 0x03 else 0
        width = 8 * (len(bits.body) - 1)
        digital, nonrep = 1 << (width - 1), 1 << (width - 2)  # bit 0 and bit 1, counted from the left
        return bool(val & (digital | nonrep)) and not (val & ~(digital | nonrep))

    def ski(self):
        return parse(self.ext[SKI][1]).body if SKI in self.ext else None

    def spki_digest(self):
        return hashlib.sha256(self.spki.raw).hexdigest()


def pem_certs(text):
    import base64
    out, cur = [], None
    for line in text.splitlines():
        if line.startswith("-----BEGIN CERTIFICATE-----"):
            cur = []
        elif line.startswith("-----END CERTIFICATE-----"):
            out.append(Cert(base64.b64decode("".join(cur))))
            cur = None
        elif cur is not None:
            cur.append(line.strip())
    return out


def cert_pem(raw):
    import base64
    b = base64.b64encode(raw).decode()
    return "-----BEGIN CERTIFICATE-----\n" + "\n".join(b[i:i + 64] for i in range(0, len(b), 64)) + \
        "\n-----END CERTIFICATE-----\n"


# ---------------------------------------------------------------------------------------------------------------
# Time-stamp tokens

SIGNED_DATA = "1.2.840.113549.1.7.2"
TST_INFO = "1.2.840.113549.1.9.16.1.4"
A_CONTENT_TYPE = "1.2.840.113549.1.9.3"
A_MESSAGE_DIGEST = "1.2.840.113549.1.9.4"
A_SIGNING_CERT = "1.2.840.113549.1.9.16.2.12"
A_SIGNING_CERT_V2 = "1.2.840.113549.1.9.16.2.47"


class Token:
    """A parsed TimeStampResp, or a bare token (ContentInfo)."""

    def __init__(self, raw):
        top = parse(raw)
        first = top.kids[0]
        if first.tag == 0x30 and first.kids and first.kids[0].tag == 0x02:  # TimeStampResp: PKIStatusInfo first
            self.status = integer(first.kids[0])
            if len(top.kids) < 2:
                raise DerError(f"no token (PKIStatus {self.status})")
            ci = top.kids[1]
        else:
            self.status, ci = 0, top
        if oid(ci.kids[0]) != SIGNED_DATA:
            raise DerError("not a CMS SignedData")
        sd = ci.kids[1].kids[0]
        k = sd.kids
        self.digest_algs = [HASHES.get(oid(a.kids[0]), oid(a.kids[0])) for a in k[1].kids]
        enc = k[2]
        self.econtent_type = oid(enc.kids[0])
        self.econtent = octets(enc.kids[1].kids[0])
        self.certs, rest = [], k[3:]
        if rest and rest[0].tag == 0xA0:
            self.certs = [Cert(c.raw) for c in rest[0].kids if c.tag == 0x30]
            rest = rest[1:]
        if rest and rest[0].tag == 0xA1:
            rest = rest[1:]
        signers = rest[0].kids if rest else []
        if len(signers) != 1:
            raise DerError(f"{len(signers)} SignerInfos; RFC 3161 requires one")
        si = signers[0].kids
        self.sid = si[1]
        self.si_digest_alg = HASHES.get(oid(si[2].kids[0]), oid(si[2].kids[0]))
        j = 3
        if si[j].tag != 0xA0:
            raise DerError("no signed attributes")
        self.signed_attrs_der = b"\x31" + si[j].raw[1:]
        self.attrs = {oid(a.kids[0]): a.kids[1].kids for a in si[j].kids}
        if len(self.attrs) != len(si[j].kids):
            raise DerError("a signed attribute twice")
        self.sig_alg = oid(si[j + 1].kids[0])
        self.signature = octets(si[j + 2])
        t = parse(self.econtent).kids
        if integer(t[0]) != 1:
            raise Unsupported(f"TSTInfo version {integer(t[0])}")
        self.policy = oid(t[1])
        mi = t[2].kids
        self.imprint_alg = HASHES.get(oid(mi[0].kids[0]), oid(mi[0].kids[0]))
        self.imprint = octets(mi[1])
        self.serial = integer(t[3])
        self.gen_time = _time(t[4])
        self.accuracy, self.nonce = None, None
        for x in t[5:]:
            if x.tag == 0x30:  # Accuracy
                secs = Decimal(0)
                for a in x.kids:
                    if a.tag == 0x02:
                        secs += integer(a)
                    elif a.tag == 0x80:
                        secs += Decimal(int.from_bytes(a.body, "big")) / 1000
                    elif a.tag == 0x81:
                        secs += Decimal(int.from_bytes(a.body, "big")) / 1000000
                self.accuracy = secs
            elif x.tag == 0x02:
                self.nonce = integer(x)

    def signer(self, pool):
        if self.sid.tag == 0x30:  # IssuerAndSerialNumber
            iss, ser = self.sid.kids[0].raw, integer(self.sid.kids[1])
            hits = [c for c in pool if c.issuer == iss and c.serial == ser]
        elif self.sid.tag == 0x80:  # [0] SubjectKeyIdentifier
            hits = [c for c in pool if c.ski() == self.sid.body]
        else:
            raise DerError("unknown signer identifier")
        return hits[0] if hits else None


def request_nonce(tsq_raw):
    """The nonce of a TimeStampReq, or None."""
    for x in parse(tsq_raw).kids[2:]:
        if x.tag == 0x02:
            return integer(x)
    return None


def _ess_matches(tok, cert):
    if A_SIGNING_CERT_V2 in tok.attrs:
        ids = tok.attrs[A_SIGNING_CERT_V2][0].kids[0].kids
        first = ids[0].kids
        hname, i = "sha256", 0
        if first[0].tag == 0x30:
            hname = HASHES.get(oid(first[0].kids[0]))
            i = 1
            if hname is None:
                raise Unsupported("ESS certHash algorithm")
        want, rest = octets(first[i]), first[i + 1:]
    elif A_SIGNING_CERT in tok.attrs:
        first = tok.attrs[A_SIGNING_CERT][0].kids[0].kids[0].kids
        hname, want, rest = "sha1", octets(first[0]), first[1:]
    else:
        return False, "no ESS signing-certificate attribute"
    if hashlib.new(hname, cert.raw).digest() != want:
        return False, "ESS certHash does not name the signer certificate"
    if rest and integer(rest[0].kids[1]) != cert.serial:
        return False, "ESS issuerSerial does not name the signer certificate"
    return True, ""


def _path(signer, pool, anchors, at):
    """Walk from the signer to an anchor. Returns (ok, reason, path of subject names)."""
    anchor_keys = {(a.subject, a.spki.raw) for a in anchors}
    cur, path = signer, []
    for _ in range(10):
        if not (cur.not_before <= at <= cur.not_after):
            return False, "certificate not valid at genTime", path
        if cur.unknown_critical():
            raise Unsupported(f"critical extension {cur.unknown_critical()[0]}")
        path.append(cur)
        if (cur.subject, cur.spki.raw) in anchor_keys:
            return True, "", path
        if cur.subject == cur.issuer or sum(1 for c in path if c.raw == cur.raw) > 1:
            return False, "the chain ends at a root that is not an archived trust anchor", path
        cands = [c for c in anchors + pool if c.subject == cur.issuer]
        cands.sort(key=lambda c: (c.subject, c.spki.raw) not in anchor_keys)  # anchors first
        nxt = None
        for c in cands:
            try:
                if verify_signature(c.spki, cur.sig_alg, None, cur.tbs_raw, cur.sig):
                    nxt = c
                    break
            except Unsupported:
                continue
        if nxt is None:
            return False, "no issuer certificate verifies the chain", path
        if (nxt.subject, nxt.spki.raw) not in anchor_keys and not nxt.is_ca(len(path) - 1):
            return False, "an issuing certificate may not sign this one", path
        cur = nxt
    return False, "chain too long", path


def verify(token_raw, data, anchors, chain=(), imprint_alg="sha256", tsq_raw=None, digest=None):
    """Verify one RFC 3161 response or token over `data` (or over a precomputed `digest` of it) against archived
    trust anchors (a list of Cert). `chain` adds archived untrusted certificates. Returns a dict; `verified` is True only when every check passed."""
    out = {"verified": False, "reason": "", "verifier": "forl tsp_verify (python stdlib)"}
    try:
        tok = Token(token_raw)
        out.update(gen_time=epoch_to_iso(tok.gen_time), gen_time_epoch=str(tok.gen_time), policy=tok.policy,
                   imprint_alg=tok.imprint_alg, accuracy_s=None if tok.accuracy is None else str(tok.accuracy),
                   serial=hex(tok.serial), nonce=None if tok.nonce is None else hex(tok.nonce),
                   signature_alg=tok.sig_alg)
        if tok.status not in (0, 1):
            out["reason"] = f"PKIStatus {tok.status} is not granted"
            return out
        if tok.econtent_type != TST_INFO:
            out["reason"] = "eContentType is not id-ct-TSTInfo"
            return out
        ct = tok.attrs.get(A_CONTENT_TYPE)
        if not ct or oid(ct[0]) != TST_INFO:
            out["reason"] = "content-type attribute is not id-ct-TSTInfo"
            return out
        if tok.si_digest_alg not in SIG_HASHES:
            raise Unsupported(f"SignerInfo digest algorithm {tok.si_digest_alg}")
        md = tok.attrs.get(A_MESSAGE_DIGEST)
        if not md or octets(md[0]) != hashlib.new(tok.si_digest_alg, tok.econtent).digest():
            out["reason"] = "message-digest attribute does not match the TSTInfo"
            return out
        pool = list(tok.certs) + list(chain)
        signer = tok.signer(pool)
        if signer is None:
            out["reason"] = "signer certificate not found"
            return out
        ok, why = _ess_matches(tok, signer)
        if not ok:
            out["reason"] = why
            return out
        if not verify_signature(signer.spki, tok.sig_alg, tok.si_digest_alg, tok.signed_attrs_der, tok.signature):
            out["reason"] = "CMS signature does not verify"
            return out
        if tok.imprint_alg != imprint_alg:
            out["reason"] = f"imprint algorithm {tok.imprint_alg} is not the declared {imprint_alg}"
            return out
        if tok.imprint != (digest if digest is not None else hashlib.new(imprint_alg, data).digest()):
            out["reason"] = "message imprint does not match the committed bytes"
            return out
        if tsq_raw is not None and tok.nonce != request_nonce(tsq_raw):
            out["reason"] = "nonce does not match the request"
            return out
        crit, ekus = signer.eku()
        if not crit or ekus != [TIMESTAMPING]:
            out["reason"] = "signer Extended Key Usage is not critical id-kp-timeStamping only"
            return out
        if not signer.key_usage_ok_for_tsa():
            out["reason"] = "signer Key Usage is not digitalSignature/nonRepudiation"
            return out
        ok, why, path = _path(signer, pool, list(anchors), tok.gen_time)
        out["path_spki_sha256"] = [c.spki_digest() for c in path]
        if not ok:
            out["reason"] = why
            return out
        out["verified"] = True
        out["anchor_spki_sha256"] = path[-1].spki_digest()
        return out
    except Unsupported as e:
        out["reason"] = f"unsupported: {e}"
        return out
    except (DerError, IndexError, ValueError, KeyError, UnicodeDecodeError) as e:
        out["reason"] = f"unparseable: {type(e).__name__}: {e}"
        return out
