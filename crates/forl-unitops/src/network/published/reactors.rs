//! Reactors that were tested against a plant, on the network's exact ledger.
//!
//! A [`ReactorModel`] turns molar flows into molar flows and a temperature and knows nothing of the ledger. The kernel hands
//! it one interval's feed in kmol/h. It takes the answer back in whole micromoles and lets the key species, methane and
//! hydrogen and with oxygen also water, absorb the rounding. Every element then closes exactly.
//!
//! A model whose card has reactions uses those. Each makes one molecule that no other of them touches, and its extent is the change that the model found in
//! that molecule. Without them the reactions on the ledger are bookkeeping: each species but the keys has one, which makes it from the key species. They
//! say what changed and not how.
//!
//! The outlet carries the enthalpy that the caloric package gives it as a gas. The unit's heat is that minus what came in:
//! for [`ReformerTrain`] the work of all its heaters, for [`ReformingTubes`] what the tubes and the preheater take up.

use super::{ModelError, check_interval, put};
use crate::network::limits::{LimitUse, Origin};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, MolecularModel, ProcessHoldup,
    ProcessStream, ReactionExtent, Rung, SimDurationNs, SimTimeNs, UnitKernel, bind_card,
    check_flow_inlets, check_inputs,
};
use crate::reformer::severity::ReformerError;
use crate::reformer::train::{
    BASE_K, Bed, BedOutlet, Flows, INLET_RANGE_K, PRESSURE_RANGE_KPA, RateLaw, run_train,
};
use crate::smr::limits::{Rupture, carbon_activity};
use crate::smr::tube::{
    DIAMETER_RATIO_RANGE, Packing, REYNOLDS_RANGE, Station, Stream, Tubes, run_tubes,
};
use forl_balance::closure::StreamReactionError;
use forl_balance::{ReactionColumn, StoichMatrix};
use forl_thermo_bridge::caloric::{CaloricPackage, CaloricPhase};
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::naphtha::{LUMPS, NaphthaGas};
use forl_thermo_bridge::reforming::{PRESSURE_RANGE_PA, ReformingGas, TEMPERATURE_RANGE_K};

/// Atomic number and count, in the order of the atomic numbers.
pub type Atoms = Vec<(u8, u16)>;

/// What leaves a reactor.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactorOutlet {
    /// In the order of [`ReactorModel::species`].
    pub kmol_h: Vec<f64>,
    pub kelvin: f64,
    pub pascal: f64,
    /// Those that the model checked.
    pub limits: Vec<LimitUse>,
}

/// Must be a pure function of the flows and of what `identity_bytes` covers.
pub trait ReactorModel: Send + Sync {
    fn rung(&self) -> Rung;
    /// The species whose flows the model takes. It needs methane and hydrogen, and water if any other holds oxygen.
    fn species(&self) -> Vec<Atoms>;
    fn identity_bytes(&self) -> Vec<u8>;
    fn run(&self, kmol_h: &[f64]) -> Result<ReactorOutlet, ModelError>;
}

/// The key species, by their atoms.
const KEYS: [&[(u8, u16)]; 3] = [&[(1, 4), (6, 1)], &[(1, 2)], &[(1, 2), (8, 1)]];

/// Coefficients of the reaction that makes one of these molecules from methane, hydrogen and water. `None` for a species
/// with other elements, which no model here changes.
fn from_keys(atoms: &[(u8, u16)]) -> Option<[i32; 3]> {
    let count = |z: u8| {
        atoms
            .iter()
            .find(|atom| atom.0 == z)
            .map_or(0, |atom| i32::from(atom.1))
    };
    let [hydrogen, carbon, oxygen] = [1, 6, 8].map(count);
    let spare = 4 * carbon + 2 * oxygen - hydrogen;
    let known = atoms.iter().all(|&(z, _)| [1, 6, 8].contains(&z));
    (known && spare % 2 == 0).then_some([-carbon, spare / 2, -oxygen])
}

