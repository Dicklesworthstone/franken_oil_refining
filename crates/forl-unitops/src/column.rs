//! Serial L1 atmospheric-column draw boundaries on an exact interval inventory.
use crate::cdu::{CutCard, CutError, CutProducts, Draw};
use crate::pumparound::{PumparoundCard, PumparoundDraw, PumparoundError, VolatilityFeed};
use forl_stream::{AtomicWeights, ComponentIx, ComponentLayout, InventoryError, StreamInventory, TraceAccount};
use forl_thermo_bridge::vapor_pressure::{LeeKeslerCard, VaporPressureError};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct ColumnBoundary {
    pub outlet: Draw,
    pub temperature_k: f64,
    pub requested_kg_per_hour: u64,
    pub duty_j_per_hour: u64,
    pub pumparound: PumparoundCard,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceOutlet {
    Residue,
    SourWater,
}

#[derive(Debug)]
pub struct BoundaryRun {
    pub fit: PumparoundDraw,
    /// Physical product mass, including organic chlorine carried with its component.
    pub mass_fg: i128,
}

#[derive(Debug)]
pub struct ColumnRun {
    pub products: CutProducts,
    pub boundaries: Vec<BoundaryRun>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ColumnError {
    ZeroInterval,
    InvalidBoundaryOrder(Draw),
    InvalidTemperature(Draw),
    MissingTraceRoute(TraceAccount),
    BoundTraceRoute(ComponentIx),
    MissingProperty { outlet: Draw, component: ComponentIx },
    Property { outlet: Draw, component: ComponentIx, error: VaporPressureError },
    Inventory(InventoryError),
    RateOverflow,
    Fit { outlet: Draw, error: PumparoundError },
    Cut(CutError),
    /// Integer kg/h fit passed, but the actual split of native ledger quanta missed the requested tolerance.
    PhysicalRate { outlet: Draw, mass_fg: i128, interval_seconds: u64, requested_kg_per_hour: u64, tolerance_kg_per_hour: u64 },
}

// 3,600 s/h divided by 10^18 fg/kg reduces to 9 / (2.5 × 10^15).
// Divide the inventory before multiplying by nine so even i128::MAX fg fits.
fn rate_parts(mass_fg: i128, denominator: u128) -> Result<(u128, u128), ColumnError> {
    let mass = u128::try_from(mass_fg).map_err(|_| ColumnError::RateOverflow)?;
    let tail = (mass % denominator) * 9;
    Ok((mass / denominator * 9 + tail / denominator, tail % denominator))
}

fn total_mass(masses: &BTreeMap<ComponentIx, i128>) -> Result<i128, ColumnError> {
    masses.values().try_fold(0i128, |sum, &m| sum.checked_add(m).ok_or(ColumnError::RateOverflow))
}

/// Round the aggregate once (nearest, ties even), then assign the remaining
/// integer kg/h to the largest fractional contributions, tied by component ID.
fn component_rates(
    masses: &BTreeMap<ComponentIx, i128>,
    denominator: u128,
) -> Result<(Vec<VolatilityFeed>, u64), ColumnError> {
    let (whole, remainder) = rate_parts(total_mass(masses)?, denominator)?;
    let round_up = remainder * 2 > denominator || (remainder * 2 == denominator && whole % 2 == 1);
    let total = u64::try_from(whole + u128::from(round_up)).map_err(|_| ColumnError::RateOverflow)?;
    let mut rows = Vec::with_capacity(masses.len());
    let mut remainders = Vec::with_capacity(masses.len());
    let mut floors = 0u64;
    for (&component, &mass) in masses {
        let (floor, remainder) = rate_parts(mass, denominator)?;
        let rate_kg_per_hour = u64::try_from(floor).map_err(|_| ColumnError::RateOverflow)?;
        floors += rate_kg_per_hour; // floor sum <= checked aggregate.
        remainders.push((std::cmp::Reverse(remainder), rows.len()));
        rows.push(VolatilityFeed { component, rate_kg_per_hour, relative_volatility: 1.0 });
    }
    remainders.sort_unstable();
    for (_, index) in remainders.into_iter().take((total - floors) as usize) {
        rows[index].rate_kg_per_hour += 1;
    }
    Ok((rows, total))
}

/// Apply selected offgas through atmospheric-gas-oil boundaries in top-to-bottom
/// order. Each draw sees the actual remaining stock. Unbound traces bypass
/// the hydrocarbon cuts according to their explicit final destinations.
pub fn run_column(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    weights: &AtomicWeights,
    interval_seconds: u64,
    properties: &BTreeMap<ComponentIx, LeeKeslerCard>,
    free_traces: &BTreeMap<TraceAccount, TraceOutlet>,
    boundaries: &[ColumnBoundary],
) -> Result<ColumnRun, ColumnError> {
    if interval_seconds == 0 {
        return Err(ColumnError::ZeroInterval);
    }
    if feed.layout_digest() != layout.digest() {
        return Err(ColumnError::Inventory(InventoryError::LayoutMismatch));
    }
    let denominator = u128::from(interval_seconds) * 2_500_000_000_000_000;
    let mut prev = None;
    for stage in boundaries {
        let port = stage.outlet as usize;
        if port >= Draw::AtmosphericResidue as usize || prev.is_some_and(|p| port <= p) {
            return Err(ColumnError::InvalidBoundaryOrder(stage.outlet));
        }
        if !stage.temperature_k.is_finite() || stage.temperature_k <= 0.0 {
            return Err(ColumnError::InvalidTemperature(stage.outlet));
        }
        prev = Some(port);
    }
    for &trace in free_traces.keys() {
        if let TraceAccount::OrganicChlorine(ix) = trace {
            return Err(ColumnError::BoundTraceRoute(ix));
        }
    }
    let mut bound = Vec::new();
    let mut water = Vec::new();
    let mut residue = Vec::new();
    for (&trace, &amount) in feed.traces() {
        let target = if matches!(trace, TraceAccount::OrganicChlorine(_)) {
            &mut bound
        } else {
            match free_traces.get(&trace).ok_or(ColumnError::MissingTraceRoute(trace))? {
                TraceOutlet::Residue => &mut residue,
                TraceOutlet::SourWater => &mut water,
            }
        };
        target.push((trace, amount));
    }
    let mut remaining = StreamInventory::new(layout, feed.rows().iter().map(|(&ix, &row)| (ix, row)), bound)
        .map_err(ColumnError::Inventory)?;
    let empty = StreamInventory::new(layout, [], []).map_err(ColumnError::Inventory)?;
    let mut products = CutProducts { streams: std::array::from_fn(|_| empty.clone()), receipts: Vec::new() };
    let mut runs = Vec::with_capacity(boundaries.len());

    for stage in boundaries {
        let masses = remaining.cut_masses_fg(layout, weights).map_err(ColumnError::Inventory)?;
        let (mut rows, total) = component_rates(&masses, denominator)?;
        let target = stage.requested_kg_per_hour;
        let outlet = stage.outlet;
        // Complete withdrawal and no withdrawal have exact recoveries independent of volatility.
        if target > 0 && target < total {
            for row in &mut rows {
                let component = row.component;
                let card = properties.get(&component).ok_or(ColumnError::MissingProperty { outlet, component })?;
                // All bins use the same reference pressure (1 Pa). The fit removes the common log offset.
                row.relative_volatility = card.saturation_pressure_pa(stage.temperature_k)
                    .map_err(|error| ColumnError::Property { outlet, component, error })?;
            }
        }
        let fit = stage.pumparound.fit(outlet, &rows, target, stage.duty_j_per_hour)
            .map_err(|error| ColumnError::Fit { outlet, error })?;
        let mut split = CutCard::new(layout, fit.draw.card_rows()).map_err(ColumnError::Cut)?
            .run(layout, &remaining).map_err(ColumnError::Cut)?;
        std::mem::swap(&mut products.streams[outlet as usize], &mut split.streams[outlet as usize]);
        let mass_fg = total_mass(&products.stream(outlet).cut_masses_fg(layout, weights).map_err(ColumnError::Inventory)?)?;
        let (actual, fraction) = rate_parts(mass_fg, denominator)?;
        let tol = stage.pumparound.draw_tolerance_kg_per_hour();
        let upper = u128::from(target) + u128::from(tol);
        if actual < u128::from(target.saturating_sub(tol)) || actual > upper || (actual == upper && fraction != 0) {
            return Err(ColumnError::PhysicalRate { outlet, mass_fg, interval_seconds, requested_kg_per_hour: target,
                                                   tolerance_kg_per_hour: tol });
        }
        products.receipts.append(&mut split.receipts);
        remaining = std::mem::replace(&mut split.streams[Draw::AtmosphericResidue as usize], empty.clone());
        runs.push(BoundaryRun { fit, mass_fg });
    }
    products.streams[Draw::SourWater as usize] = StreamInventory::new(layout, [], water).map_err(ColumnError::Inventory)?;
    let bypass = StreamInventory::new(layout, [], residue).map_err(ColumnError::Inventory)?;
    products.streams[Draw::AtmosphericResidue as usize] =
        StreamInventory::mix(layout, &[remaining, bypass]).map_err(ColumnError::Inventory)?;
    Ok(ColumnRun { products, boundaries: runs })
}
