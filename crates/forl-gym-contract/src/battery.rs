//! The `BatteryManifest` and its identity keys (FE-05; §34.5, §37.6, INV-GYM-07).
//!
//! `DesignId` hashes the manifest's canonical bytes with every commitment removed; `BatteryId` hashes the design digest
//! with the seed-block, truth and baseline-results commitments. Streams key on the design, never the battery (DR-I-K2):
//! [`BlockKey::derive`] takes a `DesignId` and nothing else. The identity order is fixed by the signatures:
//! `block_key` → seeds → seed-block commitment → cached casts → baseline-results commitment → `BatteryId`.
//!
//! The plan has no `BatteryManifest` sketch; its contents are stated piecemeal (§34.5, §35.5, §37.6, §37.8, §10.4,
//! §24.9, §60.3). The manifest here carries the identity-bearing items INV-GYM-07 names (prices, mark policy, casts,
//! emulator pin, scenario), the `StudyDecl` by digest (which holds the primary utility, the secondary task and the
//! compute entitlement), the seats, the fixed slots, the decision-service model, and the reserved IW-27 `HorizonLaw`,
//! IW-06 `AttributionDecl` and A08 `CoordinationProtocol` slots.

use crate::canon::{Canon, digest_ref, nested, record, token, variant};
use crate::gym::{
    CoordinationProtocol, DecisionServiceModel, FixedSlot, LatencyLaw, MAX_DELTA_BYTES, SeatSpec,
};
use forl_qty::Rational;
use forl_types::{DesignId, Digest32, Encoder, SimDurationNs, WorldIndex};

/// The manifest grammar version. Reserved slots are part of it from M1, so filling them later never changes it.
pub const MANIFEST_GRAMMAR: u32 = 1;

token!(
    /// A seed block (§40.2 sketches it beside forl-arena's seal custody; §34.5's stream key uses it here).
    SeedBlockId,
    /// An IW-06 attribution column a battery declares it reports (the assembled columns are forl-arena's).
    AttributionColumnId,
);

record!(
    /// §34.5: which stream of draws. forl-runtime's `SeedTree::stream` takes its canonical bytes. It has the design and
    /// never the battery, whose commitments hash the seeds (DR-I-K2), so fresh seed blocks keep the keys of the old ones.
    pub struct StreamKey {
        pub index: WorldIndex,
        pub block: SeedBlockId,
        pub season: u32,
    }
);

digest_ref!(
    /// The battery's KPI price list.
    PriceListRef,
    MarkPolicyRef,
    CastRef,
    EmulatorPin,
    ScenarioRef,
    /// The battery's `StudyDecl` (§38.2): primary utility, secondary task, compute entitlement.
    StudyDeclRef,
);

/// §37.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizonEstimator {
    /// Default: Σ_{t<c} γ^t·r_t, run to `censor_at`.
    SurvivalWeighted,
    /// One sealed H per season; BD-165's fixture cross-check.
    DrawnH,
}

impl Canon for HorizonEstimator {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

/// §37.6 (IW-27). `gamma` is the per-period discount FACTOR, never the rate (FE-32).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HorizonLaw {
    Fixed {
        h: SimDurationNs,
    },
    Geometric {
        gamma: Rational,
        period: SimDurationNs,
        censor_at: u32,
        estimator: HorizonEstimator,
    },
}

impl HorizonLaw {
    /// A geometric horizon; `gamma` must lie strictly between 0 and 1 (a factor).
    pub fn geometric(
        gamma: Rational,
        period: SimDurationNs,
        censor_at: u32,
        estimator: HorizonEstimator,
    ) -> Result<Self, ManifestError> {
        let law = Self::Geometric {
            gamma,
            period,
            censor_at,
            estimator,
        };
        law.check()?;
        Ok(law)
    }