/// Micromoles in one kilomole.
const UMOL: f64 = 1e9; // numbers: exact
/// Nanoseconds in one hour.
const HOUR_NS: f64 = 3.6e12; // numbers: exact

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct ReactorRun {
    pub output: KernelOutput,
    pub outlet: ReactorOutlet,
}

pub struct ReactorKernel<'a, M> {
    spec: KernelSpec,
    model: M,
    /// In the order of the model's species.
    components: Vec<ComponentIx>,
    /// Which of the model's species each reaction makes, in the order of the matrix.
    makes: Vec<usize>,
    /// Which of the model's species follow from the others by the reactions.
    follow: Vec<usize>,
    reactions: StoichMatrix,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    interval: SimDurationNs,
}

impl<'a, M: ReactorModel> ReactorKernel<'a, M> {
    /// `components` are the layout's names for the model's species, in the model's order. `interval` is the length of the
    /// accounting interval, which turns its amounts into flows. `reactions` are those of the model's card, if it has any.
    #[allow(
        clippy::too_many_arguments,
        reason = "a model, its card and the books that it writes into come from different places"
    )]
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactions: Option<&StoichMatrix>,
        model: M,
        components: Vec<ComponentIx>,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        interval: SimDurationNs,
    ) -> Result<Self, ModelError> {
        use ModelError::*;
        if source.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let species = model.species();
        if species.len() != components.len() || interval.0 <= 0 {
            return Err(InvalidOperation);
        }
        let mut names = Vec::new();
        for (atoms, &ix) in species.iter().zip(&components) {
            let bound = layout
                .bind_species(ix)
                .map_err(|error| StreamReactionError::Reaction(error.into()))?;
            if bound.atoms.as_ref() != atoms.as_slice() {
                return Err(WrongFormula(ix));
            }
            names.push(bound.species);
        }
        let keys: Vec<usize> = KEYS
            .iter()
            .filter_map(|key| species.iter().position(|atoms| atoms.as_slice() == *key))
            .collect();
        let oxygen = |atoms: &Atoms| atoms.iter().any(|atom| atom.0 == 8);
        if keys.len() < 2 || (keys.len() == 2 && species.iter().any(oxygen)) {
            return Err(InvalidOperation);
        }

        let mut sorted: Vec<usize> = (0..components.len()).collect();
        sorted.sort_by_key(|&i| components[i]);
        let selected: Vec<_> = sorted.iter().map(|&i| components[i]).collect();
        let (mut makes, mut columns) = (Vec::new(), Vec::new());
        let mut follow = keys.clone();
        if let Some(card) = reactions {
            let parts = card.species();
            let foreign = card.card() != source.unit_card();
            if foreign || parts.iter().any(|part| !names.contains(&part.species)) {
                return Err(InvalidOperation);
            }
            let of = |i: usize, reaction: &ReactionColumn| {
                let at = parts.iter().position(|part| part.species == names[i]);
                at.map_or(0, |at| reaction.coefficients[at])
            };
            for reaction in card.reactions() {
                let alone = |&i: &usize| {
                    let others = card.reactions().iter().filter(|other| *other != reaction);
                    of(i, reaction) == 1 && others.into_iter().all(|other| of(i, other) == 0)
                };
                makes.push((0..names.len()).find(alone).ok_or(InvalidOperation)?);
                columns.push(ReactionColumn {
                    index: reaction.index,
                    coefficients: sorted.iter().map(|&i| of(i, reaction)).collect(),
                });
            }
            follow = (0..names.len()).filter(|i| !makes.contains(i)).collect();
        }
        for (i, atoms) in species.iter().enumerate() {
            if reactions.is_some() {
                break;
            }
            let Some(needed) = from_keys(atoms).filter(|_| !keys.contains(&i)) else {
                continue;
            };
            let coefficients = sorted
                .iter()
                .map(|&j| match keys.iter().position(|&key| key == j) {
                    Some(key) => needed[key],
                    None => i32::from(i == j),
                })
                .collect();
            columns.push(ReactionColumn {
                index: columns.len() as u32,
                coefficients,
            });
            makes.push(i);
        }

        let mut parameters = Encoder::new();
        parameters.field(&model.identity_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&interval.0.to_le_bytes());
        for ix in &components {
            parameters.field(&ix.0.to_le_bytes());
        }
        let card = bind_card(
            &source,
            "forl.network.reactor-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let reactions =
            StoichMatrix::admit_in_layout(card.unit_card().clone(), layout, &selected, columns)
                .map_err(StreamReactionError::Reaction)?;
        let spec = KernelSpec {
            card,
            rung: model.rung(),
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            model,
            components,
            makes,
            follow,
            reactions,
            weights,
            caloric,
            interval,
        })
    }

    pub fn model(&self) -> &M {
        &self.model
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<ReactorRun, ModelError> {
        use ModelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let feed = &inputs[0].inventory;
        if feed.traces().values().any(|&amount| amount != 0) {
            return Err(TraceInventory);
        }
        let mut held = vec![0_i64; self.components.len()];
        let mut micromoles = vec![0.0; self.components.len()];
        for (&ix, amount) in feed.rows() {
            let i = self.components.iter().position(|&known| known == ix);
            match (i, amount) {
                (Some(i), &MaterialAmount::Species { umol, carry_nmol }) => {
                    held[i] = umol;
                    micromoles[i] = umol as f64 + f64::from(carry_nmol) / 1e3; // numbers: exact
                }
                (
                    None,
                    MaterialAmount::Species {
                        umol: 0,
                        carry_nmol: 0,
                    },
                ) => {}
                _ => return Err(UncharacterizedComponent(ix)),
            }
        }
        // Micromoles in this interval for every kmol/h.
        let scale = UMOL * self.interval.0 as f64 / HOUR_NS;
        let kmol_h: Vec<f64> = micromoles.iter().map(|n| n / scale).collect();
        let outlet = self.model.run(&kmol_h)?;

        let mut extents = Vec::with_capacity(self.makes.len());
        for (reaction, &i) in self.reactions.reactions().iter().zip(&self.makes) {
            let change = ((outlet.kmol_h[i] - kmol_h[i]) * scale).round_ties_even();
            // Beyond 2^53 a float no longer counts micromoles. numbers: exact
            if !change.is_finite() || change.abs() > 9e15 {
                return Err(Overflow);
            }
            // A species that runs out leaves its sub-micromole carry behind.
            extents.push((
                reaction.index,
                ReactionExtent((change as i64).max(-held[i].max(0))),
            ));
        }
        let effluent = self.reactions.apply_to_stream(layout, feed, &extents)?;

        // The rest follows from the atoms. A model that conserves them, and does nothing that its card does not say, gives the same flows.
        let total: f64 = kmol_h.iter().sum();
        for &key in &self.follow {
            let settled = match effluent.rows().get(&self.components[key]) {
                Some(MaterialAmount::Species { umol, .. }) => *umol as f64 / scale,
                _ => 0.0,
            };
            let lost = (settled - outlet.kmol_h[key]).abs() / total;
            // numbers: solver
            if !lost.is_finite() || lost > 1e-6 {
                return Err(ModelLosesAtoms(lost));
            }
        }

        let enthalpy = self
            .caloric
            .evaluate(
                layout,
                &effluent,
                self.weights,
                outlet.kelvin,
                outlet.pascal,
                CaloricPhase::Vapor,
            )?
            .enthalpy;
        let came = inputs[0].flow_enthalpy_on(reference)?;
        let left = enthalpy.flow_enthalpy_on(reference)?;
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: effluent,
            enthalpy,
        }]);
        output.heat_into_unit_j = left.checked_sub(came).ok_or(Overflow)?;
        output.reaction_extents = extents;
        output.limits = outlet.limits.clone();
        Ok(ReactorRun { output, outlet })
    }
}

