//! A run of the refinery that starts from crude beside a second calculation. For `crude_refinery.rs` and `crude_choice.rs`.

use super::site::refinery::{Basis, kmol};
use super::site::{self, Whole, heavy, sulfur_ppmw};
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use std::collections::BTreeMap;

fn name(ix: ComponentIx) -> String {
    match LUMPS.get(ix.0 as usize) {
        Some(Lump::Paraffin(n)) => format!("P{n}"),
        Some(Lump::Naphthene(n)) => format!("N{n}"),
        Some(Lump::Aromatic(n)) => format!("A{n}"),
        Some(Lump::Hydrogen) => "H2".into(),
        None => {
            let number = site::crudes::HEAVY.clone().find(|n| heavy(*n) == ix);
            number.map_or("other".into(), |n| format!("cut_{n}"))
        }
    }
}

/// Any stream of the site by the name of its outlet, such as `TOWER.3`.
fn stream<'a>(whole: &'a Whole<'_>, outlet: &str) -> &'a ProcessStream {
    let (unit, index) = outlet.split_once('.').expect("an outlet");
    let index = index.parse().expect("a number");
    match unit {
        "TOWER" | "VACUUM" | "OVERHEAD" | "DEHEXANIZER" | "DIESELS" => whole.outlet(unit, index),
        _ => whole.rest.outlet(unit, index),
    }
}

