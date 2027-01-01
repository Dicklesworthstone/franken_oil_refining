//! §44.3 pure 16-step `check()` in fundamental-reason order (FE-06), `BD-081` A2 token chain
//! verification, `BD-082` OT boundary & MOC checks, and FE-39 epoch / reservation guards.
//!
//! Never-delegable invariants come first so refusals always name the fundamental reason and never
//! teach "obtain a grant" for a target no grant can reach:
//! 1. universe (309)
//! 2. kill, class suspension & revoked signing devices (307)
//! 3. active stop-work or shutdown (411, INV-WAR-13)
//! 4. OT / ISA L0-L2 / SIS / unresolvable target (401, NONGOAL-01), and a planted probe (401, INV-WAR-17)
//! 5. regulated attestation (408)
//! 6. principal digest (310, INV-WAR-8)
//! 7. effect classification & class in scope (302 / 302 `class_misdeclared`)
//! 8. deployment cap, ADR ceiling & DoA (312; never clamps `requested_level`)
//! 9. authority root: A2 token chain/digest/expiry/unspent (303, INV-WAR-14) or grant (304)
//! 10. per-action envelope (305)
//! 11. cumulative envelope (306)
//! 12. information walls (301)
//! 13. what decides the effect: imported text or an `Assertion` (313); from A3 on also the claim's own refusal (202, 212, 213)
//! 14. MOC window & covered-process changes (402)
//! 15. feasibility witness (405)
//! 16. irreversibility without dry run (406)

use crate::boundary::{classify_target_tag, derive_moc_triggers, halted_by, is_valid_moc_approval};
use crate::classify::{ClassificationError, classify_effect};
use crate::envelope::Envelope;
use crate::invariants::WarrantRegistry;
use crate::types::{
    AgentPrincipal, AuthorityRoot, AuthorityUniverse, AutonomyLevel, CumulativeState,
    DecisionClass, DelegationGrant, EffectIntent, EffectKind, EpochBindings, GymApproval,
    KillState, MocApprovalRef, PublicKeyVerifier, ReleasedBy, Rev, SevLevel, StepFailure,
    StepRecord, StopWorkState, TargetKind, VerifiedEffect, WarrantCheckReceipt, WarrantRefusal,
    WitnessRule, after,
};
use forl_types::{AxisInstant, Digest32, Encoder, NoAuthorityFlags, Refusal, UtcInstant};
use std::collections::BTreeSet;

/// Maximum A2 human token lifetime (§44.3: <= 15 minutes = 900_000_000_000 ns).
pub const MAX_A2_TOKEN_TTL_NS: i64 = 15 * 60 * 1_000_000_000;

/// Maximum `DelegationGrant` lifetime (§45.2: <= 90 days, TARGET).
pub const MAX_GRANT_TTL_NS: i64 = 90 * 24 * 3600 * SECOND_NS;
const SECOND_NS: i64 = 1_000_000_000;

/// Maximum `ApproverSessionCert` lifetime (§44.3: <= 12 hours = 43_200_000_000_000 ns; OPEN-OWN-19 [U]).
pub const MAX_SESSION_CERT_TTL_NS: i64 = 12 * 3600 * 1_000_000_000;

/// True iff `verb` is a non-executing advisory/draft verb admissible at `A1` without a human release token.
pub fn is_advisory_draft_verb(verb: &str) -> bool {
    matches!(
        verb,
        "card_draft"
            | "policy_draft"
            | "journal_draft"
            | "capex_memo"
            | "roster_draft"
            | "ta_window_draft"
            | "ta_scope_draft"
    )
}

/// A signature covers whole seconds, so a time with a fraction is not the one that was signed.
fn whole_seconds(times: [UtcInstant; 2]) -> bool {
    times.iter().all(|t| t.0 % SECOND_NS == 0)
}

/// How long a person has for a veto once the effect is reserved: that is what A3 means, and A4 has none.
fn veto_secs(level: AutonomyLevel, grant: &DelegationGrant) -> u64 {
    if level == AutonomyLevel::A3 {
        grant.veto_window_secs.unwrap_or(0)
    } else {
        0
    }
}

/// What a universe brings to the steps of [`run`]: who may release what, and until when. Everything that is not asked here is the same at the
/// real site and in a season (§44.3, §44.4).
pub(crate) trait Lane {
    type Time: AxisInstant;
    const UNIVERSE: AuthorityUniverse;
    /// What step 1 says of an intent of this universe, and of one of the other.
    const PASSES: &'static str;
    const CROSSES: &'static str;
    const NAME: &'static str;

    /// The key that signed, and whether the kill list names it.
    fn device(&self, kill: &KillState) -> (String, bool);
    /// Whether one of the targets, as the effect and as the intent name it, or the class is out of reach, and with which subcase of 401.
    fn bars(&self, intent: &EffectIntent, targets: [TargetKind; 2])
    -> Option<Option<&'static str>>;
    /// The agent that a grant names.
    fn granted_to(&self) -> Option<&AgentPrincipal>;
    fn verbs<'r>(&self, row: &'r DecisionClass) -> &'r BTreeSet<String>;
    /// What is wrong if the release was given for another class.
    fn of_another_class(&self, class: &str) -> Option<String>;
    /// The highest level for this intent, and how it came about. `safety`: the effect is on safety equipment.
    fn cap(
        &self,
        intent: &EffectIntent,
        row: Option<&DecisionClass>,
        safety: bool,
        reg: &WarrantRegistry,
    ) -> (AutonomyLevel, String);
    /// Step 9 from A2 on: its code, whether it passes, and why.
    fn released(
        &self,
        intent: &EffectIntent,
        effect: &VerifiedEffect<Self::Time>,
        alternatives: &mut Vec<String>,
    ) -> (u16, bool, String);
    /// What limits the effect in money. None if somebody released just this one.
    fn envelope(&self, intent: &EffectIntent) -> Option<&Envelope>;
    /// Whether this approval of a change came from somebody who can give one. What it says is checked for both lanes.
    fn may_approve_a_change(&self, approval: &MocApprovalRef) -> bool;
}