impl<M: ReactorModel> UnitKernel for ReactorKernel<'_, M> {
    type Error = ModelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    /// The amounts are those of one interval of the length the kernel was built for.
    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        check_interval(self.interval, start, end)?;
        self.evaluate(layout, inputs, opening_holdup)
    }

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::Reactions {
            matrix: &self.reactions,
            extents: &output.reaction_extents,
        }
    }
}

/// The catalytic reformer of [`crate::reformer::train`]: fired heaters and adiabatic beds in turn. The first heater also
/// brings the feed from its own temperature to the first bed's.
pub struct ReformerTrain {
    pub gas: NaphthaGas,
    pub law: RateLaw,
    pub beds: Vec<Bed>,
}

impl ReformerTrain {
    pub fn beds(&self, feed: &Flows) -> Result<Vec<BedOutlet>, ReformerError> {
        run_train(&self.gas, &self.law, feed, &self.beds)
    }
}

impl ReactorModel for ReformerTrain {
    fn rung(&self) -> Rung {
        Rung::L2
    }

    fn species(&self) -> Vec<Atoms> {
        LUMPS
            .map(|lump| {
                let [carbon, hydrogen] = lump.atoms().map(|n| n as u16);
                let mut atoms = vec![(1, hydrogen)];
                if carbon > 0 {
                    atoms.push((6, carbon));
                }
                atoms
            })
            .into()
    }

