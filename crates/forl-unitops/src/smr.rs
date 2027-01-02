//! Characterized ideal-gas steam reforming and water-gas-shift equilibrium.
//!
//! This provisional BD-117.1 slice has exactly two admitted reactions:
//! CH4 + H2O <=> CO + 3 H2 and CO + H2O <=> CO2 + H2. A bounded solver
//! supplies extents; the existing balance layer executes the integer columns.
//! Every actual inlet molecule, including signed nanomole carries and declared
//! inert dilution, participates in the equilibrium calculation. There is no
//! implicit steam, hydrogen, carbon sink, Gibbs call or furnace-fuel source.
//!
//! The log(Kp) laws and their reference pressure are explicit card data;
//! `LogEquilibriumConstant::from_gas_data` takes them from published data.
//! Carbon deposition, nonideal fugacity, catalyst kinetics, combustion and a
//! separately staged shift train require other models. This is OneHost model
//! generation followed by exact molecular accounting, not qualification.

pub mod kinetics;
pub mod limits;
pub mod pellet;
mod solve;
pub mod tube;

use forl_balance::closure::StreamReactionError;
use forl_balance::{ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_qty::det;
use forl_stream::{ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory};
pub use forl_thermo_bridge::gas::REFERENCE_PRESSURE_PA;
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_types::{Digest32, Encoder, HostScope, UnitCardRef};
use std::collections::BTreeSet;

/// The chemical roles are checked against both the species token and formula.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SmrSpecies {
    pub methane: ComponentIx,
    pub water: ComponentIx,
    pub carbon_monoxide: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub hydrogen: ComponentIx,
}

impl SmrSpecies {
    fn ordered(self) -> [ComponentIx; 5] {
        [
            self.methane,
            self.water,
            self.carbon_monoxide,
            self.carbon_dioxide,
            self.hydrogen,
        ]
    }
}

/// ln Kp(T) = ln Kp(Tref) + B * (1/Tref - 1/T), with dimensionless
/// activities p_i / reference_pressure_pa. Positive B makes Kp rise with T.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogEquilibriumConstant {
    pub reference_temperature_k: f64,
    pub log_k_at_reference: f64,
    pub inverse_temperature_coefficient_k: f64,
}

/// CH4 + H2O <=> CO + 3 H2, then CO + H2O <=> CO2 + H2: the order of [`SmrCard`]'s constants.
pub const REACTIONS: [[(&str, i128); 4]; 2] = [
    [("CH4", -1), ("H2O", -1), ("CO", 1), ("H2", 3)],
    [("CO", -1), ("H2O", -1), ("CO2", 1), ("H2", 1)],
];

