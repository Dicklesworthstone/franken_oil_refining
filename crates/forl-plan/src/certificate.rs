//! Conditional planning results (§26.3–4). Numerical proofs are supplied by
//! the checker. Statistical coverage and forecast calibration are independent
//! of that proof. A model certificate grants no authority to run a plant.

use crate::scenario::{
    InfoFiltrationId, NonanticipativityCertificate, ScenarioError, SimTimeNs, Tree,
};
use crate::terminal::{
    BridgeError, CloseMarkRef, LandingTerminalBridge, Policy, StockValue, TerminalBridge,
};
use crate::{Arithmetic, Digest32, Q};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateAnchor {
    pub state: Digest32,
    pub as_of: SimTimeNs,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Conditioning {
    pub anchor: StateAnchor,
    pub scenario_law: Digest32,
    pub filtration: InfoFiltrationId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Basis {
    pub conditioning: Conditioning,
    /// Identifies currency, price basis and quantity units.
    pub units: Digest32,
    /// Declared positive objective scale, in the same units as the bound.
    pub scale: Q,
}

impl Basis {
    pub fn new(
        state: Digest32,
        as_of: SimTimeNs,
        scenario_law: Digest32,
        units: Digest32,
        scale: Q,
    ) -> Self {
        Self {
            conditioning: Conditioning {
                anchor: StateAnchor { state, as_of },
                scenario_law,
                filtration: InfoFiltrationId::shared(),
            },
            units,
            scale,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectiveSense {
    Max,
    Min,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeasibleSet {
    Exact,
    Relaxed { of: Digest32 },
    Toleranced { rows: Digest32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoverageLaw {
    pub confidence: Q,
    pub batches: u32,
    pub batch_law: Digest32,
    pub independence: Digest32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Uncertainty {
    Deterministic,
    Statistical(CoverageLaw),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundFrame {
    pub problem: Digest32,
    pub direction: ObjectiveSense,
    pub feasible_set: FeasibleSet,
    pub basis: Basis,
    pub uncertainty: Uncertainty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameMismatch {
    Problem,
    Direction,
    Units,
    Scale,
    Anchor,
    ScenarioLaw,
    Filtration,
    FeasibleSet,
    Uncertainty,
}

/// Identify the first changed input even when the numerical values agree.
pub fn frames_agree(a: &BoundFrame, b: &BoundFrame) -> Result<(), FrameMismatch> {
    use FrameMismatch::*;
    if a.problem != b.problem {
        return Err(Problem);
    }
    if a.direction != b.direction {
        return Err(Direction);
    }
    if a.basis.units != b.basis.units {
        return Err(Units);
    }
    if a.basis.scale != b.basis.scale {
        return Err(Scale);
    }
    let (x, y) = (a.basis.conditioning, b.basis.conditioning);
    if x.anchor != y.anchor {
        return Err(Anchor);
    }
    if x.scenario_law != y.scenario_law {
        return Err(ScenarioLaw);
    }
    if x.filtration != y.filtration {
        return Err(Filtration);
    }
    if a.feasible_set != b.feasible_set {
        return Err(FeasibleSet);
    }
    if a.uncertainty != b.uncertainty {
        return Err(Uncertainty);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenReason {
    UnboundedResidual,
    Mismatch(FrameMismatch),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GapState {
    Closed { absolute: Q, relative: Q },
    Open { reason: OpenReason },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CertificateError {
    InvalidScale,
    InvalidTolerance,
    InvalidCoverage,
    ReversedInterval,
    StaleAnchor(FrameMismatch),
    OptimalityUnproved,
    MissingProjection,
    Terminal(BridgeError),
    MissingClose,
    Scenario(ScenarioError),
    Arithmetic(Arithmetic),
}

impl From<Arithmetic> for CertificateError {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

impl CertificateError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OptimalityUnproved => Some(211),
            Self::MissingProjection => Some(933),
            Self::MissingClose => Some(716),
            Self::Scenario(e) => e.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::MissingProjection => Some("execution_projection_missing"),
            Self::Scenario(e) => e.subcase(),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundKind {
    LinearDual,
    BatchCoverage,
    BatchRelaxation,
}

/// Only a deterministic bound can occupy the optimization field.
///
/// ```compile_fail
/// use forl_plan::certificate::{CertifiedBound, StatisticalBound};
/// fn substitute(interval: StatisticalBound) -> Option<CertifiedBound> {
///     Some(interval)
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CertifiedBound {
    frame: BoundFrame,
    lower: Q,
    upper: Q,
    kind: BoundKind,
    witness: Digest32,
}

impl CertifiedBound {
    pub fn frame(&self) -> BoundFrame {
        self.frame
    }
    pub fn lower(&self) -> Q {
        self.lower
    }
    pub fn upper(&self) -> Q {
        self.upper
    }
    pub fn kind(&self) -> BoundKind {
        self.kind
    }
    pub fn witness(&self) -> Digest32 {
        self.witness
    }
}

/// An externally estimated SAA confidence interval for the population
/// objective, accompanied by the sampling design and independence evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatisticalBound {
    frame: BoundFrame,
    lower: Q,
    upper: Q,
}

impl StatisticalBound {
    pub fn new(
        mut target: BoundFrame,
        lower: Q,
        upper: Q,
        law: CoverageLaw,
    ) -> Result<Self, CertificateError> {
        if lower > upper {
            return Err(CertificateError::ReversedInterval);
        }
        if law.confidence <= Q::ZERO || law.confidence >= Q::ONE || law.batches < 2 {
            return Err(CertificateError::InvalidCoverage);
        }
        target.uncertainty = Uncertainty::Statistical(law);
        Ok(Self {
            frame: target,
            lower,
            upper,
        })
    }

    pub fn frame(&self) -> BoundFrame {
        self.frame
    }
    pub fn lower(&self) -> Q {
        self.lower
    }
    pub fn upper(&self) -> Q {
        self.upper
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalibrationStatus {
    Uncalibrated,
    Calibrated { ledger_ref: Digest32 },
    Miscalibrated { correction: Digest32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutionProjection {
    pub projection: Digest32,
    pub continuous: Q,
    /// Continuous-to-incumbent shortfall. With a BatchRelaxation bound
    /// this includes unresolved search loss, not just unavoidable batch cost.
    pub loss: Q,
    pub nodes: u64,
}

/// The adapter supplies evidence for one immutable solve. Its concrete
/// type is retained so callers can require the independent checker's proof.
pub trait Evidence {
    fn frame(&self) -> BoundFrame;
    fn linear_problem(&self) -> Digest32;
    fn witness(&self) -> Digest32;
    fn primal(&self) -> &[Q];
    fn value(&self) -> Q;
    fn upper(&self) -> Option<Q>;
    /// Execution feasibility alone does not establish batch optimality.
    fn bound_kind(&self) -> BoundKind {
        BoundKind::LinearDual
    }
    fn execution(&self) -> Option<&ExecutionProjection>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerminalReport {
    pub evaluator: Option<Digest32>,
    pub stocks: Vec<StockValue>,
    pub tolerance: Q,
    pub mismatch: Option<Q>,
    pub refusal: Option<u16>,
}

/// Whole landing close, with product-mass and raw-feed quantities kept in
/// separate reports. Only money is aggregated across these dimensions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandingTerminalReport {
    pub products: TerminalReport,
    pub raw: TerminalReport,
    pub planning: Q,
    pub mismatch: Option<Q>,
    pub refusal: Option<u16>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanCertificate<P> {
    proof: P,
    bound: Option<CertifiedBound>,
    gap: GapState,
    saa: Option<StatisticalBound>,
    calibration: CalibrationStatus,
    policy: Option<NonanticipativityCertificate>,
    terminal: Option<TerminalReport>,
    landing_terminal: Option<LandingTerminalReport>,
}

/// Compute the relative gap using negative magnitudes. In particular the
/// denominator can be |i128::MIN| without forming its positive counterpart.
fn gap(lower: Q, upper: Q, scale: Q) -> Result<GapState, CertificateError> {
    if upper < lower {
        return Err(CertificateError::ReversedInterval);
    }
    let absolute = upper.sub(lower)?;
    let negative = |x: Q| if x > Q::ZERO { x.neg() } else { Ok(x) };
    let denominator = negative(lower)?.min(negative(upper)?).min(scale.neg()?);
    let relative = absolute.neg()?.div(denominator)?;
    Ok(GapState::Closed { absolute, relative })
}

impl<P: Evidence> PlanCertificate<P> {
    pub fn from_verified(proof: P) -> Result<Self, CertificateError> {
        let frame = proof.frame();
        if frame.basis.scale <= Q::ZERO {
            return Err(CertificateError::InvalidScale);
        }
        // A toleranced primal cannot produce an exact bound even when
        // labelled with the original model digest.
        let mismatch = if frame.feasible_set != FeasibleSet::Exact {
            Some(FrameMismatch::FeasibleSet)
        } else if frame.uncertainty != Uncertainty::Deterministic {
            Some(FrameMismatch::Uncertainty)
        } else {
            None
        };
        let (bound, gap) = if let Some(field) = mismatch {
            (
                None,
                GapState::Open {
                    reason: OpenReason::Mismatch(field),
                },
            )
        } else if let Some(limit) = proof.upper() {
            let (lower, upper) = match frame.direction {
                ObjectiveSense::Max => (proof.value(), limit),
                ObjectiveSense::Min => (limit, proof.value()),
            };
            let kind = proof.bound_kind();
            let bound = CertifiedBound {
                frame,
                lower,
                upper,
                kind,
                witness: proof.witness(),
            };
            (Some(bound), gap(lower, upper, frame.basis.scale)?)
        } else {
            (
                None,
                GapState::Open {
                    reason: OpenReason::UnboundedResidual,
                },
            )
        };
        Ok(Self {
            proof,
            bound,
            gap,
            saa: None,
            calibration: CalibrationStatus::Uncalibrated,
            policy: None,
            terminal: None,
            landing_terminal: None,
        })
    }

    pub fn proof(&self) -> &P {
        &self.proof
    }
    pub fn frame(&self) -> BoundFrame {
        self.proof.frame()
    }
    pub fn value(&self) -> Q {
        self.proof.value()
    }
    pub fn bound(&self) -> Option<&CertifiedBound> {
        self.bound.as_ref()
    }
    pub fn opt_gap(&self) -> GapState {
        self.gap
    }
    pub fn saa(&self) -> Option<&StatisticalBound> {
        self.saa.as_ref()
    }
    pub fn calibration(&self) -> CalibrationStatus {
        self.calibration
    }
    pub fn execution(&self) -> Option<&ExecutionProjection> {
        self.proof.execution()
    }
    pub fn nonanticipativity(&self) -> Option<&NonanticipativityCertificate> {
        self.policy.as_ref()
    }
    /// The product-stock report. A landing plan also has a raw-stock report;
    /// use require_close to qualify the complete scope rather than this view.
    pub fn terminal(&self) -> Option<&TerminalReport> {
        self.terminal
            .as_ref()
            .or_else(|| self.landing_terminal.as_ref().map(|close| &close.products))
    }
    pub fn landing_terminal(&self) -> Option<&LandingTerminalReport> {
        self.landing_terminal.as_ref()
    }

    /// Qualify the entire attached close. For landing plans this includes
    /// both stock dimensions and their total money discrepancy.
    pub fn require_close(&self) -> Result<&TerminalReport, CertificateError> {
        if let Some(close) = &self.landing_terminal {
            return close
                .refusal
                .is_none()
                .then_some(&close.products)
                .ok_or(CertificateError::MissingClose);
        }
        self.terminal
            .as_ref()
            .filter(|mark| mark.refusal.is_none())
            .ok_or(CertificateError::MissingClose)
    }

    pub fn require_landing_close(&self) -> Result<&LandingTerminalReport, CertificateError> {
        self.landing_terminal
            .as_ref()
            .filter(|close| close.refusal.is_none())
            .ok_or(CertificateError::MissingClose)
    }

    fn store_close(mut self, bridge: TerminalBridge) -> Self {
        self.terminal = Some(TerminalReport {
            evaluator: bridge.evaluator(),
            stocks: bridge.lines().to_vec(),
            tolerance: bridge.tolerance(),
            mismatch: bridge.mismatch(),
            refusal: bridge.refusal_code(),
        });
        self.landing_terminal = None;
        self
    }

    fn store_landing_close(mut self, bridge: LandingTerminalBridge) -> Self {
        let products = bridge.products();
        let raw = bridge.raw();
        self.landing_terminal = Some(LandingTerminalReport {
            products: TerminalReport {
                evaluator: products.evaluator(),
                stocks: products.lines().to_vec(),
                tolerance: products.tolerance(),
                mismatch: products.mismatch(),
                refusal: products.refusal_code(),
            },
            raw: TerminalReport {
                evaluator: raw.evaluator(),
                stocks: raw.lines().to_vec(),
                tolerance: raw.tolerance(),
                mismatch: raw.mismatch(),
                refusal: raw.refusal_code(),
            },
            planning: bridge.planning(),
            mismatch: bridge.mismatch(),
            refusal: bridge.refusal_code(),
        });
        self.terminal = None;
        self
    }

    /// Recompute the bridge on this exact witness. Two solutions of the
    /// same model can have equal profit and different closing inventories.
    pub fn close_campaign(
        self,
        input: &crate::production::Campaign,
        policy: Policy,
        mark: Option<&CloseMarkRef>,
    ) -> Result<Self, CertificateError> {
        let bridge = policy
            .campaign(
                input,
                self.proof.linear_problem(),
                self.proof.primal(),
                mark,
            )
            .map_err(CertificateError::Terminal)?;
        Ok(self.store_close(bridge))
    }

    pub fn close_blend(
        self,
        input: &crate::blend::Blend,
        policy: Policy,
        mark: Option<&CloseMarkRef>,
    ) -> Result<Self, CertificateError> {
        let bridge = policy
            .blend(
                input,
                self.proof.linear_problem(),
                self.proof.primal(),
                mark,
            )
            .map_err(CertificateError::Terminal)?;
        Ok(self.store_close(bridge))
    }

    /// Bind both terminal stock dimensions to this exact executable landing
    /// witness. Terminal qualification does not change the optimization gap.
    pub fn close_landing(
        self,
        input: &crate::landing::Schedule,
        policy: Policy,
        products: Option<&CloseMarkRef>,
        raw: Option<&CloseMarkRef>,
    ) -> Result<Self, CertificateError> {
        let bridge = policy
            .landing(
                input,
                self.proof.linear_problem(),
                self.proof.primal(),
                products,
                raw,
            )
            .map_err(CertificateError::Terminal)?;
        Ok(self.store_landing_close(bridge))
    }

    pub fn check_current(&self, current: &BoundFrame) -> Result<(), CertificateError> {
        frames_agree(&self.frame(), current).map_err(CertificateError::StaleAnchor)
    }

    pub fn gap_in(&self, requested: &BoundFrame) -> GapState {
        match frames_agree(&self.frame(), requested) {
            Ok(()) => self.gap,
            Err(field) => GapState::Open {
                reason: OpenReason::Mismatch(field),
            },
        }
    }

    /// A finite enclosure can have a nonzero width. Require the declared
    /// tolerance explicitly, even for a checked feasible incumbent.
    pub fn require_relative(
        &self,
        requested: &BoundFrame,
        tolerance: Q,
    ) -> Result<(), CertificateError> {
        if tolerance < Q::ZERO {
            return Err(CertificateError::InvalidTolerance);
        }
        match self.gap_in(requested) {
            GapState::Closed { relative, .. } if relative <= tolerance => Ok(()),
            _ => Err(CertificateError::OptimalityUnproved),
        }
    }

    pub fn require_optimal(&self) -> Result<(), CertificateError> {
        self.require_relative(&self.frame(), Q::ZERO)
    }

    pub fn require_projection(&self) -> Result<&ExecutionProjection, CertificateError> {
        self.execution().ok_or(CertificateError::MissingProjection)
    }

    /// Attach sampling evidence for the same conditional plan. Its
    /// uncertainty and coverage remain present in the returned report.
    pub fn with_sampling(mut self, sample: StatisticalBound) -> Result<Self, CertificateError> {
        let mut target = self.frame();
        target.uncertainty = sample.frame.uncertainty;
        frames_agree(&target, &sample.frame).map_err(CertificateError::StaleAnchor)?;
        self.saa = Some(sample);
        Ok(self)
    }

    /// Only the caller's forecast ledger can supply this status. A narrow
    /// modeling gap or evaluation outcome never infers calibration.
    pub fn with_calibration(mut self, status: CalibrationStatus) -> Self {
        self.calibration = status;
        self
    }

    pub fn with_policy(mut self, tree: &Tree) -> Result<Self, CertificateError> {
        if tree.problem().digest() != self.proof.linear_problem() {
            return Err(CertificateError::StaleAnchor(FrameMismatch::Problem));
        }
        let policy = tree
            .replay(self.proof.primal())
            .map_err(CertificateError::Scenario)?;
        if policy.filtration() != self.frame().basis.conditioning.filtration {
            return Err(CertificateError::StaleAnchor(FrameMismatch::Filtration));
        }
        if policy.expected() != self.value() {
            return Err(CertificateError::Scenario(ScenarioError::StaleRecord));
        }
        self.policy = Some(policy);
        Ok(self)
    }
}
