//! BD-031 fixture: a module declared by a test-only module is test-only too. Nothing here is a site.

pub fn planted() {
    let _ = forl_types::Refusal::new(997, None, "forl-store", String::new()); // CLEAN: test-only module
}
