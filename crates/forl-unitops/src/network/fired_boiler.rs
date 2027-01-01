//! Actual-fuel steam generation with explicit unused feedwater and flue outlets.
//!
//! The supplied caloric package characterizes liquid feedwater and delivered
//! vapor on one plant datum. This is a bounded boiler service, not an IF97,
//! saturation-equilibrium, boiler-drum, blowdown or hydraulic model. Generating
//! steam transfers existing water and pays its actual enthalpy increase from
//! real fuel/air combustion. No heating-value metadata becomes extra energy.

use super::limits::LimitUse;
use super::{
    ApportionmentReceipt, AtomicWeights, ComponentIx, ComponentLayout, Digest32, Encoder,
    EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung,
    StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::combustion::{CombustionCard, CombustionError, CombustionProducts};
use crate::network::fired_heater::HeatRecoveryFraction;
use forl_balance::IntegerApportioner;
use forl_basis::{ExactApportioner, LayoutError, RecipientWeight};
use forl_stream::SplitError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiredBoilerOperation {
    pub water_component: ComponentIx,
    pub feedwater_temperature_k: f64,
    pub steam_temperature_k: f64,
    pub steam_pressure_pa: f64,
    pub combustion_temperature_k: f64,
    pub flue_temperature_k: f64,
    pub flue_pressure_pa: f64,
    /// Interval amounts, never rates. Every bound applies to the actual draw.
    pub requested_steam_nmol: u64,
    pub maximum_steam_nmol: u64,
    pub maximum_feedwater_nmol: u64,
    pub maximum_absorbed_heat_j: u64,
    pub maximum_rejected_heat_j: u64,
    /// Useful fraction of actual fuel/air-to-flue release, not an HHV efficiency.
    pub recovery: HeatRecoveryFraction,
    /// The bounded monotone search selects a fraction on this exact grid.
    pub split_denominator: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiredBoilerReport {
    pub requested_steam_nmol: u64,
    pub generated_steam_nmol: u64,
    pub unserved_steam_nmol: u64,
    pub unused_feedwater_nmol: u64,
    pub combustion_release_j: u64,
    pub recoverable_heat_j: u64,
    pub absorbed_heat_j: u64,
    pub rejected_heat_j: u64,
    pub selected_parts: u64,
    pub denominator: u64,
    /// Conservative search reservation minus actual duty; it is not consumed
    /// heat. Zero when the largest allowed draw passed its direct exact check.
    pub rounding_reserve_j: u64,
    pub fuel_limited: bool,
    pub water_limited: bool,
    pub capacity_limited: bool,
    pub heat_capacity_limited: bool,
    pub grid_limited: bool,
}

#[derive(Debug)]
pub struct FiredBoilerRun {
    pub output: KernelOutput,
    pub combustion: CombustionProducts,
    pub report: FiredBoilerReport,
}

#[derive(Debug, PartialEq)]
pub enum FiredBoilerError {
    InvalidOperation,
    SourceCardMismatch,
    LayoutMismatch,
    WaterBinding(LayoutError),
    WrongWaterSpecies(ComponentIx),
    ImpureWater(ComponentIx),
    WaterTraceInventory,
    FeedwaterCapacity {
        actual_nmol: u64,
        maximum_nmol: u64,
    },
    FeedwaterEnthalpyMismatch {
        actual_j: i64,
        expected_j: i64,
    },
    FlueStateRequiresHeat {
        required_j: i128,
    },
    InvalidGenerationDuty {
        actual_j: i128,
    },
    /// A final actual caloric evaluation exceeded the conservative search
    /// reservation. Refuse rather than exceeding the physical heat supply.
    CaloricResolution {
        actual_j: u64,
        reserved_j: u64,
    },
    RejectedHeatLimit {
        actual_j: u64,
        maximum_j: u64,
    },
    Overflow,
    Network(NetworkKernelError),
    Reference(EnergyReferenceMismatch),
    Combustion(CombustionError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl FiredBoilerError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardMismatch => Some(902),
            Self::LayoutMismatch
            | Self::WrongWaterSpecies(_)
            | Self::ImpureWater(_)
            | Self::WaterTraceInventory => Some(106),
            Self::WaterBinding(error) => error.refusal_code().or(Some(902)),
            Self::FeedwaterCapacity { .. }
            | Self::FlueStateRequiresHeat { .. }
            | Self::RejectedHeatLimit { .. } => Some(111),
            Self::FeedwaterEnthalpyMismatch { .. } | Self::InvalidGenerationDuty { .. } => {
                Some(103)
            }
            Self::CaloricResolution { .. } => Some(107),
            Self::Overflow | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Combustion(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        if self.refusal_code() == Some(924) {
            return Some(EnergyReferenceMismatch::SUBCASE);
        }
        match self {
            Self::WaterBinding(error) => error.subcase(),
            Self::Network(error) => error.subcase(),
            Self::Combustion(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::WaterBinding(_) => "forl-basis",
            Self::Network(error) => error.raised_by(),
            Self::Reference(_) => "forl-stream",
            Self::Combustion(error) => error.raised_by(),
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for FiredBoilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for FiredBoilerError {}

/// Inlets: feedwater, fuel, air. Outlets: steam, unused feedwater, flue.
pub struct FiredBoilerKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    reactor: CombustionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: FiredBoilerOperation,
}

struct Draw {
    steam: ProcessStream,
    unused: ProcessStream,
    amount_nmol: u64,
    duty_j: u64,
    receipts: Vec<ApportionmentReceipt>,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn water_amount(inventory: &StreamInventory, water: ComponentIx) -> Result<u64, FiredBoilerError> {
    if !inventory.traces().is_empty() {
        return Err(FiredBoilerError::WaterTraceInventory);
    }
    let mut amount = 0;
    for (&component, row) in inventory.rows() {
        if component != water {
            return Err(FiredBoilerError::ImpureWater(component));
        }
        let MaterialAmount::Species { umol, carry_nmol } = *row else {
            return Err(FiredBoilerError::ImpureWater(component));
        };
        amount = u64::try_from(i128::from(umol) * 1000 + i128::from(carry_nmol))
            .map_err(|_| FiredBoilerError::Overflow)?;
    }
    Ok(amount)
}

impl<'a> FiredBoilerKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: CombustionCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: FiredBoilerOperation,
    ) -> Result<Self, FiredBoilerError> {
        use FiredBoilerError::*;
        let op = operation;
        if ![
            op.feedwater_temperature_k,
            op.steam_temperature_k,
            op.steam_pressure_pa,
            op.combustion_temperature_k,
            op.flue_temperature_k,
            op.flue_pressure_pa,
        ]
        .into_iter()
        .all(positive)
            || op.split_denominator == 0
            || op.recovery.denominator == 0
            || op.recovery.numerator > op.recovery.denominator
            || op.maximum_absorbed_heat_j > i64::MAX as u64
            || op.maximum_rejected_heat_j > i64::MAX as u64
        {
            return Err(InvalidOperation);
        }
        if source.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        if reactor.layout_digest() != layout.digest() {
            return Err(LayoutMismatch);
        }
        let water = layout
            .bind_species(op.water_component)
            .map_err(WaterBinding)?;
        if water.species.as_str() != "H2O"
            || water.atoms.as_ref() != &[(1u8, 2u16), (8u8, 1u16)][..]
            || reactor.species().water != op.water_component
        {
            return Err(WrongWaterSpecies(op.water_component));
        }
        let probe = StreamInventory::new(
            layout,
            [(
                op.water_component,
                MaterialAmount::Species {
                    umol: 1_000_000,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let liquid = caloric
            .evaluate(
                layout,
                &probe,
                weights,
                op.feedwater_temperature_k,
                op.steam_pressure_pa,
                CaloricPhase::Liquid,
            )
            .map_err(Caloric)?;
        let vapor = caloric
            .evaluate(
                layout,
                &probe,
                weights,
                op.steam_temperature_k,
                op.steam_pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?;
        if vapor.unrounded_j <= liquid.unrounded_j {
            return Err(InvalidOperation);
        }

        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&op.water_component.0.to_le_bytes());
        for value in [
            op.feedwater_temperature_k,
            op.steam_temperature_k,
            op.steam_pressure_pa,
            op.combustion_temperature_k,
            op.flue_temperature_k,
            op.flue_pressure_pa,
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in [
            op.requested_steam_nmol,
            op.maximum_steam_nmol,
            op.maximum_feedwater_nmol,
            op.maximum_absorbed_heat_j,
            op.maximum_rejected_heat_j,
            op.split_denominator,
        ] {
            parameters.field(&value.to_le_bytes());
        }
        parameters.field(&op.recovery.numerator.to_le_bytes());
        parameters.field(&op.recovery.denominator.to_le_bytes());
        parameters.field(b"actual-water-grid-monotone-heat-reservation-v1");
        let card = bind_card(
            &source,
            "forl.network.fired-boiler.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Combustion)?;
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
            reactor,
            weights,
            caloric,
            operation: op,
        })
    }

    fn project(
        &self,
        feed: &StreamInventory,
        parts: u64,
    ) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), FiredBoilerError>
    {
        use FiredBoilerError::Network;
        let split = feed
            .split(
                &IntegerApportioner,
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: parts,
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: self.operation.split_denominator - parts,
                    },
                ],
            )
            .map_err(|e| Network(NetworkKernelError::Split(e)))?;
        let [(_, taken), (_, unused)]: [_; 2] = split
            .children
            .try_into()
            .map_err(|_| Network(NetworkKernelError::Split(SplitError::InvalidAllocation)))?;
        Ok((taken, unused, split.receipts))
    }

    fn draw(
        &self,
        layout: &ComponentLayout,
        feed: &ProcessStream,
        available: u64,
        parts: u64,
    ) -> Result<Draw, FiredBoilerError> {
        use FiredBoilerError::*;
        let reference = self.spec.card.reference();
        let (taken, unused, mut receipts) = self.project(&feed.inventory, parts)?;
        let amount_nmol = water_amount(&taken, self.operation.water_component)?;
        // Partition original feed enthalpy by actual physical water, not nominal
        // grid weights. Empty children can never carry nonzero energy.
        let shares = if available == 0 {
            [0, 1]
        } else {
            [amount_nmol, available - amount_nmol]
        };
        let mut column = Encoder::new();
        column.field(&self.spec.card.unit_card().encode());
        column.field(feed.inventory.digest().as_bytes());
        column.field(&parts.to_le_bytes());
        let energy = IntegerApportioner
            .apportion(
                Digest32::of(
                    "forl.fired-boiler.feedwater-enthalpy.v1",
                    &column.into_bytes(),
                ),
                i128::from(feed.flow_enthalpy_on(reference).map_err(Reference)?),
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: shares[0],
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: shares[1],
                    },
                ],
            )
            .map_err(|e| Network(NetworkKernelError::Apportionment(e)))?;
        let amounts = [
            i64::try_from(energy.amounts[0]).map_err(|_| Overflow)?,
            i64::try_from(energy.amounts[1]).map_err(|_| Overflow)?,
        ];
        let enthalpies = feed
            .enthalpy
            .partition(&amounts)
            .map_err(|e| Network(NetworkKernelError::EnthalpyPartition(e)))?;
        receipts.push(energy.receipt);
        let steam = self
            .caloric
            .evaluate(
                layout,
                &taken,
                self.weights,
                self.operation.steam_temperature_k,
                self.operation.steam_pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?
            .enthalpy;
        let duty = i128::from(steam.flow_enthalpy_on(reference).map_err(Reference)?)
            - i128::from(amounts[0]);
        if duty < 0 {
            return Err(InvalidGenerationDuty { actual_j: duty });
        }
        Ok(Draw {
            steam: ProcessStream {
                inventory: taken,
                enthalpy: steam,
            },
            unused: ProcessStream {
                inventory: unused,
                enthalpy: enthalpies[1],
            },
            amount_nmol,
            duty_j: u64::try_from(duty).map_err(|_| Overflow)?,
            receipts,
        })
    }

    // Pure-water state functions are extensive. Integer port rounding and the
    // feedwater energy partition need not make their DIFFERENCE monotone at a
    // one-nmol grain. This checked integer reservation is monotone in the actual
    // apportioned amount: ceil((full-duty + 2 J) * amount / available) + 2 J.
    // The final caloric draw is independently checked against its reservation;
    // unexpected floating resolution refuses instead of spending extra heat.
    fn reservation(full_duty_j: u64, amount: u64, available: u64) -> Result<u64, FiredBoilerError> {
        if amount == 0 {
            return Ok(0);
        }
        let numerator = (u128::from(full_duty_j) + 2)
            .checked_mul(u128::from(amount))
            .ok_or(FiredBoilerError::Overflow)?;
        let value = numerator.div_ceil(u128::from(available)) + 2;
        u64::try_from(value).map_err(|_| FiredBoilerError::Overflow)
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<FiredBoilerRun, FiredBoilerError> {
        use FiredBoilerError::*;
        if layout.digest() != self.layout {
            return Err(LayoutMismatch);
        }
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let op = self.operation;
        let feed = &inputs[0];
        let available = water_amount(&feed.inventory, op.water_component)?;
        if available > op.maximum_feedwater_nmol {
            return Err(FeedwaterCapacity {
                actual_nmol: available,
                maximum_nmol: op.maximum_feedwater_nmol,
            });
        }
        let expected = self
            .caloric
            .evaluate(
                layout,
                &feed.inventory,
                self.weights,
                op.feedwater_temperature_k,
                op.steam_pressure_pa,
                CaloricPhase::Liquid,
            )
            .map_err(Caloric)?
            .enthalpy
            .flow_enthalpy_on(reference)
            .map_err(Reference)?;
        let actual = feed.flow_enthalpy_on(reference).map_err(Reference)?;
        if actual != expected {
            return Err(FeedwaterEnthalpyMismatch {
                actual_j: actual,
                expected_j: expected,
            });
        }

        let mixed = StreamInventory::mix(
            layout,
            &[inputs[1].inventory.clone(), inputs[2].inventory.clone()],
        )
        .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let combustion = self
            .reactor
            .run(layout, &mixed, op.combustion_temperature_k)
            .map_err(Combustion)?;
        let flue = self
            .caloric
            .evaluate(
                layout,
                &combustion.effluent,
                self.weights,
                op.flue_temperature_k,
                op.flue_pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?
            .enthalpy;
        let release = i128::from(inputs[1].flow_enthalpy_on(reference).map_err(Reference)?)
            + i128::from(inputs[2].flow_enthalpy_on(reference).map_err(Reference)?)
            - i128::from(flue.flow_enthalpy_on(reference).map_err(Reference)?);
        if release < 0 {
            return Err(FlueStateRequiresHeat {
                required_j: -release,
            });
        }
        let release = u64::try_from(release).map_err(|_| Overflow)?;
        if release > i64::MAX as u64 {
            return Err(Overflow);
        }
        let recoverable = u64::try_from(
            u128::from(release) * u128::from(op.recovery.numerator)
                / u128::from(op.recovery.denominator),
        )
        .map_err(|_| Overflow)?;
        let heat_budget = recoverable.min(op.maximum_absorbed_heat_j);
        let amount_limit = available
            .min(op.requested_steam_nmol)
            .min(op.maximum_steam_nmol);

        // Two-recipient largest-remainder allocation is monotone in the first
        // recipient's weight, for both whole-umol and signed-carry nmol stock.
        // Always compare actual allocated stock, so coarse grids never violate
        // request or nameplate limits.
        let (mut low, mut high) = (0, op.split_denominator);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            let (taken, _, _) = self.project(&feed.inventory, middle)?;
            if water_amount(&taken, op.water_component)? <= amount_limit {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let maximum_parts = low;
        let desired = self.draw(layout, feed, available, maximum_parts)?;
        let required_j = desired.duty_j;
        let grid_limited = desired.amount_nmol < amount_limit;
        let (selected_parts, draw, reserve) = if amount_limit == 0 || heat_budget == 0 {
            (0, self.draw(layout, feed, available, 0)?, 0)
        } else if desired.duty_j <= heat_budget {
            (maximum_parts, desired, 0)
        } else {
            let full = self.draw(layout, feed, available, op.split_denominator)?;
            let (mut low, mut high) = (0, maximum_parts);
            while low < high {
                let middle = low + (high - low).div_ceil(2);
                let (taken, _, _) = self.project(&feed.inventory, middle)?;
                let amount = water_amount(&taken, op.water_component)?;
                if Self::reservation(full.duty_j, amount, available)? <= heat_budget {
                    low = middle;
                } else {
                    high = middle - 1;
                }
            }
            let draw = self.draw(layout, feed, available, low)?;
            let reserved = Self::reservation(full.duty_j, draw.amount_nmol, available)?;
            if draw.duty_j > reserved {
                return Err(CaloricResolution {
                    actual_j: draw.duty_j,
                    reserved_j: reserved,
                });
            }
            let reserve = reserved - draw.duty_j;
            (low, draw, reserve)
        };
        let rejected = release.checked_sub(draw.duty_j).ok_or(Overflow)?;
        if rejected > op.maximum_rejected_heat_j {
            return Err(RejectedHeatLimit {
                actual_j: rejected,
                maximum_j: op.maximum_rejected_heat_j,
            });
        }
        let report = FiredBoilerReport {
            requested_steam_nmol: op.requested_steam_nmol,
            generated_steam_nmol: draw.amount_nmol,
            unserved_steam_nmol: op.requested_steam_nmol - draw.amount_nmol,
            unused_feedwater_nmol: available - draw.amount_nmol,
            combustion_release_j: release,
            recoverable_heat_j: recoverable,
            absorbed_heat_j: draw.duty_j,
            rejected_heat_j: rejected,
            selected_parts,
            denominator: op.split_denominator,
            rounding_reserve_j: reserve,
            fuel_limited: recoverable < required_j,
            water_limited: available < op.requested_steam_nmol,
            capacity_limited: op.maximum_steam_nmol < op.requested_steam_nmol,
            heat_capacity_limited: op.maximum_absorbed_heat_j < required_j,
            grid_limited,
        };
        let mut output = KernelOutput::transfer(vec![
            draw.steam,
            draw.unused,
            ProcessStream {
                inventory: combustion.effluent.clone(),
                enthalpy: flue,
            },
        ]);
        output.heat_into_unit_j = -(rejected as i64);
        let most = LimitUse::at_most;
        let heat = |joules: u64| joules as f64;
        output.limits = vec![
            most(
                "feedwater",
                "feedwater (nmol)",
                available as f64,
                op.maximum_feedwater_nmol as f64,
            ),
            most(
                "steam",
                "steam (nmol)",
                draw.amount_nmol as f64,
                op.maximum_steam_nmol as f64,
            ),
            most(
                "absorbed-heat",
                "heat into the water (J)",
                heat(draw.duty_j),
                heat(op.maximum_absorbed_heat_j),
            ),
            most(
                "rejected-heat",
                "heat that is lost (J)",
                heat(rejected),
                heat(op.maximum_rejected_heat_j),
            ),
        ];
        output.apportionment_receipts = draw.receipts;
        output.reaction_extents = combustion.extents.clone();
        Ok(FiredBoilerRun {
            output,
            combustion,
            report,
        })
    }
}

impl UnitKernel for FiredBoilerKernel<'_> {
    type Error = FiredBoilerError;
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }
    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::Reactions {
            matrix: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
