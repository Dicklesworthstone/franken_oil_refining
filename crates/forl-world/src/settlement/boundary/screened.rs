//! Compatibility admission at the same physical boundary as arrivals and lifts.

use super::{BoundaryContext, BoundaryError, BoundaryOperation, BoundaryResult};
use crate::OperationalState;
use forl_flowsheet::network::Digest32;
use forl_tankage::{CrudeScreenError, GradeMasses, TankError, TankId};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct ScreenedBoundaryResult<T> {
    /// Pass this result to the ordinary scheduling logistics effect.
    pub boundary: BoundaryResult,
    /// The caller's accepted assessment for each positive crude/slop receipt.
    pub assessments: BTreeMap<TankId, T>,
}

#[derive(Debug)]
pub enum ScreenedBoundaryError<E> {
    Boundary(BoundaryError),
    Compatibility { tank: TankId, source: CrudeScreenError<TankError, E> },
}

impl<E> From<BoundaryError> for ScreenedBoundaryError<E> {
    fn from(error: BoundaryError) -> Self { Self::Boundary(error) }
}

impl OperationalState<'_> {
    /// Settle physical logistics with a whole-oil compatibility rule. Each
    /// crude or slop destination with material arriving sees its retained
    /// stock after every opening draw and all apportioned transfer children
    /// and external arrivals in a single constant-proportion fill.
    ///
    /// The callback receives the grades of the heel and of the incoming mixture
    /// with their masses, and the oil whose grade is no longer kept. It returns
    /// its assessment and evidence digest on admission. A stock without an
    /// origin ledger refuses before evaluation.
    /// Keep the callback pure: a later destination or final audit may refuse.
    pub fn settle_boundary_screened_crude<T, E>(
        &mut self,
        context: BoundaryContext<'_>,
        operation: BoundaryOperation,
        mut admit: impl FnMut(&TankId, &GradeMasses, &GradeMasses) -> Result<(T, Digest32), E>,
    ) -> Result<ScreenedBoundaryResult<T>, ScreenedBoundaryError<E>> {
        let mut assessments = BTreeMap::new();
        let boundary = self.settle_boundary_with::<ScreenedBoundaryError<E>>(
            context, operation, Some(BTreeMap::new()), |farm, tank, at, inputs| {
                let destination = farm.tank(tank)
                    .ok_or_else(|| BoundaryError::UnknownTank(tank.clone()))?;
                let needs_screen = destination.spec().service.tracks_origins()
                    && inputs.iter().any(|input| {
                        let stock = input.contents.inventory();
                        !stock.rows().is_empty() || !stock.traces().is_empty()
                    });
                if needs_screen {
                    let screened = farm.receive_screened_crude(tank, at, inputs, |heel, incoming| {
                        admit(tank, heel, incoming)
                    }).map_err(|error| match error {
                        CrudeScreenError::Native(source) => ScreenedBoundaryError::Boundary(
                            BoundaryError::Tank { tank: tank.clone(), source },
                        ),
                        source => ScreenedBoundaryError::Compatibility { tank: tank.clone(), source },
                    })?;
                    let (movement, assessment, evidence) = screened.into_parts();
                    assessments.insert(tank.clone(), assessment);
                    Ok((movement, Some(evidence)))
                } else {
                    let movement = farm.receive(tank, at, inputs)
                        .map_err(|source| BoundaryError::Tank { tank: tank.clone(), source })?;
                    Ok((movement, None))
                }
            },
        )?;
        Ok(ScreenedBoundaryResult { boundary, assessments })
    }
}
