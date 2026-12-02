//! BD-031 fixture: a source file `syn` cannot parse. `xtask lint refusals` exits 2 on it.

pub fn sites( {
    let _ = Refusal::new(502, None, "forl-store", String::new());
}
