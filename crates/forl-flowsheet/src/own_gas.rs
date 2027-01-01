//! A refinery that burns its own gas and makes steam with what its heaters leave (RC-33.70).
//!
//! 1. [`SetAside`] parts a gas from the vapor of oils that have no molecules, because an amine wash knows molecules only.
//! 2. [`burning`] weighs a gas on the network's own ledger: its atoms, and the heat that it gives when all water it makes ends as a liquid.
//! 3. [`portions`] gives each heater what its tubes, its chimney and its walls take, by [`crate::heaters::fire`]. The boilers get the rest.
//! 4. [`FireKernel`] burns a portion on the ledger, atom by atom. Oils without molecules burn too.
//! 5. [`steam_takes`] and [`steam_gives`] turn heat into steam and steam into heat, with FrankenSim's water.
//!
//! The chimneys are those that were measured at the refinery in Detroit, each on its own service or the nearest one. Steam and feed water are those of
//! the refinery in Trecate.
//!
//! What the steam does before it heats stands in [`crate::steam_turbine`].
//!
//! Not in here: tubes and burners, nitrogen oxides, flares, and the heat that a refinery wins back from condensate.

use crate::coker::kernel::{ELEMENTS, extents, reactions};
use crate::heaters::{AIR_K, Fired, HeaterError, Stack, WALLS, fire};
use crate::hydrogen_plant::STACK_PA;
use forl_balance::attributed_reaction::AttributedReactionCard;
use forl_unitops::heater::flue::{AIR_OXYGEN, Fuel};
use forl_unitops::network::caloric::{
    CaloricError, CaloricEvaluation, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::gas::{GasData, GasError};
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::water::{Saturation, Steam, steam_j_kg};
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, MolecularModel, NetworkKernelError,
    ProcessHoldup, ProcessStream, Rung, StreamInventory, UnitKernel, bind_card, check_flow_inlets,
    check_inputs,
};

/// The chimney of the coker's heater in Detroit.
/// numbers: fitted (mean of the runs of August 2020: `stack/coker-2020` in tests/fixtures/plant/figures.tsv)
pub const COKER_STACK: Stack = Stack {
    oxygen: 0.066_5,
    kelvin: 477.455_555_555_555_6,
};
/// The chimney of the heater before the gas oil hydrotreater there.
/// numbers: fitted (mean of the runs of August 2020: `stack/gas-oil-2020`)
pub const HYDROTREATER_STACK: Stack = Stack {
    oxygen: 0.062_5,
    kelvin: 415.65,
};
/// The chimney of the heater that warms the cracker's feed there.
/// numbers: published (the mean that the test of September 2017 prints: `stack/cracker-charge-2017`)
pub const CRACKER_STACK: Stack = Stack {
    oxygen: 0.059,
    kelvin: 508.705_555_555_555_6,
};
/// The chimney of the heater before the naphtha hydrotreater's bed there.
/// numbers: published (the mean that the test of 24 May 2017 prints: `stack/naphtha-charge-2017`)
pub const NAPHTHA_STACK: Stack = Stack {
    oxygen: 0.057,
    kelvin: 741.483_333_333_333_3,
};
/// The chimney of the heater under that unit's stripper.
/// numbers: published (the mean that the test of May 2017 prints: `stack/naphtha-stripper-2017`)
pub const STRIPPER_STACK: Stack = Stack {
    oxygen: 0.044,
    kelvin: 592.594_444_444_444_4,
};
/// The chimney of the boiler there that burns refinery gas.
/// numbers: fitted (mean of what four tests print as theirs: `stack/boiler-2016`, `-2017`, `-2020` and `-2021`)
pub const BOILER_STACK: Stack = Stack {
    oxygen: 0.067_75,
    kelvin: 442.038_888_888_888_9,
};

