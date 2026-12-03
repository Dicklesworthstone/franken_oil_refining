use crate::{EmissionError, SourceRef};
use forl_types::{Digest32, Encoder, ReferenceKind, UnitId};
use std::collections::BTreeMap;

/// A physical outlet key supplied by the validated network composer.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OutletId {
    pub unit: UnitId,
    pub port: u16,
}

impl OutletId {
    pub(crate) fn encode_into(&self, encoded: &mut Encoder) {
        encoded.field(self.unit.as_str().as_bytes());
        encoded.field(&self.port.to_le_bytes());
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutletDestination {
    /// Count this final outlet's inventory once under this source.
    Air(SourceRef),
    /// Follow ownership downstream without counting this inventory. Chemistry
    /// between outlets remains the producing network's job.
    Internal(OutletId),
    /// A final product, liquid effluent, stored material or another non-air exit.
    NonAir,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutletRoute {
    pub outlet: OutletId,
    pub destination: OutletDestination,
}

/// Canonical, acyclic attribution with one disposition per physical outlet.
/// The graph digest pins its producer but cannot authenticate the supplied
/// routes against that graph; the composition boundary must check that.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributionPlan {
    graph: Digest32,
    digest: Digest32,
    air: BTreeMap<OutletId, SourceRef>,
    resolved: BTreeMap<OutletId, Option<SourceRef>>,
}

impl AttributionPlan {
    pub fn new(
        graph: Digest32,
        routes: impl IntoIterator<Item = OutletRoute>,
    ) -> Result<Self, EmissionError> {
        let mut canonical = BTreeMap::new();
        for route in routes {
            if canonical
                .insert(route.outlet.clone(), route.destination)
                .is_some()
            {
                return Err(EmissionError::DuplicateOutlet(route.outlet));
            }
        }

        let mut air = BTreeMap::new();
        let mut stacks: BTreeMap<ReferenceKind, SourceRef> = BTreeMap::new();
        let mut encoded = Encoder::new();
        encoded.field(graph.as_bytes());
        encoded.field(&(canonical.len() as u64).to_le_bytes());
        for (outlet, destination) in &canonical {
            outlet.encode_into(&mut encoded);
            match destination {
                OutletDestination::Air(source) => {
                    if source.unit != outlet.unit {
                        return Err(EmissionError::SourceOwnerMismatch {
                            outlet: outlet.clone(),
                            source: source.clone(),
                        });
                    }
                    if let Some(stack) = &source.stack {
                        if let Some(first) = stacks.insert(stack.clone(), source.clone()) {
                            if first != *source {
                                return Err(EmissionError::StackOwnerConflict {
                                    stack: stack.clone(),
                                    first,
                                    second: source.clone(),
                                });
                            }
                        }
                    }
                    air.insert(outlet.clone(), source.clone());
                    encoded.field(b"air");
                    source.encode_into(&mut encoded);
                }
                OutletDestination::Internal(next) => {
                    if !canonical.contains_key(next) {
                        return Err(EmissionError::MissingRoute(next.clone()));
                    }
                    encoded.field(b"internal");
                    next.encode_into(&mut encoded);
                }
                OutletDestination::NonAir => encoded.field(b"non-air"),
            }
        }

        // Memoized iterative traversal avoids call-stack growth on long chains.
        let mut resolved: BTreeMap<OutletId, Option<SourceRef>> = BTreeMap::new();
        for start in canonical.keys() {
            if resolved.contains_key(start) {
                continue;
            }
            let mut path = Vec::new();
            let mut positions = BTreeMap::new();
            let mut current = start.clone();
            let source = loop {
                if let Some(known) = resolved.get(&current) {
                    break known.clone();
                }
                if let Some(&position) = positions.get(&current) {
                    return Err(EmissionError::RouteCycle(path[position..].to_vec()));
                }
                positions.insert(current.clone(), path.len());
                path.push(current.clone());
                match canonical.get(&current) {
                    Some(OutletDestination::Air(source)) => break Some(source.clone()),
                    Some(OutletDestination::NonAir) => break None,
                    Some(OutletDestination::Internal(next)) => current = next.clone(),
                    None => return Err(EmissionError::MissingRoute(current)),
                }
            };
            for outlet in path {
                resolved.insert(outlet, source.clone());
            }
        }

        Ok(Self {
            graph,
            digest: Digest32::of(
                "forl.emissions.routes.provisional.v1",
                &encoded.into_bytes(),
            ),
            air,
            resolved,
        })
    }

    pub fn graph_digest(&self) -> Digest32 {
        self.graph
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// These and only these inventories must enter the physical walk.
    pub fn air_outlets(&self) -> &BTreeMap<OutletId, SourceRef> {
        &self.air
    }

    /// Internal routes resolve to the final owner without gaining a second
    /// emission. A declared non-air path resolves to None.
    pub fn source_for(&self, outlet: &OutletId) -> Result<Option<&SourceRef>, EmissionError> {
        self.resolved
            .get(outlet)
            .map(Option::as_ref)
            .ok_or_else(|| EmissionError::MissingRoute(outlet.clone()))
    }
}
