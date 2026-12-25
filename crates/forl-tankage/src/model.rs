use crate::{
    Digest32, ElementQualitySpec, OriginBudget, OriginVec, ReferenceKind, ReleaseCoverage,
    SegClassId, SimTimeNs, StreamInventory, TankAvailability, TankError, TankId, TauRet,
};
use forl_types::{DigestEncoder, Encoder, Fields, History};
use std::collections::BTreeMap;

/// Only Crude and Slop admit origin attribution. A product certificate is a
/// release against tank state; it is not an in-tank product cohort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TankService {
    Crude,
    Slop,
    Intermediate,
    Blend,
    Product,
}

impl TankService {
    pub fn tracks_origins(self) -> bool {
        matches!(self, Self::Crude | Self::Slop)
    }

    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::Crude => 0,
            Self::Slop => 1,
            Self::Intermediate => 2,
            Self::Blend => 3,
            Self::Product => 4,
        }
    }
}

/// Explicit mass limits in femtograms, including all carries, salts and ash.
/// Neither a fill level nor a volume/density relationship is inferred. Empty
/// commissioning and partial fills are allowed below the withdrawal floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MassEnvelope {
    pub heel_fg: u128,
    pub minimum_stock_fg: u128,
    pub maximum_fg: u128,
}

impl MassEnvelope {
    pub fn withdrawal_floor_fg(self) -> u128 {
        self.heel_fg.max(self.minimum_stock_fg)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankSpec {
    pub id: TankId,
    pub service: TankService,
    pub segregation: SegClassId,
    pub envelope: MassEnvelope,
}

impl TankSpec {
    fn digest(&self) -> Digest32 {
        let Self {
            id,
            service,
            segregation,
            envelope,
        } = self;
        let MassEnvelope {
            heel_fg,
            minimum_stock_fg,
            maximum_fg,
        } = envelope;
        let mut bytes = DigestEncoder::new("forl.tankage.specification.provisional.v1");
        bytes.field(id.as_str().as_bytes());
        bytes.field(&[service.tag()]);
        bytes.field(segregation.as_str().as_bytes());
        for limit in [heel_fg, minimum_stock_fg, maximum_fg] {
            bytes.field(&limit.to_le_bytes());
        }
        bytes.digest()
    }
}

/// A specification that a farm has taken in, with its digest. Nothing can change either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AdmittedSpec {
    spec: TankSpec,
    digest: Digest32,
}

impl AdmittedSpec {
    pub(crate) fn new(spec: TankSpec) -> Self {
        let digest = spec.digest();
        Self { spec, digest }
    }

    pub(crate) fn digest(&self) -> Digest32 {
        self.digest
    }
}

impl std::ops::Deref for AdmittedSpec {
    type Target = TankSpec;
    fn deref(&self) -> &TankSpec {
        &self.spec
    }
}

fn digest_of(tag: &'static str, write: impl FnOnce(&mut DigestEncoder)) -> Digest32 {
    let mut record = DigestEncoder::new(tag);
    write(&mut record);
    record.digest()
}

/// Tests and other builds with debug assertions make every kept digest again at each use, from the whole record in memory,
/// and stop at a difference.
fn check(kept: Digest32, tag: &'static str, write: impl FnOnce(&mut Encoder)) -> Digest32 {
    if cfg!(debug_assertions) {
        let mut bytes = Encoder::new();
        write(&mut bytes);
        if let Err(stale) = kept.verify(tag, &bytes.into_bytes()) {
            panic!("a kept digest no longer matches its value: {stale:?}");
        }
    }
    kept
}

const CONTENTS: &str = "forl.tankage.contents.provisional.v1";
const TANK: &str = "forl.tankage.tank-state.provisional.v3";
const FARM: &str = "forl.tankage.farm-state.provisional.v3";

/// The prospective stock is validated against the immutable tank service at
/// admission. Its fields are private: an admitted product cannot gain origins.
/// Contents never change, so they carry their digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankContents {
    inventory: StreamInventory,
    origins: Option<OriginVec>,
    digest: Digest32,
}

impl TankContents {
    pub fn plain(inventory: StreamInventory) -> Self {
        Self::new(inventory, None)
    }

    pub fn tracked(inventory: StreamInventory, origins: OriginVec) -> Self {
        Self::new(inventory, Some(origins))
    }

