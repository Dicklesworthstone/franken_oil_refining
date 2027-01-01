//! Checks an RFC 3161 time stamp over given bytes, down to the pinned key of its authority (BD-049; plan §10.2, §52.4).
//!
//! It is the third verifier beside `openssl ts` and `scripts/forecast/tsp_verify.py`, and it only takes a verdict away: a token
//! that those two did not accept never counts because this one does. It links no crate and handles no secret. It knows what the
//! archived authorities use, RSA from 2,048 bits and ECDSA over P-384 with SHA-2, and refuses everything else.

mod arith;
mod der;
mod sha;

use der::{
    ASCII, BOOLEAN, INTEGER, NULL, Node, OCTETS, PRINTABLE, SEQUENCE, SET, TIME, UTC_TIME, UTF8,
    within,
};
use forl_claim::NotVerified;
use forl_src::{Digest32, SimDurationNs, UtcInstant};
use sha::Hash;
use std::collections::BTreeMap;
use std::fmt;

/// How this verifier calls itself in what it verified.
pub const TIME_STAMP_VERIFIER: &str = "forl-ingest rfc3161 1";

/// What a time stamp says once everything under it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeStamp {
    pub issued: UtcInstant,
    /// How far off the authority's clock may be, if the token says it.
    pub accuracy: Option<SimDurationNs>,
}

/// Why a time stamp shows nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoTimeStamp {
    pub why: NotVerified,
    pub detail: &'static str,
}

impl fmt::Display for NoTimeStamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.why, self.detail)
    }
}

impl std::error::Error for NoTimeStamp {}

type Checked<T> = Result<T, NoTimeStamp>;

const fn no<T>(why: NotVerified, detail: &'static str) -> Checked<T> {
    Err(NoTimeStamp { why, detail })
}

const fn invalid(detail: &'static str) -> NoTimeStamp {
    NoTimeStamp {
        why: NotVerified::SignatureInvalid,
        detail,
    }
}

const SHA1: &[u8] = &[43, 14, 3, 2, 26]; // 1.3.14.3.2.26
const SHA256: &[u8] = &[96, 134, 72, 1, 101, 3, 4, 2, 1]; // 2.16.840.1.101.3.4.2.1
const SHA384: &[u8] = &[96, 134, 72, 1, 101, 3, 4, 2, 2]; // 2.16.840.1.101.3.4.2.2
const SHA512: &[u8] = &[96, 134, 72, 1, 101, 3, 4, 2, 3]; // 2.16.840.1.101.3.4.2.3
const RSA: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 1, 1]; // 1.2.840.113549.1.1.1
const RSA_SHA256: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 1, 11]; // 1.2.840.113549.1.1.11
const RSA_SHA384: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 1, 12]; // 1.2.840.113549.1.1.12
const RSA_SHA512: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 1, 13]; // 1.2.840.113549.1.1.13
const EC_KEY: &[u8] = &[42, 134, 72, 206, 61, 2, 1]; // 1.2.840.10045.2.1
const P384: &[u8] = &[43, 129, 4, 0, 34]; // 1.3.132.0.34
const ECDSA_SHA256: &[u8] = &[42, 134, 72, 206, 61, 4, 3, 2]; // 1.2.840.10045.4.3.2
const ECDSA_SHA384: &[u8] = &[42, 134, 72, 206, 61, 4, 3, 3]; // 1.2.840.10045.4.3.3
const ECDSA_SHA512: &[u8] = &[42, 134, 72, 206, 61, 4, 3, 4]; // 1.2.840.10045.4.3.4
const KEY_USAGE: &[u8] = &[85, 29, 15]; // 2.5.29.15
const BASIC_CONSTRAINTS: &[u8] = &[85, 29, 19]; // 2.5.29.19
const EXTENDED_KEY_USAGE: &[u8] = &[85, 29, 37]; // 2.5.29.37
const TIME_STAMPING: &[u8] = &[43, 6, 1, 5, 5, 7, 3, 8]; // 1.3.6.1.5.5.7.3.8
const SIGNED_DATA: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 7, 2]; // 1.2.840.113549.1.7.2
const TST_INFO: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 9, 16, 1, 4]; // 1.2.840.113549.1.9.16.1.4
const CONTENT_TYPE: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 9, 3]; // 1.2.840.113549.1.9.3
const MESSAGE_DIGEST: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 9, 4]; // 1.2.840.113549.1.9.4
const SIGNING_CERTIFICATE: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 9, 16, 2, 12]; // 1.2.840.113549.1.9.16.2.12
const SIGNING_CERTIFICATE_V2: &[u8] = &[42, 134, 72, 134, 247, 13, 1, 9, 16, 2, 47]; // 1.2.840.113549.1.9.16.2.47

