//! Settled hours of the refinery from crude, each as one unit of a plant with tanks.
//!
//! `crude_refinery.rs` settles one hour of the whole refinery in about half a minute. Nothing in it remembers the hour before, so ten hours under the
//! same setting are ten times that hour. [`Works`] settles each setting once and keeps it, and [`Refinery`] gives a tank farm as many whole hours of
//! it as the crude in its first inlet makes.
//!
//! The hour is the refinery with its own gas: what burns in its heaters and boilers is its own, and the flue gases leave here. The hydrotreater of the
//! naphtha works on a copy of a stream, so only its two fires are in the books. Its hydrogen, a fiftieth of a ton an hour, is not.

use super::plant::{STOCKS, Size};
use super::site;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_baselines::terms::Terms;
use forl_flowsheet::RunError;
use forl_flowsheet::coker::kernel::reactions;
use forl_flowsheet::network::limits::LimitUse;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    ComponentLayout, Digest32, Encoder, EnergyCard, FlowEnthalpyPort, KernelOutput, KernelSpec,
    MaterialAmount, MolecularModel, ProcessHoldup, ProcessStream, ReactionExtent, Rung, SimTimeNs,
    StreamInventory, TotalEnthalpy, UnitCardId, UnitCardRef, UnitKernel,
};
use site::refinery::{Basis, ExampleError, Site};
use site::{cooling, crudes, own_gas, pumps};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

#[path = "kept.rs"]
mod kept;

pub const HOUR_NS: i64 = 3_600_000_000_000;
/// The order of the seven elements in a [`MaterialAmount::Attributed`].
const ELEMENTS: [u8; 7] = [6, 1, 16, 7, 8, 28, 23];

/// Diesel with more sulfur than this may not go into its tank and is worth as much as heavy oil, ppm by weight. Europe's limit from 1 October 1994 on
/// (Directive 93/12/EEC, article 2: 0.2%). Bandar Abbas's unit, whose bed the hydrotreater has, leaves 1,868 on its first run.
pub const SULFUR_PPM: f64 = 2000.0;
/// What such a diesel is called when it leaves.
pub const OFF_SPEC: &str = "diesel with too much sulfur";
/// A sealed month opens with the hydrotreater's oil so much colder or hotter than usual, K: there each of the nine catalysts can run (`truth.rs`).
pub const OPENS_AT: i8 = -7;

/// How much of three oils the crude tower gives, in thousandths of the usual flow, and how hot the hydrotreater runs. What is not drawn stays in the
/// oils below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Setting {
    pub kerosene: u16,
    pub diesel: u16,
    pub gas_oil: u16,
    /// Kelvins by which the hydrotreater's oil comes in hotter than usual (345 °C).
    pub inlet: i8,
}

impl Setting {
    pub const USUAL: Self = Self {
        kerosene: 1000,
        diesel: 1000,
        gas_oil: 1000,
        inlet: 0,
    };

    pub const fn new(kerosene: u16, diesel: u16, gas_oil: u16) -> Self {
        Self {
            kerosene,
            diesel,
            gas_oil,
            inlet: 0,
        }
    }

    /// The same flows with the hydrotreater so many kelvins hotter than usual.
    pub const fn heated(self, inlet: i8) -> Self {
        Self { inlet, ..self }
    }

    fn hour(self) -> site::Hour {
        let share = |thousandths: u16| f64::from(thousandths) / 1000.0;
        site::Hour {
            kerosene: share(self.kerosene),
            diesel: share(self.diesel),
            gas_oil: share(self.gas_oil),
            ..site::Hour::default()
        }
    }

    pub fn bytes(self) -> [u8; 7] {
        let [a, b, c] = [self.kerosene, self.diesel, self.gas_oil].map(u16::to_le_bytes);
        let [inlet] = self.inlet.to_le_bytes();
        [a[0], a[1], b[0], b[1], c[0], c[1], inlet]
    }
}

/// `1000/950/1000`, and `1000/950/1000+9` when the hydrotreater runs 9 K hotter than usual.
impl fmt::Display for Setting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}/{}", self.kerosene, self.diesel, self.gas_oil)?;
        match self.inlet {
            0 => Ok(()),
            kelvins => write!(f, "{kelvins:+}"),
        }
    }
}