    fn new(inventory: StreamInventory, origins: Option<OriginVec>) -> Self {
        let digest = digest_of(CONTENTS, |bytes| Self::write(&inventory, &origins, bytes));
        Self {
            inventory,
            origins,
            digest,
        }
    }

    pub fn inventory(&self) -> &StreamInventory {
        &self.inventory
    }

    pub fn origins(&self) -> Option<&OriginVec> {
        self.origins.as_ref()
    }

    /// An explicit material boundary, for example a process-unit feed. A caller
    /// needing attribution downstream must also retain the supplied origin map.
    pub fn into_inventory(self) -> StreamInventory {
        self.inventory
    }

    pub fn digest(&self) -> Digest32 {
        check(self.digest, CONTENTS, |bytes| {
            Self::write(&self.inventory, &self.origins, bytes)
        })
    }

    fn write(inventory: &StreamInventory, origins: &Option<OriginVec>, bytes: &mut impl Fields) {
        bytes.field(inventory.digest().as_bytes());
        match origins {
            None => bytes.field(&[0]),
            Some(origins) => {
                bytes.field(&[1]);
                bytes.field(origins.digest().as_bytes());
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankSeed {
    pub spec: TankSpec,
    pub contents: TankContents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginPolicy {
    pub retention_numerator: u32,
    pub retention_denominator: u32,
    pub max_entries: usize,
}

impl OriginPolicy {
    pub(crate) fn admit(self) -> Result<(Self, TauRet, OriginBudget), TankError> {
        let tau = TauRet::new(self.retention_numerator, self.retention_denominator)
            .map_err(TankError::Origin)?;
        if self.max_entries == 0 {
            return Err(TankError::Origin(crate::OriginError::RetentionBudget));
        }
        let divisor = gcd(
            u64::from(self.retention_numerator),
            u64::from(self.retention_denominator),
        ) as u32;
        let policy = Self {
            retention_numerator: self.retention_numerator / divisor,
            retention_denominator: self.retention_denominator / divisor,
            max_entries: self.max_entries,
        };
        Ok((
            policy,
            tau,
            OriginBudget {
                max_entries: self.max_entries,
            },
        ))
    }

    pub(crate) fn encode(self, bytes: &mut impl Fields) {
        let Self {
            retention_numerator,
            retention_denominator,
            max_entries,
        } = self;
        bytes.field(&retention_numerator.to_le_bytes());
        bytes.field(&retention_denominator.to_le_bytes());
        bytes.field(&(max_entries as u64).to_le_bytes());
    }
}

/// A supplied receipt identity and segregation class bind each incoming stock.
/// Within one receive call, all entries have the call's timestamp. IDs must be
/// unique and are sorted canonically before one n-ary merge and retention pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptInput {
    pub id: ReferenceKind,
    pub segregation: SegClassId,
    pub contents: TankContents,
}

impl ReceiptInput {
    pub(crate) fn encode(&self, bytes: &mut impl Fields) {
        let Self {
            id,
            segregation,
            contents,
        } = self;
        bytes.field(id.as_str().as_bytes());
        bytes.field(segregation.as_str().as_bytes());
        bytes.field(contents.digest().as_bytes());
    }
}

/// A ratio, not a promise of an exact withdrawn mass. Actual column allocation
/// determines achieved mass and therefore all limits and coverage consumption.
/// Recipient zero retains stock; recipient one withdraws it. Retention wins
/// exact allocation ties. Equivalent weights share one canonical identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawFraction {
    withdraw_weight: u64,
    retained_weight: u64,
}

pub(crate) fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl DrawFraction {
    pub fn new(withdraw_weight: u64, retained_weight: u64) -> Result<Self, TankError> {
        let divisor = gcd(withdraw_weight, retained_weight);
        if divisor == 0 {
            return Err(TankError::InvalidFraction);
        }
        let withdraw_weight = withdraw_weight / divisor;
        let retained_weight = retained_weight / divisor;
        Ok(Self {
            withdraw_weight,
            retained_weight,
        })
    }

    pub fn withdraw_weight(self) -> u64 {
        self.withdraw_weight
    }

    pub fn retained_weight(self) -> u64 {
        self.retained_weight
    }

    pub(crate) fn encode(self, bytes: &mut impl Fields) {
        bytes.field(&self.withdraw_weight.to_le_bytes());
        bytes.field(&self.retained_weight.to_le_bytes());
    }
}

/// The parts of a tank, open to changes. `seal` makes a tank of them, and nothing else does (RC-18.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TankParts {
    pub(crate) spec: AdmittedSpec,
    pub(crate) contents: TankContents,
    pub(crate) mass_fg: u128,
    pub(crate) generation: u64,
    pub(crate) quality_history: Digest32,
    pub(crate) coverage: Option<ReleaseCoverage>,
    pub(crate) modeled_specification: Option<ElementQualitySpec>,
    pub(crate) availability: TankAvailability,
    pub(crate) availability_history: Digest32,
    pub(crate) last_changed_at: Option<SimTimeNs>,
}

/// A tank never changes. A move takes its parts, changes them and seals them again, so the digest it carries is always its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tank {
    parts: TankParts,
    digest: Digest32,
}

impl Tank {
    pub(crate) fn parts(&self) -> &TankParts {
        &self.parts
    }

