//! INV-WAR-12 (§44.4–§44.6, §46.2; BD-080): a decision class gets no higher than its reversibility allows, and no table
//! opens a class that is closed to agents.
//!
//! [`load_authority`] answers whether the two files are well formed. A program that lets an agent act on them loads them
//! with [`load_classes`], which asks this as well; it needs nothing of forl-warrant for that.

use super::{
    Authority, AutonomyLevel, DecisionClass, DecisionClassesRows, LegalBand, Rev, load_authority,
};
use crate::RegistryError;
use crate::read::invariant;

/// The lint id of the refusal.
pub const INV_WAR_12: &str = "INV-WAR-12";

/// Closed by their id, whatever band a table gives them (§44.6, ADR-020).
const CLOSED: [&str; 3] = ["DC-SIS", "DC-REG", "DC-PRA"];

/// [`load_authority`], then [`check_ceilings`].
pub fn load_classes(classes: &[u8], acts: &[u8]) -> Result<Authority, RegistryError> {
    let authority = load_authority(classes, acts)?;
    check_ceilings(&authority.classes)?;
    Ok(authority)
}

/// INV-WAR-12 over every row. The error names each class that breaks it, in the file's order, and why.
pub fn check_ceilings(rows: &DecisionClassesRows) -> Result<(), RegistryError> {
    let (mut ids, mut why) = (Vec::new(), Vec::new());
    for class in &rows.classes {
        let faults = faults(class);
        if !faults.is_empty() {
            ids.push(class.id.as_str());
            why.push(format!("{}: {}", class.id, faults.join(", ")));
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    Err(invariant(
        "decision_classes",
        INV_WAR_12,
        &ids.join(","),
        "-",
        why.join("; "),
    ))
}

impl DecisionClass {
    /// The plan asks for a verified feasibility witness (§44.6): B4's cell names one and is not marked inadmissible.
    pub fn needs_feasibility_witness(&self) -> bool {
        self.b4_ceiling
            .as_deref()
            .is_some_and(|cell| cell.contains("witness") && !cell.contains("inadmissible"))
    }

    /// The highest level that §44.4 admits for the class's worst case. For REV1 the plan would admit A3 where the veto
    /// window closes before the commitment binds; the file has no field that says so, and without it the class stays at
    /// A2 (DR-X5-2).
    fn admissible(&self) -> AutonomyLevel {
        match self.rev {
            Rev::Rev3 => AutonomyLevel::A4,
            Rev::Rev2 if self.needs_feasibility_witness() => AutonomyLevel::A4,
            Rev::Rev2 => AutonomyLevel::A3,
            Rev::Rev1 | Rev::Rev0 | Rev::PerFa => AutonomyLevel::A2,
        }
    }
}

fn faults(class: &DecisionClass) -> Vec<String> {
    let mut faults = Vec::new();
    let level = class.ceiling.max_level();
    let real = class.verbs_real.as_deref().unwrap_or_default();
    let gym = class.verbs_gym.as_deref().unwrap_or_default();
    let closed = CLOSED.contains(&class.id.as_str()) || class.bands.contains(&LegalBand::A);
    if closed && level != AutonomyLevel::A0 {
        faults.push(format!("the class is closed to agents (A0), not {level:?}"));
    } else if class.bands.contains(&LegalBand::B) && level > AutonomyLevel::A2 {
        faults.push(format!(
            "a Band B act is a person's: A2 at most, not {level:?}"
        ));
    } else if level > class.admissible() {
        faults.push(format!(
            "{level:?} is inadmissible for {:?}: {:?} at most",
            class.rev,
            class.admissible()
        ));
    }
    if (closed || level == AutonomyLevel::A0) && !real.is_empty() {
        faults.push("its real-lane verb set must be empty".into());
    }
    if class.id == "DC-SIS" && !gym.is_empty() {
        faults.push("its gym verb set must be empty".into());
    }
    if real
        .iter()
        .chain(gym)
        .any(|v| v.is_empty() || v != v.trim())
    {
        faults.push("a verb is blank or has blanks around it".into());
    }
    faults
}
