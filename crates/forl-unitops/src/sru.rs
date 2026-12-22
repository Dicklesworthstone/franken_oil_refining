//! Characterized L1 Claus converters with exact sulfur condensation (§18.7).
//!
//! Each fixed-temperature stage evaluates the declared conversion curve and
//! its limiting-reactant ceiling, then executes 2 H2S + SO2 -> 3 S + 2 H2O
//! through the shared balance layer. An exact material splitter removes
//! elemental sulfur between stages. The feed supplies all reactants; this
//! model does not invent furnace oxygen, hydrogenation, steam or a sulfur sink.
//!
//! The elemental-sulfur slot is S, one atom per molecule. Other sulfur-bearing
//! species are outside this card, including COS, CS2 and sulfur allotropes.
//! Explicit sulfur-free inerts pass unchanged; declaring NH3, O2 or a fuel as
//! an inert does not establish its destruction or oxidation. Dew-point checks
//! constrain the evaluated converter temperatures. The condenser is an
//! explicitly characterized complete S draw, not a phase-equilibrium model.
//! Coefficients and dew points require separate physical qualification.

use crate::cdu::{CutCard, CutError, Draw, FeedAccount};
use crate::recovery::quantize_fraction;
use forl_balance::closure::StreamReactionError;
use forl_balance::{
    ApportionmentError, ApportionmentReceipt, ReactionColumn, ReactionError, ReactionExtent,
    StoichMatrix,
};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, MaterialAmount, SplitError, StreamInventory,
};
use forl_types::{Digest32, Encoder, HostScope, UnitCardRef};
use std::collections::BTreeSet;

const MAX_STAGES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SruSpecies {
    pub hydrogen_sulfide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
    pub water: ComponentIx,
    pub elemental_sulfur: ComponentIx,
}

impl SruSpecies {
    fn ordered(self) -> [ComponentIx; 4] {
        [
            self.hydrogen_sulfide,
            self.sulfur_dioxide,
            self.water,
            self.elemental_sulfur,
        ]
    }
}

