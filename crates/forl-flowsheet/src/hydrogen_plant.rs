//! What stands behind a steam reformer's tubes in a hydrogen plant: the shift beds, and the furnace that burns the purifier's off-gas (RC-33.32).
//!
//! [`ShiftBeds`] brings the gas to a temperature before each bed. In the bed carbon monoxide and steam come to rest with carbon dioxide and
//! hydrogen, and no heat leaves it. Methane and nitrogen pass.
//!
//! [`FurnaceKernel`] burns its gases completely. The tubes get the heat that they took up, and what is left goes up the stack or into steam and
//! walls. [`FurnaceKernel::fill`] says how much natural gas and air that takes. The tubes' heat depends on their feed and their wall and not on
//! the fuel, so the furnace comes after them and adds no recycle.
//!
//! `tests/hydrogen_plant.rs` holds the beds against a design study and the stack against 18 tests at a plant in Detroit.

use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionError, CombustionFuel, CombustionSpecies,
    CombustionTarget,
};
use forl_unitops::heater::flue::{AIR_OXYGEN, FlueError, FlueGas, Fuel};
use forl_unitops::network::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use forl_unitops::network::gas::{GasData, GasError};
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::published::reactors::{Atoms, ReactorModel, ReactorOutlet};
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, InventoryError, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung,
    StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use forl_unitops::smr::REACTIONS;

/// Halvings of an interval until a float has no digits left.
const HALVES: usize = 60; // numbers: solver
/// Where a bed's outlet is looked for, K.
const OUTLET_K: [f64; 2] = [300.0, 1_500.0]; // numbers: solver

/// Methane, carbon monoxide, carbon dioxide, hydrogen, water and nitrogen, kmol/h.
pub type Gas = [f64; 6];
const NAMES: [&str; 6] = ["CH4", "CO", "CO2", "H2", "H2O", "N2"];

fn steam(gas: &Gas) -> LimitUse {
    let [_, monoxide, _, _, water, _] = gas;
    LimitUse::new(
        Origin::Physical,
        "steam-to-monoxide",
        "steam_to_monoxide",
        water / monoxide,
        [1.0, f64::INFINITY],
    )
}

/// Adiabatic beds in a row, with a cooler or a heater before each. The heat of the unit is that of all these.
#[derive(Clone, Debug)]
pub struct ShiftBeds {
    pub gas: GasData,
    /// Of the gas to each bed.
    pub inlets_k: Vec<f64>,
    pub pascal: f64,
}

impl ShiftBeds {
    /// The gas behind each bed and its temperature.
    pub fn beds(&self, feed: Gas) -> Result<Vec<(Gas, f64)>, ModelError> {
        let mut gas = feed;
        let beds = self.inlets_k.iter().map(|&inlet_k| {
            let left = self.settle(gas, inlet_k)?;
            gas = left.0;
            Ok(left)
        });
        beds.collect()
    }

    fn heat(&self, gas: &Gas, kelvin: f64) -> Result<f64, GasError> {
        let present = NAMES.into_iter().zip(*gas).filter(|part| part.1 > 0.0);
        self.gas.enthalpy_j(kelvin, &present.collect::<Vec<_>>())
    }

    /// One bed. The warmer its outlet, the less shifts and the more heat the gas holds, so there is one outlet with the heat of the inlet.
    fn settle(&self, gas: Gas, inlet_k: f64) -> Result<(Gas, f64), ModelError> {
        let [methane, monoxide, dioxide, hydrogen, water, nitrogen] = gas;
        // A molecule of carbon monoxide takes one of steam. numbers: exact
        if water < monoxide {
            return Err(steam(&gas).refusal());
        }
        let came = self.heat(&gas, inlet_k)?;
        let rest = |kelvin: f64| -> Result<Gas, GasError> {
            let constant = self.gas.constant(kelvin, &REACTIONS[1])?;
            let [mut low, mut high] = [-dioxide.min(hydrogen), monoxide];
            for _ in 0..HALVES {
                let x = f64::midpoint(low, high);
                if (dioxide + x) * (hydrogen + x) < constant * (monoxide - x) * (water - x) {
                    low = x;
                } else {
                    high = x;
                }
            }
            let x = f64::midpoint(low, high);
            Ok([
                methane,
                monoxide - x,
                dioxide + x,
                hydrogen + x,
                water - x,
                nitrogen,
            ])
        };
        let [mut low, mut high] = OUTLET_K;
        for _ in 0..HALVES {
            let middle = f64::midpoint(low, high);
            if self.heat(&rest(middle)?, middle)? < came {
                low = middle;
            } else {
                high = middle;
            }
        }
        if low == OUTLET_K[0] || high == OUTLET_K[1] {
            return Err(ModelError::NoConvergence);
        }
        let kelvin = f64::midpoint(low, high);
        Ok((rest(kelvin)?, kelvin))
    }
}