pub type Named = (&'static str, ProcessStream);

/// One settled hour.
#[derive(Debug)]
pub struct Hour {
    pub setting: Setting,
    /// The crude first.
    pub comes: Vec<Named>,
    pub leaves: Vec<Named>,
    /// Into the refinery, beside what the streams carry, J.
    pub heat_j: i64,
    /// Power of the steam turbine beyond what the machines for the gas and the pumps take, W. Below nothing it must come from outside.
    /// The fans of the cooling tower are not in it: they hang on the weather, and a month has none yet.
    pub left_w: f64,
    /// Sulfur in the diesel, ppm by weight.
    pub sulfur_ppm: f64,
    pub digest: Digest32,
}

impl Hour {
    fn settle(
        basis: &Basis,
        built: &Site,
        setting: Setting,
    ) -> Result<Self, RunError<ExampleError>> {
        let whole = site::run_in(basis, setting.hour(), built)?;
        let own = own_gas::run(basis, &whole, &site::parted(basis, &whole))?;
        let comes: Vec<Named> = named(whole.comes()).chain(named(own.comes())).collect();
        // The refinery burns these itself.
        let burnt = |name: &str| own_gas::GASES.iter().any(|gas| gas.1 == name);
        let leaves: Vec<Named> = named(whole.leaves())
            .filter(|product| !burnt(product.0))
            .chain(named(own.leaves()))
            .collect();
        let heat_j = i64::try_from(whole.heat_j() + own.heat_j())
            .map_err(|_| RunError::ArithmeticOverflow)?;
        let lifted = cooling::others_w(&whole, &own)
            .map_err(pumps::Unlifted::Water)
            .and_then(|others_w| pumps::run(basis, &whole, &own, others_w.iter().sum()))
            .map_err(|error| RunError::Kernel {
                unit: site::refinery::id("PUMPS"),
                source: ExampleError::Model(match error {
                    pumps::Unlifted::Water(error) => ModelError::Gas(error),
                    pumps::Unlifted::Pump(..) => ModelError::InvalidOperation,
                }),
            })?;
        let taken_w = own.pushed.iter().map(|machine| machine.watt()).sum::<f64>()
            + lifted.iter().map(|pump| pump.wire_w()).sum::<f64>()
            + own.steam.cold.watt;
        let left_w = own.steam.mains.watt() - taken_w;
        let hour = Self::of(basis, setting, comes, leaves, heat_j, left_w);
        Ok(hour.expect("a refinery that makes diesel"))
    }

    /// What follows from the streams of an hour: the sulfur of its diesel, how that diesel is called, and the digest.
    pub fn of(
        basis: &Basis,
        setting: Setting,
        comes: Vec<Named>,
        mut leaves: Vec<Named>,
        heat_j: i64,
        left_w: f64,
    ) -> Result<Self, &'static str> {
        let mut diesel = leaves.iter_mut();
        let diesel = diesel.find(|product| ["diesel", OFF_SPEC].contains(&product.0));
        let diesel = diesel.ok_or("no diesel leaves")?;
        let sulfur_ppm = site::sulfur_ppmw(basis, &diesel.1);
        diesel.0 = if sulfur_ppm > SULFUR_PPM {
            OFF_SPEC
        } else {
            "diesel"
        };
        let mut out = Encoder::new();
        out.field(&setting.bytes());
        for (name, stream) in comes.iter().chain(&leaves) {
            out.field(name.as_bytes());
            out.field(stream.inventory.digest().as_bytes());
            let joules = stream
                .flow_enthalpy_on(basis.caloric.reference())
                .expect("one reference in one refinery");
            out.field(&joules.to_le_bytes());
        }
        out.field(&heat_j.to_le_bytes());
        out.field(&left_w.to_bits().to_le_bytes());
        let digest = Digest32::of("forl.refinery-month.hour.v1", &out.into_bytes());
        Ok(Self {
            setting,
            comes,
            leaves,
            heat_j,
            left_w,
            sulfur_ppm,
            digest,
        })
    }

    pub fn crude(&self) -> &ProcessStream {
        &self.comes[0].1
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

fn named(streams: Vec<(&'static str, &ProcessStream)>) -> impl Iterator<Item = Named> {
    streams
        .into_iter()
        .map(|(name, stream)| (name, stream.clone()))
}

/// What the refinery answers when it cannot run like this, in words.
fn told(error: &RunError<ExampleError>) -> String {
    let RunError::Kernel { unit, source } = error else {
        return format!("the refinery does not settle: {error:?}");
    };
    let name = unit
        .as_str()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .trim_end_matches("-1");
    match source {
        // The solver steps back from a refused guess, so the value itself is only how far it came: always just outside.
        ExampleError::Model(ModelError::OutsideRange {
            variable,
            value,
            supported: [low, high],
        }) => {
            let side = if value < low {
                "falls below"
            } else {
                "rises above"
            };
            let limit = if value < low { low } else { high };
            format!(
                "{name} cannot run like this: its {variable} {side} {limit}, and its model holds from {low} to {high}"
            )
        }
        ExampleError::Model(ModelError::NoConvergence) => {
            format!("{name} cannot run like this: its model finds no answer")
        }
        _ => format!("{name} cannot run like this: its model does not cover it ({source:?})"),
    }
}

pub type Answer = Result<Arc<Hour>, Arc<str>>;

/// The refinery, and every setting that somebody has asked it for.
pub struct Works {
    pub basis: Basis,
    /// Nothing, if it knows no other hours than those that it was given.
    built: Option<Site>,
    /// How it runs when a month opens.
    pub opens: Setting,
    /// The hour that gave the units, the tanks and the jetty their size.
    usual: OnceLock<Arc<Hour>>,
    /// How many such hours the tanks hold and the jetty loads.
    pub size: Size,
    /// What a player is told of all this (`ahead.rs`).
    pub terms: OnceLock<Terms<{ STOCKS.len() }>>,
    book: Mutex<BTreeMap<Setting, Answer>>,
}

impl Works {
    /// Its reactors and circuits get the size that the usual hour asks for, and keep it.
    pub fn new() -> Result<Self, String> {
        let basis = site::basis();
        let built = site::usual_size(&basis).map_err(|error| told(&error))?;
        Ok(Self {
            basis,
            built: Some(built),
            opens: Setting::USUAL,
            usual: OnceLock::new(),
            size: Size::USUAL,
            terms: OnceLock::new(),
            book: Mutex::default(),
        })
    }

    /// The same refinery with other tanks and another jetty. It knows every hour that this one knows, because no unit changes.
    pub fn with_size(&self, size: Size) -> Self {
        Self {
            basis: site::basis(),
            built: self.built.clone(),
            opens: self.opens,
            usual: OnceLock::from(self.usual()),
            size,
            terms: OnceLock::new(),
            book: Mutex::new(self.book.lock().unwrap().clone()),
        }
    }

    /// The same refinery with a catalyst in its hydrotreater that is so many times as active. Everything else is as large as here.
    pub fn with_catalyst(&self, activity: f64) -> Self {
        let built = self.built.clone().map(|mut built| {
            built.bed.activity *= activity;
            built
        });
        Self {
            basis: site::basis(),
            built,
            opens: Setting::USUAL.heated(OPENS_AT),
            usual: OnceLock::from(self.usual()),
            size: self.size,
            terms: OnceLock::new(),
            book: Mutex::default(),
        }
    }

    /// The same refinery on another crude: its reformer's inlets are set so that its liquid holds as many aromatics as before (`site::suited`), and
    /// everything else stays as large as here. Nobody has measured such a refinery.
    pub fn with_crude(&self, crude: Arc<crudes::Assay>) -> Result<Self, String> {
        let known =
            "only the refinery itself can try another crude, and a file of kept hours is none";
        let built = self.built.as_ref().ok_or(known)?;
        let usual = site::run_in(&self.basis, Setting::USUAL.hour(), built);
        let aromatics = site::aromatics(&usual.map_err(|error| told(&error))?);
        let basis = site::basis_of(crude);
        let built = site::suited(&basis, built, aromatics).map_err(|error| told(&error))?;
        Ok(Self {
            basis,
            built: Some(built),
            opens: Setting::USUAL,
            usual: OnceLock::new(),
            size: self.size,
            terms: OnceLock::new(),
            book: Mutex::default(),
        })
    }

    /// Whether it can work out an hour that nobody has asked for yet.
    pub fn settles(&self) -> bool {
        self.built.is_some()
    }

    /// The hour under a setting. It is settled when somebody asks for it first, and a refusal is kept as well.
    pub fn at(&self, setting: Setting) -> Answer {
        if let Some(known) = self.book.lock().unwrap().get(&setting) {
            return known.clone();
        }
        let Some(mut built) = self.built.clone() else {
            let book = self.book.lock().unwrap();
            let runs = book.iter().filter(|(_, hour)| hour.is_ok());
            let runs: Vec<_> = runs.map(|(setting, _)| setting.to_string()).collect();
            let runs = runs.join(", ");
            return Err(
                format!("nobody worked this setting out beforehand. There are {runs}").into(),
            );
        };
        built.bed.inlet_k += f64::from(setting.inlet);
        let answer = Self::answer(Hour::settle(&self.basis, &built, setting));
        self.book.lock().unwrap().insert(setting, answer.clone());
        answer
    }

    /// What the refinery makes of a setting, as a player hears it.
    ///
    /// # Panics
    ///
    /// The hour broke a law of conservation. That is a defect of this program and no answer of a refinery, so no month may go on with it.
    pub fn answer(settled: Result<Hour, RunError<ExampleError>>) -> Answer {
        settled
            .map(Arc::new)
            .map_err(|error| match error.integrity_fault() {
                Some(fault) => panic!("{fault}"),
                None => told(&error).into(),
            })
    }

    pub fn usual(&self) -> Arc<Hour> {
        let runs = || self.at(Setting::USUAL).expect("the usual hour runs");
        self.usual.get_or_init(runs).clone()
    }

    /// Settle these at the same time, on one thread each.
    pub fn prepare(&self, settings: &[Setting]) {
        if self.built.is_none() {
            return;
        }
        std::thread::scope(|scope| {
            for &setting in settings {
                scope.spawn(move || self.at(setting));
            }
        });
    }

    pub fn layout(&self) -> &ComponentLayout {
        &self.basis.layout
    }

    pub fn mass_fg(&self, stock: &StreamInventory) -> u128 {
        let elements = stock
            .elements(&self.basis.layout)
            .expect("a stock of this refinery");
        let mass = self.basis.weights.mass_fg(&elements).expect("a small mass");
        u128::try_from(mass).expect("no stock weighs less than nothing")
    }

    /// `hours` times a stream, to the last quantum. It doubles for each binary digit of the hours, and adds the stream once more where the digit is a one.
    pub fn times(&self, stream: &ProcessStream, hours: u32) -> Result<ProcessStream, HourError> {
        let layout = &self.basis.layout;
        let mut inventory = StreamInventory::new(layout, [], []);
        for place in (0..u32::BITS - hours.leading_zeros()).rev() {
            let once = ((hours >> place) & 1 == 1).then(|| stream.inventory.clone());
            inventory = inventory.and_then(|half| {
                let feeds: Vec<_> = [half.clone(), half].into_iter().chain(once).collect();
                StreamInventory::mix(layout, &feeds)
            });
        }
        let enthalpy = TotalEnthalpy::sum(
            self.basis.caloric.reference(),
            &vec![stream.enthalpy; hours as usize],
        );
        match (inventory, enthalpy) {
            (Ok(inventory), Ok(enthalpy)) => Ok(ProcessStream {
                inventory,
                enthalpy,
            }),
            _ => Err(HourError::Overflow),
        }
    }

    /// How many hours this crude lasts, if it is a whole number of them.
    pub fn hours_of(&self, crude: &StreamInventory) -> Option<u32> {
        let usual = self.usual();
        let (ix, amount) = usual.crude().inventory.rows().iter().next()?;
        let there = crude.rows().get(ix).map_or(0, quanta);
        let hours = u32::try_from(there / quanta(amount)).ok()?;
        let same = self.times(usual.crude(), hours).ok()?;
        (same.inventory == *crude).then_some(hours)
    }
}

/// Nanomoles of a species, or micromoles of the first element that an oil has any of.
fn quanta(amount: &MaterialAmount) -> i128 {
    match amount {
        MaterialAmount::Species { umol, carry_nmol } => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol
            .iter()
            .find(|umol| **umol != 0)
            .map_or(0, |umol| i128::from(*umol)),
    }
}

/// Whole hours of the clock that end in the interval. However an interval is cut, its parts have as many as the whole.
pub fn hours_between(start: SimTimeNs, end: SimTimeNs) -> u32 {
    let hours = end.0.div_euclid(HOUR_NS) - start.0.div_euclid(HOUR_NS);
    u32::try_from(hours).unwrap_or(0)
}

#[derive(Debug, PartialEq, Eq)]
pub enum HourError {
    /// Another number of inlets, or something that was left from the interval before.
    Ports,
    NoInterval,
    /// The crude is not a whole number of hours.
    PartOfAnHour,
    /// More hours of crude than the interval has.
    TooFast {
        hours: u32,
        most: u32,
    },
    /// An inlet holds something else than so many hours of this setting take.
    Inlet(&'static str),
    /// Molecules changed by a part of a micromole.
    PartOfAMicromole,
    Overflow,
}

/// The refinery under one setting, for whole hours.
///
/// Its card of reactions lets every atom pass through one oil's account. So the audit proves that each element balances over the hours. It does not say
/// which reactions there were: each of the units inside was audited for that by its own card when the hour was settled.
pub struct Refinery<'a> {
    works: &'a Works,
    pub hour: Arc<Hour>,
    spec: KernelSpec,
    reactions: AttributedReactionCard,
}

impl<'a> Refinery<'a> {
    pub fn new(works: &'a Works, hour: Arc<Hour>) -> Self {
        let card = UnitCardRef {
            id: UnitCardId::parse("card:refinery:l1:from-crude@0.1.0").unwrap(),
            digest: hour.digest,
        };
        let through = site::heavy(*crudes::HEAVY.end());
        let reactions = reactions(works.layout(), &card, through).expect("an oil of this refinery");
        let spec = KernelSpec {
            card: EnergyCard::new(card, works.basis.caloric.reference(), 0).unwrap(),
            rung: Rung::L1,
            inlet_count: hour.comes.len(),
            outlet_count: hour.leaves.len(),
            holdup_count: 0,
            sink_count: 0,
        };
        Self {
            works,
            hour,
            spec,
            reactions,
        }
    }

    /// How far each reaction of the card went: what its account gained.
    fn extents(
        &self,
        inlets: &[ProcessStream],
        outlets: &[ProcessStream],
    ) -> Result<Vec<(u32, ReactionExtent)>, HourError> {
        let each = self.reactions.reactions().iter().map(|reaction| {
            let account = self.reactions.coordinates()[reaction.index as usize];
            let sum = |streams: &[ProcessStream]| {
                streams
                    .iter()
                    .map(|stream| held_nmol(&stream.inventory, account))
                    .sum::<i128>()
            };
            let gained = sum(outlets) - sum(inlets);
            if gained % 1000 != 0 {
                return Err(HourError::PartOfAMicromole);
            }
            let umol = i64::try_from(gained / 1000).map_err(|_| HourError::Overflow)?;
            Ok((reaction.index, ReactionExtent(umol)))
        });
        each.collect()
    }
}

fn held_nmol(stock: &StreamInventory, account: ReactionCoordinate) -> i128 {
    match account {
        ReactionCoordinate::Species(ix) => stock.rows().get(&ix).map_or(0, quanta),
        ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        } => match stock.rows().get(&component) {
            Some(MaterialAmount::Attributed { bulk_umol, .. }) => {
                let place = ELEMENTS.iter().position(|z| *z == atomic_number);
                place.map_or(0, |place| 1000 * i128::from(bulk_umol[place]))
            }
            _ => 0,
        },
    }
}

impl UnitKernel for Refinery<'_> {
    type Error = HourError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        _: &ComponentLayout,
        _: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, HourError> {
        Err(HourError::NoInterval)
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        _: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, HourError> {
        if !opening.is_empty() || inputs.len() != self.hour.comes.len() {
            return Err(HourError::Ports);
        }
        let hours = self
            .works
            .hours_of(&inputs[0].inventory)
            .ok_or(HourError::PartOfAnHour)?;
        let most = hours_between(start, end);
        if hours > most {
            return Err(HourError::TooFast { hours, most });
        }
        for (came, (name, each)) in inputs.iter().zip(&self.hour.comes) {
            if *came != self.works.times(each, hours)? {
                return Err(HourError::Inlet(name));
            }
        }
        let outlets = self
            .hour
            .leaves
            .iter()
            .map(|(_, each)| self.works.times(each, hours));
        let mut output = KernelOutput::transfer(outlets.collect::<Result<_, _>>()?);
        output.heat_into_unit_j = self
            .hour
            .heat_j
            .checked_mul(i64::from(hours))
            .ok_or(HourError::Overflow)?;
        let (ran, most) = (f64::from(hours), f64::from(most));
        let whole = LimitUse::at_most("hours-run", "hours that it ran", ran, most);
        output.limits = vec![whole];
        output.reaction_extents = self.extents(inputs, &output.outlets)?;
        Ok(output)
    }

    fn molecular_model<'b>(&'b self, output: &'b KernelOutput) -> MolecularModel<'b> {
        MolecularModel::AttributedReactions {
            card: &self.reactions,
            extents: &output.reaction_extents,
        }
    }
}
