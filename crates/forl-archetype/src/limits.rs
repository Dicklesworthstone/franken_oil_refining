//! What holds this refinery back: every limit that its units told of in an hour, the one with the least room first (BD-111).
//!
//! A mixer and a unit that divides by a fixed rule have none. A limit of the kind `Physical` is the plant's own. `ModelAssumption` is where a model was not set or tested, and the
//! unit itself could go on.
//!
//! numbers: none (all come from the settled hour)

use super::choice::{Refusal, hour, refusal};
use super::site::refinery::{Basis, Site};
use super::site::{self, own_gas};

pub use forl_flowsheet::limits::*;

/// The limits of one setting, as [`super::choice::rows`] has its hour.
pub fn nearest(basis: &Basis, site: &Site, setting: [u32; 3]) -> Result<Vec<PlantLimit>, Refusal> {
    let whole = site::run_in(basis, hour(setting), site).map_err(refusal)?;
    let own = own_gas::run(basis, &whole, &site::parted(basis, &whole)).map_err(refusal)?;
    let parts = [
        &whole.first,
        &whole.rest.result,
        &*whole.rest.columns,
        &whole.rest.fire,
        &own.washed,
        &own.burnt,
        &own.naphtha.ledger,
    ];
    let mut all: Vec<_> = parts.iter().flat_map(|part| part.limits()).collect();
    nearest_first(&mut all);
    Ok(all)
}