/// Steam as the boiler behind Trecate's cracker makes it, 38.5 bar above the atmosphere and 370 °C.
/// numbers: published (trecate-2012-technical, page 34)
pub const STEAM_PA: f64 = 3_951_325.0;
/// numbers: published (the same)
pub const STEAM_K: f64 = 643.15;
/// The cracker's flue gas leaves that boiler with this temperature.
/// numbers: published (the same)
pub const COOLED_FLUE_K: f64 = 513.15;
/// Water comes to the boilers with this temperature.
/// numbers: published (trecate-2012-technical, page 85)
pub const FEED_WATER_K: f64 = 398.45;
/// What of the feed water is let out boiling, to keep salt from building up.
/// numbers: published (the same: 0.37 of 77.24 t/h)
pub const LET_OUT: f64 = 0.37 / 77.24;
/// Steam for a reboiler is let down until it condenses this much above the reboiler, K.
/// numbers: invented
pub const WARMER_K: f64 = 15.0;

/// Heat is counted from here, K, because the network's records begin here.
/// numbers: exact
const START_K: f64 = 300.0;
/// Nanomoles in a mole.
/// numbers: exact
const NMOL: f64 = 1e9;
/// Micromoles in a mole.
/// numbers: exact
const UMOL: f64 = 1e6;

/// The layout's names for what a fire takes in and leaves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Smoke {
    pub oxygen: ComponentIx,
    pub nitrogen: ComponentIx,
    pub water: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
    /// An oil without molecules. It keeps the few micromoles of hydrogen, nitrogen and oxygen that make no whole micromole of a gas.
    pub rest: ComponentIx,
}

/// What a gas is to a fire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burning {
    /// Moles of atoms for each joule.
    pub fuel: Fuel,
    /// The gas's gross heat, J.
    pub gross_j: f64,
}

fn amounts(
    layout: &ComponentLayout,
    rows: impl IntoIterator<Item = (ComponentIx, f64)>,
) -> Result<StreamInventory, ModelError> {
    let rows = rows.into_iter().map(|(ix, mol)| {
        let umol = (mol * UMOL).round_ties_even() as i64;
        let carry_nmol = 0;
        (ix, MaterialAmount::Species { umol, carry_nmol })
    });
    Ok(StreamInventory::new(layout, rows.collect::<Vec<_>>(), [])?)
}

/// An oil without molecules has a record as a liquid only.
fn phase(stream: &StreamInventory) -> impl Fn(Option<ComponentIx>) -> CaloricPhase + '_ {
    |ix| match ix.and_then(|ix| stream.rows().get(&ix)) {
        Some(MaterialAmount::Attributed { .. }) => CaloricPhase::Liquid,
        _ => CaloricPhase::Vapor,
    }
}

/// Gas and oxygen come and flue gas and water leave at 300 K, the water as a liquid. The vapor of an oil counts as a liquid, which leaves out what it
/// took to boil it.
pub fn burning(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    smoke: &Smoke,
    gas: &StreamInventory,
) -> Result<Burning, ModelError> {
    let atoms = gas.elements(layout)?.atoms_nmol;
    let [c, h, s, o, n] = [6, 1, 16, 8, 7].map(|z: usize| atoms[z] as f64 / NMOL);
    let needed = c + h / 4.0 + s - o / 2.0; // numbers: exact
    if needed.is_nan() || needed <= 0.0 {
        return Err(ModelError::OutsideRange {
            variable: "oxygen that a gas needs to burn, mol",
            value: needed,
            supported: [f64::MIN_POSITIVE, f64::MAX],
        });
    }
    let joules = |gas: &StreamInventory| -> Result<f64, ModelError> {
        let phase = phase(gas);
        let priced = caloric.evaluate_mixed(layout, gas, weights, START_K, STACK_PA, phase)?;
        Ok(priced.unrounded_j)
    };
    let oxygen = amounts(layout, [(smoke.oxygen, needed)])?;
    let dry = [
        (smoke.carbon_dioxide, c),
        (smoke.sulfur_dioxide, s),
        (smoke.nitrogen, n / 2.0),
    ];
    let water = amounts(layout, [(smoke.water, h / 2.0)])?;
    let liquid = CaloricPhase::Liquid;
    let water = caloric.evaluate(layout, &water, weights, START_K, STACK_PA, liquid)?;
    let gross_j =
        joules(gas)? + joules(&oxygen)? - joules(&amounts(layout, dry)?)? - water.unrounded_j;
    if gross_j.is_nan() || gross_j <= 0.0 {
        return Err(ModelError::InvalidOperation);
    }
    Ok(Burning {
        fuel: Fuel {
            carbon: c / gross_j,
            hydrogen: h / gross_j,
            sulfur: s / gross_j,
            oxygen: o / gross_j,
            nitrogen: n / gross_j,
        },
        gross_j,
    })
}