    pub fn spec(&self) -> &TankSpec {
        &self.parts.spec
    }

    pub fn contents(&self) -> &TankContents {
        &self.parts.contents
    }

    pub fn inventory(&self) -> &StreamInventory {
        self.parts.contents.inventory()
    }

    pub fn origins(&self) -> Option<&OriginVec> {
        self.parts.contents.origins()
    }

    pub fn mass_fg(&self) -> u128 {
        self.parts.mass_fg
    }

    pub fn generation(&self) -> u64 {
        self.parts.generation
    }

    /// Identifies the material history that established this quality generation.
    /// Homogeneous draws retain it; receipts and reblends replace it. Equal
    /// generation counters in unrelated initial stocks are not interchangeable.
    pub fn quality_history_digest(&self) -> Digest32 {
        self.parts.quality_history
    }

    pub fn coverage(&self) -> Option<&ReleaseCoverage> {
        self.parts.coverage.as_ref()
    }

    pub fn availability(&self) -> TankAvailability {
        self.parts.availability
    }

    /// Binds explicit outage and recovery decisions, including same-time cycles.
    /// Availability does not change the material's quality generation.
    pub fn availability_history_digest(&self) -> Digest32 {
        self.parts.availability_history
    }

    pub fn last_changed_at(&self) -> Option<SimTimeNs> {
        self.parts.last_changed_at
    }

    pub fn digest(&self) -> Digest32 {
        check(self.digest, TANK, |bytes| self.parts.write(bytes))
    }
}

impl TankParts {
    pub(crate) fn seal(self) -> Tank {
        let digest = digest_of(TANK, |bytes| self.write(bytes));
        Tank {
            parts: self,
            digest,
        }
    }

    /// A new part does not compile until it is named here. So it is with every `let Self { .. }` before a digest (RC-28).
    fn write(&self, bytes: &mut impl Fields) {
        let Self {
            spec,
            contents,
            mass_fg,
            generation,
            quality_history,
            coverage,
            modeled_specification,
            availability,
            availability_history,
            last_changed_at,
        } = self;
        bytes.field(spec.digest().as_bytes());
        bytes.field(contents.digest().as_bytes());
        bytes.field(&mass_fg.to_le_bytes());
        bytes.field(&generation.to_le_bytes());
        bytes.field(quality_history.as_bytes());
        bytes.field(&[availability.tag()]);
        bytes.field(availability_history.as_bytes());
        match coverage {
            None => bytes.field(&[0]),
            Some(coverage) => {
                bytes.field(&[1]);
                bytes.field(coverage.digest().as_bytes());
            }
        }
        match modeled_specification {
            None => bytes.field(&[0]),
            Some(specification) => {
                bytes.field(&[1]);
                bytes.field(specification.digest().as_bytes());
            }
        }
        match last_changed_at {
            None => bytes.field(&[0]),
            Some(at) => {
                bytes.field(&[1]);
                bytes.field(&at.0.to_le_bytes());
            }
        }
    }
}

/// The tanks of a farm and the samples that were used for a release. Every change ends with a new digest (RC-18.3).
#[derive(Clone)]
pub(crate) struct FarmStock {
    configuration: Digest32,
    tanks: BTreeMap<TankId, Tank>,
    // Applied sample identities are retained even after a later release or
    // quality-generation change. Replaying evidence must not refill coverage.
    quality_releases: History<ReferenceKind, Digest32>,
    digest: Digest32,
}

impl FarmStock {
    /// No tanks and no digest of its own yet. `put` brings both.
    pub(crate) fn empty(configuration: Digest32) -> Self {
        Self {
            configuration,
            tanks: BTreeMap::new(),
            quality_releases: History::new("forl.tankage.quality-releases.provisional.v1"),
            digest: configuration,
        }
    }

