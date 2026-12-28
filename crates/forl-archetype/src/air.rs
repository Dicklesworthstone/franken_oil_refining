//! What an hour sends up the refinery's chimneys, counted by `forl-emissions`.
//!
//! A settled hour has every flue gas as a stream of molecules. So carbon dioxide and sulfur dioxide are counted here, and no factor for a ton of fuel is used.
//!
//! The refinery has no sulfur plant and no flare. Its acid gases leave as they are, and what a sulfur plant would let go is not in these numbers.
//!
//! numbers: none (all come from the settled hour)

use super::choice::{Refusal, hour, refusal};
use super::site;

use forl_emissions::{
    AttributionPlan, EmissionError, OutletDestination, OutletId, OutletRoute, PhysicalEmissions,
    Pollutant, SourceClass, SourceEmissions, SourceRef,
};
use forl_flowsheet::network::{Digest32, ProcessStream, SimTimeNs};
use site::own_gas::{self, OwnGas};
use site::refinery::{Basis, Site, id};
use site::{PRODUCTS, Whole, tonnes};

/// The names of the gases that go up, as [`Whole::leaves`] and [`OwnGas::leaves`] have them.
fn goes_up(name: &str) -> bool {
    name == "cracker flue gas" || name.starts_with("flue gas")
}

/// Each chimney: the name of its gas, and what `forl-emissions` calls its source.
pub fn chimneys() -> Vec<(&'static str, OutletId, SourceClass)> {
    let all = PRODUCTS.iter().chain(&site::refinery::PRODUCTS);
    let all = all.chain(&own_gas::PRODUCTS);
    let up = all.filter(|product| goes_up(product.0));
    let up = up.map(|&(name, unit, port)| {
        let kind = match unit {
            "CRACKER" => SourceClass::FccRegenerator,
            // The hydrogen plant burns there what its purifier leaves, so the carbon of its feed goes up here too.
            "FURNACE" => SourceClass::SmrProcess,
            _ => SourceClass::StationaryCombustion,
        };
        let outlet = OutletId {
            unit: id(unit),
            port: port as u16,
        };
        (name, outlet, kind)
    });
    up.collect()
}

/// The source of a chimney among [`PhysicalEmissions::sources`].
pub fn source((_, outlet, class): &(&'static str, OutletId, SourceClass)) -> SourceRef {
    SourceRef {
        unit: outlet.unit.clone(),
        class: *class,
        stack: None,
    }
}

/// All that goes up in this hour. `own`: how the hour burns its own gas.
pub fn up(
    basis: &Basis,
    whole: &Whole<'_>,
    own: &OwnGas,
) -> Result<PhysicalEmissions, EmissionError> {
    let chimneys = chimneys();
    let names: Vec<_> = chimneys.iter().map(|chimney| chimney.0).collect();
    let names = names.join("\n");
    let names = Digest32::of("forl.refinery.chimneys.v1", names.as_bytes());
    let routes = chimneys.iter().map(|chimney| OutletRoute {
        outlet: chimney.1.clone(),
        destination: OutletDestination::Air(source(chimney)),
    });
    let plan = AttributionPlan::new(names, routes)?;
    let mut leaves: Vec<(&str, &ProcessStream)> = whole.leaves();
    leaves.extend(own.leaves());
    let gases = chimneys.into_iter().filter_map(|(name, outlet, _)| {
        let gas = leaves.iter().find(|stream| stream.0 == name)?;
        Some((outlet, gas.1.inventory.clone()))
    });
    // A gas that is not there is no zero: the evaluation names the chimney that it misses.
    let gases = gases.collect();
    PhysicalEmissions::evaluate(&plan, &basis.layout, &basis.weights, SimTimeNs(0), &gases)
}

/// What goes up one chimney in an hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Plume {
    pub gas: &'static str,
    pub kind: &'static str,
    pub co2_t_h: f64,
    pub co_kg_h: f64,
    pub so2_kg_h: f64,
}

impl Plume {
    fn new(gas: &'static str, kind: &'static str, gone: &SourceEmissions) -> Self {
        let kilograms = |pollutant| {
            let record = gone.pollutant(pollutant);
            record.map_or(0.0, |record| record.mass_fg() as f64 / 1e18)
        };
        Self {
            gas,
            kind,
            co2_t_h: kilograms(Pollutant::Co2) / 1e3,
            co_kg_h: kilograms(Pollutant::Co),
            so2_kg_h: kilograms(Pollutant::So2),
        }
    }
}

/// An hour's chimneys, the one with the most carbon dioxide first, all of them together, and the crude that came, t/h.
pub struct Plumes {
    pub each: Vec<Plume>,
    pub all: Plume,
    pub crude_t_h: f64,
}

/// The chimneys of one setting, as [`super::choice::rows`] has its hour.
pub fn plumes(basis: &Basis, site: &Site, setting: [u32; 3]) -> Result<Plumes, Refusal> {
    let whole = site::run_in(basis, hour(setting), site).map_err(refusal)?;
    let own = own_gas::run(basis, &whole, &site::parted(basis, &whole)).map_err(refusal)?;
    let gone = up(basis, &whole, &own).map_err(|error| (None, format!("{error:?}")))?;
    let mut each: Vec<_> = chimneys()
        .iter()
        .map(|chimney| {
            Plume::new(
                chimney.0,
                chimney.2.as_str(),
                &gone.sources()[&source(chimney)],
            )
        })
        .collect();
    each.sort_by(|a, b| b.co2_t_h.total_cmp(&a.co2_t_h));
    let crude = whole.comes().into_iter().find(|feed| feed.0 == "crude");
    Ok(Plumes {
        each,
        all: Plume::new("all chimneys", "", gone.total()),
        crude_t_h: crude.map_or(0.0, |crude| tonnes(basis, crude.1)),
    })
}
