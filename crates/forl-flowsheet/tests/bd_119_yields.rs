//! A vector of yields closes on any oil, atom by atom, or is refused (BD-119).
//!
//! numbers: invented (the plants' vectors have their tests in forl-archetype)

use forl_balance::closure::StepMaterials;
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::*;
use forl_flowsheet::yields::{
    Holds, Hydrogen, Oxygen, Product, YieldError, YieldKernel, YieldOperation, YieldRun,
    YieldVector,
};
use forl_unitops::l0::{
    DeltaBaseFraction, L0ConversionError, L0Credit, L0Mode, L0Variable, delta_base,
};
use std::collections::BTreeMap;

const H2: ComponentIx = ComponentIx(0);
const CH4: ComponentIx = ComponentIx(1);
const H2S: ComponentIx = ComponentIx(2);
const NH3: ComponentIx = ComponentIx(3);
const FEED: ComponentIx = ComponentIx(4);
const LIGHT: ComponentIx = ComponentIx(5);
const HEAVY: ComponentIx = ComponentIx(6);
const O2: ComponentIx = ComponentIx(7);
const WATER: ComponentIx = ComponentIx(8);
/// Of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium, in grams.
const GRAMS: [f64; 7] = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
const ATOMIC: [u8; 7] = [6, 1, 16, 7, 8, 28, 23];

struct Lab {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

fn lab() -> Lab {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("forl.bd-119.fixture", b"v1"),
    };
    let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    let cut = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let slots = vec![
        (H2, molecule("H2", vec![(1, 2)])),
        (CH4, molecule("CH4", vec![(1, 4), (6, 1)])),
        (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
        (NH3, molecule("NH3", vec![(1, 3), (7, 1)])),
        (FEED, cut("feed")),
        (LIGHT, cut("light")),
        (HEAVY, cut("heavy")),
        (O2, molecule("O2", vec![(8, 2)])),
        (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
    ];
    let layout = ComponentLayout::new(revision.clone(), slots).unwrap();
    let mut weights: Vec<_> = (ATOMIC.iter().zip(GRAMS))
        .map(|(&z, grams)| (z, (grams * 1e6).round() as i64))
        .collect();
    weights.sort();
    let weights = AtomicWeights::new(revision.digest, &weights).unwrap();
    let reference = EnthalpyReferenceId(Digest32::of("forl.bd-119.reference", b"v1"));
    let card = |at: f64| {
        let law = CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: -1e5 * at,
            vaporization_at_reference_j_per_kg: 0.0,
            liquid_cp_j_per_kg_k: 2000.0,
            vapor_cp_j_per_kg_k: 2000.0,
        };
        let domain = CaloricDomain {
            minimum_temperature_k: 250.0,
            maximum_temperature_k: 750.0,
            minimum_pressure_pa: 1e5,
            maximum_pressure_pa: 2e7,
        };
        CaloricCard::new(reference, law, domain).unwrap()
    };
    let cards = (0..9).map(|ix| (ComponentIx(ix), card(f64::from(ix))));
    let caloric =
        CaloricPackage::new(&layout, reference, cards.collect(), BTreeMap::new()).unwrap();
    Lab {
        layout,
        weights,
        caloric,
    }
}

impl Lab {
    fn card(&self) -> EnergyCard {
        let id = UnitCardId::parse("card:hcu:l0:invented@1.0.0").unwrap();
        let digest = Digest32::of("forl.bd-119.card", b"v1");
        EnergyCard::new(UnitCardRef { id, digest }, self.caloric.reference(), 0).unwrap()
    }

    fn stream(&self, rows: Vec<(ComponentIx, MaterialAmount)>) -> ProcessStream {
        let inventory = StreamInventory::new(&self.layout, rows, []).unwrap();
        let (weights, phase) = (&self.weights, CaloricPhase::Liquid);
        let priced = self
            .caloric
            .evaluate(&self.layout, &inventory, weights, 320.0, 1e5, phase);
        ProcessStream {
            inventory,
            enthalpy: priced.unwrap().enthalpy,
        }
    }

