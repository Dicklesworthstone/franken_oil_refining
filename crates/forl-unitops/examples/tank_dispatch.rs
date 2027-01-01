//! Synthetic, material-only cargo storage and multi-interval process dispatch.
//!
//! Two actual cargo inventories enter a crude tank together. Internal transfers
//! supply a second crude tank, three withdrawals feed the existing CutCard, and
//! every actual cut rundown accumulates in a service-appropriate tank. A charge
//! transaction commits only after all product tanks accept their run-downs and
//! independent molecular/elemental audits close. No energy, custody, product
//! release, compatibility or qualified column-performance claim is made.
//!
//! numbers: invented

#[path = "tank_dispatch/material.rs"]
mod material;

use forl_balance::closure::StepMaterials;
use forl_balance::molecular_balance::{
    MolecularAuditError, MolecularClosure, MolecularModel, audit_molecular_step,
};
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_stream::origin::{OriginSplitError, OriginVec};
use forl_stream::{AtomicWeights, ComponentLayout, InventoryError, SplitError, StreamInventory};
use forl_tankage::{
    DrawFraction, MassEnvelope, MovementError, MovementReceipt, OriginPolicy, ReceiptInput,
    SegClassId, SegregationRegistry, TankContents, TankError, TankFarm, TankId, TankSeed,
    TankService, TankSpec,
};
use forl_types::{Digest32, Encoder, ReferenceKind, SimTimeNs, UnitCardId, UnitCardRef, UnitId};
use forl_unitops::cdu::{CutCard, CutError, Draw};
pub use material::{BENZENE, HEAVY, LIGHT, WATER, context, origin_ids};

const FG_PER_MG: u128 = 1_000_000_000_000;
pub const HOUR_NS: i64 = 3_600_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub naphtha_capacity_mg: u64,
    pub sour_water_capacity_mg: u64,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            naphtha_capacity_mg: 20_000,
            sour_water_capacity_mg: 5000,
        }
    }
}

#[derive(Debug)]
pub enum DispatchError {
    Tank(TankError),
    Movement(MovementError<ApportionmentError>),
    Cut(CutError),
    Inventory(InventoryError),
    Audit(MolecularAuditError),
}

impl DispatchError {
    pub fn refusal_code(&self) -> Option<u16> {
        let split = |error: &SplitError<ApportionmentError>| match error {
            SplitError::Apportionment(_) => Some(ApportionmentError::CODE),
            _ => None,
        };
        match self {
            Self::Tank(error) | Self::Movement(MovementError::Tank(error)) => error.refusal_code(),
            Self::Movement(MovementError::Split(error)) | Self::Cut(CutError::Split(error)) => {
                split(error)
            }
            Self::Movement(MovementError::OriginSplit(OriginSplitError::Apportionment(_))) => {
                Some(ApportionmentError::CODE)
            }
            Self::Movement(MovementError::OriginSplit(OriginSplitError::Material(error))) => {
                split(error)
            }
            Self::Movement(MovementError::OriginSplit(error)) => error.refusal_code(),
            Self::Audit(error) => error.refusal_code(),
            Self::Inventory(InventoryError::Overflow) => Some(102),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TankIds {
    pub crude: TankId,
    pub charge: TankId,
    pub naphtha: TankId,
    pub diesel: TankId,
    pub residue: TankId,
    pub sour_water: TankId,
}

impl TankIds {
    fn new() -> Self {
        let id = |number| TankId::parse(&format!("tank-dispatch/TK-{number}")).unwrap();
        Self {
            crude: id(1),
            charge: id(2),
            naphtha: id(3),
            diesel: id(4),
            residue: id(5),
            sour_water: id(6),
        }
    }

    pub fn all(&self) -> [&TankId; 6] {
        [
            &self.crude,
            &self.charge,
            &self.naphtha,
            &self.diesel,
            &self.residue,
            &self.sour_water,
        ]
    }
}

#[derive(Debug)]
pub struct BoundaryReceipt {
    pub at: SimTimeNs,
    pub inflows: Vec<StreamInventory>,
    pub before: Vec<StreamInventory>,
    pub after: Vec<StreamInventory>,
    pub movements: Vec<Digest32>,
    pub apportionments: Vec<Digest32>,
    pub closure: MolecularClosure,
    pub digest: Digest32,
}

#[derive(Debug)]
pub struct DispatchReceipt {
    pub at: SimTimeNs,
    pub feed: StreamInventory,
    pub feed_origins: OriginVec,
    /// Full native CutCard port order, including its empty ports.
    pub products: [StreamInventory; 7],
    pub withdrawal: Digest32,
    pub rundowns: Vec<Digest32>,
    pub material_apportionments: Vec<Digest32>,
    pub origin_apportionments: Vec<Digest32>,
    pub closure: MolecularClosure,
    pub digest: Digest32,
}

pub struct DispatchScenario<'a> {
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
    pub farm: TankFarm<'a>,
    pub ids: TankIds,
    pub cargos: [StreamInventory; 2],
    pub movements: Vec<MovementReceipt>,
    pub dispatches: Vec<DispatchReceipt>,
    pub boundaries: Vec<BoundaryReceipt>,
    cut: CutCard,
    cut_identity: UnitCardRef,
    rundown_classes: [SegClassId; 4],
}

fn identity(kind: &str, digest: Digest32) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:{kind}:l1:tank-dispatch@0.1.0")).unwrap(),
        digest,
    }
}

