//! The catalytic cracker as a unit of the network, riser and regenerator together (RC-33.60).
//!
//! The unit gets oil, air and steam. How much coke it burns follows from its own heat balance ([`super::heat`]): a hotter feed needs less, a hotter riser
//! more. Gas comes as given, hydrogen sulfide by [`SULFUR`], and gasoline and cycle oils share what is left.
//!
//! - **What this cannot see.** How much is converted: the caller gives the gas, and the gasoline's part of the liquids. The unit does not know its catalyst,
//!   and changes neither yield when the riser gets hotter. The fractionator, the gas plant, a boiler and a scrubber behind the regenerator are not here.
//! - **The oil** arrives cold and is warmed to the preheat by the unit's own products, as [`KernelOutput::heat_into_unit_j`] counts it. All products leave
//!   cooled, but the flue gas leaves as hot as it left the regenerator.
//! - **Metals.** Nickel and vanadium stay on the catalyst. They leave by themselves, for the catalyst that a refinery draws off is no stream here.
//! - **Reactions.** Every atom goes through the cycle oils' account, also the air's oxygen, so the network replays each step in whole numbers.

use super::heat::{Air, Balance, Cracking, GRAVITY, MOLECULES, MORE_J_KG, molecules};
use super::regenerator::{Fire, OXYGEN_IN_AIR, burn};
use super::{COKE_HYDROGEN, NITROGEN_IN_COKE, SULFUR};
use crate::coker::kernel::{UMOL, check_formulas, extents, grams, reactions, whole};
use crate::coker::{Elements, hydrogen};
use forl_balance::attributed_reaction::AttributedReactionCard;
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::gas::GasData;
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, MolecularModel, ProcessHoldup,
    ProcessStream, Rung, StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};

/// Specific gravity of a cracked gasoline, 51.4 °API, for the hydrogen that it holds.
/// numbers: published (US 5,770,046)
pub const GASOLINE_GRAVITY: f64 = 0.773_65;
/// How far the air may be from dry air.
const AIR_OFF: f64 = 1e-6; // numbers: solver

/// The network's components that a cracker takes and makes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Makes {
    pub gasoline: ComponentIx,
    /// The light and the heavy one and the slurry.
    pub cycle_oils: ComponentIx,
    /// Nickel and vanadium.
    pub metals: ComponentIx,
    /// In the order of [`MOLECULES`].
    pub gases: [ComponentIx; 12],
    pub hydrogen_sulfide: ComponentIx,
    pub oxygen: ComponentIx,
    pub nitrogen: ComponentIx,
    pub water: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
}

impl Makes {
    /// Every molecule with its formula, atomic numbers rising.
    fn molecules(&self) -> impl Iterator<Item = (ComponentIx, [(u8, u16); 2])> {
        let gases = MOLECULES.map(|(gas, _)| [(1, gas.hydrogen), (6, gas.carbon)]);
        let others = [
            (self.hydrogen_sulfide, [(1, 2), (16, 1)]),
            (self.oxygen, [(8, 2), (0, 0)]),
            (self.nitrogen, [(7, 2), (0, 0)]),
            (self.water, [(1, 2), (8, 1)]),
            (self.carbon_dioxide, [(6, 1), (8, 2)]),
            (self.sulfur_dioxide, [(8, 2), (16, 1)]),
        ];
        self.gases.into_iter().zip(gases).chain(others)
    }

    fn all(&self) -> impl Iterator<Item = ComponentIx> {
        let oils = [self.gasoline, self.cycle_oils, self.metals];
        oils.into_iter().chain(self.molecules().map(|m| m.0))
    }
}

/// How the cracker runs, and what the stream of its feed does not tell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrackerOperation {
    /// Specific gravity of the feed.
    pub feed_gravity: f64,
    /// The feed's temperature where it meets the catalyst.
    pub preheat_k: f64,
    /// Of the riser.
    pub outlet_k: f64,
    /// Of the flue gas.
    pub flue_k: f64,
    /// Dry gas, C3 and C4 without hydrogen sulfide, wt% of the feed.
    pub gas: [f64; 3],
    /// The gasoline's part of the liquids' weight, 0 to 1.
    pub gasoline: f64,
    /// All products but the flue gas leave with this temperature, and everything with this pressure.
    pub cooled_k: f64,
    pub pascal: f64,
}

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct CrackerRun {
    /// Gas, gasoline, cycle oils, flue gas, condensed steam, metals.
    pub output: KernelOutput,
    /// Kilograms, without the metals.
    pub coke: Elements,
    /// Wt% of the feed.
    pub coke_percent: f64,
    /// Oxygen in the dry flue gas, 0 to 1.
    pub oxygen_left: f64,
    /// How much more hydrogen the liquids hold than oils of their gravities would, wt%.
    pub shift: f64,
}

