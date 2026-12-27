//! What the refinery makes of another crude than its own (RC-33.84): mixtures of Leona and Merey at the eight settings of the month in
//! `crates/forl-world/examples/refinery_month`.
//!
//! The refinery stands as it was built for Leona. For each mixture its reformer's inlets are set once, in the usual hour, and hold for all settings.
//!
//! `cargo run --release -p forl-flowsheet --example crude_choice -- [STEP]` prints one table for the mixtures from 0 to 1,000 thousandths of Merey in
//! steps of STEP, 50 if it is not given:
//!
//! ```text
//! merey  kerosene  diesel  gas_oil  name  value  unit
//! 200    1000      1000    1000     ...
//! ```
//!
//! - Kerosene, diesel and gas oil are thousandths of what the crude tower draws in the usual hour.
//! - `refused` is the code of a refusal, 0 where it has none, and its unit says which part refused and why. A setting that is refused has no other row.
//! - `atoms_lost` and `heat_lost` count what came to the site and neither left it nor stayed: they have to be 0.
//! - `beside` counts the millionths by which the reformer's splitter was moved to leave a circle of rounded counts.
//! - `product.*` leave the site, before it burns its own gas. What follows them is the refinery's steam and electricity.
//!
//! numbers: invented (the settings of the month)

#![allow(dead_code)]

#[path = "crude_refinery.rs"]
pub mod site;

use forl_flowsheet::RunError;
use site::cooling::Uncooled;
use site::pumps::Unlifted;
use site::refinery::{Basis, ExampleError, Site};
use site::{Hour, Whole, cooling, crudes, gas_machines, own_gas, pumps, tonnes};

/// Kerosene, diesel and gas oil in thousandths of the usual: `MENU` of the month's managers.
pub const MENU: [[u32; 3]; 8] = [
    [1000, 1000, 1000],
    [850, 1000, 1000],
    [1000, 920, 1000],
    [1000, 1000, 850],
    [1000, 1030, 1000],
    [1100, 1000, 1000],
    [1150, 960, 1000],
    [1200, 950, 1000],
];

pub fn hour(setting: [u32; 3]) -> Hour {
    let [kerosene, diesel, gas_oil] = setting.map(|thousandths| f64::from(thousandths) / 1e3);
    Hour {
        kerosene,
        diesel,
        gas_oil,
        ..Hour::default()
    }
}

/// The code of a refusal and its words.
pub type Refusal = (Option<u16>, String);

pub fn refusal(error: RunError<ExampleError>) -> Refusal {
    let code = error.refusal_code_with(ExampleError::refusal_code);
    (code, format!("{error:?}"))
}

/// The refinery as it was built for Leona, and the aromatics that its reformer makes of her.
pub struct Built {
    pub site: Site,
    pub aromatics: f64,
}

impl Built {
    pub fn for_leona() -> Result<Self, Refusal> {
        let basis = site::basis();
        let whole = site::run(&basis).map_err(refusal)?;
        Ok(Self {
            aromatics: site::aromatics(&whole),
            site: whole.units.site,
        })
    }

    /// The network of a mixture, and the refinery set for it.
    pub fn takes(&self, merey_thousandths: u32) -> Result<(Basis, Site), Refusal> {
        let basis = site::basis_of(crudes::blend(merey_thousandths));
        let site = site::suited(&basis, &self.site, self.aromatics).map_err(refusal)?;
        Ok((basis, site))
    }
}

