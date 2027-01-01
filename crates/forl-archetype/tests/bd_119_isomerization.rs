//! Isomerization by the lines through Sisak's ten points, held against the points themselves and against NASA's equilibrium (BD-119).
//!
//! numbers: published (Vuković 2013, NASA CEA, NIST Chemistry WebBook), from `tests/fixtures/plant/figures.tsv` and `heat_records.tsv`

use forl_archetype::site::isomerization::{
    CARD, Line, Reactor, basis, component, diisopropyl, feed, kernel,
};
use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, cards, kmol};
use forl_flowsheet::network::{FlowEnthalpyPort, ProcessStream, Rung, UnitKernel};
use forl_unitops::kind::UnitKind;
use forl_unitops::l0::L0Credit;

const RECORDS: &str = include_str!("../../../tests/fixtures/plant/heat_records.tsv");
const BOTH: [Reactor; 2] = [Reactor::First, Reactor::Second];
/// Kilomoles of normal pentane and normal hexane.
const FEED: [f64; 2] = [1000.0, 800.0];

/// `G / RT` of an ideal gas at 1 bar from NASA's seven terms and two constants.
fn free_energy(name: &str, kelvin: f64) -> f64 {
    let rows = RECORDS.lines().map(|line| line.split('\t'));
    let mut rows = rows.map(|cells| cells.collect::<Vec<_>>());
    let row = rows.find(|row| row[0] == name).unwrap();
    let [a1, a2, a3, a4, a5, a6, a7, b1] =
        std::array::from_fn(|at| row[4 + at].parse::<f64>().unwrap());
    let b2 = plant("isomerization/nasa", &format!("{name}_entropy"));
    let t = kelvin;
    let heat = -a1 / (t * t) + (a2 * t.ln() + b1) / t + a3;
    let heat = heat + t * (a4 / 2.0 + t * (a5 / 3.0 + t * (a6 / 4.0 + t * a7 / 5.0)));
    let entropy = -a1 / (2.0 * t * t) - a2 / t + a3 * t.ln() + b2;
    let entropy = entropy + t * (a4 + t * (a5 / 2.0 + t * (a6 / 3.0 + t * a7 / 4.0)));
    heat - entropy
}

/// Isopentane in the pentanes at equilibrium, %. Neopentane does not form on this catalyst, and the licensor leaves it out too.
fn equilibrium(celsius: f64) -> f64 {
    let of = |name| free_energy(name, celsius + 273.15);
    let constant = (of("C5H12,n-pentane") - of("C5H12,i-pentane")).exp();
    100.0 * constant / (1.0 + constant)
}

fn run(basis: &Basis, reactor: Reactor, outlet_c: f64) -> (ProcessStream, ProcessStream, f64) {
    let inlet = feed(basis, FEED, outlet_c);
    let unit = kernel(basis, reactor, outlet_c).unwrap();
    let run = unit.evaluate_with_report(&basis.layout, std::slice::from_ref(&inlet), &[]);
    let run = run.unwrap();
    assert_eq!(run.products.credit, L0Credit::DecisionOnly);
    assert_eq!(run.products.rung, Rung::L0);
    let heat = run.output.heat_into_unit_j;
    let [out] = <[ProcessStream; 1]>::try_from(run.output.outlets).unwrap();
    (inlet, out, heat as f64)
}

/// Each isomer in the paraffins with as many carbons, %: isopentane, neohexane, diisopropyl.
fn ratios(out: &ProcessStream) -> [f64; 3] {
    let of = |name| kmol(out, component(name));
    let pentanes = of("pentane") + of("isopentane");
    let hexanes = of("hexane") + of("neohexane") + of("diisopropyl");
    [
        100.0 * of("isopentane") / pentanes,
        100.0 * of("neohexane") / hexanes,
        100.0 * of("diisopropyl") / hexanes,
    ]
}

