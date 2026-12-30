//! The shipped registries as the checker loads them. No test keeps a table of its own.

use forl_registry::Milestone;
use forl_warrant::{DeploymentOption, WarrantRegistry};

pub fn shipped(option: DeploymentOption, phase: Milestone) -> WarrantRegistry {
    WarrantRegistry::load_from_toml(
        include_bytes!("../../../../registries/decision_classes.toml"),
        include_bytes!("../../../../registries/human_acts.toml"),
        "registries/decision_classes.toml",
        option,
        phase,
        false,
    )
    .expect("the shipped registries load and satisfy INV-WAR-12")
}