    pub(crate) fn configuration(&self) -> Digest32 {
        self.configuration
    }

    pub(crate) fn tanks(&self) -> &BTreeMap<TankId, Tank> {
        &self.tanks
    }

    pub(crate) fn was_released(&self, sample: &ReferenceKind) -> bool {
        self.quality_releases.contains_key(sample)
    }

    /// Put changed tanks in the place of the old ones.
    pub(crate) fn put(&mut self, tanks: impl IntoIterator<Item = Tank>) {
        for tank in tanks {
            self.tanks.insert(tank.spec().id.clone(), tank);
        }
        self.digest = digest_of(FARM, |bytes| self.write(bytes));
    }

    /// Put a tank back with the release that a sample gave it. The sample is used up.
    pub(crate) fn put_released(&mut self, tank: Tank, sample: ReferenceKind, applied: Digest32) {
        self.quality_releases.insert(sample, applied);
        self.put([tank]);
    }

    pub(crate) fn digest(&self) -> Digest32 {
        check(self.digest, FARM, |bytes| self.write(bytes))
    }

    fn write(&self, bytes: &mut impl Fields) {
        let Self {
            configuration,
            tanks,
            quality_releases,
            digest: _, // what this makes
        } = self;
        bytes.field(configuration.as_bytes());
        bytes.field(&(tanks.len() as u64).to_le_bytes());
        for tank in tanks.values() {
            bytes.field(tank.digest().as_bytes());
        }
        quality_releases.write(bytes);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementKind {
    Receive,
    Withdraw,
    Transfer,
}

/// An immutable development witness of the request and actual state transition.
/// Generic allocator receipts accompany a draw separately; this digest does
/// not purport to certify or encode their implementation-specific proof format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovementReceipt {
    pub(crate) kind: MovementKind,
    pub(crate) at: SimTimeNs,
    pub(crate) source: Option<TankId>,
    pub(crate) destination: Option<TankId>,
    pub(crate) before_farm_digest: Digest32,
    pub(crate) after_farm_digest: Digest32,
    pub(crate) request_digest: Digest32,
    pub(crate) material_digest: Digest32,
    pub(crate) moved_contents_digest: Option<Digest32>,
    pub(crate) input_digests: Vec<Digest32>,
    pub(crate) moved_mass_fg: u128,
}

impl MovementReceipt {
    pub fn kind(&self) -> MovementKind {
        self.kind
    }
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn source(&self) -> Option<&TankId> {
        self.source.as_ref()
    }
    pub fn destination(&self) -> Option<&TankId> {
        self.destination.as_ref()
    }
    pub fn before_farm_digest(&self) -> Digest32 {
        self.before_farm_digest
    }
    pub fn after_farm_digest(&self) -> Digest32 {
        self.after_farm_digest
    }
    pub fn request_digest(&self) -> Digest32 {
        self.request_digest
    }
    pub fn material_digest(&self) -> Digest32 {
        self.material_digest
    }
    /// The exact returned material and origin attribution for a draw/transfer.
    /// A receive binds each incoming contents value in its request instead.
    pub fn moved_contents_digest(&self) -> Option<Digest32> {
        self.moved_contents_digest
    }
    pub fn input_digests(&self) -> &[Digest32] {
        &self.input_digests
    }
    pub fn moved_mass_fg(&self) -> u128 {
        self.moved_mass_fg
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = DigestEncoder::new("forl.tankage.movement.provisional.v1");
        bytes.field(&[match self.kind {
            MovementKind::Receive => 0,
            MovementKind::Withdraw => 1,
            MovementKind::Transfer => 2,
        }]);
        bytes.field(&self.at.0.to_le_bytes());
        for tank in [&self.source, &self.destination] {
            match tank {
                None => bytes.field(&[0]),
                Some(tank) => {
                    bytes.field(&[1]);
                    bytes.field(tank.as_str().as_bytes());
                }
            }
        }
        for digest in [
            self.before_farm_digest,
            self.after_farm_digest,
            self.request_digest,
            self.material_digest,
        ] {
            bytes.field(digest.as_bytes());
        }
        match self.moved_contents_digest {
            None => bytes.field(&[0]),
            Some(digest) => {
                bytes.field(&[1]);
                bytes.field(digest.as_bytes());
            }
        }
        bytes.field(&(self.input_digests.len() as u64).to_le_bytes());
        for digest in &self.input_digests {
            bytes.field(digest.as_bytes());
        }
        bytes.field(&self.moved_mass_fg.to_le_bytes());
        bytes.digest()
    }
}

#[derive(Debug)]
pub struct Withdrawal<R> {
    pub contents: TankContents,
    pub receipt: MovementReceipt,
    pub material_receipts: Vec<R>,
    pub origin_receipts: Vec<R>,
}

/// A farm transfer returns the same actual moved-stock and allocator evidence
/// as a withdrawal, with a Transfer receipt and both stocks already committed.
pub type Transfer<R> = Withdrawal<R>;

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use forl_basis::{ComponentKind, ComponentLayout};
    use forl_stream::ComponentIx;
    use forl_types::{DependencyRef, SpeciesToken};

