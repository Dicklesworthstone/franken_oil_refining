//! Actual hydrogen outages carried through audited intervals into tank blending.
//!
//! Every interval's quantities are already integrated; duration never scales
//! them. Production settles into intermediate stocks even when the subsequent
//! optional product blend is refused. That refusal preserves all tank stocks.
//! Supplied sulfur limits and phase routes are synthetic physical constraints,
//! not a product certificate, an ASTM method or an authorization to release.
//!
//! numbers: invented

#[allow(
    dead_code,
    reason = "each file that includes this module uses its own part of it"
)]
#[path = "hydrogen_dispatch/material.rs"]
mod material;
#[allow(dead_code)]
#[path = "hydrogen_dispatch.rs"]
mod plant;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetSequence, FlowsheetState, SequenceStep, SequenceTotals, StepContext,
};
use forl_tankage::{
    BlendDraw, BlendError, BlendOutcome, DrawFraction, ElementMassFractionLimit,
    ElementQualityReport, ElementQualitySpec, MassEnvelope, OriginPolicy, ReceiptInput, SegClassId,
    SegregationRegistry, Tank, TankContents, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use std::collections::BTreeMap;

pub use plant::{Case, H2, H2S, N2, OIL, id, port, species_nmol};
pub const HOUR_NS: i64 = 3_600_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Interval {
    pub end: SimTimeNs,
    pub hydrogen: Case,
    pub draw_clean_stock: bool,
}

/// Normal supply, one-source loss, a complete H2 outage, then recovery with
/// an explicit corrective draw from the existing clean blendstock tank.
pub fn outage_schedule() -> Vec<Interval> {
    vec![
        Interval {
            end: SimTimeNs(HOUR_NS),
            hydrogen: Case::default(),
            draw_clean_stock: false,
        },
        Interval {
            end: SimTimeNs(2 * HOUR_NS),
            hydrogen: Case {
                backup_hydrogen_umol: 0,
                ..Case::default()
            },
            draw_clean_stock: false,
        },
        Interval {
            end: SimTimeNs(4 * HOUR_NS),
            hydrogen: Case {
                primary_hydrogen_umol: 0,
                backup_hydrogen_umol: 0,
                ..Case::default()
            },
            draw_clean_stock: false,
        },
        Interval {
            end: SimTimeNs(5 * HOUR_NS),
            hydrogen: Case::default(),
            draw_clean_stock: true,
        },
    ]
}

pub fn tank(number: u8) -> TankId {
    TankId::parse(&format!("product-campaign/TK-{number}")).unwrap()
}

pub fn class() -> SegClassId {
    SegClassId::parse("synthetic-oil").unwrap()
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
pub enum BlendDecision {
    Accepted(BlendOutcome<ApportionmentReceipt>),
    OffSpecification(ElementQualityReport),
}

impl BlendDecision {
    pub fn passed(&self) -> bool {
        matches!(self, Self::Accepted(_))
    }

    pub fn quality(&self) -> &ElementQualityReport {
        match self {
            Self::Accepted(outcome) => &outcome.quality,
            Self::OffSpecification(report) => report,
        }
    }
}

#[derive(Debug)]
pub struct CampaignStep {
    pub physical: SequenceStep,
    pub allocation: forl_unitops::hydrogen_header::HydrogenHeaderProducts,
    pub blend: BlendDecision,
    /// The attempted blend starts after the physical oil receipts have settled.
    pub before_blend: Digest32,
    pub after_blend: Digest32,
    pub tanks: BTreeMap<TankId, Tank>,
    pub digest: Digest32,
}

#[derive(Debug)]
pub struct Campaign {
    pub steps: Vec<CampaignStep>,
    pub totals: SequenceTotals,
    pub final_tanks: BTreeMap<TankId, Tank>,
    pub sequence_digest: Digest32,
    pub digest: Digest32,
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

/// Supplied clean stock is a physical opening inventory. Its carbon, hydrogen
/// and mass remain in the farm until an actual draw is accepted.
fn clean_stock(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(
        layout,
        [(
            OIL,
            MaterialAmount::Attributed {
                bulk_umol: [100_000_000, 200_000_000, 0, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap()
}

pub fn run_campaign(intervals: &[Interval], maximum_sulfur_ppm: u64) -> Result<Campaign, String> {
    if intervals.is_empty() {
        return Err("at least one physical interval is required".into());
    }
    let m = material::Materials::new();
    let empty = StreamInventory::new(&m.layout, [], []).unwrap();
    let specification = ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: maximum_sulfur_ppm,
        maximum_denominator: 1_000_000,
    }])
    .map_err(|error| format!("quality specification: {error:?}"))?;
    let mut farm = TankFarm::new(
        &m.layout,
        &m.weights,
        SegregationRegistry::new([class()], [(class(), class())]).unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 1_000_000,
            max_entries: 64,
        },
        (1..=4)
            .map(|number| TankSeed {
                spec: TankSpec {
                    id: tank(number),
                    service: if number == 4 {
                        TankService::Product
                    } else {
                        TankService::Intermediate
                    },
                    segregation: class(),
                    envelope: MassEnvelope {
                        heel_fg: 0,
                        minimum_stock_fg: 0,
                        maximum_fg: 100_000_000_000_000_000_000, // 100 kg.
                    },
                },
                contents: TankContents::plain(if number == 3 {
                    clean_stock(&m.layout)
                } else {
                    empty.clone()
                }),
            })
            .collect(),
    )
    .map_err(|error| format!("initial tanks: {error:?}"))?;
    let initial_farm = farm.digest();
    let mut sequence: Option<FlowsheetSequence> = None;
    let mut steps = Vec::with_capacity(intervals.len());
    let mut history = Encoder::new();
    history.field(initial_farm.as_bytes());
    history.field(specification.digest().as_bytes());
    for interval in intervals {
        let start = sequence
            .as_ref()
            .map_or(SimTimeNs(0), FlowsheetSequence::end);
        // Stage the sequence and both product receipts as one physical interval.
        // A tank-capacity failure must not leave a time-advanced sequence behind.
        let mut candidate_sequence = sequence.clone();
        let (physical, allocation) = plant::with_prepared_case(
            interval.hydrogen,
            true,
            |graph, layout, weights, feeds, kernels, allocation| -> Result<_, String> {
                if candidate_sequence.is_none() {
                    candidate_sequence = Some(
                        FlowsheetSequence::new(
                            graph,
                            layout,
                            weights,
                            start,
                            FlowsheetState::default(),
                            0,
                        )
                        .map_err(|error| format!("sequence admission: {error:?}"))?,
                    );
                }
                let mut meter = Meter(5);
                let step = candidate_sequence
                    .as_mut()
                    .unwrap()
                    .advance(
                        graph,
                        interval.end,
                        StepContext {
                            step: start,
                            layout,
                            weights,
                            feeds,
                            max_passes: 1,
                            meter: &mut meter,
                            energy_budget: PlantEnergyBudget {
                                max_abs_residual_j: 0,
                                max_cumulative_abs_residual_j: 0,
                            },
                        },
                        kernels,
                    )
                    .map_err(|error| format!("physical interval: {error:?}"))?;
                Ok((step, allocation))
            },
        )
        .map_err(|error| format!("hydrogen preparation: {error:?}"))??;
        let mut candidate_farm = farm.clone();
        let mut product_receipts = Vec::new();
        for (number, separator) in [(1, "SEPA"), (2, "SEPB")] {
            let actual_oil = physical.result.products[&port(separator, 0)]
                .inventory
                .clone();
            let receipt = candidate_farm
                .receive(
                    &tank(number),
                    interval.end,
                    vec![ReceiptInput {
                        id: ReferenceKind::parse(separator).unwrap(),
                        segregation: class(),
                        contents: TankContents::plain(actual_oil),
                    }],
                )
                .map_err(|error| format!("physical oil receipt: {error:?}"))?;
            product_receipts.push(receipt);
        }
        sequence = candidate_sequence;
        farm = candidate_farm;

        let before_blend = farm.digest();
        let mut draws: Vec<_> = [1, 2]
            .into_iter()
            .map(|number| BlendDraw {
                source: tank(number),
                fraction: DrawFraction::new(1, 0).unwrap(),
            })
            .collect();
        if interval.draw_clean_stock {
            draws.push(BlendDraw {
                source: tank(3),
                fraction: DrawFraction::new(1, 0).unwrap(),
            });
        }
        let blend = match farm.blend(
            &tank(4),
            interval.end,
            draws,
            &specification,
            &IntegerApportioner,
        ) {
            Ok(outcome) => BlendDecision::Accepted(outcome),
            Err(BlendError::OffSpecification(report)) => BlendDecision::OffSpecification(report),
            Err(error) => return Err(format!("physical blend: {error:?}")),
        };
        let after_blend = farm.digest();
        let mut encoded = Encoder::new();
        encoded.field(&[u8::from(interval.draw_clean_stock)]);
        encoded.field(physical.history_digest.as_bytes());
        for receipt in &product_receipts {
            encoded.field(receipt.digest().as_bytes());
        }
        encoded.field(before_blend.as_bytes());
        encoded.field(after_blend.as_bytes());
        encoded.field(blend.quality().digest().as_bytes());
        match &blend {
            BlendDecision::Accepted(outcome) => {
                encoded.field(b"accepted");
                encoded.field(outcome.receipt.digest().as_bytes());
            }
            BlendDecision::OffSpecification(_) => encoded.field(b"off-specification"),
        }
        let digest = Digest32::of(
            "forl.hydrogen-product-campaign.interval",
            &encoded.into_bytes(),
        );
        history.field(digest.as_bytes());
        steps.push(CampaignStep {
            physical,
            allocation,
            blend,
            before_blend,
            after_blend,
            tanks: farm.tanks().clone(),
            digest,
        });
    }
    let sequence = sequence.unwrap();
    history.field(sequence.digest().as_bytes());
    history.field(farm.digest().as_bytes());
    Ok(Campaign {
        steps,
        totals: sequence.totals().clone(),
        final_tanks: farm.tanks().clone(),
        sequence_digest: sequence.digest(),
        digest: Digest32::of(
            "forl.hydrogen-product-campaign.history",
            &history.into_bytes(),
        ),
    })
}

fn main() -> Result<(), String> {
    let maximum = std::env::args()
        .nth(1)
        .map_or(Ok(15_000), |s| s.parse::<u64>().map_err(|e| e.to_string()))?;
    let campaign = run_campaign(&outage_schedule(), maximum)?;
    println!("lane=synthetic gate_eligible=false");
    println!(
        "start_ns,end_ns,removed_sulfur_umol,blend_accepted,prospective_sulfur_fg,prospective_mass_fg,product_mass_fg,held_intermediate_mass_fg"
    );
    for step in &campaign.steps {
        let removed: i64 = ["HTA", "HTB"]
            .iter()
            .map(|name| {
                step.physical.result.units[&id(name)].reaction_extents[0]
                    .1
                    .0
            })
            .sum();
        let quality = &step.blend.quality().checks()[0];
        println!(
            "{},{},{},{},{},{},{},{}",
            step.physical.start.0,
            step.physical.end.0,
            removed,
            step.blend.passed(),
            quality.element_mass_fg,
            quality.total_mass_fg,
            step.tanks[&tank(4)].mass_fg(),
            step.tanks[&tank(1)].mass_fg() + step.tanks[&tank(2)].mass_fg()
        );
    }
    eprintln!(
        "intervals={} cumulative_energy_residual_j={} sequence_receipt={:?} campaign_receipt={:?}",
        campaign.steps.len(),
        campaign.totals.energy.residual_j,
        campaign.sequence_digest,
        campaign.digest
    );
    Ok(())
}
