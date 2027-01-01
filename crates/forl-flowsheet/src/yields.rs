//! What a unit makes of an oil, told as a vector of yields (plan §13.4, §17.2; BD-119). Level 0.
//!
//! A vector says how many kilograms of each product 100 kg of oil give, how much hydrogen an oil among them holds, and how they share the rest of the feed's
//! sulfur, nitrogen and metals. Each yield is a straight line in what the vector was measured with. It is one plant's, and on any feed the weights that it
//! tells do not add up to the last atom. So the atoms decide:
//!
//! 1. **Molecules first.** A gas by its yield, hydrogen sulfide and ammonia by the part of the feed's sulfur or nitrogen that is taken out.
//! 2. **The oils share what is left** of carbon, sulfur, nitrogen, oxygen and the metals, by the weights that the vector tells.
//! 3. **Hydrogen.** Each oil gets what it should hold beside its carbon. A stream of hydrogen gives what is missing or takes what is over, within the bounds
//!    of the card ([`Hydrogen`]). Without such a stream the oils share what there is.
//!
//! Where the second stream is air, the oxygen of the molecules comes out of it and not out of the oil ([`Oxygen`]).
//!
//! [`Made::off`] tells how far the weights came out from the vector's. A card says how much of that it bears, and an oil that is further from the one it was
//! measured with is refused (106). No molecule and no coke takes up a difference.

use crate::coker::kernel::{ELEMENTS, UMOL, extents, grams, reactions, whole};
use forl_balance::attributed_reaction::AttributedReactionCard;
use forl_balance::{ApportionmentError, ApportionmentReceipt, ModelWeights};
use forl_unitops::l0::{L0ConversionError, L0Credit, L0Mode, L0Variable, delta_base};
use forl_unitops::network::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use forl_unitops::network::limits::LimitUse;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Digest32, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, InventoryError, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung,
    StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use std::collections::BTreeMap;

/// Parts in which a share is counted. numbers: exact
const PARTS: u64 = 1 << 40;

/// What a product is, and what its line in the vector counts.
#[derive(Clone, Debug, PartialEq)]
pub enum Holds {
    /// Molecules of the component's formula. Its line: kilograms from 100 kg of oil.
    Molecules,
    /// Molecules that take an element out of the oil, one atom each. Its line: how much of the feed's goes, in 100. 2 is sulfur and 3 nitrogen.
    Takes(usize),
    /// An oil or a solid. Its line: kilograms from 100 kg of oil.
    Oil {
        /// wt%.
        hydrogen: f64,
        /// How much of the feed's sulfur, nitrogen, oxygen, nickel and vanadium a kilogram of it gets, beside a kilogram of the other oils.
        beside: [f64; 5],
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub name: String,
    pub component: ComponentIx,
    pub holds: Holds,
}

/// The stream that closes the hydrogen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hydrogen {
    pub component: ComponentIx,
    /// Kilograms of it that 100 kg of oil take up, at least and at most. Below zero the unit makes hydrogen.
    pub takes: [f64; 2],
}

/// The stream that brings oxygen, which is air. All oxygen in the vector's molecules comes from it, and the oils keep what the feed held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oxygen {
    pub component: ComponentIx,
    /// Kilograms of it that 100 kg of oil use up, at least and at most.
    pub takes: [f64; 2],
}

/// A card's own numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct YieldVector {
    pub variables: BTreeMap<String, L0Variable>,
    /// A line for each of `products`, by its place.
    pub modes: BTreeMap<String, L0Mode>,
    pub products: Vec<Product>,
    pub hydrogen: Option<Hydrogen>,
    pub oxygen: Option<Oxygen>,
    /// No product may come out further from what the vector tells, in kilograms from 100 kg of oil.
    pub closes_within: f64,
}

/// How the unit runs.
#[derive(Clone, Debug, PartialEq)]
pub struct YieldOperation {
    pub mode: String,
    pub inputs: BTreeMap<String, f64>,
    /// All products leave with this temperature and pressure.
    pub kelvin: f64,
    pub pascal: f64,
}

#[derive(Debug, PartialEq)]
pub enum YieldError {
    /// The card contradicts itself or the layout.
    Card(&'static str),
    /// The line of this product gives less than nothing, or more than there is.
    Yield {
        product: String,
        told: f64,
    },
    /// The oil is none for this vector: a product is this far from what it tells, in kilograms from 100 kg of oil.
    Off {
        product: String,
        by: f64,
        allowed: f64,
    },
    Line(L0ConversionError),
    Share(ApportionmentError),
    Model(ModelError),
}

impl YieldError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Card(_) => None,
            Self::Yield { .. } | Self::Off { .. } => Some(106),
            Self::Line(error) => error.refusal_code(),
            Self::Share(_) => Some(ApportionmentError::CODE),
            Self::Model(error) => error.refusal_code(),
        }
    }
}