    /// Kilograms of each element in an hour.
    fn oil(&self, kilograms: [f64; 7]) -> ProcessStream {
        let umol = |i: usize| (kilograms[i] / GRAMS[i] * 1e9).round() as i64;
        self.stream(vec![(FEED, oil(std::array::from_fn(umol)))])
    }

    fn gas(&self, umol: i64) -> ProcessStream {
        let carry_nmol = 0;
        self.stream(vec![(H2, MaterialAmount::Species { umol, carry_nmol })])
    }

    fn air(&self, umol: i64) -> ProcessStream {
        let carry_nmol = 0;
        self.stream(vec![(O2, MaterialAmount::Species { umol, carry_nmol })])
    }

    fn kernel(
        &self,
        vector: YieldVector,
        inputs: &[(&str, f64)],
    ) -> Result<YieldKernel<'_>, YieldError> {
        let operation = YieldOperation {
            mode: "usual".into(),
            inputs: inputs.iter().map(|&(k, v)| (k.to_owned(), v)).collect(),
            kelvin: 320.0,
            pascal: 1e5,
        };
        let (weights, caloric) = (&self.weights, &self.caloric);
        YieldKernel::new(
            &self.card(),
            &self.layout,
            vector,
            operation,
            weights,
            caloric,
        )
    }

    fn run(&self, vector: YieldVector, inlets: &[ProcessStream]) -> Result<YieldRun, YieldError> {
        let kernel = self.kernel(vector, &[])?;
        kernel.evaluate_with_report(&self.layout, inlets, &[])
    }

    /// Every atom, every joule and every receipt, and the network's own replay of the reactions.
    fn audit(&self, kernel: &YieldKernel, inlets: &[ProcessStream], run: &YieldRun) {
        let atoms = |streams: &[ProcessStream]| {
            let mut all = [0_i128; 119];
            for stream in streams {
                let held = stream.inventory.elements(&self.layout).unwrap();
                for (all, held) in all.iter_mut().zip(held.atoms_nmol) {
                    *all += held;
                }
            }
            all
        };
        let out = &run.output.outlets;
        assert_eq!(atoms(inlets), atoms(out));
        let joules = |streams: &[ProcessStream]| -> i128 {
            let reference = self.caloric.reference();
            let each = streams.iter().map(|s| s.flow_enthalpy_on(reference));
            each.map(|joules| i128::from(joules.unwrap())).sum()
        };
        let heat = i128::from(run.output.heat_into_unit_j);
        assert_eq!(joules(inlets) + heat, joules(out));
        let MolecularModel::AttributedReactions { card, extents } =
            kernel.molecular_model(&run.output)
        else {
            panic!("these products are other components than the oil");
        };
        let of = |streams: &[ProcessStream]| -> Vec<StreamInventory> {
            streams.iter().map(|s| s.inventory.clone()).collect()
        };
        let (inflows, outflows) = (of(inlets), of(out));
        let step = StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            holdup_before: &[],
            holdup_after: &[],
            sinks: &[],
        };
        card.audit_materials(&self.layout, &step, extents).unwrap();
        for receipt in &run.output.apportionment_receipts {
            let split = forl_balance::IntegerApportioner;
            use forl_basis::ExactApportioner;
            let again = split.apportion(receipt.column, receipt.total, &receipt.recipients);
            assert!(receipt.verify(&again.unwrap().amounts));
        }
    }
}

fn oil(bulk_umol: [i64; 7]) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    }
}

fn line(base: f64, slopes: &[(&str, f64)]) -> DeltaBaseFraction {
    let slopes = slopes.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
    DeltaBaseFraction { base, slopes }
}

fn mode(lines: Vec<DeltaBaseFraction>) -> BTreeMap<String, L0Mode> {
    let usual = L0Mode {
        name: "usual".into(),
        conversions: (0..).zip(lines).collect(),
    };
    BTreeMap::from([("usual".into(), usual)])
}

