//! Control: 506 `scratch_store_designated` registers xtask without a command, so any command may raise it.

use forl_types::Refusal;

pub fn scratch() -> Refusal {
    Refusal::new(506, Some("scratch_store_designated"), "xtask", String::new())
}