/// What each heater burns of a gas, in the order of `asks` (heat for the tubes, J, and the chimney), and last the boilers, which take the rest.
pub fn portions(
    data: &GasData,
    gas: &Burning,
    asks: &[(f64, Stack)],
    boilers: Stack,
) -> Result<Vec<Fired>, HeaterError> {
    let mut found = Vec::with_capacity(asks.len() + 1);
    for &(given_j, stack) in asks {
        found.push(fire(data, &gas.fuel, stack, WALLS, AIR_K, given_j)?);
    }
    let asked: f64 = found.iter().map(|one| one.gross_j).sum();
    if asked > gas.gross_j {
        return Err(HeaterError::Stream(ModelError::OutsideRange {
            variable: "heat that the heaters ask of the refinery's own gas, J",
            value: asked,
            supported: [0.0, gas.gross_j],
        }));
    }
    let one = fire(data, &gas.fuel, boilers, WALLS, AIR_K, 1.0)?;
    let given_j = (gas.gross_j - asked) / one.gross_j;
    found.push(fire(data, &gas.fuel, boilers, WALLS, AIR_K, given_j)?);
    Ok(found)
}

/// So many moles of dry air at [`AIR_K`]. Below the start of its records it keeps the heat capacity that it has in their first kelvin, as in [`fire`].
pub fn air(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    smoke: &Smoke,
    mol: f64,
) -> Result<ProcessStream, ModelError> {
    let parts = [
        (smoke.oxygen, mol * AIR_OXYGEN),
        (smoke.nitrogen, mol * (1.0 - AIR_OXYGEN)),
    ];
    let inventory = amounts(layout, parts)?;
    let vapor = CaloricPhase::Vapor;
    let at = |kelvin| caloric.evaluate(layout, &inventory, weights, kelvin, STACK_PA, vapor);
    let [first, next] = [at(START_K)?, at(START_K + 1.0)?];
    let colder = (next.unrounded_j - first.unrounded_j) * (START_K - AIR_K);
    let enthalpy = first
        .enthalpy
        .add_heat(-(colder.round_ties_even() as i64))?;
    Ok(ProcessStream {
        inventory,
        enthalpy,
    })
}

/// Outlets: a gas's molecules as warm as the gas, and its oils with all other heat that it brought. So the heat that boiled the oils stays with them.
pub struct SetAside<'a> {
    spec: KernelSpec,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    kelvin: f64,
    pascal: f64,
}

impl<'a> SetAside<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: &EnergyCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        kelvin: f64,
        pascal: f64,
    ) -> Result<Self, ModelError> {
        if ![kelvin, pascal].iter().all(|v| v.is_finite() && *v > 0.0) {
            return Err(ModelError::InvalidOperation);
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&kelvin.to_bits().to_le_bytes());
        parameters.field(&pascal.to_bits().to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                source,
                "forl.flowsheet.set-aside-card.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            weights,
            caloric,
            kelvin,
            pascal,
        })
    }
}