/// The name of an algorithm that has no parameters, whether that is said or not.
fn algorithm(node: Node<'_>) -> Option<&[u8]> {
    match node.parts(SEQUENCE)?[..] {
        [name] => name.name(),
        [name, none] if none.is(NULL) == Some(&[]) => name.name(),
        _ => None,
    }
}

/// The name of a holder or an issuer, as it stands. Nothing signs that of the root, so its form is checked here.
fn called(node: Node<'_>) -> Option<&[u8]> {
    for part in node.parts(SEQUENCE)? {
        for part in part.parts(SET)? {
            let [kind, value] = part.parts(SEQUENCE)?[..] else {
                return None;
            };
            kind.name()?;
            let is_text = match value.tag {
                UTF8 => std::str::from_utf8(value.body).is_ok(),
                PRINTABLE | ASCII => value.body.is_ascii(),
                _ => false,
            };
            is_text.then_some(())?;
        }
    }
    Some(node.raw)
}

fn hash(node: Node<'_>) -> Option<Hash> {
    match algorithm(node)? {
        SHA1 => Some(Hash::Sha1),
        SHA256 => Some(Hash::Sha256),
        SHA384 => Some(Hash::Sha384),
        SHA512 => Some(Hash::Sha512),
        _ => None,
    }
}

/// Things that stand under a name, each at most once.
fn named<'a, T>(
    nodes: &[Node<'a>],
    read: impl Fn(&[Node<'a>]) -> Option<T>,
) -> Option<BTreeMap<&'a [u8], T>> {
    let mut all = BTreeMap::new();
    for node in nodes {
        let parts = node.parts(SEQUENCE)?;
        if all.insert(parts.first()?.name()?, read(&parts)?).is_some() {
            return None;
        }
    }
    Some(all)
}

/// `YYYY-MM-DDTHH:MM:SS[.fraction]Z`, with at most nine digits in the fraction.
pub(crate) fn instant(text: &str) -> Option<UtcInstant> {
    let Some((whole, fraction)) = text.strip_suffix('Z')?.split_once('.') else {
        return UtcInstant::parse(text);
    };
    if !matches!(fraction.len(), 1..=9) || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds = UtcInstant::parse(&format!("{whole}Z"))?;
    let part = SimDurationNs(format!("{fraction:0<9}").parse().ok()?);
    seconds.checked_add(part).ok()
}

/// `YYYYMMDDHHMMSS[.fraction]Z`, or a certificate's `YYMMDDHHMMSSZ` with a year from 1950 to 2049.
fn time(node: Node<'_>) -> Option<UtcInstant> {
    let text = std::str::from_utf8(node.body).ok()?;
    let text = match node.tag {
        TIME => text.to_owned(),
        UTC_TIME if text.get(..2)? < "50" => format!("20{text}"),
        UTC_TIME => format!("19{text}"),
        _ => return None,
    };
    let (date, clock) = text.split_at_checked(8)?;
    let (clock, rest) = clock.split_at_checked(6)?;
    if !date
        .bytes()
        .chain(clock.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let (year, day) = date.split_at(4);
    let (month, day) = day.split_at(2);
    let (hour, minute) = clock.split_at(2);
    let (minute, second) = minute.split_at(2);
    instant(&format!(
        "{year}-{month}-{day}T{hour}:{minute}:{second}{rest}"
    ))
}

struct Extension<'a> {
    critical: bool,
    value: &'a [u8],
}

struct Certificate<'a> {
    raw: &'a [u8],
    signed: &'a [u8],
    algorithm: Node<'a>,
    signature: &'a [u8],
    serial: &'a [u8],
    issuer: &'a [u8],
    subject: &'a [u8],
    valid: (UtcInstant, UtcInstant),
    key: Node<'a>,
    extensions: BTreeMap<&'a [u8], Extension<'a>>,
}

