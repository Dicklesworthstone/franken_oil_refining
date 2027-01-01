//! The delayed coker as a unit of the network (RC-33.57).
//!
//! [`divide`] says how many kilograms of each element go where. Here they become whole micromoles, and the gas oil is what the other products leave, so
//! nothing gets lost.
//!
//! - **What this cannot see.** The drums fill and empty by turns. The unit speaks of the average hour. Steam in the coil, quench water, recycle and the
//!   fractionator behind the drums are not here.
//! - **Reactions.** Every atom that changes its place goes through the gas oil's account: reaction `i` makes one unit of the `i`th account out of it, and its
//!   extent is what that account gained. So the network replays every step in whole numbers. It lets no ash move from one component to another, so a feed
//!   with ash is refused. Nickel and vanadium are elements here, not ash.
//! - **Heat.** The products leave cooled. The unit takes up what they carry away less what the feed brought, so furnace, drums and coolers are one number. It
//!   is a small difference between large heats of combustion, and nothing has held it against a plant.

use super::{Elements, GASES, Products, divide};
use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_unitops::coker::{
    CokerYieldsWtPct, VOLK_2002_CCR_WT_PCT, VOLK_2002_DRUM_BARG, VOLK_2002_OUTLET_K,
    volk_2002_yields,
};
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::limits::{LimitUse, check_all};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementInventory, Encoder,
    EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, ProcessHoldup, ProcessStream, ReactionExtent, Rung,
    StreamInventory, UnitCardRef, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};

/// Atomic numbers in the order of [`Elements`].
/// numbers: exact
pub(crate) const ELEMENTS: [usize; 7] = [6, 1, 16, 7, 8, 28, 23];
/// Micromoles in a kilomole.
pub(crate) const UMOL: f64 = 1e9; // numbers: exact

/// The network's components that a coker makes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Makes {
    pub coke: ComponentIx,
    pub naphtha: ComponentIx,
    pub gas_oil: ComponentIx,
    /// In the order of [`GASES`].
    pub gases: [ComponentIx; 8],
    pub hydrogen_sulfide: ComponentIx,
}

/// How the coker runs, and what the stream of its feed does not tell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CokerOperation {
    /// Of the feed, wt%.
    pub carbon_residue: f64,
    /// Of the furnace.
    pub outlet_k: f64,
    pub drum_barg: f64,
    /// All products leave with this temperature and pressure.
    pub cooled_k: f64,
    pub pascal: f64,
}

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct CokerRun {
    /// Coke, gas, naphtha, gas oil.
    pub output: KernelOutput,
    pub products: Products,
}

pub struct CokerKernel<'a> {
    spec: KernelSpec,
    makes: Makes,
    operation: CokerOperation,
    yields: CokerYieldsWtPct,
    reactions: AttributedReactionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

/// Where the yields' law was measured.
fn limits(o: &CokerOperation) -> [LimitUse; 3] {
    [
        LimitUse::of_model(
            "carbon-residue",
            "coker feed, wt% of carbon residue",
            o.carbon_residue,
            VOLK_2002_CCR_WT_PCT,
        ),
        LimitUse::of_model(
            "outlet-temperature",
            "coker outlet_k",
            o.outlet_k,
            VOLK_2002_OUTLET_K,
        ),
        LimitUse::of_model(
            "drum-pressure",
            "coker drum_barg",
            o.drum_barg,
            VOLK_2002_DRUM_BARG,
        ),
    ]
}

fn yields(o: &CokerOperation) -> Result<CokerYieldsWtPct, ModelError> {
    check_all(limits(o))?;
    volk_2002_yields(o.carbon_residue, o.outlet_k, o.drum_barg)
        .map_err(|_| ModelError::InvalidOperation)
}

/// The network's gases must have the formulas that a unit counts with: atomic numbers that rise, and atoms.
pub(crate) fn check_formulas(
    layout: &ComponentLayout,
    gases: impl IntoIterator<Item = (ComponentIx, [(u8, u16); 2])>,
) -> Result<(), ModelError> {
    for (ix, formula) in gases {
        let slot = layout.slots().iter().find(|slot| slot.0 == ix);
        let Some((_, ComponentKind::DefinedSpecies { atoms, .. })) = slot else {
            return Err(ModelError::UncharacterizedComponent(ix));
        };
        let held = formula.into_iter().filter(|atom| atom.1 > 0);
        if !held.eq(atoms.iter().copied()) {
            return Err(ModelError::WrongFormula(ix));
        }
    }
    Ok(())
}

fn admission(error: AttributedReactionError) -> ModelError {
    match error {
        AttributedReactionError::UnknownComponent(ix)
        | AttributedReactionError::SpeciesAsAttributed(ix) => {
            ModelError::UncharacterizedComponent(ix)
        }
        _ => ModelError::InvalidOperation,
    }
}