fn stocks(farm: &TankFarm<'_>, ids: &TankIds) -> Vec<StreamInventory> {
    ids.all()
        .into_iter()
        .map(|id| farm.tank(id).unwrap().inventory().clone())
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn boundary(
    before: &TankFarm<'_>,
    after: &TankFarm<'_>,
    ids: &TankIds,
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    at: SimTimeNs,
    inflows: &[StreamInventory],
    movements: &[MovementReceipt],
    apportionments: &[Digest32],
) -> Result<BoundaryReceipt, DispatchError> {
    let opening = stocks(before, ids);
    let closing = stocks(after, ids);
    let closure = audit_molecular_step(
        &UnitId::parse("tank-dispatch/TANK-1").unwrap(),
        at,
        &identity("tank", after.configuration_digest()),
        layout,
        weights,
        &StepMaterials {
            inflows,
            holdup_before: &opening,
            holdup_after: &closing,
            ..Default::default()
        },
        MolecularModel::Transfer,
    )
    .map_err(DispatchError::Audit)?;
    let movements: Vec<_> = movements.iter().map(MovementReceipt::digest).collect();
    let mut bytes = Encoder::new();
    bytes.field(closure.digest.as_bytes());
    bytes.field(before.digest().as_bytes());
    bytes.field(after.digest().as_bytes());
    for group in [&movements[..], apportionments] {
        bytes.field(&(group.len() as u64).to_le_bytes());
        for digest in group {
            bytes.field(digest.as_bytes());
        }
    }
    Ok(BoundaryReceipt {
        at,
        inflows: inflows.to_vec(),
        before: opening,
        after: closing,
        movements,
        apportionments: apportionments.to_vec(),
        closure,
        digest: Digest32::of(
            "forl.tank-dispatch.interval-boundary.v1",
            &bytes.into_bytes(),
        ),
    })
}

impl<'a> DispatchScenario<'a> {
    /// Create empty tanks and admit both cargoes in one n-ary receipt batch.
    /// Reversing input records is a replay test, not a different arrival history.
    pub fn load(
        layout: &'a ComponentLayout,
        weights: &'a AtomicWeights,
        control: Controls,
        reverse_input_records: bool,
    ) -> Result<Self, DispatchError> {
        let ids = TankIds::new();
        let crude_class = SegClassId::parse("synthetic-crude").unwrap();
        let rundown_classes = [
            "synthetic-naphtha",
            "synthetic-diesel",
            "synthetic-residue",
            "synthetic-sour-water",
        ]
        .map(|name| SegClassId::parse(name).unwrap());
        let classes: Vec<_> = std::iter::once(crude_class.clone())
            .chain(rundown_classes.iter().cloned())
            .collect();
        let routes: Vec<_> = classes
            .iter()
            .map(|class| (class.clone(), class.clone()))
            .collect();
        let registry = SegregationRegistry::new(classes, routes).map_err(DispatchError::Tank)?;
        let empty = StreamInventory::new(layout, [], []).map_err(DispatchError::Inventory)?;
        let mut seeds = Vec::new();
        for (id, service, segregation, minimum_mg, heel_mg, maximum_mg) in [
            (
                &ids.crude,
                TankService::Crude,
                &crude_class,
                1000u64,
                500u64,
                60_000,
            ),
            (
                &ids.charge,
                TankService::Crude,
                &crude_class,
                500,
                200,
                40_000,
            ),
            (
                &ids.naphtha,
                TankService::Product,
                &rundown_classes[0],
                0,
                0,
                control.naphtha_capacity_mg,
            ),
            (
                &ids.diesel,
                TankService::Product,
                &rundown_classes[1],
                0,
                0,
                30_000,
            ),
            (
                &ids.residue,
                TankService::Intermediate,
                &rundown_classes[2],
                0,
                0,
                30_000,
            ),
            (
                &ids.sour_water,
                TankService::Intermediate,
                &rundown_classes[3],
                0,
                0,
                control.sour_water_capacity_mg,
            ),
        ] {
            let tracked = matches!(service, TankService::Crude);
            seeds.push(TankSeed {
                spec: TankSpec {
                    id: id.clone(),
                    service,
                    segregation: segregation.clone(),
                    envelope: MassEnvelope {
                        heel_fg: u128::from(heel_mg) * FG_PER_MG,
                        minimum_stock_fg: u128::from(minimum_mg) * FG_PER_MG,
                        maximum_fg: u128::from(maximum_mg) * FG_PER_MG,
                    },
                },
                contents: if tracked {
                    TankContents::tracked(empty.clone(), OriginVec::default())
                } else {
                    TankContents::plain(empty.clone())
                },
            });
        }
        let farm = TankFarm::new(
            layout,
            weights,
            registry,
            OriginPolicy {
                retention_numerator: 1,
                retention_denominator: 100,
                max_entries: 8,
            },
            seeds,
        )
        .map_err(DispatchError::Tank)?;
        let cargos = material::cargos(layout);
        let origins = origin_ids();
        let mut inputs = Vec::new();
        for index in 0..2 {
            let mass = weights
                .mass_fg(
                    &cargos[index]
                        .elements(layout)
                        .map_err(DispatchError::Inventory)?,
                )
                .map_err(DispatchError::Inventory)?;
            inputs.push(ReceiptInput {
                id: ReferenceKind::parse(&format!("cargo-{}", index + 1)).unwrap(),
                segregation: crude_class.clone(),
                contents: TankContents::tracked(
                    cargos[index].clone(),
                    OriginVec::single(origins[index], mass).unwrap(),
                ),
            });
        }
        if reverse_input_records {
            inputs.reverse();
        }
        let mut candidate = farm.clone();
        let received = candidate
            .receive(&ids.crude, SimTimeNs(0), inputs)
            .map_err(DispatchError::Tank)?;
        let movements = vec![received];
        let receipt = boundary(
            &farm,
            &candidate,
            &ids,
            layout,
            weights,
            SimTimeNs(0),
            &cargos,
            &movements,
            &[],
        )?;
        let (cut, digest) = material::cut_card(layout);
        Ok(Self {
            layout,
            weights,
            farm: candidate,
            ids,
            cargos,
            movements,
            dispatches: Vec::new(),
            boundaries: vec![receipt],
            cut,
            cut_identity: identity("cdu", digest),
            rundown_classes,
        })
    }

    pub fn inventories(&self) -> Vec<StreamInventory> {
        stocks(&self.farm, &self.ids)
    }

    pub fn transfer_to_charge(
        &mut self,
        at: SimTimeNs,
        share: DrawFraction,
    ) -> Result<(), DispatchError> {
        let mut candidate = self.farm.clone();
        let transfer = candidate
            .transfer(
                &self.ids.crude,
                &self.ids.charge,
                at,
                share,
                &IntegerApportioner,
            )
            .map_err(DispatchError::Movement)?;
        let apportionments: Vec<_> = transfer
            .material_receipts
            .iter()
            .chain(&transfer.origin_receipts)
            .map(ApportionmentReceipt::digest)
            .collect();
        let movements = [transfer.receipt];
        let receipt = boundary(
            &self.farm,
            &candidate,
            &self.ids,
            self.layout,
            self.weights,
            at,
            &[],
            &movements,
            &apportionments,
        )?;
        self.farm = candidate;
        self.movements.extend(movements);
        self.boundaries.push(receipt);
        Ok(())
    }

    /// Atomic across the charge draw, native process run, every actual rundown,
    /// and both audits. Failure leaves the live farm and all logs unchanged.
    pub fn charge(&mut self, at: SimTimeNs, share: DrawFraction) -> Result<(), DispatchError> {
        let mut candidate = self.farm.clone();
        let withdrawal = candidate
            .withdraw(&self.ids.charge, at, share, &IntegerApportioner)
            .map_err(DispatchError::Movement)?;
        let feed = withdrawal.contents.inventory().clone();
        let feed_origins = withdrawal.contents.origins().unwrap().clone();
        let cut = self
            .cut
            .run(self.layout, &feed)
            .map_err(DispatchError::Cut)?;
        let closure = audit_molecular_step(
            &UnitId::parse("tank-dispatch/CDU-1").unwrap(),
            at,
            &self.cut_identity,
            self.layout,
            self.weights,
            &StepMaterials {
                inflows: std::slice::from_ref(&feed),
                outflows: &cut.streams,
                ..Default::default()
            },
            MolecularModel::Transfer,
        )
        .map_err(DispatchError::Audit)?;
        let withdrawal_digest = withdrawal.receipt.digest();
        let mut movements = vec![withdrawal.receipt];
        for ((draw, id), segregation) in [
            (Draw::Naphtha, &self.ids.naphtha),
            (Draw::Diesel, &self.ids.diesel),
            (Draw::AtmosphericResidue, &self.ids.residue),
            (Draw::SourWater, &self.ids.sour_water),
        ]
        .into_iter()
        .zip(&self.rundown_classes)
        {
            let receipt = candidate
                .receive(
                    id,
                    at,
                    vec![ReceiptInput {
                        id: ReferenceKind::parse(&format!(
                            "rundown-{}-{}",
                            self.dispatches.len() + 1,
                            draw as usize
                        ))
                        .unwrap(),
                        segregation: segregation.clone(),
                        contents: TankContents::plain(cut.stream(draw).clone()),
                    }],
                )
                .map_err(DispatchError::Tank)?;
            movements.push(receipt);
        }
        let material_apportionments: Vec<_> = withdrawal
            .material_receipts
            .iter()
            .chain(&cut.receipts)
            .map(ApportionmentReceipt::digest)
            .collect();
        let origin_apportionments: Vec<_> = withdrawal
            .origin_receipts
            .iter()
            .map(ApportionmentReceipt::digest)
            .collect();
        let allocations: Vec<_> = material_apportionments
            .iter()
            .chain(&origin_apportionments)
            .copied()
            .collect();
        let boundary = boundary(
            &self.farm,
            &candidate,
            &self.ids,
            self.layout,
            self.weights,
            at,
            &[],
            &movements,
            &allocations,
        )?;
        let rundowns: Vec<_> = movements[1..].iter().map(MovementReceipt::digest).collect();
        let mut bytes = Encoder::new();
        bytes.field(&self.cut_identity.encode());
        bytes.field(closure.digest.as_bytes());
        bytes.field(feed.digest().as_bytes());
        bytes.field(feed_origins.digest().as_bytes());
        bytes.field(withdrawal_digest.as_bytes());
        bytes.field(boundary.digest.as_bytes());
        for product in &cut.streams {
            bytes.field(product.digest().as_bytes());
        }
        for group in [&rundowns, &material_apportionments, &origin_apportionments] {
            bytes.field(&(group.len() as u64).to_le_bytes());
            for digest in group {
                bytes.field(digest.as_bytes());
            }
        }
        let receipt = DispatchReceipt {
            at,
            feed,
            feed_origins,
            products: cut.streams,
            withdrawal: withdrawal_digest,
            rundowns,
            material_apportionments,
            origin_apportionments,
            closure,
            digest: Digest32::of(
                "forl.tank-dispatch.process-interval.v1",
                &bytes.into_bytes(),
            ),
        };
        self.farm = candidate;
        self.movements.extend(movements);
        self.boundaries.push(boundary);
        self.dispatches.push(receipt);
        Ok(())
    }
}

pub fn run<'a>(
    layout: &'a ComponentLayout,
    weights: &'a AtomicWeights,
    control: Controls,
) -> Result<DispatchScenario<'a>, DispatchError> {
    let mut scenario = DispatchScenario::load(layout, weights, control, false)?;
    let half = DrawFraction::new(1, 1).map_err(DispatchError::Tank)?;
    scenario.transfer_to_charge(SimTimeNs(HOUR_NS), half)?;
    scenario.charge(SimTimeNs(2 * HOUR_NS), half)?;
    scenario.charge(SimTimeNs(3 * HOUR_NS), half)?;
    scenario.transfer_to_charge(SimTimeNs(4 * HOUR_NS), half)?;
    scenario.charge(
        SimTimeNs(5 * HOUR_NS),
        DrawFraction::new(2, 1).map_err(DispatchError::Tank)?,
    )?;
    Ok(scenario)
}

