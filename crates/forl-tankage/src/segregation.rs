use crate::{Digest32, SegClassId, TankError};
use forl_types::Encoder;
use std::collections::BTreeSet;

/// Explicit supplied registry: a directed source-class/destination-class
/// admission matrix. Even self-routes must be declared. An empty destination
/// does not waive its service restriction. No compatibility law is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegregationRegistry {
    classes: BTreeSet<SegClassId>,
    allowed: BTreeSet<(SegClassId, SegClassId)>,
    digest: Digest32,
}

impl SegregationRegistry {
    pub fn new(
        classes: impl IntoIterator<Item = SegClassId>,
        allowed: impl IntoIterator<Item = (SegClassId, SegClassId)>,
    ) -> Result<Self, TankError> {
        let mut admitted = BTreeSet::new();
        for class in classes {
            if !admitted.insert(class.clone()) {
                return Err(TankError::DuplicateSegregationClass(class));
            }
        }
        let mut routes = BTreeSet::new();
        for (source, destination) in allowed {
            for class in [&source, &destination] {
                if !admitted.contains(class) {
                    return Err(TankError::UnknownSegregationClass(class.clone()));
                }
            }
            if !routes.insert((source.clone(), destination.clone())) {
                return Err(TankError::DuplicateSegregationRoute {
                    source,
                    destination,
                });
            }
        }
        let mut bytes = Encoder::new();
        bytes.field(&(admitted.len() as u64).to_le_bytes());
        for class in &admitted {
            bytes.field(class.as_str().as_bytes());
        }
        bytes.field(&(routes.len() as u64).to_le_bytes());
        for (source, destination) in &routes {
            bytes.field(source.as_str().as_bytes());
            bytes.field(destination.as_str().as_bytes());
        }
        Ok(Self {
            classes: admitted,
            allowed: routes,
            digest: Digest32::of(
                "forl.tankage.segregation.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn contains(&self, class: &SegClassId) -> bool {
        self.classes.contains(class)
    }

    pub fn check(&self, source: &SegClassId, destination: &SegClassId) -> Result<(), TankError> {
        for class in [source, destination] {
            if !self.classes.contains(class) {
                return Err(TankError::UnknownSegregationClass(class.clone()));
            }
        }
        if self
            .allowed
            .contains(&(source.clone(), destination.clone()))
        {
            Ok(())
        } else {
            Err(TankError::ForbiddenSegregation {
                source: source.clone(),
                destination: destination.clone(),
            })
        }
    }
}