    fn identity_bytes(&self) -> Vec<u8> {
        let mut record = Encoder::new();
        record.field(b"forl.reformer-train.v1");
        // The gas data are the network's too, whose records the kernel binds. Their values here tell apart two sets of them.
        put(
            &mut record,
            self.gas.enthalpies(BASE_K).into_iter().flatten(),
        );
        match &self.law {
            RateLaw::Smith => record.field(b"smith"),
            RateLaw::Krane(f) => {
                record.field(b"krane");
                put(&mut record, [f.dehydrogenation, f.cyclization, f.cracking]);
            }
        }
        for bed in &self.beds {
            put(
                &mut record,
                [bed.catalyst_kg, bed.inlet_k, bed.pressure_kpa],
            );
        }
        record.into_bytes()
    }

    fn run(&self, kmol_h: &[f64]) -> Result<ReactorOutlet, ModelError> {
        let refused = |detail| ModelError::Reformer(ReformerError::InvalidCard { detail });
        let feed: Flows = kmol_h
            .try_into()
            .map_err(|_| refused("a reformer has 21 lumps"))?;
        let outlets = self.beds(&feed)?;
        let (Some(outlet), Some(bed)) = (outlets.last(), self.beds.last()) else {
            return Err(refused("a reformer needs a bed"));
        };
        let of_beds = |name, variable, of: fn(&Bed) -> f64, range| {
            LimitUse::nearest(
                Origin::ModelAssumption,
                name,
                variable,
                self.beds.iter().map(of),
                range,
            )
        };
        let limits = [
            of_beds(
                "bed-inlet-temperature",
                "bed inlet temperature (K)",
                |bed| bed.inlet_k,
                INLET_RANGE_K,
            ),
            of_beds(
                "bed-pressure",
                "bed pressure (kPa)",
                |bed| bed.pressure_kpa,
                PRESSURE_RANGE_KPA,
            ),
        ];
        Ok(ReactorOutlet {
            kmol_h: outlet.flows.to_vec(),
            kelvin: outlet.kelvin,
            pascal: 1e3 * bed.pressure_kpa, // numbers: exact
            limits: limits.into_iter().flatten().collect(),
        })
    }
}

/// The steam reformer's tubes of [`crate::smr::tube`], with a wall of one temperature. The heat of the unit includes what
/// brings the feed to the tubes' inlet temperature.
pub struct ReformingTubes {
    pub gas: ReformingGas,
    pub tubes: Tubes,
    pub packing: Packing,
    pub inlet_k: f64,
    pub inlet_pa: f64,
    pub wall_k: f64,
    /// How long the steel of the tubes lasts.
    pub steel: Rupture,
    pub steps: usize,
}

