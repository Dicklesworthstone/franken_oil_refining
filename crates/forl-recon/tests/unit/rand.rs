//! Lifted from fmine-core@a99a6eccb5, `crates/fmine-core/src/rand.rs` (MIT with the OpenAI/Anthropic rider). Changed: only its tests, in a file of their own.
//!
use super::*;

mod tests {
    use super::*;

    #[test]
    fn test_philox4x32_known_answers() {
        let cases: [([u32; 4], [u32; 2], [u32; 4]); 3] = [
            (
                [0, 0, 0, 0],
                [0, 0],
                [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8],
            ),
            (
                [0xffff_ffff; 4],
                [0xffff_ffff; 2],
                [0x408f_276d, 0x41c8_3b0e, 0xa20b_c7c6, 0x6d54_51fd],
            ),
            (
                [0x243f_6a88, 0x85a3_08d3, 0x1319_8a2e, 0x0370_7344],
                [0xa409_3822, 0x299f_31d0],
                [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1],
            ),
        ];
        for (ctr, key, want) in cases {
            assert_eq!(philox4x32_10(ctr, key), want);
        }
    }

    #[test]
    fn test_sobol_owen_stratification() {
        // 64 Owen-scrambled Sobol points in [0, 1)^2 must cover all four quadrants evenly (16 each).
        let mut quadrants = [0usize; 4];
        for i in 0..64 {
            let (u, v) = sobol_owen_2d(i, 42);
            let q = usize::from(u >= 0.5) * 2 + usize::from(v >= 0.5);
            quadrants[q] += 1;
        }
        assert_eq!(quadrants, [16, 16, 16, 16]);
    }
}