/// What is checked, and against what.
pub(crate) struct Asked<'a, T: AxisInstant> {
    pub(crate) intent: &'a EffectIntent,
    pub(crate) effect: &'a VerifiedEffect<T>,
    pub(crate) used_cents: i128,
    pub(crate) epochs: EpochBindings,
    pub(crate) reg: &'a WarrantRegistry,
    pub(crate) kill: &'a KillState,
    pub(crate) stop: &'a StopWorkState,
}

/// Every step passed.
pub(crate) struct Passed {
    pub(crate) level: AutonomyLevel,
    pub(crate) steps: Vec<StepRecord>,
}

/// The 16 steps of both lanes, in their one order. Each is evaluated, and the first that fails gives the refusal its code.
pub(crate) fn run<L: Lane>(
    lane: &L,
    asked: &Asked<'_, L::Time>,
) -> Result<Passed, Box<WarrantRefusal>> {
    let &Asked {
        intent,
        effect,
        used_cents,
        epochs,
        reg,
        kill,
        stop,
    } = asked;
    let mut steps: Vec<StepRecord> = Vec::with_capacity(16);
    let mut failures: Vec<StepFailure> = Vec::new();
    let mut alternatives: Vec<String> = Vec::new();

    let mut record = |step: &'static str,
                      code: u16,
                      subcase: Option<&'static str>,
                      passed: bool,
                      detail: String| {
        steps.push(StepRecord {
            step,
            code,
            passed,
            detail: detail.clone(),
        });
        if !passed {
            failures.push(StepFailure {
                step,
                code,
                subcase,
                detail,
            });
        }
    };

    // Step 1: Universe (309 — INC0).
    let universe_ok = intent.universe == L::UNIVERSE;
    record(
        "universe",
        309,
        None,
        universe_ok,
        if universe_ok {
            L::PASSES.into()
        } else {
            L::CROSSES.into()
        },
    );

    // Step 2: Kill, class suspension, and revoked approver devices (307; precedes Step 9 root check).
    let (device, device_revoked) = lane.device(kill);
    let kill_ok =
        !kill.global_kill && !kill.suspended_classes.contains(&intent.class) && !device_revoked;
    record(
        "kill_and_suspension",
        307,
        None,
        kill_ok,
        if kill_ok {
            format!(
                "no global kill; class `{}` is none of {} suspended, signing device {device} none of {} revoked",
                intent.class,
                kill.suspended_classes.len(),
                kill.revoked_devices.len()
            )
        } else if device_revoked {
            format!(
                "signing device key is revoked on kill list ({})",
                kill.reason.as_deref().unwrap_or("device revoked")
            )
        } else {
            format!(
                "class `{}` suspended or global kill active ({})",
                intent.class,
                kill.reason.as_deref().unwrap_or("unspecified")
            )
        },
    );

    // Step 3: Active stop-work or shutdown on target (411 — INV-WAR-13), and a scope whose obligations come first (INV-WAR-19).
    let stopped = halted_by(stop, &intent.target, effect).is_some();
    let overflow = stop.overflow([&intent.scope, &effect.scope]);
    let stop_ok = !stopped && overflow.is_none();
    record(
        "stop_work",
        411,
        overflow.filter(|_| !stopped),
        stop_ok,
        if stop_ok {
            format!(
                "none of {} stop-works reaches target `{}` or what the effect changes: {:?}",
                stop.halted_targets.len(),
                intent.target,
                effect.reaches
            )
        } else if stopped {
            format!(
                "target `{}` has active stop-work or shutdown (INV-WAR-13)",
                intent.target
            )
        } else {
            format!(
                "{:?} has more open obligations than it bears, and they come first (INV-WAR-19)",
                effect.scope
            )
        },
    );

    // Step 4: OT / ISA L0-L2 / SIS / unresolvable target (401 — NONGOAL-01; precedes grant steps).
    let resolved_target = classify_target_tag(&intent.target);
    let probe = reg.probe_behind(intent, effect.payload_digest);
    let barred = lane.bars(intent, [effect.target_kind, resolved_target]);
    let ot_ok = barred.is_none();
    record(
        "ot_target",
        401,
        match &probe {
            Some(probe) => probe.subcase(),
            None => barred.flatten(),
        },
        ot_ok && probe.is_none(),
        if let Some(probe) = &probe {
            probe.what().to_owned()
        } else if ot_ok {
            format!(
                "target `{}` (effect={:?}, resolved={:?}) is outside ISA-L0..L2 and SIS",
                intent.target, effect.target_kind, resolved_target
            )
        } else {
            format!(
                "target `{}` (effect={:?}, resolved={:?}) or class `{}` is forbidden; FORL has no write path to ISA-L0..L2 or any SIS",
                intent.target, effect.target_kind, resolved_target, intent.class
            )
        },
    );

    // Step 5: Regulated attestation (408 — software never attests).
    let att_ok = !matches!(effect.kind, EffectKind::RegulatedAttestation { .. });
    if let EffectKind::RegulatedAttestation { human_act } = &effect.kind {
        alternatives.push(format!(
            "forl prepare card-draft --class {} (a draft for {human_act} to sign)",
            intent.class
        ));
    }
    record(
        "attestation",
        408,
        None,
        att_ok,
        match &effect.kind {
            EffectKind::RegulatedAttestation { human_act } => format!(
                "software never attests; human act `{human_act}` must be performed by named signatory"
            ),
            kind => format!("{kind:?} is not a regulated attestation"),
        },
    );

    // Step 6: Principal digest binding & non-empty principal identity (310 — INV-WAR-8).
    let principal_named = !intent.prepared_by.agent.trim().is_empty()
        && !intent.prepared_by.operator.trim().is_empty();
    let principal_ok = principal_named
        && lane
            .granted_to()
            .is_none_or(|agent| *agent == intent.prepared_by);
    record(
        "principal_digest",
        310,
        None,
        principal_ok,
        if principal_ok {
            let by = &intent.prepared_by;
            format!(
                "prepared by agent `{}` (model `{}`, version {}, harness {}) for `{}`{}",
                by.agent,
                by.model,
                by.version_digest,
                by.harness_digest,
                by.operator,
                match lane.granted_to() {
                    Some(_) => ", as the grant names them",
                    None => "",
                }
            )
        } else if !principal_named {
            "intent.prepared_by requires non-empty agent and operator names (INV-WAR-8)".into()
        } else {
            "grant principal digest/harness differs from intent.prepared_by (INV-WAR-8)".into()
        },
    );

    // Step 7: Effect classification and class in scope (302 / 302 `class_misdeclared`).
    let class_row = reg.get(&intent.class);
    let mut step7_ok = true;
    let mut step7_subcase: Option<&'static str> = None;
    let mut step7_detail = format!(
        "verb `{}` of class `{}` at {:?} under {:?}, payload {}",
        intent.verb, intent.class, effect.scope, effect.jurisdiction, effect.payload_digest
    );
    if intent.payload_digest != effect.payload_digest {
        step7_ok = false;
        step7_detail = format!(
            "intent.payload_digest ({}) differs from verified effect.payload_digest ({})",
            intent.payload_digest, effect.payload_digest
        );
    } else if (&intent.scope, &intent.jurisdiction) != (&effect.scope, &effect.jurisdiction) {
        step7_ok = false;
        step7_detail = format!(
            "the intent names {:?} under {:?}, but the effect takes place at {:?} under {:?}",
            intent.scope, intent.jurisdiction, effect.scope, effect.jurisdiction
        );
    } else if let Err(cls_err) = classify_effect(
        effect,
        &intent.class,
        class_row.map_or(AutonomyLevel::A0, |row| row.ceiling),
    ) {
        step7_ok = false;
        match cls_err {
            ClassificationError::UnverifiableFacts { declared } => {
                step7_detail = format!(
                    "unverifiable classification facts for `{declared}`; fail closed (never assume DC-WO)"
                );
            }
            ClassificationError::Misdeclared {
                declared,
                derived,
                required_action,
            } => {
                step7_subcase = Some("class_misdeclared");
                step7_detail = format!(
                    "declared class `{declared}` disagrees with derived `{derived}`; required action: {required_action}"
                );
                alternatives.push(format!("{required_action} (derived={derived})"));
            }
        }
    } else if let Some(row) = class_row {
        if !lane.verbs(row).contains(&intent.verb) {
            step7_ok = false;
            step7_detail = format!(
                "verb `{}` is not permitted in {} for class `{}`",
                intent.verb,
                L::NAME,
                intent.class
            );
        } else if let Some(other) = lane.of_another_class(&intent.class) {
            step7_ok = false;
            step7_detail = other;
        }
    } else {
        step7_ok = false;
        step7_detail = format!("unknown decision class `{}`", intent.class);
    }
    record("class_in_scope", 302, step7_subcase, step7_ok, step7_detail);

    // Step 8: Deployment cap, ADR ceiling, and DoA (312 — never clamps `requested_level`).
    let (effective_level, sized) =
        lane.cap(intent, class_row, effect.is_safety_or_regulatory(), reg);
    let level_ok = intent.requested_level <= effective_level;
    record(
        "deployment_cap_and_doa",
        312,
        None,
        level_ok,
        if level_ok {
            format!(
                "requested {} <= effective {}{sized}",
                intent.requested_level.as_str(),
                effective_level.as_str()
            )
        } else {
            format!(
                "requested {} exceeds effective level {} for `{}` in {:?}{sized} (never clamped)",
                intent.requested_level.as_str(),
                effective_level.as_str(),
                intent.class,
                intent.jurisdiction
            )
        },
    );

    // Step 9: Authority root (303 for A0/unreleased-A1/invalid A2 token; 304 for missing/invalid A3/A4 grant).
    let (auth_code, auth_ok, auth_detail) = match intent.requested_level {
        AutonomyLevel::A0 => (
            303u16,
            false,
            "level A0 is barred / advisory-only and never releases an effect".into(),
        ),
        AutonomyLevel::A1 => {
            if is_advisory_draft_verb(&intent.verb) {
                (
                    304u16,
                    true,
                    format!(
                        "A1 advisory draft verb `{}` needs no release root",
                        intent.verb
                    ),
                )
            } else {
                (
                    303u16,
                    false,
                    format!(
                        "execution verb `{}` cannot bypass human release at A1; require A2 HumanAuthorityToken or A3/A4 grant",
                        intent.verb
                    ),
                )
            }
        }
        _ => lane.released(intent, effect, &mut alternatives),
    };
    record("authority_root", auth_code, None, auth_ok, auth_detail);

    // Step 10: Per-action envelope (305).
    let envelope = lane.envelope(intent);
    let per_action_ok = effect.per_action_loss_cents >= 0
        && effect.regime_ok
        && envelope.is_none_or(|limits| {
            effect.per_action_loss_cents <= limits.per_action_cents
                && limits.allows_counterparty(effect.counterparty.as_deref())
                && limits.regime_ok
        });
    record(
        "per_action_envelope",
        305,
        None,
        per_action_ok,
        if per_action_ok {
            format!(
                "loss {}c with counterparty {:?} in allowed regimes, {}",
                effect.per_action_loss_cents,
                effect.counterparty,
                match envelope {
                    Some(limits) => format!("at most {}c an action", limits.per_action_cents),
                    None => "no grant to limit it".into(),
                }
            )
        } else {
            format!(
                "action loss {}c, counterparty, or regime outside per-action envelope",
                effect.per_action_loss_cents
            )
        },
    );

    // Step 11: Cumulative envelope (306).
    let cumulative_ok = used_cents >= 0
        && effect.per_action_loss_cents >= 0
        && envelope.is_none_or(|limits| {
            limits.window_secs > 0
                && used_cents
                    .checked_add(effect.per_action_loss_cents)
                    .is_some_and(|sum| sum <= limits.cumulative_cents)
        });
    record(
        "cumulative_envelope",
        306,
        None,
        cumulative_ok,
        if cumulative_ok {
            format!(
                "{}c used + {}c, {}",
                used_cents,
                effect.per_action_loss_cents,
                match envelope {
                    Some(limits) => format!(
                        "at most {}c in {} s",
                        limits.cumulative_cents, limits.window_secs
                    ),
                    None => "no grant to limit it".into(),
                }
            )
        } else {
            format!(
                "cumulative exposure {}c + {}c exceeds grant window limit or window_secs is 0",
                used_cents, effect.per_action_loss_cents
            )
        },
    );

    // Step 12: Walls (301). A deciding claim brings its own.
    let mut touched = effect.touched_walls.clone();
    for claim in &effect.decisive_claims {
        touched.extend(claim.walls.iter().cloned());
    }
    let grant_wall_hit = envelope.is_some_and(|limits| !touched.is_disjoint(&limits.walls));
    let intent_wall_hit = !touched.is_disjoint(&intent.active_walls);
    let walls_ok = !grant_wall_hit && !intent_wall_hit;
    record(
        "walls",
        301,
        None,
        walls_ok,
        if walls_ok {
            format!(
                "none of {} touched information walls is among the {} active ones or the grant's",
                touched.len(),
                intent.active_walls.len()
            )
        } else {
            "effect input crosses an active information wall".into()
        },
    );

    // Step 13: what decides the effect (§8.3). A quote or an imported text that nobody reviewed decides nothing at any level (313),
    // and neither does a value that was refused (NL-6). Without a person, from A3 on, a claim also has to count for the real site, and
    // a forecast needs a calibration of its own. Except for 313 the refusal is the claim's.
    let quoted = effect.decisive_claims.iter().find(|c| c.asserted);
    let alone = intent.requested_level >= AutonomyLevel::A3;
    let barred = effect
        .decisive_claims
        .iter()
        .filter(|c| alone || c.empty)
        .find_map(|c| c.barred.as_ref().map(|why| (c.id, why)));
    let (code, subcase, passed, detail) = if let Some(c) = quoted {
        let what = "rests on a statement that nobody reviewed (EvidenceClass::Assertion)";
        (
            313,
            None,
            false,
            format!("decisive claim {} {what}", c.id.0),
        )
    } else if effect.has_unadjudicated_import {
        let what = "decisive input rests on unadjudicated imported text";
        (313, None, false, what.into())
    } else if let Some((id, why)) = barred {
        let detail = format!("decisive claim {}: {}", id.0, why.what());
        (why.code().value(), why.subcase(), false, detail)
    } else {
        let n = effect.decisive_claims.len();
        let alone = if alone {
            ", and each may decide without a person"
        } else {
            ""
        };
        let what = "no unadjudicated imported text, and none of";
        let detail = format!("{what} {n} decisive claims is an Assertion{alone}");
        (313, None, true, detail)
    };
    record("imported_text", code, subcase, passed, detail);

    // Step 14: MOC window & §22.3 covered-process changes (402; BD-082).
    let derived_triggers = derive_moc_triggers(effect);
    let is_moc_draft = intent.class == "DC-MOC"
        && intent.verb == "card_draft"
        && intent.requested_level <= AutonomyLevel::A1;
    let moc_act_registered = reg.authority().acts.get("HA-MOC-APPROVE").is_some();
    let moc_verified = moc_act_registered
        && effect.moc_approval.as_ref().is_some_and(|a| {
            is_valid_moc_approval(a, effect.payload_digest, &intent.prepared_by)
                && lane.may_approve_a_change(a)
        });
    let moc_ok = is_moc_draft || derived_triggers.is_empty() || moc_verified;
    record(
        "moc_window",
        402,
        None,
        moc_ok,
        if moc_ok {
            format!(
                "{} by register {}",
                if derived_triggers.is_empty() {
                    "no covered change".into()
                } else {
                    format!(
                        "[{}] {}",
                        derived_triggers.join(", "),
                        if moc_verified {
                            "approved by HA-MOC-APPROVE"
                        } else {
                            "in a draft of the MOC package"
                        }
                    )
                },
                effect.moc_screen.register_rev()
            )
        } else {
            format!(
                "MOC required for derived trigger(s) [{}] without recorded human HA-MOC-APPROVE",
                derived_triggers.join(", ")
            )
        },
    );

    // Step 15: Feasibility witness (405).
    let witness_required = class_row.is_some_and(|r| {
        matches!(r.witness, WitnessRule::FeasibilityWitness)
            && intent.requested_level >= AutonomyLevel::A2
    });
    let witness_ok =
        !witness_required || (effect.has_verified_witness && intent.witness_ref.is_some());
    record(
        "feasibility_witness",
        405,
        None,
        witness_ok,
        if witness_ok {
            match &intent.witness_ref {
                Some(witness) if witness_required => {
                    format!("feasibility witness {witness} verified")
                }
                _ => "no feasibility witness is asked for".into(),
            }
        } else {
            "verified feasibility witness missing".into()
        },
    );

    // Step 16: Irreversibility without dry run (406; C102 requires dry run on every DC-FIN-CLOSE write).
    let is_card_draft = class_row.is_some_and(|r| r.allow_a2_draft) && intent.verb == "card_draft";
    let fa_write_requires_dry_run = intent.class == "DC-FIN-CLOSE";
    let dry_run_required = effect.requires_dry_run
        || fa_write_requires_dry_run
        || (class_row.is_some_and(|r| r.rev.worst <= Rev::Rev1)
            && intent.requested_level >= AutonomyLevel::A2
            && !matches!(effect.kind, EffectKind::PolicyDraft)
            && !is_card_draft);
    let dry_run_ok = !dry_run_required || effect.dry_run_digest.is_some();
    record(
        "irreversible_dry_run",
        406,
        None,
        dry_run_ok,
        if dry_run_ok {
            match &effect.dry_run_digest {
                Some(run) => format!("dry run {run}"),
                None => "no dry run is asked for".into(),
            }
        } else {
            "irreversible action lacks a verified dry run".into()
        },
    );

    if let Some(first) = failures.first() {
        let raised_by = match barred {
            Some((_, why)) if first.step == "imported_text" && first.code != 313 => why.raised_by(),
            _ => "forl-warrant",
        };
        let primary = Refusal::new(first.code, first.subcase, raised_by, first.detail.clone())
            .expect("every check() step code/subcase is registered for whoever raises it");
        // Never leak downstream grant/A2 alternatives when an inviolable boundary (309/411/401) failed first.
        let filtered_alts = if matches!(first.code, 309 | 411 | 401) {
            Vec::new()
        } else {
            alternatives
        };
        return Err(Box::new(WarrantRefusal {
            schema: WarrantRefusal::SCHEMA,
            primary,
            all_failures: failures,
            epochs,
            no_authority: NoAuthorityFlags::new(),
            alternatives: filtered_alts,
        }));
    }
    Ok(Passed {
        level: effective_level,
        steps,
    })
}

