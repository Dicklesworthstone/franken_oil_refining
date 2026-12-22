use crate::{
    LogRecord, StoreError,
    record::{self, LOG_DOMAIN},
};
use forl_types::Digest32;
use std::io::{self, Read, Seek, SeekFrom, Write};

pub(crate) const HEADER: usize = 44;
const HEADER_DOMAIN: &str = "forl.frame-length.v1";
pub(crate) const MAX_RECORD: usize = 8 * 1024 * 1024;
const MAGIC: &[u8; 4] = b"FRL1";

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
pub(crate) enum Frame {
    Record(LogRecord, u64),
    Partial,
}

pub(crate) fn write(file: &mut impl Write, bytes: &[u8], digest: Digest32) -> io::Result<()> {
    let len = bytes.len() as u32;
    file.write_all(MAGIC)?;
    file.write_all(&len.to_le_bytes())?;
    file.write_all(&(!len).to_le_bytes())?;
    file.write_all(Digest32::of(HEADER_DOMAIN, &len.to_le_bytes()).as_bytes())?;
    file.write_all(bytes)?;
    file.write_all(digest.as_bytes())
}

pub(crate) fn read(
    file: &mut (impl Read + Seek),
    path: &std::path::Path,
    offset: u64,
    size: u64,
) -> Result<Frame, StoreError> {
    let remaining = size.saturating_sub(offset);
    let n = remaining.min(HEADER as u64) as usize;
    let mut h = [0u8; HEADER];
    file.seek(SeekFrom::Start(offset))
        .and_then(|_| file.read_exact(&mut h[..n]))
        .map_err(|e| StoreError::io(path, e))?;
    if h[..n.min(4)] != MAGIC[..n.min(4)] {
        return Err(StoreError::Corrupt { offset });
    }
    // Damage to either length word must not turn a committed frame into a partial tail.
    for i in 8..n.min(12) {
        if h[i] != !h[i - 4] {
            return Err(StoreError::Corrupt { offset });
        }
    }
    let len = u32::from_le_bytes(h[4..8].try_into().unwrap()) as usize;
    if len > MAX_RECORD || (n >= 8 && len == 0) {
        return Err(StoreError::Corrupt { offset });
    }
    if n > 12 && h[12..n] != Digest32::of(HEADER_DOMAIN, &h[4..8]).as_bytes()[..n - 12] {
        return Err(StoreError::Corrupt { offset });
    }
    let total = (HEADER + len + 32) as u64;
    if n < HEADER || remaining < total {
        return Ok(Frame::Partial);
    }
    let mut payload = vec![0; len];
    let mut hash = [0u8; 32];
    file.read_exact(&mut payload)
        .and_then(|_| file.read_exact(&mut hash))
        .map_err(|e| StoreError::io(path, e))?;
    let digest = Digest32::from_bytes(hash);
    if Digest32::of(LOG_DOMAIN, &payload) != digest {
        return Err(StoreError::Corrupt { offset });
    }
    Ok(Frame::Record(
        record::decode(&payload, digest)?,
        offset + total,
    ))
}

// A damaged pair of length words could cover later committed records. Check for
// an intact successor before granting permission to truncate. Only a bounded
// (at most MAX_RECORD + frame overhead) candidate tail is inspected.
pub(crate) fn check_tail(
    file: &mut (impl Read + Seek),
    path: &std::path::Path,
    offset: u64,
    size: u64,
    next_seq: u64,
) -> Result<(), StoreError> {
    file.seek(SeekFrom::Start(offset))
        .map_err(|e| StoreError::io(path, e))?;
    let mut tail = vec![0; (size - offset) as usize];
    file.read_exact(&mut tail)
        .map_err(|e| StoreError::io(path, e))?;
    for (i, marker) in tail.windows(MAGIC.len()).enumerate().skip(1) {
        if marker != MAGIC {
            continue;
        }
        let rest = &tail[i..];
        if rest.len() < HEADER {
            continue;
        }
        let len = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
        let complement = u32::from_le_bytes(rest[8..12].try_into().unwrap());
        if len > MAX_RECORD || complement != !(len as u32) || rest.len() < HEADER + len + 32 {
            continue;
        }
        if &rest[12..HEADER] != Digest32::of(HEADER_DOMAIN, &rest[4..8]).as_bytes() {
            continue;
        }
        let payload = &rest[HEADER..HEADER + len];
        // Sequence is the first fixed-width canonical field. Filter candidates before hashing.
        if payload.len() < 9
            || payload[0] != 8
            || u64::from_le_bytes(payload[1..9].try_into().unwrap()) <= next_seq
        {
            continue;
        }
        let digest =
            Digest32::from_bytes(rest[HEADER + len..HEADER + len + 32].try_into().unwrap());
        if Digest32::of(LOG_DOMAIN, payload) == digest && record::decode(payload, digest).is_ok() {
            return Err(StoreError::Corrupt { offset });
        }
    }
    Ok(())
}