    fn check(&self) -> Result<(), ManifestError> {
        match self {
            HorizonLaw::Fixed { h } if h.0 <= 0 => Err(ManifestError::HorizonNotPositive),
            HorizonLaw::Geometric { gamma, period, .. } => {
                let one = Rational::from_int(1);
                let below_one = gamma.checked_sub(one).is_ok_and(|d| d.num() < 0);
                if gamma.num() <= 0 || !below_one {
                    Err(ManifestError::GammaNotFactor)
                } else if period.0 <= 0 {
                    Err(ManifestError::HorizonNotPositive)
                } else {
                    Ok(())
                }
            }
            HorizonLaw::Fixed { .. } => Ok(()),
        }
    }
}

impl Canon for HorizonLaw {
    fn canon(&self, e: &mut Encoder) {
        match self {
            HorizonLaw::Fixed { h } => variant(e, "Fixed", |i| h.canon(i)),
            HorizonLaw::Geometric {
                gamma,
                period,
                censor_at,
                estimator,
            } => variant(e, "Geometric", |i| {
                gamma.canon(i);
                period.canon(i);
                censor_at.canon(i);
                estimator.canon(i);
            }),
        }
    }
}

record! {
    /// IW-06, declaration only: which attribution columns the battery reports. They are never ranked and never
    /// subtracted from the primary utility; no `AttributionColumns` type is defined in this crate.
    pub struct AttributionDecl {
        pub columns: Vec<AttributionColumnId>,
    }
}

record! {
    /// The commitments that enter `BatteryId` and never `DesignId`.
    pub struct Commitments {
        pub seed_blocks: Vec<(SeedBlockId, Digest32)>,
        pub truth: Digest32,
        pub baseline_results: Digest32,
    }
}

/// A battery's pre-execution manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryManifest {
    pub grammar: u32,
    pub prices: PriceListRef,
    pub mark_policy: MarkPolicyRef,
    pub casts: Vec<CastRef>,
    pub emulator_pin: EmulatorPin,
    pub scenario: ScenarioRef,
    pub study: StudyDeclRef,
    pub seats: Vec<SeatSpec>,
    pub fixed_slots: Vec<FixedSlot>,
    /// Mandatory; `None` is representable only so the M1 grammar can refuse an omission (X2 finding 228).
    pub decision_service: Option<DecisionServiceModel>,
    pub horizon: Option<HorizonLaw>,
    pub attribution: AttributionDecl,
    pub coordination: CoordinationProtocol,
    pub commitments: Commitments,
}

/// Why a manifest fails the M1 grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestError {
    GammaNotFactor,
    HorizonNotPositive,
    DecisionServiceMissing,
    LatencyNotZeroAtM1,
    WakeCapZero,
    DeltaCapOver4k,
    GrammarUnknown,
}

impl BatteryManifest {
    /// The canonical bytes `DesignId` hashes: every field but the commitments, in declaration order. An empty
    /// coordination slot is not written.
    pub fn design_bytes(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            i.field(b"BatteryManifest");
            let mut put = |name: &str, value: &dyn Canon| {
                i.field(name.as_bytes());
                value.canon(i);
            };
            put("grammar", &self.grammar);
            put("prices", &self.prices);
            put("mark_policy", &self.mark_policy);
            put("casts", &self.casts);
            put("emulator_pin", &self.emulator_pin);
            put("scenario", &self.scenario);
            put("study", &self.study);
            put("seats", &self.seats);
            put("fixed_slots", &self.fixed_slots);
            put("decision_service", &self.decision_service);
            put("horizon", &self.horizon);
            put("attribution", &self.attribution);
            if let Some(protocol) = &self.coordination.protocol {
                put("coordination", protocol);
            }
        });
        e.into_bytes()
    }

    pub fn design_digest(&self) -> Digest32 {
        Digest32::of("forl.gym.design.v1", &self.design_bytes())
    }

    /// `DesignId` (forl-types' token, X2 finding 229) carries the design digest as `b3:<hex>`.
    pub fn design_id(&self) -> DesignId {
        design_id_of(self.design_digest())
    }

    pub fn battery_id(&self) -> BatteryId {
        BatteryId::derive(&self.design_id(), &self.commitments)
    }

    /// The M1 grammar: a known grammar version, an explicit `L ≡ 0` decision service, a geometric horizon's γ a factor,
    /// each seat's wake cap at least 1 and its delta cap at most 4 kB.
    pub fn validate_m1(&self) -> Result<(), ManifestError> {
        if self.grammar != MANIFEST_GRAMMAR {
            return Err(ManifestError::GrammarUnknown);
        }
        match &self.decision_service {
            None => return Err(ManifestError::DecisionServiceMissing),
            Some(model) if model.latency != LatencyLaw::Zero => {
                return Err(ManifestError::LatencyNotZeroAtM1);
            }
            Some(_) => {}
        }
        if let Some(law) = &self.horizon {
            law.check()?;
        }
        for seat in &self.seats {
            if seat.wake.max_moves_per_wake == 0 {
                return Err(ManifestError::WakeCapZero);
            }
            if seat.wake.max_delta_bytes > MAX_DELTA_BYTES {
                return Err(ManifestError::DeltaCapOver4k);
            }
        }
        Ok(())
    }
}

