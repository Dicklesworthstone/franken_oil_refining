//! The refinery that starts from crude (`examples/crude_refinery.rs`, RC-33.51).
//!
//! The rule stands on the bead since before any number of the connected refinery existed. No plant was found that prints a crude's analysis and what each of
//! its units made of it: what is judged is that the whole site keeps its books, that a second calculation finds the same, and that a unit still refuses what
//! lies outside its plant's range. `published_units.rs` holds the same units against their plants, with those plants' feeds.
//!
//! `scripts/plant/crude_refinery_reference.py` is the second calculation. Lines that begin with `number` (place, name, unit, FORL, second calculation,
//! allowed difference) or `verdict` go into the log of `scripts/e2e/rc_33_crude_refinery.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_flowsheet::crude_tower::{CrudeTowerKernel, Known};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{ComponentIx, FlowEnthalpyPort, ProcessStream, StreamInventory};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_unitops::hydrotreater::{HdsKineticError, HydrotreaterError};
use site::refinery::{self, Basis, H2, H2S, SULFUR_PPMW, Site, joints, kmol, plant};
use site::{Whole, heavy, lump, sulfur_ppmw, tonnes};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/crude_refinery_reference.tsv");

/// All tests look at one run.
fn settled() -> (&'static Basis, &'static Whole<'static>) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    (basis, whole)
}

