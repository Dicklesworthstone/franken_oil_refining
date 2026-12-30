//! What a month sends up its chimneys (RC-45, a first use of BD-121's `forl-emissions`): carbon dioxide and sulfur dioxide by source.
//!
//! A settled hour has every flue gas as a stream of molecules, so nothing here is reckoned with a factor for a ton of fuel. `forl-emissions` wants the
//! whole month told, the hours in which the refinery stood as well, and refuses a month with a gap.

use super::hours::{HOUR_NS, Named, Works};
use super::managers::Played;
use super::outside::quoted;
use super::plant::{DAY_NS, FG_PER_TON};
use super::site::{own_gas, refinery::id, sulfur};
use forl_emissions::{
    AttributionPlan, EmissionInterval, EmissionPeriod, OutletDestination, OutletId, OutletRoute,
    PhysicalEmissions, Pollutant, SourceClass, SourceEmissions, SourceRef,
};
use forl_flowsheet::network::{Digest32, SimTimeNs};
use std::collections::BTreeMap;

const CARBON: usize = 6;

/// Each chimney: what its gas is called in an hour, the outlet that it leaves by, and what kind of source that is.
pub fn chimneys() -> Vec<(&'static str, OutletId, SourceClass)> {
    let fires = own_gas::PRODUCTS.iter();
    let fires = fires.filter(|product| product.0.starts_with("flue gas"));
    let others = [
        (
            ("cracker flue gas", "CRACKER", 3),
            SourceClass::FccRegenerator,
        ),
        // The hydrogen plant burns there what its purifier leaves, so the carbon of its feed goes up here too.
        (("flue gas", "FURNACE", 0), SourceClass::SmrProcess),
    ];
    let all = others.into_iter().chain(fires.map(|&fire| match fire.1 {
        sulfur::UNIT => (fire, SourceClass::SruTailGas),
        _ => (fire, SourceClass::StationaryCombustion),
    }));
    let all = all.map(|((name, unit, port), kind)| {
        let outlet = OutletId {
            unit: id(unit),
            port: port as u16,
        };
        (name, outlet, kind)
    });
    all.collect()
}

/// All that went up in a played month, by chimney.
pub fn month(works: &Works, played: &Played, days: usize) -> Result<EmissionPeriod, String> {
    let chimneys = chimneys();
    let names: Vec<_> = chimneys.iter().map(|chimney| chimney.0).collect();
    let names = Digest32::of(
        "forl.refinery-month.chimneys.v1",
        names.join("\n").as_bytes(),
    );
    let routes = chimneys.iter().map(|(_, outlet, kind)| OutletRoute {
        outlet: outlet.clone(),
        destination: OutletDestination::Air(SourceRef {
            unit: outlet.unit.clone(),
            class: *kind,
            stack: None,
        }),
    });
    let plan = AttributionPlan::new(names, routes).map_err(|why| format!("{why:?}"))?;
    let each = played.ran.iter().map(|ran| {
        let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
        let gases = chimneys.iter().map(|(name, outlet, _)| {
            let gas = hour.leaves.iter().find(|stream| stream.0 == *name);
            let gas = gas.ok_or(format!("no {name} leaves"))?;
            let hours = works.times(&gas.1, ran.hours);
            let hours = hours.map_err(|why| format!("{name}: {why:?}"))?;
            Ok((outlet.clone(), hours.inventory))
        });
        let gases = gases.collect::<Result<BTreeMap<_, _>, String>>()?;
        let weights = &works.basis.weights;
        let gone = PhysicalEmissions::evaluate(&plan, works.layout(), weights, ran.from, &gases);
        let gone = gone.map_err(|why| format!("{why:?}"))?;
        let end = SimTimeNs(ran.from.0 + i64::from(ran.of) * HOUR_NS);
        EmissionInterval::new(ran.from, end, gone, hour.digest()).map_err(|why| format!("{why:?}"))
    });
    let each = each.collect::<Result<Vec<_>, String>>()?;
    let end = SimTimeNs(days as i64 * DAY_NS);
    EmissionPeriod::integrate(SimTimeNs(0), end, &each).map_err(|why| format!("{why:?}"))
}

/// Carbon in some streams of an hour, nmol.
pub fn carbon<'a>(works: &Works, streams: impl IntoIterator<Item = &'a Named>) -> i128 {
    let each = streams.into_iter().map(|(_, stream)| {
        let elements = stream.inventory.elements(works.layout());
        elements.expect("a stream of this refinery").atoms_nmol[CARBON]
    });
    each.sum()
}

/// A line for each chimney, the one with the most carbon dioxide first, and then one for all of them.
pub fn told(
    month: u64,
    manager: &str,
    works: &Works,
    played: &Played,
    up: &EmissionPeriod,
) -> Result<Vec<String>, String> {
    let tons = |fg: i128| fg as f64 / FG_PER_TON as f64;
    let gases = |gone: &SourceEmissions| {
        let of = |gas| tons(gone.pollutant(gas).map_or(0, |record| record.mass_fg()));
        format!(
            "\"co2_t\":{:.3},\"so2_t\":{:.6}",
            of(Pollutant::Co2),
            of(Pollutant::So2)
        )
    };
    let most = |gone: &SourceEmissions| {
        let record = gone.pollutant(Pollutant::Co2);
        std::cmp::Reverse(record.map_or(0, |record| record.mass_fg()))
    };
    let mut sources: Vec<_> = up.sources().iter().collect();
    sources.sort_by_key(|(_, gone)| most(gone));
    let begins = format!("{{\"month\":{month},\"air\":{}", quoted(manager));
    let mut lines: Vec<_> = sources
        .into_iter()
        .map(|(source, gone)| {
            format!(
                "{begins},\"chimney\":\"{}\",\"kind\":\"{}\",{}}}",
                source.unit,
                source.class.as_str(),
                gases(gone)
            )
        })
        .collect();
    let (mut crude_fg, mut came) = (0, 0);
    for ran in &played.ran {
        let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
        crude_fg += works.mass_fg(&hour.crude().inventory) as i128 * i128::from(ran.hours);
        came += carbon(works, &hour.comes) * i128::from(ran.hours);
    }
    let gone = up.total().elements().atoms_nmol[CARBON];
    // A month in which nothing ran sends up nothing.
    let of = |part: f64, whole: f64| if whole == 0.0 { 0.0 } else { part / whole };
    let co2 = up.total().pollutant(Pollutant::Co2);
    let co2 = tons(co2.map_or(0, |record| record.mass_fg()));
    lines.push(format!(
        "{begins},\"hours\":{},{},\"crude_t\":{:.1},\"co2_kg_a_ton_of_crude\":{:.2},\"carbon_up_pct\":{:.3}}}",
        played.hours,
        gases(up.total()),
        tons(crude_fg),
        1000.0 * of(co2, tons(crude_fg)),
        100.0 * of(gone as f64, came as f64)
    ));
    Ok(lines)
}
