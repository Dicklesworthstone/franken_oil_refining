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
    /// The log's last frame, which the disk holds in part: cut short, or as long as it should be with zeros where the
    /// bytes were never written.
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

/// Whether the first `n` bytes of `h` are a frame's header, or the beginning of one. The others are zeros.
fn begins(h: &[u8; HEADER], n: usize) -> bool {
    let len = u32::from_le_bytes(h[4..8].try_into().unwrap()) as usize;
    h[..n.min(4)] == MAGIC[..n.min(4)]
        // Damage to either length word must not turn a committed frame into a partial tail.
        && (8..n.min(12)).all(|i| h[i] == !h[i - 4])
        && len <= MAX_RECORD
        && (n < 8 || len > 0)
        && (n <= 12 || h[12..n] == Digest32::of(HEADER_DOMAIN, &h[4..8]).as_bytes()[..n - 12])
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
    if !begins(&h, n) {
        // The block that holds the header, or its end, was never written: a beginning, and from there zeros to the
        // end of the file. No frame is longer than this, so what has more of them is damage. Fewer may still cover several
        // whole records: only a checkpoint tells (CONTRACT.md, INV-STORE-01).
        let written = h.iter().rposition(|byte| *byte != 0).map_or(0, |i| i + 1);
        let longest = (HEADER + MAX_RECORD + 32) as u64;
        if remaining > longest || !begins(&h, written) {
            return Err(StoreError::Corrupt { offset });
        }
        let mut rest = vec![0; remaining as usize - n];
        file.read_exact(&mut rest)
            .map_err(|e| StoreError::io(path, e))?;
        if rest.iter().any(|byte| *byte != 0) {
            return Err(StoreError::Corrupt { offset });
        }
        return Ok(Frame::Partial);
    }
    let len = u32::from_le_bytes(h[4..8].try_into().unwrap()) as usize;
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
        // One digest in 2^64 ends in eight zeros. The end of the log's last frame was never written.
        if remaining == total && hash[24..] == [0; 8] {
            return Ok(Frame::Partial);
        }
        return Err(StoreError::Corrupt { offset });
    }
    Ok(Frame::Record(
        record::decode(&payload, digest)?,
        offset + total,
    ))
}

// A damaged pair of length words could cover later committed records. Check for
// an intact successor before granting permission to truncate. Only a bounded
// (at most MAX_RECORD + frame overhead) candidate tail is inspected. What lies in
// the torn record's own body is no successor, even when it looks like one: a body
// may hold a copy of another journal's frames. The body counts as its own only if it
// ends where the frame's length ends the record, so a false length hides nothing.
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
    let own = tail
        .get(HEADER..)
        .and_then(record::inline_body)
        .filter(|body| body.end == u32::from_le_bytes(tail[4..8].try_into().unwrap()) as usize)
        .unwrap_or_default();
    for (i, marker) in tail.windows(MAGIC.len()).enumerate().skip(1) {
        if marker != MAGIC || i.checked_sub(HEADER).is_some_and(|at| own.contains(&at)) {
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