/// One reaction for each account of the layout but those of the oil `through` which all atoms go. What holds other elements than [`ELEMENTS`] has none.
pub fn reactions(
    layout: &ComponentLayout,
    card: &UnitCardRef,
    through: ComponentIx,
) -> Result<AttributedReactionCard, ModelError> {
    let atom = |component, atomic_number| ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    };
    let mut accounts = Vec::new();
    for (ix, kind) in layout.slots() {
        match kind {
            ComponentKind::DefinedSpecies { atoms, .. } => {
                let known = |held: &(u8, u16)| ELEMENTS.contains(&usize::from(held.0));
                if atoms.iter().all(known) {
                    let formula = atoms.iter().map(|&(z, n)| (z, i32::from(n)));
                    accounts.push((ReactionCoordinate::Species(*ix), formula.collect()));
                }
            }
            _ => accounts.extend(ELEMENTS.map(|z| (atom(*ix, z as u8), vec![(z as u8, 1)]))),
        }
    }
    accounts.sort();
    let place = |z| accounts.binary_search_by_key(&atom(through, z), |account| account.0);
    if place(ELEMENTS[0] as u8).is_err() {
        return Err(ModelError::UncharacterizedComponent(through));
    }
    let mut columns = Vec::with_capacity(accounts.len());
    for (index, (account, formula)) in accounts.iter().enumerate() {
        if matches!(account, ReactionCoordinate::AttributedElement { component, .. } if *component == through)
        {
            continue;
        }
        let mut coefficients = vec![0; accounts.len()];
        coefficients[index] = 1;
        for &(z, atoms) in formula {
            let from = place(z).map_err(|_| ModelError::InvalidOperation)?;
            coefficients[from] = -atoms;
        }
        columns.push(ReactionColumn {
            index: index as u32,
            coefficients: coefficients.into_boxed_slice(),
        });
    }
    let accounts = accounts.into_iter().map(|account| account.0).collect();
    AttributedReactionCard::admit_in_layout(card.clone(), layout, accounts, columns)
        .map_err(admission)
}

/// Micromoles that a stream holds in an account.
fn held(stream: &StreamInventory, account: ReactionCoordinate) -> i64 {
    match account {
        ReactionCoordinate::Species(ix) => match stream.rows().get(&ix) {
            Some(MaterialAmount::Species { umol, .. }) => *umol,
            _ => 0,
        },
        ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        } => match stream.rows().get(&component) {
            Some(MaterialAmount::Attributed { bulk_umol, .. }) => {
                let mut each = ELEMENTS.iter().zip(bulk_umol);
                let found = each.find(|(z, _)| **z == usize::from(atomic_number));
                found.map_or(0, |(_, umol)| *umol)
            }
            _ => 0,
        },
    }
}

/// How far each reaction went: what its account gained between the inlets and the outlets.
pub(crate) fn extents(
    card: &AttributedReactionCard,
    inlets: &[ProcessStream],
    outlets: &[ProcessStream],
) -> Vec<(u32, ReactionExtent)> {
    let each = card.reactions().iter().map(|reaction| {
        let account = card.coordinates()[reaction.index as usize];
        let sum = |streams: &[ProcessStream]| -> i64 {
            streams.iter().map(|s| held(&s.inventory, account)).sum()
        };
        (reaction.index, ReactionExtent(sum(outlets) - sum(inlets)))
    });
    each.collect()
}

/// Grams in a mole of each element.
pub(crate) fn grams(weights: &AtomicWeights) -> Result<Elements, ModelError> {
    let mut found = [0.0; 7];
    for (grams, z) in found.iter_mut().zip(ELEMENTS) {
        let mut mole = ElementInventory::default();
        mole.atoms_nmol[z] = 1_000_000_000;
        *grams = weights.mass_fg(&mole)? as f64 / 1e15; // numbers: exact
    }
    Ok(found)
}

/// Whole micromoles of each element in a stream that holds neither traces nor ash nor other elements than [`ELEMENTS`].
pub(crate) fn whole(
    layout: &ComponentLayout,
    stream: &StreamInventory,
) -> Result<[i64; 7], ModelError> {
    if stream.traces().values().any(|&n| n != 0) {
        return Err(ModelError::TraceInventory);
    }
    for (&ix, amount) in stream.rows() {
        let beside = match *amount {
            MaterialAmount::Species { carry_nmol, .. } => i64::from(carry_nmol),
            MaterialAmount::Attributed { ash_ug, .. } => ash_ug,
        };
        if beside != 0 {
            return Err(ModelError::UncharacterizedComponent(ix));
        }
    }
    let mut fed = stream.elements(layout)?;
    let mut found = [0_i64; 7];
    for (umol, z) in found.iter_mut().zip(ELEMENTS) {
        let count = std::mem::take(&mut fed.atoms_nmol[z]) / 1000;
        *umol = i64::try_from(count).map_err(|_| ModelError::Overflow)?;
    }
    if fed.atoms_nmol.iter().any(|&nmol| nmol != 0) {
        return Err(ModelError::InvalidOperation);
    }
    Ok(found)
}

