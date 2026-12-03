//! Merkle Mountain Range (MMR) accumulator, inclusion proofs, `Checkpoint`, and `SegmentHeader` (§62.3, §62.7; BD-034.1).
//!
//! Every committed log record digest is appended to the MMR in sequence order (`1..=seq`).
//! Checkpoints bind `(seq, head, mmr_root, projection, signature)` canonically so offline
//! verifiers can prove any historical record's membership against a signed checkpoint root
//! without scanning the full log.

use crate::StoreError;
use forl_types::{CanonicalRecord, DecodeErrorKind, Decoder, Digest32, Encoder};

/// Canonical domain tags for MMR hashing, checkpoints, and segment headers.
pub const MMR_LEAF_DOMAIN: &str = "forl.mmr.leaf.v1";
pub const MMR_NODE_DOMAIN: &str = "forl.mmr.node.v1";
pub const MMR_ROOT_DOMAIN: &str = "forl.mmr.root.v1";
pub const CHECKPOINT_DOMAIN: &str = "forl.store.checkpoint.v1";
pub const SEGMENT_HEADER_DOMAIN: &str = "forl.store.segment.v1";

fn hash_leaf(seq: u64, record_digest: Digest32) -> Digest32 {
    let mut enc = Encoder::new();
    enc.field(&seq.to_le_bytes());
    enc.field(record_digest.as_bytes());
    Digest32::of(MMR_LEAF_DOMAIN, &enc.into_bytes())
}

fn hash_node(left: Digest32, right: Digest32) -> Digest32 {
    let mut bytes = [0u8; 64];
    bytes[..32].copy_from_slice(left.as_bytes());
    bytes[32..].copy_from_slice(right.as_bytes());
    Digest32::of(MMR_NODE_DOMAIN, &bytes)
}

fn bag_peaks(leaf_count: u64, peaks: &[(u32, Digest32)]) -> Digest32 {
    let mut enc = Encoder::new();
    enc.field(&leaf_count.to_le_bytes());
    for &(height, digest) in peaks {
        enc.field(&height.to_le_bytes());
        enc.field(digest.as_bytes());
    }
    Digest32::of(MMR_ROOT_DOMAIN, &enc.into_bytes())
}

/// Direction of a sibling hash along a Merkle path inside one MMR mountain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiblingSide {
    Left,
    Right,
}

/// One step in a Merkle inclusion proof inside a mountain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProofStep {
    pub side: SiblingSide,
    pub sibling: Digest32,
}

/// Self-contained MMR inclusion proof for record `seq` (`1..=leaf_count`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MmrProof {
    pub seq: u64,
    pub leaf_count: u64,
    pub record_digest: Digest32,
    pub mountain_height: u32,
    pub path: Vec<ProofStep>,
    /// All peaks `(height, digest)` in canonical descending-height order, with this
    /// record's mountain at `peak_index`.
    pub peaks: Vec<(u32, Digest32)>,
    pub peak_index: usize,
}

impl MmrProof {
    /// Recompute the mountain peak from `(seq, record_digest, path)` and bag all peaks
    /// against `expected_root`. Returns `true` iff every check matches bit-for-bit.
    #[must_use]
    pub fn verify(&self, expected_root: Digest32) -> bool {
        if self.seq == 0 || self.seq > self.leaf_count {
            return false;
        }
        if self.peak_index >= self.peaks.len() {
            return false;
        }
        let Some(&(declared_height, declared_peak)) = self.peaks.get(self.peak_index) else {
            return false;
        };
        if declared_height != self.mountain_height || self.path.len() != declared_height as usize {
            return false;
        }
        // Check heights strictly descend, sum of 2^height equals leaf_count, and `seq` falls inside `peak_index`'s interval.
        let mut total: u64 = 0;
        let mut target_offset: u64 = 0;
        let mut prev_h: Option<u32> = None;
        for (i, &(h, _)) in self.peaks.iter().enumerate() {
            if h >= 63 || prev_h.is_some_and(|p| h >= p) {
                return false;
            }
            if i == self.peak_index {
                target_offset = total;
            }
            prev_h = Some(h);
            total = match total.checked_add(1u64 << h) {
                Some(v) => v,
                None => return false,
            };
        }
        if total != self.leaf_count {
            return false;
        }
        let target_size = 1u64 << declared_height;
        if self.seq <= target_offset || self.seq > target_offset + target_size {
            return false;
        }
        let local_index = self.seq - 1 - target_offset;

        let mut acc = hash_leaf(self.seq, self.record_digest);
        for (bit, step) in self.path.iter().enumerate() {
            let expected_side = if ((local_index >> bit) & 1) == 1 {
                SiblingSide::Left
            } else {
                SiblingSide::Right
            };
            if step.side != expected_side {
                return false;
            }
            acc = match step.side {
                SiblingSide::Left => hash_node(step.sibling, acc),
                SiblingSide::Right => hash_node(acc, step.sibling),
            };
        }
        if acc != declared_peak {
            return false;
        }
        bag_peaks(self.leaf_count, &self.peaks) == expected_root
    }
}