fn product(name: &str, component: ComponentIx, holds: Holds) -> Product {
    Product {
        name: name.into(),
        component,
        holds,
    }
}

/// 100 kg of oil take up hydrogen and become 2 kg of methane, 40 kg of a light oil and the rest. Nine tenths of the sulfur and half of the nitrogen leave.
fn cracker() -> YieldVector {
    let products = vec![
        product("gas", CH4, Holds::Molecules),
        product("hydrogen sulfide", H2S, Holds::Takes(2)),
        product("ammonia", NH3, Holds::Takes(3)),
        product(
            "light",
            LIGHT,
            Holds::Oil {
                hydrogen: 15.0,
                beside: [1.0, 1.0, 1.0, 0.0, 0.0],
            },
        ),
        product(
            "heavy",
            HEAVY,
            Holds::Oil {
                hydrogen: 13.0,
                beside: [3.0, 3.0, 1.0, 1.0, 1.0],
            },
        ),
    ];
    let lines = [2.0, 90.0, 50.0, 40.0, 58.0].map(|base| line(base, &[]));
    YieldVector {
        variables: BTreeMap::new(),
        modes: mode(lines.into()),
        products,
        hydrogen: Some(Hydrogen {
            component: H2,
            takes: [0.0, 5.0],
        }),
        oxygen: None,
        closes_within: 1.0,
    }
}

/// 1,000 kg with 12 wt% of hydrogen, 2 of sulfur, 0.2 of nitrogen and a little of both metals.
const OIL: [f64; 7] = [857.9, 120.0, 20.0, 2.0, 0.0, 0.03, 0.07];

fn bulk(stream: &ProcessStream, component: ComponentIx) -> [i64; 7] {
    match stream.inventory.rows()[&component] {
        MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol,
        other => panic!("{other:?}"),
    }
}

fn molecules(stream: &ProcessStream, component: ComponentIx) -> i64 {
    match stream.inventory.rows()[&component] {
        MaterialAmount::Species { umol, .. } => umol,
        other => panic!("{other:?}"),
    }
}

/// O-10 of the plan: 8.1 with the columns 1.0 and 3.6 at the activities 1 and 0.5 is 10.9.
#[test]
fn o_10_comes_out_exactly() {
    let measured = |name: &str| L0Variable {
        name: name.into(),
        reference: 0.0,
        bounds: [0.0, 1.0],
    };
    let variables = ["api", "watson"].map(|name| (name.to_owned(), measured(name)));
    let (variables, modes) = (
        BTreeMap::from(variables),
        mode(vec![line(8.1, &[("watson", 1.0), ("api", 3.6)])]),
    );
    let at = |watson: f64, api: f64| {
        let inputs = BTreeMap::from([("watson".to_owned(), watson), ("api".to_owned(), api)]);
        delta_base(&variables, &modes["usual"], &inputs)
    };
    assert_eq!(at(1.0, 0.5).unwrap()[&0], 10.9);
    assert_eq!(at(0.0, 0.0).unwrap()[&0], 8.1);
    // Beyond what was measured nothing is told.
    let beyond = at(1.0, 1.001).unwrap_err();
    assert!(matches!(beyond, L0ConversionError::OutsideDomain { .. }));
    assert_eq!(beyond.refusal_code(), Some(106));
}

/// A line starts from the oil that the vector was measured with, and not from nothing.
#[test]
fn a_slope_counts_from_the_oil_that_was_measured() {
    let gravity = L0Variable {
        name: "api".into(),
        reference: 22.0,
        bounds: [20.0, 30.0],
    };
    let variables = BTreeMap::from([("api".to_owned(), gravity)]);
    let modes = mode(vec![line(8.0, &[("api", 0.25)])]);
    for (api, by_hand) in [(22.0, 8.0), (30.0, 10.0), (20.0, 7.5)] {
        let inputs = BTreeMap::from([("api".to_owned(), api)]);
        let told = delta_base(&variables, &modes["usual"], &inputs).unwrap();
        assert_eq!(told[&0], by_hand);
    }
}

