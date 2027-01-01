//! Conservative sequential-modular refinery graphs (BD-120, provisional slice).
//! Every port is owned, every unit is independently audited, and recycle streams
//! must reach exact material and integer-joule equality before state is returned.
//! This is a bounded fixed-point solver, not qualification of the supplied cards.
#![forbid(unsafe_code)]

/// What every error of this crate does alike: it says its own debug form, and an error of a deeper layer becomes the variant that wraps it.
macro_rules! plain_error {
    ($error:ty $(, $deeper:ty => $variant:ident)* $(,)?) => {
        impl std::fmt::Display for $error {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{self:?}")
            }
        }
        impl std::error::Error for $error {}
        $(impl From<$deeper> for $error {
            fn from(error: $deeper) -> Self {
                Self::$variant(error)
            }
        })*
    };
}

pub mod air_cooler;
mod audit;
mod boundary;
pub mod carbon_numbers;
pub mod chiller;
pub mod coker;
pub mod condenser;
pub mod cooling_tower;
pub mod cracker;
pub mod crude_tower;
pub mod draught;
pub mod drum;
mod envelope;
pub mod exhaust_boiler;
pub mod fans;
pub mod gas_machines;
pub mod gas_plant;
pub mod gas_turbine;
pub mod heaters;
pub mod hydrogen_plant;
pub mod hydroprocessing;
pub mod light_column;
pub mod limits;
pub mod mixing;
pub mod naphtha_treater;
pub mod oils;
pub mod own_gas;
pub mod pumps;
mod rate;
mod rate_envelopes;
mod run;
mod sequence;
pub mod settlement;
pub mod slate;
pub mod staged;
pub mod steam_turbine;
mod tears;
pub mod train;
mod utilities;
pub mod width;
pub mod yields;

pub use envelope::{FeedFloor, FeedFloorError};
pub use forl_unitops::network;
pub use rate::{CapacityRate, CapacityRateError};
pub use rate_envelopes::{
    EvaluatedRateEnvelopes, FeedCapacityRate, FeedFloorRate, PhysicalInterval, RateEnvelopeError,
    RateEnvelopes, UtilityCapacityRate,
};
pub use run::{FlowsheetReceipt, FlowsheetResult, FlowsheetState, RunError, StepContext};
pub use sequence::{
    AdvanceError, EnvelopeSnapshot, EnvelopeTransition, EnvelopeTransitionError,
    EnvelopeTransitionReceipt, FlowsheetSequence, KernelChange, KernelTransition,
    KernelTransitionError, KernelTransitionReceipt, SequenceContextKind, SequenceEnergy,
    SequenceError, SequenceMaterial, SequenceStep, SequenceTotals,
};
pub use tears::TearSelection;
pub use utilities::{UtilityCapacity, UtilityCapacityError, UtilityKind, UtilityUsage};

use network::{
    Digest32, DigestEncoder, Encoder, EnthalpyReferenceId, Fields, KernelSpec, NetworkKernelError,
    UnitCardRef, UnitId,
};
use std::collections::{BTreeMap, BTreeSet};

/// Port indices are positional in the pinned kernel specification.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Port {
    pub unit: UnitId,
    pub index: usize,
}

impl Port {
    pub fn new(unit: UnitId, index: usize) -> Self {
        Self { unit, index }
    }

    pub(crate) fn encode_into(&self, bytes: &mut impl Fields) {
        bytes.field(self.unit.as_str().as_bytes());
        bytes.field(&(self.index as u64).to_le_bytes());
    }
}

/// One outlet has exactly one destination. Use an explicit splitter for fan-out
/// and a mixer/header with distinct inlet ports for fan-in.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Link {
    pub outlet: Port,
    pub inlet: Port,
    /// Removing all tears must leave a DAG. The caller may select them here or
    /// use `FlowsheetGraph::with_automatic_tears` to complete the tear set, then
    /// supplies an initial stream for every selected tear outlet.
    pub tear: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitNode {
    pub id: UnitId,
    pub spec: KernelSpec,
    /// Hard capacity for the complete accounting interval, in femtograms.
    /// This remains an absolute amount; an explicit FeedCapacityRate may be
    /// attached separately and integrated over the actual interval by the graph.
    pub max_feed_mass_fg: Option<i128>,
}

