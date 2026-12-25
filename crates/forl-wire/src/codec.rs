//! How every frame of this crate is written and read: its schema tag, then its fields in their declared order (§62.3).
//!
//! The tag ends in the schema's version (`forl.receipt.v1`), so a receiver knows both before it reads anything else.
//! A list is one field that holds its members one after the other. An optional digest is an empty field when it is
//! absent; an optional text has a presence byte in front, because an empty text would look the same as none.

use crate::error::WireError;
use forl_types::{DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder};
use std::collections::BTreeMap;

const NONE: Digest32 = Digest32::from_bytes([0; 32]);

pub(crate) fn frame(schema: &'static str) -> Encoder {
    let mut out = Encoder::new();
    out.field(schema.as_bytes());
    out
}

pub(crate) fn put_optional_digest(out: &mut Encoder, digest: Option<Digest32>) {
    match &digest {
        None => out.field(&[]),
        Some(digest) => out.field(digest.as_bytes()),
    }
}

pub(crate) fn put_optional_text(out: &mut Encoder, text: Option<&str>) {
    out.field(&[u8::from(text.is_some())]);
    if let Some(text) = text {
        out.field(text.as_bytes());
    }
}

/// Digests by name, the names in ascending order.
pub(crate) fn put_named_digests(out: &mut Encoder, digests: &BTreeMap<String, Digest32>) {
    let mut members = Encoder::new();
    for (name, digest) in digests {
        members.field(name.as_bytes());
        members.field(digest.as_bytes());
    }
    out.field(&members.into_bytes());
}

/// A digest that a receipt or a request must carry. All zeros is how an unset digest looks; nothing is known to hash to it.
pub(crate) fn present(
    frame: &'static str,
    field: &'static str,
    digest: Digest32,
) -> Result<(), WireError> {
    if digest == NONE {
        return Err(WireError::Missing { frame, field });
    }
    Ok(())
}

/// A text that must say something.
pub(crate) fn worded(
    frame: &'static str,
    field: &'static str,
    text: &str,
) -> Result<(), WireError> {
    if text.trim().is_empty() {
        return Err(WireError::Missing { frame, field });
    }
    Ok(())
}

/// Reads one frame. Each call names the field that it reads, and so does the refusal.
pub(crate) struct FrameReader<'a> {
    frame: &'static str,
    decoder: Decoder<'a>,
}

impl<'a> FrameReader<'a> {
    /// Checks the tag. The refusal of another one says which stood there.
    pub(crate) fn open(schema: &'static str, bytes: &'a [u8]) -> Result<Self, WireError> {
        let mut reader = Self::list(schema, bytes);
        let seen = reader.text("schema")?;
        if seen != schema {
            return Err(reader.refuse("schema", DecodeErrorKind::UnknownVersion, Some(seen)));
        }
        Ok(reader)
    }

    /// The members of a list. It has no tag of its own.
    fn list(frame: &'static str, bytes: &'a [u8]) -> Self {
        Self {
            frame,
            decoder: Decoder::new(frame, bytes),
        }
    }

    fn named<T>(&self, field: &'static str, read: Result<T, DecodeError>) -> Result<T, WireError> {
        read.map_err(|error| WireError::Decode {
            frame: self.frame,
            field,
            seen: None,
            error,
        })
    }

    /// The refusal of the field that was read last.
    pub(crate) fn refuse(
        &self,
        field: &'static str,
        kind: DecodeErrorKind,
        seen: Option<&str>,
    ) -> WireError {
        WireError::Decode {
            frame: self.frame,
            field,
            seen: seen.map(|text| text.chars().take(80).collect()),
            error: self.decoder.error(kind),
        }
    }

    pub(crate) fn bytes(&mut self, field: &'static str) -> Result<&'a [u8], WireError> {
        let read = self.decoder.field();
        self.named(field, read)
    }

    /// A frame inside this one. An empty field is one that somebody left out.
    pub(crate) fn nested(&mut self, field: &'static str) -> Result<&'a [u8], WireError> {
        match self.bytes(field)? {
            [] => Err(WireError::Missing {
                frame: self.frame,
                field,
            }),
            bytes => Ok(bytes),
        }
    }

    pub(crate) fn fixed<const N: usize>(
        &mut self,
        field: &'static str,
    ) -> Result<[u8; N], WireError> {
        let read = self.decoder.fixed();
        self.named(field, read)
    }

    pub(crate) fn text(&mut self, field: &'static str) -> Result<&'a str, WireError> {
        let read = self.decoder.text();
        self.named(field, read)
    }

    pub(crate) fn optional_text(
        &mut self,
        field: &'static str,
    ) -> Result<Option<String>, WireError> {
        match self.fixed::<1>(field)? {
            [0] => Ok(None),
            [1] => {
                let text = self.text(field)?;
                Ok(Some(text.to_owned()))
            }
            _ => Err(self.refuse(field, DecodeErrorKind::InvalidValue, None)),
        }
    }

    pub(crate) fn optional_digest(
        &mut self,
        field: &'static str,
    ) -> Result<Option<Digest32>, WireError> {
        let bytes = self.bytes(field)?;
        if bytes.is_empty() {
            return Ok(None);
        }
        bytes
            .try_into()
            .map(|digest| Some(Digest32::from_bytes(digest)))
            .map_err(|_| self.refuse(field, DecodeErrorKind::InvalidValue, None))
    }

    pub(crate) fn digest(&mut self, field: &'static str) -> Result<Digest32, WireError> {
        self.optional_digest(field)?.ok_or(WireError::Missing {
            frame: self.frame,
            field,
        })
    }

    /// The members of a list by their keys. The keys ascend and each stands once, so that one set has one spelling.
    pub(crate) fn members<K: Ord, V>(
        &mut self,
        field: &'static str,
        read: impl Fn(&mut Self) -> Result<(K, V), WireError>,
    ) -> Result<BTreeMap<K, V>, WireError> {
        let mut list = Self::list(self.frame, self.bytes(field)?);
        let mut members = BTreeMap::new();
        while !list.decoder.is_empty() {
            let (key, value) = read(&mut list)?;
            if members
                .last_key_value()
                .is_some_and(|(last, _)| *last >= key)
            {
                return Err(list.refuse(field, DecodeErrorKind::InvalidValue, None));
            }
            members.insert(key, value);
        }
        Ok(members)
    }

    pub(crate) fn named_digests(
        &mut self,
        field: &'static str,
    ) -> Result<BTreeMap<String, Digest32>, WireError> {
        self.members(field, |list| {
            Ok((list.text(field)?.to_owned(), list.digest(field)?))
        })
    }

    /// Refuses whatever comes after the last declared field.
    pub(crate) fn finish(self) -> Result<(), WireError> {
        let frame = self.frame;
        self.decoder.finish().map_err(|error| WireError::Decode {
            frame,
            field: "after the last field",
            seen: None,
            error,
        })
    }
}