impl UnitKernel for SetAside<'_> {
    type Error = ModelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let gas = &inputs[0];
        if gas.inventory.traces().values().any(|&n| n != 0) {
            return Err(ModelError::TraceInventory);
        }
        let part = |oils: bool| {
            let rows = gas.inventory.rows().iter();
            let rows =
                rows.filter(|row| matches!(row.1, MaterialAmount::Attributed { .. }) == oils);
            let rows: Vec<_> = rows.map(|(ix, amount)| (*ix, *amount)).collect();
            StreamInventory::new(layout, rows, [])
        };
        let [molecules, oils] = [part(false)?, part(true)?];
        let all = gas.flow_enthalpy_on(reference)?;
        let own = if oils.rows().is_empty() {
            all
        } else {
            let (kelvin, vapor) = (self.kelvin, CaloricPhase::Vapor);
            let priced = self.caloric.evaluate(
                layout,
                &molecules,
                self.weights,
                kelvin,
                self.pascal,
                vapor,
            )?;
            priced.enthalpy.flow_enthalpy_on(reference)?
        };
        let heats = gas
            .enthalpy
            .partition(&[own, all - own])
            .map_err(NetworkKernelError::EnthalpyPartition)?;
        let outlets = [molecules, oils].into_iter().zip(heats);
        let outlets = outlets.map(|(inventory, enthalpy)| ProcessStream {
            inventory,
            enthalpy,
        });
        Ok(KernelOutput::transfer(outlets.collect()))
    }
}

/// A liquid that a sulfur plant keeps out of its chimney.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    /// S8 or water. It needs a record as a liquid.
    pub ix: ComponentIx,
    pub umol: i64,
    pub kelvin: f64,
}

/// Inlets: gas and air. The outlet is the flue gas in the chimney. The heat that leaves the unit is that of the tubes and the walls together.
///
/// A sulfur plant ([`FireKernel::keeping`]) is such a fire too, with two more inlets for its acid gases and one more outlet for each liquid
/// that it keeps.
pub struct FireKernel<'a> {
    spec: KernelSpec,
    smoke: Smoke,
    reactions: AttributedReactionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    stack_k: f64,
    kept: Vec<Kept>,
}

/// What passes a fire unburned: parts of a micromole.
type Beside = Vec<(ComponentIx, MaterialAmount)>;

