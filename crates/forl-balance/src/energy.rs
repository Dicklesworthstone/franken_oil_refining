//! Per-unit first-law accounting in joules (§13.3, §16.2.5).
//! This checks a card-declared numerical band on one reference. It does not
//! compound unit bands into the independent plant-cycle budget of §19.11.
//! The control volume assumes negligible kinetic and potential energy changes.

use forl_stream::energy::{
    EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort, StoredEnergyPort,
};
use forl_types::{Digest32, Encoder, UnitCardRef};

/// The unit model supplies its numerical tolerance with its versioned card.
/// There is no default relative accuracy allowance or inferred band.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnergyCard {
    card: UnitCardRef,
    reference: EnthalpyReferenceId,
    max_abs_residual_j: i64,
}

impl EnergyCard {
    /// The caller supplies the reference and allowance from the resolved card.
    /// Authenticating its registry record is outside this numerical audit.
    pub fn new(
        card: UnitCardRef,
        reference: EnthalpyReferenceId,
        max_abs_residual_j: i64,
    ) -> Result<Self, EnergyError> {
        if max_abs_residual_j < 0 {
            return Err(EnergyError::NegativeTolerance);
        }
        Ok(Self {
            card,
            reference,
            max_abs_residual_j,
        })
    }

    pub fn unit_card(&self) -> &UnitCardRef {
        &self.card
    }
    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }
    pub fn max_abs_residual_j(&self) -> i64 {
        self.max_abs_residual_j
    }
}

#[derive(Default)]
pub struct EnergyStep<'a> {
    pub inlets: &'a [&'a dyn FlowEnthalpyPort],
    pub outlets: &'a [&'a dyn FlowEnthalpyPort],
    pub sinks: &'a [&'a dyn FlowEnthalpyPort],
    pub opening_holdup: &'a [&'a dyn StoredEnergyPort],
    pub closing_holdup: &'a [&'a dyn StoredEnergyPort],
    /// Heat transferred into the control volume. Cooling is negative.
    pub heat_into_unit_j: i64,
    /// Shaft work delivered to the surroundings. Compressor input is negative.
    /// Flow work already travels in H and is excluded here.
    pub shaft_work_by_unit_j: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnergyRole {
    Inlet,
    Outlet,
    Sink,
    OpeningHoldup,
    ClosingHoldup,
}

