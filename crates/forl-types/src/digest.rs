use crate::codec::{Fields, write_field};
use fs_blake3::{Blake3, ContentHash, hash_bytes};
use std::{fmt, str::FromStr};

/// BLAKE3-256 over a length-delimited schema tag followed by canonical bytes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest32([u8; 32]);

impl Digest32 {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn of(tag: &'static str, canonical: &[u8]) -> Self {
        Self::tagged(tag, canonical, false)
    }

    pub(crate) fn tagged(tag: &'static str, canonical: &[u8], _verification: bool) -> Self {
        let mut hash = under(tag);
        hash.update(canonical);
        let digest = Self(hash.finalize().0);
        #[cfg(feature = "digest-probe")]
        crate::digest_probe::note(crate::HashedRecord {
            tag: Some(tag),
            canonical,
            digest,
            verification: _verification,
        });
        digest
    }

    /// Plain BLAKE3-256 of external bytes, with no schema tag: the digest `b3sum` prints. Registries record these as
    /// `blake3:<hex>` for files, captured pages and owner-ruling text (BD-001, BD-002). FORL's own canonical records use
    /// [`Digest32::of`], whose tag keeps one schema's bytes from ever matching another's.
    pub fn of_content(bytes: &[u8]) -> Self {
        let mut hash = Blake3::new();
        hash.update(bytes);
        let digest = Self(hash.finalize().0);
        #[cfg(feature = "digest-probe")]
        crate::digest_probe::note(crate::HashedRecord {
            tag: None,
            canonical: bytes,
            digest,
            verification: false,
        });
        digest
    }

    pub fn verify(self, tag: &'static str, canonical: &[u8]) -> Result<(), DigestMismatch> {
        let computed = Self::tagged(tag, canonical, true);
        if self == computed {
            Ok(())
        } else {
            Err(DigestMismatch {
                tag,
                asserted: self,
                computed,
            })
        }
    }
}

/// The tag is a field of its own in front of the record.
fn under(tag: &'static str) -> Blake3 {
    let mut hash = Blake3::new();
    write_field(tag.as_bytes(), |bytes| hash.update(bytes));
    hash
}

/// How many bytes a [`DigestEncoder`] holds back at most.
const HELD: usize = 512;

/// Digests a record field by field and keeps none of its bytes. The digest is that of [`Digest32::of`] over the bytes that
/// an [`Encoder`](crate::Encoder) would hold.
///
/// A hasher keeps 1.7 KB for records of any length, but most records are shorter than 200 bytes. So a record waits in
/// `held`, and only one that outgrows it gets a hasher on its way.
pub struct DigestEncoder {
    long: Option<Box<Blake3>>,
    held: [u8; HELD],
    len: usize,
    #[cfg(feature = "digest-probe")]
    seen: Option<(&'static str, Vec<u8>)>,
}

impl DigestEncoder {
    pub fn new(tag: &'static str) -> Self {
        let mut new = Self {
            long: None,
            held: [0; HELD],
            len: 0,
            #[cfg(feature = "digest-probe")]
            seen: crate::digest_probe::watched().then(|| (tag, Vec::new())),
        };
        write_field(tag.as_bytes(), |bytes| new.put(bytes));
        new
    }

    pub fn field(&mut self, value: &[u8]) {
        write_field(value, |bytes| {
            self.put(bytes);
            #[cfg(feature = "digest-probe")]
            if let Some((_, seen)) = &mut self.seen {
                seen.extend_from_slice(bytes);
            }
        });
    }

    #[inline]
    fn put(&mut self, bytes: &[u8]) {
        let end = self.len + bytes.len();
        if let Some(free) = self.held.get_mut(self.len..end) {
            free.copy_from_slice(bytes);
            self.len = end;
        } else {
            self.pass_on(bytes);
        }
    }

    /// `bytes` have no room behind those that are held.
    #[cold]
    fn pass_on(&mut self, bytes: &[u8]) {
        let hash = self.release();
        if bytes.len() > HELD {
            hash.update(bytes);
        } else {
            self.put(bytes);
        }
    }

    /// The hasher, once it has what was held.
    fn release(&mut self) -> &mut Blake3 {
        let hash = self.long.get_or_insert_with(Box::default);
        hash.update(&self.held[..self.len]);
        self.len = 0;
        hash
    }

    pub fn digest(self) -> Digest32 {
        let held = &self.held[..self.len];
        let hash = match self.long {
            None => hash_bytes(held),
            Some(mut hash) => {
                hash.update(held);
                hash.finalize()
            }
        };
        let digest = Digest32(hash.0);
        #[cfg(feature = "digest-probe")]
        if let Some((tag, canonical)) = &self.seen {
            crate::digest_probe::note(crate::HashedRecord {
                tag: Some(*tag),
                canonical,
                digest,
                verification: false,
            });
        }
        digest
    }
}

impl Fields for DigestEncoder {
    fn field(&mut self, value: &[u8]) {
        DigestEncoder::field(self, value);
    }

    /// Most of a stream's record is numbers of eight bytes. Written in one piece they cost a fraction of what they cost one
    /// by one.
    #[inline]
    fn fields<const WIDTH: usize, const N: usize>(&mut self, values: [[u8; WIDTH]; N]) {
        let size = N * (1 + WIDTH);
        // From 128 bytes on, a length takes more than one byte.
        if WIDTH >= 128 || size > HELD {
            return values.iter().for_each(|value| self.field(value));
        }
        if self.len + size > HELD {
            self.release();
        }
        let piece = &mut self.held[self.len..self.len + size];
        for (place, value) in piece.chunks_exact_mut(1 + WIDTH).zip(&values) {
            place[0] = WIDTH as u8;
            place[1..].copy_from_slice(value);
        }
        self.len += size;
        #[cfg(feature = "digest-probe")]
        if let Some((_, seen)) = &mut self.seen {
            seen.extend_from_slice(piece);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestMismatch {
    pub tag: &'static str,
    pub asserted: Digest32,
    pub computed: Digest32,
}

impl DigestMismatch {
    pub const CODE: u16 = 505;
    pub const SUBCASE: &'static str = "derived_id_mismatch";
}

impl fmt::Display for DigestMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FORL-REF-505 {} expected {}, recomputed {}",
            self.tag, self.asserted, self.computed
        )
    }
}

impl std::error::Error for DigestMismatch {}

impl fmt::Display for Digest32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Digest32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidDigestText;

impl fmt::Display for InvalidDigestText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected 64 lowercase hexadecimal characters")
    }
}

impl std::error::Error for InvalidDigestText {}

impl FromStr for Digest32 {
    type Err = InvalidDigestText;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.bytes().any(|b| b.is_ascii_uppercase()) {
            return Err(InvalidDigestText);
        }
        ContentHash::from_hex(text)
            .map(|hash| Self(hash.0))
            .ok_or(InvalidDigestText)
    }
}