impl<'a> FireKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        smoke: Smoke,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        stack_k: f64,
    ) -> Result<Self, ModelError> {
        Self::keeping(layout, source, smoke, weights, caloric, stack_k, &[])
    }

    pub fn keeping(
        layout: &ComponentLayout,
        source: EnergyCard,
        smoke: Smoke,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        stack_k: f64,
        kept: &[Kept],
    ) -> Result<Self, ModelError> {
        if !(stack_k.is_finite() && stack_k >= START_K) || kept.iter().any(|one| one.umol < 0) {
            return Err(ModelError::InvalidOperation);
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for ix in [
            smoke.oxygen,
            smoke.nitrogen,
            smoke.water,
            smoke.carbon_dioxide,
            smoke.sulfur_dioxide,
            smoke.rest,
        ] {
            parameters.field(&ix.0.to_le_bytes());
        }
        parameters.field(&stack_k.to_bits().to_le_bytes());
        for Kept { ix, umol, kelvin } in kept {
            parameters.field(&ix.0.to_le_bytes());
            parameters.field(&umol.to_le_bytes());
            parameters.field(&kelvin.to_bits().to_le_bytes());
        }
        let sour = if kept.is_empty() { 0 } else { 2 };
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.flowsheet.own-gas-fire-card.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L1,
            inlet_count: 2 + sour,
            outlet_count: 1 + kept.len(),
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        let reactions = reactions(layout, spec.card.unit_card(), smoke.rest)?;
        Ok(Self {
            spec,
            smoke,
            reactions,
            weights,
            caloric,
            stack_k,
            kept: kept.to_vec(),
        })
    }

    /// Whole micromoles of each element that may burn, and the nanomoles beside them, which pass the fire.
    fn atoms<'s>(
        layout: &ComponentLayout,
        inventories: impl IntoIterator<Item = &'s StreamInventory>,
    ) -> Result<([i64; 7], Beside), ModelError> {
        let (mut found, mut beside) = ([0_i64; 7], Vec::new());
        for inventory in inventories {
            if inventory.traces().values().any(|&n| n != 0) {
                return Err(ModelError::TraceInventory);
            }
            for (&ix, amount) in inventory.rows() {
                match *amount {
                    MaterialAmount::Species { umol, carry_nmol } => {
                        let slot = layout.slots().iter().find(|slot| slot.0 == ix);
                        let Some((_, ComponentKind::DefinedSpecies { atoms, .. })) = slot else {
                            return Err(ModelError::UncharacterizedComponent(ix));
                        };
                        // A carry below nothing needs a whole micromole beside it.
                        let stays = i64::from(carry_nmol < 0);
                        for &(z, many) in atoms.iter() {
                            let place = ELEMENTS.iter().position(|&e| e == usize::from(z));
                            let place = place.ok_or(ModelError::UncharacterizedComponent(ix))?;
                            found[place] += (umol - stays) * i64::from(many);
                        }
                        if carry_nmol != 0 {
                            let umol = stays;
                            beside.push((ix, MaterialAmount::Species { umol, carry_nmol }));
                        }
                    }
                    MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                        // Metals and ash leave no gas.
                        if ash_ug != 0 || bulk_umol[5..] != [0, 0] {
                            return Err(ModelError::UncharacterizedComponent(ix));
                        }
                        for (sum, umol) in found.iter_mut().zip(bulk_umol) {
                            *sum += umol;
                        }
                    }
                }
            }
        }
        Ok((found, beside))
    }

    /// The liquids that stay out of the chimney.
    fn liquids(&self, layout: &ComponentLayout) -> Result<Vec<StreamInventory>, ModelError> {
        let each = self.kept.iter().map(|&Kept { ix, umol, .. }| {
            let carry_nmol = 0;
            let row = (ix, MaterialAmount::Species { umol, carry_nmol });
            Ok(StreamInventory::new(layout, [row], [])?)
        });
        each.collect()
    }

    /// What comes out of the fire, and how near it was to too little air.
    fn flue(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
    ) -> Result<(StreamInventory, LimitUse), ModelError> {
        let (mut burnt, beside) = Self::atoms(layout, inputs.iter().map(|one| &one.inventory))?;
        let (stays, _) = Self::atoms(layout, &self.liquids(layout)?)?;
        for (atoms, stays) in burnt.iter_mut().zip(stays) {
            *atoms -= stays;
        }
        if burnt.iter().any(|&atoms| atoms < 0) {
            return Err(ModelError::InvalidOperation);
        }
        let [c, h, s, n, o, ..] = burnt;
        let water = 2 * (h / 4);
        let left = o - 2 * (c + s) - water;
        if left < 0 {
            return Err(ModelError::OutsideRange {
                variable: "oxygen that a fire leaves, µmol of atoms",
                value: left as f64,
                supported: [0.0, f64::MAX],
            });
        }
        let air = LimitUse::new(
            Origin::Physical,
            "combustion-air",
            "oxygen that comes to a fire, µmol of atoms",
            o as f64,
            [(o - left) as f64, f64::INFINITY],
        );
        let smoke = &self.smoke;
        let species = |ix, umol| {
            let carry_nmol = 0;
            (ix, MaterialAmount::Species { umol, carry_nmol })
        };
        let mut parts = vec![vec![
            species(smoke.carbon_dioxide, c),
            species(smoke.sulfur_dioxide, s),
            species(smoke.water, water),
            species(smoke.nitrogen, n / 2),
            species(smoke.oxygen, left / 2),
        ]];
        let bulk_umol = [0, h % 4, 0, n % 2, left % 2, 0, 0];
        if bulk_umol != [0; 7] {
            let ash_ug = 0;
            let rest = MaterialAmount::Attributed { bulk_umol, ash_ug };
            parts.push(vec![(smoke.rest, rest)]);
        }
        parts.extend(beside.into_iter().map(|row| vec![row]));
        let parts: Result<Vec<_>, _> = parts
            .into_iter()
            .map(|rows| StreamInventory::new(layout, rows, []))
            .collect();
        Ok((StreamInventory::mix(layout, &parts?)?, air))
    }

    /// The flue gas as warm as the chimney. The last atoms, a few micromoles, are booked on an oil, and the oils' lines end below some chimneys. There
    /// their heat is left out, if it is less than a joule. A gas beyond its own record is refused.
    fn priced(
        &self,
        layout: &ComponentLayout,
        flue: &StreamInventory,
    ) -> Result<CaloricEvaluation, ModelError> {
        let at = |of: &StreamInventory, kelvin| {
            let (weights, pascal) = (self.weights, STACK_PA);
            let caloric = self.caloric;
            caloric.evaluate_mixed(layout, of, weights, kelvin, pascal, phase(of))
        };
        match at(flue, self.stack_k) {
            Err(CaloricError::OutsideDomain) => {
                let rows = flue.rows().iter().map(|(ix, amount)| (*ix, *amount));
                let (atoms, gas): (Vec<_>, Vec<_>) =
                    rows.partition(|(ix, _)| *ix == self.smoke.rest);
                let atoms = at(&StreamInventory::new(layout, atoms, [])?, START_K)?;
                if atoms.unrounded_j.abs() >= 1.0 {
                    return Err(CaloricError::OutsideDomain.into());
                }
                Ok(at(&StreamInventory::new(layout, gas, [])?, self.stack_k)?)
            }
            priced => Ok(priced?),
        }
    }
}