impl<'a> Certificate<'a> {
    fn read(node: Node<'a>) -> Option<Self> {
        let [signed, algorithm, signature] = node.parts(SEQUENCE)?[..] else {
            return None;
        };
        // Version 3 has extensions, and nothing else says what a key may do.
        let [
            version,
            serial,
            inner,
            issuer,
            valid,
            subject,
            key,
            ref rest @ ..,
        ] = signed.parts(SEQUENCE)?[..]
        else {
            return None;
        };
        let [from, until] = valid.parts(SEQUENCE)?[..] else {
            return None;
        };
        let extensions = rest.iter().find(|node| node.tag == within(3))?;
        let [extensions] = extensions.parts(within(3))?[..] else {
            return None;
        };
        let extension = |parts: &[Node<'a>]| match parts {
            [_, value] => Some(Extension {
                critical: false,
                value: value.is(OCTETS)?,
            }),
            [_, critical, value] if critical.is(BOOLEAN) == Some(&[0xff]) => Some(Extension {
                critical: true,
                value: value.is(OCTETS)?,
            }),
            _ => None,
        };
        let [version] = version.parts(within(0))?[..] else {
            return None;
        };
        (version.small()? == 2 && inner == algorithm).then_some(())?;
        Some(Self {
            raw: node.raw,
            signed: signed.raw,
            algorithm,
            signature: signature.bits()?,
            serial: serial.is(INTEGER)?,
            issuer: called(issuer)?,
            subject: called(subject)?,
            valid: (time(from)?, time(until)?),
            key,
            extensions: named(&extensions.parts(SEQUENCE)?, extension)?,
        })
    }

    fn value(&self, name: &[u8]) -> Option<Node<'a>> {
        Node::all(self.extensions.get(name)?.value)
    }

    /// The first byte of the key usage, and whether all others are nought. None if the certificate does not limit it.
    fn usage(&self) -> Option<(u8, bool)> {
        self.extensions.get(KEY_USAGE)?;
        let bits = self.value(KEY_USAGE).and_then(|node| node.is(der::BITS));
        match bits {
            Some([_, first, rest @ ..]) => Some((*first, rest.iter().all(|b| *b == 0))),
            _ => Some((0, false)),
        }
    }

    /// It says that something counts which this reader does not know.
    fn asks_for_more(&self) -> bool {
        let known = [KEY_USAGE, BASIC_CONSTRAINTS, EXTENDED_KEY_USAGE];
        let unknown = |(name, e): (&&[u8], &Extension<'_>)| e.critical && !known.contains(name);
        self.extensions.iter().any(unknown)
    }

    /// Its key stamps times and does nothing else.
    fn stamps_times(&self) -> bool {
        let critical = self.extensions.get(EXTENDED_KEY_USAGE);
        let only = self.value(EXTENDED_KEY_USAGE);
        let only = only.and_then(|node| node.parts(SEQUENCE));
        let signs = |(first, others): (u8, bool)| first & 0xc0 != 0 && first & 0x3f == 0 && others;
        critical.is_some_and(|e| e.critical)
            && only
                .is_some_and(|only| matches!(only[..], [one] if one.name() == Some(TIME_STAMPING)))
            && self.usage().is_none_or(signs)
    }

    /// It may sign certificates with `below` others between it and the signer's.
    fn signs_certificates(&self, below: usize) -> bool {
        let limits = self.value(BASIC_CONSTRAINTS);
        let limits = limits.and_then(|node| node.parts(SEQUENCE));
        let authority = match limits.as_deref() {
            Some([is]) => is.is(BOOLEAN) == Some(&[0xff]),
            Some([is, most]) => {
                let most = most.small().is_some_and(|most| below <= most as usize);
                is.is(BOOLEAN) == Some(&[0xff]) && most
            }
            _ => false,
        };
        authority && self.usage().is_none_or(|(first, _)| first & 0x04 != 0)
    }
}

