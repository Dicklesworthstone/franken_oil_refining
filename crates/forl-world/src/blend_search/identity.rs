use super::{
    BlendCandidateRejection, BlendProposal, BlendRequirements, BlendSearchCompleteness,
    BlendSearchReport, BlendSearchRequest, Digest32, Encoder, encode_draws,
};

pub(super) fn requirements(requirements: BlendRequirements<'_>) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(requirements.elements.digest().as_bytes());
    match requirements.characterized {
        None => bytes.field(&[0]),
        Some(value) => {
            bytes.field(&[1]);
            bytes.field(value.card.digest().as_bytes());
            bytes.field(value.grade.digest().as_bytes());
            bytes.field(&(value.source_profiles.len() as u64).to_le_bytes());
            for (tank, profile) in value.source_profiles {
                bytes.field(tank.as_str().as_bytes());
                bytes.field(profile.digest().as_bytes());
            }
            match value.heel_profile {
                None => bytes.field(&[0]),
                Some(profile) => { bytes.field(&[1]); bytes.field(profile.digest().as_bytes()); }
            }
        }
    }
    Digest32::of("forl.world.blend-requirements.provisional.v1", &bytes.into_bytes())
}

pub(super) fn request(request: &BlendSearchRequest) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(b"min-weighted-actual-mass;then-min-actual-mass;then-canonical-fractions");
    bytes.field(request.destination.as_str().as_bytes());
    bytes.field(&request.at.0.to_le_bytes());
    for mass in request.final_mass_range_fg { bytes.field(&mass.to_le_bytes()); }
    bytes.field(&request.maximum_candidates.to_le_bytes());
    bytes.field(&(request.sources.len() as u64).to_le_bytes());
    for source in &request.sources {
        bytes.field(source.tank.as_str().as_bytes());
        bytes.field(&source.penalty_per_mass.to_le_bytes());
        bytes.field(&(source.fractions.len() as u64).to_le_bytes());
        for fraction in &source.fractions {
            bytes.field(&fraction.withdraw_weight().to_le_bytes());
            bytes.field(&fraction.retained_weight().to_le_bytes());
        }
    }
    Digest32::of("forl.world.blend-search-request.provisional.v1", &bytes.into_bytes())
}

pub(super) fn proposal(proposal: &BlendProposal) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(proposal.destination.as_str().as_bytes());
    bytes.field(&proposal.at.0.to_le_bytes());
    encode_draws(&mut bytes, &proposal.draws);
    for digest in [
        proposal.opening_farm, proposal.requirements, proposal.request,
        proposal.projected_farm, proposal.execution, proposal.element_quality.digest(),
    ] { bytes.field(digest.as_bytes()); }
    match &proposal.viscosity_quality {
        None => bytes.field(&[0]),
        Some(quality) => { bytes.field(&[1]); bytes.field(quality.digest().as_bytes()); }
    }
    for value in [proposal.penalty_mass_fg, proposal.moved_mass_fg, proposal.final_mass_fg] {
        bytes.field(&value.to_le_bytes());
    }
    Digest32::of("forl.world.checked-blend-proposal.provisional.v1", &bytes.into_bytes())
}

fn rejection(bytes: &mut Encoder, reason: &BlendCandidateRejection) {
    bytes.field(&[reason.kind() as u8]);
    match reason {
        BlendCandidateRejection::ElementQuality(quality) => bytes.field(quality.digest().as_bytes()),
        BlendCandidateRejection::Viscosity { quality, assessment } => {
            bytes.field(quality.digest().as_bytes());
            bytes.field(assessment.digest().as_bytes());
        }
        BlendCandidateRejection::EmptyProduct => {}
        BlendCandidateRejection::DestinationCapacity { tank, actual_fg, maximum_fg } => {
            bytes.field(tank.as_str().as_bytes());
            bytes.field(&actual_fg.to_le_bytes());
            bytes.field(&maximum_fg.to_le_bytes());
        }
        BlendCandidateRejection::WithdrawalFloor { tank, remaining_fg, minimum_fg } => {
            bytes.field(tank.as_str().as_bytes());
            bytes.field(&remaining_fg.to_le_bytes());
            bytes.field(&minimum_fg.to_le_bytes());
        }
        BlendCandidateRejection::Segregation { source, destination } => {
            bytes.field(source.as_str().as_bytes());
            bytes.field(destination.as_str().as_bytes());
        }
        BlendCandidateRejection::FinalMass { actual_fg, allowed_fg } => {
            bytes.field(&actual_fg.to_le_bytes());
            for mass in allowed_fg { bytes.field(&mass.to_le_bytes()); }
        }
    }
}

pub(super) fn report(report: &BlendSearchReport) -> Digest32 {
    let mut bytes = Encoder::new();
    for digest in [report.opening_farm, report.requirements, report.request] {
        bytes.field(digest.as_bytes());
    }
    bytes.field(&[match report.completeness {
        BlendSearchCompleteness::Exhaustive => 0,
        BlendSearchCompleteness::BudgetExhausted => 1,
    }]);
    bytes.field(&report.total_candidates.to_le_bytes());
    bytes.field(&report.examined.to_le_bytes());
    bytes.field(&report.feasible.to_le_bytes());
    bytes.field(&(report.rejected.len() as u64).to_le_bytes());
    for (kind, count) in &report.rejected {
        bytes.field(&[*kind as u8]);
        bytes.field(&count.to_le_bytes());
    }
    match &report.first_rejection {
        None => bytes.field(&[0]),
        Some(first) => {
            bytes.field(&[1]);
            encode_draws(&mut bytes, &first.draws);
            rejection(&mut bytes, &first.reason);
        }
    }
    match &report.best {
        None => bytes.field(&[0]),
        Some(proposal) => { bytes.field(&[1]); bytes.field(proposal.digest().as_bytes()); }
    }
    Digest32::of("forl.world.blend-search-report.provisional.v1", &bytes.into_bytes())
}
