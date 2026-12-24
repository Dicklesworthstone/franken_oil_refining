//! Two models of what an hour costs. Each is fitted to the designed plants. Its interval comes from the largest misses on other plants (split
//! conformal), so it assumes nothing about how the errors are distributed. The interval holds for plants drawn as those others were. For a larger
//! plant it is only a check.
use super::PlantShape;

/// How a cost may depend on a plant's sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The logarithm of the cost is linear in the logarithms of the five sizes and in their ten products by pairs: 16 terms.
    Powers,
    /// The cost is a sum of work done once an hour, once for each unit, tank and component, and once for each component of a unit's feed or of a
    /// tank: 7 terms. The month has none, because an hour costs the same in every month since RC-18.4. These terms were chosen after a look at the
    /// larger plants of an earlier generator, whose units all saw every cut.
    Sums,
}

pub const FORMS: [Form; 2] = [Form::Powers, Form::Sums];

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Self::Powers => "powers",
            Self::Sums => "sums",
        }
    }

    pub fn terms(self, shape: &PlantShape) -> Vec<f64> {
        match self {
            Self::Powers => {
                let logs = [shape.components, shape.l0, 1 + shape.l1, shape.tanks, shape.month].map(|size| (size as f64).ln());
                let pairs = (0..5).flat_map(|a| (a + 1..5).map(move |b| logs[a] * logs[b]));
                std::iter::once(1.0).chain(logs).chain(pairs).collect()
            }
            Self::Sums => {
                let [n, l0, l1, tanks] = [shape.components, shape.l0, shape.l1, shape.tanks].map(|size| size as f64);
                vec![1.0, l0 + l1, tanks, n, n * l0, n * l1, n * tanks]
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CostModel {
    pub form: Form,
    pub coefficients: Vec<f64>,
    /// Half the width of the interval, as a logarithm. Infinite until the model is calibrated.
    pub margin: f64,
}

impl CostModel {
    /// Fits the plants with the role "design" and takes the margin from those with the role "calibration". It looks at no others.
    pub fn of(form: Form, plants: &[(&str, PlantShape, f64)]) -> Self {
        let with = |wanted: &str| -> Vec<_> { plants.iter().filter(|(role, ..)| *role == wanted).map(|&(_, shape, cost)| (shape, cost)).collect() };
        Self::fit(form, &with("design")).calibrated(&with("calibration"), 0.9)
    }

    /// Least squares, on the logarithms for `Powers` and on the relative errors for `Sums`. Orthogonalizes the terms one after the other, twice each,
    /// which is exact enough for terms that go together.
    pub fn fit(form: Form, measured: &[(PlantShape, f64)]) -> Self {
        let (rows, wanted): (Vec<Vec<f64>>, Vec<f64>) = measured
            .iter()
            .map(|(shape, cost)| match form {
                Form::Powers => (form.terms(shape), cost.ln()),
                Form::Sums => (form.terms(shape).into_iter().map(|term| term / cost).collect(), 1.0),
            })
            .unzip();
        let count = rows[0].len();
        assert!(rows.len() >= count, "{} plants cannot fix {count} coefficients", rows.len());
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mut basis: Vec<Vec<f64>> = Vec::new();
        let mut triangle = vec![vec![0.0; count]; count];
        for k in 0..count {
            let mut column: Vec<f64> = rows.iter().map(|row| row[k]).collect();
            let before = dot(&column, &column).sqrt();
            for _ in 0..2 {
                for (j, unit) in basis.iter().enumerate() {
                    let along = dot(unit, &column);
                    triangle[j][k] += along;
                    column.iter_mut().zip(unit).for_each(|(value, part)| *value -= along * part);
                }
            }
            let length = dot(&column, &column).sqrt();
            assert!(length > 1e-9 * before, "the plants do not tell term {k} from the ones before it");
            triangle[k][k] = length;
            basis.push(column.iter().map(|value| value / length).collect());
        }
        let mut coefficients = vec![0.0; count];
        for k in (0..count).rev() {
            let known: f64 = (k + 1..count).map(|j| triangle[k][j] * coefficients[j]).sum();
            coefficients[k] = (dot(&basis[k], &wanted) - known) / triangle[k][k];
        }
        Self { form, coefficients, margin: f64::INFINITY }
    }

    pub fn predict(&self, shape: &PlantShape) -> f64 {
        let sum = self.form.terms(shape).iter().zip(&self.coefficients).map(|(term, factor)| term * factor).sum::<f64>();
        match self.form {
            Form::Powers => sum.exp(),
            Form::Sums => sum,
        }
    }

    /// How far off the prediction is, as a logarithm. A cost that is not above zero is infinitely far off.
    pub fn miss(&self, (shape, cost): &(PlantShape, f64)) -> f64 {
        let predicted = self.predict(shape);
        if predicted > 0.0 { (cost.ln() - predicted.ln()).abs() } else { f64::INFINITY }
    }

    /// Takes the margin from plants that the fit has not seen. With n of them it is the miss number (n + 1) · `share`, rounded up. For 16 plants and
    /// 90% that is the largest, and a further plant drawn like them lies inside 16 times out of 17, on average over such sets of 16.
    pub fn calibrated(mut self, unseen: &[(PlantShape, f64)], share: f64) -> Self {
        let mut misses: Vec<f64> = unseen.iter().map(|plant| self.miss(plant)).collect();
        misses.sort_by(f64::total_cmp);
        let rank = ((misses.len() + 1) as f64 * share).ceil() as usize;
        self.margin = misses.get(rank - 1).copied().unwrap_or(f64::INFINITY);
        self
    }

    /// The least and the most that a plant of this size should cost.
    pub fn interval(&self, shape: &PlantShape) -> [f64; 2] {
        let middle = self.predict(shape);
        [middle / self.margin.exp(), middle * self.margin.exp()]
    }

    pub fn holds(&self, plant: &(PlantShape, f64)) -> bool {
        self.miss(plant) <= self.margin
    }
}
