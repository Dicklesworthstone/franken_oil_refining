//! FORL's pumps against those of a crude and vacuum unit designed for Taranto (`src/pumps.rs`, RC-33.77).
//!
//! The rule was stamped by two outside authorities at 01:51:10 UTC on 2026-12-26. Flows, densities and pressures were read after it, as settings. The powers
//! of the design's list were read after FORL's numbers for them were stamped too, at 02:01:09 UTC. `unit_pumps_foretold.tsv` holds those numbers, copied
//! from the stamped file. `scripts/plant/pumps_reference.py` is the second calculation. What the new pumps do in FORL's refinery is in `pumps.rs`.
//!
//! Lines that begin with `number`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_unit_pumps.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::pumps::{Driven, INDEX_10, INDEX_40, Lift, PumpError};
use plant::{figures, plant};

const FORETOLD: &str = include_str!("../../../tests/fixtures/plant/unit_pumps_foretold.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/pumps_reference.tsv");
const LIST: &str = "unit-power/taranto-new";
/// As the rule has it: of a number.
const CLOSE: f64 = 1e-4;

/// The liquid of a pump as the design's table of streams has it. Some pumps feed two streams.
fn lift(case: &str) -> Lift {
    let all = figures();
    let second = all
        .iter()
        .find(|f| f.case == case && f.quantity == "second_flow");
    let flow = plant(case, "flow") + second.map_or(0.0, |figure| figure.value());
    Lift {
        kg_s: flow / 3.6,
        kg_m3: plant(case, "density"),
        pascal: ["pressure_before", "pressure_behind"].map(|end| 1e5 * plant(case, end)),
    }
}

fn driven(lift: &Lift, index: [f64; 2]) -> Driven {
    lift.lifted(index).unwrap().unwrap()
}

/// FORL's power and the rival's, kW at the wires. The rival is the US Department of Energy's number for pump and motor together.
fn ours(case: &str) -> [f64; 2] {
    let driven = driven(&lift(case), INDEX_40);
    let rival = driven.liquid_w / (plant("pump/doe-2006", "pump_and_motor") / 100.0);
    [driven.wire_w, rival].map(|watt| watt / 1e3)
}

/// Case, FORL's number and the rival's.
fn table(text: &'static str) -> Vec<(&'static str, [f64; 2])> {
    let rows = text.lines().filter(|line| line.starts_with("unit-pump/"));
    let row = |line: &'static str| {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells[1], "power");
        (cells[0], [2, 3].map(|i| cells[i].parse().unwrap()))
    };
    rows.map(row).collect()
}

/// Root of the mean squared miss and the miss of the sum, in 100 of what the list has.
fn misses(rows: &[(&str, [f64; 2])], which: usize) -> [f64; 2] {
    let miss = |(case, said): &(&str, [f64; 2])| said[which] / plant(case, "power") - 1.0;
    let squares: f64 = rows.iter().map(|row| miss(row) * miss(row)).sum();
    let listed: f64 = rows.iter().map(|(case, _)| plant(case, "power")).sum();
    let said: f64 = rows.iter().map(|(_, said)| said[which]).sum();
    [
        100.0 * (squares / rows.len() as f64).sqrt(),
        100.0 * (said / listed - 1.0),
    ]
}

fn holds(yes: bool) -> &'static str {
    if yes { "holds" } else { "fails" }
}

/// Every stamped number comes out of the code that lifts the refinery's liquids.
#[test]
fn forls_code_gives_what_was_stamped() {
    let stamped = table(FORETOLD);
    assert_eq!(stamped.len(), 15);
    for (case, said) in stamped {
        for (found, said) in ours(case).into_iter().zip(said) {
            assert!((found - said).abs() <= 0.05 + 1e-9, "{case} {found} {said}");
        }
    }
}

/// Judgments 1 to 4, on the stamped numbers.
#[test]
fn the_judgments() {
    let stamped = table(FORETOLD);
    for (case, [forl, rival]) in &stamped {
        let listed = plant(case, "power");
        println!(
            "number {case} {forl} kW, there {listed} ({:+.1} in 100), the rival {rival} ({:+.1})",
            100.0 * (forl / listed - 1.0),
            100.0 * (rival / listed - 1.0)
        );
    }
    let [[each, sum], [rivals_each, rivals_sum]] = [0, 1].map(|which| misses(&stamped, which));
    println!(
        "verdict pump_by_pump {}: {each:.2} in 100 over {} pumps where 15",
        holds(each <= 15.0),
        stamped.len()
    );
    println!(
        "verdict beside_the_rival {}: {each:.2} against {rivals_each:.2}",
        holds(each < rivals_each)
    );
    println!(
        "verdict sum {}: {sum:+.2} in 100 where 10, the rival {rivals_sum:+.2}",
        holds(sum.abs() <= 10.0)
    );
    println!(
        "verdict enough {}: {} pumps of 16 where 12",
        holds(stamped.len() >= 12),
        stamped.len()
    );
    // As they fell on 26 December 2026. A change of a law must not turn a verdict in silence.
    let fell = [31.10, 32.65, -17.37, -6.15];
    for (found, fell) in [each, rivals_each, sum, rivals_sum].into_iter().zip(fell) {
        assert!((found - fell).abs() < 0.01, "{found} {fell}");
    }
}