/// Complete binary-tree mountain stored as flat levels (level 0 = leaves, top = peak).
#[derive(Clone, Debug)]
struct Mountain {
    height: u32,
    /// `levels[h]` has `2^(height - h)` digests.
    levels: Vec<Vec<Digest32>>,
}

impl Mountain {
    fn single(leaf: Digest32) -> Self {
        Self {
            height: 0,
            levels: vec![vec![leaf]],
        }
    }

    fn peak(&self) -> Digest32 {
        self.levels[self.height as usize][0]
    }

    fn merge(left: Self, right: Self) -> Self {
        debug_assert_eq!(left.height, right.height);
        let new_height = left.height + 1;
        let mut levels = Vec::with_capacity(new_height as usize + 1);
        for (mut l_lvl, r_lvl) in left.levels.into_iter().zip(right.levels) {
            l_lvl.extend(r_lvl);
            levels.push(l_lvl);
        }
        let top_left = levels[new_height as usize - 1][0];
        let top_right = levels[new_height as usize - 1][1];
        levels.push(vec![hash_node(top_left, top_right)]);
        Self {
            height: new_height,
            levels,
        }
    }

    fn size(&self) -> u64 {
        1u64 << self.height
    }

    fn proof_path(&self, local_index: usize) -> Vec<ProofStep> {
        let mut path = Vec::with_capacity(self.height as usize);
        let mut idx = local_index;
        for level in self.levels.iter().take(self.height as usize) {
            let is_right = (idx & 1) == 1;
            let sib_idx = idx ^ 1;
            let sibling = level[sib_idx];
            path.push(ProofStep {
                side: if is_right {
                    SiblingSide::Left
                } else {
                    SiblingSide::Right
                },
                sibling,
            });
            idx >>= 1;
        }
        path
    }
}

/// Append-only BLAKE3 Merkle Mountain Range over log record digests.
#[derive(Clone, Debug, Default)]
pub struct MmrAccumulator {
    leaf_count: u64,
    mountains: Vec<Mountain>,
}

impl MmrAccumulator {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Build an accumulator from an ordered slice of 1-based record digests.
    #[must_use]
    pub fn from_digests(digests: &[Digest32]) -> Self {
        let mut acc = Self::new();
        for &d in digests {
            acc.push(d);
        }
        acc
    }

    #[must_use]
    pub const fn len(&self) -> u64 {
        self.leaf_count
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.leaf_count == 0
    }

    /// Append the next record digest (`seq = leaf_count + 1`).
    pub fn push(&mut self, record_digest: Digest32) {
        self.leaf_count += 1;
        let leaf = hash_leaf(self.leaf_count, record_digest);
        let mut current = Mountain::single(leaf);
        while self
            .mountains
            .last()
            .is_some_and(|prev| prev.height == current.height)
        {
            let left = self.mountains.pop().expect("checked non-empty");
            current = Mountain::merge(left, current);
        }
        self.mountains.push(current);
    }

    /// Canonical peaks in descending height order.
    #[must_use]
    pub fn peaks(&self) -> Vec<(u32, Digest32)> {
        self.mountains
            .iter()
            .map(|m| (m.height, m.peak()))
            .collect()
    }

    /// Bagged canonical MMR root digest.
    #[must_use]
    pub fn root(&self) -> Digest32 {
        bag_peaks(self.leaf_count, &self.peaks())
    }

    /// Generate an inclusion proof for 1-based sequence `seq` carrying `record_digest`.
    pub fn prove(&self, seq: u64, record_digest: Digest32) -> Result<MmrProof, StoreError> {
        if seq == 0 || seq > self.leaf_count {
            return Err(StoreError::Invalid("MMR proof sequence out of range"));
        }
        let mut offset: u64 = 0;
        for (peak_index, mountain) in self.mountains.iter().enumerate() {
            let size = mountain.size();
            if seq <= offset + size {
                let local_idx = (seq - 1 - offset) as usize;
                let expected_leaf = hash_leaf(seq, record_digest);
                if mountain.levels[0][local_idx] != expected_leaf {
                    return Err(StoreError::RecordMismatch { seq });
                }
                return Ok(MmrProof {
                    seq,
                    leaf_count: self.leaf_count,
                    record_digest,
                    mountain_height: mountain.height,
                    path: mountain.proof_path(local_idx),
                    peaks: self.peaks(),
                    peak_index,
                });
            }
            offset += size;
        }
        Err(StoreError::Invalid("MMR peak lookup failed"))
    }
}

