//! §44.3 / §21.9 pure effect classification: `DC-WO`, `DC-DEFER` and `DC-MOC` from register facts, the other classes from the kind of effect.
//!
//! Unverifiable classification facts always fail closed (`302 scope_lacks_class`);
//! a declared class disagreeing with the derived class fails `302 class_misdeclared`
//! naming the derived class and required draft or human act.

use crate::boundary::derive_moc_triggers;
use crate::types::{AutonomyLevel, EffectKind, VerifiedEffect};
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

/// Derive the required decision class from verified register facts (`criticality`, `sce_flags` and the MOC triggers) and the kind of
/// effect, and compare it with `declared_class`, whose ceiling is `ceiling`.
pub fn classify_effect<T: AxisInstant>(
    effect: &VerifiedEffect<T>,
    declared_class: &str,
    ceiling: AutonomyLevel,
) -> Result<String, ClassificationError> {
    if !effect.classification_verified {
        return Err(ClassificationError::UnverifiableFacts {
            declared: declared_class.to_string(),
        });
    }

    let derived: Option<(&'static str, &'static str)> = match &effect.kind {
        EffectKind::RoutineWorkOrder | EffectKind::MaintenanceDeferral => {
            if effect.criticality == Some(WoCriticality::IndependentLayer)
                || !derive_moc_triggers(effect).is_empty()
            {
                Some(("DC-MOC", "card_draft (DC-MOC risk-review draft, A1)"))
            } else {
                let is_safety_crit = matches!(
                    effect.criticality,
                    Some(WoCriticality::PsmMi | WoCriticality::SafetyCritical)
                );
                let has_sce = !effect.sce_flags.flags().is_empty();
                // A routine item stays DC-WO past its due date: §21.9 makes only safety items a deferral.
                if is_safety_crit || has_sce {
                    Some((
                        "DC-DEFER",
                        "card_draft (DC-DEFER A1; HA-DEFER-APPROVE / HA-MI-SIGNOFF)",
                    ))
                } else if effect.criticality != Some(WoCriticality::Routine) {
                    // Nobody has verified that it is routine.
                    return Err(ClassificationError::UnverifiableFacts {
                        declared: declared_class.to_string(),
                    });
                } else {
                    Some(("DC-WO", "wo_reprioritize"))
                }
            }
        }
        EffectKind::MocPackage => Some(("DC-MOC", "card_draft (DC-MOC, HA-MOC-APPROVE)")),
        EffectKind::LabRequest => Some(("DC-LAB", "lab_retest")),
        EffectKind::ScheduleRelease => Some(("DC-SCHED", "schedule_release")),
        EffectKind::LedgerEntry if declared_class == "DC-DQ" => None,
        EffectKind::LedgerEntry => Some(("DC-FCST", "forecast_publish")),
        // A binding order never goes out as something harmless.
        EffectKind::CommercialOrder => match declared_class {
            "DC-NOM" | "DC-SPOT" | "DC-HEDGE" | "DC-RIN-TRADE" | "DC-CRUDE" => None,
            _ => Some((
                "DC-SPOT",
                "spot_order (or the order's own commercial class)",
            )),
        },
        // Many classes share these kinds. A class that can go above A2 has to come with its own.
        EffectKind::RegulatedAttestation { .. }
        | EffectKind::OperatingChange
        | EffectKind::PolicyDraft => (ceiling > AutonomyLevel::A2)
            .then_some(("DC-OPS", "ops_target (A2; a person releases it)")),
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