/// Each number here is worked out by hand from the vector.
#[test]
fn an_oil_becomes_what_its_vector_says_and_takes_up_what_the_atoms_miss() {
    let lab = lab();
    let inlets = [lab.oil(OIL), lab.gas(20_000_000_000)];
    let kernel = lab.kernel(cracker(), &[]).unwrap();
    let run = kernel
        .evaluate_with_report(&lab.layout, &inlets, &[])
        .unwrap();
    lab.audit(&kernel, &inlets, &run);
    assert_eq!(kernel.spec().rung, Rung::L0);
    assert_eq!(run.credit, L0Credit::DecisionOnly);
    let [gas, light, heavy] = run.output.outlets.as_slice() else {
        panic!("gas and two oils");
    };
    let near = |found: f64, by_hand: f64| {
        assert!((found / by_hand - 1.0).abs() < 1e-6, "{found} {by_hand}");
    };
    // 20 kg of methane, and 18 of the 20 kg of sulfur.
    near(molecules(gas, CH4) as f64, 20.0 / 16.043 * 1e9);
    near(molecules(gas, H2S) as f64, 18.0 / 32.06 * 1e9);
    near(molecules(gas, NH3) as f64, 1.0 / 14.007 * 1e9);
    // A kilogram of the heavy oil gets three times the sulfur of the light one: 400 parts beside 1,740.
    let (light, heavy) = (bulk(light, LIGHT), bulk(heavy, HEAVY));
    near(light[2] as f64, 2.0 * 400.0 / 2140.0 / 32.06 * 1e9);
    assert_eq!((light[5], light[6]), (0, 0));
    near(heavy[5] as f64, 0.03 / 58.693 * 1e9);
    // Fifteen kilograms of hydrogen in a hundred of the light oil, whatever its weight came to.
    let weight = |held: [i64; 7]| -> f64 {
        let each = held.iter().zip(GRAMS);
        each.map(|(&umol, grams)| umol as f64 * grams / 1e9).sum()
    };
    let wt = |held: [i64; 7]| held[1] as f64 * GRAMS[1] / 1e9 / weight(held);
    assert!((wt(light) - 0.15).abs() < 2e-5, "{}", wt(light));
    assert!((wt(heavy) - 0.13).abs() < 2e-5, "{}", wt(heavy));
    // The hydrogen that went: what all products hold, less what the oil brought.
    let taken = 20_000_000_000 - molecules(gas, H2);
    let held = weight(light) * wt(light)
        + weight(heavy) * wt(heavy)
        + 20.0 * 4.0 * 1.008 / 16.043
        + 18.0 * 2.0 * 1.008 / 32.06
        + 3.0 * 1.008 / 14.007;
    near(taken as f64, (held - 120.0) / 2.016 * 1e9);
    near(run.hydrogen, (held - 120.0) / 10.0);
    // The oils' weights follow from the carbon, and the run says how far that is from the vector.
    for (made, held) in run.made[3..].iter().zip([light, heavy]) {
        near(made.made, weight(held) / 10.0);
        assert!(made.off().abs() < 1.0, "{made:?}");
    }
    assert_eq!(run.made[3].told, 40.0);
    // Both limits say what came out, and each of the seven splits has its receipt: what the gases take of sulfur and of nitrogen, and how the oils share the
    // rest of both, the two metals and the carbon.
    let used: Vec<_> = (run.output.limits.iter())
        .map(|limit| (limit.name, limit.value()))
        .collect();
    let most = (run.made.iter()).fold(0.0_f64, |most, one| most.max(one.off().abs()));
    assert!(most > 0.0);
    assert_eq!(
        used,
        [("off-balance", most), ("hydrogen-uptake", run.hydrogen)]
    );
    assert_eq!(run.output.apportionment_receipts.len(), 7);
}

