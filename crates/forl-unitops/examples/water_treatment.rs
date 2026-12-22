//! Synthetic desalter -> wastewater <- sour-water-stripper material train.
//!
//! Four actual feeds supply crude, wash water, sour water and stripping steam.
//! Desalter brine and stripped sour water are the actual treatment inlets.
//! Desalted crude, wet SWS overhead and all three treatment products form the
//! complete external boundary. Independent molecular/material audits are bound
//! to each stage's characterization and apportionment receipts, and the final
//! treatment receipt also binds both upstream receipt digests.
//!
//! This example makes no energy, biological destruction or permit-compliance
//! claim. All constants and recoveries are supplied synthetic development data.
//!
//! numbers: invented

#[path = "water_treatment/material.rs"]
mod material;

use forl_balance::ApportionmentReceipt;
use forl_balance::closure::StepMaterials;
use forl_balance::molecular_balance::{
    MolecularAuditError, MolecularClosure, MolecularModel, audit_molecular_step,
};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{Digest32, Encoder, SimTimeNs, UnitCardId, UnitCardRef, UnitId};
use forl_unitops::desalter::{DesalterError, DesalterProducts};
use forl_unitops::sws::{SwsError, SwsProducts};
use forl_unitops::wastewater::{WastewaterError, WastewaterProducts};
#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use material::{BENZENE, H2S, NH3, OIL, WATER};

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    /// Maximum removal before the supplied actual-wash response; in [0, 99].
    pub desalter_salt_limit_percent: u32,
    pub stripping_steam_umol: i64,
    /// Total actual mixed wastewater mass admitted over one accounting interval.
    pub wastewater_capacity_mg: u64,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            desalter_salt_limit_percent: 90,
            stripping_steam_umol: 5_000_000,
            wastewater_capacity_mg: 500_000,
        }
    }
}

#[derive(Debug)]
pub enum TrainError {
    InvalidControls,
    Inventory(InventoryError),
    Desalter(DesalterError),
    Sws(SwsError),
    Wastewater(WastewaterError),
    Audit(MolecularAuditError),
}

impl TrainError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidControls => Some(110),
            Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Inventory(_) => None,
            Self::Desalter(error) => error.refusal_code(),
            Self::Sws(error) => error.refusal_code(),
            Self::Wastewater(error) => error.refusal_code(),
            Self::Audit(error) => error.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub struct MaterialStageReceipt {
    pub card: UnitCardRef,
    pub inputs: Vec<Digest32>,
    pub outputs: Vec<Digest32>,
    pub upstream: Vec<Digest32>,
    pub apportionments: Vec<Digest32>,
    pub closure: MolecularClosure,
    pub digest: Digest32,
}

pub struct TreatmentTrain {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    /// Crude, wash water, sour water and steam, in that order.
    pub feeds: [StreamInventory; 4],
    pub desalter: DesalterProducts,
    pub sws: SwsProducts,
    pub wastewater: WastewaterProducts,
    /// Desalter, SWS, wastewater, then the whole external boundary.
    pub receipts: [MaterialStageReceipt; 4],
}

impl TreatmentTrain {
    pub fn external_products(&self) -> [StreamInventory; 5] {
        [
            self.desalter.desalted_crude.clone(),
            self.sws.acid_gas.clone(),
            self.wastewater.effluent.clone(),
            self.wastewater.recovered_oil.clone(),
            self.wastewater.treatment_residue.clone(),
        ]
    }
}

#[allow(clippy::too_many_arguments)]
fn audit_stage(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    kind: &str,
    card: UnitCardRef,
    inputs: &[StreamInventory],
    outputs: &[StreamInventory],
    apportionments: &[ApportionmentReceipt],
    upstream: &[Digest32],
) -> Result<MaterialStageReceipt, TrainError> {
    let closure = audit_molecular_step(
        &UnitId::parse(&format!("water-train/{kind}-1")).unwrap(),
        SimTimeNs(0),
        &card,
        layout,
        weights,
        &StepMaterials {
            inflows: inputs,
            outflows: outputs,
            ..Default::default()
        },
        MolecularModel::Transfer,
    )
    .map_err(TrainError::Audit)?;
    let inputs: Vec<_> = inputs.iter().map(StreamInventory::digest).collect();
    let outputs: Vec<_> = outputs.iter().map(StreamInventory::digest).collect();
    let apportionments: Vec<_> = apportionments
        .iter()
        .map(ApportionmentReceipt::digest)
        .collect();
    let mut bytes = Encoder::new();
    bytes.field(&card.encode());
    bytes.field(closure.digest.as_bytes());
    for group in [&inputs[..], &outputs[..], upstream, &apportionments[..]] {
        bytes.field(&(group.len() as u64).to_le_bytes());
        for digest in group {
            bytes.field(digest.as_bytes());
        }
    }
    Ok(MaterialStageReceipt {
        card,
        inputs,
        outputs,
        upstream: upstream.to_vec(),
        apportionments,
        closure,
        digest: Digest32::of("forl.water-train.material-stage.v1", &bytes.into_bytes()),
    })
}

fn card(kind: &str, digest: Digest32) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:{kind}:l1:water-train@0.1.0")).unwrap(),
        digest,
    }
}

