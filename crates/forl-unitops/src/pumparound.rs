//! L1 CDU draw response to pumparound heat removal (§16.5).
use crate::cdu::Draw;
use crate::draw::{DrawError, DrawFeed, FittedDraw, fit_draw};
use forl_qty::det::{exp, expm1, ln};
use forl_stream::ComponentIx;

/// Relative saturation pressure at this boundary's temperature, from the
/// upstream property card for this component and its carried specific gravity.
#[derive(Debug, Clone, Copy)]
pub struct VolatilityFeed {
    pub component: ComponentIx,
    pub rate_kg_per_hour: u64,
    pub relative_volatility: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct PumparoundCard {
    base_reflux_kg_per_hour: u64,
    latent_heat_j_per_kg: u64,
    maximum_fi: f64,
    kappa: f64,
    draw_tolerance_kg_per_hour: u64,
    iteration_budget: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PumparoundError {
    InvalidCard,
    InvalidVolatility(ComponentIx),
    DutyWithNoFeed,
    DutyExceedsReflux,
    /// The relative odds span cannot be carried by the integer draw solver.
    OddsOutOfRange(ComponentIx),
    Draw(DrawError),
}

impl PumparoundError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::DutyWithNoFeed | Self::DutyExceedsReflux => Some(110),
            Self::OddsOutOfRange(_) | Self::InvalidVolatility(_) => Some(106),
            Self::Draw(error) => error.refusal_code(),
            Self::InvalidCard => None,
        }
    }
}

#[derive(Debug)]
pub struct PumparoundDraw {
    pub draw: FittedDraw,
    pub internal_reflux_kg_per_hour: f64,
    /// Only interior draws evaluate the saturation curve.
    pub fractionation_index: Option<f64>,
    pub no_flow: bool,
}

pub(crate) struct PreparedDraw {
    pub rows: Vec<DrawFeed>,
    internal_reflux_kg_per_hour: f64,
    fractionation_index: Option<f64>,
    no_flow: bool,
}

impl PreparedDraw {
    pub fn finish(self, draw: FittedDraw) -> PumparoundDraw {
        PumparoundDraw {
            draw,
            internal_reflux_kg_per_hour: self.internal_reflux_kg_per_hour,
            fractionation_index: self.fractionation_index,
            no_flow: self.no_flow,
        }
    }
}

/// Freeze one set of relative odds as positive integer weights. Choose the
/// largest denominator that keeps the larger term within u32. At unit odds
/// this gives exactly 1:1; applying the same rule to the reciprocal treats
/// the low and high volatility sides symmetrically.
fn integer_odds(log_odds: f64, component: ComponentIx) -> Result<(u32, u32), PumparoundError> {
    let ratio = exp(log_odds.abs());
    let limit = f64::from(u32::MAX);
    if !ratio.is_finite() || ratio > limit {
        return Err(PumparoundError::OddsOutOfRange(component));
    }
    if ratio == 1.0 {
        return Ok((1, 1));
    }
    let smaller = (limit / ratio).floor() as u32;
    let larger = (ratio * f64::from(smaller)).round_ties_even() as u32;
    if log_odds < 0.0 {
        Ok((smaller, larger))
    } else {
        Ok((larger, smaller))
    }
}

impl PumparoundCard {
    /// Heat and flow use a common hour. Kappa and the limiting FI are
    /// nonnegative dimensionless card parameters.
    pub fn new(
        base_reflux_kg_per_hour: u64,
        latent_heat_j_per_kg: u64,
        maximum_fi: f64,
        kappa: f64,
        draw_tolerance_kg_per_hour: u64,
        iteration_budget: u8,
    ) -> Result<Self, PumparoundError> {
        if latent_heat_j_per_kg == 0
            || !maximum_fi.is_finite()
            || maximum_fi < 0.0
            || !kappa.is_finite()
            || kappa < 0.0
            || iteration_budget > 40
        {
            return Err(PumparoundError::InvalidCard);
        }
        Ok(Self {
            base_reflux_kg_per_hour,
            latent_heat_j_per_kg,
            maximum_fi,
            kappa,
            draw_tolerance_kg_per_hour,
            iteration_budget,
        })
    }