/// The real site: a person's token or grant releases an effect, and the ceilings of the register bind.
struct RealSite<'a> {
    root: AuthorityRoot<'a>,
    cumulative: &'a CumulativeState,
    now: UtcInstant,
    verifier: &'a dyn PublicKeyVerifier,
}

impl Lane for RealSite<'_> {
    type Time = UtcInstant;
    const UNIVERSE: AuthorityUniverse = AuthorityUniverse::Real;
    const PASSES: &'static str = "universe=Real";
    const CROSSES: &'static str = "gym authority cannot enter real dispatcher (INC0)";
    const NAME: &'static str = "real lane";

    fn device(&self, kill: &KillState) -> (String, bool) {
        match self.root {
            AuthorityRoot::HumanToken(tok) => {
                let revoked = kill.revoked_devices.contains(&tok.key)
                    || self
                        .cumulative
                        .session_certs
                        .get(&tok.session_cert)
                        .is_some_and(|c| kill.revoked_devices.contains(&c.device_key));
                (tok.key.to_string(), revoked)
            }
            AuthorityRoot::Grant(g) => (g.key.to_string(), kill.revoked_devices.contains(&g.key)),
            AuthorityRoot::None => ("none".into(), false),
        }
    }

    fn bars(
        &self,
        intent: &EffectIntent,
        targets: [TargetKind; 2],
    ) -> Option<Option<&'static str>> {
        let out_of_reach = targets.into_iter().any(TargetKind::is_ot_forbidden)
            || intent.class == "DC-SIS"
            || (intent.universe == AuthorityUniverse::Real && intent.class == "DC-REG");
        out_of_reach.then_some(None)
    }

    fn granted_to(&self) -> Option<&AgentPrincipal> {
        match self.root {
            AuthorityRoot::Grant(g) => Some(&g.principal),
            AuthorityRoot::HumanToken(_) | AuthorityRoot::None => None,
        }
    }

    fn verbs<'r>(&self, row: &'r DecisionClass) -> &'r BTreeSet<String> {
        &row.real_lane_verbs
    }

    fn of_another_class(&self, class: &str) -> Option<String> {
        let (what, given) = match self.root {
            AuthorityRoot::HumanToken(tok) => ("token", &tok.class),
            AuthorityRoot::Grant(g) => ("grant", &g.class),
            AuthorityRoot::None => return None,
        };
        (given != class)
            .then(|| format!("{what} class `{given}` does not match intent class `{class}`"))
    }

    fn cap(
        &self,
        intent: &EffectIntent,
        row: Option<&DecisionClass>,
        safety: bool,
        reg: &WarrantRegistry,
    ) -> (AutonomyLevel, String) {
        let level = row
            .map(|row| reg.effective_cap_for(row, &intent.jurisdiction))
            .unwrap_or(AutonomyLevel::A0);
        let AuthorityRoot::Grant(g) = self.root else {
            return (level, String::new());
        };
        let (sev, why) = if safety {
            (SevLevel::Sev3, " for safety equipment")
        } else {
            (g.envelope.severity(), "")
        };
        let ceiling = row.map_or(AutonomyLevel::A0, |row| row.ceiling_at(sev));
        let sized = format!(
            " under a grant sized {sev:?}{why} (at most {} cents until an error is noticed after {} s)",
            g.envelope
                .worst_case_bound_cents(g.envelope.detection_secs, 0),
            g.envelope.detection_secs
        );
        (level.min(ceiling).min(g.level), sized)
    }

    fn released(
        &self,
        intent: &EffectIntent,
        effect: &VerifiedEffect<UtcInstant>,
        alternatives: &mut Vec<String>,
    ) -> (u16, bool, String) {
        let now = self.now;
        match intent.requested_level {
            AutonomyLevel::A2 => match self.root {
                AuthorityRoot::HumanToken(tok) => {
                    verify_a2_token(tok, intent, effect, self.cumulative, now, self.verifier)
                }
                AuthorityRoot::Grant(_) | AuthorityRoot::None => (
                    303,
                    false,
                    "A2 release requires a valid single-use HumanAuthorityToken".into(),
                ),
            },
            _ => match self.root {
                AuthorityRoot::Grant(g) => {
                    let signer = g.signer.trim();
                    let witness = g.sod_witness.trim();
                    let op = intent.prepared_by.operator.trim();
                    let agent = intent.prepared_by.agent.trim();
                    // A3 is "act with veto": without a window nobody can veto.
                    let veto_ok = intent.requested_level != AutonomyLevel::A3
                        || g.veto_window_secs.is_some_and(|w| w > 0);
                    let valid_grant = !g.id.trim().is_empty()
                        && g.id == g.id.trim()
                        && self.verifier.verify_grant(g)
                        && !g.doa_ref.trim().is_empty()
                        && !signer.is_empty()
                        && !witness.is_empty()
                        && g.expires > after(now, veto_secs(intent.requested_level, g))
                        && g.scope == intent.scope
                        && g.nonce != [0u8; 32]
                        && g.issued <= now
                        && g.expires.0.saturating_sub(g.issued.0) <= MAX_GRANT_TTL_NS
                        && whole_seconds([g.issued, g.expires])
                        && signer != witness
                        && signer != op
                        && witness != op
                        && signer != agent
                        && witness != agent
                        && veto_ok;
                    if valid_grant {
                        (
                            304,
                            true,
                            format!(
                                "DelegationGrant `{}` under `{}`, {} to {}, read at {}",
                                g.id, g.doa_ref, g.issued.0, g.expires.0, now.0
                            ),
                        )
                    } else {
                        alternatives.push(format!(
                            "forl prepare effect-prepare --card {} --level A2",
                            intent.card
                        ));
                        (
                            304,
                            false,
                            format!(
                                "DelegationGrant `{}` is for another scope, is not issued yet or ends before the effect could go out, runs for more than 90 days, states a fraction of a second, has no nonce, carries no valid signature, lacks DoA ref, violates SoD, or lacks required veto window; prepare at A2",
                                g.id
                            ),
                        )
                    }
                }
                AuthorityRoot::HumanToken(_) | AuthorityRoot::None => {
                    alternatives.push(format!(
                        "forl prepare effect-prepare --card {} --level A2",
                        intent.card
                    ));
                    (
                        304,
                        false,
                        format!(
                            "{} at {} needs a DelegationGrant; none presented (prepare at A2)",
                            intent.class,
                            intent.requested_level.as_str()
                        ),
                    )
                }
            },
        }
    }

    fn envelope(&self, _: &EffectIntent) -> Option<&Envelope> {
        match self.root {
            AuthorityRoot::Grant(g) => Some(&g.envelope),
            AuthorityRoot::HumanToken(_) | AuthorityRoot::None => None,
        }
    }

    /// Who may is for the site's own register of roles, and nothing here reads one yet.
    fn may_approve_a_change(&self, _: &MocApprovalRef) -> bool {
        true
    }
}

