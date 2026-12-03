use super::{
    BlendCandidateRejection, BlendExecution, BlendProposal, BlendRequirements, BlendSearchError,
    CandidateVerdict,
};
use forl_flowsheet::settlement::{ApportionmentError, IntegerApportioner};
use forl_tankage::{
    BlendDraw, BlendError, CharacterizedBlendError, MovementError, QualityError, SimTimeNs,
    TankError, TankFarm, TankId,
};

fn native_failure(error: BlendError<ApportionmentError>)
    -> Result<CandidateVerdict, BlendSearchError>
{
    let refusal = match error {
        BlendError::OffSpecification(report) => BlendCandidateRejection::ElementQuality(report),
        BlendError::Quality(QualityError::EmptyProduct) => BlendCandidateRejection::EmptyProduct,
        BlendError::Movement(MovementError::Tank(TankError::MaximumMassExceeded {
            tank, actual_fg, maximum_fg,
        })) => BlendCandidateRejection::DestinationCapacity { tank, actual_fg, maximum_fg },
        BlendError::Movement(MovementError::Tank(TankError::BelowWithdrawalFloor {
            tank, remaining_fg, minimum_fg,
        })) => BlendCandidateRejection::WithdrawalFloor { tank, remaining_fg, minimum_fg },
        BlendError::Movement(MovementError::Tank(TankError::ForbiddenSegregation {
            source, destination,
        })) => BlendCandidateRejection::Segregation { source, destination },
        other => return Err(BlendSearchError::Native(other)),
    };
    Ok(CandidateVerdict::Rejected(refusal))
}

pub(super) fn evaluate(
    farm: &mut TankFarm<'_>,
    destination: &TankId,
    at: SimTimeNs,
    draws: Vec<BlendDraw>,
    requirements: BlendRequirements<'_>,
) -> Result<CandidateVerdict, BlendSearchError> {
    if let Some(characterized) = requirements.characterized {
        match farm.blend_characterized(
            destination, at, draws, characterized.source_profiles, characterized.heel_profile,
            requirements.elements, characterized.card, characterized.grade, &IntegerApportioner,
        ) {
            Ok(outcome) => Ok(CandidateVerdict::Accepted(BlendExecution::Characterized(outcome))),
            Err(CharacterizedBlendError::Physical(error)) => native_failure(error),
            Err(CharacterizedBlendError::OffSpecification { quality, assessment }) => {
                Ok(CandidateVerdict::Rejected(BlendCandidateRejection::Viscosity {
                    quality, assessment,
                }))
            }
            // Missing/stale profiles, nonfinite arithmetic and model-domain
            // failures are errors. They must never prove grid infeasibility.
            Err(error) => Err(BlendSearchError::Characterized(error)),
        }
    } else {
        match farm.blend(destination, at, draws, requirements.elements, &IntegerApportioner) {
            Ok(outcome) => Ok(CandidateVerdict::Accepted(BlendExecution::Elements(outcome))),
            Err(error) => native_failure(error),
        }
    }
}

/// Recheck the exact selected transaction against the caller's current farm
/// and quality inputs, then publish once. Any stale input or failed recheck
/// leaves every tank, quality generation and release coverage unchanged.
pub fn execute_blend_proposal(
    farm: &mut TankFarm<'_>,
    proposal: &BlendProposal,
    requirements: BlendRequirements<'_>,
) -> Result<BlendExecution, BlendSearchError> {
    let actual = farm.digest();
    if actual != proposal.opening_farm {
        return Err(BlendSearchError::StaleFarm { expected: proposal.opening_farm, actual });
    }
    let actual = requirements.digest();
    if actual != proposal.requirements {
        return Err(BlendSearchError::ChangedRequirements { expected: proposal.requirements, actual });
    }
    let mut staged = farm.clone();
    let execution = match evaluate(
        &mut staged, &proposal.destination, proposal.at, proposal.draws.clone(), requirements,
    )? {
        CandidateVerdict::Accepted(execution) => execution,
        CandidateVerdict::Rejected(reason) => return Err(BlendSearchError::RecheckRejected(reason)),
    };
    if staged.digest() != proposal.projected_farm
        || execution.digest() != proposal.execution
        || execution.physical().quality != proposal.element_quality
        || execution.viscosity_quality() != proposal.viscosity_quality.as_ref()
    {
        return Err(BlendSearchError::RecheckMismatch);
    }
    *farm = staged;
    Ok(execution)
}
