//! What worlds a season is drawn from (§34, §24.6).

use crate::error::ScenarioError;
use crate::name::SetId;
use crate::tilt::Tilt;
use forl_gym_contract::canon::Canon;
use forl_gym_contract::{Digest32, Encoder, IdentCert, IdentVerdict, ScenarioRef};

/// The waves of disguised replays (§36).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Hcw1,
    Hcw2,
    Hcw3,
}

/// The entrants that have to win the raw cash and lose on the scored metric (ADR-025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foil {
    Foil1,
    Foil2,
    Foil3,
    Foil4,
    Foil5,
    Foil6,
    /// Speculates without any information.
    Foil7,
}

impl Foil {
    /// Foils 5 and 6 run in worlds that are defective on purpose.
    pub const fn in_defective_world(self) -> bool {
        matches!(self, Self::Foil5 | Self::Foil6)
    }
}

/// The five families. A set is of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Family {
    /// NF: worlds as often as they occur. Only these say how often something happens without a weight.
    Natural,
    /// ST: one hazard family is drawn by another law.
    Stressed(Box<Tilt>),
    /// MS: what the certificates name cannot be found out, by design. An agent has to refuse or to buy information.
    Hidden(Vec<IdentCert>),
    /// HC: history in disguise. It can show that the world is wrong and confirms nothing.
    Replay(Wave),
    Foil(Foil),
}

/// What a season is drawn from. The battery's manifest names it by [`reference`](Self::reference), so the design depends on the set and not the set on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioSet {
    id: SetId,
    family: Family,
}

impl ScenarioSet {
    pub const fn natural(id: SetId) -> Self {
        let family = Family::Natural;
        Self { id, family }
    }

    /// Two hazard families are refused (715 `two_family_tilt`): their weights multiply, and two harmless tilts leave next to no effective sample.
    pub fn stressed(id: SetId, tilts: Vec<Tilt>) -> Result<Self, ScenarioError> {
        let first = tilts.first().ok_or(ScenarioError::NotOneTilt)?;
        if let Some(second) = tilts.iter().find(|next| next.family() != first.family()) {
            return Err(ScenarioError::TwoFamilies {
                set: id,
                families: Box::new([first.family().clone(), second.family().clone()]),
            });
        }
        let [tilt] = <[Tilt; 1]>::try_from(tilts).map_err(|_| ScenarioError::NotOneTilt)?;
        let family = Family::Stressed(Box::new(tilt));
        Ok(Self { id, family })
    }

    /// Every certificate has to say that the design hides what it names.
    pub fn hidden(id: SetId, gaps: Vec<IdentCert>) -> Result<Self, ScenarioError> {
        let hides = |gap: &IdentCert| gap.verdict == IdentVerdict::ByDesignUnidentifiable;
        if gaps.is_empty() || !gaps.iter().all(hides) {
            return Err(ScenarioError::NothingHidden);
        }
        let family = Family::Hidden(gaps);
        Ok(Self { id, family })
    }

    pub const fn replay(id: SetId, wave: Wave) -> Self {
        let family = Family::Replay(wave);
        Self { id, family }
    }

    pub const fn foil(id: SetId, foil: Foil) -> Self {
        let family = Family::Foil(foil);
        Self { id, family }
    }

    pub const fn id(&self) -> &SetId {
        &self.id
    }

    pub const fn family(&self) -> &Family {
        &self.family
    }

    pub fn reference(&self) -> ScenarioRef {
        let mut out = Encoder::new();
        out.field(self.id.as_str().as_bytes());
        match &self.family {
            Family::Natural => {
                out.field(b"NF");
            }
            Family::Stressed(tilt) => {
                out.field(b"ST");
                out.field(tilt.family().as_str().as_bytes());
                out.field(tilt.target().law_ref().0.as_bytes());
                out.field(tilt.proposal().law_ref().0.as_bytes());
            }
            Family::Hidden(gaps) => {
                out.field(b"MS");
                gaps.iter().for_each(|gap| gap.canon(&mut out));
            }
            Family::Replay(wave) => {
                out.field(b"HC");
                out.field(format!("{wave:?}").as_bytes());
            }
            Family::Foil(foil) => {
                out.field(b"FOIL");
                out.field(format!("{foil:?}").as_bytes());
            }
        }
        let digest = Digest32::of("forl.scenario.set.v1", &out.into_bytes());
        ScenarioRef(digest)
    }
}