impl ReactorModel for ShiftBeds {
    fn rung(&self) -> Rung {
        Rung::L1
    }

    fn species(&self) -> Vec<Atoms> {
        vec![
            vec![(1, 4), (6, 1)],
            vec![(6, 1), (8, 1)],
            vec![(6, 1), (8, 2)],
            vec![(1, 2)],
            vec![(1, 2), (8, 1)],
            vec![(7, 2)],
        ]
    }

    fn identity_bytes(&self) -> Vec<u8> {
        let mut record = Encoder::new();
        record.field(b"forl.shift-beds.v1");
        record.field(&self.pascal.to_bits().to_le_bytes());
        for &kelvin in &self.inlets_k {
            // The gas data speak through what the beds take from them.
            let known = [
                Ok(kelvin),
                self.gas.log_k(kelvin, &REACTIONS[1]),
                self.gas.enthalpy_j(kelvin, &NAMES.map(|name| (name, 1.0))), // numbers: exact
            ];
            for number in known.into_iter().flatten() {
                record.field(&number.to_bits().to_le_bytes());
            }
        }
        record.into_bytes()
    }

    fn run(&self, kmol_h: &[f64]) -> Result<ReactorOutlet, ModelError> {
        let feed = kmol_h
            .try_into()
            .map_err(|_| ModelError::InvalidOperation)?;
        let beds = self.beds(feed)?;
        let &(gas, kelvin) = beds.last().ok_or(ModelError::InvalidOperation)?;
        // Nothing shifts without monoxide, and then no steam is missing.
        let fed = [&feed].into_iter().chain(beds.iter().map(|bed| &bed.0));
        let fed = fed.take(beds.len()).filter(|gas| gas[1] > 0.0);
        let nearest = fed.map(steam).min_by(|a, b| a.room().total_cmp(&b.room()));
        Ok(ReactorOutlet {
            kmol_h: gas.to_vec(),
            kelvin,
            pascal: self.pascal,
            limits: nearest.into_iter().collect(),
        })
    }
}

/// Where the net heat of a fuel is counted, K.
const NET_K: f64 = 300.0; // numbers: exact (the gas data begin here)
/// Of the furnace and its stack, Pa.
pub const STACK_PA: f64 = 101_325.0; // numbers: exact (one atmosphere)

/// How the furnace is run for one interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FurnaceOperation {
    /// What the tubes took up.
    pub tubes_j: u64,
    /// The tubes' share of the net heat fired.
    pub tubes_share: f64,
    /// Share of oxygen in the dry flue gas.
    pub oxygen: f64,
    /// Moles of water that come with a mole of dry air.
    pub damp: f64,
    pub stack_k: f64,
}

#[derive(Debug, PartialEq)]
pub enum FurnaceError {
    InvalidOperation,
    /// The layout lacks one of the gases of a fire, or the natural gas does not burn.
    MissingSpecies,
    /// The gases that must burn bring more heat than the tubes ask for. Something else must take them.
    TooMuchGas {
        brought_j: f64,
        wanted_j: f64,
    },
    TooLittleAir,
    /// The fire leaves the tubes less than they took up.
    TooLittleHeat {
        released_j: i128,
        tubes_j: u64,
    },
    Overflow,
    Flue(FlueError),
    Combustion(CombustionError),
    Caloric(CaloricError),
    Inventory(InventoryError),
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
}

impl FurnaceError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::MissingSpecies | Self::TooMuchGas { .. } | Self::TooLittleAir => Some(106),
            Self::TooLittleHeat { .. } => Some(111),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Flue(error) => error.refusal_code(),
            Self::Combustion(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Inventory(_) => None,
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::Network(error) => error.refusal_code(),
        }
    }
}

plain_error!(
    FurnaceError,
    FlueError => Flue,
    CombustionError => Combustion,
    CaloricError => Caloric,
    InventoryError => Inventory,
    EnergyReferenceMismatch => Reference,
    NetworkKernelError => Network,
);

/// Where the heat of one interval went.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FurnaceReport {
    /// What the gases lost between their inlets and the stack.
    pub released_j: u64,
    pub tubes_j: u64,
    pub steam_and_walls_j: u64,
}

#[derive(Debug)]
pub struct FurnaceRun {
    pub output: KernelOutput,
    pub report: FurnaceReport,
}

/// Inlets: the gases that must burn, then natural gas, then air. The outlet is the flue gas in the stack.
pub struct FurnaceKernel<'a> {
    spec: KernelSpec,
    combustion: CombustionCard,
    species: CombustionSpecies,
    nitrogen: ComponentIx,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: FurnaceOperation,
}

