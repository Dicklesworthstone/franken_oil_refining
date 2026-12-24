//! What leaves the reformer that Pashikanti followed (2011), substance by substance, as its analyses and its weights say (RC-33.44, RC-33.45).

use crate::light_column::printed;
use forl_flowsheet::network::hydrocarbons::Hydrocarbons;
use std::collections::HashMap;
use std::sync::LazyLock;

/// What the plant's table calls the substances. Butylenes count as isobutane and propylene as propane.
pub const GASES: [(&str, &str); 10] = [
    ("h2", "hydrogen"),
    ("c1", "methane"),
    ("c2", "ethane"),
    ("c3", "propane"),
    ("propylene", "propane"),
    ("ic4", "isobutane"),
    ("butylene", "isobutane"),
    ("nc4", "n-butane"),
    ("ic5", "isopentane"),
    ("nc5", "n-pentane"),
];
const AROMATICS: [(&str, &str); 8] = [
    ("a6", "benzene"),
    ("a7", "toluene"),
    ("a8_1", "ethylbenzene"),
    ("a8_2", "p-xylene"),
    ("a8_3", "m-xylene"),
    ("a8_4", "o-xylene"),
    ("a9", "1,2,4-trimethylbenzene"),
    ("a10", "1,2,4,5-tetramethylbenzene"),
];
/// The rows in which the table prints the reformate's paraffins, and what stands in them: one carbon atom fewer than the row says.
const PARAFFINS: [(&str, [&str; 2]); 4] = [
    ("C6", ["n-pentane", "isopentane"]),
    ("C7", ["n-hexane", "2-methylpentane"]),
    ("C8", ["n-heptane", "2-methylhexane"]),
    ("C9", ["n-octane", "2-methylheptane"]),
];
/// Vapor, LPG and reformate, mol/s of each substance.
pub struct Products {
    pub names: Vec<&'static str>,
    pub streams: [Vec<f64>; 3],
}

pub static PRODUCTS: LazyLock<Products> = LazyLock::new(|| {
    let read = printed("reformer/pashikanti");
    let number = |name: String| read.get(name.as_str()).copied().unwrap_or(0.0);
    let kg_mol = |name: &str| Hydrocarbons::new(&[name]).unwrap().kg_mol()[0];
    let mut names: Vec<&'static str> = Vec::new();
    let mut moles: [HashMap<&str, f64>; 3] = Default::default();
    let mut fill = |i: usize, rate: &str, parts: Vec<(&'static str, f64)>| {
        let whole: f64 = parts.iter().map(|(_, w)| w).sum();
        for (name, w) in parts {
            if w > 0.0 && !names.contains(&name) {
                names.push(name);
            }
            *moles[i].entry(name).or_default() += w / whole * read[rate] / 3.6 / kg_mol(name);
        }
    };
    for (i, stream) in ["vapor", "lpg"].into_iter().enumerate() {
        let weigh = |(key, name): (&str, &'static str)| {
            (name, number(format!("{stream}_{key}")) * kg_mol(name))
        };
        fill(i, &format!("{stream}_rate"), GASES.map(weigh).to_vec());
    }
    let ring = read["reformate_n5"];
    let mut parts = vec![
        ("cyclopentane", ring),
        ("methylcyclohexane", read["reformate_naphthenes"] - ring),
    ];
    parts.extend(AROMATICS.map(|(key, name)| (name, number(format!("reformate_{key}")))));
    for (row, pair) in PARAFFINS {
        let half = number(format!("reformate_paraffin_row_printed_{row}")) / 2.0;
        parts.extend(pair.map(|name| (name, half)));
    }
    fill(2, "reformate_rate", parts);
    let streams = moles.map(|of| {
        let each = names.iter();
        each.map(|n| of.get(n).copied().unwrap_or(0.0)).collect()
    });
    Products { names, streams }
});
