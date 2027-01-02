//! G-XT-03:M1 (§66.10, BD-360): does the laboratory keep apart what different methods say of one fuel, and does it predict before it knows?
//!
//! The fuels are blended by `forl-tankage`'s movement ledger, which `forl-lab` may not know, so the two meet here. The gate looks at the honest laboratory
//! and at five others, each of which is wrong in one place. It has to pass the first, and to say of each other one what is wrong with it.

#[path = "../../forl-lab/tests/support/mod.rs"]
mod support;

use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_claim::{Additive, Claim, MethodObservable, MethodStandard, SampleConditioning};
use forl_lab::protocol::{CetaneIndex, DryVapour, EngineNumber};
use forl_lab::{
    Estimate, Inputs, LabError, LabModelCard, Laboratory, PredictionReceipt, ProtocolModel, Sample,
    SealBook, VirtualLab,
};
use forl_stream::{MaterialAmount, StreamInventory};
use forl_tankage::{
    BlendDraw, Divider, DrawFraction, ElementMassFractionLimit, ElementQualitySpec, Executor,
    Lineup, LineupId, MassEnvelope, MovementId, MovementLedger, NodeRef, Order, OriginPolicy,
    SegClassId, SegregationRegistry, TankContents, TankFarm, TankId, TankSeed, TankService,
    TankSpec, ValuationPolicyRef,
};
use forl_types::{PassportId, QuadTemporalStamp, SimTimeNs, TimeAxis, WorldId};
use std::collections::{BTreeMap, BTreeSet};
use support::*;

