#!/usr/bin/env python3
"""Make time stamps by made-up authorities, each with one thing wrong, for forl-ingest's verifier (BD-049).

Usage: make_time_stamp_cases.py OUT        OUT is a new folder; FORL_OPENSSL names another openssl (3.4 or later)

The archived tokens are all good, so nothing in them shows that a certificate that had run out, or one that may not stamp
times, is refused. `openssl` makes the keys, the certificates and the signatures here. The keys are thrown away. OUT gets
one token for each case and `cases.tsv`: name, the digest of the root's key, what the verifier has to say, and why. A case
that has to hold must hold for `openssl ts -verify` and for `tsp_verify.py` as well, or this ends with exit 8.
"""
import datetime as dt
import hashlib
import os
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tsp_verify as tv  # noqa: E402

OPENSSL = os.environ.get("FORL_OPENSSL", "openssl")
BODY = b"a forecast that nobody made\n"
AT = dt.datetime(2026, 6, 15, 12, 0, 0)
CA = "basicConstraints=critical,CA:TRUE"
SIGNS = "keyUsage=critical,keyCertSign,cRLSign"
STAMPS = ["basicConstraints=CA:FALSE", "keyUsage=critical,digitalSignature", "extendedKeyUsage=critical,timeStamping"]
KEYS = {"P-384": ["ec", "-pkeyopt", "ec_paramgen_curve:P-384"], "P-256": ["ec", "-pkeyopt", "ec_paramgen_curve:P-256"],
        "rsa": ["rsa:2048"], "small": ["rsa:1536"]}


def run(*words):
    done = subprocess.run([OPENSSL, *map(str, words)], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"openssl {' '.join(map(str, words))}: {done.stderr[-600:]}")


class Authority:
    """Certificates that lead from a root to a signer. `parts` says what is otherwise in one of them."""

    def __init__(self, folder, key="P-384", between=1, **parts):
        self.folder, self.key, self.parts = folder, key, parts
        folder.mkdir()
        names = ["root", *(f"between{n}" for n in range(1, between + 1)), "signer"]
        for above, name in zip([None, *names], names):
            self.make(name, above)
            if name == "root":
                # The root's key under another name.
                (folder / "alias.key").write_bytes((folder / "root.key").read_bytes())
                run("req", "-x509", "-key", folder / "alias.key", "-out", folder / "alias.pem", "-subj", "/O=FORL made-up/CN=somebody else")
        self.root, self.signer, self.chain = folder / "root.pem", folder / "signer.pem", names[:-1]

    def make(self, name, above):
        own = self.parts.get(name, {})
        ways = own.get("ext", STAMPS if name == "signer" else [CA, SIGNS])
        kind = own.get("key", self.key)
        begins, ends = own.get("valid", (2025, 2027))
        given = self.folder / f"{name}.ext"
        given.write_text("\n".join(ways) + "\n")
        key, asked, made = (self.folder / f"{name}.{end}" for end in ("key", "csr", "pem"))
        run("req", "-new", "-newkey", *KEYS[kind], "-noenc", "-keyout", key, "-out", asked, "-subj", f"/O=FORL made-up/CN={name}")
        by = ["-signkey", key] if above is None else ["-CA", self.folder / f"{own.get('by', above)}.pem", "-CAkey", self.folder / f"{own.get('by', above)}.key"]
        run("x509", "-req", "-in", asked, *by, "-set_serial", str(1000 + len(name)), "-sha384", "-extfile", given, "-out", made,
            "-not_before", f"{begins}0101000000Z", "-not_after", f"{ends}0101000000Z")

    def stamp(self, content, digest="sha384", cades=True, kind="1.2.840.113549.1.9.16.1.4", more=()):
        """The signed time stamp, by `openssl cms`: `openssl ts` refuses to sign with most of these certificates."""
        what, chain, out = (self.folder / name for name in ("content.der", "chain.pem", "token.der"))
        what.write_bytes(content)
        chain.write_text("".join((self.folder / f"{name}.pem").read_text() for name in self.chain))
        run("cms", "-sign", "-binary", "-nodetach", "-nosmimecap", "-econtent_type", kind, "-in", what, "-outform", "DER", "-out", out,
            "-md", digest, "-signer", self.signer, "-inkey", self.folder / "signer.key", *more, "-certfile", chain, *(["-cades"] if cades else []))
        return out.read_bytes()

    def again(self, token, change=sorted, by=None, padding=None):
        """The token with other signed attributes, and signed again by the same key, or by that of `by`. `padding` makes the block that an RSA key
        signs from the digest."""
        kind, content = tv.parse(token).kids
        *before, signers = content.kids[0].kids
        version, who, digest, attributes, algorithm, _ = signers.kids[0].kids
        signed = b"".join(sorted(change([one.raw for one in attributes.kids])))
        data, made = self.folder / "attributes.der", self.folder / "signature.der"
        data.write_bytes(tv.der(0x31, signed))
        key = (by or self).folder / "signer.key"
        if padding:
            # Decrypting without padding is what signing is: the block to the power of the private exponent.
            data.write_bytes(padding(hashlib.sha256(tv.der(0x31, signed)).digest()))
            run("pkeyutl", "-decrypt", "-inkey", key, "-pkeyopt", "rsa_padding_mode:none", "-in", data, "-out", made)
        else:
            run("dgst", "-sha384", "-sign", key, "-out", made, data)
        parts = [version.raw, who.raw, digest.raw, tv.der(0xA0, signed), algorithm.raw, tv.der(0x04, made.read_bytes())]
        signers = tv.der(0x31, tv.der(0x30, b"".join(parts)))
        whole = tv.der(0x30, b"".join(one.raw for one in before) + signers)
        return tv.der(0x30, kind.raw + tv.der(0xA0, whole))


