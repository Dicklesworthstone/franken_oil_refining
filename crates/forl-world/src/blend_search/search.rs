use super::{
    BlendCandidateRejection, BlendProposal, BlendRequirements, BlendSearchCompleteness,
    BlendSearchError, BlendSearchReport, BlendSearchRequest, CandidateVerdict, Digest32,
    RejectedBlendCandidate, execute, identity,
};
use forl_tankage::{BlendDraw, DrawFraction, TankFarm};
use std::cmp::Ordering;
use std::collections::BTreeMap;

fn fraction_order(a: &DrawFraction, b: &DrawFraction) -> Ordering {
    // w/(w+r) comparison cancels w_a*w_b. Each remaining product is at most
    // u64::MAX squared, so it fits u128 even when w+r would overflow u64.
    (u128::from(a.withdraw_weight()) * u128::from(b.retained_weight()))
        .cmp(&(u128::from(b.withdraw_weight()) * u128::from(a.retained_weight())))
}

fn admit(farm: &TankFarm<'_>, request: &mut BlendSearchRequest) -> Result<u128, BlendSearchError> {
    if request.maximum_candidates == 0 { return Err(BlendSearchError::ZeroBudget); }
    if request.sources.is_empty() { return Err(BlendSearchError::EmptySources); }
    if request.final_mass_range_fg[0] > request.final_mass_range_fg[1] {
        return Err(BlendSearchError::InvalidMassRange);
    }
    if farm.tank(&request.destination).is_none() {
        return Err(BlendSearchError::UnknownTank(request.destination.clone()));
    }
    request.sources.sort_by(|a, b| a.tank.cmp(&b.tank));
    let mut total = 1_u128;
    let mut previous = None;
    for source in &mut request.sources {
        if previous.as_ref() == Some(&source.tank) {
            return Err(BlendSearchError::DuplicateSource(source.tank.clone()));
        }
        previous = Some(source.tank.clone());
        if source.tank == request.destination {
            return Err(BlendSearchError::DestinationIsSource(source.tank.clone()));
        }
        if farm.tank(&source.tank).is_none() {
            return Err(BlendSearchError::UnknownTank(source.tank.clone()));
        }
        if source.fractions.is_empty() {
            return Err(BlendSearchError::EmptySourceOptions(source.tank.clone()));
        }
        source.fractions.sort_by(fraction_order);
        if source.fractions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(BlendSearchError::DuplicateFraction(source.tank.clone()));
        }
        total = total.checked_mul(source.fractions.len() as u128)
            .ok_or(BlendSearchError::CardinalityOverflow)?;
    }
    Ok(total)
}

fn record_rejection(report: &mut BlendSearchReport, draws: Vec<BlendDraw>, reason: BlendCandidateRejection) {
    // At most maximum_candidates <= u64::MAX candidates are counted, so these
    // counters cannot exceed the range of the admission budget.
    *report.rejected.entry(reason.kind()).or_default() += 1;
    if report.first_rejection.is_none() {
        report.first_rejection = Some(RejectedBlendCandidate { draws, reason });
    }
}

/// Enumerate the explicitly supplied finite recipe grid in canonical tank and
/// fraction order. Every point spends one unit of the mandatory work budget,
/// including a physical or quality refusal. No candidate mutates `farm`.
///
/// Ranking minimizes sum(actual moved fg * declared dimensionless penalty),
/// then total actual moved mass, then the canonical fraction vector. An early
/// budget stop never claims that an absent incumbent proves infeasibility.
pub fn search_blend(
    farm: &TankFarm<'_>,
    mut request: BlendSearchRequest,
    requirements: BlendRequirements<'_>,
) -> Result<BlendSearchReport, BlendSearchError> {
    let total = admit(farm, &mut request)?;
    let limit = total.min(u128::from(request.maximum_candidates)) as u64;
    let opening_farm = farm.digest();
    let requirements_digest = requirements.digest();
    let request_digest = identity::request(&request);
    let mut report = BlendSearchReport {
        completeness: if u128::from(limit) == total {
            BlendSearchCompleteness::Exhaustive
        } else {
            BlendSearchCompleteness::BudgetExhausted
        },
        total_candidates: total,
        examined: 0,
        feasible: 0,
        rejected: BTreeMap::new(),
        first_rejection: None,
        best: None,
        opening_farm,
        requirements: requirements_digest,
        request: request_digest,
        digest: Digest32::of("forl.world.unfinished-blend-search", b""),
    };
    // Mixed-radix iteration avoids recursion and never materializes the grid.
    let mut positions = vec![0_usize; request.sources.len()];
    for _ in 0..limit {
        let draws: Vec<_> = request.sources.iter().zip(&positions).map(|(source, &position)| {
            BlendDraw { source: source.tank.clone(), fraction: source.fractions[position] }
        }).collect();
        let mut staged = farm.clone();
        let candidate = execute::evaluate(
            &mut staged, &request.destination, request.at, draws.clone(), requirements,
        )?;
        report.examined += 1;
        match candidate {
            CandidateVerdict::Rejected(reason) => record_rejection(&mut report, draws, reason),
            CandidateVerdict::Accepted(execution) => {
                let final_mass_fg = execution.physical().quality.total_mass_fg();
                if !(request.final_mass_range_fg[0]..=request.final_mass_range_fg[1]).contains(&final_mass_fg) {
                    record_rejection(&mut report, draws, BlendCandidateRejection::FinalMass {
                        actual_fg: final_mass_fg, allowed_fg: request.final_mass_range_fg,
                    });
                } else {
                    let mut penalty_mass_fg = 0_u128;
                    let mut moved_mass_fg = 0_u128;
                    for (source, moved) in request.sources.iter().zip(&execution.physical().withdrawals) {
                        let mass = moved.receipt.moved_mass_fg();
                        let penalty = mass.checked_mul(u128::from(source.penalty_per_mass))
                            .ok_or(BlendSearchError::ScoreOverflow)?;
                        penalty_mass_fg = penalty_mass_fg.checked_add(penalty)
                            .ok_or(BlendSearchError::ScoreOverflow)?;
                        moved_mass_fg = moved_mass_fg.checked_add(mass)
                            .ok_or(BlendSearchError::ScoreOverflow)?;
                    }
                    report.feasible += 1;
                    // Exact ties retain the first canonical fraction vector.
                    let improve = report.best.as_ref().is_none_or(|best| {
                        (penalty_mass_fg, moved_mass_fg) < (best.penalty_mass_fg, best.moved_mass_fg)
                    });
                    if improve {
                        let mut proposal = BlendProposal {
                            destination: request.destination.clone(), at: request.at, draws,
                            opening_farm, requirements: requirements_digest, request: request_digest,
                            projected_farm: staged.digest(), execution: execution.digest(),
                            element_quality: execution.physical().quality.clone(),
                            viscosity_quality: execution.viscosity_quality().cloned(),
                            penalty_mass_fg, moved_mass_fg, final_mass_fg,
                            digest: Digest32::of("forl.world.unfinished-blend-proposal", b""),
                        };
                        proposal.digest = identity::proposal(&proposal);
                        report.best = Some(proposal);
                    }
                }
            }
        }
        for index in (0..positions.len()).rev() {
            positions[index] += 1;
            if positions[index] < request.sources[index].fractions.len() { break; }
            positions[index] = 0;
        }
    }
    report.digest = identity::report(&report);
    Ok(report)
}