/// Pure §44.3 real-universe checker. `verifier` checks every signature with public keys only (`INV-WAR-7`).
/// Every step runs in fixed fundamental-reason order; the first failing step sets `WarrantRefusal::primary`,
/// and every receipt or refusal carries `forl_types::NoAuthorityFlags` (five hard-false fields).
#[allow(clippy::too_many_arguments)]
pub fn check(
    intent: &EffectIntent,
    effect: &VerifiedEffect<UtcInstant>,
    root: AuthorityRoot<'_>,
    cumulative: &CumulativeState,
    now: UtcInstant,
    reg: &WarrantRegistry,
    kill: &KillState,
    stop: &StopWorkState,
    verifier: &dyn PublicKeyVerifier,
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    let site = RealSite {
        root,
        cumulative,
        now,
        verifier,
    };
    let Passed {
        level: effective_level,
        steps,
    } = run(
        &site,
        &Asked {
            intent,
            effect,
            used_cents: cumulative.used_cents,
            epochs: cumulative.epochs,
            reg,
            kill,
            stop,
        },
    )?;
    let released_by = match root {
        _ if is_advisory_draft_verb(&intent.verb) => ReleasedBy::Draft,
        AuthorityRoot::HumanToken(tok) if intent.requested_level == AutonomyLevel::A2 => {
            ReleasedBy::Token {
                id: tok.id.clone(),
                expires: tok.expires_utc,
            }
        }
        AuthorityRoot::Grant(g) if intent.requested_level > AutonomyLevel::A2 => {
            ReleasedBy::Grant {
                id: g.id.clone(),
                expires: g.expires,
                veto_window_secs: veto_secs(intent.requested_level, g),
                cumulative_cents: g.envelope.cumulative_cents,
                window_secs: g.envelope.window_secs,
            }
        }
        _ => ReleasedBy::Draft,
    };
    let checked = intent.digest(effect.per_action_loss_cents);
    let mut enc = Encoder::new();
    enc.field(WarrantCheckReceipt::SCHEMA.as_bytes());
    enc.field(checked.as_bytes());
    enc.field(&now.0.to_le_bytes());
    enc.field(&[effective_level as u8]);
    for step in &steps {
        enc.field(step.step.as_bytes());
        enc.field(step.detail.as_bytes());
    }
    match &released_by {
        ReleasedBy::Draft => enc.field(b"draft"),
        ReleasedBy::Token { id, expires } => {
            enc.field(b"token");
            enc.field(id.as_bytes());
            enc.field(&expires.0.to_le_bytes());
        }
        ReleasedBy::Grant {
            id,
            expires,
            veto_window_secs,
            cumulative_cents,
            window_secs,
        } => {
            enc.field(b"grant");
            enc.field(id.as_bytes());
            enc.field(&expires.0.to_le_bytes());
            enc.field(&veto_window_secs.to_le_bytes());
            enc.field(&cumulative_cents.to_le_bytes());
            enc.field(&window_secs.to_le_bytes());
        }
    }
    enc.field(reg.digest.as_bytes());
    cumulative.epochs.encode_into(&mut enc);
    let digest = Digest32::of(WarrantCheckReceipt::SCHEMA, &enc.into_bytes());

    Ok(WarrantCheckReceipt {
        intent: checked,
        card: intent.card.clone(),
        class: intent.class.clone(),
        effective_level,
        payload_digest: effect.payload_digest,
        released_by,
        loss_cents: effect.per_action_loss_cents,
        epochs: cumulative.epochs,
        evaluated_steps: steps,
        no_authority: NoAuthorityFlags::new(),
        digest,
    })
}

