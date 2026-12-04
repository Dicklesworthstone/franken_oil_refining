//! The registered raiser of 112 `grade_token_bare_name` (P3R-R1): passes.

use crate::Refusal;

pub fn bare(token: &str) -> Refusal {
    Refusal::new(112, Some("grade_token_bare_name"), "forl-types", token.to_owned())
}
