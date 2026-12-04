//! A planted 112 `grade_token_bare_name` raised from forl-tankage, which §60.9 does not register: INV-OWN-07 fails it.

use forl_types::Refusal;

pub fn planted(token: &str) -> Refusal {
    Refusal::new(112, Some("grade_token_bare_name"), "forl-tankage", token.to_owned()) // FINDING unregistered_raiser
}