/// Worst difference of a kind, as a share of what is allowed.
#[derive(Default)]
pub struct Worst(pub BTreeMap<&'static str, (f64, String, usize)>);

impl Worst {
    fn number(&mut self, kind: &'static str, row: [&str; 3], found: f64, there: f64, allowed: f64) {
        let apart = (found - there).abs();
        println!(
            "number {} {} {} {found:.7} {there:.7} {allowed:.7}",
            row[0], row[1], row[2]
        );
        let worst = self.0.entry(kind).or_default();
        worst.2 += 1;
        if apart / allowed >= worst.0 {
            worst.0 = apart / allowed;
            worst.1 = format!("{apart:.2e} {} at {} {}", row[2], row[0], row[1]);
        }
    }
}

/// Place, name, unit and value of the second calculation against a run. 0.1% of a stream's weight is allowed for each component, and nothing may be in it
/// that the second calculation does not know.
pub fn compare(basis: &Basis, whole: &Whole<'_>, rows: &[[&str; 4]]) -> Worst {
    let mut worst = Worst::default();
    let mut streams: BTreeMap<&str, BTreeMap<&str, f64>> = BTreeMap::new();
    for [place, component, unit, value] in rows {
        if *unit == "kg/h" {
            let there = value.parse().unwrap();
            streams.entry(place).or_default().insert(component, there);
        }
    }
    for (place, there) in &streams {
        let found = stream(whole, place);
        let masses = found.inventory.cut_masses_fg(&basis.layout, &basis.weights);
        let masses: BTreeMap<_, _> = masses
            .unwrap()
            .into_iter()
            .map(|(ix, fg)| (name(ix), fg as f64 / 1e18))
            .collect();
        let all: f64 = there.values().sum();
        for (component, kilograms) in there {
            let here = masses.get(*component).copied().unwrap_or(0.0);
            let allowed = (all / 1e3).max(1e-3);
            let row = [place, component, "kg/h"];
            worst.number("streams", row, here, *kilograms, allowed);
        }
        let strange = masses
            .iter()
            .find(|(k, kg)| **kg > 0.0 && !there.contains_key(k.as_str()));
        assert_eq!(strange, None, "{place}");
    }

    let layout = &basis.layout;
    let column = whole.front.dehexanizer.inner();
    let front = column.evaluate_with_report(layout, &whole.inlets("DEHEXANIZER"), &[]);
    let mut columns = vec![("DEHEXANIZER", front.unwrap().settled)];
    for (unit, column) in ["STABILIZER", "SPLITTER"]
        .into_iter()
        .zip(&whole.units.columns)
    {
        let inlets = whole.rest.inlets(unit);
        let run = column.inner().evaluate_with_report(layout, &inlets, &[]);
        columns.push((unit, run.unwrap().settled));
    }
    let fed = &whole.rest.inlets("REFORMER")[0];
    let fed = std::array::from_fn(|i| kmol(fed, ComponentIx(i as u32)));
    let beds = whole.units.reformer.inner().model().beds(&fed).unwrap();
    // The second calculation gives the bed hydrogen alone. So did the run that sized the header, and here it has the network's gas.
    let bed = whole.units.hydrotreater.inner();
    let bed = bed
        .evaluate_with_report(layout, &whole.rest.inlets("HYDROTREATER"), &[])
        .unwrap();
    let oil = whole.outlet("DIESELS", 0);
    let size = &whole.units.site;
    for [place, quantity, unit, value] in rows {
        let there: f64 = value.parse().unwrap();
        let row = [*place, *quantity, *unit];
        let stage = place.split_once('/');
        let (kind, found, allowed) = match (*place, *quantity) {
            _ if *unit == "kg/h" => continue,
            ("DEHEXANIZER", "efficiency") => ("sizes", columns[0].1.part, 1e-3 * there),
            ("REFORMER", "catalyst") => ("sizes", size.catalyst, 1e-3 * there),
            // Both programs stop their search for the inlets once the aromatics lie within 0.01 of what was asked.
            ("REFORMER", "aromatics") => ("inlets", site::aromatics(whole), 0.02),
            ("REFORMER", "cooler") => ("inlets", size.cooler_k, 0.05),
            ("HYDROTREATER", "velocity") => ("sizes", bed.lhsv_per_hour, 1e-3 * there),
            ("HYDROTREATER", "bed") => ("sizes", size.bed.bed_m3, 1e-3 * there),
            ("HYDROTREATER", "density") => ("sizes", size.bed.oil_kg_m3, 1e-3 * there),
            ("HYDROTREATER", "sulfur_in") => ("sizes", sulfur_ppmw(basis, oil), 1e-3 * there),
            ("HYDROTREATER", "sulfur_left_per_feed") => {
                let left = bed.products.kinetics.outlet_sulfur_ppmw;
                ("sulfur left", left, 1e-2 * there)
            }
            ("HYDROTREATER", "outlet") => ("reactors", bed.outlet_k - 273.15, 0.5),
            ("HYDROTREATER", "hydrogen_taken") => {
                ("sulfur left", size.hydrotreater_gas[1], 1e-2 * there)
            }
            ("VACUUM.4", "carbon_residue") => {
                let tar = &whole.vacuum.output.outlets[4];
                ("sizes", site::carbon_residue(basis, tar), 1e-3 * there)
            }
            (_, "outlet") => {
                let i: usize = place
                    .strip_prefix("REFORMER/bed.")
                    .unwrap()
                    .parse()
                    .unwrap();
                ("reactors", beds[i - 1].kelvin - 273.15, 0.5)
            }
            (_, "temperature") => {
                let (unit, stage) = stage.expect("a stage");
                let settled = &columns.iter().find(|c| c.0 == unit).expect("a column").1;
                let kelvin = match stage.strip_prefix("stage.") {
                    Some(i) => settled.kelvin[i.parse::<usize>().unwrap() - 1],
                    None => settled.overhead.kelvin,
                };
                ("stages", kelvin - 273.15, 0.1)
            }
            other => panic!("nothing in FORL for {other:?}"),
        };
        worst.number(kind, row, found, there, allowed);
    }
    for (kind, (share, text, count)) in &worst.0 {
        println!(
            "also apart {kind}: at most {text}, {share:.1e} of what is allowed, {count} numbers"
        );
    }
    let missed: Vec<_> = worst.0.iter().filter(|w| w.1.0 > 1.0).collect();
    let outcome = if missed.is_empty() { "holds" } else { "fails" };
    println!(
        "verdict second_calculation {outcome} {} numbers",
        rows.len()
    );
    assert!(missed.is_empty(), "{missed:?}");
    let stages = columns.iter().map(|c| c.1.kelvin.len() + 1).sum::<usize>();
    assert_eq!(worst.0["stages"].2, stages);
    worst
}