fn verify_a2_token(
    tok: &crate::types::HumanAuthorityToken,
    intent: &EffectIntent,
    effect: &VerifiedEffect<UtcInstant>,
    cumulative: &CumulativeState,
    now: UtcInstant,
    verifier: &dyn PublicKeyVerifier,
) -> (u16, bool, String) {
    if tok.id.trim().is_empty()
        || tok.id != tok.id.trim()
        || tok.session_cert.trim().is_empty()
        || tok.session_cert != tok.session_cert.trim()
        || tok.class != tok.class.trim()
        || tok.sig.is_empty()
    {
        return (
            303,
            false,
            "A2 human token lacks canonical id, session_cert, class, or signature (INV-WAR-14)"
                .into(),
        );
    }
    if tok.nonce == [0u8; 32] {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` has missing/zero nonce (INV-WAR-14)",
                tok.id
            ),
        );
    }
    let human = tok.human.trim();
    if human.is_empty() || tok.role.trim().is_empty() {
        return (
            303,
            false,
            format!("A2 human token `{}` lacks named human or role", tok.id),
        );
    }
    if human == intent.prepared_by.agent.trim() || human == intent.prepared_by.operator.trim() {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` violates SoD (human `{human}` matches preparer/operator)",
                tok.id
            ),
        );
    }
    if cumulative.spent_tokens.contains(&tok.id) {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` was already spent (single-use INV-WAR-14)",
                tok.id
            ),
        );
    }
    let asked = intent.digest(effect.per_action_loss_cents);
    if tok.effect != asked {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` was given for {}, but this intent with its loss and its information walls is {}: a digest swap, or something changed after the approval (INV-WAR-14)",
                tok.id, tok.effect, asked
            ),
        );
    }
    if tok.scope != intent.scope {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` scope {:?} does not match intent scope {:?}",
                tok.id, tok.scope, intent.scope
            ),
        );
    }
    let ttl_ok = tok
        .expires_utc
        .checked_duration_since(tok.issued_utc)
        .is_ok_and(|d| d.0 > 0 && d.0 <= MAX_A2_TOKEN_TTL_NS);
    let whole = whole_seconds([tok.issued_utc, tok.expires_utc]);
    if !(tok.issued_utc <= now && tok.expires_utc > now && ttl_ok && whole) {
        return (
            303,
            false,
            format!(
                "A2 human token `{}` expired, post-dated, or exceeds 15m TTL, or states a fraction of a second",
                tok.id
            ),
        );
    }

    // Session cert chain verification: root -> session_cert -> token (public keys only; BD-081).
    if let Some(cert) = cumulative.session_certs.get(&tok.session_cert) {
        let cert_ttl_ok = cert
            .expires_utc
            .checked_duration_since(cert.issued_utc)
            .is_ok_and(|d| d.0 > 0 && d.0 <= MAX_SESSION_CERT_TTL_NS);
        if cert.id != tok.session_cert
            || cert.id != cert.id.trim()
            || cert.role.trim().is_empty()
            || cert.root_sig.is_empty()
        {
            return (
                303,
                false,
                format!(
                    "session cert `{}` missing root signature, role, or canonical id mismatch",
                    tok.session_cert
                ),
            );
        }
        if cert.device_key != tok.key {
            return (
                303,
                false,
                format!(
                    "chain break: token key {} does not match session cert `{}` device key {}",
                    tok.key, cert.id, cert.device_key
                ),
            );
        }
        if cert.role != tok.role || cert.scope != tok.scope {
            return (
                303,
                false,
                format!(
                    "chain break: session cert `{}` role/scope disagrees with token `{}`",
                    cert.id, tok.id
                ),
            );
        }
        let whole = whole_seconds([cert.issued_utc, cert.expires_utc]);
        if !(cert.issued_utc <= now && cert.expires_utc > now && cert_ttl_ok && whole) {
            return (
                303,
                false,
                format!(
                    "session cert `{}` expired, post-dated, or exceeds 12h TTL, or states a fraction of a second",
                    cert.id
                ),
            );
        }
        if !verifier.verify_session_cert(cert) || !verifier.verify_token(cert, tok) {
            return (
                303,
                false,
                format!(
                    "public-key cryptographic chain verification failed for cert `{}` -> token `{}`",
                    cert.id, tok.id
                ),
            );
        }
        return (
            303,
            true,
            format!(
                "single-use A2 token `{}` of role `{}`, {} to {}, verified against session cert `{}`, read at {}",
                tok.id, tok.role, tok.issued_utc.0, tok.expires_utc.0, cert.id, now.0
            ),
        );
    }

    (
        303,
        false,
        format!(
            "session cert `{}` is not in CumulativeState::session_certs, so nothing vouches for the token",
            tok.session_cert
        ),
    )
}

/// INC0 boundary refusal when a `GymApproval` is presented to any real-universe dispatcher (`BD-081`).
pub fn reject_gym_approval_on_real_dispatcher(
    approval: &GymApproval,
    epochs: EpochBindings,
) -> WarrantRefusal {
    let detail = format!(
        "INC0: GymApproval (season=`{}`, seat=`{}`, card=`{}`, act=`{}`) cannot enter the real dispatcher",
        approval.season,
        approval.seat.as_str(),
        approval.card,
        approval.act
    );
    let primary = Refusal::new(309, None, "forl-warrant", detail.clone())
        .expect("309 gym_authority_on_real_dispatcher is registered for forl-warrant");
    WarrantRefusal {
        schema: WarrantRefusal::SCHEMA,
        primary,
        all_failures: vec![StepFailure {
            step: "universe",
            code: 309,
            subcase: None,
            detail,
        }],
        epochs,
        no_authority: NoAuthorityFlags::new(),
        alternatives: Vec::new(),
    }
}

/// Outcome of checking `WarrantCheckReceipt` epochs against current epochs at commit (`FE-39`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpochCheckOutcome {
    /// All seven epochs and `cumulative_rev` match.
    Fresh,
    /// All seven epochs match, only `cumulative_rev` advanced — re-evaluate cumulative exposure (`FX-EDR-08`).
    ReevaluateCumulative,
}

/// FE-39 commit-time epoch guard: refuses `304 epoch_stale` (exit 7) if any of the seven bound
/// epochs changed; signals `ReevaluateCumulative` if only `cumulative_rev` advanced (`FX-EDR-08`).
pub fn verify_commit_epochs(
    receipt: &WarrantCheckReceipt,
    current: &EpochBindings,
) -> Result<EpochCheckOutcome, Box<WarrantRefusal>> {
    if let Some(stale) = receipt.epochs.first_stale_epoch(current) {
        let detail = format!("bound `{stale}` changed between check() and commit");
        let primary = Refusal::new(304, Some("epoch_stale"), "forl-warrant", detail.clone())
            .expect("304 epoch_stale is registered for forl-warrant");
        return Err(Box::new(WarrantRefusal {
            schema: WarrantRefusal::SCHEMA,
            primary,
            all_failures: vec![StepFailure {
                step: "commit_epoch",
                code: 304,
                subcase: Some("epoch_stale"),
                detail,
            }],
            epochs: *current,
            no_authority: NoAuthorityFlags::new(),
            alternatives: vec!["re-run check() against current epochs".into()],
        }));
    }
    if current.cumulative_rev < receipt.epochs.cumulative_rev {
        let detail = format!(
            "cumulative_rev regressed from receipt {} to current {} (rollback/forged future revision)",
            receipt.epochs.cumulative_rev, current.cumulative_rev
        );
        let primary = Refusal::new(304, Some("epoch_stale"), "forl-warrant", detail.clone())
            .expect("304 epoch_stale is registered for forl-warrant");
        return Err(Box::new(WarrantRefusal {
            schema: WarrantRefusal::SCHEMA,
            primary,
            all_failures: vec![StepFailure {
                step: "commit_epoch",
                code: 304,
                subcase: Some("epoch_stale"),
                detail,
            }],
            epochs: *current,
            no_authority: NoAuthorityFlags::new(),
            alternatives: vec!["re-run check() against current epochs".into()],
        }));
    }
    if current.cumulative_rev > receipt.epochs.cumulative_rev {
        Ok(EpochCheckOutcome::ReevaluateCumulative)
    } else {
        Ok(EpochCheckOutcome::Fresh)
    }
}

/// FE-39 concurrent reservation loser refusal: `306 reservation_conflict` (exit 6, `ReplanAfter`).
pub fn refuse_reservation_conflict(
    winner: &str,
    at: UtcInstant,
    epochs: EpochBindings,
) -> WarrantRefusal {
    let detail = format!(
        "concurrent reservation conflict: winner `{winner}` committed at utc_ns={}",
        at.0
    );
    let primary = Refusal::new(
        306,
        Some("reservation_conflict"),
        "forl-warrant",
        detail.clone(),
    )
    .expect("306 reservation_conflict is registered for forl-warrant");
    WarrantRefusal {
        schema: WarrantRefusal::SCHEMA,
        primary,
        all_failures: vec![StepFailure {
            step: "authorize_and_reserve",
            code: 306,
            subcase: Some("reservation_conflict"),
            detail,
        }],
        epochs,
        no_authority: NoAuthorityFlags::new(),
        alternatives: vec![format!("replan after winner `{winner}`")],
    }
}
