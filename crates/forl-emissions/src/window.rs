use crate::{Digest32, EmissionError, PhysicalEmissions, SimTimeNs, SourceEmissions, SourceRef};
use forl_types::Encoder;
use std::collections::BTreeMap;

/// A sum of exact, already-integrated step amounts in [start, end).
/// This does not interpolate rates or clip a physical interval at a boundary.
/// The producer assigns each step amount its accounting timestamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmissionWindow {
    start: SimTimeNs,
    end: SimTimeNs,
    steps: usize,
    sources: BTreeMap<SourceRef, SourceEmissions>,
    total: SourceEmissions,
    digest: Digest32,
}

impl EmissionWindow {
    pub fn integrate<'a>(
        start: SimTimeNs,
        end: SimTimeNs,
        observations: impl IntoIterator<Item = &'a PhysicalEmissions>,
    ) -> Result<Self, EmissionError> {
        if start >= end {
            return Err(EmissionError::InvalidWindow { start, end });
        }
        let mut selected = BTreeMap::new();
        for observation in observations {
            if start <= observation.at()
                && observation.at() < end
                && selected.insert(observation.at(), observation).is_some()
            {
                return Err(EmissionError::DuplicateStep(observation.at()));
            }
        }

        let mut sources: BTreeMap<SourceRef, SourceEmissions> = BTreeMap::new();
        let mut total = SourceEmissions::default();
        let mut context = None;
        let mut encoded = Encoder::new();
        encoded.field(&start.0.to_le_bytes());
        encoded.field(&end.0.to_le_bytes());
        encoded.field(&(selected.len() as u64).to_le_bytes());
        for observation in selected.values() {
            if let Some(previous) = context {
                if previous != observation.context() {
                    return Err(EmissionError::WindowContextMismatch(observation.at()));
                }
            } else {
                context = Some(observation.context());
            }
            total.checked_add(observation.total())?;
            for (source, emission) in observation.sources() {
                sources
                    .entry(source.clone())
                    .or_default()
                    .checked_add(emission)?;
            }
            encoded.field(observation.digest().as_bytes());
        }
        for (source, emission) in &sources {
            source.encode_into(&mut encoded);
            emission.encode_into(&mut encoded);
        }
        Ok(Self {
            start,
            end,
            steps: selected.len(),
            sources,
            total,
            digest: Digest32::of(
                "forl.emissions.window.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }

    pub fn start(&self) -> SimTimeNs {
        self.start
    }
    pub fn end(&self) -> SimTimeNs {
        self.end
    }
    pub fn steps(&self) -> usize {
        self.steps
    }
    pub fn sources(&self) -> &BTreeMap<SourceRef, SourceEmissions> {
        &self.sources
    }
    pub fn total(&self) -> &SourceEmissions {
        &self.total
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