/// The unit gives what its lines say, and the lines pass the printed points closely.
#[test]
fn the_unit_gives_back_the_printed_points() {
    let basis = basis();
    // Farthest from a point, in percent of the paraffins: isopentane, then neohexane.
    for (reactor, far) in BOTH.into_iter().zip([[0.20, 0.30], [0.46, 1.12]]) {
        let mut off = [0.0_f64; 2];
        for point in reactor.points() {
            let found = ratios(&run(&basis, reactor, point.outlet_c).1);
            for at in [0, 1] {
                let told = reactor.lines()[at].at(point.outlet_c);
                assert!((found[at] - told).abs() < 1e-6, "{} {told}", found[at]);
                off[at] = off[at].max((found[at] - point.ratios[at]).abs());
            }
            assert!((found[2] - diisopropyl()).abs() < 1e-6);
        }
        println!(
            "verdict points: {reactor:?} within {:.2} and {:.2}",
            off[0], off[1]
        );
        assert!(off[0] < far[0] && off[1] < far[1], "{off:?}");
    }
}

/// Four points foretell the fifth.
#[test]
fn a_point_left_out_is_foretold_by_the_others() {
    for (reactor, far) in BOTH.into_iter().zip([[0.35, 0.55], [0.85, 2.75]]) {
        let points = reactor.points();
        for (at, far) in far.into_iter().enumerate() {
            let mut worst = 0.0_f64;
            for left in points {
                let others = points.iter().filter(|point| **point != left);
                let others: Vec<_> = others
                    .map(|point| [point.outlet_c, point.ratios[at]])
                    .collect();
                let found = Line::through(&others).at(left.outlet_c);
                worst = worst.max((found - left.ratios[at]).abs());
            }
            println!("verdict left out: {reactor:?} {at} within {worst:.2}");
            assert!(worst < far, "{worst}");
        }
    }
}

/// The first reactor is almost at equilibrium, so warmth costs it isopentane. The second is far from it, and warmth helps.
#[test]
fn the_first_reactor_is_near_equilibrium_and_the_second_is_not() {
    let printed = plant("isomerization/sisak-first", "equilibrium_at_150");
    let found = equilibrium(150.0);
    println!("verdict equilibrium at 150 °C: {found:.1} % by NASA, {printed} % by the licensor");
    assert!((found - 78.1).abs() < 0.05 && (found - printed).abs() < 1.0);
    let share = |reactor: Reactor| {
        reactor.points().map(|point| {
            let share = point.ratios[0] / equilibrium(point.outlet_c);
            println!(
                "verdict share: {reactor:?} {} °C {share:.3}",
                point.outlet_c
            );
            share
        })
    };
    let [first, second] = BOTH.map(share);
    assert!(first.iter().all(|share| (0.957..0.967).contains(share)));
    assert!(second.iter().all(|share| (0.885..0.935).contains(share)));
    let slopes = BOTH.map(|reactor| reactor.lines().map(|line| line.slope));
    assert!(slopes[0].iter().all(|slope| *slope < 0.0));
    assert!(slopes[1].iter().all(|slope| *slope > 0.0));
}

/// What the coldest point says of equilibrium is enough for the other four: the fall with temperature is thermodynamics, and nobody fitted it.
#[test]
fn one_point_and_equilibrium_foretell_the_first_reactor() {
    let points = Reactor::First.points();
    let share = points[0].ratios[0] / equilibrium(points[0].outlet_c);
    let mut worst = 0.0_f64;
    for point in &points[1..] {
        let found = share * equilibrium(point.outlet_c);
        let printed = point.ratios[0];
        println!(
            "verdict foretold: {} °C {found:.1} %, {printed} printed",
            point.outlet_c
        );
        worst = worst.max((found - printed).abs());
    }
    assert!(worst < 0.4, "{worst}");
}

