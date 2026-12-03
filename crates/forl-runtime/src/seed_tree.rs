//! C0 cross-ISA keyed Philox4x32-10 seed tree (§61.5; BD-033).
//!
//! Every simulation RNG stream derives deterministically from a root seed and a
//! canonical key path (`DesignId`, `SeedBlockId`, `WorldIndex` axes, purpose),
//! encoded with `forl_types::Encoder` and hashed via `Digest32::of`.
//!
//! Arithmetic is pure fixed-width integer (`u32`/`u64`), with zero floats, zero
//! `HashMap` iteration, and zero dependence on `Cx::random_u64` or wall time:
//! bit-identical on aarch64 and x86-64, debug and release (`C0ExactCrossIsa`).

use forl_types::{DesignId, Digest32, Encoder};

/// Domain tag for canonical seed-tree key derivation.
pub const SEED_TREE_DOMAIN: &str = "forl.seed-tree.v1";

/// Domain tag for stream-output digests used in cross-ISA golden checks.
pub const STREAM_DIGEST_DOMAIN: &str = "forl.seed-stream-digest.v1";

// Standard Salmon et al. (SC11) Philox4x32-10 multipliers and Weyl constants.
const PHILOX_M4X32_0: u64 = 0xD251_1F53;
const PHILOX_M4X32_1: u64 = 0xCD9E_8D57;
const PHILOX_W32_0: u32 = 0x9E37_79B9;
const PHILOX_W32_1: u32 = 0xBB67_AE85;

/// Root seed of a scenario or replay tree (32 canonical bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RootSeed(pub Digest32);

impl RootSeed {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(Digest32::from_bytes(bytes))
    }

    pub fn from_label(label: &str) -> Self {
        Self(Digest32::of("forl.root-seed.v1", label.as_bytes()))
    }

    pub const fn digest(self) -> Digest32 {
        self.0
    }
}

/// Canonical key path for deriving a keyed Philox counter stream (§61.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeedKeyPath {
    pub design_id: DesignId,
    pub seed_block_id: String,
    pub world_axes: Vec<(String, i64)>,
    pub purpose: String,
}

impl SeedKeyPath {
    pub fn new(
        design_id: DesignId,
        seed_block_id: impl Into<String>,
        world_axes: Vec<(String, i64)>,
        purpose: impl Into<String>,
    ) -> Self {
        Self {
            design_id,
            seed_block_id: seed_block_id.into(),
            world_axes,
            purpose: purpose.into(),
        }
    }

    /// Encode this path canonically using `forl_types::Encoder`.
    /// World axes are sorted by `(axis_name, value)` so equivalent sets hash identically.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut axes = self.world_axes.clone();
        axes.sort();
        let mut enc = Encoder::new();
        enc.field(SEED_TREE_DOMAIN.as_bytes());
        enc.field(self.design_id.as_str().as_bytes());
        enc.field(self.seed_block_id.as_bytes());
        enc.field(self.purpose.as_bytes());
        let mut axes_enc = Encoder::new();
        for (axis, value) in &axes {
            axes_enc.field(axis.as_bytes());
            axes_enc.field(&value.to_le_bytes());
        }
        enc.field(&axes_enc.into_bytes());
        enc.into_bytes()
    }
}

/// Evaluate one standard Philox4x32-10 block (`ctr`, `key`) -> 4×`u32`.
#[must_use]
pub const fn philox4x32_10(mut ctr: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
    let mut round = 0usize;
    while round < 10 {
        let p0 = (PHILOX_M4X32_0) * (ctr[0] as u64);
        let p1 = (PHILOX_M4X32_1) * (ctr[2] as u64);
        let hi0 = (p0 >> 32) as u32;
        let lo0 = p0 as u32;
        let hi1 = (p1 >> 32) as u32;
        let lo1 = p1 as u32;
        ctr = [hi1 ^ ctr[1] ^ key[0], lo1, hi0 ^ ctr[3] ^ key[1], lo0];
        key[0] = key[0].wrapping_add(PHILOX_W32_0);
        key[1] = key[1].wrapping_add(PHILOX_W32_1);
        round += 1;
    }
    ctr
}

/// Keyed Philox4x32-10 stream derived from a [`RootSeed`] and [`SeedKeyPath`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhiloxStream {
    stream_id: Digest32,
    key: [u32; 2],
    counter_hi: [u32; 2],
    block_index: u64,
    buffer: [u32; 4],
    word_pos: usize,
}

impl PhiloxStream {
    /// Derive a stream purely from `(root, path.canonical_bytes())`.
    #[must_use]
    pub fn derive(root: RootSeed, path: &SeedKeyPath) -> Self {
        let mut material = Encoder::new();
        material.field(root.digest().as_bytes());
        material.field(&path.canonical_bytes());
        let derived = Digest32::of(SEED_TREE_DOMAIN, &material.into_bytes());
        let bytes = derived.as_bytes();
        let key = [
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
        ];
        // Upper 64 bits of the 128-bit Philox counter come from the stream digest
        // for full 128-bit separation across derived key paths.
        let counter_hi = [
            u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
        ];
        Self {
            stream_id: derived,
            key,
            counter_hi,
            block_index: 0,
            buffer: [0; 4],
            word_pos: 4,
        }
    }

    /// Stable canonical identifier of this derived stream (independent of draws taken).
    #[must_use]
    pub const fn stream_id(&self) -> Digest32 {
        self.stream_id
    }

    /// Next deterministic `u32` draw.
    pub fn next_u32(&mut self) -> u32 {
        if self.word_pos >= 4 {
            let lo = self.block_index as u32;
            let mid = (self.block_index >> 32) as u32;
            self.buffer =
                philox4x32_10([lo, mid, self.counter_hi[0], self.counter_hi[1]], self.key);
            self.block_index = self.block_index.wrapping_add(1);
            self.word_pos = 0;
        }
        let value = self.buffer[self.word_pos];
        self.word_pos += 1;
        value
    }

    /// Next deterministic `u64` draw (two consecutive little-endian `u32` words).
    pub fn next_u64(&mut self) -> u64 {
        let lo = u64::from(self.next_u32());
        let hi = u64::from(self.next_u32());
        lo | (hi << 32)
    }

    /// Fill `dest` with deterministic bytes from this stream.
    pub fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(4) {
            let word = self.next_u32().to_le_bytes();
            chunk.copy_from_slice(&word[..chunk.len()]);
        }
    }

    /// Compute the canonical BLAKE3 digest over `count` consecutive `next_u64` draws
    /// from a fresh copy of this stream's current position.
    #[must_use]
    pub fn stream_digest(&self, count: usize) -> Digest32 {
        let mut clone = self.clone();
        let mut bytes = Vec::with_capacity(count * 8);
        for _ in 0..count {
            bytes.extend_from_slice(&clone.next_u64().to_le_bytes());
        }
        Digest32::of(STREAM_DIGEST_DOMAIN, &bytes)
    }
}

/// Hierarchical seed tree anchored at one [`RootSeed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedTree {
    root: RootSeed,
}

impl SeedTree {
    pub const fn new(root: RootSeed) -> Self {
        Self { root }
    }

    pub const fn root(self) -> RootSeed {
        self.root
    }

    #[must_use]
    pub fn stream(self, path: &SeedKeyPath) -> PhiloxStream {
        PhiloxStream::derive(self.root, path)
    }
}