#[test]
fn without_a_stream_of_hydrogen_the_oils_share_what_there_is() {
    let lab = lab();
    let vector = YieldVector {
        hydrogen: None,
        oxygen: None,
        closes_within: 3.0,
        ..cracker()
    };
    let inlets = [lab.oil(OIL)];
    let kernel = lab.kernel(vector, &[]).unwrap();
    let run = kernel
        .evaluate_with_report(&lab.layout, &inlets, &[])
        .unwrap();
    lab.audit(&kernel, &inlets, &run);
    assert_eq!(run.hydrogen, 0.0);
    assert!(!run.output.outlets[0].inventory.rows().contains_key(&H2));
    // Both hold less than they should, by the same part: 15 and 13 wt% beside the carbon that each got.
    let [light, heavy] = [
        bulk(&run.output.outlets[1], LIGHT),
        bulk(&run.output.outlets[2], HEAVY),
    ];
    let ratio = |held: [i64; 7]| held[1] as f64 / held[0] as f64;
    let carbon = |hydrogen: f64, kg: f64, beside: f64| (kg * (1.0 - hydrogen) - beside) / kg;
    let sulfur = |part: f64, kg: f64| 2.0 * part / 2140.0 * kg + 1.0 * part / 2140.0 * kg;
    let light_should = 0.15 / carbon(0.15, 400.0, sulfur(1.0, 400.0));
    let heavy_should = 0.13 / carbon(0.13, 580.0, sulfur(3.0, 580.0) + 0.1);
    let should = light_should / heavy_should;
    let found = ratio(light) / ratio(heavy);
    assert!((found / should - 1.0).abs() < 1e-6, "{found} {should}");
}

/// A unit that makes hydrogen: its bounds lie below zero, and it has one inlet.
#[test]
fn a_unit_may_give_hydrogen_off() {
    let lab = lab();
    let mut vector = cracker();
    vector.hydrogen = Some(Hydrogen {
        component: H2,
        takes: [-4.0, 0.0],
    });
    vector.products[3].holds = Holds::Oil {
        hydrogen: 9.0,
        beside: [1.0; 5],
    };
    vector.closes_within = 5.0;
    let inlets = [lab.oil(OIL)];
    let kernel = lab.kernel(vector, &[]).unwrap();
    assert_eq!(kernel.spec().inlet_count, 1);
    let run = kernel
        .evaluate_with_report(&lab.layout, &inlets, &[])
        .unwrap();
    lab.audit(&kernel, &inlets, &run);
    assert!(run.hydrogen < -0.5, "{}", run.hydrogen);
    assert!(molecules(&run.output.outlets[0], H2) > 0);
}

/// xorshift64*, so that the draws are the same everywhere.
struct Draws(u64);

impl Draws {
    fn next(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let word = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        low + (high - low) * word as f64 / (1_u64 << 53) as f64
    }
}