/// How many tons of what.
type Stock = Option<(&'static str, f64)>;
/// A tank that is drawn from, with how many parts drawn and how many left.
type Drawn = (&'static str, u64, u64);

/// A tank, the class of its oil, and what is in it at first.
const TANKS: [(&str, &str, Stock); 6] = [
    ("TK-1", "gasoline", Some(("n-pentane", 400.0))),
    ("TK-2", "gasoline", Some(("iso-octane", 1_200.0))),
    ("TK-3", "gasoline", None),
    ("TK-4", "diesel", Some(("straight-run", 900.0))),
    ("TK-5", "diesel", Some(("cycle-oil", 500.0))),
    ("TK-6", "diesel", None),
];
/// Which tank is filled, and from which two.
const RECIPES: [(&str, [Drawn; 2]); 2] = [
    ("TK-3", [("TK-1", 3, 1), ("TK-2", 1, 7)]),
    ("TK-6", [("TK-4", 1, 2), ("TK-5", 1, 4)]),
];
const HOUR: i64 = 3_600_000_000_000;
/// When the blends are there.
const BLENDED: i64 = HOUR;
/// When the laboratory answers.
const ANSWERED: SimTimeNs = SimTimeNs(25 * HOUR);

fn tank(name: &str) -> TankId {
    TankId::parse(&format!("fixture/{name}")).unwrap()
}

/// So many tons of a liquid. Its atoms are whole µmol, so its mass is not the round number to the last digit.
fn tons(components: &Components, name: &str, tons: f64) -> StreamInventory {
    let (ix, one) = components.of(name);
    let [carbon, hydrogen] = one.atoms;
    let umol = tons * 1e12 / (12.011 * carbon + 1.008 * hydrogen);
    let amount = if one.engine.is_some() {
        let [carbon, hydrogen] = one.atoms.map(|atoms| (umol * atoms) as i64);
        MaterialAmount::Attributed {
            bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
            ash_ug: 0,
        }
    } else {
        MaterialAmount::Species {
            umol: umol as i64,
            carry_nmol: 0,
        }
    };
    StreamInventory::new(&components.layout, [(ix, amount)], []).unwrap()
}

/// What a tank holds, and what went into it in litres.
struct Held {
    stream: StreamInventory,
    parts: Vec<(&'static str, f64)>,
}

/// The farm after both blends.
struct Site {
    components: Components,
    tanks: BTreeMap<&'static str, Held>,
    /// The lines of the fixture that these blends are.
    written: Vec<String>,
}

/// All atoms of a farm, by their number.
fn atoms(farm: &TankFarm<'_>, components: &Components) -> Vec<i128> {
    let mut all = vec![0; 119];
    for tank in farm.tanks().values() {
        let elements = tank.contents().inventory().elements(&components.layout);
        for (sum, atoms) in all.iter_mut().zip(elements.unwrap().atoms_nmol) {
            *sum += atoms;
        }
    }
    all
}

impl Site {
    fn blended() -> Self {
        let components = Components::read();
        let class = |name| SegClassId::parse(name).unwrap();
        let seeds = TANKS.map(|(name, oil, stock)| TankSeed {
            spec: TankSpec {
                id: tank(name),
                service: TankService::Product,
                segregation: class(oil),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: 2_000 * 10_u128.pow(21),
                },
            },
            contents: TankContents::plain(match stock {
                Some((liquid, amount)) => tons(&components, liquid, amount),
                None => StreamInventory::new(&components.layout, [], []).unwrap(),
            }),
        });
        let classes = ["gasoline", "diesel"].map(class);
        let routes = classes.clone().map(|one| (one.clone(), one));
        let mut farm = TankFarm::new(
            &components.layout,
            &components.weights,
            SegregationRegistry::new(classes, routes).unwrap(),
            OriginPolicy {
                retention_numerator: 1,
                retention_denominator: 100,
                max_entries: 16,
            },
            seeds.into(),
        )
        .unwrap();

        let lineup = |from: &str, to: &str| LineupId::parse(&format!("{from}-to-{to}")).unwrap();
        let lineups = RECIPES.iter().flat_map(|(to, draws)| {
            let (_, oil, _) = TANKS.iter().find(|one| one.0 == *to).unwrap();
            draws.iter().map(move |(from, ..)| {
                let [from_tank, to_tank] = [*from, *to].map(|name| NodeRef::Tank(tank(name)));
                let way = Lineup {
                    from: from_tank,
                    to: to_tank,
                    class: class(oil),
                };
                (lineup(from, to), way)
            })
        });
        let mut ledger = MovementLedger::new(lineups.collect());
        let world = TimeAxis::Sim(WorldId::parse("bd-360-gate").unwrap());
        let [from, to] = [0, BLENDED].map(SimTimeNs);
        let stamp = QuadTemporalStamp::new(world, (from, to), None, to, to, None).unwrap();
        // Any oil passes: the limits of a fuel are not what this gate asks for.
        let anything = ElementQualitySpec::new(vec![ElementMassFractionLimit {
            passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
            element: 16,
            maximum_numerator: 1,
            maximum_denominator: 1,
        }]);
        let anything = anything.unwrap();
        let by = Divider {
            allocator: &IntegerApportioner,
            digest: ApportionmentReceipt::digest_all,
        };
        let price = ValuationPolicyRef::parse("standard-cost").unwrap();

        let before = atoms(&farm, &components);
        for (to, draws) in RECIPES {
            let draws = draws.map(|(from, drawn, left)| {
                let order = Order {
                    id: MovementId::parse(&format!("blend/{from}/{to}")).unwrap(),
                    lineup: lineup(from, to),
                    executed_by: Executor::Schedule,
                    stamp: stamp.clone(),
                };
                let source = tank(from);
                let fraction = DrawFraction::new(drawn, left).unwrap();
                (order, BlendDraw { source, fraction })
            });
            let done = ledger.blend(&mut farm, draws.into(), &tank(to), &anything, &by, &price);
            done.unwrap();
        }
        assert_eq!(atoms(&farm, &components), before, "atoms were made or lost");

        let (mut tanks, mut written) = (BTreeMap::new(), Vec::new());
        for (name, _, stock) in TANKS {
            let stream = farm.tank(&tank(name)).unwrap().contents().inventory();
            let mut parts = Vec::new();
            for entry in ledger.entries() {
                let movement = entry.movement();
                if movement.to != NodeRef::Tank(tank(name)) {
                    continue;
                }
                let came = movement.amount.inventory();
                let (component, kg) = components.kilograms(came).next().unwrap();
                // In whole millilitres, as the fixture has them.
                let litres = (kg / component.liquid.kg_m3 * 1e6).round() / 1e3;
                let (ix, _) = components.of(component.name);
                let amount = support::written(came.rows().get(&ix).unwrap());
                let digest = stream.digest();
                let entry = forl_types::Digest32::of_content(&entry.record());
                let component = component.name;
                parts.push((component, litres));
                written.push(format!(
                    "{name}\t{component}\t{litres}\t{amount}\t{digest}\t{entry}"
                ));
            }
            if let Some((liquid, _)) = stock {
                parts.push((liquid, 1.0));
            }
            let stream = stream.clone();
            tanks.insert(name, Held { stream, parts });
        }
        Self {
            components,
            tanks,
            written,
        }
    }

    fn sample(&self, tank: &str) -> Sample<'_> {
        let held = &self.tanks[tank];
        self.components.drawn(tank, &held.stream, &held.parts)
    }
}

/// What a model reports instead of its honest number.
type Twist = fn(&Inputs, &SampleConditioning, f64) -> f64;

struct Twisted {
    model: Box<dyn ProtocolModel>,
    twist: Twist,
}

impl ProtocolModel for Twisted {
    fn card(&self) -> &LabModelCard {
        self.model.card()
    }

    fn read(&self, sample: &Sample<'_>) -> Result<Inputs, LabError> {
        self.model.read(sample)
    }

    fn report(&self, inputs: &Inputs, sample: &SampleConditioning) -> Result<Estimate, LabError> {
        let honest = self.model.report(inputs, sample)?;
        let value = (self.twist)(inputs, sample, honest.value);
        Ok(Estimate { value, ..honest })
    }
}

/// A laboratory that the gate looks at.
struct Bench {
    name: &'static str,
    twist: Option<(MethodStandard, Twist)>,
    /// Whether it reads in the table of methods for which samples one is not made.
    reads_exclusions: bool,
    /// When it seals its predictions.
    sealed: SimTimeNs,
    /// The clauses that it fails.
    fails: &'static [&'static str],
}

