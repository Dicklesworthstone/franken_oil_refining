//! §44.3 / §21.9 pure effect classification (`DC-WO`, `DC-DEFER`, `DC-MOC`).
//!
//! Unverifiable classification facts always fail closed (`302 scope_lacks_class`);
//! a declared class disagreeing with the derived class fails `302 class_misdeclared`
//! naming the derived class and required draft or human act.

use crate::types::{EffectKind, VerifiedEffect};
use forl_types::{AxisInstant, WoCriticality};

/// Outcome of pure effect classification against the declared decision class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClassificationError {
    /// Register facts were unverifiable; fail closed (`302 scope_lacks_class`, never assume `DC-WO`).
    UnverifiableFacts { declared: String },
    /// Declared class disagrees with the effect-derived class (`302 class_misdeclared`).
    Misdeclared {
        declared: String,
        derived: String,
        required_action: &'static str,
    },
}

/// Derive the required decision class from verified register facts (`criticality`, `sce_flags`,
/// `proposed_at` vs `due`, and `moc_triggers`) and compare against `declared_class`.
pub fn classify_effect<T: AxisInstant>(
    effect: &VerifiedEffect<T>,
    declared_class: &str,
) -> Result<String, ClassificationError> {
    if !effect.classification_verified {
        return Err(ClassificationError::UnverifiableFacts {
            declared: declared_class.to_string(),
        });
    }

    let derived: Option<(&'static str, &'static str)> = match &effect.kind {
        EffectKind::RoutineWorkOrder | EffectKind::MaintenanceDeferral => {
            if effect.criticality == Some(WoCriticality::IndependentLayer)
                || effect.moc_triggers.iter().any(|s| !s.trim().is_empty())
            {
                Some(("DC-MOC", "card_draft (DC-MOC risk-review draft, A1)"))
            } else {
                let is_safety_crit = matches!(
                    effect.criticality,
                    Some(WoCriticality::PsmMi | WoCriticality::SafetyCritical)
                );
                let has_sce = !effect.sce_flags.flags().is_empty();
                let deferred_past_due = matches!(
                    (effect.proposed_at, effect.due),
                    (Some(proposed), Some(due)) if proposed > due
                );
                if is_safety_crit || has_sce || deferred_past_due {
                    Some((
                        "DC-DEFER",
                        "card_draft (DC-DEFER A1; HA-DEFER-APPROVE / HA-MI-SIGNOFF)",
                    ))
                } else if matches!(effect.kind, EffectKind::MaintenanceDeferral) {
                    // Explicit deferral with missing criticality fails closed unless verified Routine.
                    if effect.criticality != Some(WoCriticality::Routine) {
                        return Err(ClassificationError::UnverifiableFacts {
                            declared: declared_class.to_string(),
                        });
                    }
                    Some(("DC-WO", "wo_reprioritize"))
                } else {
                    Some(("DC-WO", "wo_reprioritize"))
                }
            }
        }
        EffectKind::MocPackage => Some(("DC-MOC", "card_draft (DC-MOC, HA-MOC-APPROVE)")),
        // Non-maintenance classes keep their declared class (validated against registry & verb set).
        EffectKind::RegulatedAttestation { .. }
        | EffectKind::CommercialOrder
        | EffectKind::LabRequest
        | EffectKind::ScheduleRelease
        | EffectKind::OperatingChange
        | EffectKind::PolicyDraft => None,
    };

    if let Some((derived_class, required_action)) = derived {
        if declared_class != derived_class {
            return Err(ClassificationError::Misdeclared {
                declared: declared_class.to_string(),
                derived: derived_class.to_string(),
                required_action,
            });
        }
        return Ok(derived_class.to_string());
    }
    Ok(declared_class.to_string())
}