/// §62.3 store checkpoint binding log head, MMR root, optional projection digest, and optional signature ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub seq: u64,
    pub head: Digest32,
    pub mmr_root: Digest32,
    pub projection: Option<Digest32>,
    pub signature: Option<String>,
}

impl Checkpoint {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CHECKPOINT_DOMAIN.as_bytes());
        enc.field(&self.seq.to_le_bytes());
        enc.field(self.head.as_bytes());
        enc.field(self.mmr_root.as_bytes());
        match self.projection {
            None => enc.field(&[]),
            Some(d) => enc.field(d.as_bytes()),
        }
        match &self.signature {
            None => enc.field(&[]),
            Some(sig) => enc.field(sig.as_bytes()),
        }
        enc.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        let mut d = Decoder::new(CHECKPOINT_DOMAIN, bytes);
        if d.text()? != CHECKPOINT_DOMAIN {
            return Err(d.error(DecodeErrorKind::UnknownVersion).into());
        }
        let seq = u64::from_le_bytes(d.fixed()?);
        let head = Digest32::from_bytes(d.fixed()?);
        let mmr_root = Digest32::from_bytes(d.fixed()?);
        let projection = match d.field()? {
            [] => None,
            raw => {
                let arr: [u8; 32] = raw
                    .try_into()
                    .map_err(|_| d.error(DecodeErrorKind::InvalidValue))?;
                Some(Digest32::from_bytes(arr))
            }
        };
        let signature = match d.text()? {
            "" => None,
            s => Some(s.to_owned()),
        };
        d.finish()?;
        Ok(Self {
            seq,
            head,
            mmr_root,
            projection,
            signature,
        })
    }

    #[must_use]
    pub fn digest(&self) -> Digest32 {
        Digest32::of(CHECKPOINT_DOMAIN, &self.encode())
    }
}

impl CanonicalRecord for Checkpoint {
    type Error = StoreError;
    const SCHEMA: &'static str = CHECKPOINT_DOMAIN;

    fn encode(&self) -> Vec<u8> {
        Self::encode(self)
    }

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        Self::decode(bytes)
    }
}

/// §62.3 segment header for multi-segment rotation and offline chain verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentHeader {
    pub segment: u32,
    pub first_seq: u64,
    pub prev_last: Digest32,
    pub codec: u32,
}

impl SegmentHeader {
    pub const PROVISIONAL_CODEC_V1: u32 = 1;

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(SEGMENT_HEADER_DOMAIN.as_bytes());
        enc.field(&self.segment.to_le_bytes());
        enc.field(&self.first_seq.to_le_bytes());
        enc.field(self.prev_last.as_bytes());
        enc.field(&self.codec.to_le_bytes());
        enc.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        let mut d = Decoder::new(SEGMENT_HEADER_DOMAIN, bytes);
        if d.text()? != SEGMENT_HEADER_DOMAIN {
            return Err(d.error(DecodeErrorKind::UnknownVersion).into());
        }
        let segment = u32::from_le_bytes(d.fixed()?);
        let first_seq = u64::from_le_bytes(d.fixed()?);
        if first_seq == 0 {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        let prev_last = Digest32::from_bytes(d.fixed()?);
        let codec = u32::from_le_bytes(d.fixed()?);
        if codec == 0 {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        d.finish()?;
        Ok(Self {
            segment,
            first_seq,
            prev_last,
            codec,
        })
    }
}

impl CanonicalRecord for SegmentHeader {
    type Error = StoreError;
    const SCHEMA: &'static str = SEGMENT_HEADER_DOMAIN;

    fn encode(&self) -> Vec<u8> {
        Self::encode(self)
    }

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        Self::decode(bytes)
    }
}

/// INV-STORE-03 helper: detect well-known secret/key/seed-root markers before persisting bytes.
#[must_use]
pub fn contains_secret_marker(bytes: &[u8]) -> bool {
    const MARKERS: &[&[u8]] = &[
        b"-----BEGIN PRIVATE KEY-----",
        b"-----BEGIN OPENSSH PRIVATE KEY-----",
        b"-----BEGIN RSA PRIVATE KEY-----",
        b"-----BEGIN EC PRIVATE KEY-----",
        b"forl.secret.arena-root",
        b"forl.secret.signing-key",
    ];
    MARKERS
        .iter()
        .any(|marker| bytes.windows(marker.len()).any(|w| w == *marker))
}
