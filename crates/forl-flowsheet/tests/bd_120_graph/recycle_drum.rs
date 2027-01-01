//! A recycle whose whole counts never repeat themselves settles through a drum at its end, and the balance stays exact.

use super::stepping_back::{halving, swinging};
use super::*;
use forl_flowsheet::network::recycle_drum::{Allowance, DrumError, RecycleDrum};
use forl_flowsheet::{AdvanceError, FlowsheetResult, FlowsheetSequence};

const STOCK: [i64; 2] = [50, -350];
const SMALL: Allowance = Allowance {
    each: 10,
    joules: 100,
};
const NONE: Allowance = Allowance { each: 0, joules: 0 };

/// An odd guess is followed by an even one and an even one by an odd one, so there is no answer.
fn never(carbon: i64) -> i64 {
    600 + (carbon + 1) % 2
}

fn held(f: &Fixture, [carbon, joules]: [i64; 2]) -> ProcessHoldup {
    let ProcessStream {
        inventory,
        enthalpy,
    } = f.stream(carbon, joules);
    let energy = StoredInternalEnergy::from_total_enthalpy(enthalpy, 0).unwrap();
    ProcessHoldup { inventory, energy }
}

fn carbon(inventory: &StreamInventory) -> i64 {
    match inventory.rows().get(&ComponentIx(0)) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => bulk_umol[0],
        None => 0,
        other => panic!("{other:?}"),
    }
}

