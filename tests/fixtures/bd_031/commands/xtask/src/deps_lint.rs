//! Another command (`lint deps`) raising check-licence's 508 subcase: INV-OWN-07 fails it.

use forl_types::Refusal;

pub fn planted() -> Refusal {
    Refusal::new(508, Some("check_licence_taint"), "xtask", String::new()) // FINDING unregistered_raiser
}
