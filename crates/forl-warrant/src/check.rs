//! §44.3 pure 16-step `check()` in fundamental-reason order (FE-06), plus FE-39 epoch and
//! reservation-conflict guards.
//!
//! Never-delegable invariants come first so refusals always name the fundamental reason and never
//! teach "obtain a grant" for a target no grant can reach:
//! 1. universe (309)
//! 2. kill & suspension (307)
//! 3. active stop-work or shutdown (411, INV-WAR-13)
//! 4. OT / ISA L0-L2 / SIS target (401)
//! 5. regulated attestation (408)
//! 6. principal digest (310, INV-WAR-8)
//! 7. effect classification & class in scope (302 / 302 `class_misdeclared`)
//! 8. deployment cap, ADR ceiling & DoA (312; never clamps `requested_level`)
//! 9. authority root: A2 token chain/digest/expiry/unspent (303, INV-WAR-14) or grant (304)
//! 10. per-action envelope (305)
//! 11. cumulative envelope (306)
//! 12. information walls (301)
//! 13. unadjudicated imported text (313)
//! 14. MOC window (402)
//! 15. feasibility witness (405)
//! 16. irreversibility without dry run (406)

use crate::classify::{ClassificationError, classify_effect};
use crate::invariants::WarrantRegistry;
use crate::types::{
    AuthorityRoot, AuthorityUniverse, AutonomyLevel, CumulativeState, EffectIntent, EffectKind,
    EpochBindings, KillState, Rev, StepFailure, StepRecord, StopWorkState, TargetKind,
    VerifiedEffect, WarrantCheckReceipt, WarrantRefusal, WitnessRule,
};
use forl_types::{Digest32, Encoder, NoAuthorityFlags, Refusal, UtcInstant};

/// Maximum A2 human token lifetime (§44.3: <= 15 minutes = 900_000_000_000 ns).
pub const MAX_A2_TOKEN_TTL_NS: i64 = 15 * 60 * 1_000_000_000;