/// Does the key of this SubjectPublicKeyInfo sign `data`? None for an algorithm or a form that is not known here. `digest` is the
/// one that CMS names beside a plain RSA key. It is never SHA-1: [`Token::read`] refuses that.
fn signs(
    key: Node<'_>,
    by: Node<'_>,
    digest: Option<Hash>,
    data: &[u8],
    signature: &[u8],
) -> Option<bool> {
    let [kind, key] = key.parts(SEQUENCE)?[..] else {
        return None;
    };
    let (key, by) = (key.bits()?, algorithm(by)?);
    match kind.parts(SEQUENCE)?[..] {
        [_] | [_, Node { tag: NULL, .. }] if algorithm(kind)? == RSA => {
            let hash = match by {
                RSA_SHA256 => Hash::Sha256,
                RSA_SHA384 => Hash::Sha384,
                RSA_SHA512 => Hash::Sha512,
                RSA => digest?,
                _ => return None,
            };
            let [modulus, exponent] = Node::all(key)?.parts(SEQUENCE)?[..] else {
                return None;
            };
            let opened = arith::rsa(modulus.natural()?, exponent.natural()?, signature)?;
            Some(opened == encoded(hash, data, opened.len()))
        }
        [kind, curve] if kind.name()? == EC_KEY && curve.name()? == P384 => {
            let hash = match by {
                ECDSA_SHA256 => Hash::Sha256,
                ECDSA_SHA384 => Hash::Sha384,
                ECDSA_SHA512 => Hash::Sha512,
                _ => return None,
            };
            let [r, s] = Node::all(signature)?.parts(SEQUENCE)?[..] else {
                return None;
            };
            Some(arith::p384(key, &hash.of(data), r.natural()?, s.natural()?))
        }
        _ => None,
    }
}

/// What an RSA signature by PKCS #1 v1.5 opens to: the digest with the name of its hash, filled up to the width of the key.
fn encoded(hash: Hash, data: &[u8], width: usize) -> Vec<u8> {
    let name = match hash {
        Hash::Sha1 => SHA1,
        Hash::Sha256 => SHA256,
        Hash::Sha384 => SHA384,
        Hash::Sha512 => SHA512,
    };
    // All of it is shorter than 128 bytes, so each length is one byte.
    let wrap = |tag, body: &[u8]| [&[tag, body.len() as u8], body].concat();
    let name = wrap(SEQUENCE, &[&wrap(der::OID, name)[..], &[NULL, 0]].concat());
    let info = wrap(SEQUENCE, &[name, wrap(OCTETS, &hash.of(data))].concat());
    let fill = vec![0xff; width.saturating_sub(info.len() + 3)];
    [&[0, 1], &fill[..], &[0], &info].concat()
}

/// A token's parts, read and not yet believed.
struct Token<'a> {
    content: &'a [u8],
    certificates: Vec<Certificate<'a>>,
    /// The issuer and the serial number of the signer's certificate.
    signer: (&'a [u8], &'a [u8]),
    digest: Hash,
    attributes: BTreeMap<&'a [u8], Node<'a>>,
    /// The attributes as they are signed: as a SET, not under their number in the token.
    signed: Vec<u8>,
    algorithm: Node<'a>,
    signature: &'a [u8],
}

