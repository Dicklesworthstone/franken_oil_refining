//! The part of DER that time stamps and their certificates use. A length that is not the shortest is refused, so bytes have one
//! reading.

/// A value with its tag, and with the bytes of both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Node<'a> {
    pub(super) tag: u8,
    pub(super) body: &'a [u8],
    pub(super) raw: &'a [u8],
}

pub(super) const BOOLEAN: u8 = 0x01;
pub(super) const INTEGER: u8 = 0x02;
pub(super) const BITS: u8 = 0x03;
pub(super) const OCTETS: u8 = 0x04;
pub(super) const NULL: u8 = 0x05;
pub(super) const OID: u8 = 0x06;
pub(super) const UTF8: u8 = 0x0c;
pub(super) const PRINTABLE: u8 = 0x13;
pub(super) const ASCII: u8 = 0x16;
pub(super) const UTC_TIME: u8 = 0x17;
pub(super) const TIME: u8 = 0x18;
pub(super) const SEQUENCE: u8 = 0x30;
pub(super) const SET: u8 = 0x31;

/// `[number]` around other values.
pub(super) const fn within(number: u8) -> u8 {
    0xa0 | number
}

impl<'a> Node<'a> {
    /// The first value of `bytes`, and what comes after it.
    fn first(bytes: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let (&tag, rest) = bytes.split_first()?;
        let (&short, rest) = rest.split_first()?;
        // A tag number of 31 or more goes on in the next byte. Nothing here has one.
        if tag & 0x1f == 0x1f {
            return None;
        }
        let (length, rest) = if short < 0x80 {
            (usize::from(short), rest)
        } else {
            let (long, rest) = rest.split_at_checked(usize::from(short & 0x7f))?;
            if long.len() > 4 || long.first().is_none_or(|first| *first == 0) {
                return None;
            }
            let length = long.iter().fold(0, |sum, b| (sum << 8) | usize::from(*b));
            if length < 0x80 {
                return None;
            }
            (length, rest)
        };
        let (body, rest) = rest.split_at_checked(length)?;
        let raw = &bytes[..bytes.len() - rest.len()];
        Some((Self { tag, body, raw }, rest))
    }

    /// The one value that these bytes are.
    pub(super) fn all(bytes: &'a [u8]) -> Option<Self> {
        Self::first(bytes).and_then(|(node, rest)| rest.is_empty().then_some(node))
    }

    /// The values in this one, which has to have this tag.
    pub(super) fn parts(self, tag: u8) -> Option<Vec<Self>> {
        let mut rest = self.is(tag)?;
        let mut parts = Vec::new();
        while !rest.is_empty() {
            let (node, after) = Self::first(rest)?;
            parts.push(node);
            rest = after;
        }
        Some(parts)
    }

    pub(super) fn is(self, tag: u8) -> Option<&'a [u8]> {
        (self.tag == tag).then_some(self.body)
    }

    /// A whole number that is not below zero, without the nought that shows it.
    pub(super) fn natural(self) -> Option<&'a [u8]> {
        match self.is(INTEGER)? {
            [0] => Some(&[]),
            [0, rest @ ..] if rest[0] >= 0x80 => Some(rest),
            [first, ..] if (1..0x80).contains(first) => Some(self.body),
            _ => None,
        }
    }

    pub(super) fn small(self) -> Option<u32> {
        let bytes = self.natural()?;
        let add = |sum, b: &u8| (sum << 8) | u32::from(*b);
        (bytes.len() <= 4).then(|| bytes.iter().fold(0, add))
    }

    /// An object identifier: numbers in groups of seven bits, the last group of each without the high bit.
    pub(super) fn name(self) -> Option<&'a [u8]> {
        let ends = |b: &u8| *b < 0x80;
        let mut numbers = self.is(OID)?.split_inclusive(ends);
        let whole = |n: &[u8]| n[0] != 0x80 && n.last().is_some_and(ends);
        (!self.body.is_empty() && numbers.all(whole)).then_some(self.body)
    }

    /// Whole bytes in a BIT STRING.
    pub(super) fn bits(self) -> Option<&'a [u8]> {
        self.is(BITS)?.strip_prefix(&[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_have_one_reading() {
        let long = [&[OCTETS, 0x81, 0x80][..], &[7; 128]].concat();
        let node = Node::all(&long).unwrap();
        assert_eq!((node.body.len(), node.raw.len()), (128, 131));
        let longer = [&[OCTETS, 0x82, 0, 0x80][..], &[7; 128]].concat();
        assert_eq!(Node::all(&longer), None);
        for wrong in [
            &[][..],
            &[OCTETS],
            &[OCTETS, 2, 1],          // shorter than it says
            &[OCTETS, 1, 1, 0],       // something behind it
            &[OCTETS, 0x80, 0, 0],    // no length
            &[OCTETS, 0x81, 1, 5],    // a long length for a short value
            &[OCTETS, 0x82, 0, 1, 5], // with a nought before it
            &[0x1f, 1, 0],            // a long tag
        ] {
            assert_eq!(Node::all(wrong), None, "{wrong:?}");
        }
        let number = |body: &[u8]| {
            let bytes = [&[INTEGER, body.len() as u8], body].concat();
            Node::all(&bytes).unwrap().small()
        };
        assert_eq!(number(&[0]), Some(0));
        assert_eq!(number(&[0, 0x80]), Some(128));
        assert_eq!(number(&[1, 0, 1]), Some(65_537));
        for wrong in [&[][..], &[0xff], &[0, 1], &[0, 0], &[1, 0, 0, 0, 0]] {
            assert_eq!(number(wrong), None, "{wrong:?}");
        }
        let name = |body: &[u8]| {
            let bytes = [&[OID, body.len() as u8], body].concat();
            Node::all(&bytes).unwrap().name().is_some()
        };
        assert!(name(&[43]) && name(&[42, 0x86, 0x48, 1]));
        for wrong in [&[][..], &[42, 0x86], &[42, 0x80, 1], &[0x80]] {
            assert!(!name(wrong), "{wrong:?}");
        }
        let two = [SEQUENCE, 5, INTEGER, 1, 1, OCTETS, 0];
        assert_eq!(Node::all(&two).unwrap().parts(SEQUENCE).unwrap().len(), 2);
        assert_eq!(Node::all(&two).unwrap().parts(SET), None);
        assert_eq!(Node::all(&two[..4]), None);
    }
}