plain_error!(YieldError, ModelError => Model);

macro_rules! of_the_model {
    ($($deeper:ty),*) => {
        $(impl From<$deeper> for YieldError {
            fn from(error: $deeper) -> Self {
                Self::Model(error.into())
            }
        })*
    };
}

of_the_model!(
    CaloricError,
    EnergyReferenceMismatch,
    InventoryError,
    NetworkKernelError
);

/// One product of a run, in kilograms from 100 kg of oil.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub name: String,
    /// What the vector says. For a molecule that takes an element out, what follows from the feed's.
    pub told: f64,
    pub made: f64,
}

impl Made {
    pub fn off(&self) -> f64 {
        self.made - self.told
    }
}

#[derive(Debug)]
pub struct YieldRun {
    /// All gas, with the hydrogen that was left, and then each oil.
    pub output: KernelOutput,
    pub made: Vec<Made>,
    /// Kilograms of hydrogen gas that 100 kg of oil took up.
    pub hydrogen: f64,
    /// Kilograms of oxygen gas that 100 kg of oil used up.
    pub oxygen: f64,
    /// A planner and the truth read the same vector, so nobody earns anything for knowing this unit better.
    pub credit: L0Credit,
}

pub struct YieldKernel<'a> {
    spec: KernelSpec,
    vector: YieldVector,
    operation: YieldOperation,
    /// The value of each product's line.
    lines: Vec<f64>,
    reactions: AttributedReactionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

fn bytes(vector: &YieldVector, operation: &YieldOperation) -> Vec<u8> {
    let mut all = Encoder::new();
    let mut number = |x: f64| all.field(&x.to_bits().to_le_bytes());
    number(vector.closes_within);
    number(operation.kelvin);
    number(operation.pascal);
    for x in vector.hydrogen.iter().flat_map(|h| h.takes) {
        number(x);
    }
    let gas = vector.hydrogen.map(|h| h.component.0);
    all.field(format!("{gas:?}").as_bytes());
    all.field(format!("{:?}", vector.oxygen).as_bytes());
    all.field(operation.mode.as_bytes());
    for (name, value) in &operation.inputs {
        all.field(name.as_bytes());
        all.field(&value.to_bits().to_le_bytes());
    }
    // Rust writes a float so that it reads back to the same bits.
    all.field(format!("{:?}", vector.products).as_bytes());
    all.field(format!("{:?}", vector.variables).as_bytes());
    all.field(format!("{:?}", vector.modes).as_bytes());
    all.into_bytes()
}