impl<'a> Token<'a> {
    /// The answer of an authority, or the token in it.
    fn read(bytes: &'a [u8]) -> Option<Self> {
        let outer = Node::all(bytes)?.parts(SEQUENCE)?;
        let content = match outer[..] {
            [status, token] if status.tag == SEQUENCE => {
                let [status, ref words @ ..] = status.parts(SEQUENCE)?[..] else {
                    return None;
                };
                // Granted, or granted with changes. It may say so in words.
                let text = |node: Node<'_>| std::str::from_utf8(node.is(UTF8)?).ok().map(drop);
                match words {
                    [] => {}
                    [words] => words.parts(SEQUENCE)?.into_iter().try_for_each(text)?,
                    _ => return None,
                }
                (status.small()? <= 1).then_some(())?;
                token.parts(SEQUENCE)?
            }
            _ => outer,
        };
        let [kind, content] = content[..] else {
            return None;
        };
        (kind.name()? == SIGNED_DATA).then_some(())?;
        let [content] = content.parts(within(0))?[..] else {
            return None;
        };
        // One with a list of revoked certificates is refused, because nothing here reads that.
        let [version, digests, inner, certificates, signers] = content.parts(SEQUENCE)?[..] else {
            return None;
        };
        (version.small()? == 3).then_some(())?;
        let [kind, inner] = inner.parts(SEQUENCE)?[..] else {
            return None;
        };
        (kind.name()? == TST_INFO).then_some(())?;
        let [inner] = inner.parts(within(0))?[..] else {
            return None;
        };
        // There is one signer, and nothing beside what it signed.
        let [signer] = signers.parts(SET)?[..] else {
            return None;
        };
        let [version, who, digest, attributes, algorithm, signature] = signer.parts(SEQUENCE)?[..]
        else {
            return None;
        };
        (version.small()? == 1).then_some(())?;
        let digests: Option<Vec<_>> = digests.parts(SET)?.into_iter().map(hash).collect();
        let digest = hash(digest).filter(|hash| *hash != Hash::Sha1)?;
        digests?.contains(&digest).then_some(())?;
        let [issuer, serial] = who.parts(SEQUENCE)?[..] else {
            return None;
        };
        let certificates = certificates.parts(within(0))?;
        let one = |parts: &[Node<'a>]| match parts {
            [_, values] => match values.parts(SET)?[..] {
                [value] => Some(value),
                _ => None,
            },
            _ => None,
        };
        Some(Self {
            content: inner.is(OCTETS)?,
            certificates: certificates
                .into_iter()
                .map(Certificate::read)
                .collect::<Option<_>>()?,
            signer: (issuer.raw, serial.is(INTEGER)?),
            digest,
            attributes: named(&attributes.parts(within(0))?, one)?,
            signed: [&[SET], &attributes.raw[1..]].concat(),
            algorithm,
            signature: signature.is(OCTETS)?,
        })
    }

    /// The signed attributes name this certificate by its digest, so nobody can put another one with the same key under them.
    fn names(&self, certificate: &Certificate<'_>) -> Option<bool> {
        let second = self.attributes.get(SIGNING_CERTIFICATE_V2);
        let list = second.or_else(|| self.attributes.get(SIGNING_CERTIFICATE))?;
        let list = list.parts(SEQUENCE)?;
        let first = list.first()?.parts(SEQUENCE)?;
        let parts = first.first()?.parts(SEQUENCE)?;
        let (hash, parts) = match parts[..] {
            [name, ref rest @ ..] if second.is_some() && name.tag == SEQUENCE => {
                (hash(name)?, rest)
            }
            _ if second.is_some() => (Hash::Sha256, &parts[..]),
            _ => (Hash::Sha1, &parts[..]),
        };
        let serial = match parts {
            [_] => true,
            [_, who] => match who.parts(SEQUENCE)?[..] {
                [_, serial] => serial.is(INTEGER)? == certificate.serial,
                _ => false,
            },
            _ => false,
        };
        Some(serial && parts[0].is(OCTETS)? == hash.of(certificate.raw))
    }

    /// From the signer's certificate to the pinned key, each signed by the next and valid when the time was stamped.
    fn reaches(&self, signer: &Certificate<'_>, root: Digest32, at: UtcInstant) -> bool {
        let mut last = signer;
        for below in 0..self.certificates.len() {
            if at < last.valid.0 || last.valid.1 < at || last.asks_for_more() {
                return false;
            }
            if Hash::Sha256.of(last.key.raw) == root.as_bytes() {
                return true;
            }
            let signed = last;
            let issuer = self.certificates.iter().find(|next| {
                let (by, name) = (signed.algorithm, signed.signature);
                next.subject == signed.issuer
                    && next.signs_certificates(below)
                    && signs(next.key, by, None, signed.signed, name) == Some(true)
            });
            let Some(issuer) = issuer else {
                return false;
            };
            last = issuer;
        }
        false
    }
}

