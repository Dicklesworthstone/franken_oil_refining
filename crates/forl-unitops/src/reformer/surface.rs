use super::{MonotoneSurface, ReformerError, ReformerGrid, Trend};

#[derive(Clone, Copy)]
pub(super) struct Location {
    ron: usize,
    feed: usize,
    x: f64,
    y: f64,
}

impl ReformerGrid {
    pub(super) fn validate(&self) -> Result<(), ReformerError> {
        if self.ron.len() < 2
            || self.n_plus_2a.len() < 2
            || self.ron.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || self
                .n_plus_2a
                .iter()
                .any(|v| !v.is_finite() || !(0.0..=2.0).contains(v))
            || self.ron.windows(2).any(|pair| pair[0] >= pair[1])
            || self.n_plus_2a.windows(2).any(|pair| pair[0] >= pair[1])
            || self.ron.len().checked_mul(self.n_plus_2a.len()).is_none()
        {
            return Err(ReformerError::InvalidCard("invalid response grid"));
        }
        Ok(())
    }

    pub(super) fn location(&self, ron: f64, feed: f64) -> Result<Location, ReformerError> {
        fn locate(
            axis: &[f64],
            variable: &'static str,
            value: f64,
        ) -> Result<(usize, f64), ReformerError> {
            let bounds = [axis[0], axis[axis.len() - 1]];
            if !value.is_finite() || value < bounds[0] || value > bounds[1] {
                return Err(ReformerError::OutsideDomain {
                    variable,
                    value,
                    bounds,
                });
            }
            let index = axis
                .partition_point(|knot| *knot < value)
                .saturating_sub(1)
                .min(axis.len() - 2);
            let weight = if value == axis[index] {
                0.0
            } else if value == axis[index + 1] {
                1.0
            } else {
                (value - axis[index]) / (axis[index + 1] - axis[index])
            };
            Ok((index, weight))
        }
        let (ron, x) = locate(&self.ron, "ron_target", ron)?;
        let (feed, y) = locate(&self.n_plus_2a, "n_plus_2a", feed)?;
        Ok(Location { ron, feed, x, y })
    }
}

impl MonotoneSurface {
    pub(super) fn validate(
        &self,
        grid: &ReformerGrid,
        fraction: bool,
    ) -> Result<(), ReformerError> {
        let width = grid.n_plus_2a.len();
        if grid.ron.len().checked_mul(width) != Some(self.values.len())
            || self.values.iter().any(|v| {
                !v.is_finite()
                    || if fraction {
                        !(0.0..=1.0).contains(v)
                    } else {
                        *v <= 0.0
                    }
            })
        {
            return Err(ReformerError::InvalidCard("invalid response values"));
        }
        fn follows(before: f64, after: f64, trend: Trend) -> bool {
            match trend {
                Trend::Increasing => after >= before,
                Trend::Decreasing => after <= before,
                Trend::Constant => after == before,
            }
        }
        if !self.values.chunks_exact(width).all(|row| {
            row.windows(2)
                .all(|pair| follows(pair[0], pair[1], self.feed_trend))
        }) || !(1..grid.ron.len()).all(|row| {
            (0..width).all(|column| {
                follows(
                    self.values[(row - 1) * width + column],
                    self.values[row * width + column],
                    self.ron_trend,
                )
            })
        }) {
            return Err(ReformerError::InvalidCard("nonmonotone response surface"));
        }
        Ok(())
    }

    pub(super) fn evaluate(&self, grid: &ReformerGrid, at: Location) -> f64 {
        fn interpolate(a: f64, b: f64, fraction: f64) -> f64 {
            if fraction == 0.0 {
                a
            } else if fraction == 1.0 {
                b
            } else {
                (b - a).mul_add(fraction, a)
            }
        }
        let width = grid.n_plus_2a.len();
        let i = at.ron * width + at.feed;
        let lower = interpolate(self.values[i], self.values[i + 1], at.y);
        let upper = interpolate(self.values[i + width], self.values[i + width + 1], at.y);
        interpolate(lower, upper, at.x)
    }
}
