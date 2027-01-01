//! Finite-air, material-coupled adapter for the reduced L1 FCC card.
//!
//! Inlets are one attributed CHSN oil pool, dry O2/N2 air, and H2O steam.
//! Outlets are a distinct aggregate hydrocarbon pool with dispersion steam,
//! actual regenerator flue gas, and unused air. The four kinetic yields remain
//! a reduced-model report: this adapter does not invent gasoline/gas identities
//! or molecular product distributions.
//!
//! Supplied caloric cards determine the required external heat at the solved
//! temperatures. Its difference from the reduced model's cooler and ambient
//! loss is explicit, power-bounded, and retained as a directed utility. A zero
//! correction allowance requires agreement without additional heat service.
//! Mandatory cooler/loss service rounds upward to the integer joule grain;
//! refinement can conservatively overstate it by less than one joule per
//! interval but cannot make a positive service disappear.
//! This boundary is not qualification of the reduced C/H heating-value law,
//! steam phase equilibrium, branch continuity, or catalyst dynamics.

use super::{FccError, FccL1Card, FccStepInput, FccStepOutput, RegeneratorMode, RiserContact};
use crate::network::limits::{LimitUse, Origin};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Digest32, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, KernelEvaluation, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung,
    SimTimeNs, StreamInventory, UnitKernel, UnitUtilityDemand, bind_card, check_flow_inlets,
    check_inputs,
};
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{IntegerApportioner, ReactionColumn, ReactionExtent};
use forl_basis::{ExactApportioner, RecipientWeight};
use forl_stream::{ElementInventory, InventoryError};
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use forl_types::UnitCardRef;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FccSpecies {
    pub feed: ComponentIx,
    pub hydrocarbon_products: ComponentIx,
    pub oxygen: ComponentIx,
    pub nitrogen: ComponentIx,
    pub water: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub carbon_monoxide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FccOperation {
    pub rot_k: f64,
    pub oil_inlet_k: f64,
    pub contact: RiserContact,
    pub air_inlet_k: f64,
    pub steam_inlet_k: f64,
    pub cat_cooler_kw: f64,
    pub s_to_coke_frac: f64,
    pub n_to_coke_frac: f64,
    pub product_pressure_pa: f64,
    pub flue_pressure_pa: f64,
    /// Inclusive signed heat into the complete FCC, per accounting interval.
    /// Hosts with variable interval lengths must supply a corresponding bound
    /// or enforce shared utility rates through the flowsheet envelope.
    pub heat_duty_j: [i64; 2],
    /// Maximum absolute caloric correction power. The interval allowance is
    /// floor(W * ns / 1e9), so subdividing an interval cannot increase it.
    pub caloric_correction_limit_w: u64,
}

#[derive(Debug, PartialEq)]
pub enum FccKernelError {
    InvalidOperation,
    InvalidSpecies(ComponentIx),
    DuplicateBinding(ComponentIx),
    LayoutMismatch,
    MissingInterval,
    InvalidInterval,
    EmptyFeed,
    UnexpectedComponent {
        inlet: usize,
        component: ComponentIx,
    },
    TraceInventory(usize),
    UnsupportedFeedAccounts,
    FractionalOxygen,
    NoOxygen,
    OxygenShortage {
        required_umol: i128,
        available_umol: i128,
    },
    AirCapacity {
        actual_kg_s: f64,
        maximum_kg_s: f64,
    },
    InletEnthalpyMismatch {
        inlet: usize,
        actual_j: i64,
        expected_j: i64,
    },
    CaloricCorrectionLimit {
        correction_j: i128,
        maximum_abs_j: i128,
    },
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Fcc(FccError),
    Inventory(InventoryError),
    Reaction(AttributedReactionError),
    Caloric(CaloricError),
}

impl FccKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation
            | Self::InvalidSpecies(_)
            | Self::DuplicateBinding(_)
            | Self::LayoutMismatch
            | Self::MissingInterval
            | Self::InvalidInterval => Some(902),
            Self::EmptyFeed => Some(108),
            Self::UnexpectedComponent { .. }
            | Self::TraceInventory(_)
            | Self::UnsupportedFeedAccounts
            | Self::FractionalOxygen
            | Self::DutyOutsideRange { .. } => Some(106),
            Self::NoOxygen | Self::OxygenShortage { .. } | Self::AirCapacity { .. } => Some(111),
            Self::InletEnthalpyMismatch { .. } | Self::CaloricCorrectionLimit { .. } => Some(103),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Fcc(error) => error.refusal_code(),
            Self::Reaction(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Inventory(_) => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) | Self::Inventory(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Fcc(error) => error.raised_by(),
            Self::Reaction(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(
                forl_thermo_bridge::EnthalpyError::Reference(_),
            )) => Some(EnergyReferenceMismatch::SUBCASE),
            Self::Network(error) => error.subcase(),
            Self::Reaction(error) => error.subcase(),
            Self::Fcc(FccError::Apportionment(_)) => {
                Some(forl_balance::ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for FccKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for FccKernelError {}

#[derive(Debug)]
pub struct FccKernelRun {
    pub output: KernelOutput,
    pub utilities: UnitUtilityDemand,
    pub model: FccStepOutput,
    pub supplied_oxygen_umol: i128,
    pub consumed_oxygen_umol: i128,
    pub air_oxygen_mass_fraction: f64,
    pub actual_air_mass_fg: i128,
    pub actual_air_kg_s: f64,
    pub steam_mass_fg: i128,
    pub steam_kg_s: f64,
    /// Mandatory cooler and ambient-loss service rounded upward to whole joules.
    pub model_cooling_j: u64,
    /// Unrounded model cooling minus the charged integer service, in (-1, 0].
    pub model_cooling_roundoff_j: f64,
    pub caloric_correction_j: i128,
    pub caloric_correction_limit_j: i128,
}

pub struct FccKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    model: FccL1Card,
    reactions: AttributedReactionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    species: FccSpecies,
    operation: FccOperation,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

impl<'a> FccKernel<'a> {
    /// Admit the actual reaction, model, material bindings, calorics, weights
    /// and operation as one derived card. The supplied model's independent
    /// air oxygen fraction is superseded by the actual O2/N2 inlet and is not
    /// part of the effective model identity.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        mut model: FccL1Card,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        species: FccSpecies,
        operation: FccOperation,
    ) -> Result<Self, FccKernelError> {
        use FccKernelError::*;
        let op = operation;
        if ![
            op.rot_k,
            op.oil_inlet_k,
            op.air_inlet_k,
            op.steam_inlet_k,
            op.product_pressure_pa,
            op.flue_pressure_pa,
        ]
        .into_iter()
        .all(positive)
            || !op.contact.valid()
            || !op.cat_cooler_kw.is_finite()
            || op.cat_cooler_kw < 0.0
            || !op.s_to_coke_frac.is_finite()
            || !(0.0..=1.0).contains(&op.s_to_coke_frac)
            || !op.n_to_coke_frac.is_finite()
            || !(0.0..=1.0).contains(&op.n_to_coke_frac)
            || op.heat_duty_j[0] > op.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        model.air_oxygen_mass_frac = 1.0;
        model.validate().map_err(Fcc)?;
        if caloric.reference() != source.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut seen = BTreeSet::new();
        for ix in [
            species.feed,
            species.hydrocarbon_products,
            species.oxygen,
            species.nitrogen,
            species.water,
            species.carbon_dioxide,
            species.carbon_monoxide,
            species.sulfur_dioxide,
        ] {
            if !seen.insert(ix) {
                return Err(DuplicateBinding(ix));
            }
        }
        for ix in [species.feed, species.hydrocarbon_products] {
            if !matches!(
                layout.slots().iter().find(|(slot, _)| *slot == ix),
                Some((
                    _,
                    ComponentKind::AttributedLump { .. } | ComponentKind::Pseudocomponent { .. }
                ))
            ) {
                return Err(InvalidSpecies(ix));
            }
        }
        for (ix, name, formula) in [
            (species.oxygen, "O2", &[(8u8, 2u16)][..]),
            (species.nitrogen, "N2", &[(7, 2)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.carbon_dioxide, "CO2", &[(6, 1), (8, 2)][..]),
            (species.carbon_monoxide, "CO", &[(6, 1), (8, 1)][..]),
            (species.sulfur_dioxide, "SO2", &[(8, 2), (16, 1)][..]),
        ] {
            let bound = layout.bind_species(ix).map_err(|_| InvalidSpecies(ix))?;
            if bound.species.as_str() != name || bound.atoms.as_ref() != formula {
                return Err(InvalidSpecies(ix));
            }
        }
        let original =
            reaction_card(layout, source.unit_card().clone(), species).map_err(Reaction)?;
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(original.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        encode_model(&model, &mut parameters);
        for value in [
            op.rot_k,
            op.oil_inlet_k,
            op.air_inlet_k,
            op.steam_inlet_k,
            op.cat_cooler_kw,
            op.s_to_coke_frac,
            op.n_to_coke_frac,
            op.product_pressure_pa,
            op.flue_pressure_pa,
        ]
        .into_iter()
        .chain(op.contact.values())
        {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in op.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        parameters.field(&op.caloric_correction_limit_w.to_le_bytes());
        let card = bind_card(
            &source,
            "forl.network.fcc-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactions =
            reaction_card(layout, card.unit_card().clone(), species).map_err(Reaction)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 3,
            outlet_count: 3,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            model,
            reactions,
            weights,
            caloric,
            species,
            operation,
        })
    }

    pub fn evaluate_interval_with_report(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<FccKernelRun, FccKernelError> {
        use FccKernelError::*;
        let duration_ns = i128::from(end.0) - i128::from(start.0);
        if duration_ns <= 0 {
            return Err(InvalidInterval);
        }
        if layout.digest() != self.layout {
            return Err(LayoutMismatch);
        }
        check_inputs(&self.spec, layout, inputs, opening).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let s = self.species;
        for (inlet, input) in inputs.iter().enumerate() {
            if !input.inventory.traces().is_empty() {
                return Err(TraceInventory(inlet));
            }
            for &component in input.inventory.rows().keys() {
                let permitted = match inlet {
                    0 => component == s.feed,
                    1 => component == s.oxygen || component == s.nitrogen,
                    _ => component == s.water,
                };
                if !permitted {
                    return Err(UnexpectedComponent { inlet, component });
                }
            }
        }
        let atoms = match inputs[0].inventory.rows().get(&s.feed) {
            Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => {
                if *ash_ug != 0 || bulk_umol[4..].iter().any(|value| *value != 0) {
                    return Err(UnsupportedFeedAccounts);
                }
                *bulk_umol
            }
            _ => return Err(EmptyFeed),
        };
        if atoms[0] == 0 || atoms[1] == 0 {
            return Err(EmptyFeed);
        }
        let oxygen_nmol = species_nmol(&inputs[1].inventory, s.oxygen)?;
        if oxygen_nmol % 1_000 != 0 {
            return Err(FractionalOxygen);
        }
        let supplied_oxygen_umol = oxygen_nmol / 1_000;
        if supplied_oxygen_umol == 0 {
            return Err(NoOxygen);
        }
        let mut oxygen_elements = ElementInventory::default();
        oxygen_elements.atoms_nmol[8] = oxygen_nmol.checked_mul(2).ok_or(Overflow)?;
        let oxygen_mass = self.weights.mass_fg(&oxygen_elements).map_err(Inventory)?;
        let air_mass = self
            .weights
            .mass_fg(&inputs[1].inventory.elements(layout).map_err(Inventory)?)
            .map_err(Inventory)?;
        let air_oxygen_mass_fraction = oxygen_mass as f64 / air_mass as f64;
        let seconds = duration_ns as f64 / 1_000_000_000.0;
        let steam_mass_fg = self
            .weights
            .mass_fg(&inputs[2].inventory.elements(layout).map_err(Inventory)?)
            .map_err(Inventory)?;
        let steam_kg_s = (steam_mass_fg as f64 / 1.0e18) / seconds;
        let op = self.operation;
        // Temperatures used by the reduced heat balance must agree with the
        // enthalpies actually supplied, on the same reference.
        for (inlet, temperature, pressure, phase) in [
            (
                0,
                op.oil_inlet_k,
                op.product_pressure_pa,
                CaloricPhase::Liquid,
            ),
            (1, op.air_inlet_k, op.flue_pressure_pa, CaloricPhase::Vapor),
            (
                2,
                op.steam_inlet_k,
                op.product_pressure_pa,
                CaloricPhase::Vapor,
            ),
        ] {
            let expected_j = self
                .caloric
                .evaluate(
                    layout,
                    &inputs[inlet].inventory,
                    self.weights,
                    temperature,
                    pressure,
                    phase,
                )
                .map_err(Caloric)?
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(Reference)?;
            let actual_j = inputs[inlet]
                .flow_enthalpy_on(reference)
                .map_err(Reference)?;
            if (i128::from(actual_j) - i128::from(expected_j)).abs()
                > i128::from(self.spec.card.max_abs_residual_j())
            {
                return Err(InletEnthalpyMismatch {
                    inlet,
                    actual_j,
                    expected_j,
                });
            }
        }
        let mut effective = self.model.clone();
        effective.air_oxygen_mass_frac = air_oxygen_mass_fraction;
        let model = effective
            .solve(
                &FccStepInput {
                    steam_kg_s,
                    steam_inlet_k: op.steam_inlet_k,
                    rot_k: op.rot_k,
                    oil_inlet_k: op.oil_inlet_k,
                    contact: op.contact,
                    air_inlet_k: op.air_inlet_k,
                    cat_cooler_kw: op.cat_cooler_kw,
                    step_seconds: seconds,
                    feed_c_umol: i128::from(atoms[0]),
                    feed_h_umol: i128::from(atoms[1]),
                    feed_s_umol: i128::from(atoms[2]),
                    feed_n_umol: i128::from(atoms[3]),
                    s_to_coke_frac: op.s_to_coke_frac,
                    n_to_coke_frac: op.n_to_coke_frac,
                },
                self.weights,
            )
            .map_err(Fcc)?;
        let consumed_oxygen_umol = model.flue_gas.air_o2_in;
        if consumed_oxygen_umol > supplied_oxygen_umol {
            return Err(OxygenShortage {
                required_umol: consumed_oxygen_umol,
                available_umol: supplied_oxygen_umol,
            });
        }
        let (used_air, unused_air, receipts) = self.split_air(
            layout,
            &inputs[1],
            consumed_oxygen_umol,
            supplied_oxygen_umol,
        )?;
        let actual_air_mass_fg = self
            .weights
            .mass_fg(&used_air.inventory.elements(layout).map_err(Inventory)?)
            .map_err(Inventory)?;
        let actual_air_kg_s = (actual_air_mass_fg as f64 / 1.0e18) / seconds;
        // The exact N2 apportionment can differ from the continuous air ratio
        // by one native grain. The blower admits the actually selected stock.
        if actual_air_kg_s > effective.air_blower_max_kg_s {
            return Err(AirCapacity {
                actual_kg_s: actual_air_kg_s,
                maximum_kg_s: effective.air_blower_max_kg_s,
            });
        }
        let mut run = self.finish_run(
            layout,
            inputs,
            model,
            used_air,
            unused_air,
            receipts,
            duration_ns,
            supplied_oxygen_umol,
            air_oxygen_mass_fraction,
            actual_air_mass_fg,
            actual_air_kg_s,
            steam_mass_fg,
            steam_kg_s,
        )?;
        let (air, most) = (actual_air_kg_s, effective.air_blower_max_kg_s);
        let blower = LimitUse::at_most("air-blower", "air of the blower (kg/s)", air, most);
        run.output.limits.push(blower);
        Ok(run)
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_run(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        model: FccStepOutput,
        used_air: ProcessStream,
        unused_air: ProcessStream,
        receipts: Vec<forl_balance::ApportionmentReceipt>,
        duration_ns: i128,
        supplied_oxygen_umol: i128,
        air_oxygen_mass_fraction: f64,
        actual_air_mass_fg: i128,
        actual_air_kg_s: f64,
        steam_mass_fg: i128,
        steam_kg_s: f64,
    ) -> Result<FccKernelRun, FccKernelError> {
        use FccKernelError::*;
        let op = self.operation;
        let s = self.species;
        let reference = self.spec.card.reference();
        let f = model.flue_gas;
        let retained = model.hydrocarbon_products;
        let extents: Vec<_> = [
            f.co2,
            f.co / 2,
            f.h2o / 2,
            f.so2,
            f.n2_from_coke,
            retained.c,
            retained.h,
            retained.s,
            retained.n,
        ]
        .into_iter()
        .enumerate()
        .map(|(ix, amount)| {
            Ok((
                ix as u32,
                ReactionExtent(i64::try_from(amount).map_err(|_| Overflow)?),
            ))
        })
        .collect::<Result<_, FccKernelError>>()?;
        let reaction_feed =
            StreamInventory::mix(layout, &[inputs[0].inventory.clone(), used_air.inventory])
                .map_err(Inventory)?;
        let reacted = self
            .reactions
            .apply_to_stream(layout, &reaction_feed, &extents)
            .map_err(Reaction)?;
        let hydrocarbon = StreamInventory::new(
            layout,
            reacted
                .rows()
                .iter()
                .filter(|(ix, _)| **ix == s.hydrocarbon_products)
                .map(|(&ix, &amount)| (ix, amount)),
            [],
        )
        .map_err(Inventory)?;
        let hydrocarbon = StreamInventory::mix(layout, &[hydrocarbon, inputs[2].inventory.clone()])
            .map_err(Inventory)?;
        let flue = StreamInventory::new(
            layout,
            reacted
                .rows()
                .iter()
                .filter(|(ix, _)| **ix != s.feed && **ix != s.hydrocarbon_products)
                .map(|(&ix, &amount)| (ix, amount)),
            [],
        )
        .map_err(Inventory)?;
        let mut outlets = Vec::with_capacity(3);
        for (inventory, temperature, pressure) in [
            (hydrocarbon, op.rot_k, op.product_pressure_pa),
            (flue, model.regen_temp_k, op.flue_pressure_pa),
        ] {
            let enthalpy = self
                .caloric
                .evaluate(
                    layout,
                    &inventory,
                    self.weights,
                    temperature,
                    pressure,
                    CaloricPhase::Vapor,
                )
                .map_err(Caloric)?
                .enthalpy;
            outlets.push(ProcessStream {
                inventory,
                enthalpy,
            });
        }
        outlets.push(unused_air);
        let sum_energy = |streams: &[ProcessStream]| -> Result<i128, FccKernelError> {
            streams.iter().try_fold(0i128, |sum, stream| {
                sum.checked_add(i128::from(
                    stream.flow_enthalpy_on(reference).map_err(Reference)?,
                ))
                .ok_or(Overflow)
            })
        };
        let duty = sum_energy(&outlets)?
            .checked_sub(sum_energy(inputs)?)
            .ok_or(Overflow)?;
        let duty_j = i64::try_from(duty).map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(duty_j, op.heat_duty_j).map_err(|allowed_j| DutyOutsideRange {
                required_j: duty_j,
                allowed_j,
            })?;
        let seconds = duration_ns as f64 / 1_000_000_000.0;
        let model_cooling = (self.model.regen_heat_loss_kw + op.cat_cooler_kw) * seconds * 1_000.0;
        let rounded = model_cooling.ceil();
        if !rounded.is_finite() || rounded < 0.0 || rounded >= u64::MAX as f64 {
            return Err(Overflow);
        }
        let model_cooling_j = rounded as u64;
        let caloric_correction_j = duty
            .checked_add(i128::from(model_cooling_j))
            .ok_or(Overflow)?;
        let caloric_correction_limit_j = duration_ns
            .checked_mul(i128::from(op.caloric_correction_limit_w))
            .ok_or(Overflow)?
            / 1_000_000_000;
        if caloric_correction_j.abs() > caloric_correction_limit_j {
            return Err(CaloricCorrectionLimit {
                correction_j: caloric_correction_j,
                maximum_abs_j: caloric_correction_limit_j,
            });
        }
        let utilities = UnitUtilityDemand {
            heating_j: u64::try_from(caloric_correction_j.max(0)).map_err(|_| Overflow)?,
            cooling_j: model_cooling_j
                .checked_add(u64::try_from((-caloric_correction_j).max(0)).map_err(|_| Overflow)?)
                .ok_or(Overflow)?,
            ..UnitUtilityDemand::default()
        };
        let consumed_oxygen_umol = model.flue_gas.air_o2_in;
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = duty_j;
        output.limits.extend(used);
        // The coke's law and the stream's heats are two models. So far they may differ.
        output.limits.push(LimitUse::new(
            Origin::ModelAssumption,
            "caloric-correction",
            "heat between two models (J)",
            caloric_correction_j.abs() as f64,
            [0.0, caloric_correction_limit_j as f64],
        ));
        output.reaction_extents = extents;
        output.apportionment_receipts = receipts;
        Ok(FccKernelRun {
            output,
            utilities,
            model,
            supplied_oxygen_umol,
            consumed_oxygen_umol,
            air_oxygen_mass_fraction,
            actual_air_mass_fg,
            actual_air_kg_s,
            steam_mass_fg,
            steam_kg_s,
            model_cooling_j,
            model_cooling_roundoff_j: model_cooling - rounded,
            caloric_correction_j,
            caloric_correction_limit_j,
        })
    }

    fn split_air(
        &self,
        layout: &ComponentLayout,
        air: &ProcessStream,
        used: i128,
        total: i128,
    ) -> Result<
        (
            ProcessStream,
            ProcessStream,
            Vec<forl_balance::ApportionmentReceipt>,
        ),
        FccKernelError,
    > {
        use FccKernelError::*;
        let recipients = [used, total - used]
            .into_iter()
            .enumerate()
            .map(|(ix, weight)| {
                Ok(RecipientWeight {
                    component: ComponentIx(ix as u32),
                    weight: u64::try_from(weight).map_err(|_| Overflow)?,
                })
            })
            .collect::<Result<Vec<_>, FccKernelError>>()?;
        let mut material = air
            .inventory
            .split(&IntegerApportioner, &recipients)
            .map_err(|error| Network(NetworkKernelError::Split(error)))?;
        let reference = self.spec.card.reference();
        let total_j = air.flow_enthalpy_on(reference).map_err(Reference)?;
        let mut key = Encoder::new();
        key.field(&self.spec.card.unit_card().encode());
        key.field(air.inventory.digest().as_bytes());
        key.field(&used.to_le_bytes());
        key.field(&total.to_le_bytes());
        let energy = IntegerApportioner
            .apportion(
                Digest32::of("forl.network.fcc-air-energy.v1", &key.into_bytes()),
                i128::from(total_j),
                &recipients,
            )
            .map_err(|error| Network(NetworkKernelError::Apportionment(error)))?;
        let shares = energy
            .amounts
            .iter()
            .map(|value| i64::try_from(*value).map_err(|_| Overflow))
            .collect::<Result<Vec<_>, _>>()?;
        let mut enthalpies = air
            .enthalpy
            .partition(&shares)
            .map_err(|error| Network(NetworkKernelError::EnthalpyPartition(error)))?;
        material.receipts.push(energy.receipt);
        let used = ProcessStream {
            inventory: material.children.remove(0).1,
            enthalpy: enthalpies.remove(0),
        };
        let unused = ProcessStream {
            inventory: material.children.remove(0).1,
            enthalpy: enthalpies.remove(0),
        };
        check_flow_inlets(layout, &[used.clone(), unused.clone()], reference).map_err(Network)?;
        Ok((used, unused, material.receipts))
    }
}

impl UnitKernel for FccKernel<'_> {
    type Error = FccKernelError;
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        _layout: &ComponentLayout,
        _inputs: &[ProcessStream],
        _opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        Err(FccKernelError::MissingInterval)
    }
    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_interval_with_report(start, end, layout, inputs, opening)
            .map(|run| run.output)
    }
    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_interval_with_report(start, end, layout, inputs, opening)
            .map(|run| KernelEvaluation {
                output: run.output,
                utilities: run.utilities,
            })
    }
    fn molecular_model<'b>(&'b self, output: &'b KernelOutput) -> MolecularModel<'b> {
        MolecularModel::AttributedReactions {
            card: &self.reactions,
            extents: &output.reaction_extents,
        }
    }
}

fn species_nmol(
    inventory: &StreamInventory,
    component: ComponentIx,
) -> Result<i128, FccKernelError> {
    match inventory.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(1_000 * i128::from(*umol) + i128::from(*carry_nmol))
        }
        _ => Err(FccKernelError::InvalidSpecies(component)),
    }
}

fn reaction_card(
    layout: &ComponentLayout,
    card: UnitCardRef,
    s: FccSpecies,
) -> Result<AttributedReactionCard, AttributedReactionError> {
    use ReactionCoordinate::Species;
    let atom = |component, atomic_number| ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    };
    let mut coordinates: Vec<_> = [
        s.oxygen,
        s.nitrogen,
        s.water,
        s.carbon_dioxide,
        s.carbon_monoxide,
        s.sulfur_dioxide,
    ]
    .into_iter()
    .map(Species)
    .chain(
        [s.feed, s.hydrocarbon_products]
            .into_iter()
            .flat_map(|component| [6u8, 1, 16, 7].into_iter().map(move |z| atom(component, z))),
    )
    .collect();
    coordinates.sort();
    let mut entries = vec![
        vec![
            (atom(s.feed, 6), -1),
            (Species(s.oxygen), -1),
            (Species(s.carbon_dioxide), 1),
        ],
        vec![
            (atom(s.feed, 6), -2),
            (Species(s.oxygen), -1),
            (Species(s.carbon_monoxide), 2),
        ],
        vec![
            (atom(s.feed, 1), -4),
            (Species(s.oxygen), -1),
            (Species(s.water), 2),
        ],
        vec![
            (atom(s.feed, 16), -1),
            (Species(s.oxygen), -1),
            (Species(s.sulfur_dioxide), 1),
        ],
        vec![(atom(s.feed, 7), -2), (Species(s.nitrogen), 1)],
    ];
    for z in [6, 1, 16, 7] {
        entries.push(vec![
            (atom(s.feed, z), -1),
            (atom(s.hydrocarbon_products, z), 1),
        ]);
    }
    let reactions = entries
        .into_iter()
        .enumerate()
        .map(|(index, terms)| {
            let mut coefficients = vec![0; coordinates.len()];
            for (coordinate, value) in terms {
                coefficients[coordinates
                    .binary_search(&coordinate)
                    .expect("constructed coordinate")] = value;
            }
            ReactionColumn {
                index: index as u32,
                coefficients: coefficients.into_boxed_slice(),
            }
        })
        .collect();
    AttributedReactionCard::admit_in_layout(card, layout, coordinates, reactions)
}