/// `hours` hours of 1,000 moles of fresh carbon each. What the unit sends back goes through the drum.
fn run(
    back: fn(i64) -> i64,
    allowance: Allowance,
    hours: i64,
) -> Result<Vec<FlowsheetResult>, AdvanceError<String>> {
    let f = Fixture::new();
    let mixer = MapError::new(Mixer::new(f.card("mixer"), 2).unwrap(), |error| {
        format!("{error:?}")
    });
    let unit = swinging(&f, i64::MAX, back);
    let drum = RecycleDrum::new(f.card("drum"), held(&f, STOCK), allowance).unwrap();
    let drum = MapError::new(drum, |error: DrumError| format!("{error:?}"));
    let link = |from: Port, to: Port, tear: bool| Link {
        outlet: from,
        inlet: to,
        tear,
    };
    let graph = f
        .graph(
            vec![
                node("MIX", &mixer),
                node("SWING", &unit),
                node("DRUM", &drum),
            ],
            vec![
                link(port("MIX", 0), port("SWING", 0), false),
                link(port("SWING", 1), port("DRUM", 0), false),
                link(port("DRUM", 0), port("MIX", 1), true),
            ],
            vec![port("MIX", 0)],
            vec![port("SWING", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([
        (id("MIX"), &mixer as &dyn UnitKernel<Error = String>),
        (id("SWING"), &unit as &dyn UnitKernel<Error = String>),
        (id("DRUM"), &drum as &dyn UnitKernel<Error = String>),
    ]);
    let feeds = BTreeMap::from([(port("MIX", 0), f.stream(1_000, -7_000))]);
    let state = FlowsheetState {
        holdups: BTreeMap::from([(id("DRUM"), vec![held(&f, STOCK)])]),
        tears: BTreeMap::from([(port("DRUM", 0), f.stream(0, 0))]),
    };
    let start = SimTimeNs(0);
    let mut sequence =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, start, state, 0).unwrap();
    let mut results = Vec::new();
    for hour in 0..hours {
        let mut meter = Meter(10_000);
        let context = StepContext {
            step: SimTimeNs(hour * 3_600_000_000_000),
            layout: &f.layout,
            weights: &f.weights,
            feeds: &feeds,
            max_passes: 100,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        };
        let end = SimTimeNs((hour + 1) * 3_600_000_000_000);
        let step = sequence.advance(&graph, end, context, &kernels)?;
        results.push(step.result);
    }
    Ok(results)
}

#[test]
fn a_recycle_without_an_answer_settles_through_its_drum() {
    assert_eq!(run(never, NONE, 1).unwrap_err().refusal_code(), Some(107));
    let hours = run(never, SMALL, 48).unwrap();
    let mut in_the_drum = STOCK[0];
    let mut helped = 0;
    for hour in &hours {
        let now = carbon(&hour.state.holdups[&id("DRUM")][0].inventory);
        let product = carbon(&hour.products[&port("SWING", 0)].inventory);
        assert_eq!(1_000 + in_the_drum, product + now);
        assert!((now - STOCK[0]).abs() <= i64::from(SMALL.each), "{now}");
        assert_eq!(hour.receipt.energy.residual_j, 0);
        assert_eq!(hour.receipt.retreats, 0);
        // Without help, a drum goes back to its stock.
        assert!(!hour.receipt.held.is_empty() || now == STOCK[0]);
        helped += usize::from(hour.receipt.held == [id("DRUM")]);
        in_the_drum = now;
    }
    println!("{helped} of {} hours", hours.len());
    assert!(helped > 0);
}

#[test]
fn a_recycle_with_an_answer_finds_it_as_before() {
    // No allowance: the drum only hands on.
    let exact = run(halving, NONE, 3).unwrap();
    for hour in &exact {
        assert!(hour.receipt.held.is_empty());
        assert_eq!(carbon(&hour.state.tears[&port("DRUM", 0)].inventory), 600);
        assert_eq!(hour.state.holdups, exact[0].state.holdups);
    }
    // With one, the loop may end a little earlier, and no further from the answer than the allowance.
    let hours = run(halving, SMALL, 3).unwrap();
    assert!(hours[0].receipt.passes < exact[0].receipt.passes);
    for hour in &hours {
        let back = carbon(&hour.state.tears[&port("DRUM", 0)].inventory);
        assert!((back - 600).abs() <= i64::from(SMALL.each), "{back}");
    }
}

fn evaluate(
    opening: [i64; 2],
    came: [i64; 2],
    sends: Option<[i64; 2]>,
) -> Result<([i64; 2], [i64; 2]), DrumError> {
    let f = Fixture::new();
    let drum = RecycleDrum::new(f.card("drum"), held(&f, STOCK), SMALL).unwrap();
    let inputs = [f.stream(came[0], came[1])];
    let opening = [held(&f, opening)];
    let output = match sends {
        Some([carbon, joules]) => {
            let outlets = [f.stream(carbon, joules)];
            drum.evaluate_sending(&f.layout, &inputs, &opening, &outlets)
                .ok_or(DrumError::OffItsStock)
        }
        None => drum.evaluate(&f.layout, &inputs, &opening),
    }?;
    assert_eq!(output.heat_into_unit_j, 0);
    let (left, closing) = (&output.outlets[0], &output.closing_holdup[0]);
    Ok((
        [
            carbon(&left.inventory),
            left.flow_enthalpy_on(f.reference).unwrap(),
        ],
        [
            carbon(&closing.inventory),
            closing.stored_energy_on(f.reference).unwrap(),
        ],
    ))
}

#[test]
fn a_drum_goes_back_to_its_stock() {
    // Full: what comes goes.
    let came = [600, -4_200];
    assert_eq!(evaluate(STOCK, came, None), Ok((came, STOCK)));
    // Four moles and 20 J too much go along. Four that are missing stay.
    assert_eq!(evaluate([54, -330], came, None), Ok(([604, -4_180], STOCK)));
    assert_eq!(evaluate([46, -370], came, None), Ok(([596, -4_220], STOCK)));
    // Three moles come and four are missing: all three stay.
    assert_eq!(
        evaluate([46, -370], [3, -21], None),
        Ok(([0, 0], [49, -391]))
    );
    // Nothing comes, so nothing goes.
    assert_eq!(evaluate([54, -330], [0, 0], None), Ok(([0, 0], [54, -330])));
}

#[test]
fn a_drum_sends_what_is_asked_within_its_allowance() {
    let came = [600, -4_200];
    let sends = |carbon, joules| evaluate(STOCK, came, Some([carbon, joules]));
    assert_eq!(sends(595, -4_150), Ok(([595, -4_150], [55, -400])));
    assert_eq!(sends(605, -4_250), Ok(([605, -4_250], [45, -300])));
    // Ten hydrogen atoms more or less are five of carbon here, and no more than 100 J.
    assert_eq!(sends(594, -4_200), Err(DrumError::OffItsStock));
    assert_eq!(sends(606, -4_200), Err(DrumError::OffItsStock));
    assert_eq!(sends(600, -4_301), Err(DrumError::OffItsStock));
    assert_eq!(sends(600, -4_300), Ok(([600, -4_300], [50, -250])));
    // A drum that is far from its stock at the start answers nothing at all.
    for asked in [None, Some(came)] {
        assert_eq!(
            evaluate([56, -350], came, asked),
            Err(DrumError::OffItsStock)
        );
    }
    assert_eq!(DrumError::OffItsStock.refusal_code(), Some(106));
}

/// A cut with this ash in µg, a species in µmol and nmol, and a salt in nmol.
fn mixed(f: &Fixture, [umol, carry_nmol, ash_ug, salt]: [i64; 4]) -> StreamInventory {
    let rows = [
        (
            ComponentIx(0),
            MaterialAmount::Attributed {
                bulk_umol: [70, 140, 1, 2, 3, 4, 5],
                ash_ug,
            },
        ),
        (
            ComponentIx(1),
            MaterialAmount::Species {
                umol,
                carry_nmol: i16::try_from(carry_nmol).unwrap(),
            },
        ),
    ];
    let traces = [(TraceAccount::SodiumChloride, salt)];
    StreamInventory::new(&f.layout, rows, traces).unwrap()
}

fn mixed_stock(f: &Fixture, counts: [i64; 4], joules: i64) -> ProcessHoldup {
    let energy = StoredInternalEnergy::from_total_enthalpy(total(f.reference, joules), 0).unwrap();
    ProcessHoldup {
        inventory: mixed(f, counts),
        energy,
    }
}

const MIXED: [i64; 4] = [9, 0, 20, 30];

#[test]
fn a_drum_keeps_every_kind_of_amount() {
    let f = Fixture::new();
    let stock = mixed_stock(&f, MIXED, 0);
    let drum = RecycleDrum::new(f.card("drum"), stock.clone(), SMALL).unwrap();
    let inputs = [ProcessStream {
        inventory: mixed(&f, [40, 0, 50, 60]),
        enthalpy: total(f.reference, 7),
    }];
    let opening = [mixed_stock(&f, [10, 600, 15, 37], 3)];
    let output = drum.evaluate(&f.layout, &inputs, &opening).unwrap();
    assert_eq!(output.closing_holdup, [stock]);
    let left = &output.outlets[0];
    assert_eq!(left.inventory, mixed(&f, [41, 600, 45, 67]));
    assert_eq!(left.flow_enthalpy_on(f.reference), Ok(10));
}

/// Ten micromoles of a species, ten micrograms of ash and ten nanomoles of a salt, and not a grain more.
#[test]
fn a_drum_holds_every_kind_of_amount_to_its_allowance() {
    let f = Fixture::new();
    let drum = RecycleDrum::new(f.card("drum"), mixed_stock(&f, MIXED, 0), SMALL).unwrap();
    let inputs = [ProcessStream {
        inventory: mixed(&f, [40, 0, 50, 60]),
        enthalpy: total(f.reference, 7),
    }];
    let answers = |opening| {
        let output = drum.evaluate(&f.layout, &inputs, &[mixed_stock(&f, opening, 0)]);
        output.map(|_| ())
    };
    for near in [
        [19, 0, 20, 30],
        [9, 0, 30, 30],
        [9, 0, 10, 30],
        [9, 0, 20, 40],
        [9, 0, 20, 20],
    ] {
        assert_eq!(answers(near), Ok(()), "{near:?}");
    }
    for far in [
        [19, 1, 20, 30],
        [9, 0, 31, 30],
        [9, 0, 9, 30],
        [9, 0, 20, 41],
        [9, 0, 20, 19],
    ] {
        assert_eq!(answers(far), Err(DrumError::OffItsStock), "{far:?}");
    }
}