fn hex(digest: Digest32) -> String {
    digest
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn mg(fg: u128) -> String {
    format!("{}.{:012}", fg / FG_PER_MG, fg % FG_PER_MG)
}

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 2 {
        return Err("usage: tank_dispatch [naphtha-capacity-mg] [sour-water-capacity-mg]".into());
    }
    let mut control = Controls::default();
    if let Some(value) = args.first() {
        control.naphtha_capacity_mg = value.parse().map_err(|e| format!("naphtha mg: {e}"))?;
    }
    if let Some(value) = args.get(1) {
        control.sour_water_capacity_mg =
            value.parse().map_err(|e| format!("sour-water mg: {e}"))?;
    }
    eprintln!(
        "lane=synthetic gate_eligible=false scope=material-only; supplied cut recoveries; custody_grade=none {}",
        forl_types::NoAuthorityFlags::new()
    );
    let (layout, weights) = context();
    let scenario = run(&layout, &weights, control).map_err(|error| match error.refusal_code() {
        Some(code) => format!("FORL-REF-{code:03}: {error:?}"),
        None => format!("{error:?}"),
    })?;
    for (index, dispatch) in scenario.dispatches.iter().enumerate() {
        println!(
            "interval={} at_ns={} feed_mass_mg={} feed_inventory={} process_receipt={}",
            index + 1,
            dispatch.at.0,
            mg(u128::try_from(dispatch.closure.material.feed_mass_fg).unwrap()),
            hex(dispatch.feed.digest()),
            hex(dispatch.digest)
        );
    }
    for id in scenario.ids.all() {
        let tank = scenario.farm.tank(id).unwrap();
        println!(
            "tank={} mass_mg={} quality_generation={} inventory={} origin_vector={}",
            id.as_str(),
            mg(tank.mass_fg()),
            tank.generation(),
            hex(tank.inventory().digest()),
            tank.origins()
                .map(|o| hex(o.digest()))
                .unwrap_or_else(|| "none".into())
        );
    }
    for receipt in &scenario.boundaries {
        println!(
            "at_ns={} boundary_receipt={}",
            receipt.at.0,
            hex(receipt.digest)
        );
    }
    println!(
        "movement_count={} final_farm={}",
        scenario.movements.len(),
        hex(scenario.farm.digest())
    );
    Ok(())
}
