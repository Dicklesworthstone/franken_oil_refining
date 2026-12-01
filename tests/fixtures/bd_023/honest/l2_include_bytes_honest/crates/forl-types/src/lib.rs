//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn f() -> u8 {
    0
}

#[cfg(test)]
mod tests {
    const FIXTURE: &[u8] = include_bytes!("fixture.bin");

    #[test]
    fn embedded() {
        assert_eq!(FIXTURE.len(), 4);
    }
}
