//! Assemble conditional plan certificates only after independent replay.
//! The LP dual still bounds the relaxed model after batch projection.
//! The lattice optimum instead comes from the verified branch coverage.

use crate::check::{self, Certificate, CheckError};
use crate::lattice::{Projection, ProjectionError};
use forl_plan::certificate::{BoundFrame, CertificateError, Evidence, ExecutionProjection,
    FeasibleSet, FrameMismatch, ObjectiveSense, Uncertainty};
use forl_plan::scenario::Tree;
use forl_plan::{Digest32, Encoder, Problem, Q, WorkMeter};
pub use forl_plan::certificate::{Basis, GapState};

pub type PlanCertificate = forl_plan::certificate::PlanCertificate<Checked>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReportError {
    Check(CheckError),
    Projection(ProjectionError),
    Certificate(CertificateError),
    InconsistentWitness,
}

impl ReportError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Certificate(CertificateError::StaleAnchor(_)) => Some(934),
            Self::Certificate(e) => e.refusal_code(),
            Self::Check(e) => e.refusal_code(),
            Self::Projection(ProjectionError::Check(e)) => e.refusal_code(),
            _ => None,
        }
    }
}

/// Only this module constructs this proof. The retained original-unit
/// certificate exposes the primal, dual, slacks and reduced costs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Checked {
    frame: BoundFrame,
    witness: Digest32,
    numerical: Certificate,
    projection: Option<ExecutionProjection>,
}

impl Checked {
    pub fn numerical(&self) -> &Certificate { &self.numerical }
}

impl Evidence for Checked {
    fn frame(&self) -> BoundFrame { self.frame }
    fn linear_problem(&self) -> Digest32 { self.numerical.problem() }
    fn witness(&self) -> Digest32 { self.witness }
    fn primal(&self) -> &[Q] { self.numerical.primal() }
    fn value(&self) -> Q { self.numerical.lower() }
    fn upper(&self) -> Option<Q> {
        if self.projection.is_some() {
            Some(self.value())
        } else {
            self.numerical.upper()
        }
    }
    fn execution(&self) -> Option<&ExecutionProjection> { self.projection.as_ref() }
}

fn frame(p: &Problem, steps: &[(usize, Q)], basis: Basis) -> BoundFrame {
    // The lattice is part of the feasible set. Do not identify an integer
    // model by its chosen primal or by the digest of the relaxation alone.
    let problem = if steps.is_empty() {
        p.digest()
    } else {
        let mut sorted = steps.to_vec();
        sorted.sort_unstable_by_key(|&(j, _)| j);
        let mut e = Encoder::new();
        e.field(p.digest().as_bytes());
        for (j, step) in sorted {
            e.field(&(j as u64).to_le_bytes());
            e.field(&step.num().to_le_bytes());
            e.field(&step.den().to_le_bytes());
        }
        Digest32::of("forl.opt.lattice-model.v1", &e.into_bytes())
    };
    BoundFrame {
        problem, direction: ObjectiveSense::Max, feasible_set: FeasibleSet::Exact,
        basis, uncertainty: Uncertainty::Deterministic,
    }
}

fn assemble(
    frame: BoundFrame, numerical: Certificate, projection: Option<ExecutionProjection>,
) -> Result<PlanCertificate, ReportError> {
    let mut e = Encoder::new();
    e.field(frame.problem.as_bytes());
    for values in [numerical.primal(), numerical.dual()] {
        e.field(&(values.len() as u64).to_le_bytes());
        for value in values {
            e.field(&value.num().to_le_bytes());
            e.field(&value.den().to_le_bytes());
        }
    }
    if let Some(item) = &projection { e.field(item.projection.as_bytes()); }
    let witness = Digest32::of("forl.opt.checked-plan.v1", &e.into_bytes());
    PlanCertificate::from_verified(Checked { frame, witness, numerical, projection })
        .map_err(ReportError::Certificate)
}

fn stale_problem() -> ReportError {
    ReportError::Certificate(CertificateError::StaleAnchor(FrameMismatch::Problem))
}

/// An open dual still yields a feasible result, with an explicit open gap.
pub fn lp(p: &Problem, cert: &Certificate, basis: Basis) -> Result<PlanCertificate, ReportError> {
    if p.digest() != cert.problem() { return Err(stale_problem()); }
    let checked = check::check(p, cert.primal(), cert.dual()).map_err(ReportError::Check)?;
    if checked != *cert { return Err(ReportError::InconsistentWitness); }
    assemble(frame(p, &[], basis), checked, None)
}

/// Charge the meter for replaying every branch. A proof for different
/// batch sizes, even at the same objective, cannot pass this check.
pub fn batch(
    p: &Problem, projection: &Projection, steps: &[(usize, Q)], basis: Basis,
    meter: &mut dyn WorkMeter,
) -> Result<PlanCertificate, ReportError> {
    if p.digest() != projection.executed().problem() { return Err(stale_problem()); }
    projection.verify(p, steps, meter).map_err(ReportError::Projection)?;
    let execution = ExecutionProjection {
        projection: projection.digest(), continuous: projection.continuous().lower(),
        loss: projection.loss(), nodes: projection.nodes(),
    };
    assemble(frame(p, steps, basis), projection.executed().clone(), Some(execution))
}

pub fn attach_policy(plan: PlanCertificate, tree: &Tree) -> Result<PlanCertificate, ReportError> {
    plan.with_policy(tree).map_err(ReportError::Certificate)
}

/// Recompute identity from current inputs on every stored-plan read.
pub fn read<'a>(
    plan: &'a PlanCertificate, current: &Problem, steps: &[(usize, Q)], basis: Basis,
) -> Result<&'a PlanCertificate, ReportError> {
    plan.check_current(&frame(current, steps, basis)).map_err(ReportError::Certificate)?;
    Ok(plan)
}