impl EnergyRole {
    fn tag(self) -> &'static [u8] {
        match self {
            Self::Inlet => b"inlet",
            Self::Outlet => b"outlet",
            Self::Sink => b"sink",
            Self::OpeningHoldup => b"opening-holdup",
            Self::ClosingHoldup => b"closing-holdup",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnergyTotal {
    pub count: usize,
    pub joules: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnergyReceipt {
    pub card: UnitCardRef,
    pub reference: EnthalpyReferenceId,
    pub inlets: EnergyTotal,
    pub outlets: EnergyTotal,
    pub sinks: EnergyTotal,
    pub opening_holdup: EnergyTotal,
    pub closing_holdup: EnergyTotal,
    pub heat_into_unit_j: i64,
    pub shaft_work_by_unit_j: i64,
    pub max_abs_residual_j: i64,
    pub residual_j: i64,
    pub digest: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnergyError {
    NegativeTolerance,
    Reference {
        role: EnergyRole,
        index: usize,
        mismatch: EnergyReferenceMismatch,
    },
    ArithmeticOverflow,
    OutsideBand {
        card: UnitCardRef,
        reference: EnthalpyReferenceId,
        residual_j: i128,
        max_abs_residual_j: i64,
    },
}

impl EnergyError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reference { .. } => Some(EnergyReferenceMismatch::CODE),
            Self::OutsideBand { .. } => Some(103),
            Self::ArithmeticOverflow => Some(102),
            _ => None,
        }
    }
}

fn read_role(
    role: EnergyRole,
    reference: EnthalpyReferenceId,
    readings: impl ExactSizeIterator<Item = Result<i64, EnergyReferenceMismatch>>,
    body: &mut Encoder,
) -> Result<EnergyTotal, EnergyError> {
    let count = readings.len();
    body.field(role.tag());
    body.field(
        &u64::try_from(count)
            .map_err(|_| EnergyError::ArithmeticOverflow)?
            .to_le_bytes(),
    );
    let mut joules = 0i128;
    for (index, reading) in readings.enumerate() {
        let value = reading.map_err(|mismatch| EnergyError::Reference {
            role,
            index,
            mismatch,
        })?;
        // The adapter confirmed this reference for this individual reading.
        body.field(reference.0.as_bytes());
        body.field(&value.to_le_bytes());
        joules = joules
            .checked_add(i128::from(value))
            .ok_or(EnergyError::ArithmeticOverflow)?;
    }
    body.field(&joules.to_le_bytes());
    Ok(EnergyTotal { count, joules })
}

/// Positive residual means an excess of supplied energy over the accounted outputs
/// and inventory increase: ΣH_in − ΣH_out − ΣH_sink + Q_in − W_by − ΔU.
pub fn audit_energy(
    card: &EnergyCard,
    step: &EnergyStep<'_>,
) -> Result<EnergyReceipt, EnergyError> {
    let reference = card.reference;
    let mut body = Encoder::new();
    body.field(&card.card.encode());
    body.field(reference.0.as_bytes());
    body.field(&card.max_abs_residual_j.to_le_bytes());
    let flow = |p: &&dyn FlowEnthalpyPort| p.flow_enthalpy_on(reference);
    let stock = |p: &&dyn StoredEnergyPort| p.stored_energy_on(reference);
    let inlets = read_role(
        EnergyRole::Inlet,
        reference,
        step.inlets.iter().map(flow),
        &mut body,
    )?;
    let outlets = read_role(
        EnergyRole::Outlet,
        reference,
        step.outlets.iter().map(flow),
        &mut body,
    )?;
    let sinks = read_role(
        EnergyRole::Sink,
        reference,
        step.sinks.iter().map(flow),
        &mut body,
    )?;
    let opening_holdup = read_role(
        EnergyRole::OpeningHoldup,
        reference,
        step.opening_holdup.iter().map(stock),
        &mut body,
    )?;
    let closing_holdup = read_role(
        EnergyRole::ClosingHoldup,
        reference,
        step.closing_holdup.iter().map(stock),
        &mut body,
    )?;
    let residual = inlets
        .joules
        .checked_sub(outlets.joules)
        .and_then(|v| v.checked_sub(sinks.joules))
        .and_then(|v| v.checked_add(opening_holdup.joules))
        .and_then(|v| v.checked_sub(closing_holdup.joules))
        .and_then(|v| v.checked_add(i128::from(step.heat_into_unit_j)))
        .and_then(|v| v.checked_sub(i128::from(step.shaft_work_by_unit_j)))
        .ok_or(EnergyError::ArithmeticOverflow)?;
    if residual.unsigned_abs() > card.max_abs_residual_j as u128 {
        return Err(EnergyError::OutsideBand {
            card: card.card.clone(),
            reference,
            residual_j: residual,
            max_abs_residual_j: card.max_abs_residual_j,
        });
    }
    let residual_j = i64::try_from(residual).map_err(|_| EnergyError::ArithmeticOverflow)?;
    body.field(&step.heat_into_unit_j.to_le_bytes());
    body.field(&step.shaft_work_by_unit_j.to_le_bytes());
    body.field(&residual_j.to_le_bytes());
    let digest = Digest32::of(
        "forl.balance.unit-energy.provisional.v1",
        &body.into_bytes(),
    );
    Ok(EnergyReceipt {
        card: card.card.clone(),
        reference,
        inlets,
        outlets,
        sinks,
        opening_holdup,
        closing_holdup,
        heat_into_unit_j: step.heat_into_unit_j,
        shaft_work_by_unit_j: step.shaft_work_by_unit_j,
        max_abs_residual_j: card.max_abs_residual_j,
        residual_j,
        digest,
    })
}