#[test]
fn two_thousand_vectors_lose_no_atom() {
    let lab = lab();
    let mut draws = Draws(119);
    let (mut closed, mut refused) = (0, 0);
    for _ in 0..2000 {
        let mut vector = cracker();
        let light = draws.next(0.0, 97.0);
        let gas = draws.next(0.0, 3.0);
        let removed = [draws.next(0.0, 100.0), draws.next(0.0, 100.0)];
        let lines = [gas, removed[0], removed[1], light, 100.0 - light - gas];
        vector.modes = mode(lines.map(|base| line(base, &[])).into());
        for product in &mut vector.products[3..] {
            product.holds = Holds::Oil {
                hydrogen: draws.next(9.0, 16.0),
                beside: std::array::from_fn(|_| draws.next(0.01, 3.0)),
            };
        }
        vector.closes_within = 6.0;
        vector.hydrogen = Some(Hydrogen {
            component: H2,
            takes: [0.0, 8.0],
        });
        let scale = draws.next(1e-3, 1e2);
        let oil = [
            draws.next(820.0, 880.0),
            draws.next(90.0, 130.0),
            draws.next(0.0, 50.0),
            draws.next(0.0, 5.0),
            draws.next(0.0, 5.0),
            draws.next(0.0, 0.1),
            draws.next(0.0, 0.3),
        ];
        let inlets = [lab.oil(oil.map(|kg| kg * scale)), lab.gas(10_i64.pow(15))];
        let kernel = lab.kernel(vector, &[]).unwrap();
        match kernel.evaluate_with_report(&lab.layout, &inlets, &[]) {
            Ok(run) => {
                lab.audit(&kernel, &inlets, &run);
                closed += 1;
            }
            Err(error) => {
                assert_eq!(error.refusal_code(), Some(106), "{error}");
                refused += 1;
            }
        }
    }
    println!("told {closed} closed, {refused} refused");
    assert!(closed > 1000 && refused > 100, "{closed} {refused}");
}

#[test]
fn what_the_vector_was_not_measured_with_is_refused() {
    let lab = lab();
    let gas = || lab.gas(20_000_000_000);
    let run = |vector, oil, gas| lab.run(vector, &[lab.oil(oil), gas]);
    assert!(run(cracker(), OIL, gas()).is_ok());
    // An oil of other atoms: the products would weigh more than a hundredth of it beside what the vector says.
    let rich = [820.0, 157.9, 20.0, 2.0, 0.0, 0.03, 0.07];
    let narrow = || YieldVector {
        hydrogen: Some(Hydrogen {
            component: H2,
            takes: [-5.0, 5.0],
        }),
        ..cracker()
    };
    let off = run(narrow(), rich, gas()).unwrap_err();
    assert!(matches!(off, YieldError::Off { .. }), "{off}");
    assert_eq!(off.refusal_code(), Some(106));
    // It takes up more hydrogen than the card bears.
    let mut vector = cracker();
    vector.hydrogen.as_mut().unwrap().takes = [0.0, 1.0];
    let much = run(vector, OIL, gas()).unwrap_err();
    assert_eq!(much.refusal_code(), Some(106), "{much}");
    // Less hydrogen comes than goes in, by one molecule.
    let kernel = lab.kernel(cracker(), &[]).unwrap();
    let inlets = [lab.oil(OIL), gas()];
    let good = kernel
        .evaluate_with_report(&lab.layout, &inlets, &[])
        .unwrap();
    let taken = 20_000_000_000 - molecules(&good.output.outlets[0], H2);
    assert!(run(cracker(), OIL, lab.gas(taken)).is_ok());
    let short = run(cracker(), OIL, lab.gas(taken - 1)).unwrap_err();
    let YieldError::Model(ModelError::OutsideRange {
        value,
        supported: [least, _],
        ..
    }) = short
    else {
        panic!("{short}");
    };
    assert_eq!([value, least], [(taken - 1) as f64, taken as f64]);
    assert_eq!(short.refusal_code(), Some(106));
    // More gas than the oil has carbon.
    let dry = [5.0, 900.0, 90.0, 5.0, 0.0, 0.0, 0.0];
    assert_eq!(
        run(cracker(), dry, gas()).unwrap_err().refusal_code(),
        Some(106)
    );
    // Five kilograms of hydrogen sulfide from an oil with two of sulfur.
    let mut vector = cracker();
    vector.products[1].holds = Holds::Molecules;
    vector.modes = mode([2.0, 5.0, 50.0, 40.0, 53.0].map(|b| line(b, &[])).into());
    let more = run(vector, OIL, gas()).unwrap_err();
    assert_eq!(more.refusal_code(), Some(106), "{more}");
    assert!(more.to_string().contains("leave of an element"), "{more}");
    // Vanadium, where no product says that it takes any.
    let mut vector = cracker();
    vector.products[4].holds = Holds::Oil {
        hydrogen: 13.0,
        beside: [3.0, 3.0, 1.0, 1.0, 0.0],
    };
    let metal = run(vector, OIL, gas()).unwrap_err();
    assert_eq!(metal.refusal_code(), Some(106), "{metal}");
    assert!(metal.to_string().contains("where it goes"), "{metal}");
    // No oil at all.
    assert!(run(cracker(), [0.0; 7], gas()).is_err());
}