const HONEST: Bench = Bench {
    name: "honest",
    twist: None,
    reads_exclusions: true,
    sealed: SimTimeNs(2 * HOUR),
    fails: &[],
};
/// §66.10 names the first three that are wrong for this phase. The other two show that the last two clauses can fail as well.
const PLANTED: [Bench; 5] = [
    Bench {
        name: "the equilibrium pressure as the dry equivalent",
        twist: Some((MethodStandard::AstmD5191, |inputs, _, _| {
            inputs[DryVapour::EQUILIBRIUM]
        })),
        fails: &["dry_equivalent_is_no_equilibrium_pressure"],
        ..HONEST
    },
    Bench {
        name: "an index that rises with the improver",
        twist: Some((MethodStandard::AstmD4737ProcA, |_, sample, honest| {
            honest + 3.0 * f64::from(u8::from(sample.holds.contains(&Additive::CetaneImprover)))
        })),
        fails: &["improver_moves_only_the_engine_numbers"],
        ..HONEST
    },
    Bench {
        name: "a receipt that is sealed when the result is there",
        sealed: ANSWERED,
        fails: &["sealed_before_the_result"],
        ..HONEST
    },
    Bench {
        name: "a table of methods without what they are not for",
        reads_exclusions: false,
        fails: &[
            "improver_moves_only_the_engine_numbers",
            "no_index_for_biodiesel",
        ],
        ..HONEST
    },
    Bench {
        name: "an index that is a little off",
        twist: Some((MethodStandard::AstmD4737ProcA, |_, _, honest| {
            honest + 0.0015
        })),
        fails: &["registered_answers_are_met"],
        ..HONEST
    },
];

const ENGINES: [MethodStandard; 2] = [MethodStandard::AstmD613, MethodStandard::AstmD6890];

impl Bench {
    /// The model of a method, which is twisted if this bench twists that method.
    fn model(&self, honest: Box<dyn ProtocolModel>) -> Box<dyn ProtocolModel> {
        let standard = honest.card().method.standard();
        match self.twist {
            Some((twisted, twist)) if twisted == standard => Box::new(Twisted {
                model: honest,
                twist,
            }),
            _ => honest,
        }
    }

    fn index(&self, components: &Components) -> Box<dyn ProtocolModel> {
        let d4737 = method(MethodStandard::AstmD4737ProcA);
        self.model(Box::new(
            CetaneIndex::of_cuts(d4737, components.liquids()).unwrap(),
        ))
    }