impl<'a> YieldKernel<'a> {
    /// For streams on `layout` and no other. The first inlet is the oil and the second, if the card takes up hydrogen or oxygen, the gas.
    pub fn new(
        source: &EnergyCard,
        layout: &ComponentLayout,
        vector: YieldVector,
        operation: YieldOperation,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Result<Self, YieldError> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if !(positive(operation.kelvin) && positive(operation.pascal)) {
            return Err(ModelError::InvalidOperation.into());
        }
        if !positive(vector.closes_within) {
            return Err(YieldError::Card("how far it may be off"));
        }
        let oil = |product: &&Product| matches!(product.holds, Holds::Oil { .. });
        let Some(through) = vector.products.iter().rfind(oil) else {
            return Err(YieldError::Card("no oil among the products"));
        };
        let through = through.component;
        for (at, product) in vector.products.iter().enumerate() {
            let twice = |other: &Product| other.component == product.component;
            if vector.products[..at].iter().any(twice) {
                return Err(YieldError::Card("two products of one component"));
            }
            let right = match &product.holds {
                Holds::Molecules => formula(layout, product.component).is_some(),
                Holds::Takes(element) => formula(layout, product.component)
                    .is_some_and(|atoms| matches!(element, 2 | 3) && atoms[*element] == 1),
                Holds::Oil { hydrogen, beside } => {
                    let share = |x: &f64| x.is_finite() && *x >= 0.0;
                    formula(layout, product.component).is_none()
                        && (0.0..100.0).contains(hydrogen)
                        && beside.iter().all(share)
                }
            };
            if !right {
                return Err(YieldError::Card("a product that its component is not"));
            }
        }
        if let Some(Hydrogen { component, takes }) = vector.hydrogen {
            if formula(layout, component) != Some([0, 2, 0, 0, 0, 0, 0]) {
                return Err(YieldError::Card("hydrogen that is none"));
            }
            if !(takes.iter().all(|x| x.is_finite()) && takes[0] <= takes[1]) {
                return Err(YieldError::Card("the bounds of the hydrogen"));
            }
        }
        if let Some(Oxygen { component, takes }) = vector.oxygen {
            if formula(layout, component) != Some([0, 0, 0, 0, 2, 0, 0]) {
                return Err(YieldError::Card("oxygen that is none"));
            }
            if !(takes.iter().all(|x| x.is_finite()) && 0.0 <= takes[0] && takes[0] <= takes[1]) {
                return Err(YieldError::Card("the bounds of the oxygen"));
            }
            if vector.hydrogen.is_some() {
                return Err(YieldError::Card("hydrogen and air together"));
            }
        }
        for mode in vector.modes.values() {
            let places = 0..vector.products.len() as u32;
            if !mode.conversions.keys().copied().eq(places) {
                return Err(YieldError::Card("a mode without a line for each product"));
            }
        }
        let mode = vector.modes.get(&operation.mode);
        let unknown = || YieldError::Line(L0ConversionError::UnknownMode(operation.mode.clone()));
        let lines = delta_base(
            &vector.variables,
            mode.ok_or_else(unknown)?,
            &operation.inputs,
        );
        let lines: Vec<f64> = lines.map_err(YieldError::Line)?.into_values().collect();
        for (product, &told) in vector.products.iter().zip(&lines) {
            if !(0.0..=100.0).contains(&told) {
                let product = product.name.clone();
                return Err(YieldError::Yield { product, told });
            }
        }
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            })
            .into());
        }
        let mut parameters = Encoder::new();
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&bytes(&vector, &operation));
        let card = bind_card(
            source,
            "forl.flowsheet.yield-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let gas = vector.oxygen.is_some() || vector.hydrogen.is_some_and(|h| h.takes[1] > 0.0);
        let spec = KernelSpec {
            card,
            rung: Rung::L0,
            inlet_count: 1 + usize::from(gas),
            outlet_count: 1 + vector.products.iter().filter(oil).count(),
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        let reactions = reactions(layout, spec.card.unit_card(), through)?;
        Ok(Self {
            spec,
            vector,
            operation,
            lines,
            reactions,
            weights,
            caloric,
        })
    }

    pub fn operation(&self) -> &YieldOperation {
        &self.operation
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<YieldRun, YieldError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        if layout.digest() != self.reactions.layout_digest() {
            return Err(ModelError::InvalidOperation.into());
        }
        let mut left = whole(layout, &inputs[0].inventory)?;
        let fed = left;
        let grams = grams(self.weights)?;
        let weight = |umol: &[i64; 7]| -> f64 {
            let each = umol.iter().zip(grams);
            each.map(|(&umol, grams)| umol as f64 / UMOL * grams).sum()
        };
        let feed = weight(&fed);
        if feed <= 0.0 {
            return Err(ModelError::InvalidOperation.into());
        }
        let mut shares = Shares {
            card: self.spec.card.unit_card().digest,
            receipts: Vec::new(),
        };

        // Molecules, and what is left behind them.
        let mut gas: BTreeMap<ComponentIx, i64> = BTreeMap::new();
        let mut made = Vec::with_capacity(self.lines.len());
        let products = self.vector.products.iter().zip(&self.lines);
        for (product, &line) in products.clone() {
            let Some(atoms) = formula(layout, product.component) else {
                made.push([line, 0.0]);
                continue;
            };
            let one = weight(&atoms) * UMOL;
            let umol = match product.holds {
                Holds::Takes(element) => shares.split(fed[element], &[100.0 - line, line])?[1],
                _ => (line / 100.0 * feed / one * UMOL).round_ties_even() as i64,
            };
            for (left, atoms) in left.iter_mut().zip(atoms) {
                *left -= atoms * umol;
            }
            let here = umol as f64 / UMOL * one / feed * 100.0;
            let told = match product.holds {
                Holds::Takes(_) => here,
                _ => line,
            };
            made.push([told, here]);
            gas.insert(product.component, umol);
        }
        // Air brings what the molecules hold of oxygen. It comes in pairs, so the oils may get one atom that nobody asked for.
        let mut burned = 0.0;
        if let Some(Oxygen { component, takes }) = self.vector.oxygen {
            let pairs = (fed[4] - left[4] + 1) / 2;
            left[4] += 2 * pairs;
            burned = weight(&[0, 0, 0, 0, 2 * pairs, 0, 0]) / feed * 100.0;
            if !(takes[0]..=takes[1]).contains(&burned) {
                return Err(ModelError::OutsideRange {
                    variable: "oxygen that 100 kg of oil use up, kg",
                    value: burned,
                    supported: takes,
                }
                .into());
            }
            *gas.entry(component).or_default() -= pairs;
        }
        // All but hydrogen, which may still come.
        let short = (0..7).find(|&i| i != 1 && left[i] < 0);
        if let Some(i) = short {
            return Err(ModelError::OutsideRange {
                variable: "what the molecules of a vector leave of an element, µmol",
                value: left[i] as f64,
                supported: [0.0, fed[i] as f64],
            }
            .into());
        }

        let oils = products.clone().enumerate().filter_map(|(at, (p, line))| {
            let Holds::Oil { hydrogen, beside } = p.holds else {
                return None;
            };
            let kg = line / 100.0 * feed;
            Some((at, p.component, kg, hydrogen / 100.0 * kg, beside))
        });
        let oils: Vec<_> = oils.collect();
        let mut held = vec![[0_i64; 7]; oils.len()];
        for i in 2..7 {
            if left[i] > 0 {
                let by: Vec<f64> = oils.iter().map(|oil| oil.2 * oil.4[i - 2]).collect();
                if by.iter().all(|&share| share == 0.0) {
                    return Err(ModelError::OutsideRange {
                        variable: "an element of which the vector does not say where it goes, µmol",
                        value: left[i] as f64,
                        supported: [0.0, 0.0],
                    }
                    .into());
                }
                for (held, umol) in held.iter_mut().zip(shares.split(left[i], &by)?) {
                    held[i] = umol;
                }
            }
        }
        let carbon: Vec<f64> = (oils.iter().zip(&held))
            .map(|(oil, held)| (oil.2 - oil.3 - weight(held)).max(0.0))
            .collect();
        for (held, umol) in held.iter_mut().zip(shares.split(left[0], &carbon)?) {
            held[0] = umol;
        }
        // Beside its carbon each oil holds as much hydrogen as the vector says, whatever the carbon came to.
        let bound = oils.iter().zip(&held).zip(&carbon);
        let bound: Vec<f64> = bound
            .map(|((oil, held), &carbon)| match held[0] {
                0 => 0.0,
                umol => umol as f64 * (oil.3 / grams[1]) / (carbon / grams[0]),
            })
            .collect();
        let mut taken = 0;
        if let Some(Hydrogen { component, takes }) = self.vector.hydrogen {
            for (held, bound) in held.iter_mut().zip(&bound) {
                held[1] = bound.round_ties_even() as i64;
            }
            let mut missing = held.iter().map(|held| held[1]).sum::<i64>() - left[1];
            // Hydrogen comes in pairs.
            if missing % 2 != 0 {
                held.last_mut().expect("an oil among the products")[1] += 1;
                missing += 1;
            }
            taken = missing / 2;
            let value = weight(&[0, missing, 0, 0, 0, 0, 0]) / feed * 100.0;
            if !(takes[0]..=takes[1]).contains(&value) {
                return Err(ModelError::OutsideRange {
                    variable: "hydrogen that 100 kg of oil take up, kg",
                    value,
                    supported: takes,
                }
                .into());
            }
            *gas.entry(component).or_default() -= taken;
        } else {
            for (held, umol) in held.iter_mut().zip(shares.split(left[1], &bound)?) {
                held[1] = umol;
            }
        }
        for (oil, held) in oils.iter().zip(&held) {
            made[oil.0][1] = weight(held) / feed * 100.0;
        }
        let made = products.zip(made).map(|((product, _), [told, made])| Made {
            name: product.name.clone(),
            told,
            made,
        });
        let made: Vec<Made> = made.collect();
        let allowed = self.vector.closes_within;
        if let Some(worst) = made.iter().find(|one| one.off().abs() > allowed) {
            return Err(YieldError::Off {
                product: worst.name.clone(),
                by: worst.off(),
                allowed,
            });
        }

        // The gas that came goes out with the rest, less what was taken up.
        let mut rows: BTreeMap<ComponentIx, MaterialAmount> = BTreeMap::new();
        let mut traces = BTreeMap::new();
        if let [_, came] = inputs {
            rows.clone_from(came.inventory.rows());
            traces.clone_from(came.inventory.traces());
        }
        for (ix, umol) in gas {
            let none = MaterialAmount::Species {
                umol: 0,
                carry_nmol: 0,
            };
            let MaterialAmount::Species { umol: there, .. } = rows.entry(ix).or_insert(none) else {
                return Err(ModelError::UncharacterizedComponent(ix).into());
            };
            let came = *there;
            *there += umol;
            if *there < 0 {
                return Err(ModelError::OutsideRange {
                    variable: "hydrogen or oxygen that came, µmol",
                    value: came as f64,
                    supported: [-umol as f64, f64::INFINITY],
                }
                .into());
            }
        }
        let mut heat = 0_i128;
        for input in inputs {
            heat -= i128::from(input.flow_enthalpy_on(reference)?);
        }
        let gas = StreamInventory::new(layout, rows, traces)?;
        let mut streams = vec![(gas, CaloricPhase::Vapor)];
        for (oil, &bulk_umol) in oils.iter().zip(&held) {
            let amount = MaterialAmount::Attributed {
                bulk_umol,
                ash_ug: 0,
            };
            let oil = StreamInventory::new(layout, [(oil.1, amount)], [])?;
            streams.push((oil, CaloricPhase::Liquid));
        }
        let mut outlets = Vec::with_capacity(streams.len());
        for (inventory, phase) in streams {
            let o = &self.operation;
            let priced = self.caloric.evaluate(
                layout,
                &inventory,
                self.weights,
                o.kelvin,
                o.pascal,
                phase,
            )?;
            let stream = ProcessStream {
                inventory,
                enthalpy: priced.enthalpy,
            };
            heat += i128::from(stream.flow_enthalpy_on(reference)?);
            outlets.push(stream);
        }
        let reaction_extents = extents(&self.reactions, inputs, &outlets);
        let mut output = KernelOutput::transfer(outlets);
        output.reaction_extents = reaction_extents;
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.apportionment_receipts = shares.receipts;
        let hydrogen = weight(&[0, 2 * taken, 0, 0, 0, 0, 0]) / feed * 100.0;
        output.limits = self.limits(&made, hydrogen, burned);
        Ok(YieldRun {
            output,
            made,
            hydrogen,
            oxygen: burned,
            credit: L0Credit::DecisionOnly,
        })
    }

    /// Where the vector was measured, and how far it is from closing.
    fn limits(&self, made: &[Made], hydrogen: f64, oxygen: f64) -> Vec<LimitUse> {
        let vector = &self.vector;
        let off = made
            .iter()
            .fold(0.0_f64, |most, one| most.max(one.off().abs()));
        let mut limits = vec![LimitUse::of_model(
            "off-balance",
            "kilograms by which a product misses its yield, from 100 kg of oil",
            off,
            [0.0, vector.closes_within],
        )];
        limits.extend(vector.hydrogen.map(|gas| {
            LimitUse::of_model(
                "hydrogen-uptake",
                "hydrogen that 100 kg of oil take up, kg",
                hydrogen,
                gas.takes,
            )
        }));
        limits.extend(vector.oxygen.map(|air| {
            LimitUse::of_model(
                "oxygen-uptake",
                "oxygen that 100 kg of oil use up, kg",
                oxygen,
                air.takes,
            )
        }));
        limits
    }
}