/// What the authority signed: the digest of the bytes, with its hash, and the time.
struct Content<'a> {
    imprint: (Hash, &'a [u8]),
    stamp: TimeStamp,
}

fn content(bytes: &[u8]) -> Option<Content<'_>> {
    let [version, _, imprint, _, issued, ref rest @ ..] = Node::all(bytes)?.parts(SEQUENCE)?[..]
    else {
        return None;
    };
    (version.small()? == 1 && issued.tag == TIME).then_some(())?;
    let [by, imprint] = imprint.parts(SEQUENCE)?[..] else {
        return None;
    };
    let accuracy = match rest.first() {
        Some(node) if node.tag == SEQUENCE => {
            let mut sum = 0_i64;
            for part in node.parts(SEQUENCE)? {
                // Seconds, thousandths and millionths.
                let (tag, unit) = match part.tag {
                    INTEGER => (INTEGER, 1_000_000_000),
                    0x80 => (0x80, 1_000_000),
                    0x81 => (0x81, 1_000),
                    _ => return None,
                };
                let number = Node {
                    tag: INTEGER,
                    body: part.is(tag)?,
                    raw: part.raw,
                };
                sum = sum.checked_add(i64::from(number.small()?) * unit)?;
            }
            Some(SimDurationNs(sum))
        }
        _ => None,
    };
    Some(Content {
        imprint: (hash(by)?, imprint.is(OCTETS)?),
        stamp: TimeStamp {
            issued: time(issued)?,
            accuracy,
        },
    })
}

/// Check a token over the SHA-256 digest of `body`. `root` is the SHA-256 digest of the public key at which the authority's certificates
/// end. The token has to carry them all, that one too.
///
/// # Errors
///
/// `ImprintMismatch` for a token over other bytes, `CertificateUnknown` for certificates that do not lead to `root`, and
/// `SignatureInvalid` for everything else that does not hold or is not known here.
pub fn check_time_stamp(token: &[u8], body: &[u8], root: Digest32) -> Checked<TimeStamp> {
    let token = Token::read(token).ok_or(invalid("this is no token that can be read"))?;
    let kind = token.attributes.get(CONTENT_TYPE);
    if kind.and_then(|node| node.name()) != Some(TST_INFO) {
        return Err(invalid("what is signed is not called a time stamp"));
    }
    let digest = token.attributes.get(MESSAGE_DIGEST);
    if digest.and_then(|node| node.is(OCTETS)) != Some(&token.digest.of(token.content)[..]) {
        return Err(invalid("the signed digest is not that of the time stamp"));
    }
    let is_it = |c: &&Certificate<'_>| (c.issuer, c.serial) == token.signer;
    let Some(signer) = token.certificates.iter().find(is_it) else {
        return no(
            NotVerified::CertificateUnknown,
            "the signer's certificate is not in the token",
        );
    };
    if token.names(signer) != Some(true) {
        return Err(invalid("the signature names another certificate"));
    }
    let (by, digest) = (token.algorithm, Some(token.digest));
    match signs(signer.key, by, digest, &token.signed, token.signature) {
        Some(true) => {}
        Some(false) => return Err(invalid("the signature is not that of the key")),
        None => return Err(invalid("a kind of signature that is not known here")),
    }

    let Content { imprint, stamp } =
        content(token.content).ok_or(invalid("this is no time stamp that can be read"))?;
    if imprint != (Hash::Sha256, &Hash::Sha256.of(body)[..]) {
        return no(NotVerified::ImprintMismatch, "it is over other bytes");
    }
    if !signer.stamps_times() {
        return no(
            NotVerified::CertificateUnknown,
            "the signer's key is not one for time stamps alone",
        );
    }
    if !token.reaches(signer, root, stamp.issued) {
        return no(
            NotVerified::CertificateUnknown,
            "its certificates do not lead to the archived root",
        );
    }
    Ok(stamp)
}