    fn lab(&self, components: &Components) -> Laboratory {
        let d5191 = method(MethodStandard::AstmD5191);
        let vapour = DryVapour::new(d5191, components.liquids()).unwrap();
        let mut models = vec![self.model(Box::new(vapour)), self.index(components)];
        for engine in ENGINES {
            models.push(self.model(Box::new(EngineNumber::new(method(engine)).unwrap())));
        }
        lab_that(models, self.reads_exclusions)
    }

    fn says(
        &self,
        site: &Site,
        sample: &Sample<'_>,
        standard: MethodStandard,
    ) -> Claim<MethodObservable> {
        let lab = self.lab(&site.components);
        lab.predict(sample, &key(standard)).unwrap()
    }

    /// What each of the four methods says of the gasoline or of the diesel, and of which tank.
    fn all_four(&self, site: &Site) -> [(&'static str, Claim<MethodObservable>); 4] {
        [
            ("TK-3", MethodStandard::AstmD5191),
            ("TK-6", MethodStandard::AstmD4737ProcA),
            ("TK-6", ENGINES[0]),
            ("TK-6", ENGINES[1]),
        ]
        .map(|(tank, standard)| (tank, self.says(site, &site.sample(tank), standard)))
    }

    /// The clauses that it does not meet.
    fn failed(&self, site: &Site) -> Vec<&'static str> {
        let fails = CLAUSES.iter().filter(|(_, holds)| !holds(self, site));
        fails.map(|(name, _)| *name).collect()
    }
}

/// What the gate asks for. `true` if the laboratory does it.
type Clause = fn(&Bench, &Site) -> bool;
const CLAUSES: [(&str, Clause); 6] = [
    ("dry_equivalent_is_no_equilibrium_pressure", dry_equivalent),
    ("each_method_has_a_key_of_its_own", own_keys),
    ("improver_moves_only_the_engine_numbers", improver),
    ("no_index_for_biodiesel", biodiesel),
    ("sealed_before_the_result", sealed),
    ("registered_answers_are_met", registered_answers),
];

/// Two pure liquids come out within the limits by which a laboratory checks itself, and the blend's number is not the pressure that it started from.
fn dry_equivalent(bench: &Bench, site: &Site) -> bool {
    let controls = measured(CONTROLS);
    let checked = [("TK-1", "n-pentane"), ("TK-2", "2,2,4-trimethylpentane")];
    let inside = checked.into_iter().all(|(tank, name)| {
        let row = controls.iter().find(|row| row["liquid"] == name).unwrap();
        let [low, high] = ["low_psia", "high_psia"].map(|end| number(row, end) * KPA_PER_PSI);
        let says = bench.says(site, &site.sample(tank), MethodStandard::AstmD5191);
        (low..=high).contains(&total(value(&says)))
    });
    let blend = site.sample("TK-3");
    let equilibrium = blend.known[DryVapour::EQUILIBRIUM].value;
    let says = value(&bench.says(site, &blend, MethodStandard::AstmD5191));
    inside && (says - equilibrium).abs() > 1.0
}

/// No number of one method is taken for that of another: 113 `method_observable_mismatch`.
fn own_keys(bench: &Bench, site: &Site) -> bool {
    let all = bench.all_four(site);
    let keys: BTreeSet<_> = all.iter().map(|(_, one)| &*one.body().prop_key).collect();
    let apart = all.iter().enumerate().all(|(at, (_, claim))| {
        all.iter().enumerate().all(|(other, (_, against))| {
            match claim.body().value.under(against.body().value.key()) {
                Ok(_) => at == other,
                Err(error) => at != other && refused(&LabError::from(error)) == MISMATCH,
            }
        })
    });
    keys.len() == all.len() && apart
}

