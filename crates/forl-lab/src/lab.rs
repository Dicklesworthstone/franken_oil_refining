//! The bench: a sample comes in, and what the method would report goes out as a claim.

use crate::error::LabError;
use crate::method::{Method, Methods};
use forl_claim::{
    Additivity, Claim, ClaimKind, ClaimOrigin, DiscrepancyBand, EpistemicTag, LabModelCardId,
    LaneSet, MeasurementStatus, MethodObservable, MethodObservableKey, MethodResult, Nobody,
    Parent, SampleConditioning, SampleId, Statement, SubjectWorld, TestMethodId,
};
use forl_qty::ValidityBox;
use forl_stream::StreamInventory;
use forl_types::{AxisStamp, C1Float, RightsLabel};
use std::collections::{BTreeMap, BTreeSet};

/// What a model reads of a sample, by the names that its card's box has ranges for.
pub type Inputs = BTreeMap<&'static str, f64>;

/// The model behind an estimate, and for which inputs it was made.
///
/// §20.13 gives a card a class of evidence too. It has none here: the origin of a claim fixes that, and nobody else may.
#[derive(Clone, Debug)]
pub struct LabModelCard {
    pub id: LabModelCardId,
    pub method: TestMethodId,
    pub inputs: &'static [&'static str],
    pub domain: ValidityBox,
}

/// The number that a method would report, and how far it may be off.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    pub value: f64,
    /// Whatever else the method sets a limit to, apart from the model's inputs and the number itself.
    pub on_the_way: Inputs,
    /// How far the laboratory's number may lie below and above, where somebody has measured that.
    pub band: Option<(f64, f64)>,
}

/// A model of one protocol. Everything around the number is the [`Laboratory`]'s.
pub trait ProtocolModel {
    fn card(&self) -> &LabModelCard;
    /// Exactly the inputs that the card names.
    fn read(&self, material: &StreamInventory) -> Result<Inputs, LabError>;
    /// Called only with inputs for which the card holds.
    fn report(&self, inputs: &Inputs, sample: &SampleConditioning) -> Result<Estimate, LabError>;
}

/// A sample on its way to a test, and what a claim about it has to say.
#[derive(Clone, Debug)]
pub struct Sample<'a> {
    pub id: SampleId,
    pub material: &'a StreamInventory,
    pub conditioning: SampleConditioning,
    /// Where it was drawn.
    pub subject: String,
    pub world: SubjectWorld,
    pub lanes: LaneSet,
    /// The claims that its composition rests on. None for a sample of a simulated plant, whose lanes say so.
    pub rests_on: Vec<Parent>,
    pub rights: RightsLabel,
    pub time: AxisStamp,
}

pub trait VirtualLab {
    /// What the method of this key would report. A sample that the method is not for gives a claim without a number.
    fn predict(
        &self,
        sample: &Sample<'_>,
        key: &MethodObservableKey,
    ) -> Result<Claim<MethodObservable>, LabError>;
}

/// The table of methods and a model for those that have one.
pub struct Laboratory {
    methods: Methods,
    models: BTreeMap<MethodObservableKey, Box<dyn ProtocolModel>>,
}

impl Laboratory {
    #[must_use]
    pub const fn new(methods: Methods) -> Self {
        Self {
            methods,
            models: BTreeMap::new(),
        }
    }

    /// Takes a model in. Its method has a row, its card has a range for each input, and no other model reports the same.
    pub fn with(mut self, model: Box<dyn ProtocolModel>) -> Result<Self, LabError> {
        let card = model.card();
        let wrong = |what: &str| {
            Err(LabError::Model {
                card: card.id.as_str().into(),
                what: what.into(),
            })
        };
        let ranged = |input: &&str| card.domain.range(input).is_some();
        if card.inputs.is_empty() || !card.inputs.iter().all(ranged) {
            return wrong("the box has no range for an input");
        }
        let quantity = card.method.standard().reports();
        let key = MethodObservableKey::new(card.method.clone(), quantity)?;
        self.methods.get(&key)?;
        if self.models.contains_key(&key) {
            return wrong("another model reports this already");
        }
        self.models.insert(key, model);
        Ok(self)
    }

    #[must_use]
    pub const fn methods(&self) -> &Methods {
        &self.methods
    }
}

/// The method's limits come before the card's: what the method is not for is no result, and what only the model cannot do is a
/// refusal.
fn result(
    method: &Method,
    model: &dyn ProtocolModel,
    sample: &Sample<'_>,
) -> Result<MethodResult, LabError> {
    if let Some(reason) = method.bars(&sample.conditioning) {
        return Ok(MethodResult::OutOfDomain { reason });
    }
    let card = model.card();
    let wrong = |what: String| LabError::Model {
        card: card.id.as_str().into(),
        what,
    };
    let mut known = model.read(sample.material)?;
    let named: BTreeSet<&str> = card.inputs.iter().copied().collect();
    if !known.keys().copied().eq(named) {
        let read: Vec<_> = known.keys().collect();
        return Err(wrong(format!("it read {read:?}")));
    }
    if let Some(reason) = method.beyond(&known) {
        return Ok(MethodResult::OutOfDomain { reason });
    }
    for (name, value) in &known {
        let held = card.domain.check(card.id.as_str(), name, *value);
        held.map_err(LabError::OutsideCard)?;
    }
    let found = model.report(&known, &sample.conditioning)?;
    known.extend(found.on_the_way);
    known.insert(method.key().quantity().as_str(), found.value);
    let untold = |name: &&String| !known.contains_key(name.as_str());
    if let Some(name) = method.limits().keys().find(untold) {
        return Err(wrong(format!(
            "it does not say {name}, which the method limits"
        )));
    }
    if let Some(reason) = method.beyond(&known) {
        return Ok(MethodResult::OutOfDomain { reason });
    }
    let band = found.band.map(|(below, above)| DiscrepancyBand {
        below: C1Float::new(below),
        above: C1Float::new(above),
    });
    Ok(MethodResult::InDomain {
        value: C1Float::new(found.value),
        repeatability: None,
        reproducibility: None,
        discrepancy: band,
    })
}

impl VirtualLab for Laboratory {
    fn predict(
        &self,
        sample: &Sample<'_>,
        key: &MethodObservableKey,
    ) -> Result<Claim<MethodObservable>, LabError> {
        let method = self.methods.get(key)?;
        let model = self.models.get(key).ok_or_else(|| LabError::Pending {
            asked: key.clone(),
            lacks: "model in this laboratory",
        })?;
        let card = model.card();
        let result = result(method, model.as_ref(), sample)?;
        let status = MeasurementStatus::Estimated {
            card: card.id.clone(),
        };
        let (id, prepared) = (sample.id.clone(), sample.conditioning.clone());
        let says = Statement {
            subject: sample.subject.clone(),
            prop_key: key.to_string(),
            support: format!("sample {}", sample.id.as_str()),
            // A laboratory's numbers never add up. Whoever blends them names a card for it (§14.10).
            additivity: Additivity::Refuse,
            value: MethodObservable::new(key.clone(), id, status, prepared, method.row(), result),
            epistemic: EpistemicTag::Estimated,
            validity_box: card.id.as_str().into(),
            rights: sample.rights.clone(),
            authority: "forl-lab".into(),
            time: sample.time.clone(),
            supersedes: None,
        };
        let origin = ClaimOrigin::ModelKernel {
            inputs: sample.rests_on.clone(),
            subject: sample.world.clone(),
            lanes: sample.lanes,
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        };
        Ok(Claim::from_origin(origin, says, None, &Nobody)?)
    }
}