pub struct GraphSpec {
    pub site: UnitId,
    /// Identifies the site's closure definition, not a calibrated physics card.
    pub closure_card: UnitCardRef,
    pub reference: EnthalpyReferenceId,
    pub units: Vec<UnitNode>,
    pub links: Vec<Link>,
    pub feeds: Vec<Port>,
    pub products: Vec<Port>,
}

#[derive(Debug)]
pub enum GraphError {
    Empty,
    DuplicateUnit(UnitId),
    SiteUsedAsUnit(UnitId),
    UnknownUnit(UnitId),
    InvalidSpec {
        unit: UnitId,
        source: NetworkKernelError,
    },
    NegativeCapacity(UnitId),
    ReferenceMismatch(UnitId),
    InvalidPort {
        port: Port,
        inlet: bool,
    },
    DuplicatePort {
        port: Port,
        inlet: bool,
    },
    UnconnectedPort {
        port: Port,
        inlet: bool,
    },
    UnbrokenCycle {
        units: Vec<UnitId>,
    },
    IncompatibleReplacement(UnitId),
}

impl GraphError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::ReferenceMismatch(_) => Some(924),
            Self::InvalidSpec { source, .. } => source.refusal_code(),
            Self::IncompatibleReplacement(_) => Some(106),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Source {
    Feed,
    Link { outlet: Port, tear: bool },
}

/// Canonically ordered and fully connected graph. Physics/card pins are kept
/// separate from the structural digest so an explicit compatible replacement
/// can change fidelity without rewiring the plant.
#[derive(Clone, Debug)]
pub struct FlowsheetGraph {
    pub(crate) site: UnitId,
    pub(crate) closure_card: UnitCardRef,
    pub(crate) reference: EnthalpyReferenceId,
    pub(crate) units: BTreeMap<UnitId, UnitNode>,
    pub(crate) links: Vec<Link>,
    pub(crate) feeds: BTreeSet<Port>,
    pub(crate) products: BTreeSet<Port>,
    pub(crate) sources: BTreeMap<Port, Source>,
    pub(crate) tears: BTreeSet<Port>,
    pub(crate) order: Vec<UnitId>,
    pub(crate) feed_floors: Vec<FeedFloor>,
    pub(crate) utility_capacities: Vec<UtilityCapacity>,
    pub(crate) rate_envelopes: RateEnvelopes,
    structure_digest: Digest32,
    digest: Digest32,
    /// Of the closure card and every unit's pins. Whatever changes one of them makes it again.
    kernels: Digest32,
}