#[test]
fn no_atom_and_no_joule_is_lost() {
    let basis = basis();
    for reactor in BOTH {
        let outlet_c = reactor.points()[2].outlet_c;
        let (inlet, out, heat) = run(&basis, reactor, outlet_c);
        let atoms = |stream: &ProcessStream| {
            let held = stream.inventory.elements(&basis.layout).unwrap();
            [held.atoms_nmol[1], held.atoms_nmol[6]]
        };
        assert_eq!(atoms(&inlet), atoms(&out));
        let reference = basis.caloric.reference();
        let joules = |stream: &ProcessStream| stream.flow_enthalpy_on(reference).unwrap();
        assert_eq!(joules(&inlet) + heat as i64, joules(&out));
        // Isomers of one molecule have nearly one heat capacity, so the heat is that of 25 °C, which NASA and NIST print.
        let made = |name| kmol(&out, component(name));
        let nist = |name: &str| plant("isomerization/nist", &format!("{name}_formation"));
        let by_hand = -6.94 * made("isopentane")
            + (nist("2.2-dimethylbutane") - nist("hexane")) * made("neohexane")
            + (nist("2.3-dimethylbutane") - nist("hexane")) * made("diisopropyl");
        let off = heat / 1e6 / by_hand - 1.0;
        println!(
            "verdict heat: {reactor:?} {:.0} MJ, {off:+.3} beside 25 °C",
            heat / 1e6
        );
        assert!(heat < 0.0 && off.abs() < 0.06, "{off}");
    }
}

/// Isomerization gives off heat, so a bed without cooling leaves warmer than its feed came. The first reactor's page has that.
#[test]
fn normal_pentane_would_warm_the_first_reactor_a_little_more_than_the_page_says() {
    let basis = basis();
    for (at, point) in Reactor::First.points().into_iter().enumerate() {
        let inlet_c = plant("isomerization/sisak-first", &format!("{}_inlet", at + 1));
        let cold = feed(&basis, [1000.0, 0.0], inlet_c);
        let unit = kernel(&basis, Reactor::First, point.outlet_c).unwrap();
        let output = unit
            .evaluate(&basis.layout, std::slice::from_ref(&cold), &[])
            .unwrap();
        // What the feed needs to get from the inlet's to the outlet's temperature. The reaction gives more than that.
        let warm = feed(&basis, [1000.0, 0.0], point.outlet_c);
        let reference = basis.caloric.reference();
        let joules = |stream: &ProcessStream| stream.flow_enthalpy_on(reference).unwrap() as f64;
        let needs = joules(&warm) - joules(&cold);
        let gives = needs - output.heat_into_unit_j as f64;
        let rise = (point.outlet_c - inlet_c) * gives / needs;
        println!(
            "verdict rise: {rise:.1} K from normal pentane, {:.1} K printed",
            point.outlet_c - inlet_c
        );
        // The plant's feed held isomers already, and benzene besides.
        assert!((1.0..1.35).contains(&(gives / needs)), "{}", gives / needs);
    }
}

#[test]
fn what_was_not_tried_is_refused() {
    let basis = basis();
    for reactor in BOTH {
        let [cold, warm] = reactor.range_c();
        assert!(kernel(&basis, reactor, cold).is_ok() && kernel(&basis, reactor, warm).is_ok());
        for outlet_c in [cold - 0.1, warm + 0.1] {
            let inlet = feed(&basis, FEED, cold);
            let refused = kernel(&basis, reactor, outlet_c).and_then(|unit| {
                unit.evaluate_with_report(&basis.layout, std::slice::from_ref(&inlet), &[])
            });
            let refused = refused.expect_err("outside of what was tried");
            assert_eq!(refused.refusal_code(), Some(106), "{refused:?}");
        }
    }
}

#[test]
fn the_card_says_what_it_rests_on() {
    let card = cards().get(CARD).unwrap();
    assert_eq!(card.kind(), UnitKind::Isom);
    assert_eq!(card.row().reactions.len(), 3);
    let basis = basis();
    let unit = kernel(&basis, Reactor::First, 150.0).unwrap();
    assert_eq!(unit.spec().card.unit_card().id.as_str(), CARD);
    assert_eq!(unit.spec().rung, Rung::L0);
}
