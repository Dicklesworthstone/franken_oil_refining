// Round the exact binary64 fraction times the card denominator to nearest,
// ties to even. A floating multiply would round before the integer tie test
// and cannot represent every u64 denominator. The product uses at most 117 bits.
pub(crate) fn quantize_fraction(fraction: f64, denominator: u64) -> u64 {
    debug_assert!((0.0..=1.0).contains(&fraction));
    let bits = fraction.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as u32;
    if exponent == 0 {
        // Every subnormal times u64::MAX is less than half a quantum.
        return 0;
    }
    let shift = 1075 - exponent;
    if shift >= 128 {
        return 0;
    }
    let significand = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let product = u128::from(significand) * u128::from(denominator);
    let whole = product >> shift;
    let remainder = product & ((1u128 << shift) - 1);
    let half = 1u128 << (shift - 1);
    (whole + u128::from(remainder > half || (remainder == half && whole & 1 != 0))) as u64
}