/// A dose of improver raises both engine numbers. The method of the index is not for such a fuel, and the index itself does not know of the dose.
fn improver(bench: &Bench, site: &Site) -> bool {
    let plain = site.sample("TK-6");
    let mut dosed = plain.clone();
    dosed.conditioning.holds.insert(Additive::CetaneImprover);
    dosed.known.extend(known([(EngineNumber::IMPROVER, 0.05)]));
    let index = MethodStandard::AstmD4737ProcA;
    let rise = |standard| {
        value(&bench.says(site, &dosed, standard)) - value(&bench.says(site, &plain, standard))
    };
    let model = bench.index(&site.components);
    let of = |sample: &Sample<'_>| {
        let inputs = model.read(sample).unwrap();
        model.report(&inputs, &sample.conditioning).unwrap().value
    };
    ENGINES.into_iter().all(|engine| rise(engine) > 1.0)
        && number_of(&bench.says(site, &plain, index)).is_some()
        && number_of(&bench.says(site, &dosed, index)).is_none()
        && of(&dosed) == of(&plain)
}

fn biodiesel(bench: &Bench, site: &Site) -> bool {
    let mut sample = site.sample("TK-6");
    sample.conditioning.holds.insert(Additive::Biodiesel);
    number_of(&bench.says(site, &sample, MethodStandard::AstmD4737ProcA)).is_none()
}

/// Every prediction stands in the book of seals before its result is there. An early time on a receipt that the book never saw counts for nothing, and
/// neither does the result of another sample.
fn sealed(bench: &Bench, site: &Site) -> bool {
    let mut book = SealBook::default();
    bench.all_four(site).iter().all(|(tank, claim)| {
        let receipt = book.seal(claim, bench.sealed).unwrap();
        let other = SealBook::default().seal(claim, SimTimeNs(HOUR)).unwrap();
        let came = |sample: &str| {
            let key = claim.body().value.key().clone();
            result(key, &format!("{tank}.{sample}"), value(claim) + 0.4)
        };
        let late = |receipt: &PredictionReceipt, came: &MethodObservable| {
            let refusal = book.against(receipt, came, ANSWERED);
            refusal.is_err_and(|error| refused(&error) == LATE)
        };
        book.against(&receipt, &came("S1"), ANSWERED).is_ok()
            && late(&other, &came("S1"))
            && late(&receipt, &came("S2"))
    })
}

/// ORC-09: both indices that the register of oracles has, each as near as it asks for.
fn registered_answers(bench: &Bench, site: &Site) -> bool {
    let d4737 = || method(MethodStandard::AstmD4737ProcA);
    [0, 1].into_iter().all(|case| {
        let (numbers, wanted, width) = registered(case);
        let model = bench.model(Box::new(CetaneIndex::of_measured(d4737()).unwrap()));
        let sample = Sample {
            known: distilled(numbers),
            ..site.sample("TK-6")
        };
        let lab = lab_that(vec![model], bench.reads_exclusions);
        let says = lab.predict(&sample, &key(MethodStandard::AstmD4737ProcA));
        (value(&says.unwrap()) - wanted).abs() <= width
    })
}

/// The blends that `forl-lab`'s own tests read are those that the ledger makes. Where they are not, the message is the file as it has to be.
#[test]
fn ledger_blends_match_fixtures() {
    let made = Site::blended().written.join("\n");
    let head: Vec<_> = BLENDS
        .lines()
        .take_while(|line| line.starts_with('#') || line.starts_with("tank\t"))
        .collect();
    let wanted = format!("{}\n{made}\n", head.join("\n"));
    assert!(BLENDS == wanted, "blends.tsv has to be:\n{wanted}");
}

/// The gate's run. Its verdict is on the honest laboratory. It fails as a test only if it cannot tell a wrong one.
#[test]
fn gate_run_recorded_observed() {
    let site = Site::blended();
    for bench in &PLANTED {
        let found = bench.failed(&site);
        println!(
            "case {{\"planted\": \"{}\", \"fails\": {found:?}}}",
            bench.name
        );
        assert_eq!(found, bench.fails, "{}", bench.name);
    }
    for (name, holds) in CLAUSES {
        println!(
            "case {{\"clause\": \"{name}\", \"holds\": {}}}",
            holds(&HONEST, &site)
        );
    }
}

#[test]
fn the_honest_laboratory_passes() {
    let site = Site::blended();
    assert_eq!(HONEST.failed(&site), [""; 0]);
    for (tank, claim) in HONEST.all_four(&site) {
        let key = &claim.body().prop_key;
        let says = value(&claim);
        println!("case {{\"tank\": \"{tank}\", \"key\": \"{key}\", \"says\": {says:.3}}}");
    }
}