impl ReformingTubes {
    pub fn stations(&self, kmol_h: [f64; 6]) -> Result<Vec<Station>, GasError> {
        run_tubes(
            &self.gas,
            self.tubes,
            self.packing,
            Stream {
                kelvin: self.inlet_k,
                pascal: self.inlet_pa,
                kmol_h,
            },
            |_| self.wall_k,
            self.steps,
        )
    }
}

impl ReactorModel for ReformingTubes {
    fn rung(&self) -> Rung {
        Rung::L2
    }

    fn species(&self) -> Vec<Atoms> {
        // In the order of `forl_thermo_bridge::reforming::GASES`.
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
        let (tubes, packing, pellet) = (&self.tubes, &self.packing, &self.packing.pellet);
        let mut record = Encoder::new();
        record.field(b"forl.reforming-tubes.v2");
        let gas = self.gas.caloric(self.inlet_k).map(|at| at.enthalpy_j);
        put(&mut record, gas.into_iter().flatten());
        put(
            &mut record,
            [
                tubes.count,
                tubes.length_m,
                tubes.inner_m,
                tubes.outer_m,
                tubes.metal,
                packing.outer_m,
                packing.void,
                pellet.depth_m,
                pellet.density_kg_m3,
                pellet.porosity,
                pellet.tortuosity,
                pellet.pore_radius_m,
                pellet.activity,
                self.inlet_k,
                self.inlet_pa,
                self.wall_k,
            ],
        );
        put(
            &mut record,
            self.steel.after_100_000_h.into_iter().flatten(),
        );
        record.field(&(self.steps as u64).to_le_bytes());
        record.into_bytes()
    }

    fn run(&self, kmol_h: &[f64]) -> Result<ReactorOutlet, ModelError> {
        let feed = kmol_h.try_into().map_err(|_| {
            ModelError::Gas(GasError::Refused("reforming tubes take six gases".into()))
        })?;
        let hottest = self.steel.hottest_k(self.tubes.hoop_pa(self.inlet_pa))?;
        let wall = LimitUse::at_most(
            "tube-wall",
            "outer wall of the tubes (K)",
            self.wall_k,
            hottest,
        );
        let stations = self.stations(feed)?;
        let last = stations[stations.len() - 1].stream;
        // The gas changes slowly enough that every tenth place is enough.
        let mut along_gas = stations.iter().step_by(10).map(|at| {
            let here = Stream {
                kmol_h: feed,
                ..at.stream
            };
            carbon_activity(&self.gas, &here)
        });
        let most = along_gas.try_fold(0.0_f64, |most, at| at.map(|at| most.max(at)))?;
        let carbon = LimitUse::at_most(
            "carbon-activity",
            "activity of carbon in the gas at rest",
            most,
            1.0,
        );
        for one in [&wall, &carbon] {
            if !one.holds() {
                return Err(ModelError::BeyondEnvelope {
                    variable: one.variable,
                    value: one.value(),
                    supported: one.supported(),
                });
            }
        }
        let along = |name, variable, of: fn(&Station) -> f64, range| {
            LimitUse::nearest(
                Origin::ModelAssumption,
                name,
                variable,
                stations.iter().map(of),
                range,
            )
        };
        let limits = [
            Some(wall),
            Some(carbon),
            along(
                "gas-temperature",
                "gas in the tubes (K)",
                |at| at.stream.kelvin,
                TEMPERATURE_RANGE_K,
            ),
            along(
                "gas-pressure",
                "gas in the tubes (Pa)",
                |at| at.stream.pascal,
                PRESSURE_RANGE_PA,
            ),
            along(
                "reynolds-number",
                "Reynolds number",
                |at| at.reynolds,
                REYNOLDS_RANGE,
            ),
            Some(LimitUse::of_model(
                "ring-over-tube",
                "ring over tube diameter",
                self.packing.outer_m / self.tubes.inner_m,
                DIAMETER_RATIO_RANGE,
            )),
        ];
        Ok(ReactorOutlet {
            kmol_h: last.kmol_h.to_vec(),
            kelvin: last.kelvin,
            pascal: last.pascal,
            limits: limits.into_iter().flatten().collect(),
        })
    }
}