fn encode_model(model: &FccL1Card, out: &mut Encoder) {
    let k = model.kinetics;
    for value in [k.frequency_per_s, k.activation_j_mol, k.heat_kj_kg].as_flattened() {
        out.field(&value.to_bits().to_le_bytes());
    }
    for value in [
        k.activity,
        k.coke,
        model.cp_cat_kj_kg_k,
        model.cp_coke_kj_kg_k,
        model.cp_steam_kj_kg_k,
        model.cp_oil_liquid_kj_kg_k,
        model.cp_oil_vapor_kj_kg_k,
        model.oil_vaporization_k,
        model.oil_vaporization_kj_kg,
        model.coke_h_mass_frac,
        model.regen_heat_loss_kw,
        model.rot_min_k,
        model.rot_max_k,
        model.t_rg_min_k,
        model.t_rg_max_k,
        model.air_blower_max_kg_s,
        model.max_cat_to_oil,
        model.heat_balance_tol_rel,
    ] {
        out.field(&value.to_bits().to_le_bytes());
    }
    out.field(&[match model.mode {
        RegeneratorMode::FullBurn { .. } => 0,
        RegeneratorMode::PartialBurn { .. } => 1,
    }]);
    out.field(&model.mode.co_to_co2_ratio().to_bits().to_le_bytes());
    out.field(&model.mode.excess_o2_frac().to_bits().to_le_bytes());
}
