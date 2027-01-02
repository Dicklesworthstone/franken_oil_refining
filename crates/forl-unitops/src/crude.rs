//! A crude or vacuum tower from the crude's boiling curve, tray by tray (§16.1, RC-33.14, RC-33.19).
//!
//! [`cuts`] turns a measured boiling curve into cuts with a gravity, a molar mass, a vapor pressure and a heat content.
//! [`tower`] separates them on trays, with side strippers, pumparounds and stripping steam. [`steam`] says what that steam costs a heater.
//! Nothing in either is set on a tower. Beside them `crate::cdu` and `crate::vacuum` split oil by
//! declared fractions and know no trays.

pub mod cuts;
pub mod steam;
pub mod tower;

use forl_thermo_bridge::gas::GasError;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum CrudeError {
    /// A curve, size, flow or place that no tower can have.
    InvalidSpecification,
    /// Outside the range for which a law is printed.
    OutsideDomain {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    NoConvergence {
        residual: f64,
    },
    Water(GasError),
}

impl CrudeError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification => Some(902),
            Self::OutsideDomain { .. } => Some(106),
            Self::NoConvergence { .. } => Some(107),
            Self::Water(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for CrudeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSpecification => write!(f, "invalid crude tower"),
            Self::OutsideDomain {
                variable,
                value,
                supported: [low, high],
            } => write!(f, "{variable} {value} outside [{low}, {high}]"),
            Self::NoConvergence { residual } => {
                write!(f, "the tower did not converge: {residual:e} left")
            }
            Self::Water(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for CrudeError {}

impl From<GasError> for CrudeError {
    fn from(error: GasError) -> Self {
        Self::Water(error)
    }
}

fn within(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<f64, CrudeError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(value)
    } else {
        Err(CrudeError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}
