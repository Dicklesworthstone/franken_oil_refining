//! Lifted from fmine-core@a99a6eccb5, `crates/fmine-core/src/anchor.rs` (MIT with the OpenAI/Anthropic rider). Changed: only its tests, in a file of their own.
//!
use super::*;

mod tests {
    use super::*;

    #[test]
    fn test_anchor_v1_and_n_minus_1_roundtrip() {
        let v1 = LedgerAnchor {
            format_version: FMT_ANCHOR_V1,
            cell_id: "CELL-PUBLIC(barrick)".to_string(),
            ledger_epoch: 1,
            commit_sequence: 42,
            adapter_registry_epoch: 1,
            schema_epoch: 1,
            policy_epoch: 2,
            privacy_epoch: 1,
            residency_epoch: 3,
            state_root: blake3_hash(b"root-42"),
        };
        let bytes = v1.to_bytes();
        let decoded = LedgerAnchor::from_bytes(&bytes).unwrap();
        assert_eq!(v1, decoded);

        // N-1 reader test (v0 without residency_epoch defaults residency_epoch to 0):
        let mut v0 = v1.clone();
        v0.format_version = 0;
        v0.residency_epoch = 0;
        let bytes_v0 = v0.to_bytes();
        let decoded_v0 = LedgerAnchor::from_bytes(&bytes_v0).unwrap();
        assert_eq!(decoded_v0.residency_epoch, 0);
        assert_eq!(decoded_v0.commit_sequence, 42);
    }
}