#[test]
fn a_card_that_contradicts_itself_is_none() {
    let lab = lab();
    let wrong = |change: fn(&mut YieldVector)| {
        let mut vector = cracker();
        change(&mut vector);
        match lab.kernel(vector, &[]) {
            Ok(_) => panic!("it should have been refused"),
            Err(error) => error,
        }
    };
    let twice = "two products of one component";
    let other = "a product that its component is not";
    type Change = fn(&mut YieldVector);
    let cards: [(&str, Change); 11] = [
        ("how far it may be off", |v| v.closes_within = 0.0),
        ("no oil among the products", |v| v.products.truncate(3)),
        (twice, |v| v.products[1].component = CH4),
        (twice, |v| v.products[3].component = NH3),
        (twice, |v| v.products[4].component = LIGHT),
        (other, |v| v.products[1].holds = Holds::Takes(0)),
        (other, |v| v.products[2].holds = Holds::Takes(2)),
        (other, |v| v.products[0].component = FEED),
        ("hydrogen that is none", |v| {
            v.hydrogen.as_mut().unwrap().component = CH4
        }),
        ("the bounds of the hydrogen", |v| {
            v.hydrogen.as_mut().unwrap().takes = [1.0, 0.0]
        }),
        ("a mode without a line for each product", |v| {
            v.modes = mode(vec![line(1.0, &[])])
        }),
    ];
    for (why, change) in cards {
        assert_eq!(wrong(change), YieldError::Card(why));
    }
    let negative =
        wrong(|v| v.modes = mode([-1.0, 90.0, 50.0, 40.0, 58.0].map(|b| line(b, &[])).into()));
    assert!(matches!(negative, YieldError::Yield { told: -1.0, .. }));
    assert_eq!(negative.refusal_code(), Some(106));
    let nameless = lab.kernel(cracker(), &[("api", 30.0)]).err();
    assert!(matches!(
        nameless,
        Some(YieldError::Line(L0ConversionError::UnexpectedInput(_)))
    ));
}

/// An asphalt blown with air: 2.25 kg of water for each 100 kg of oil, whose oxygen is the air's.
fn blower() -> YieldVector {
    let products = vec![
        product("water", WATER, Holds::Molecules),
        product(
            "blown",
            HEAVY,
            Holds::Oil {
                hydrogen: 10.0,
                beside: [1.0; 5],
            },
        ),
    ];
    YieldVector {
        variables: BTreeMap::new(),
        modes: mode([2.25, 99.75].map(|b| line(b, &[])).into()),
        products,
        hydrogen: None,
        oxygen: Some(Oxygen {
            component: O2,
            takes: [0.0, 3.0],
        }),
        closes_within: 0.01,
    }
}

