use crate::codec::{Fields, write_field};
use fs_blake3::{Blake3, ContentHash};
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

/// Digests a record field by field and keeps none of its bytes. The digest is that of [`Digest32::of`] over the bytes that
/// an [`Encoder`](crate::Encoder) would hold.
pub struct DigestEncoder {
    hash: Blake3,
    #[cfg(feature = "digest-probe")]
    seen: Option<(&'static str, Vec<u8>)>,
}

impl DigestEncoder {
    pub fn new(tag: &'static str) -> Self {
        Self {
            hash: under(tag),
            #[cfg(feature = "digest-probe")]
            seen: crate::digest_probe::watched().then(|| (tag, Vec::new())),
        }
    }

    pub fn field(&mut self, value: &[u8]) {
        write_field(value, |bytes| {
            self.hash.update(bytes);
            #[cfg(feature = "digest-probe")]
            if let Some((_, seen)) = &mut self.seen {
                seen.extend_from_slice(bytes);
            }
        });
    }

    pub fn digest(self) -> Digest32 {
        let digest = Digest32(self.hash.finalize().0);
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