pub struct CrackerKernel<'a> {
    spec: KernelSpec,
    makes: Makes,
    operation: CrackerOperation,
    balance: Balance,
    grams: Elements,
    reactions: AttributedReactionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

/// What leaves the cracker by weight and in kilomoles, before it is counted in whole micromoles.
struct Division {
    gases: [f64; 12],
    hydrogen_sulfide: f64,
    coke: Elements,
}

impl<'a> CrackerKernel<'a> {
    /// For streams on `layout` and no other. `caloric` must give gasoline and cycle oils [`MORE_J_KG`] beyond the law, or the site's books miss it.
    pub fn new(
        source: &EnergyCard,
        layout: &ComponentLayout,
        makes: Makes,
        operation: CrackerOperation,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        data: &GasData,
    ) -> Result<Self, ModelError> {
        let o = &operation;
        let positive = [
            o.feed_gravity,
            o.preheat_k,
            o.outlet_k,
            o.flue_k,
            o.cooled_k,
            o.pascal,
        ];
        let sound = positive.iter().all(|x| x.is_finite() && *x > 0.0)
            && o.gas.iter().all(|x| x.is_finite() && *x >= 0.0)
            && o.gas.iter().sum::<f64>() < 100.0
            && (0.0..=1.0).contains(&o.gasoline);
        if !sound {
            return Err(ModelError::InvalidOperation);
        }
        check_formulas(layout, makes.molecules())?;
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let grams = grams(weights)?;
        let mut parameters = Encoder::new();
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for component in makes.all() {
            parameters.field(&component.0.to_le_bytes());
        }
        let numbers = positive.iter().chain(&o.gas).chain([&o.gasoline]);
        for number in numbers.chain([&MORE_J_KG]) {
            parameters.field(&number.to_bits().to_le_bytes());
        }
        let card = bind_card(
            source,
            "forl.flowsheet.cracker-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 3,
            outlet_count: 6,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        let reactions = reactions(layout, spec.card.unit_card(), makes.cycle_oils)?;
        let balance = Balance::new(data, grams)?;
        Ok(Self {
            spec,
            makes,
            operation,
            balance,
            grams,
            reactions,
            weights,
            caloric,
        })
    }

    pub fn operation(&self) -> &CrackerOperation {
        &self.operation
    }

    pub fn balance(&self) -> &Balance {
        &self.balance
    }

    /// Gas and coke of `feed` kilograms with that air and steam. The coke is where the heat balance closes.
    fn divide(
        &self,
        feed: &Elements,
        air: (Air, f64),
        steam: [f64; 2],
    ) -> Result<Division, ModelError> {
        let o = &self.operation;
        let [_, _, sulfur, nitrogen, oxygen, nickel, vanadium] = *feed;
        if oxygen > 0.0 {
            return Err(ModelError::OutsideRange {
                variable: "cracker feed, kg of oxygen",
                value: oxygen,
                supported: [0.0, 0.0],
            });
        }
        let kilograms: f64 = feed.iter().sum();
        let gas = o.gas.map(|percent| percent / 100.0 * kilograms);
        let hydrogen_sulfide = SULFUR.hydrogen_sulfide / 100.0 * sulfur / self.grams[2];
        let sour = hydrogen_sulfide * (2.0 * self.grams[1] + self.grams[2]);
        let held = [
            SULFUR.coke / 100.0 * sulfur,
            NITROGEN_IN_COKE / 100.0 * nitrogen,
        ];
        let rest = kilograms - gas.iter().sum::<f64>() - sour - held[0] - held[1];
        let rest = rest - nickel - vanadium;
        let gases = molecules(gas, self.grams);
        // What the coke takes the liquids lack, so the balance is asked at both ends. It is a straight line between them.
        let open = |coke: f64| {
            let liquids = [o.gasoline, 1.0 - o.gasoline].map(|part| part * (rest - coke));
            let liquids = [(liquids[0], GRAVITY[0]), (liquids[1], GRAVITY[1])];
            let cracking = Cracking {
                feed_kg: kilograms,
                feed_gravity: o.feed_gravity,
                feed_k: o.preheat_k,
                outlet_k: o.outlet_k,
                flue_k: o.flue_k,
                gases,
                hydrogen_sulfide,
                liquids: &liquids,
                more_j_kg: MORE_J_KG,
                steam: steam[0],
                steam_j_kmol: steam[1],
                air: air.0,
                air_j_kmol: air.1,
                coke_hydrogen: COKE_HYDROGEN,
                coke_sulfur: held[0],
                coke_nitrogen: held[1],
                lost_j: 0.0,
            };
            self.balance.open_j(&cracking, coke)
        };
        let ends = [open(0.0)?, open(rest)?];
        let coke = rest * ends[0] / (ends[0] - ends[1]);
        // Not a number where nothing came.
        if !(coke > 0.0 && coke < rest) {
            return Err(ModelError::OutsideRange {
                variable: "coke of a cracker, kg",
                value: coke,
                supported: [0.0, rest],
            });
        }
        let bound = COKE_HYDROGEN / 100.0 * coke;
        Ok(Division {
            gases,
            hydrogen_sulfide,
            coke: [coke - bound, bound, held[0], held[1], 0.0, 0.0, 0.0],
        })
    }

    /// Kilograms of each element in a stream of oil.
    fn kilograms(&self, umol: &[i64; 7]) -> Elements {
        std::array::from_fn(|i| umol[i] as f64 / UMOL * self.grams[i])
    }

    /// Kilomoles of dry air that leave a part of oxygen, 0 to 1, in the dry flue gas of a feed. `air_k` and `steam_k` as they come.
    pub fn air_kmol(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        steam_kmol: f64,
        [air_k, steam_k]: [f64; 2],
        leaves: f64,
    ) -> Result<f64, ModelError> {
        let feed = self.kilograms(&whole(layout, feed)?);
        let steam = [steam_kmol, self.balance.steam_j_kmol(steam_k)?];
        let air = (Air::Leaves(leaves), self.balance.air_j_kmol(air_k)?);
        let coke = self.divide(&feed, air, steam)?.coke;
        Ok(self.balance.air_kmol(&coke, leaves)?)
    }

    /// Whole micromoles of the only molecules that a stream may hold.
    fn only<const N: usize>(
        &self,
        stream: &StreamInventory,
        known: [ComponentIx; N],
    ) -> Result<[i64; N], ModelError> {
        if stream.traces().values().any(|&n| n != 0) {
            return Err(ModelError::TraceInventory);
        }
        let mut found = [0; N];
        for (&ix, amount) in stream.rows() {
            let place = known.iter().position(|k| *k == ix);
            match (place, *amount) {
                (
                    Some(place),
                    MaterialAmount::Species {
                        umol,
                        carry_nmol: 0,
                    },
                ) => found[place] = umol,
                (
                    None,
                    MaterialAmount::Species {
                        umol: 0,
                        carry_nmol: 0,
                    },
                ) => {}
                _ => return Err(ModelError::UncharacterizedComponent(ix)),
            }
        }
        Ok(found)
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<CrackerRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let [oil, blown, steam] = inputs else {
            return Err(ModelError::InvalidOperation);
        };
        if layout.digest() != self.reactions.layout_digest() {
            return Err(ModelError::InvalidOperation);
        }
        let mut left = whole(layout, &oil.inventory)?;
        let feed = self.kilograms(&left);
        let [oxygen, nitrogen] =
            self.only(&blown.inventory, [self.makes.oxygen, self.makes.nitrogen])?;
        let [water] = self.only(&steam.inventory, [self.makes.water])?;
        let air = (oxygen + nitrogen) as f64 / UMOL;
        let part = oxygen as f64 / UMOL / air;
        let supported = [OXYGEN_IN_AIR - AIR_OFF, OXYGEN_IN_AIR + AIR_OFF];
        if !(supported[0]..=supported[1]).contains(&part) {
            return Err(ModelError::OutsideRange {
                variable: "oxygen in a cracker's air",
                value: part,
                supported,
            });
        }
        // J that a kilomole of air or steam brings, whatever its temperature.
        let each = |stream: &ProcessStream, kmol: f64| -> Result<f64, ModelError> {
            Ok(stream.flow_enthalpy_on(reference)? as f64 / kmol)
        };
        let steam_kmol = water as f64 / UMOL;
        let steam = match water {
            0 => [0.0, 0.0],
            _ => [steam_kmol, each(steam, steam_kmol)?],
        };
        let division = self.divide(&feed, (Air::Kilomoles(air), each(blown, air)?), steam)?;
        let coke = division.coke;
        let fire = Fire {
            coke,
            air,
            monoxide: 0.0,
        };
        // Refuses air that cannot burn all of it.
        let flue = burn(&fire, self.grams)?;

        let count = |kmol: f64| (kmol * UMOL).round_ties_even() as i64;
        let mut take = |i: usize, umol: i64| -> Result<(), ModelError> {
            left[i] -= umol;
            if left[i] < 0 {
                return Err(ModelError::OutsideRange {
                    variable: "what gas and coke leave of an element, µmol",
                    value: left[i] as f64,
                    supported: [0.0, f64::MAX],
                });
            }
            Ok(())
        };
        // Water, oxygen and nitrogen must come out in whole micromoles too.
        let carbon = count(coke[0] / self.grams[0]);
        let fours = count(coke[1] / self.grams[1] / 4.0); // numbers: exact
        let sulfur = count(coke[2] / self.grams[2]);
        let pairs = count(coke[3] / self.grams[3] / 2.0);
        for (i, umol) in [carbon, 4 * fours, sulfur, 2 * pairs]
            .into_iter()
            .enumerate()
        {
            take(i, umol)?;
        }
        let mut gas = Vec::with_capacity(13);
        for (((part, _), kmol), ix) in MOLECULES.iter().zip(division.gases).zip(self.makes.gases) {
            let umol = count(kmol);
            take(0, i64::from(part.carbon) * umol)?;
            take(1, i64::from(part.hydrogen) * umol)?;
            gas.push((ix, umol));
        }
        let umol = count(division.hydrogen_sulfide);
        take(1, 2 * umol)?;
        take(2, umol)?;
        gas.push((self.makes.hydrogen_sulfide, umol));

        let metals = [0, 0, 0, 0, 0, left[5], left[6]];
        left[5..].fill(0);
        let kilograms = self.kilograms(&left);
        let (gasoline, shift) = self.gasoline(&kilograms, feed[2]);
        let gasoline: [i64; 7] = std::array::from_fn(|i| count(gasoline[i] / self.grams[i]));
        for (rest, umol) in left.iter_mut().zip(gasoline) {
            *rest -= umol;
        }
        if left.iter().any(|&umol| umol < 0) {
            return Err(ModelError::NoConvergence);
        }

        let species = |rows: Vec<(ComponentIx, i64)>| -> Vec<_> {
            let row = |(ix, umol)| {
                let carry_nmol = 0;
                (ix, MaterialAmount::Species { umol, carry_nmol })
            };
            rows.into_iter().map(row).collect()
        };
        let one = |ix, bulk_umol| {
            let ash_ug = 0;
            vec![(ix, MaterialAmount::Attributed { bulk_umol, ash_ug })]
        };
        let m = &self.makes;
        let smoke = vec![
            (m.carbon_dioxide, carbon),
            (m.oxygen, oxygen - carbon - sulfur - fours),
            (m.sulfur_dioxide, sulfur),
            (m.nitrogen, nitrogen + pairs),
            (m.water, 2 * fours),
        ];
        let o = &self.operation;
        let (cold, hot) = (o.cooled_k, o.flue_k);
        let (liquid, vapor) = (CaloricPhase::Liquid, CaloricPhase::Vapor);
        let outlets = [
            (species(gas), cold, vapor),
            (one(m.gasoline, gasoline), cold, liquid),
            (one(m.cycle_oils, left), cold, liquid),
            (species(smoke), hot, vapor),
            (species(vec![(m.water, water)]), cold, liquid),
            (one(m.metals, metals), cold, liquid),
        ];
        let mut heat = 0_i128;
        for stream in inputs {
            heat -= i128::from(stream.flow_enthalpy_on(reference)?);
        }
        let mut streams = Vec::with_capacity(outlets.len());
        for (rows, kelvin, phase) in outlets {
            let inventory = StreamInventory::new(layout, rows, [])?;
            let priced =
                self.caloric
                    .evaluate(layout, &inventory, self.weights, kelvin, o.pascal, phase)?;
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
        let burns = air - flue.oxygen / OXYGEN_IN_AIR;
        output.limits = vec![LimitUse::new(
            Origin::Physical,
            "combustion-air",
            "air of a regenerator, kmol",
            air,
            [burns, f64::INFINITY],
        )];
        Ok(CrackerRun {
            output,
            coke,
            coke_percent: 100.0 * coke.iter().sum::<f64>() / feed.iter().sum::<f64>(),
            oxygen_left: flue.oxygen / flue.dry(),
            shift,
        })
    }

    /// The gasoline's elements out of those of all liquids, and how much more hydrogen the liquids hold than oils of their gravities, wt%. Both get the
    /// hydrogen of their gravity, moved alike until all is given out, as the coker's liquids do.
    fn gasoline(&self, liquids: &Elements, sulfur: f64) -> (Elements, f64) {
        let all: f64 = liquids.iter().sum();
        let kg = self.operation.gasoline * all;
        let [light, heavy] = [GASOLINE_GRAVITY, GRAVITY[1]].map(hydrogen);
        let shift = 100.0 * liquids[1] / all - (kg * light + (all - kg) * heavy) / all;
        let held = [
            (light + shift) / 100.0 * kg,
            SULFUR.gasoline / 100.0 * sulfur,
        ];
        let carbon = kg - held[0] - held[1];
        ([carbon, held[0], held[1], 0.0, 0.0, 0.0, 0.0], shift)
    }
}

impl UnitKernel for CrackerKernel<'_> {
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