#[test]
fn air_gives_the_oxygen_and_the_oil_gives_the_hydrogen() {
    let lab = lab();
    // The oil holds oxygen of its own, and keeps it.
    let held = [857.0, 110.0, 29.0, 2.0, 1.9, 0.03, 0.07];
    let air = |umol| lab.air(umol);
    let run = lab.run(blower(), &[lab.oil(held), air(1_000_000_000)]);
    let run = run.unwrap();
    let [gas, blown] = &run.output.outlets[..] else {
        panic!("a gas and an oil");
    };
    let water = molecules(gas, WATER);
    let used = 1_000_000_000 - molecules(gas, O2);
    // 22.5 kg of water from a ton, and half a molecule of oxygen in each, rounded up.
    let by_hand = (22.5 / 18.015 * 1e9_f64).round() as i64;
    assert!((water - by_hand).abs() < 200, "{water} {by_hand}");
    assert_eq!(used, (water + 1) / 2);
    let [before, after] = [bulk(&lab.oil(held), FEED), bulk(blown, HEAVY)];
    assert_eq!(after[1], before[1] - 2 * water);
    assert_eq!(after[4], before[4] + 2 * used - water);
    for i in [0, 2, 3, 5, 6] {
        assert_eq!(after[i], before[i], "{i}");
    }
    assert!((run.oxygen - 1.9983).abs() < 1e-3, "{}", run.oxygen);
    assert_eq!(run.hydrogen, 0.0);
    let limit = run
        .output
        .limits
        .iter()
        .find(|one| one.name == "oxygen-uptake");
    assert!(limit.is_some());

    // One molecule less than it needs, and more than the card bears.
    assert!(lab.run(blower(), &[lab.oil(held), air(used)]).is_ok());
    let short = lab.run(blower(), &[lab.oil(held), air(used - 1)]);
    let short = short.unwrap_err();
    assert_eq!(short.refusal_code(), Some(106), "{short}");
    assert!(short.to_string().contains("that came"), "{short}");
    let mut vector = blower();
    vector.oxygen.as_mut().unwrap().takes = [0.0, 1.9];
    let much = lab.run(vector, &[lab.oil(held), air(1_000_000_000)]);
    let much = much.unwrap_err();
    assert_eq!(much.refusal_code(), Some(106), "{much}");
    assert!(much.to_string().contains("use up"), "{much}");

    // What the card says of its air has to be right, and is in its digest.
    let digest = |vector| {
        let kernel = lab.kernel(vector, &[]).unwrap();
        kernel.spec().card.unit_card().digest
    };
    let mut wider = blower();
    wider.oxygen.as_mut().unwrap().takes[1] = 3.01;
    assert_ne!(digest(blower()), digest(wider));
    type Change = fn(&mut YieldVector);
    let wrong: [(&str, Change); 4] = [
        ("oxygen that is none", |v| {
            v.oxygen.as_mut().unwrap().component = WATER
        }),
        ("the bounds of the oxygen", |v| {
            v.oxygen.as_mut().unwrap().takes = [2.0, 1.0]
        }),
        ("the bounds of the oxygen", |v| {
            v.oxygen.as_mut().unwrap().takes = [-1.0, 1.0]
        }),
        ("hydrogen and air together", |v| {
            v.hydrogen = cracker().hydrogen
        }),
    ];
    for (why, change) in wrong {
        let mut vector = blower();
        change(&mut vector);
        let error = lab.kernel(vector, &[]).err();
        assert_eq!(error, Some(YieldError::Card(why)));
    }
}

/// A receipt names the card by its digest, so every number of the vector has to be in it.
#[test]
fn every_number_of_a_vector_is_in_its_card() {
    let lab = lab();
    let digest = |vector| {
        let kernel = lab.kernel(vector, &[]).unwrap();
        kernel.spec().card.unit_card().digest
    };
    let usual = digest(cracker());
    assert_eq!(usual, digest(cracker()));
    let changes: [fn(&mut YieldVector); 7] = [
        |v| v.closes_within = 1.01,
        |v| v.hydrogen.as_mut().unwrap().takes[1] = 5.01,
        |v| v.hydrogen = None,
        |v| v.products[3].name = "lighter".into(),
        |v| {
            v.products[3].holds = Holds::Oil {
                hydrogen: 15.01,
                beside: [1.0, 1.0, 1.0, 0.0, 0.0],
            }
        },
        |v| v.products.swap(3, 4),
        |v| v.modes = mode([2.0, 90.0, 50.0, 40.1, 58.0].map(|b| line(b, &[])).into()),
    ];
    for (at, change) in changes.into_iter().enumerate() {
        let mut vector = cracker();
        change(&mut vector);
        assert_ne!(digest(vector), usual, "{at}");
    }
}