/// The list's powers make its printed sum, and one of them is less than its liquid needs.
#[test]
fn what_the_list_says_of_itself() {
    let all = figures();
    let pumps = |f: &&plant::Figure| f.case.starts_with("unit-pump/") && f.quantity == "power";
    let great: f64 = all.iter().filter(pumps).map(|f| f.value()).sum();
    let of = |ends: &[&str]| -> f64 {
        let row = |f: &&plant::Figure| {
            f.case == LIST && f.unit == "kW" && ends.iter().any(|end| f.quantity.ends_with(end))
        };
        all.iter().filter(row).map(|f| f.value()).sum()
    };
    let small = of(&["_pump", "_pump_1", "_pump_2"]);
    let coolers = of(&["_air_cooler"]);
    let [fans, desalters] = [of(&["furnace_fans"]), of(&["desalter_1", "desalter_2"])];
    let (every, crude) = (plant(LIST, "all"), plant(LIST, "crude"));
    let sum = great + small + coolers + fans + desalters;
    assert!((sum - every).abs() < 1e-9, "{sum} {every}");
    println!(
        "told the list: the 15 pumps {great:.0} kW, thirteen others {small:.1}, air coolers {coolers:.0}, the furnaces' fans {fans:.0}, desalters {desalters:.0}, all \
         {every} kW, {:.2} kWh for a tonne of crude and {:.2} of them for pumps",
        every / crude,
        (great + small) / crude
    );
    let top = driven(&lift("unit-pump/top-pumparound"), INDEX_40).liquid_w / 1e3;
    let listed = plant("unit-pump/top-pumparound", "power");
    println!(
        "told the top pumparound: its liquid needs {top:.1} kW by the table of streams, and the list gives its motor {listed}"
    );
    assert!(top > listed);
    // Without that pump the rival is the better one.
    let mut rest = table(FORETOLD);
    rest.retain(|row| row.0 != "unit-pump/top-pumparound");
    let [forl, rival] = [0, 1].map(|which| misses(&rest, which)[0]);
    println!("told without that pump: FORL {forl:.2} in 100, the rival {rival:.2}");
    assert!(forl > rival);
}

/// How much of the listed power the liquid gets, by the lift's flow and head, and what an index of 0,10 would have said.
#[test]
fn where_the_law_is_too_good() {
    let mut with_10 = Vec::new();
    for (case, _) in table(FORETOLD) {
        let lift = lift(case);
        let [best, other] = [INDEX_40, INDEX_10].map(|index| driven(&lift, index));
        println!(
            "told {case}: {:.0} m3/h by {:.0} m, FORL's pump and motor pass on {:.1} in 100, the list's {:.1}",
            lift.m3_h(),
            lift.head_m(),
            100.0 * best.liquid_w / best.wire_w,
            best.liquid_w / 10.0 / plant(case, "power")
        );
        with_10.push((case, [other.wire_w / 1e3; 2]));
    }
    let [each, sum] = misses(&with_10, 0);
    println!("told with the index of 0,10: {each:.2} in 100, the sum {sum:+.2}");
}

/// Judgment 6 for the judge's pumps.
#[test]
fn the_second_calculation_agrees() {
    let second = table(SECOND);
    assert_eq!(second.len(), 15);
    let mut widest = 0.0_f64;
    for (case, theirs) in second {
        for (ours, theirs) in ours(case).into_iter().zip(theirs) {
            let apart = (ours / theirs - 1.0).abs();
            assert!(apart <= CLOSE, "{case} {ours} {theirs}");
            widest = widest.max(apart);
        }
    }
    println!("verdict second holds: 30 numbers, at most {widest:.1e} apart where {CLOSE:.0e}");
}

/// No pump stands where the pressure does not rise, and one to which nothing comes stands still.
#[test]
fn a_pump_without_a_rise_or_without_liquid() {
    let mut lift = lift("unit-pump/kerosene");
    lift.pascal[1] = lift.pascal[0];
    assert_eq!(lift.lifted(INDEX_40), Err(PumpError::InvalidOperation));
    assert_eq!(PumpError::InvalidOperation.refusal_code(), 110);
    lift.pascal[1] *= 2.0;
    lift.kg_s = 0.0;
    assert_eq!(lift.lifted(INDEX_40), Ok(None));
}