impl UnitKernel for FireKernel<'_> {
    type Error = ModelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let (inventory, air) = self.flue(layout, inputs)?;
        let priced = self.priced(layout, &inventory)?;
        let mut outlets = vec![ProcessStream {
            inventory,
            enthalpy: priced.enthalpy,
        }];
        for (inventory, one) in self.liquids(layout)?.into_iter().zip(&self.kept) {
            let (weights, liquid, kelvin) = (self.weights, CaloricPhase::Liquid, one.kelvin);
            let priced =
                (self.caloric).evaluate(layout, &inventory, weights, kelvin, STACK_PA, liquid)?;
            outlets.push(ProcessStream {
                inventory,
                enthalpy: priced.enthalpy,
            });
        }
        let mut heat = 0;
        for stream in &outlets {
            heat += i128::from(stream.flow_enthalpy_on(reference)?);
        }
        for stream in inputs {
            heat -= i128::from(stream.flow_enthalpy_on(reference)?);
        }
        let extents = extents(&self.reactions, inputs, &outlets);
        let mut output = KernelOutput::transfer(outlets);
        output.reaction_extents = extents;
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.limits = vec![air];
        Ok(output)
    }

    fn molecular_model<'b>(&'b self, output: &'b KernelOutput) -> MolecularModel<'b> {
        MolecularModel::AttributedReactions {
            card: &self.reactions,
            extents: &output.reaction_extents,
        }
    }
}

/// J that a boiler gives to the water for each kilogram of steam, with what the water takes along that is let out.
pub fn steam_takes() -> Result<f64, GasError> {
    let feed = Saturation::at_temperature(FEED_WATER_K)?.liquid_j_kg;
    let boiling = Saturation::at_pressure(STEAM_PA)?.liquid_j_kg;
    let let_out = LET_OUT / (1.0 - LET_OUT) * (boiling - feed);
    Ok(steam_j_kg(STEAM_K, STEAM_PA)? - feed + let_out)
}

/// J that a kilogram of a main's steam gives to a reboiler of this temperature: it condenses `warmer_k` above it, behind a valve, and leaves as boiling water.
pub fn steam_gives(steam: &Steam, reboiler_k: f64, warmer_k: f64) -> Result<f64, GasError> {
    let condenses = reboiler_k + warmer_k;
    let supported = [
        reboiler_k.next_up(),
        Saturation::at_pressure(steam.pascal)?.temperature_k,
    ];
    if !(supported[0]..=supported[1]).contains(&condenses) {
        return Err(GasError::OutsideDomain {
            variable: "temperature at which steam condenses in a reboiler, K",
            value: condenses,
            supported,
        });
    }
    Ok(steam.j_kg - Saturation::at_temperature(condenses)?.liquid_j_kg)
}