/// Atoms in the order of [`ELEMENTS`], for a species that holds no others. `None` for anything else.
fn formula(layout: &ComponentLayout, component: ComponentIx) -> Option<[i64; 7]> {
    let slot = layout.slots().iter().find(|slot| slot.0 == component)?;
    let ComponentKind::DefinedSpecies { atoms, .. } = &slot.1 else {
        return None;
    };
    let mut found = [0; 7];
    for &(z, count) in atoms {
        let place = ELEMENTS.iter().position(|&known| known == usize::from(z))?;
        found[place] = i64::from(count);
    }
    Some(found)
}

/// Splits whole micromoles by a model's weights, and keeps what it takes to check that.
struct Shares {
    card: Digest32,
    receipts: Vec<ApportionmentReceipt>,
}

impl Shares {
    fn split(&mut self, umol: i64, by: &[f64]) -> Result<Vec<i64>, YieldError> {
        let weights = ModelWeights::new(by, PARTS).map_err(YieldError::Share)?;
        let split = weights.apportion(self.card, i128::from(umol));
        let split = split.map_err(YieldError::Share)?;
        self.receipts.push(split.receipt);
        let whole = |&umol: &i128| i64::try_from(umol).expect("a part of an i64");
        Ok(split.amounts.iter().map(whole).collect())
    }
}

impl UnitKernel for YieldKernel<'_> {
    type Error = YieldError;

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

    fn molecular_model<'b>(&'b self, output: &'b KernelOutput) -> MolecularModel<'b> {
        MolecularModel::AttributedReactions {
            card: &self.reactions,
            extents: &output.reaction_extents,
        }
    }
}
