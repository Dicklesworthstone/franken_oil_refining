//! Operating screens on the actual stripped water and final exhaust (§18.6–7).
//!
//! Water limits refer to whole NH3 and H2S per mass of solution. Stack limits
//! are integrated molecular masses per charge. Excess air cannot dilute them.
//! These are optional process constraints, without averaging, environmental
//! credits, legal classifications, or any implicit choice of limit.

use super::{BILLION, CampaignSetupError, HydroprocessingCampaign, allowance, downstream};
use crate::Port;
use crate::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, InventoryError,
    StreamInventory,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StrippedWaterLimits {
    pub ammonia_ppbw: u32,
    pub hydrogen_sulfide_ppbw: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StrippedWaterSample {
    pub solution_fg: i128,
    pub ammonia_fg: i128,
    pub hydrogen_sulfide_fg: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StackLimits {
    pub ammonia_fg: i128,
    pub hydrogen_sulfide_fg: i128,
    pub sulfur_dioxide_fg: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StackSample {
    pub ammonia_fg: i128,
    pub hydrogen_sulfide_fg: i128,
    pub sulfur_dioxide_fg: i128,
}

#[derive(Debug, Eq, PartialEq)]
pub enum OutletError {
    InvalidLimit,
    MissingSpecies(&'static str),
    WrongFormula(ComponentIx),
    UnsupportedComponent(ComponentIx),
    TraceInventory,
    MissingWater,
    Inventory(InventoryError),
}

const NH3: &[(u8, u16)] = &[(1, 3), (7, 1)];
const H2S: &[(u8, u16)] = &[(1, 2), (16, 1)];
const H2O: &[(u8, u16)] = &[(1, 2), (8, 1)];
const SO2: &[(u8, u16)] = &[(8, 2), (16, 1)];

// The layout may contain multiple slots of the same species (e.g. distinct
// standard states). Validate the formula and sum *all* active slots rather
// than letting a second slot bypass a limit.
fn require(
    layout: &ComponentLayout,
    name: &'static str,
    formula: &[(u8, u16)],
) -> Result<(), OutletError> {
    for (ix, kind) in layout.slots() {
        if let ComponentKind::DefinedSpecies { species, atoms, .. } = kind
            && species.as_str() == name
        {
            // ComponentLayout enforces one formula per token.
            return if atoms.as_ref() == formula {
                Ok(())
            } else {
                Err(OutletError::WrongFormula(*ix))
            };
        }
    }
    Err(OutletError::MissingSpecies(name))
}

#[derive(Default)]
struct Masses {
    ammonia: i128,
    sulfide: i128,
    dioxide: i128,
    water: i128,
    total: i128,
}

fn measure_outlet(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    stream: &StreamInventory,
    exhaust: bool,
) -> Result<Masses, OutletError> {
    use OutletError::*;
    if !stream.traces().is_empty() {
        return Err(TraceInventory);
    }
    let elements = stream.elements(layout).map_err(Inventory)?;
    let mut masses = Masses {
        total: weights.mass_fg(&elements).map_err(Inventory)?,
        ..Masses::default()
    };
    // Each sum below is bounded by the checked total. No ppm rounding,
    // and signed carries are included in the molecular masses.
    for &ix in stream.rows().keys() {
        let row = layout
            .bind_species(ix)
            .map_err(|_| UnsupportedComponent(ix))?;
        let mass = stream.cut_mass_fg(layout, weights, ix).map_err(Inventory)?;
        match row.species.as_str() {
            "NH3" => masses.ammonia += mass,
            "H2S" => masses.sulfide += mass,
            "H2O" if row.atoms.as_ref() == H2O => masses.water += mass,
            "SO2" if exhaust => masses.dioxide += mass,
            "O2" if exhaust && row.atoms.as_ref() == [(8, 2)] => {}
            "N2" if exhaust && row.atoms.as_ref() == [(7, 2)] => {}
            _ => return Err(UnsupportedComponent(ix)),
        }
    }
    Ok(masses)
}

impl StrippedWaterLimits {
    fn validate(self, layout: &ComponentLayout) -> Result<(), OutletError> {
        if i128::from(self.ammonia_ppbw.max(self.hydrogen_sulfide_ppbw)) > BILLION {
            return Err(OutletError::InvalidLimit);
        }
        require(layout, "NH3", NH3)?;
        require(layout, "H2S", H2S)?;
        require(layout, "H2O", H2O)
    }

    /// This characterization admits H2O, NH3 and H2S only. Unrelated
    /// components may not dilute the calculated water concentration.
    pub fn measure(
        self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        stream: &StreamInventory,
    ) -> Result<StrippedWaterSample, OutletError> {
        self.validate(layout)?;
        let m = measure_outlet(layout, weights, stream, false)?;
        if m.water == 0 {
            return Err(OutletError::MissingWater);
        }
        Ok(StrippedWaterSample {
            solution_fg: m.total,
            ammonia_fg: m.ammonia,
            hydrogen_sulfide_fg: m.sulfide,
        })
    }

    pub fn accepts(self, sample: &StrippedWaterSample) -> bool {
        i128::from(self.ammonia_ppbw.max(self.hydrogen_sulfide_ppbw)) <= BILLION
            && sample.solution_fg > 0
            && sample.ammonia_fg >= 0
            && sample.hydrogen_sulfide_fg >= 0
            && sample.ammonia_fg < sample.solution_fg - sample.hydrogen_sulfide_fg
            && sample.ammonia_fg <= allowance(sample.solution_fg, self.ammonia_ppbw)
            && sample.hydrogen_sulfide_fg
                <= allowance(sample.solution_fg, self.hydrogen_sulfide_ppbw)
    }
}

impl StackLimits {
    fn validate(self, layout: &ComponentLayout) -> Result<(), OutletError> {
        if self
            .ammonia_fg
            .min(self.hydrogen_sulfide_fg)
            .min(self.sulfur_dioxide_fg)
            < 0
        {
            return Err(OutletError::InvalidLimit);
        }
        require(layout, "NH3", NH3)?;
        require(layout, "H2S", H2S)?;
        require(layout, "SO2", SO2)
    }

    /// Final stack in a wet Claus train with dry O2/N2 air. Any molecular
    /// carrier outside this characterized roster requires a different model.
    pub fn measure(
        self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        stream: &StreamInventory,
    ) -> Result<StackSample, OutletError> {
        self.validate(layout)?;
        let m = measure_outlet(layout, weights, stream, true)?;
        Ok(StackSample {
            ammonia_fg: m.ammonia,
            hydrogen_sulfide_fg: m.sulfide,
            sulfur_dioxide_fg: m.dioxide,
        })
    }

    pub fn accepts(self, sample: &StackSample) -> bool {
        (0..=self.ammonia_fg).contains(&sample.ammonia_fg)
            && (0..=self.hydrogen_sulfide_fg).contains(&sample.hydrogen_sulfide_fg)
            && (0..=self.sulfur_dioxide_fg).contains(&sample.sulfur_dioxide_fg)
    }
}

impl HydroprocessingCampaign {
    fn check_product(
        &self,
        port: &Port,
        layout: &ComponentLayout,
    ) -> Result<(), CampaignSetupError> {
        if self.sequence.steps() != 0
            || layout.digest() != self.sequence.layout_digest()
            || !self.graph.product_ports().contains(port)
            || !downstream(&self.graph, &self.reactor, &port.unit)
            || *port == self.oil
            || self.water.as_ref().is_some_and(|(p, _)| p == port)
            || self.stack.as_ref().is_some_and(|(p, _)| p == port)
        {
            return Err(CampaignSetupError::InvalidOutlet);
        }
        Ok(())
    }

    /// Bind the SWS liquid port (outlet 0 of the two-inlet, two-outlet
    /// stripper). Outlet 1 has the same species but is wet overhead.
    pub fn with_stripped_water_limits(
        mut self,
        port: Port,
        layout: &ComponentLayout,
        limits: StrippedWaterLimits,
    ) -> Result<Self, CampaignSetupError> {
        self.check_product(&port, layout)?;
        let spec = &self.graph.units()[&port.unit].spec;
        if self.water.is_some()
            || port.index != 0
            || (
                spec.inlet_count,
                spec.outlet_count,
                spec.holdup_count,
                spec.sink_count,
            ) != (2, 2, 0, 0)
        {
            return Err(CampaignSetupError::InvalidOutlet);
        }
        limits
            .validate(layout)
            .map_err(CampaignSetupError::Outlet)?;
        self.water = Some((port, limits));
        Ok(self)
    }

    /// Bind the terminal incinerator outlet. Internal tail gas cannot be used as a stack.
    pub fn with_stack_limits(
        mut self,
        port: Port,
        layout: &ComponentLayout,
        limits: StackLimits,
    ) -> Result<Self, CampaignSetupError> {
        self.check_product(&port, layout)?;
        let spec = &self.graph.units()[&port.unit].spec;
        if self.stack.is_some()
            || port.index != 0
            || (
                spec.inlet_count,
                spec.outlet_count,
                spec.holdup_count,
                spec.sink_count,
            ) != (1, 1, 0, 0)
        {
            return Err(CampaignSetupError::InvalidOutlet);
        }
        limits
            .validate(layout)
            .map_err(CampaignSetupError::Outlet)?;
        self.stack = Some((port, limits));
        Ok(self)
    }

    pub(super) fn encode_outlet_limits(&self, decision: &mut Encoder) {
        if let Some((port, limits)) = &self.water {
            decision.field(b"stripped-water-ppbw");
            port.encode_into(decision);
            decision.field(&limits.ammonia_ppbw.to_le_bytes());
            decision.field(&limits.hydrogen_sulfide_ppbw.to_le_bytes());
        }
        if let Some((port, limits)) = &self.stack {
            decision.field(b"stack-fg");
            port.encode_into(decision);
            for limit in [
                limits.ammonia_fg,
                limits.hydrogen_sulfide_fg,
                limits.sulfur_dioxide_fg,
            ] {
                decision.field(&limit.to_le_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::{DependencyRef, Digest32, MaterialAmount, ReferenceKind, SpeciesToken};

    #[test]
    fn stack_limits_count_all_slots_and_cannot_be_diluted_by_excess_air() {
        let state = ReferenceKind::parse("synthetic").unwrap();
        let digest = Digest32::of("forl.stack.test", b"v1");
        let slots = [
            ("NH3", NH3),
            ("H2S", H2S),
            ("SO2", SO2),
            ("H2S", H2S),
            ("N2", &[(7, 2)][..]),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (token, formula))| {
            (
                ComponentIx(i as u32),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse(token).unwrap(),
                    standard_state: state.clone(),
                    atoms: formula.into(),
                },
            )
        })
        .collect();
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: state,
                digest,
            },
            slots,
        )
        .unwrap();
        let weights = AtomicWeights::new(
            digest,
            &[
                (1, 1_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let exact = StackLimits {
            ammonia_fg: 17_000_000 * 999,
            hydrogen_sulfide_fg: 34_000_000 * 1_501,
            sulfur_dioxide_fg: 64_000_000 * 1_000,
        };
        for nitrogen in [0, 10_000_000_000_i64] {
            let rows = [(1, -1), (1, 0), (1, 0), (0, 501), (nitrogen, 0)]
                .into_iter()
                .enumerate()
                .map(|(i, (umol, carry_nmol))| {
                    (
                        ComponentIx(i as u32),
                        MaterialAmount::Species { umol, carry_nmol },
                    )
                });
            let gas = StreamInventory::new(&layout, rows, []).unwrap();
            let sample = exact.measure(&layout, &weights, &gas).unwrap();
            assert!(exact.accepts(&sample));
            for tighter in [
                StackLimits {
                    ammonia_fg: exact.ammonia_fg - 1,
                    ..exact
                },
                StackLimits {
                    hydrogen_sulfide_fg: exact.hydrogen_sulfide_fg - 1,
                    ..exact
                },
                StackLimits {
                    sulfur_dioxide_fg: exact.sulfur_dioxide_fg - 1,
                    ..exact
                },
            ] {
                assert!(!tighter.accepts(&sample));
            }
            let invalid = StackLimits {
                ammonia_fg: -1,
                ..exact
            };
            assert_eq!(
                invalid.measure(&layout, &weights, &gas),
                Err(OutletError::InvalidLimit)
            );
        }
    }
}
