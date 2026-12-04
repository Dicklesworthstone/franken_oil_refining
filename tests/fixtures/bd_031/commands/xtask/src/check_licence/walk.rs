//! A submodule of `check-licence` is the same command.

use forl_types::Refusal;

pub fn pack_refused() -> Refusal {
    Refusal::new(512, Some("check_licence_pack_refused"), "xtask", String::new())
}