impl FlowsheetGraph {
    /// Common energy reference for every admitted unit and boundary stream.
    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }

    pub fn new(spec: GraphSpec) -> Result<Self, GraphError> {
        if spec.units.is_empty() {
            return Err(GraphError::Empty);
        }
        let mut units = BTreeMap::new();
        for node in spec.units {
            if node.id == spec.site {
                return Err(GraphError::SiteUsedAsUnit(node.id));
            }
            node.spec
                .validate()
                .map_err(|source| GraphError::InvalidSpec {
                    unit: node.id.clone(),
                    source,
                })?;
            if node.spec.card.reference() != spec.reference {
                return Err(GraphError::ReferenceMismatch(node.id));
            }
            if node.max_feed_mass_fg.is_some_and(|v| v < 0) {
                return Err(GraphError::NegativeCapacity(node.id));
            }
            let id = node.id.clone();
            if units.insert(id.clone(), node).is_some() {
                return Err(GraphError::DuplicateUnit(id));
            }
        }
        let check_port = |port: &Port, inlet: bool| -> Result<(), GraphError> {
            let node = units
                .get(&port.unit)
                .ok_or_else(|| GraphError::UnknownUnit(port.unit.clone()))?;
            let count = if inlet {
                node.spec.inlet_count
            } else {
                node.spec.outlet_count
            };
            if port.index >= count {
                return Err(GraphError::InvalidPort {
                    port: port.clone(),
                    inlet,
                });
            }
            Ok(())
        };
        let mut sources = BTreeMap::new();
        let mut destinations = BTreeSet::new();
        let mut feeds = BTreeSet::new();
        let mut products = BTreeSet::new();
        let mut tears = BTreeSet::new();
        let mut links = spec.links;
        links.sort();
        for link in &links {
            check_port(&link.outlet, false)?;
            check_port(&link.inlet, true)?;
            if !destinations.insert(link.outlet.clone()) {
                return Err(GraphError::DuplicatePort {
                    port: link.outlet.clone(),
                    inlet: false,
                });
            }
            let source = Source::Link {
                outlet: link.outlet.clone(),
                tear: link.tear,
            };
            if sources.insert(link.inlet.clone(), source).is_some() {
                return Err(GraphError::DuplicatePort {
                    port: link.inlet.clone(),
                    inlet: true,
                });
            }
            if link.tear {
                tears.insert(link.outlet.clone());
            }
        }
        for port in spec.feeds {
            check_port(&port, true)?;
            if sources.insert(port.clone(), Source::Feed).is_some() {
                return Err(GraphError::DuplicatePort { port, inlet: true });
            }
            feeds.insert(port);
        }
        for port in spec.products {
            check_port(&port, false)?;
            if !destinations.insert(port.clone()) {
                return Err(GraphError::DuplicatePort { port, inlet: false });
            }
            products.insert(port);
        }
        for (id, node) in &units {
            for index in 0..node.spec.inlet_count {
                let port = Port::new(id.clone(), index);
                if !sources.contains_key(&port) {
                    return Err(GraphError::UnconnectedPort { port, inlet: true });
                }
            }
            for index in 0..node.spec.outlet_count {
                let port = Port::new(id.clone(), index);
                if !destinations.contains(&port) {
                    return Err(GraphError::UnconnectedPort { port, inlet: false });
                }
            }
        }
        let mut indegree: BTreeMap<_, usize> = units.keys().cloned().map(|id| (id, 0)).collect();
        let mut downstream: BTreeMap<UnitId, Vec<UnitId>> = BTreeMap::new();
        for link in links.iter().filter(|link| !link.tear) {
            *indegree.get_mut(&link.inlet.unit).expect("validated unit") += 1;
            downstream
                .entry(link.outlet.unit.clone())
                .or_default()
                .push(link.inlet.unit.clone());
        }
        let mut ready: BTreeSet<_> = indegree
            .iter()
            .filter(|(_, degree)| **degree == 0)
            .map(|(id, _)| id.clone())
            .collect();
        let mut order = Vec::with_capacity(units.len());
        while let Some(id) = ready.pop_first() {
            if let Some(children) = downstream.get(&id) {
                for child in children {
                    let degree = indegree.get_mut(child).expect("validated unit");
                    *degree -= 1;
                    if *degree == 0 {
                        ready.insert(child.clone());
                    }
                }
            }
            order.push(id);
        }
        if order.len() != units.len() {
            return Err(GraphError::UnbrokenCycle {
                units: indegree
                    .into_iter()
                    .filter(|(_, n)| *n != 0)
                    .map(|(id, _)| id)
                    .collect(),
            });
        }
        let mut bytes = DigestEncoder::new("forl.flowsheet.graph.provisional.v1");
        bytes.field(spec.site.as_str().as_bytes());
        bytes.field(spec.reference.0.as_bytes());
        bytes.field(&(units.len() as u64).to_le_bytes());
        for (id, node) in &units {
            bytes.field(id.as_str().as_bytes());
            for count in [
                node.spec.inlet_count,
                node.spec.outlet_count,
                node.spec.holdup_count,
                node.spec.sink_count,
            ] {
                bytes.field(&(count as u64).to_le_bytes());
            }
            bytes.field(&[u8::from(node.max_feed_mass_fg.is_some())]);
            if let Some(limit) = node.max_feed_mass_fg {
                bytes.field(&limit.to_le_bytes());
            }
        }
        bytes.field(&(links.len() as u64).to_le_bytes());
        for link in &links {
            link.outlet.encode_into(&mut bytes);
            link.inlet.encode_into(&mut bytes);
            bytes.field(&[u8::from(link.tear)]);
        }
        for ports in [&feeds, &products] {
            bytes.field(&(ports.len() as u64).to_le_bytes());
            for port in ports {
                port.encode_into(&mut bytes);
            }
        }
        let structure_digest = bytes.digest();
        let mut kernels = DigestEncoder::new(KERNELS);
        write_kernels(&spec.closure_card, &units, &mut kernels);
        Ok(Self {
            site: spec.site,
            closure_card: spec.closure_card,
            reference: spec.reference,
            units,
            links,
            feeds,
            products,
            sources,
            tears,
            order,
            feed_floors: Vec::new(),
            utility_capacities: Vec::new(),
            rate_envelopes: RateEnvelopes::default(),
            structure_digest,
            digest: structure_digest,
            kernels: kernels.digest(),
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn evaluation_order(&self) -> &[UnitId] {
        &self.order
    }

    pub fn units(&self) -> &BTreeMap<UnitId, UnitNode> {
        &self.units
    }

    /// Validated internal transfers, including the declared recycle tears.
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Complete external feed boundary in canonical port order.
    pub fn feed_ports(&self) -> &BTreeSet<Port> {
        &self.feeds
    }

    /// Complete external product boundary in canonical port order. Declared
    /// unit sinks are additional boundary ports, counted by each kernel spec.
    pub fn product_ports(&self) -> &BTreeSet<Port> {
        &self.products
    }

    /// Explicitly repin a card with the same ports/reference. The caller is
    /// responsible for admission of the replacement; this does not grant it.
    pub fn replace_kernel(&mut self, unit: &UnitId, spec: KernelSpec) -> Result<(), GraphError> {
        spec.validate().map_err(|source| GraphError::InvalidSpec {
            unit: unit.clone(),
            source,
        })?;
        let node = self
            .units
            .get_mut(unit)
            .ok_or_else(|| GraphError::UnknownUnit(unit.clone()))?;
        let old = &node.spec;
        if (
            old.inlet_count,
            old.outlet_count,
            old.holdup_count,
            old.sink_count,
        ) != (
            spec.inlet_count,
            spec.outlet_count,
            spec.holdup_count,
            spec.sink_count,
        ) || spec.card.reference() != self.reference
        {
            return Err(GraphError::IncompatibleReplacement(unit.clone()));
        }
        node.spec = spec;
        let mut kernels = DigestEncoder::new(KERNELS);
        write_kernels(&self.closure_card, &self.units, &mut kernels);
        self.kernels = kernels.digest();
        Ok(())
    }

    /// The kernels change only through [`Self::replace_kernel`]. Builds with debug assertions make the digest again at each
    /// call and stop at a difference.
    pub fn kernel_digest(&self) -> Digest32 {
        if cfg!(debug_assertions) {
            let mut bytes = Encoder::new();
            write_kernels(&self.closure_card, &self.units, &mut bytes);
            if let Err(stale) = self.kernels.verify(KERNELS, &bytes.into_bytes()) {
                panic!("a graph has kernels that its digest does not know: {stale:?}");
            }
        }
        self.kernels
    }
}

const KERNELS: &str = "forl.flowsheet.kernels.provisional.v1";

fn write_kernels(
    closure_card: &UnitCardRef,
    units: &BTreeMap<UnitId, UnitNode>,
    bytes: &mut impl Fields,
) {
    bytes.field(&closure_card.encode());
    for (id, node) in units {
        bytes.field(id.as_str().as_bytes());
        bytes.field(&node.spec.card.unit_card().encode());
        bytes.field(&node.spec.rung.encode());
        bytes.field(&node.spec.card.max_abs_residual_j().to_le_bytes());
    }
}
