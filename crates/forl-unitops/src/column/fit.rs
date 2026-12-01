use super::*;
use crate::cdu::CutCard;
use crate::draw::{DrawError, SCALE, at_setting};

/// Evaluate and retain the actual product at the accepted setting. Each
/// native account's binary largest-remainder draw is monotone in the common
/// multiplier, including the nmol grain of species with a signed carry.
/// All atomic masses are positive, hence draw mass is monotone as well.
pub(super) fn boundary(
    layout: &ComponentLayout,
    remaining: &StreamInventory,
    weights: &AtomicWeights,
    interval_seconds: u64,
    denominator: u128,
    properties: &BTreeMap<ComponentIx, LeeKeslerCard>,
    stage: &ColumnBoundary,
) -> Result<(BoundaryRun, CutProducts), ColumnError> {
    let outlet = stage.outlet;
    let target = stage.requested_kg_per_hour;
    let tolerance = stage.pumparound.draw_tolerance_kg_per_hour();
    let masses = remaining
        .cut_masses_fg(layout, weights)
        .map_err(ColumnError::Inventory)?;
    let stock = total_mass(&masses)?;
    let available = rate_parts(stock, denominator)?;
    let requested = (u128::from(target), 0);
    let fit_error = |error| ColumnError::Fit { outlet, error };
    if requested > available {
        return Err(fit_error(PumparoundError::Draw(
            DrawError::InfeasibleRate {
                requested: target,
                available: u64::try_from(available.0).map_err(|_| ColumnError::RateOverflow)?,
            },
        )));
    }
    let full = requested == available;
    let interior = target != 0 && !full;
    let (mut rows, _) = component_rates(&masses, denominator)?;
    if interior {
        for row in &mut rows {
            let component = row.component;
            let card = properties
                .get(&component)
                .ok_or(ColumnError::MissingProperty { outlet, component })?;
            row.relative_volatility =
                card.saturation_pressure_pa(stage.temperature_k)
                    .map_err(|error| ColumnError::Property {
                        outlet,
                        component,
                        error,
                    })?;
        }
    }
    let prepared = stage
        .pumparound
        .prepare(&rows, target, stage.duty_j_per_hour, stock == 0, interior)
        .map_err(fit_error)?;
    let evaluate = |p, iterations| {
        let draw = at_setting(outlet, &prepared.rows, p, iterations);
        let split = CutCard::new(layout, draw.card_rows())
            .map_err(ColumnError::Cut)?
            .run(layout, remaining)
            .map_err(ColumnError::Cut)?;
        let elements = split
            .stream(outlet)
            .elements(layout)
            .map_err(ColumnError::Inventory)?;
        let mass = weights.mass_fg(&elements).map_err(ColumnError::Inventory)?;
        Ok::<_, ColumnError>((draw, split, mass))
    };
    let (draw, split, mass_fg) = if !interior {
        evaluate(if target == 0 { 0 } else { SCALE }, 0)?
    } else {
        let lower = (u128::from(target.saturating_sub(tolerance)), 0);
        let upper = (u128::from(target) + u128::from(tolerance), 0);
        let (mut low, mut high) = (0, SCALE);
        let mut iterations = 0;
        loop {
            if iterations == stage.pumparound.iteration_budget() {
                return Err(fit_error(PumparoundError::Draw(DrawError::IterationBudget)));
            }
            let setting = low + (high - low) / 2;
            iterations += 1;
            let trial = evaluate(setting, iterations)?;
            let rate = rate_parts(trial.2, denominator)?;
            if (lower..=upper).contains(&rate) {
                break trial;
            }
            if rate < lower {
                low = setting;
            } else {
                high = setting;
            }
            if high - low == 1 {
                // The two physical endpoints are known without an interior
                // evaluation; either may be the only acceptable setting.
                if low == 0 && lower == (0, 0) {
                    break evaluate(0, iterations)?;
                }
                if high == SCALE && available <= upper {
                    break evaluate(SCALE, iterations)?;
                }
                return Err(ColumnError::PhysicalRate {
                    outlet,
                    mass_fg: trial.2,
                    interval_seconds,
                    requested_kg_per_hour: target,
                    tolerance_kg_per_hour: tolerance,
                });
            }
        }
    };
    Ok((
        BoundaryRun {
            fit: prepared.finish(draw),
            mass_fg,
        },
        split,
    ))
}