/// One evaluated point of a characterized stage law. There is no inferred
/// interpolation, pressure dependence, deactivation law or kinetic clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClausStageCard {
    pub temperature_k: f64,
    /// Fraction of entering H2S + SO2 sulfur converted at ratio H2S/SO2 = 2.
    pub maximum_conversion: f64,
    /// eta = max(0, maximum_conversion - ratio_penalty * (ratio - 2)^2),
    /// additionally capped by the actual limiting reagent.
    pub ratio_penalty: f64,
    pub sulfur_dew_point_k: f64,
    pub dew_margin_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClausStageLimit {
    /// At least one physical reactant stock is zero. No ratio is formed.
    MissingReactant,
    ZeroConversion,
    KineticConversion,
    StoichiometricCeiling,
    /// The positive target cannot consume a complete admitted reaction quantum.
    IntegerGrain,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClausStageReport {
    pub temperature_k: f64,
    pub inlet_hydrogen_sulfide_nmol: i128,
    pub inlet_sulfur_dioxide_nmol: i128,
    pub inlet_ratio: Option<f64>,
    pub kinetic_conversion: f64,
    pub stoichiometric_ceiling: f64,
    pub target_conversion: f64,
    pub actual_conversion: f64,
    pub maximum_extent_umol: i64,
    pub extent: ReactionExtent,
    pub produced_sulfur_umol: i128,
    /// Actual converted S minus target converted S, in nmol. This exposes
    /// whole-reaction grain effects instead of changing a species balance.
    pub quantization_residual_nmol: f64,
    pub limit: ClausStageLimit,
}

#[derive(Debug)]
pub struct ClausProducts {
    pub tail_gas: StreamInventory,
    pub recovered_sulfur: StreamInventory,
    /// Aggregate column 0 extent for independent replay over both outputs.
    pub extents: [(u32, ReactionExtent); 1],
    pub stages: Vec<ClausStageReport>,
    pub receipts: Vec<ApportionmentReceipt>,
    pub inlet_sulfur_nmol: i128,
    pub incoming_elemental_sulfur_nmol: i128,
    pub produced_sulfur_umol: i128,
    /// Generated elemental S divided by entering H2S + SO2 sulfur. Incoming
    /// elemental S is recovered too, but never counted as new conversion.
    pub acid_sulfur_recovery: Option<f64>,
    pub generation_scope: HostScope,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SruError {
    InvalidCard,
    InvalidStage {
        stage: usize,
    },
    BelowSulfurDewPoint {
        stage: usize,
    },
    WrongSpecies(ComponentIx),
    DuplicateComponent(ComponentIx),
    SulfurBearingInert(ComponentIx),
    UnexpectedComponent(ComponentIx),
    TraceInventory,
    LayoutMismatch,
    CapacityExceeded {
        actual_sulfur_nmol: i128,
        maximum_sulfur_nmol: i128,
    },
    Overflow,
    Inventory(InventoryError),
    Reaction(ReactionError),
    StreamReaction(StreamReactionError),
    Route(CutError),
}

impl SruError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard
            | Self::InvalidStage { .. }
            | Self::WrongSpecies(_)
            | Self::DuplicateComponent(_)
            | Self::SulfurBearingInert(_) => Some(902),
            Self::BelowSulfurDewPoint { .. } => Some(110),
            Self::UnexpectedComponent(_) | Self::TraceInventory => Some(106),
            Self::CapacityExceeded { .. } => Some(111),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::StreamReaction(StreamReactionError::Inventory(InventoryError::Overflow))
            | Self::Route(
                CutError::Inventory(InventoryError::Overflow)
                | CutError::Split(
                    SplitError::Apportionment(_)
                    | SplitError::Overflow
                    | SplitError::InvalidAllocation,
                ),
            ) => Some(102),
            Self::Reaction(error) | Self::StreamReaction(StreamReactionError::Reaction(error)) => {
                error.refusal_code()
            }
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reaction(error) | Self::StreamReaction(StreamReactionError::Reaction(error)) => {
                error.subcase()
            }
            Self::Route(CutError::Split(SplitError::Apportionment(_))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(_)
            | Self::StreamReaction(StreamReactionError::Reaction(_))
            | Self::Route(CutError::Split(SplitError::Apportionment(_))) => "forl-balance",
            Self::Inventory(_)
            | Self::StreamReaction(StreamReactionError::Inventory(_))
            | Self::Route(CutError::Inventory(_) | CutError::Split(_)) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SruError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SruError {}

#[derive(Debug)]
pub struct ClausTrainCard {
    layout: Digest32,
    species: SruSpecies,
    inerts: BTreeSet<ComponentIx>,
    stages: Vec<ClausStageCard>,
    maximum_inlet_sulfur_nmol: i128,
    reactions: StoichMatrix,
    condenser: CutCard,
}

impl ClausTrainCard {
    /// Admit between one and 32 stages. Capacity is the total actual sulfur
    /// entering this accounting interval, including signed molecular carries
    /// and any pre-existing elemental sulfur, in nmol S atoms.
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        species: SruSpecies,
        inerts: impl IntoIterator<Item = ComponentIx>,
        stages: Vec<ClausStageCard>,
        maximum_inlet_sulfur_nmol: i128,
    ) -> Result<Self, SruError> {
        use SruError::*;
        if stages.is_empty() || stages.len() > MAX_STAGES || maximum_inlet_sulfur_nmol < 0 {
            return Err(InvalidCard);
        }
        for (stage, point) in stages.iter().enumerate() {
            if !point.temperature_k.is_finite()
                || point.temperature_k <= 0.0
                || !point.sulfur_dew_point_k.is_finite()
                || point.sulfur_dew_point_k <= 0.0
                || !point.dew_margin_k.is_finite()
                || point.dew_margin_k < 0.0
                || !point.maximum_conversion.is_finite()
                || !(0.0..=1.0).contains(&point.maximum_conversion)
                || !point.ratio_penalty.is_finite()
                || point.ratio_penalty < 0.0
            {
                return Err(InvalidStage { stage });
            }
            let minimum_k = point.sulfur_dew_point_k + point.dew_margin_k;
            if !minimum_k.is_finite() || point.temperature_k < minimum_k {
                return Err(BelowSulfurDewPoint { stage });
            }
        }
        let mut components = BTreeSet::new();
        for (component, name, atoms) in [
            (species.hydrogen_sulfide, "H2S", &[(1u8, 2u16), (16, 1)][..]),
            (species.sulfur_dioxide, "SO2", &[(8, 2), (16, 1)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.elemental_sulfur, "S", &[(16, 1)][..]),
        ] {
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let formula = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            if formula.species.as_str() != name || formula.atoms.as_ref() != atoms {
                return Err(WrongSpecies(component));
            }
        }
        let mut inert_set = BTreeSet::new();
        for component in inerts {
            if components.contains(&component) || !inert_set.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let formula = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            if formula.atoms.iter().any(|&(z, _)| z == 16) {
                return Err(SulfurBearingInert(component));
            }
        }
        let selected: Vec<_> = components.iter().copied().collect();
        let coefficients = selected
            .iter()
            .map(|&component| {
                if component == species.hydrogen_sulfide {
                    -2
                } else if component == species.sulfur_dioxide {
                    -1
                } else if component == species.water {
                    2
                } else {
                    3
                }
            })
            .collect();
        let reactions = StoichMatrix::admit_in_layout(
            card,
            layout,
            &selected,
            vec![ReactionColumn {
                index: 0,
                coefficients,
            }],
        )
        .map_err(Reaction)?;
        let condenser = CutCard::new(
            layout,
            components.iter().chain(&inert_set).map(|&component| {
                let draw = if component == species.elemental_sulfur {
                    Draw::AtmosphericResidue
                } else {
                    Draw::OffGas
                };
                (FeedAccount::Component(component), draw.exclusive())
            }),
        )
        .map_err(Route)?;
        Ok(Self {
            layout: layout.digest(),
            species,
            inerts: inert_set,
            stages,
            maximum_inlet_sulfur_nmol,
            reactions,
            condenser,
        })
    }

    pub fn species(&self) -> SruSpecies {
        self.species
    }

    pub fn reactions(&self) -> &StoichMatrix {
        &self.reactions
    }

    pub fn stage_cards(&self) -> &[ClausStageCard] {
        &self.stages
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(self.layout.as_bytes());
        for component in self.species.ordered() {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.inerts.len() as u64).to_le_bytes());
        for component in &self.inerts {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.stages.len() as u64).to_le_bytes());
        for point in &self.stages {
            for value in [
                point.temperature_k,
                point.maximum_conversion,
                point.ratio_penalty,
                point.sulfur_dew_point_k,
                point.dew_margin_k,
            ] {
                body.field(&value.to_bits().to_le_bytes());
            }
        }
        body.field(&self.maximum_inlet_sulfur_nmol.to_le_bytes());
        Digest32::of(
            "forl.claus-train.configuration.provisional.v1",
            &body.into_bytes(),
        )
    }

    pub fn rebind(self, layout: &ComponentLayout, card: UnitCardRef) -> Result<Self, SruError> {
        if self.layout != layout.digest() {
            return Err(SruError::LayoutMismatch);
        }
        Self::new(
            card,
            layout,
            self.species,
            self.inerts,
            self.stages,
            self.maximum_inlet_sulfur_nmol,
        )
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
    ) -> Result<ClausProducts, SruError> {
        use SruError::*;
        if self.layout != layout.digest() || feed.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        if !feed.traces().is_empty() {
            return Err(TraceInventory);
        }
        for (&component, material) in feed.rows() {
            if !self.species.ordered().contains(&component) && !self.inerts.contains(&component) {
                return Err(UnexpectedComponent(component));
            }
            if !matches!(material, MaterialAmount::Species { .. }) {
                return Err(UnexpectedComponent(component));
            }
        }
        let acid_sulfur_nmol = physical_nmol(feed, self.species.hydrogen_sulfide)?
            + physical_nmol(feed, self.species.sulfur_dioxide)?;
        let incoming_elemental_sulfur_nmol = physical_nmol(feed, self.species.elemental_sulfur)?;
        let inlet_sulfur_nmol = acid_sulfur_nmol + incoming_elemental_sulfur_nmol;
        if inlet_sulfur_nmol > self.maximum_inlet_sulfur_nmol {
            return Err(CapacityExceeded {
                actual_sulfur_nmol: inlet_sulfur_nmol,
                maximum_sulfur_nmol: self.maximum_inlet_sulfur_nmol,
            });
        }
        // Incoming S is an existing product, never new conversion. Condensing
        // it before the stages also keeps every reaction stage's S stock clear.
        let (mut tail_gas, incoming_sulfur, mut receipts) = self.condense(layout, feed)?;
        let mut sulfur_draws = vec![incoming_sulfur];
        let mut reports = Vec::with_capacity(self.stages.len());
        let mut total_extent = 0i64;
        for &stage in &self.stages {
            let report = evaluate_stage(
                stage,
                physical_nmol(&tail_gas, self.species.hydrogen_sulfide)?,
                physical_nmol(&tail_gas, self.species.sulfur_dioxide)?,
            )?;
            let extent = report.extent;
            if extent.0 != 0 {
                // A representation limit cannot silently reduce a physical
                // conversion. Refuse before executing rather than clipping it.
                for (component, coefficient) in [
                    (self.species.water, 2i128),
                    (self.species.elemental_sulfur, 3),
                ] {
                    if i128::from(whole(&tail_gas, component)?) + coefficient * i128::from(extent.0)
                        > i128::from(i64::MAX)
                    {
                        return Err(Overflow);
                    }
                }
                let reacted = self
                    .reactions
                    .apply_to_stream(layout, &tail_gas, &[(0, extent)])
                    .map_err(StreamReaction)?;
                let (gas, sulfur, split_receipts) = self.condense(layout, &reacted)?;
                tail_gas = gas;
                sulfur_draws.push(sulfur);
                receipts.extend(split_receipts);
                total_extent = total_extent.checked_add(extent.0).ok_or(Overflow)?;
            }
            reports.push(report);
        }
        let recovered_sulfur = StreamInventory::mix(layout, &sulfur_draws).map_err(Inventory)?;
        let produced_sulfur_umol = 3 * i128::from(total_extent);
        let acid_sulfur_recovery = (acid_sulfur_nmol != 0)
            .then(|| produced_sulfur_umol as f64 * 1000.0 / acid_sulfur_nmol as f64);
        Ok(ClausProducts {
            tail_gas,
            recovered_sulfur,
            extents: [(0, ReactionExtent(total_extent))],
            stages: reports,
            receipts,
            inlet_sulfur_nmol,
            incoming_elemental_sulfur_nmol,
            produced_sulfur_umol,
            acid_sulfur_recovery,
            generation_scope: HostScope::OneHost,
        })
    }

    fn condense(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
    ) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), SruError> {
        let result = self.condenser.run(layout, feed).map_err(SruError::Route)?;
        let [tail_gas, _, _, _, _, sulfur, _] = result.streams;
        Ok((tail_gas, sulfur, result.receipts))
    }
}

