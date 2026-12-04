//! The `check-licence` command: its registered subcases pass.

use forl_types::Refusal;

mod walk;

pub fn taint() -> Refusal {
    Refusal::new(508, Some("check_licence_taint"), "xtask", String::new())
}

pub fn no_fit() -> Refusal {
    Refusal::new(509, Some("check_licence_no_fit"), "xtask", String::new())
}