    fn tank() -> Tank {
        let of = |name: &str| Digest32::of("test.rc-18.3", name.as_bytes());
        let kind = |name: &str| ReferenceKind::parse(name).unwrap();
        let hydrogen = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2").unwrap(),
            standard_state: kind("gas"),
            atoms: vec![(1, 2)].into(),
        };
        let revision = DependencyRef {
            kind: kind("basis"),
            digest: of("layout"),
        };
        let layout = ComponentLayout::new(revision, vec![(ComponentIx(0), hydrogen)]).unwrap();
        let spec = TankSpec {
            id: TankId::parse("fixture/TK-1").unwrap(),
            service: TankService::Product,
            segregation: SegClassId::parse("product").unwrap(),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: 1,
            },
        };
        TankParts {
            spec: AdmittedSpec::new(spec),
            contents: TankContents::plain(StreamInventory::new(&layout, [], []).unwrap()),
            mass_fg: 0,
            generation: 0,
            quality_history: of("quality"),
            coverage: None,
            modeled_specification: None,
            availability: TankAvailability::InService,
            availability_history: of("availability"),
            last_changed_at: None,
        }
        .seal()
    }

    /// A thousand random specifications, each against its record written a second time (RC-18.1).
    #[test]
    fn stored_equals_recomputed() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut below = |n: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % n
        };
        for _ in 0..1000 {
            let services = [
                TankService::Crude,
                TankService::Slop,
                TankService::Intermediate,
                TankService::Blend,
                TankService::Product,
            ];
            let service = below(5) as usize;
            let id = format!("fixture/TK-{}", below(1000));
            let class = format!("class-{}", below(1000));
            let [heel_fg, minimum_stock_fg, maximum_fg] =
                [40, 50, 60].map(|bits| u128::from(below(1 << bits)) << below(60));
            let spec = TankSpec {
                id: TankId::parse(&id).unwrap(),
                service: services[service],
                segregation: SegClassId::parse(&class).unwrap(),
                envelope: MassEnvelope {
                    heel_fg,
                    minimum_stock_fg,
                    maximum_fg,
                },
            };
            let mut record = Encoder::new();
            record.field(id.as_bytes());
            record.field(&[service as u8]);
            record.field(class.as_bytes());
            for mass in [heel_fg, minimum_stock_fg, maximum_fg] {
                record.field(&mass.to_le_bytes());
            }
            assert_eq!(
                AdmittedSpec::new(spec).digest(),
                Digest32::of(
                    "forl.tankage.specification.provisional.v1",
                    &record.into_bytes()
                )
            );
        }
    }

    #[test]
    #[should_panic(expected = "a kept digest no longer matches its value")]
    fn a_tank_changed_behind_its_seal_is_found() {
        let mut tank = tank();
        tank.parts.generation += 1;
        tank.digest();
    }

    #[test]
    #[should_panic(expected = "a kept digest no longer matches its value")]
    fn a_farm_changed_without_a_new_digest_is_found() {
        let tank = tank();
        let mut stock = FarmStock::empty(tank.digest());
        stock.put([]);
        stock.tanks.insert(tank.spec().id.clone(), tank);
        stock.digest();
    }
}
