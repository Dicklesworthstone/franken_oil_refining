use forl_stream::AtomicWeights;
use forl_types::Digest32;

// Supplied test edition, in femtograms per nanomole. Its actual values and
// revision are bound together by AtomicWeights::digest().
pub fn atomic_weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("forl.test.fcc.weights.v1", b"CHSNO fixture"),
        &[
            (1, 1_008_000),
            (6, 12_011_000),
            (7, 14_007_000),
            (8, 15_999_000),
            (16, 32_060_000),
        ],
    )
    .unwrap()
}