pub fn run(control: Controls) -> Result<TreatmentTrain, TrainError> {
    if control.desalter_salt_limit_percent > 99 || control.stripping_steam_umol < 0 {
        return Err(TrainError::InvalidControls);
    }
    let (layout, weights) = material::context();
    let feeds = material::feeds(&layout, control.stripping_steam_umol)?;
    let (desalter_card, desalter_digest) = material::desalter(&layout, control)?;
    let desalter = desalter_card
        .run(
            &layout,
            &weights,
            &feeds[0],
            &feeds[1],
            material::desalter_point(),
        )
        .map_err(TrainError::Desalter)?;
    let desalter_receipt = audit_stage(
        &layout,
        &weights,
        "DESALTER",
        card("desalter", desalter_digest),
        &feeds[..2],
        &[desalter.desalted_crude.clone(), desalter.brine.clone()],
        &desalter.receipts,
        &[],
    )?;
    let stripper = material::stripper(&layout)?;
    let sws = stripper
        .run(&layout, &feeds[2], &feeds[3])
        .map_err(TrainError::Sws)?;
    let sws_receipt = audit_stage(
        &layout,
        &weights,
        "SWS",
        card("sws", stripper.configuration_digest()),
        &feeds[2..],
        &[sws.stripped_water.clone(), sws.acid_gas.clone()],
        &sws.receipts,
        &[],
    )?;
    let treatment = material::wastewater(&layout, &weights, control)?;
    let wastewater_inputs = [desalter.brine.clone(), sws.stripped_water.clone()];
    let wastewater = treatment
        .run(&layout, &weights, &wastewater_inputs)
        .map_err(TrainError::Wastewater)?;
    let wastewater_receipt = audit_stage(
        &layout,
        &weights,
        "WWT",
        card("header", treatment.configuration_digest()),
        &wastewater_inputs,
        &[
            wastewater.effluent.clone(),
            wastewater.recovered_oil.clone(),
            wastewater.treatment_residue.clone(),
        ],
        &wastewater.receipts,
        &[desalter_receipt.digest, sws_receipt.digest],
    )?;
    let stage_roots = [
        desalter_receipt.digest,
        sws_receipt.digest,
        wastewater_receipt.digest,
    ];
    let mut bytes = Encoder::new();
    for digest in stage_roots {
        bytes.field(digest.as_bytes());
    }
    let boundary_card = card(
        "header",
        Digest32::of("forl.water-train.boundary-card.v1", &bytes.into_bytes()),
    );
    let boundary_receipt = audit_stage(
        &layout,
        &weights,
        "BOUNDARY",
        boundary_card,
        &feeds,
        &[
            desalter.desalted_crude.clone(),
            sws.acid_gas.clone(),
            wastewater.effluent.clone(),
            wastewater.recovered_oil.clone(),
            wastewater.treatment_residue.clone(),
        ],
        &[],
        &stage_roots,
    )?;
    Ok(TreatmentTrain {
        layout,
        weights,
        feeds,
        desalter,
        sws,
        wastewater,
        receipts: [
            desalter_receipt,
            sws_receipt,
            wastewater_receipt,
            boundary_receipt,
        ],
    })
}

pub fn nmol(stream: &StreamInventory, component: ComponentIx) -> i128 {
    match stream.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("nmol is only defined for a defined species"),
    }
}

fn hex(digest: Digest32) -> String {
    digest
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn mg(fg: u128) -> String {
    format!("{}.{:012}", fg / 1_000_000_000_000, fg % 1_000_000_000_000)
}

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 3 {
        return Err("usage: water_treatment [desalter-max-salt-removal-percent] [actual-SWS-steam-umol] [wastewater-capacity-mg]".into());
    }
    let mut control = Controls::default();
    if let Some(value) = args.first() {
        control.desalter_salt_limit_percent =
            value.parse().map_err(|e| format!("salt percentage: {e}"))?;
    }
    if let Some(value) = args.get(1) {
        control.stripping_steam_umol = value.parse().map_err(|e| format!("steam umol: {e}"))?;
    }
    if let Some(value) = args.get(2) {
        control.wastewater_capacity_mg = value.parse().map_err(|e| format!("capacity mg: {e}"))?;
    }
    eprintln!(
        "lane=synthetic gate_eligible=false scope=material-only; supplied recovery coefficients; no biological destruction or permit verdict"
    );
    let train = run(control).map_err(|error| match error.refusal_code() {
        Some(code) => format!("FORL-REF-{code:03}: {error:?}"),
        None => format!("{error:?}"),
    })?;
    let salt = |stream: &StreamInventory| {
        stream
            .traces()
            .get(&TraceAccount::SodiumChloride)
            .copied()
            .unwrap_or(0)
    };
    println!("desalter_brine_salt_nmol={}", salt(&train.desalter.brine));
    println!(
        "sws_stripped_water_ammonia_nmol={}",
        nmol(&train.sws.stripped_water, NH3)
    );
    println!(
        "wastewater_feed_mass_mg={}",
        mg(train.wastewater.report.feed_mass_fg)
    );
    for (name, stream, mass) in [
        (
            "effluent",
            &train.wastewater.effluent,
            train.wastewater.report.outlet_mass_fg[0],
        ),
        (
            "recovered_oil",
            &train.wastewater.recovered_oil,
            train.wastewater.report.outlet_mass_fg[1],
        ),
        (
            "treatment_residue",
            &train.wastewater.treatment_residue,
            train.wastewater.report.outlet_mass_fg[2],
        ),
    ] {
        println!(
            "{name}_mass_mg={} {name}_ammonia_nmol={} {name}_h2s_nmol={} {name}_salt_nmol={} {name}_inventory_digest={}",
            mg(mass),
            nmol(stream, NH3),
            nmol(stream, H2S),
            salt(stream),
            hex(stream.digest())
        );
    }
    for (name, receipt) in ["desalter", "sws", "wastewater", "boundary"]
        .into_iter()
        .zip(&train.receipts)
    {
        println!("{name}_material_receipt={}", hex(receipt.digest));
    }
    Ok(())
}