/// Name, value and unit.
pub type Row = (String, f64, &'static str);

/// The oils from the towers whose heavy cuts were measured, and where they leave.
const RUN: [(&str, &str, usize); 4] = [
    ("diesel", "DIESELS", 0),
    ("gas_oil", "GASOILS", 0),
    ("heavy_gas_oil", "VACUUM", 3),
    ("vacuum_residue", "VACUUM", 4),
];

/// One setting of one mixture.
pub fn rows(basis: &Basis, site: &Site, setting: [u32; 3]) -> Result<Vec<Row>, Refusal> {
    let whole = site::run_in(basis, hour(setting), site).map_err(refusal)?;
    let mut rows = vec![
        ("cooler".into(), site.cooler_k, "K"),
        ("beside".into(), whole.units.site.beside as f64, "1e-6"),
        ("aromatics".into(), site::aromatics(&whole), "%"),
    ];
    let [came, left] = whole.books(basis);
    let atoms = came.0.iter().zip(left.0);
    let atoms: u128 = atoms.map(|(came, left)| came.abs_diff(left)).sum();
    let heat = (came.1 + whole.heat_j()).abs_diff(left.1);
    rows.push(("atoms_lost".into(), atoms as f64, "nmol"));
    rows.push(("heat_lost".into(), heat as f64, "J"));
    let residue = &whole.vacuum.output.outlets[4];
    rows.push((
        "carbon_residue".into(),
        site::carbon_residue(basis, residue),
        "%",
    ));
    rows.push(("vacuum_residue".into(), tonnes(basis, residue), "t/h"));
    treated(basis, &whole, &mut rows)?;
    // How thick the towers' oils run. An oil without a viscosity has no row.
    for (name, unit, index) in RUN {
        let runs = site::runs(basis, whole.outlet(unit, index));
        for (runs, kelvin) in runs.into_iter().zip(["333K", "372K"]) {
            if let Some(between) = runs {
                rows.push((
                    format!("viscosity_{kelvin}.{name}"),
                    between.middle,
                    "mm2/s",
                ));
            }
        }
    }
    for (name, stream) in whole.leaves() {
        let name = format!("product.{}", name.replace(' ', "_"));
        rows.push((name, tonnes(basis, stream), "t/h"));
    }
    powered(basis, &whole, &mut rows)?;
    Ok(rows)
}

/// The diesel before and behind its bed, and how near the bed is to the ends of its law.
fn treated(basis: &Basis, whole: &Whole<'_>, rows: &mut Vec<Row>) -> Result<(), Refusal> {
    let inlets = whole.rest.inlets("HYDROTREATER");
    let bed = whole.units.hydrotreater.inner();
    let bed = bed.evaluate_with_report(&basis.layout, &inlets, &[]);
    let bed = bed.map_err(|error| (error.refusal_code(), format!("{error:?}")))?;
    let sulfur = site::sulfur_ppmw(basis, &inlets[0]);
    rows.extend([
        ("diesel_sulfur_in".into(), sulfur, "ppmw"),
        (
            "diesel_sulfur_out".into(),
            bed.products.product_sulfur_ppmw,
            "ppmw",
        ),
        ("oil_over_catalyst".into(), bed.lhsv_per_hour, "1/h"),
        ("gas_over_oil".into(), bed.gas_to_oil, "Nm3/m3"),
    ]);
    Ok(())
}

/// Steam and electricity.
fn powered(basis: &Basis, whole: &Whole<'_>, rows: &mut Vec<Row>) -> Result<(), Refusal> {
    let own = own_gas::run(basis, whole, &site::parted(basis, whole)).map_err(refusal)?;
    let pushed = gas_machines::run(basis, whole);
    let pushed = pushed.map_err(|error| (error.refusal_code(), format!("{error:?}")))?;
    let shed = cooling::run(whole, &own, &pushed, 0);
    let shed = shed.map_err(|error| {
        let code = match &error {
            Uncooled::Water(error) => error.refusal_code(),
            Uncooled::Tower(error) => error.refusal_code(),
        };
        (code, format!("{error:?}"))
    })?;
    let lifted = pumps::run(basis, whole, &own, shed.heat_w());
    let lifted = lifted.map_err(|error| {
        let code = match &error {
            Unlifted::Water(error) => error.refusal_code(),
            Unlifted::Pump(_, error) => Some(error.refusal_code()),
        };
        (code, format!("{error:?}"))
    })?;
    let turned = own.steam.mains.watt();
    let pushed: f64 = pushed.iter().map(gas_machines::Pushed::watt).sum();
    let lifted: f64 = lifted.iter().map(pumps::Lifted::wire_w).sum();
    let left = turned - pushed - lifted - shed.fans_w - own.steam.cold.watt;
    for (name, watt) in [
        ("fuel_gas_burnt", own.gas.gross_j / own_gas::HOUR_S),
        ("turbine", turned),
        ("gas_machines", pushed),
        ("pumps", lifted),
        ("propane_loop", own.steam.cold.watt),
        ("cooling_fans", shed.fans_w),
        ("heat_into_the_tower", shed.heat_w()),
        ("power_left", left),
    ] {
        rows.push((name.into(), watt / 1e6, "MW"));
    }
    rows.push(("steam_left".into(), own.steam.left() / 1e3, "t/h"));
    Ok(())
}

/// All at once, each on a thread of its own.
pub fn at_once<T: Sync, R: Send>(all: &[T], run: impl Fn(&T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|scope| {
        let run = &run;
        let each: Vec<_> = all
            .iter()
            .map(|one| scope.spawn(move || run(one)))
            .collect();
        each.into_iter().map(|one| one.join().unwrap()).collect()
    })
}

fn main() -> Result<(), String> {
    let step = std::env::args().nth(1).map(|step| step.parse());
    let step: u32 = step.unwrap_or(Ok(50)).map_err(|e| format!("a step: {e}"))?;
    if step == 0 {
        return Err("a step above 0".into());
    }
    let built = Built::for_leona().map_err(|refusal| format!("{refusal:?}"))?;
    let shares: Vec<_> = (0..=1000).step_by(step as usize).collect();
    let texts = at_once(&shares, |merey| {
        let taken = built.takes(*merey);
        MENU.map(|setting| {
            let found = match &taken {
                Ok((basis, site)) => rows(basis, site, setting),
                Err(refusal) => Err(refusal.clone()),
            };
            let [kerosene, diesel, gas_oil] = setting;
            let start = format!("{merey}\t{kerosene}\t{diesel}\t{gas_oil}");
            let line = |(name, value, unit): Row| format!("{start}\t{name}\t{value}\t{unit}\n");
            match found {
                Ok(rows) => rows.into_iter().map(line).collect::<String>(),
                Err((code, words)) => {
                    format!("{start}\trefused\t{}\t{words}\n", code.unwrap_or(0))
                }
            }
        })
        .concat()
    });
    println!("merey\tkerosene\tdiesel\tgas_oil\tname\tvalue\tunit");
    print!("{}", texts.concat());
    Ok(())
}
