//! A broken law of conservation is a defect and nobody's score (§16.2, §27.2; BD-056).
use forl_types::{Refusal, RegistryError, UnitId};
use std::fmt;

/// An audit found matter or energy that came from nowhere or got lost, or amounts that it cannot count. Then FORL or a card is wrong,
/// whatever an agent decided. So this is no refusal of a decision: what ran on the step is void, and nobody may win or lose by it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntegrityFault {
    code: u16,
    unit: Option<UnitId>,
    found: String,
}

impl IntegrityFault {
    /// What an audit found, if its code is one of the three laws: 101 mass, 102 elements, 103 energy. An audit that could not be made has
    /// another code or none.
    pub fn new(code: Option<u16>, unit: Option<&UnitId>, found: &dyn fmt::Debug) -> Option<Self> {
        code.filter(|code| (101..=103).contains(code))
            .map(|code| Self {
                code,
                unit: unit.cloned(),
                found: format!("{found:?}"),
            })
    }

    pub fn code(&self) -> u16 {
        self.code
    }

    /// Nothing for a law that a whole site broke.
    pub fn unit(&self) -> Option<&UnitId> {
        self.unit.as_ref()
    }

    /// Its registered form, for a log or an exit status.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Refusal, RegistryError> {
        Refusal::new(self.code, None, "forl-balance", self.to_string())
    }
}

impl fmt::Display for IntegrityFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = self.unit.as_ref().map_or("the site", UnitId::as_str);
        write!(
            f,
            "matter and energy do not add up at {place} (FORL-REF-{}): {}. This is a defect of FORL or of a card, and no result may rest on it",
            self.code, self.found
        )
    }
}