fn whole(feed: &StreamInventory, component: ComponentIx) -> Result<i64, SruError> {
    match feed.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, .. }) => Ok(*umol),
        _ => Err(SruError::UnexpectedComponent(component)),
    }
}

fn physical_nmol(feed: &StreamInventory, component: ComponentIx) -> Result<i128, SruError> {
    match feed.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
        }
        _ => Err(SruError::UnexpectedComponent(component)),
    }
}

fn evaluate_stage(
    point: ClausStageCard,
    h2s: i128,
    so2: i128,
) -> Result<ClausStageReport, SruError> {
    let mut report = ClausStageReport {
        temperature_k: point.temperature_k,
        inlet_hydrogen_sulfide_nmol: h2s,
        inlet_sulfur_dioxide_nmol: so2,
        inlet_ratio: None,
        kinetic_conversion: 0.0,
        stoichiometric_ceiling: 0.0,
        target_conversion: 0.0,
        actual_conversion: 0.0,
        maximum_extent_umol: 0,
        extent: ReactionExtent(0),
        produced_sulfur_umol: 0,
        quantization_residual_nmol: 0.0,
        limit: ClausStageLimit::MissingReactant,
    };
    if h2s == 0 || so2 == 0 {
        return Ok(report);
    }
    let ratio = h2s as f64 / so2 as f64;
    let deviation = ratio - 2.0;
    // Very large penalty products have the same clamped result as +infinity.
    // Report the finite zero conversion, never an infinite diagnostic or NaN.
    let penalty = point.ratio_penalty * deviation * deviation;
    let kinetic = if !penalty.is_finite() || penalty >= point.maximum_conversion {
        0.0
    } else {
        point.maximum_conversion - penalty
    };
    let acid = h2s + so2;
    let ceiling = (3.0 * (h2s as f64 / 2.0).min(so2 as f64) / acid as f64).min(1.0); // numbers: exact
    let target = kinetic.min(ceiling);
    // Reactions consume complete micromoles. Dividing actual nanomoles before
    // quantization prevents a negative carry from being consumed as a full unit.
    let maximum_extent =
        i64::try_from((h2s / 2000).min(so2 / 1000)).map_err(|_| SruError::Overflow)?;
    let fraction = (target / ceiling).clamp(0.0, 1.0);
    let extent = i64::try_from(quantize_fraction(fraction, maximum_extent as u64))
        .map_err(|_| SruError::Overflow)?;
    let produced = 3 * i128::from(extent);
    report.inlet_ratio = Some(ratio);
    report.kinetic_conversion = kinetic;
    report.stoichiometric_ceiling = ceiling;
    report.target_conversion = target;
    report.actual_conversion = produced as f64 * 1000.0 / acid as f64;
    report.maximum_extent_umol = maximum_extent;
    report.extent = ReactionExtent(extent);
    report.produced_sulfur_umol = produced;
    report.quantization_residual_nmol = produced as f64 * 1000.0 - target * acid as f64;
    report.limit = if target == 0.0 {
        ClausStageLimit::ZeroConversion
    } else if extent == 0 {
        ClausStageLimit::IntegerGrain
    } else if kinetic >= ceiling {
        ClausStageLimit::StoichiometricCeiling
    } else {
        ClausStageLimit::KineticConversion
    };
    Ok(report)
}
