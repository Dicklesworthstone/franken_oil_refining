//! Bind a caller's whole-oil screen to actual, natively admitted movements.
//! The composition root supplies the assay rule. Tanks expose exact origin
//! masses in femtograms, including the complete opening stock above and below
//! the withdrawal floor. This module contains no assay or volume model.
use crate::{
    Digest32, DrawFraction, ExactApportioner, MovementError, MovementReceipt, ReceiptInput,
    SimTimeNs, TankContents, TankError, TankFarm, TankId, Transfer,
};
use forl_types::Encoder;
use std::collections::BTreeMap;

#[derive(Debug)]
pub enum CrudeScreenError<N, E> {
    Native(N),
    MissingOriginAttribution,
    /// The screen requires fully identified whole oils. Hidden mass has no
    /// defensible single grade density or insolubility value.
    UnresolvedOriginMass {
        residual_fg: i128,
    },
    MassOverflow,
    Screen(E),
}

/// The native movement and the independent model's evidence are bound by one
/// receipt. A preview constructs the same receipt without publishing the farm.
#[derive(Debug)]
pub struct ScreenedCrudeMovement<M, T> {
    movement: M,
    assessment: T,
    digest: Digest32,
}

impl<M, T> ScreenedCrudeMovement<M, T> {
    pub fn movement(&self) -> &M {
        &self.movement
    }
    pub fn assessment(&self) -> &T {
        &self.assessment
    }
    /// Split an admitted receipt for inclusion in a larger physical transaction.
    pub fn into_parts(self) -> (M, T, Digest32) {
        (self.movement, self.assessment, self.digest)
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

fn grade_masses<'a, N, E>(
    contents: impl IntoIterator<Item = &'a TankContents>,
) -> Result<Vec<(Digest32, i128)>, CrudeScreenError<N, E>> {
    let mut masses = BTreeMap::<Digest32, i128>::new();
    for stock in contents {
        let origins = stock
            .origins()
            .ok_or(CrudeScreenError::MissingOriginAttribution)?;
        if origins.residual_fg() > 0 {
            return Err(CrudeScreenError::UnresolvedOriginMass {
                residual_fg: origins.residual_fg(),
            });
        }
        for &(origin, amount) in origins.entries() {
            if amount > 0 {
                let total = masses.entry(origin.card).or_default();
                *total = total
                    .checked_add(amount)
                    .ok_or(CrudeScreenError::MassOverflow)?;
            }
        }
    }
    Ok(masses.into_iter().collect())
}

fn bind(movement: &MovementReceipt, evidence: Digest32) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(movement.digest().as_bytes());
    bytes.field(evidence.as_bytes());
    Digest32::of(
        "forl.tankage.screened-crude-movement.provisional.v1",
        &bytes.into_bytes(),
    )
}

impl<'a> TankFarm<'a> {
    /// Preview a simultaneous constant-proportion receipt. Use the model's
    /// assessment callback to inspect even an incompatible path. The supplied
    /// evidence digest must identify that rule, inputs and result.
    pub fn assess_crude_receipt<T, E>(
        &self,
        tank: &TankId,
        at: SimTimeNs,
        inputs: Vec<ReceiptInput>,
        screen: impl FnOnce(&[(Digest32, i128)], &[(Digest32, i128)]) -> Result<(T, Digest32), E>,
    ) -> Result<ScreenedCrudeMovement<MovementReceipt, T>, CrudeScreenError<TankError, E>> {
        self.stage_crude_receipt(tank, at, inputs, screen)
            .map(|(_, result)| result)
    }

    /// Publish only after native admission and the caller's admission screen
    /// both accept. Distinct arrivals must be submitted in chronological order.
    pub fn receive_screened_crude<T, E>(
        &mut self,
        tank: &TankId,
        at: SimTimeNs,
        inputs: Vec<ReceiptInput>,
        admit: impl FnOnce(&[(Digest32, i128)], &[(Digest32, i128)]) -> Result<(T, Digest32), E>,
    ) -> Result<ScreenedCrudeMovement<MovementReceipt, T>, CrudeScreenError<TankError, E>> {
        let (staged, result) = self.stage_crude_receipt(tank, at, inputs, admit)?;
        *self = staged;
        Ok(result)
    }

    fn stage_crude_receipt<T, E>(
        &self,
        tank: &TankId,
        at: SimTimeNs,
        inputs: Vec<ReceiptInput>,
        screen: impl FnOnce(&[(Digest32, i128)], &[(Digest32, i128)]) -> Result<(T, Digest32), E>,
    ) -> Result<(Self, ScreenedCrudeMovement<MovementReceipt, T>), CrudeScreenError<TankError, E>>
    {
        let destination = self
            .tank(tank)
            .ok_or_else(|| CrudeScreenError::Native(TankError::UnknownTank(tank.clone())))?;
        let opening = grade_masses([destination.contents()])?;
        let incoming = grade_masses(inputs.iter().map(|input| &input.contents))?;
        let mut staged = self.clone();
        let movement = staged
            .receive(tank, at, inputs)
            .map_err(CrudeScreenError::Native)?;
        let (assessment, evidence) =
            screen(&opening, &incoming).map_err(CrudeScreenError::Screen)?;
        let digest = bind(&movement, evidence);
        Ok((
            staged,
            ScreenedCrudeMovement {
                movement,
                assessment,
                digest,
            },
        ))
    }

    /// Screen the apportioned child after both stock endpoints have passed
    /// native admission. A late incompatibility publishes neither endpoint.
    #[allow(
        clippy::type_complexity,
        reason = "the type names both the movement's refusals and the caller's"
    )]
    pub fn transfer_screened_crude<A: ExactApportioner, T, E>(
        &mut self,
        source: &TankId,
        destination: &TankId,
        at: SimTimeNs,
        fraction: DrawFraction,
        allocator: &A,
        admit: impl FnOnce(&[(Digest32, i128)], &[(Digest32, i128)]) -> Result<(T, Digest32), E>,
    ) -> Result<
        ScreenedCrudeMovement<Transfer<A::Receipt>, T>,
        CrudeScreenError<MovementError<A::Error>, E>,
    > {
        let mut staged = self.clone();
        let movement = staged
            .transfer(source, destination, at, fraction, allocator)
            .map_err(CrudeScreenError::Native)?;
        let tank = self.tank(destination).ok_or_else(|| {
            CrudeScreenError::Native(MovementError::Tank(TankError::UnknownTank(
                destination.clone(),
            )))
        })?;
        let opening = grade_masses([tank.contents()])?;
        let incoming = grade_masses([&movement.contents])?;
        let (assessment, evidence) =
            admit(&opening, &incoming).map_err(CrudeScreenError::Screen)?;
        let digest = bind(&movement.receipt, evidence);
        *self = staged;
        Ok(ScreenedCrudeMovement {
            movement,
            assessment,
            digest,
        })
    }
}