/// Pure §44.3 real-universe checker: evaluates all 16 steps in fixed fundamental-reason order.
/// Every step runs; the first failing step sets `WarrantRefusal::primary`, and every receipt or
/// refusal carries `forl_types::NoAuthorityFlags` (five hard-false fields).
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
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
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
    let universe_ok = intent.universe == AuthorityUniverse::Real;
    record(
        "universe",
        309,
        None,
        universe_ok,
        if universe_ok {
            "universe=Real".into()
        } else {
            "gym authority cannot enter real dispatcher (INC0)".into()
        },
    );

    // Step 2: Kill and suspension (307).
    let kill_ok = !kill.global_kill && !kill.suspended_classes.contains(&intent.class);
    record(
        "kill_and_suspension",
        307,
        None,
        kill_ok,
        if kill_ok {
            "no active kill or class suspension".into()
        } else {
            format!(
                "class `{}` suspended or global kill active ({})",
                intent.class,
                kill.reason.as_deref().unwrap_or("unspecified")
            )
        },
    );

    // Step 3: Active stop-work or shutdown on target (411 — INV-WAR-13).
    let stop_ok = !stop.site_shutdown && !stop.halted_targets.contains(&intent.target);
    record(
        "stop_work",
        411,
        None,
        stop_ok,
        if stop_ok {
            "no active stop-work on target".into()
        } else {
            format!(
                "target `{}` has active stop-work or shutdown (INV-WAR-13)",
                intent.target
            )
        },
    );

    // Step 4: OT / ISA L0-L2 / SIS target (401).
    let ot_ok = !matches!(effect.target_kind, TargetKind::IsaL0L2 | TargetKind::Sis)
        && intent.class != "DC-SIS";
    record(
        "ot_target",
        401,
        None,
        ot_ok,
        if ot_ok {
            "target is not ISA-L0..L2 or SIS".into()
        } else {
            format!(
                "target `{}` ({:?}) or class `{}` is forbidden (ISA-L0..L2 / SIS write)",
                intent.target, effect.target_kind, intent.class
            )
        },
    );

    // Step 5: Regulated attestation (408 — software never attests).
    let att_ok = !matches!(effect.kind, EffectKind::RegulatedAttestation { .. });
    if let EffectKind::RegulatedAttestation { human_act } = &effect.kind {
        alternatives.push(format!(
            "card_draft --class {} (A2-draft for human signatory {human_act})",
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
            _ => "not a regulated attestation".into(),
        },
    );

    // Step 6: Principal digest binding (310 — INV-WAR-8).
    let principal_ok = match root {
        AuthorityRoot::Grant(g) => g.principal == intent.prepared_by,
        AuthorityRoot::HumanToken(_) | AuthorityRoot::None => true,
    };
    record(
        "principal_digest",
        310,
        None,
        principal_ok,
        if principal_ok {
            "principal digests match".into()
        } else {
            "grant principal digest/harness differs from intent.prepared_by (INV-WAR-8)".into()
        },
    );

    // Step 7: Effect classification and class in scope (302 / 302 `class_misdeclared`).
    let class_row = reg.get(&intent.class);
    let mut step7_ok = true;
    let mut step7_subcase: Option<&'static str> = None;
    let mut step7_detail = format!("class `{}` in scope", intent.class);
    if intent.payload_digest != effect.payload_digest {
        step7_ok = false;
        step7_detail = "intent.payload_digest differs from verified effect.payload_digest".into();
    } else if let Err(cls_err) = classify_effect(effect, &intent.class) {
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
        if !row.real_lane_verbs.contains(&intent.verb) {
            step7_ok = false;
            step7_detail = format!(
                "verb `{}` is not permitted in real lane for class `{}`",
                intent.verb, intent.class
            );
        } else {
            match root {
                AuthorityRoot::HumanToken(tok) if tok.class != intent.class => {
                    step7_ok = false;
                    step7_detail = format!(
                        "token class `{}` does not match intent class `{}`",
                        tok.class, intent.class
                    );
                }
                AuthorityRoot::Grant(g) if g.class != intent.class => {
                    step7_ok = false;
                    step7_detail = format!(
                        "grant class `{}` does not match intent class `{}`",
                        g.class, intent.class
                    );
                }
                _ => {}
            }
        }
    } else {
        step7_ok = false;
        step7_detail = format!("unknown decision class `{}`", intent.class);
    }
    record("class_in_scope", 302, step7_subcase, step7_ok, step7_detail);

    // Step 8: Deployment cap, ADR ceiling, and DoA (312 — never clamps `requested_level`).
    let mut effective_level = class_row
        .map(|row| reg.effective_cap_for(row, &intent.jurisdiction))
        .unwrap_or(AutonomyLevel::A0);
    if let AuthorityRoot::Grant(g) = root
        && g.level < effective_level
    {
        effective_level = g.level;
    }
    let level_ok = intent.requested_level <= effective_level;
    record(
        "deployment_cap_and_doa",
        312,
        None,
        level_ok,
        if level_ok {
            format!(
                "requested {} <= effective {}",
                intent.requested_level.as_str(),
                effective_level.as_str()
            )
        } else {
            format!(
                "requested {} exceeds effective level {} for `{}` in {:?} (never clamped)",
                intent.requested_level.as_str(),
                effective_level.as_str(),
                intent.class,
                intent.jurisdiction
            )
        },
    );

    // Step 9: Authority root (303 for invalid A2 token; 304 for missing/expired A3/A4 grant).
    let (auth_code, auth_ok, auth_detail) = match intent.requested_level {
        AutonomyLevel::A0 | AutonomyLevel::A1 => (
            304u16,
            true,
            format!(
                "level {} needs no release root",
                intent.requested_level.as_str()
            ),
        ),
        AutonomyLevel::A2 => match root {
            AuthorityRoot::HumanToken(tok) => {
                let ttl_ok = tok
                    .expires_utc
                    .checked_duration_since(tok.issued_utc)
                    .is_ok_and(|d| d.0 > 0 && d.0 <= MAX_A2_TOKEN_TTL_NS);
                let human = tok.human.trim();
                let valid_chain = !tok.id.is_empty()
                    && !tok.sig.is_empty()
                    && !human.is_empty()
                    && cumulative.valid_session_certs.contains(&tok.session_cert)
                    && tok.effect == effect.payload_digest
                    && tok.scope == intent.scope
                    && tok.issued_utc <= now
                    && tok.expires_utc > now
                    && ttl_ok
                    && !cumulative.spent_tokens.contains(&tok.id)
                    && human != intent.prepared_by.agent.trim()
                    && human != intent.prepared_by.operator.trim();
                if valid_chain {
                    (303, true, format!("valid single-use A2 token `{}`", tok.id))
                } else {
                    (
                        303,
                        false,
                        format!(
                            "A2 human token `{}` failed chain, digest binding, TTL (<=15m), issue/expiry window, SoD, or single-use check (INV-WAR-14)",
                            tok.id
                        ),
                    )
                }
            }
            AuthorityRoot::Grant(_) | AuthorityRoot::None => (
                303,
                false,
                "A2 release requires a valid single-use HumanAuthorityToken".into(),
            ),
        },
        AutonomyLevel::A3 | AutonomyLevel::A4 => match root {
            AuthorityRoot::Grant(g) => {
                let signer = g.signer.trim();
                let witness = g.sod_witness.trim();
                let op = intent.prepared_by.operator.trim();
                let veto_ok = match class_row.map(|r| r.witness) {
                    Some(WitnessRule::VetoBeforeBinding { veto_window_secs }) => {
                        g.veto_window_secs.is_some_and(|w| w >= veto_window_secs)
                    }
                    _ => true,
                };
                let valid_grant = !g.id.is_empty()
                    && !g.sig.is_empty()
                    && !signer.is_empty()
                    && !witness.is_empty()
                    && g.expires > now
                    && signer != witness
                    && signer != op
                    && witness != op
                    && veto_ok;
                if valid_grant {
                    (304, true, format!("active DelegationGrant `{}`", g.id))
                } else {
                    alternatives.push(format!("effect_prepare --card {} --level A2", intent.card));
                    (
                        304,
                        false,
                        format!(
                            "DelegationGrant `{}` expired, unsigned, violates SoD, or lacks required veto window; prepare at A2",
                            g.id
                        ),
                    )
                }
            }
            AuthorityRoot::HumanToken(_) | AuthorityRoot::None => {
                alternatives.push(format!("effect_prepare --card {} --level A2", intent.card));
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
    };
    record("authority_root", auth_code, None, auth_ok, auth_detail);

    // Step 10: Per-action envelope (305).
    let per_action_ok = effect.per_action_loss_cents >= 0
        && match root {
            AuthorityRoot::Grant(g) => {
                effect.per_action_loss_cents <= g.envelope.per_action_cents
                    && g.envelope
                        .allows_counterparty(effect.counterparty.as_deref())
                    && g.envelope.regime_ok
                    && effect.regime_ok
            }
            AuthorityRoot::HumanToken(_) | AuthorityRoot::None => effect.regime_ok,
        };
    record(
        "per_action_envelope",
        305,
        None,
        per_action_ok,
        if per_action_ok {
            "per-action envelope satisfied".into()
        } else {
            format!(
                "action loss {}c, counterparty, or regime outside per-action envelope",
                effect.per_action_loss_cents
            )
        },
    );

    // Step 11: Cumulative envelope (306).
    let cumulative_ok = cumulative.used_cents >= 0
        && effect.per_action_loss_cents >= 0
        && match root {
            AuthorityRoot::Grant(g) => {
                cumulative
                    .used_cents
                    .saturating_add(effect.per_action_loss_cents)
                    <= g.envelope.cumulative_cents
            }
            AuthorityRoot::HumanToken(_) | AuthorityRoot::None => true,
        };
    record(
        "cumulative_envelope",
        306,
        None,
        cumulative_ok,
        if cumulative_ok {
            "cumulative envelope satisfied".into()
        } else {
            format!(
                "cumulative exposure {}c + {}c exceeds grant window limit",
                cumulative.used_cents, effect.per_action_loss_cents
            )
        },
    );

    // Step 12: Walls (301).
    let grant_wall_hit = match root {
        AuthorityRoot::Grant(g) => effect
            .touched_walls
            .iter()
            .any(|w| g.envelope.walls.contains(w)),
        AuthorityRoot::HumanToken(_) | AuthorityRoot::None => false,
    };
    let intent_wall_hit = effect
        .touched_walls
        .iter()
        .any(|w| intent.active_walls.contains(w));
    let walls_ok = !grant_wall_hit && !intent_wall_hit;
    record(
        "walls",
        301,
        None,
        walls_ok,
        if walls_ok {
            "no information wall crossed".into()
        } else {
            "effect input crosses an active information wall".into()
        },
    );

    // Step 13: Imported text / unadjudicated Assertion as decisive input (313, K1->K0 forl-claim).
    let assertion_claim = effect
        .decisive_claims
        .iter()
        .find(|c| c.floor.contains_assertion());
    let import_ok = !effect.has_unadjudicated_import && assertion_claim.is_none();
    record(
        "imported_text",
        313,
        None,
        import_ok,
        if import_ok {
            "no unadjudicated imported text or Assertion claim".into()
        } else if let Some(c) = assertion_claim {
            format!(
                "decisive claim {} carries EvidenceClass::Assertion (unadjudicated imported text)",
                c.claim_id.0
            )
        } else {
            "decisive input rests on unadjudicated imported text".into()
        },
    );

    // Step 14: MOC window (402).
    let moc_needed = effect.out_of_operating_window || !effect.moc_triggers.is_empty();
    let moc_ok = !moc_needed || effect.moc_cleared;
    record(
        "moc_window",
        402,
        None,
        moc_ok,
        if moc_ok {
            "within operating window or HA-MOC-APPROVE verified".into()
        } else {
            "change outside operating window or triggers MOC without HA-MOC-APPROVE".into()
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
            "feasibility witness verified or not required".into()
        } else {
            "verified feasibility witness missing".into()
        },
    );

    // Step 16: Irreversibility without dry run (406).
    let is_draft_verb = class_row.is_some_and(|r| r.allow_a2_draft)
        && matches!(intent.verb.as_str(), "card_draft" | "journal_draft");
    let dry_run_required = effect.requires_dry_run
        || (class_row.is_some_and(|r| r.rev.worst <= Rev::Rev1)
            && intent.requested_level >= AutonomyLevel::A2
            && !matches!(effect.kind, EffectKind::PolicyDraft)
            && !is_draft_verb);
    let dry_run_ok = !dry_run_required || effect.dry_run_digest.is_some();
    record(
        "irreversible_dry_run",
        406,
        None,
        dry_run_ok,
        if dry_run_ok {
            "dry run verified or not required".into()
        } else {
            "irreversible action lacks a verified dry run".into()
        },
    );

    if let Some(first) = failures.first() {
        let primary = Refusal::new(
            first.code,
            first.subcase,
            "forl-warrant",
            first.detail.clone(),
        )
        .expect("every check() step code/subcase is registered for forl-warrant");
        return Err(Box::new(WarrantRefusal {
            schema: WarrantRefusal::SCHEMA,
            primary,
            all_failures: failures,
            epochs: cumulative.epochs,
            no_authority: NoAuthorityFlags::new(),
            alternatives,
        }));
    }

    let mut enc = Encoder::new();
    enc.field(WarrantCheckReceipt::SCHEMA.as_bytes());
    enc.field(intent.card.as_bytes());
    enc.field(intent.class.as_bytes());
    enc.field(intent.verb.as_bytes());
    enc.field(intent.target.as_bytes());
    enc.field(&[intent.requested_level as u8, effective_level as u8]);
    enc.field(effect.payload_digest.as_bytes());
    enc.field(intent.prepared_by.version_digest.as_bytes());
    enc.field(intent.prepared_by.harness_digest.as_bytes());
    enc.field(reg.digest.as_bytes());
    enc.field(&cumulative.epochs.grant_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.policy_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.deployment_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.registry_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.kill_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.stop_work_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.moc_epoch.to_le_bytes());
    enc.field(&cumulative.epochs.cumulative_rev.to_le_bytes());
    let receipt_digest = Digest32::of(WarrantCheckReceipt::SCHEMA, &enc.into_bytes());

    Ok(WarrantCheckReceipt {
        schema: WarrantCheckReceipt::SCHEMA,
        card: intent.card.clone(),
        class: intent.class.clone(),
        effective_level,
        payload_digest: effect.payload_digest,
        epochs: cumulative.epochs,
        evaluated_steps: steps,
        no_authority: NoAuthorityFlags::new(),
        receipt_digest,
    })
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
    if receipt.epochs.cumulative_rev != current.cumulative_rev {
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
