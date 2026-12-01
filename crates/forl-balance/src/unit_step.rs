//! Check the material and energy ports of one scheduled unit step (BD-056).
use crate::closure::StepMaterials;
use crate::energy::{EnergyCard, EnergyError, EnergyReceipt, EnergyStep, audit_energy};
use crate::guard::ScheduledStep;
use crate::molecular_balance::{
    MolecularAuditError, MolecularClosure, MolecularModel, audit_molecular_step,
};
use forl_basis::ComponentLayout;
use forl_stream::AtomicWeights;
use forl_types::{Digest32, Encoder, Rung};

pub struct UnitStep<'a> {
    pub key: &'a ScheduledStep,
    pub rung: Rung,
    pub card: &'a EnergyCard,
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
    pub materials: StepMaterials<'a>,
    pub model: MolecularModel<'a>,
    /// Energy readings correspond positionally to the material legs in each role.
    pub energy: EnergyStep<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortRole {
    Inlet,
    Outlet,
    OpeningHoldup,
    ClosingHoldup,
    Sink,
}

#[derive(Debug, Eq, PartialEq)]
pub enum UnitStepError {
    PortCount {
        role: PortRole,
        materials: usize,
        energy: usize,
    },
    Molecular(MolecularAuditError),
    Energy(EnergyError),
}

impl UnitStepError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Molecular(e) => e.refusal_code(),
            Self::Energy(e) => e.refusal_code(),
            Self::PortCount { .. } => None,
        }
    }
}

/// Constructed only after both checks succeed. The detailed receipts are
/// borrowed so the values accepted by a run guard cannot subsequently change.
#[derive(Debug, Eq, PartialEq)]
pub struct UnitStepReceipt {
    key: ScheduledStep,
    digest: Digest32,
    molecular: MolecularClosure,
    energy: EnergyReceipt,
}

impl UnitStepReceipt {
    pub fn key(&self) -> &ScheduledStep {
        &self.key
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn molecular(&self) -> &MolecularClosure {
        &self.molecular
    }
    pub fn energy(&self) -> &EnergyReceipt {
        &self.energy
    }
}

pub fn audit_unit_step(step: UnitStep<'_>) -> Result<UnitStepReceipt, UnitStepError> {
    let m = &step.materials;
    let e = &step.energy;
    for (role, materials, energy) in [
        (PortRole::Inlet, m.inflows.len(), e.inlets.len()),
        (PortRole::Outlet, m.outflows.len(), e.outlets.len()),
        (
            PortRole::OpeningHoldup,
            m.holdup_before.len(),
            e.opening_holdup.len(),
        ),
        (
            PortRole::ClosingHoldup,
            m.holdup_after.len(),
            e.closing_holdup.len(),
        ),
        (PortRole::Sink, m.sinks.len(), e.sinks.len()),
    ] {
        if materials != energy {
            return Err(UnitStepError::PortCount {
                role,
                materials,
                energy,
            });
        }
    }
    let molecular = audit_molecular_step(
        &step.key.unit,
        step.key.step,
        step.card.unit_card(),
        step.layout,
        step.weights,
        m,
        step.model,
    )
    .map_err(UnitStepError::Molecular)?;
    let energy = audit_energy(step.card, e).map_err(UnitStepError::Energy)?;
    let mut bytes = Encoder::new();
    let rung = match step.rung {
        Rung::L0 => 0,
        Rung::L1 => 1,
        Rung::L2 => 2,
        Rung::L3 => 3,
    };
    bytes.field(&[rung]);
    bytes.field(molecular.digest.as_bytes());
    bytes.field(energy.digest.as_bytes());
    Ok(UnitStepReceipt {
        key: step.key.clone(),
        digest: Digest32::of("forl.unit-closure.provisional.v1", &bytes.into_bytes()),
        molecular,
        energy,
    })
}