impl LogEquilibriumConstant {
    /// Both constants from published gas data, on the reference pressure [`REFERENCE_PRESSURE_PA`]: for each reaction the
    /// line in 1/T through ln Kp at the two ends of `temperature_k`. `tests/plant_smr.rs` bounds how far the line strays
    /// from the data in between.
    pub fn from_gas_data(gas: &GasData, temperature_k: [f64; 2]) -> Result<[Self; 2], GasError> {
        let [low, high] = temperature_k;
        let law = |reaction: &[(&str, i128)]| -> Result<Self, GasError> {
            let log_k_at_reference = gas.log_k(low, reaction)?;
            Ok(Self {
                reference_temperature_k: low,
                log_k_at_reference,
                inverse_temperature_coefficient_k: (gas.log_k(high, reaction)?
                    - log_k_at_reference)
                    / (1.0 / low - 1.0 / high),
            })
        };
        Ok([law(&REACTIONS[0])?, law(&REACTIONS[1])?])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmrDomain {
    /// Both the physical outlet T and T minus approach must lie in this range.
    pub temperature_k: [f64; 2],
    pub pressure_pa: [f64; 2],
    pub approach_temperature_k: [f64; 2],
    /// Inlet H2O / (CH4 + CO + CO2), in molecules. A carbon-free feed has
    /// no such ratio and is returned unchanged without a reaction solve.
    pub steam_to_carbon: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmrSolve {
    /// Shared bound on residual evaluations in both nested scalar solves.
    pub max_evaluations: u32,
    pub log_equilibrium_tolerance: f64,
    /// Acceptance on ln(Qp/Kp) recomputed from the actual integer products.
    /// A converged continuous solve does not excuse a coarse material grain.
    pub max_quantized_log_residual: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmrConditions {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub approach_temperature_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmrEquilibriumReport {
    pub equilibrium_temperature_k: f64,
    pub log_equilibrium_constants: [f64; 2],
    pub continuous_extents_umol: [f64; 2],
    /// None means the feed permits no reaction in this two-column model.
    /// It is not a claim of zero equilibrium error for an undefined quotient.
    pub continuous_log_residual: Option<[f64; 2]>,
    pub quantized_log_residual: Option<[f64; 2]>,
    pub evaluations: u32,
    pub generation_scope: HostScope,
}

#[derive(Debug)]
pub struct SmrProducts {
    pub effluent: StreamInventory,
    /// Column 0 is reforming; column 1 is shift. Reverse extents are negative.
    pub extents: [(u32, ReactionExtent); 2],
    pub equilibrium: SmrEquilibriumReport,
}

#[derive(Debug, PartialEq)]
pub enum SmrError {
    InvalidCard,
    WrongSpecies(ComponentIx),
    DuplicateComponent(ComponentIx),
    UnexpectedComponent(ComponentIx),
    TraceInventory,
    LayoutMismatch,
    OutsideDomain,
    SteamCarbonOutsideDomain {
        actual: f64,
        allowed: [f64; 2],
    },
    BudgetExceeded {
        evaluations: u32,
    },
    NumericalResolution,
    /// No all-positive integer reaction state exists at the admitted grain.
    QuantizationInfeasible,
    QuantizationTolerance {
        residual: [f64; 2],
        allowed: f64,
    },
    Overflow,
    Inventory(InventoryError),
    Reaction(ReactionError),
    StreamReaction(StreamReactionError),
}

impl SmrError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard | Self::WrongSpecies(_) | Self::DuplicateComponent(_) => Some(902),
            Self::UnexpectedComponent(_)
            | Self::TraceInventory
            | Self::OutsideDomain
            | Self::SteamCarbonOutsideDomain { .. }
            | Self::QuantizationInfeasible
            | Self::QuantizationTolerance { .. } => Some(106),
            Self::BudgetExceeded { .. } | Self::NumericalResolution => Some(107),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::StreamReaction(StreamReactionError::Inventory(InventoryError::Overflow)) => {
                Some(102)
            }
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
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(_) | Self::StreamReaction(StreamReactionError::Reaction(_)) => {
                "forl-balance"
            }
            Self::Inventory(_) | Self::StreamReaction(StreamReactionError::Inventory(_)) => {
                "forl-stream"
            }
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SmrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SmrError {}

#[derive(Debug)]
pub struct SmrCard {
    layout: Digest32,
    species: SmrSpecies,
    inerts: BTreeSet<ComponentIx>,
    constants: [LogEquilibriumConstant; 2],
    reference_pressure_pa: f64,
    domain: SmrDomain,
    solve: SmrSolve,
    reactions: StoichMatrix,
}

fn range_valid(range: [f64; 2], positive: bool) -> bool {
    range.into_iter().all(f64::is_finite)
        && range[0] <= range[1]
        && if positive {
            range[0] > 0.0
        } else {
            range[0] >= 0.0
        }
}

fn inside(range: [f64; 2], value: f64) -> bool {
    value.is_finite() && range[0] <= value && value <= range[1]
}

impl SmrCard {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        species: SmrSpecies,
        inerts: impl IntoIterator<Item = ComponentIx>,
        constants: [LogEquilibriumConstant; 2],
        reference_pressure_pa: f64,
        domain: SmrDomain,
        solve: SmrSolve,
    ) -> Result<Self, SmrError> {
        use SmrError::*;
        if !range_valid(domain.temperature_k, true)
            || !range_valid(domain.pressure_pa, true)
            || !range_valid(domain.approach_temperature_k, false)
            || !range_valid(domain.steam_to_carbon, false)
            || !reference_pressure_pa.is_finite()
            || reference_pressure_pa <= 0.0
            || solve.max_evaluations == 0
            || !solve.log_equilibrium_tolerance.is_finite()
            || solve.log_equilibrium_tolerance <= 0.0
            || !solve.max_quantized_log_residual.is_finite()
            || solve.max_quantized_log_residual <= 0.0
            || constants.iter().any(|law| {
                !inside(domain.temperature_k, law.reference_temperature_k)
                    || !law.log_k_at_reference.is_finite()
                    || !law.inverse_temperature_coefficient_k.is_finite()
            })
        {
            return Err(InvalidCard);
        }
        let mut components = BTreeSet::new();
        for (component, name, atoms) in [
            (species.methane, "CH4", &[(1u8, 4u16), (6, 1)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.carbon_monoxide, "CO", &[(6, 1), (8, 1)][..]),
            (species.carbon_dioxide, "CO2", &[(6, 1), (8, 2)][..]),
            (species.hydrogen, "H2", &[(1, 2)][..]),
        ] {
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let bound = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            if bound.species.as_str() != name || bound.atoms.as_ref() != atoms {
                return Err(WrongSpecies(component));
            }
        }
        let mut inert_set = BTreeSet::new();
        for component in inerts {
            if components.contains(&component) || !inert_set.insert(component) {
                return Err(DuplicateComponent(component));
            }
            layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
        }
        let selected: Vec<_> = components.into_iter().collect();
        let columns = [[-1, -1, 1, 0, 3], [0, -1, -1, 1, 1]]
            .into_iter()
            .enumerate()
            .map(|(index, coefficients)| ReactionColumn {
                index: index as u32,
                coefficients: selected
                    .iter()
                    .map(|component| {
                        let position = species
                            .ordered()
                            .iter()
                            .position(|ix| ix == component)
                            .expect("selected chemical role");
                        coefficients[position]
                    })
                    .collect(),
            })
            .collect();
        let reactions =
            StoichMatrix::admit_in_layout(card, layout, &selected, columns).map_err(Reaction)?;
        Ok(Self {
            layout: layout.digest(),
            species,
            inerts: inert_set,
            constants,
            reference_pressure_pa,
            domain,
            solve,
            reactions,
        })
    }

    pub fn species(&self) -> SmrSpecies {
        self.species
    }

    pub fn reactions(&self) -> &StoichMatrix {
        &self.reactions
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
        for law in self.constants {
            for value in [
                law.reference_temperature_k,
                law.log_k_at_reference,
                law.inverse_temperature_coefficient_k,
            ] {
                body.field(&value.to_bits().to_le_bytes());
            }
        }
        body.field(&self.reference_pressure_pa.to_bits().to_le_bytes());
        for range in [
            self.domain.temperature_k,
            self.domain.pressure_pa,
            self.domain.approach_temperature_k,
            self.domain.steam_to_carbon,
        ] {
            for value in range {
                body.field(&value.to_bits().to_le_bytes());
            }
        }
        body.field(&self.solve.max_evaluations.to_le_bytes());
        body.field(&self.solve.log_equilibrium_tolerance.to_bits().to_le_bytes());
        body.field(
            &self
                .solve
                .max_quantized_log_residual
                .to_bits()
                .to_le_bytes(),
        );
        Digest32::of("forl.smr.configuration.provisional.v1", &body.into_bytes())
    }

    /// Re-admit the same two chemical columns under a derived network card.
    pub fn rebind(self, layout: &ComponentLayout, card: UnitCardRef) -> Result<Self, SmrError> {
        if self.layout != layout.digest() {
            return Err(SmrError::LayoutMismatch);
        }
        Self::new(
            card,
            layout,
            self.species,
            self.inerts,
            self.constants,
            self.reference_pressure_pa,
            self.domain,
            self.solve,
        )
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        conditions: SmrConditions,
    ) -> Result<SmrProducts, SmrError> {
        use SmrError::*;
        if self.layout != layout.digest() || feed.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        let equilibrium_temperature_k =
            conditions.temperature_k - conditions.approach_temperature_k;
        if !inside(self.domain.temperature_k, conditions.temperature_k)
            || !inside(self.domain.temperature_k, equilibrium_temperature_k)
            || !inside(self.domain.pressure_pa, conditions.pressure_pa)
            || !inside(
                self.domain.approach_temperature_k,
                conditions.approach_temperature_k,
            )
        {
            return Err(OutsideDomain);
        }
        let log_k = self.constants.map(|law| {
            law.log_k_at_reference
                + law.inverse_temperature_coefficient_k
                    * (1.0 / law.reference_temperature_k - 1.0 / equilibrium_temperature_k)
        });
        if !log_k.into_iter().all(f64::is_finite) {
            return Err(OutsideDomain);
        }
        let log_pressure = det::ln(conditions.pressure_pa) - det::ln(self.reference_pressure_pa);
        let inlet = self.inlet(feed)?;
        let carbon = inlet.nmol[0] + inlet.nmol[2] + inlet.nmol[3];
        if carbon > 0 {
            let actual = inlet.nmol[1] as f64 / carbon as f64;
            if !inside(self.domain.steam_to_carbon, actual) {
                return Err(SteamCarbonOutsideDomain {
                    actual,
                    allowed: self.domain.steam_to_carbon,
                });
            }
        }
        let mut report = SmrEquilibriumReport {
            equilibrium_temperature_k,
            log_equilibrium_constants: log_k,
            continuous_extents_umol: [0.0; 2],
            continuous_log_residual: None,
            quantized_log_residual: None,
            evaluations: 0,
            generation_scope: HostScope::OneHost,
        };
        let equilibrium = solve::equilibrate(&inlet, log_k, log_pressure, self.solve)?;
        let Some(equilibrium) = equilibrium else {
            return Ok(SmrProducts {
                effluent: feed.clone(),
                extents: [(0, ReactionExtent(0)), (1, ReactionExtent(0))],
                equilibrium: report,
            });
        };
        report.continuous_extents_umol = equilibrium.extents_umol;
        report.continuous_log_residual = Some(equilibrium.residual);
        report.evaluations = equilibrium.evaluations;
        let (extents_umol, residual) = solve::quantize(&inlet, &equilibrium, log_k, log_pressure)?;
        if residual
            .into_iter()
            .any(|value| value.abs() > self.solve.max_quantized_log_residual)
        {
            return Err(QuantizationTolerance {
                residual,
                allowed: self.solve.max_quantized_log_residual,
            });
        }
        let extents = [
            (0, ReactionExtent(extents_umol[0])),
            (1, ReactionExtent(extents_umol[1])),
        ];
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &extents)
            .map_err(StreamReaction)?;
        // Re-read the executed inventory rather than accepting the candidate's
        // predicted material. The independent molecular audit also replays N*xi.
        let actual = self.inlet(&effluent)?;
        let residual = solve::actual_residual(&actual, log_k, log_pressure)?;
        if residual
            .into_iter()
            .any(|value| value.abs() > self.solve.max_quantized_log_residual)
        {
            return Err(QuantizationTolerance {
                residual,
                allowed: self.solve.max_quantized_log_residual,
            });
        }
        report.quantized_log_residual = Some(residual);
        Ok(SmrProducts {
            effluent,
            extents,
            equilibrium: report,
        })
    }

    fn inlet(&self, feed: &StreamInventory) -> Result<Inlet, SmrError> {
        use SmrError::*;
        if !feed.traces().is_empty() {
            return Err(TraceInventory);
        }
        let mut inlet = Inlet {
            nmol: [0; 5],
            whole: [0; 5],
            carries: [0; 5],
            inert_nmol: 0,
        };
        for (&component, material) in feed.rows() {
            let position = self
                .species
                .ordered()
                .iter()
                .position(|ix| *ix == component);
            if position.is_none() && !self.inerts.contains(&component) {
                return Err(UnexpectedComponent(component));
            }
            let MaterialAmount::Species { umol, carry_nmol } = *material else {
                return Err(UnexpectedComponent(component));
            };
            let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
            if let Some(position) = position {
                inlet.nmol[position] = nmol;
                inlet.whole[position] = umol;
                inlet.carries[position] = carry_nmol;
            } else {
                inlet.inert_nmol = inlet.inert_nmol.checked_add(nmol).ok_or(Overflow)?;
            }
        }
        Ok(inlet)
    }
}

struct Inlet {
    nmol: [i128; 5],
    whole: [i64; 5],
    carries: [i16; 5],
    inert_nmol: i128,
}