def attribute(name, value):
    return tv.der(0x30, tv.der_oid(name) + tv.der(0x31, value))


def info(body=BODY, digest="sha256", version=1, accuracy=b""):
    """A TSTInfo that says AT."""
    integer = lambda n: tv.der(0x02, n.to_bytes(n.bit_length() // 8 + 1, "big"))  # noqa: E731
    algorithm = tv.der(0x30, tv.der_oid(tv.HASH_OID[digest]) + b"\x05\x00")
    imprint = tv.der(0x30, algorithm + tv.der(0x04, hashlib.new(digest, body).digest()))
    when = tv.der(0x18, AT.strftime("%Y%m%d%H%M%SZ").encode())
    return tv.der(0x30, integer(version) + tv.der_oid("1.2.3.4") + imprint + integer(77) + when + accuracy)


def answer(token, status):
    return tv.der(0x30, tv.der(0x30, tv.der(0x02, bytes([status]))) + token)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True)
    (out / "body.txt").write_bytes(BODY)
    unknown, invalid, other = "CertificateUnknown", "SignatureInvalid", "ImprintMismatch"
    rows, wrong = [], 0
    with tempfile.TemporaryDirectory() as work:
        made = 0

        def authority(**parts):
            nonlocal made
            made += 1
            return Authority(pathlib.Path(work) / str(made), **parts)

        def case(name, verdict, why, by, token):
            nonlocal wrong
            (out / f"{name}.tsr").write_bytes(token)
            root = tv.pem_certs(by.root.read_text())[0]
            rows.append(f"{name}\t{root.spki_digest()}\t{verdict}\t{why}\n")
            bare = ["-token_in"] if tv.parse(token).kids[0].tag == 0x06 else []
            said = subprocess.run([OPENSSL, "ts", "-verify", *bare, "-in", out / f"{name}.tsr", "-data", out / "body.txt", "-CAfile", by.root,
                                   "-attime", str(int(AT.replace(tzinfo=dt.timezone.utc).timestamp()))], capture_output=True, text=True)
            theirs = [said.returncode == 0, tv.verify(token, BODY, [root])["verified"]]
            bad = verdict == "holds" and theirs != [True, True]
            wrong += bad
            print(f"{name:24} {verdict:19} openssl {theirs[0]!s:5} python {theirs[1]!s:5} {'WRONG' if bad else ''}")

        plain, rsa = authority(), authority(key="rsa")
        good = plain.stamp(info())
        case("p384", "holds", "ECDSA over P-384 all the way", plain, good)
        case("p384_sha512", "holds", "the same key with SHA-512", plain, plain.stamp(info(), digest="sha512"))
        case("p384_sha256", "holds", "the same key with SHA-256, shorter than its order", plain, plain.stamp(info(), digest="sha256"))
        case("rsa", "holds", "RSA all the way", rsa, rsa.stamp(info(), digest="sha256"))
        case("granted", "holds", "the whole answer of an authority", plain, answer(good, 0))
        case("granted_with_changes", "holds", "the same with status 1", plain, answer(good, 1))
        parts = tv.der(0x30, tv.der(0x02, b"\x01") + tv.der(0x80, b"\x01\xf4") + tv.der(0x81, b"\x07"))
        case("accuracy", "holds", "1.500007 seconds", plain, plain.stamp(info(accuracy=parts)))
        long = authority(between=2)
        case("two_between", "holds", "two certificates between signer and root", long, long.stamp(info()))
        limited = authority(between1={"ext": [CA + ",pathlen:0", SIGNS]})
        case("path_as_long_as_allowed", "holds", "none may stand below, and none does", limited, limited.stamp(info()))

        for name, why, part in [
            ("signer_ran_out", "the signer's certificate had ended", {"signer": {"valid": (2024, 2026)}}),
            ("signer_not_yet", "the signer's certificate had not begun", {"signer": {"valid": (2027, 2028)}}),
            ("between_ran_out", "a certificate on the way had ended", {"between1": {"valid": (2024, 2026)}}),
            ("root_ran_out", "the root's certificate had ended", {"root": {"valid": (2024, 2026)}}),
            ("purpose_not_critical", "the purpose is not critical", {"signer": {"ext": [*STAMPS[:2], "extendedKeyUsage=timeStamping"]}}),
            ("two_purposes", "the key does something else too", {"signer": {"ext": [*STAMPS[:2], "extendedKeyUsage=critical,timeStamping,codeSigning"]}}),
            ("other_purpose", "the key signs code", {"signer": {"ext": [*STAMPS[:2], "extendedKeyUsage=critical,codeSigning"]}}),
            ("no_purpose", "nothing says what the key is for", {"signer": {"ext": STAMPS[:2]}}),
            ("key_also_encrypts", "the key may encrypt", {"signer": {"ext": [STAMPS[0], "keyUsage=critical,digitalSignature,keyAgreement", STAMPS[2]]}}),
            ("key_may_not_sign", "the key may not sign", {"signer": {"ext": [STAMPS[0], "keyUsage=critical,keyAgreement", STAMPS[2]]}}),
            ("key_without_use", "the key may do nothing", {"signer": {"ext": [STAMPS[0], "2.5.29.15=critical,DER:03:02:07:00", STAMPS[2]]}}),
            ("between_only_length", "the one between has a length and no authority", {"between1": {"ext": ["2.5.29.19=critical,DER:30:03:02:01:05", SIGNS]}}),
            ("between_names_another", "the one between names another issuer, and the root's key signed it", {"between1": {"by": "alias"}}),
            ("between_no_authority", "the one between is no authority", {"between1": {"ext": ["basicConstraints=critical,CA:FALSE", SIGNS]}}),
            ("between_silent", "the one between does not say that it is one", {"between1": {"ext": [SIGNS]}}),
            ("between_may_not_sign", "the one between may not sign certificates", {"between1": {"ext": [CA, "keyUsage=critical,digitalSignature"]}}),
            ("signer_asks_for_more", "a critical extension that is not known", {"signer": {"ext": [*STAMPS, "1.2.3.4=critical,ASN1:NULL"]}}),
            ("between_asks_for_more", "the same in the one between", {"between1": {"ext": [CA, SIGNS, "1.2.3.4=critical,ASN1:NULL"]}}),
        ]:
            by = authority(**part)
            case(name, unknown, why, by, by.stamp(info()))
        by = authority(between=2, between1={"ext": [CA + ",pathlen:0", SIGNS]})
        case("path_too_long", unknown, "none may stand below, and one does", by, by.stamp(info()))
        # The certificates of another authority with the same names, handed in with the real root.
        forger = authority()
        (forger.folder / "root.pem").write_bytes(plain.root.read_bytes())
        case("same_names", unknown, "the names are right and the keys are not", plain, forger.stamp(info()))

        by = authority(signer={"key": "P-256"})
        case("other_curve", invalid, "a curve that is not known here", by, by.stamp(info(), digest="sha256"))
        by = authority(signer={"key": "small"})
        case("small_key", invalid, "an RSA key of 1,536 bits", by, by.stamp(info(), digest="sha256"))
        case("sha1", invalid, "a signature over SHA-1", rsa, rsa.stamp(info(), digest="sha1"))
        case("signer_not_named", invalid, "the signature does not say by which certificate", plain, plain.stamp(info(), cades=False))
        case("not_a_time_stamp", invalid, "signed as some other content", plain, plain.stamp(info(), kind="1.2.3.4"))
        second = ["-signer", rsa.signer, "-inkey", rsa.folder / "signer.key"]
        case("two_signers", invalid, "two signatures", plain, plain.stamp(info(), more=second))
        case("not_granted", invalid, "the authority refused, and there is a token all the same", plain, answer(good, 2))
        case("version_2", invalid, "a time stamp of a later version", plain, plain.stamp(info(version=2)))

        def signed(name, why, change):
            case(name, invalid, why, plain, plain.again(good, change))

        def without(name, *more):
            return lambda all_of: [one for one in all_of if tv.oid(tv.parse(one).kids[0]) != name] + list(more)

        kind, digest, named = tv.A_CONTENT_TYPE, tv.A_MESSAGE_DIGEST, tv.A_SIGNING_CERT_V2
        case("signed_again", "holds", "the same attributes, signed once more", plain, plain.again(good))
        case("signed_by_another", invalid, "signed by the key of another authority", plain, plain.again(good, by=long))
        name = tv.der_oid(tv.TST_INFO)
        renamed = good.replace(name, name[:-1] + b"\x05", 1)
        case("content_renamed", invalid, "called something else, and signed as a time stamp", plain, renamed)
        # The digest stands at the end of the block, and what comes before it is free. With a small exponent anybody could sign so.
        padded = lambda free: lambda digest: b"\x00\x01" + b"\xff" * (202 - len(free)) + b"\x00" + free + tv._digest_info("sha256", digest)  # noqa: E731
        by_rsa = rsa.stamp(info(), digest="sha256")
        case("rsa_signed_again", "holds", "the same by RSA, padded by hand", rsa, rsa.again(by_rsa, padding=padded(b"")))
        case("rsa_padding", invalid, "an RSA signature with free bytes before the digest", rsa, rsa.again(by_rsa, padding=padded(b"free")))
        signed("called_otherwise", "the signed attributes call it something else", without(kind, attribute(kind, tv.der_oid("1.2.3.4"))))
        signed("not_called", "the signed attributes do not say what it is", without(kind))
        elsewhere = tv.der(0x04, hashlib.sha384(info(BODY + b"!")).digest())
        signed("digest_of_another", "the signed digest is that of another time stamp", without(digest, attribute(digest, elsewhere)))
        # Attributes are signed in the order of their bytes. Here the right digest is the last one, which a careless reader would take.
        right = hashlib.sha384(info()).digest()
        lower = next(one for n in range(999) if (one := hashlib.sha384(info(bytes(n))).digest()) < right)
        signed("digest_twice", "two digests are signed", without("1.2.3", attribute(digest, tv.der(0x04, lower))))
        name = lambda what, *more: attribute(named, tv.der(0x30, tv.der(0x30, tv.der(0x30, tv.der(0x04, what) + b"".join(more)))))  # noqa: E731
        ours, theirs = (hashlib.sha256(tv.pem_certs(one.signer.read_text())[0].raw).digest() for one in (plain, long))
        case("named_by_digest", "holds", "the certificate's digest without its number", plain, plain.again(good, without(named, name(ours))))
        signed("names_another", "the signature is by the certificate of another authority", without(named, name(theirs)))
        number = tv.der(0x30, tv.der(0x30, b"") + tv.der(0x02, b"\x01"))
        signed("names_another_number", "the digest is right and the number is not", without(named, name(ours, number)))
        case("other_bytes", other, "a time stamp over other bytes", plain, plain.stamp(info(BODY + b"\n")))
        case("other_digest", other, "the right bytes, by SHA-512", plain, plain.stamp(info(digest="sha512")))
    (out / "cases.tsv").write_text("".join(rows))
    sys.exit(8 if wrong else 0)


if __name__ == "__main__":
    main()