impl<'a> FurnaceKernel<'a> {
    /// Every gas of carbon and hydrogen, hydrogen, carbon monoxide and hydrogen sulfide in the layout may burn. `gases` counts the inlets
    /// before the natural gas.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        gases: usize,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: FurnaceOperation,
    ) -> Result<Self, FurnaceError> {
        let o = operation;
        let share = o.tubes_share > 0.0 && o.tubes_share <= 1.0; // numbers: exact
        let damp = o.damp.is_finite() && o.damp >= 0.0;
        let stack = o.stack_k.is_finite() && o.stack_k > 0.0;
        if !(share && damp && stack) || o.tubes_j == 0 || i64::try_from(o.tubes_j).is_err() {
            return Err(FurnaceError::InvalidOperation);
        }
        if source.reference() != caloric.reference() {
            return Err(FurnaceError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&o.tubes_j.to_le_bytes());
        for number in [o.tubes_share, o.oxygen, o.damp, o.stack_k] {
            parameters.field(&number.to_bits().to_le_bytes());
        }
        let card = bind_card(
            &source,
            "forl.flowsheet.furnace-card.provisional.v1",
            &parameters.into_bytes(),
        )?;

        let [
            mut oxygen,
            mut water,
            mut dioxide,
            mut sulfurous,
            mut nitrogen,
        ] = [None; 5];
        let mut fuels = Vec::new();
        for (ix, kind) in layout.slots() {
            let ComponentKind::DefinedSpecies { species, atoms, .. } = kind else {
                continue;
            };
            let component = *ix;
            match **atoms {
                [(8, 2)] => oxygen = Some(component),
                [(1, 2), (8, 1)] => water = Some(component),
                [(6, 1), (8, 2)] => dioxide = Some(component),
                [(8, 2), (16, 1)] => sulfurous = Some(component),
                [(7, 2)] => nitrogen = Some(component),
                [(1, 2)] => fuels.push(CombustionFuel::Hydrogen(component)),
                [(6, 1), (8, 1)] => fuels.push(CombustionFuel::CarbonMonoxide(component)),
                [(1, 2), (16, 1)] => fuels.push(CombustionFuel::HydrogenSulfide(component)),
                [(1, hydrogen), (6, carbon)] => fuels.push(CombustionFuel::Hydrocarbon {
                    component,
                    species: species.clone(),
                    carbon,
                    hydrogen,
                }),
                _ => {}
            }
        }
        let missing = FurnaceError::MissingSpecies;
        let (Some(oxygen), Some(water), Some(carbon_dioxide), Some(sulfur_dioxide), Some(nitrogen)) =
            (oxygen, water, dioxide, sulfurous, nitrogen)
        else {
            return Err(missing);
        };
        let species = CombustionSpecies {
            oxygen,
            water,
            carbon_dioxide,
            sulfur_dioxide,
        };
        let targets = fuels.iter().map(|fuel| CombustionTarget {
            fuel: fuel.component(),
            numerator: 1,
            denominator: 1,
        });
        let targets = targets.collect();
        let combustion = CombustionCard::new(
            card.unit_card().clone(),
            layout,
            species,
            fuels,
            [nitrogen],
            targets,
            CombustionDomain {
                temperature_k: [o.stack_k; 2],
                maximum_feed_nmol: None,
            },
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: gases + 2,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            combustion,
            species,
            nitrogen,
            weights,
            caloric,
            operation,
        })
    }

    /// Moles of atoms.
    fn atoms(layout: &ComponentLayout, gas: &StreamInventory) -> Result<Fuel, FurnaceError> {
        let atoms = gas.elements(layout)?.atoms_nmol;
        let of = |z: usize| atoms[z] as f64 / 1e9; // numbers: exact
        Ok(Fuel {
            carbon: of(6),
            hydrogen: of(1),
            sulfur: of(16),
            oxygen: of(8),
            nitrogen: of(7),
        })
    }

    fn moles(
        layout: &ComponentLayout,
        parts: &[(ComponentIx, f64)],
    ) -> Result<StreamInventory, FurnaceError> {
        let mut rows = Vec::with_capacity(parts.len());
        for &(ix, mol) in parts {
            let umol = (mol * 1e6).round_ties_even(); // numbers: exact
            // Beyond 2^53 a float no longer counts micromoles. numbers: exact
            if !umol.is_finite() || umol.abs() > 9e15 {
                return Err(FurnaceError::Overflow);
            }
            let amount = MaterialAmount::Species {
                umol: umol as i64,
                carry_nmol: 0,
            };
            rows.push((ix, amount));
        }
        Ok(StreamInventory::new(layout, rows, [])?)
    }

    fn joules(&self, layout: &ComponentLayout, gas: &StreamInventory) -> Result<f64, FurnaceError> {
        let vapor = CaloricPhase::Vapor;
        let found = self
            .caloric
            .evaluate(layout, gas, self.weights, NET_K, STACK_PA, vapor)?;
        Ok(found.unrounded_j)
    }

    /// What this gas gives when it burns completely and all water stays vapor, J.
    pub fn net_heat(
        &self,
        layout: &ComponentLayout,
        gas: &StreamInventory,
    ) -> Result<f64, FurnaceError> {
        let Fuel {
            carbon: c,
            hydrogen: h,
            sulfur: s,
            oxygen: o,
            nitrogen: n,
        } = Self::atoms(layout, gas)?;
        let of = &self.species;
        // numbers: exact
        let needed = [(of.oxygen, c + h / 4.0 + s - o / 2.0)];
        let burned = [
            (of.carbon_dioxide, c),
            (of.water, h / 2.0),
            (of.sulfur_dioxide, s),
            (self.nitrogen, n / 2.0),
        ];
        let [needed, burned] = [Self::moles(layout, &needed)?, Self::moles(layout, &burned)?];
        Ok(self.joules(layout, gas)? + self.joules(layout, &needed)?
            - self.joules(layout, &burned)?)
    }

    /// The natural gas that the tubes' heat asks for beside `gases`, and the air for all of it. Of `natural_gas` only the composition counts.
    pub fn fill(
        &self,
        layout: &ComponentLayout,
        gases: &[&StreamInventory],
        natural_gas: &StreamInventory,
    ) -> Result<[StreamInventory; 2], FurnaceError> {
        let o = self.operation;
        let wanted_j = o.tubes_j as f64 / o.tubes_share;
        let mut brought_j = 0.0;
        for gas in gases {
            brought_j += self.net_heat(layout, gas)?;
        }
        if brought_j > wanted_j {
            return Err(FurnaceError::TooMuchGas {
                brought_j,
                wanted_j,
            });
        }
        let times = (wanted_j - brought_j) / self.net_heat(layout, natural_gas)?;
        if !times.is_finite() || times < 0.0 {
            return Err(FurnaceError::MissingSpecies);
        }
        let mut parts = Vec::new();
        for (&ix, amount) in natural_gas.rows() {
            let &MaterialAmount::Species { umol, .. } = amount else {
                return Err(FurnaceError::MissingSpecies);
            };
            parts.push((ix, umol as f64 / 1e6 * times)); // numbers: exact
        }
        let natural_gas = Self::moles(layout, &parts)?;
        let mut all: Vec<_> = gases.iter().map(|&gas| gas.clone()).collect();
        all.push(natural_gas.clone());
        let burning = Self::atoms(layout, &StreamInventory::mix(layout, &all)?)?;
        let dry = FlueGas::new(&burning, o.oxygen)?.air;
        let air = [
            (self.species.oxygen, dry * AIR_OXYGEN),
            (self.nitrogen, dry * (1.0 - AIR_OXYGEN)),
            (self.species.water, dry * o.damp),
        ];
        Ok([natural_gas, Self::moles(layout, &air)?])
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<FurnaceRun, FurnaceError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let o = self.operation;
        let gases: Vec<_> = inputs.iter().map(|gas| gas.inventory.clone()).collect();
        let burning = StreamInventory::mix(layout, &gases)?;
        let burned = self.combustion.run(layout, &burning, o.stack_k)?;
        if burned.report.oxygen_limited {
            return Err(FurnaceError::TooLittleAir);
        }
        let flue = burned.effluent;
        let vapor = CaloricPhase::Vapor;
        let enthalpy = self
            .caloric
            .evaluate(layout, &flue, self.weights, o.stack_k, STACK_PA, vapor)?
            .enthalpy;
        let mut released_j = -i128::from(enthalpy.flow_enthalpy_on(reference)?);
        for gas in inputs {
            released_j += i128::from(gas.flow_enthalpy_on(reference)?);
        }
        let left = released_j - i128::from(o.tubes_j);
        let steam_and_walls_j = u64::try_from(left).map_err(|_| FurnaceError::TooLittleHeat {
            released_j,
            tubes_j: o.tubes_j,
        })?;
        let heat = i64::try_from(released_j).map_err(|_| FurnaceError::Overflow)?;
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: flue,
            enthalpy,
        }]);
        output.heat_into_unit_j = -heat;
        output.reaction_extents = burned.extents;
        output.limits = vec![LimitUse::new(
            Origin::Physical,
            "heat-fired",
            "heat that a fire gives (J)",
            released_j as f64,
            [o.tubes_j as f64, f64::INFINITY],
        )];
        Ok(FurnaceRun {
            output,
            report: FurnaceReport {
                released_j: heat as u64,
                tubes_j: o.tubes_j,
                steam_and_walls_j,
            },
        })
    }
}

impl UnitKernel for FurnaceKernel<'_> {
    type Error = FurnaceError;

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
            matrix: self.combustion.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