fn name(ix: ComponentIx) -> String {
    match LUMPS.get(ix.0 as usize) {
        Some(Lump::Paraffin(n)) => format!("P{n}"),
        Some(Lump::Naphthene(n)) => format!("N{n}"),
        Some(Lump::Aromatic(n)) => format!("A{n}"),
        Some(Lump::Hydrogen) => "H2".into(),
        None => {
            let number = site::leona::HEAVY.clone().find(|n| heavy(*n) == ix);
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

/// The preheat train (RC-33.63). Its order and the desalter's place are written down once, and hold for the usual hour.
#[test]
fn the_crude_meets_the_coldest_stream_first() {
    let (_, whole) = settled();
    let train = site::preheat::preheat(whole).unwrap();
    let all = &train.warmed.exchangers;
    assert!(all.windows(2).all(|two| two[0].hot_in_k <= two[1].hot_in_k));
    let before = site::preheat::BEFORE_THE_DESALTER;
    let there = plant::plant("train/gothenburg", "E-104/crude_in") + 273.15;
    assert!(all[before - 2].crude_out_k < there && there <= all[before - 1].crude_out_k);
    assert_eq!(train.warmed.behind_k[before], all[before - 1].crude_out_k);

    let mut passed = 0.0;
    for (one, (unit, name, _)) in all.iter().zip(site::preheat::ORDER) {
        assert!(one.joule_h > 0.0 && one.joule_h.fract() == 0.0);
        assert!(one.hot_out_k > one.crude_in_k && one.hot_in_k > one.crude_out_k);
        passed += one.joule_h;
        println!(
            "told {unit}/{name}: {:.1} to {:.1} °C, crude {:.1} to {:.1} °C, {:.2} MW",
            one.hot_in_k - 273.15,
            one.hot_out_k - 273.15,
            one.crude_in_k - 273.15,
            one.crude_out_k - 273.15,
            one.joule_h / 3.6e9,
        );
    }
    // Every joule that the hot streams lost is in the crude, and its heater gives that much less.
    let gained = train.crude.joule_h(train.warmed.kelvin) - train.crude.joule_h(site::CRUDE_K);
    assert!((gained - passed).abs() < 0.5, "{gained} {passed}");
    let [[given, cold], [residue, cold_residue]] = train.heaters;
    assert!(
        (cold - given - passed).abs() < 0.5,
        "{cold} {given} {passed}"
    );
    assert!(residue > 0.0 && residue < cold_residue);

    // No pumparound comes back colder than its tower asks for.
    let pumps = &whole.front.tower.inner().operation().tower.pumparounds;
    for (one, (unit, _, leaves)) in all.iter().zip(site::preheat::ORDER) {
        if let (site::preheat::Leaves::Pumparound(i), "TOWER") = (leaves, unit) {
            assert!(one.joule_h <= pumps[i].heat_j_h);
            assert!(one.hot_in_k - one.hot_out_k <= pumps[i].cooling_k + 1e-9);
        }
    }
}

#[test]
fn every_element_and_every_joule_of_the_whole_site_closes() {
    let (basis, whole) = settled();
    let [came, left] = [whole.comes(), whole.leaves()].map(|streams| {
        let mut atoms = [0_i128; 119];
        let mut joules = 0_i128;
        for (_, stream) in streams {
            let found = stream.inventory.elements(&basis.layout).unwrap();
            for (sum, found) in atoms.iter_mut().zip(found.atoms_nmol) {
                *sum += found;
            }
            joules += i128::from(stream.flow_enthalpy_on(basis.caloric.reference()).unwrap());
        }
        (atoms, joules)
    });
    let elements = [
        ("C", 6),
        ("H", 1),
        ("S", 16),
        ("N", 7),
        ("O", 8),
        ("Ni", 28),
        ("V", 23),
    ];
    for (element, z) in elements {
        assert!(came.0[z] > 0, "{element}");
        println!("also atoms {element} {} nmol in, as many out", came.0[z]);
    }
    assert_eq!(came.0, left.0);
    let heat = whole.heat_j();
    assert_eq!(left.1 - came.1, heat);
    println!("verdict books hold every element to the count, heat to 0 J");
    for (side, streams) in [("in", whole.comes()), ("out", whole.leaves())] {
        for (name, stream) in streams {
            println!("also {side} {name}: {:.2} t/h", tonnes(basis, stream));
        }
    }
}

/// Worst difference of a kind, as a share of what is allowed.
#[derive(Default)]
struct Worst(BTreeMap<&'static str, (f64, String, usize)>);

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

#[test]
fn a_second_calculation_finds_the_same_refinery() {
    let (basis, whole) = settled();
    let mut worst = Worst::default();
    let rows: Vec<[&str; 4]> = SECOND
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            cells.try_into().expect("four cells")
        })
        .collect();

    // 0.1% of a stream's weight for each component, and nothing in it that the second calculation does not know.
    let mut streams: BTreeMap<&str, BTreeMap<&str, f64>> = BTreeMap::new();
    for [place, component, unit, value] in &rows {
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
    for [place, quantity, unit, value] in &rows {
        let there: f64 = value.parse().unwrap();
        let row = [*place, *quantity, *unit];
        let stage = place.split_once('/');
        let (kind, found, allowed) = match (*place, *quantity) {
            _ if *unit == "kg/h" => continue,
            ("DEHEXANIZER", "efficiency") => ("sizes", columns[0].1.part, 1e-3 * there),
            ("REFORMER", "catalyst") => ("sizes", size.catalyst, 1e-3 * there),
            ("HYDROTREATER", "bed") => ("sizes", size.bed.bed_m3, 1e-3 * there),
            ("HYDROTREATER", "density") => ("sizes", size.bed.oil_kg_m3, 1e-3 * there),
            ("HYDROTREATER", "sulfur_in") => ("sizes", sulfur_ppmw(basis, oil), 1e-3 * there),
            ("HYDROTREATER", "sulfur_out") => {
                let left = bed.products.kinetics.outlet_sulfur_ppmw;
                ("sulfur left", left, 1e-2 * there)
            }
            ("HYDROTREATER", "outlet") => ("reactors", bed.outlet_k - 273.15, 0.5),
            ("HYDROTREATER", "hydrogen_taken") => {
                ("sulfur left", size.hydrotreater_gas[1], 1e-2 * there)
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
}

/// Leona's oil is cleaner than any that Bandar Abbas's runs began with, and only the range that this refinery states lets it in.
#[test]
fn the_plants_own_sulfur_range_refuses_leona() {
    let (basis, whole) = settled();
    let inlets = whole.rest.inlets("HYDROTREATER");
    let own = Site {
        sulfur_ppmw: SULFUR_PPMW,
        ..whole.units.site.clone()
    };
    let found =
        refinery::hydrotreater(basis, &own).evaluate_with_report(&basis.layout, &inlets, &[]);
    let Err(error) = found else {
        panic!("no refusal");
    };
    assert_eq!(
        error,
        ModelError::Hydrotreater(HydrotreaterError::Kinetics(HdsKineticError::OutsideDomain))
    );
    let here = sulfur_ppmw(basis, &inlets[0]);
    assert!(here < SULFUR_PPMW[0], "{here}");
    println!(
        "verdict refusal holds code {:?} at {here:.0} ppm where the plant's runs began with {:.0} to {:.0}",
        error.refusal_code(),
        SULFUR_PPMW[0],
        SULFUR_PPMW[1]
    );
}

/// With a fiftieth less catalyst the usual oil passes it faster than in any run behind the law, and the refusal says which limit that is.
#[test]
fn too_little_catalyst_for_the_oil_is_refused_by_name() {
    let (basis, whole) = settled();
    let inlets = whole.rest.inlets("HYDROTREATER");
    let mut small = whole.units.site.clone();
    small.bed.bed_m3 *= 0.98;
    let found =
        refinery::hydrotreater(basis, &small).evaluate_with_report(&basis.layout, &inlets, &[]);
    let Err(ModelError::OutsideRange {
        variable,
        value,
        supported,
    }) = found
    else {
        panic!("no refusal");
    };
    assert_eq!(
        (variable, supported),
        ("oil over catalyst (1/h)", [2.1, 2.34])
    );
    assert!((value - 2.3 / 0.98).abs() < 1e-6, "{value}");
}

/// The network settles only on streams that repeat themselves to the micromole. So what the bed takes may not jump when a little less gas comes, and hours
/// of the state file went round for ever because it did (RC-33.62). Sixty times 10 mmol less hydrogen come in here. The hydrogen that the bed takes then
/// moves by 9 µmol at most from one to the next, 3 for each µmol of sulfur. It jumped by 75 when the share of sulfur that leaves was counted in
/// billionths. And the share itself, before anything is counted, lies on a straight line: 1.5e-14 off it, and 9e-12 when the heat of the feed was first
/// rounded to whole joules.
#[test]
fn the_bed_takes_hydrogen_without_steps() {
    let (basis, whole) = settled();
    let inlets = whole.rest.inlets("HYDROTREATER");
    let coming = kmol(&inlets[1], H2);
    let run = |i: usize| {
        let gas = inlets[1].inventory.rows().keys();
        let left = basis.molecules(gas.map(|&ix| match ix {
            H2 => (ix, coming - i as f64 * 1e-5),
            _ => (ix, kmol(&inlets[1], ix)),
        }));
        let pascal = whole.units.site.bed.pressure_pa;
        let gas = basis.stream(left, joints::COOLED_K, pascal, CaloricPhase::Vapor);
        let kernel = whole.units.hydrotreater.inner();
        let run = kernel.evaluate_with_report(&basis.layout, &[inlets[0].clone(), gas], &[]);
        let products = run.unwrap().products;
        let share = products.kinetics.removed_fraction;
        (products.hydrogen_consumed_umol, share)
    };
    let (taken, shares): (Vec<i128>, Vec<f64>) = (0..60).map(run).unzip();
    let steps = taken.windows(2).map(|pair| (pair[1] - pair[0]).abs());
    let largest = steps.max().unwrap();
    let slope = (shares[59] - shares[0]) / 59.0;
    let off = |(i, share): (usize, &f64)| (share - shares[0] - slope * i as f64).abs();
    let bent = shares.iter().enumerate().map(off).fold(0.0, f64::max);
    println!(
        "the bed's hydrogen moves by at most {largest} µmol when 10 mmol less come in, and the share {bent:.1e} off a line"
    );
    assert!(slope > 0.0, "{slope:e}");
    assert!(largest <= 12, "{largest}");
    assert!(bent < 1e-13, "{bent:e}");
}

/// The lumps that come with the oil leave as they came, and all that the reactions take out of the oil arrives as hydrogen sulfide.
#[test]
fn naphtha_in_the_oil_passes_the_bed() {
    let (basis, whole) = settled();
    let inlets = whole.rest.inlets("HYDROTREATER");
    let effluent = whole.rest.outlet("HYDROTREATER", 0);
    let lumps: Vec<_> = (6..21).map(ComponentIx).collect();
    let came: f64 = lumps.iter().map(|ix| kmol(&inlets[0], *ix)).sum();
    assert!(came > 1.0, "{came}");
    for ix in lumps {
        let both = kmol(&inlets[0], ix) + kmol(&inlets[1], ix);
        assert!((kmol(effluent, ix) - both).abs() < 2e-9, "{ix:?}");
    }
    let sulfur = |stream: &ProcessStream| {
        let atoms = stream.inventory.elements(&basis.layout).unwrap().atoms_nmol;
        atoms[16]
    };
    assert_eq!(sulfur(effluent), sulfur(&inlets[0]) + sulfur(&inlets[1]));
    assert!(kmol(effluent, H2S) > kmol(&inlets[1], H2S));

    // The oil's own port still refuses what no hydrotreater's oil brings: hydrogen, and a component without a role.
    let kernel = whole.units.hydrotreater.inner();
    for ix in [H2, refinery::WATER] {
        let one = basis.molecules([(ix, 1.0)]);
        let one = basis.stream(one, 400.0, 1e5, CaloricPhase::Vapor);
        let parts = [inlets[0].inventory.clone(), one.inventory.clone()];
        let both = StreamInventory::mix(&basis.layout, &parts).unwrap();
        let mut wrong = inlets.clone();
        wrong[0].inventory = both;
        let error = kernel.evaluate_with_report(&basis.layout, &wrong, &[]);
        let Err(error) = error else {
            panic!("no refusal for {ix:?}");
        };
        assert!(
            matches!(error, ModelError::UncharacterizedComponent(found) if found == ix),
            "{ix:?}: {error:?}"
        );
    }
}

/// The units are as large as their feeds ask for, by their plants' own space velocities, and what is assumed about the joints is what the bead says.
#[test]
fn sizes_follow_the_plants_space_velocities() {
    let (basis, whole) = settled();
    let of = |quantity: &str| plant::plant("reformer/pashikanti", quantity);
    let naphtha = whole.outlet("DEHEXANIZER", 0);
    let t_h = tonnes(basis, naphtha);
    let here: f64 = refinery::reformer_train()
        .beds
        .iter()
        .map(|b| b.catalyst_kg)
        .sum();
    let per_hour = |feed: f64, catalyst: f64| feed * 1e3 / catalyst;
    let [ours, theirs] = [
        per_hour(t_h, here * whole.units.site.catalyst),
        per_hour(of("feed_rate"), here),
    ];
    assert!((ours / theirs - 1.0).abs() < 1e-12);
    // As much pentane as in the feed of the reformer's own plant.
    let masses = naphtha
        .inventory
        .cut_masses_fg(&basis.layout, &basis.weights);
    let pentane = masses.unwrap()[&lump(Lump::Paraffin(5))] as f64 / 1e18 / (10.0 * t_h);
    let limit = of("feed_p5") + of("feed_n5");
    assert!((pentane - limit).abs() < 1e-7 * limit, "{pentane} {limit}");
    // What the plant's hydrotreater was run with.
    let bed = whole.units.hydrotreater.inner();
    let bed = bed
        .evaluate_with_report(&basis.layout, &whole.rest.inlets("HYDROTREATER"), &[])
        .unwrap();
    assert!((bed.lhsv_per_hour - 2.3).abs() < 1e-9);
    println!(
        "also gas_to_oil {:.1} Nm3/m3, 163 at the plant",
        bed.gas_to_oil
    );
    println!(
        "also bed inlet {:.1} C, outlet {:.1} C, {:.1} ppm of sulfur left",
        whole.units.site.bed.inlet_k - 273.15,
        bed.outlet_k - 273.15,
        bed.products.kinetics.outlet_sulfur_ppmw
    );
    // Porvoo's isomers where its feed names them, the other drums' where it does not.
    let hexane = site::straight_run(Lump::Paraffin(6));
    assert_eq!(hexane.len(), 5);
    let ring = site::straight_run(Lump::Naphthene(6));
    assert_eq!(ring.len(), 2);
    let missing = Lump::Naphthene(9);
    assert_eq!(site::straight_run(missing), refinery::substances(missing));
    let duty = site::dehexanizer();
    assert_eq!((duty.trays.count, duty.trays.feed), (40, 20));
    assert_eq!(joints::COOLED_K, 311.0);
}

/// Behind the naphtha nobody knows a heavy cut, so its traces go one product further. As a plain liquid they would stay.
#[test]
fn traces_of_the_heavy_cuts_go_with_the_kerosene() {
    let (basis, whole) = settled();
    let [_, _, moved] = whole.tower.moved_kg;
    assert!(moved > 0.0 && moved < 1.0, "{moved}");
    let kernel = whole.front.tower.inner();
    let inlets = [
        whole.inlets("TOWER")[0].clone(),
        whole.inlets("TOWER")[1].clone(),
    ];
    let as_liquid = CrudeTowerKernel::new(
        &basis.card("crude-tower:l1"),
        site::leona::crude(lump, heavy, Known::AsLiquid),
        kernel.operation().clone(),
        &basis.weights,
        &basis.caloric,
    );
    let other = as_liquid
        .unwrap()
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    assert_eq!(other.moved_kg[2], 0.0);
    let grams = |stream: &ProcessStream, ix: ComponentIx| {
        let masses = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights);
        masses.unwrap().get(&ix).copied().unwrap_or(0) as f64 / 1e15
    };
    let mut there = 0.0;
    for number in site::leona::HEAVY {
        let ix = heavy(number);
        for (product, plain) in other.output.outlets.iter().enumerate().take(7) {
            let here = grams(whole.outlet("TOWER", product), ix);
            match product {
                0 | 1 => {
                    assert_eq!(here, 0.0);
                    there += grams(plain, ix);
                }
                2 => {}
                // The others do not change, but for what rounding leaves over.
                _ => assert!((here - grams(plain, ix)).abs() < 1e-3),
            }
        }
    }
    assert!(
        (there / (1e3 * moved) - 1.0).abs() < 1e-2,
        "{there} g and {moved} kg"
    );
    println!("also heavy_cuts_in_the_naphtha {there:.1} g/h go with the kerosene");
}
