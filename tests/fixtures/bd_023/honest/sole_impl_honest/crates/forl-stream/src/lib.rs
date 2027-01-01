//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn share() {}

#[cfg(test)]
mod tests {
    struct Stub;
    impl forl_basis::ExactApportioner for Stub {}
}