    pub fn draw_tolerance_kg_per_hour(&self) -> u64 {
        self.draw_tolerance_kg_per_hour
    }

    /// Fit a draw on its physical mass-rate basis, with the same integer
    /// recoveries available for the material split via `FittedDraw::card_rows`.
    pub fn fit(
        &self,
        outlet: Draw,
        feed: &[VolatilityFeed],
        requested_kg_per_hour: u64,
        duty_j_per_hour: u64,
    ) -> Result<PumparoundDraw, PumparoundError> {
        let mut total = 0u64;
        for bin in feed {
            total = total
                .checked_add(bin.rate_kg_per_hour)
                .ok_or(PumparoundError::Draw(DrawError::FeedRateOverflow))?;
        }
        if requested_kg_per_hour > total {
            return Err(PumparoundError::Draw(DrawError::InfeasibleRate {
                requested: requested_kg_per_hour,
                available: total,
            }));
        }
        let prepared = self.prepare(
            feed,
            requested_kg_per_hour,
            duty_j_per_hour,
            total == 0,
            requested_kg_per_hour != 0 && requested_kg_per_hour != total,
        )?;
        let draw = fit_draw(
            outlet,
            &prepared.rows,
            requested_kg_per_hour,
            self.draw_tolerance_kg_per_hour,
            self.iteration_budget,
        )
        .map_err(PumparoundError::Draw)?;
        Ok(prepared.finish(draw))
    }

    pub(crate) fn iteration_budget(&self) -> u8 {
        self.iteration_budget
    }

    // The column determines endpoints from exact physical mass; users of
    // fit() determine them from their declared integer model-rate basis.
    pub(crate) fn prepare(
        &self,
        feed: &[VolatilityFeed],
        requested_kg_per_hour: u64,
        duty_j_per_hour: u64,
        no_flow: bool,
        interior: bool,
    ) -> Result<PreparedDraw, PumparoundError> {
        for bin in feed {
            if !bin.relative_volatility.is_finite() || bin.relative_volatility <= 0.0 {
                return Err(PumparoundError::InvalidVolatility(bin.component));
            }
        }
        if no_flow && duty_j_per_hour != 0 {
            return Err(PumparoundError::DutyWithNoFeed);
        }
        let capacity =
            u128::from(self.base_reflux_kg_per_hour) * u128::from(self.latent_heat_j_per_kg);
        let remaining = capacity
            .checked_sub(u128::from(duty_j_per_hour))
            .ok_or(PumparoundError::DutyExceedsReflux)?;
        let reflux = if no_flow {
            0.0
        } else {
            remaining as f64 / self.latent_heat_j_per_kg as f64
        };
        let mut rows: Vec<_> = feed
            .iter()
            .map(|bin| DrawFeed {
                component: bin.component,
                rate: bin.rate_kg_per_hour,
                odds_numerator: 1,
                odds_denominator: 1,
            })
            .collect();
        let mut fractionation_index = None;
        if interior {
            // expm1 preserves the small separation signal near the reflux limit.
            let fi =
                self.maximum_fi * -expm1(-self.kappa * (reflux / requested_kg_per_hour as f64));
            fractionation_index = Some(fi);
            if fi > 0.0 {
                let logs: Vec<_> = feed.iter().map(|b| ln(b.relative_volatility)).collect();
                let low = logs.iter().copied().fold(f64::INFINITY, f64::min);
                let high = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                // The fitted draw intercept absorbs any common log-odds offset.
                // Center *before* multiplying by FI, including for a single bin.
                let center = low.midpoint(high);
                for (row, log_alpha) in rows.iter_mut().zip(logs) {
                    (row.odds_numerator, row.odds_denominator) =
                        integer_odds(fi * (log_alpha - center), row.component)?;
                }
            }
        }
        Ok(PreparedDraw {
            rows,
            internal_reflux_kg_per_hour: reflux,
            fractionation_index,
            no_flow,
        })
    }
}
