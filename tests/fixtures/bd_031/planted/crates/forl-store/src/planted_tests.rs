//! BD-031 fixture: an out-of-line `#[cfg(test)]` module. Nothing here is a site.

mod deeper;

pub fn planted() {
    let _ = forl_types::Refusal::new(998, None, "forl-store", String::new()); // CLEAN: test-only module
}