fn design_id_of(digest: Digest32) -> DesignId {
    DesignId::parse(&format!("b3:{digest}")).expect("b3:<hex> is a registry token")
}

/// `H(DesignId ‖ seed-block commitments ‖ truth commitment ‖ baseline-results commitment)` (FE-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BatteryId(pub Digest32);

impl BatteryId {
    pub fn derive(design: &DesignId, commitments: &Commitments) -> Self {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            design.canon(i);
            commitments.canon(i);
        });
        Self(Digest32::of("forl.gym.battery.v1", &e.into_bytes()))
    }
}

/// A seed block's key, from the design alone (DR-I-K2, DR-X3-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockKey(pub Digest32);

impl BlockKey {
    /// The only constructor: a `DesignId` and a block. There is no path from a `BatteryId` to a block key.
    ///
    /// ```compile_fail
    /// use forl_gym_contract::{BatteryId, BlockKey, SeedBlockId};
    /// fn planted(id: &BatteryId, block: &SeedBlockId) -> BlockKey {
    ///     BlockKey::derive(id, block) // a BatteryId is not a DesignId
    /// }
    /// ```
    pub fn derive(design: &DesignId, block: &SeedBlockId) -> Self {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            design.canon(i);
            block.canon(i);
        });
        Self(Digest32::of("forl.gym.block_key.v1", &e.into_bytes()))
    }
}

/// The commitment to one block's seeds; the seeds themselves are drawn by the server from the block key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedBlockCommitment(pub Digest32);

impl SeedBlockCommitment {
    pub fn commit(key: &BlockKey, seeds: &[u8]) -> Self {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            key.0.canon(i);
            i.field(seeds);
        });
        Self(Digest32::of("forl.gym.seed_block.v1", &e.into_bytes()))
    }
}

/// The cached reference-cast runs over the committed seed blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastCache(pub Digest32);

impl CastCache {
    pub fn commit(blocks: &[SeedBlockCommitment], cast_runs: &[u8]) -> Self {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            blocks.iter().map(|b| b.0).collect::<Vec<_>>().canon(i);
            i.field(cast_runs);
        });
        Self(Digest32::of("forl.gym.cast_cache.v1", &e.into_bytes()))
    }
}

/// The baseline-results commitment, over the cached cast runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaselineResultsCommitment(pub Digest32);

impl BaselineResultsCommitment {
    pub fn commit(cache: &CastCache, results: &[u8]) -> Self {
        let mut e = Encoder::new();
        nested(&mut e, |i| {
            cache.0.canon(i);
            i.field(results);
        });
        Self(Digest32::of(
            "forl.gym.baseline_results.v1",
            &e.into_bytes(),
        ))
    }
}