impl<'a> CokerKernel<'a> {
    /// For streams on `layout` and no other.
    pub fn new(
        source: &EnergyCard,
        layout: &ComponentLayout,
        makes: Makes,
        operation: CokerOperation,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Result<Self, ModelError> {
        let o = &operation;
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if !(positive(o.cooled_k) && positive(o.pascal)) {
            return Err(ModelError::InvalidOperation);
        }
        let yields = yields(o)?;
        let gases = GASES.iter().map(|gas| [(1, gas.hydrogen), (6, gas.carbon)]);
        let gases = makes.gases.into_iter().zip(gases);
        check_formulas(
            layout,
            gases.chain([(makes.hydrogen_sulfide, [(1, 2), (16, 1)])]),
        )?;
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        let oils = [makes.coke, makes.naphtha, makes.gas_oil];
        for component in oils
            .iter()
            .chain(&makes.gases)
            .chain([&makes.hydrogen_sulfide])
        {
            parameters.field(&component.0.to_le_bytes());
        }
        for number in [
            o.carbon_residue,
            o.outlet_k,
            o.drum_barg,
            o.cooled_k,
            o.pascal,
        ] {
            parameters.field(&number.to_bits().to_le_bytes());
        }
        let card = bind_card(
            source,
            "forl.flowsheet.coker-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 4,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        let reactions = reactions(layout, spec.card.unit_card(), makes.gas_oil)?;
        Ok(Self {
            spec,
            makes,
            operation,
            yields,
            reactions,
            weights,
            caloric,
        })
    }

    pub fn operation(&self) -> &CokerOperation {
        &self.operation
    }

    pub fn yields(&self) -> &CokerYieldsWtPct {
        &self.yields
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<CokerRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let [feed] = inputs else {
            return Err(ModelError::InvalidOperation);
        };
        if layout.digest() != self.reactions.layout_digest() {
            return Err(ModelError::InvalidOperation);
        }
        // What boils far below a residue counts by its elements too. The law's lowest carbon residue keeps feeds away that hold much of it.
        let mut left = whole(layout, &feed.inventory)?;
        let grams = grams(self.weights)?;
        let kilograms = std::array::from_fn(|i| left[i] as f64 / UMOL * grams[i]);
        let products = divide(kilograms, &self.yields, grams)?;

        let counts = |kilograms: &Elements| -> [i64; 7] {
            std::array::from_fn(|i| (kilograms[i] / grams[i] * UMOL).round_ties_even() as i64)
        };
        let mut take = |i: usize, umol: i64| -> Result<(), ModelError> {
            left[i] -= umol;
            // Only what `divide` refuses already could take more than there is.
            if left[i] < 0 {
                return Err(ModelError::NoConvergence);
            }
            Ok(())
        };
        let coke = counts(&products.coke);
        let naphtha = counts(&products.naphtha);
        for (i, (solid, light)) in coke.into_iter().zip(naphtha).enumerate() {
            take(i, solid + light)?;
        }
        let count = |kmol: f64| (kmol * UMOL).round_ties_even() as i64;
        let mut gas = Vec::with_capacity(9);
        for ((part, kmol), ix) in GASES.iter().zip(products.gases).zip(self.makes.gases) {
            let umol = count(kmol);
            take(0, i64::from(part.carbon) * umol)?;
            take(1, i64::from(part.hydrogen) * umol)?;
            gas.push((ix, umol));
        }
        let umol = count(products.hydrogen_sulfide);
        take(1, 2 * umol)?;
        take(2, umol)?;
        gas.push((self.makes.hydrogen_sulfide, umol));

        let one = |ix, bulk_umol| {
            let ash_ug = 0;
            vec![(ix, MaterialAmount::Attributed { bulk_umol, ash_ug })]
        };
        let gas = gas.into_iter().map(|(ix, umol)| {
            let carry_nmol = 0;
            (ix, MaterialAmount::Species { umol, carry_nmol })
        });
        // The network knows solids as it knows liquids: by one heat record without a pressure.
        let outlets = [
            (one(self.makes.coke, coke), CaloricPhase::Liquid),
            (gas.collect(), CaloricPhase::Vapor),
            (one(self.makes.naphtha, naphtha), CaloricPhase::Liquid),
            (one(self.makes.gas_oil, left), CaloricPhase::Liquid),
        ];
        let o = &self.operation;
        let mut heat = -i128::from(feed.flow_enthalpy_on(reference)?);
        let mut streams = Vec::with_capacity(outlets.len());
        for (rows, phase) in outlets {
            let inventory = StreamInventory::new(layout, rows, [])?;
            let priced = self.caloric.evaluate(
                layout,
                &inventory,
                self.weights,
                o.cooled_k,
                o.pascal,
                phase,
            )?;
            let stream = ProcessStream {
                inventory,
                enthalpy: priced.enthalpy,
            };
            heat += i128::from(stream.flow_enthalpy_on(reference)?);
            streams.push(stream);
        }
        let extents = extents(&self.reactions, inputs, &streams);
        let mut output = KernelOutput::transfer(streams);
        output.reaction_extents = extents;
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.limits = limits(o).into();
        Ok(CokerRun { output, products })
    }
}

impl UnitKernel for CokerKernel<'_> {
    type Error = ModelError;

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
