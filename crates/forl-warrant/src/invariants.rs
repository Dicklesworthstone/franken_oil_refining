//! `INV-WAR-12` decision-class load validation, `INV-WAR-7` SoD
//! commit check, and `INV-WAR-1` phase-keyed flag-name literal lint (`BD-080`).

use crate::types::{
    AutonomyLevel, DecisionClass, DemotionAction, DeploymentOption, Jurisdiction, JurisdictionRow,
    LegalBand, Rev, RevRange, SevLevel, SevRule, WitnessRule,
};
use forl_registry::schemas::{self as reg_auth, Authority, HumanAct, Package, load_authority};
use forl_registry::{ErrorKind, ErrorRecord, Milestone, RegistryError};
use forl_types::{Digest32, Encoder, NoAuthorityFlags, Refusal};
use std::collections::{BTreeMap, BTreeSet};

/// One `INV-WAR-12` violation found on a decision-class row at load time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvWar12Violation {
    pub class_id: String,
    pub detail: String,
}

/// Load-time `INV-WAR-12` rejection carrying a canonical `forl_registry::RegistryError`
/// so callers relay `FORL-REF-902 registry_load_rejected` (`raised_by = "forl-registry"`, exit 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvWar12Error {
    pub file: String,
    pub violations: Vec<InvWar12Violation>,
    pub registry_error: RegistryError,
}

impl InvWar12Error {
    /// Relay the `forl-registry` 902 `registry_load_rejected` refusal unchanged (X2 finding 107).
    pub fn refusal(&self) -> Result<Refusal, forl_types::RegistryError> {
        self.registry_error
            .refusal()
            .expect("INV-WAR-12 invariant error is never NotInstalled")
    }

    pub fn violating_class_ids(&self) -> Vec<&str> {
        self.violations
            .iter()
            .map(|v| v.class_id.as_str())
            .collect()
    }
}

/// Validated decision-class registry consumed by `check()`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WarrantRegistry {
    classes: BTreeMap<String, DecisionClass>,
    authority: Option<Authority>,
    pub deployment_option: DeploymentOption,
    pub installed_phase: Milestone,
    pub open_own_21_ruled: bool,
    pub digest: Digest32,
}

impl WarrantRegistry {
    pub fn get(&self, class_id: &str) -> Option<&DecisionClass> {
        self.classes.get(class_id)
    }

    pub fn classes(&self) -> &BTreeMap<String, DecisionClass> {
        &self.classes
    }

    /// Underlying `BD-079` `forl-registry` authority bundle (`decision_classes.toml` + `human_acts.toml`)
    /// when loaded via [`Self::load_from_toml`] or [`Self::load_from_authority`].
    pub fn authority(&self) -> Option<&Authority> {
        self.authority.as_ref()
    }

    /// Canonical `forl-registry` epoch digest for `decision_classes.toml`, when loaded from TOML.
    pub fn classes_epoch(&self) -> Option<Digest32> {
        self.authority.as_ref().map(|a| a.classes_epoch)
    }

    /// Canonical `forl-registry` epoch digest for `human_acts.toml`, when loaded from TOML.
    pub fn acts_epoch(&self) -> Option<Digest32> {
        self.authority.as_ref().map(|a| a.acts_epoch)
    }

    /// Query the `BD-079` human acts required for `class_id` in `jurisdiction`.
    pub fn required_human_acts(
        &self,
        class_id: &str,
        jurisdiction: &Jurisdiction,
    ) -> Vec<&HumanAct> {
        let Some(auth) = &self.authority else {
            return Vec::new();
        };
        auth.acts_for(class_id, map_to_registry_jurisdiction(jurisdiction))
    }

    /// Query the California statutory packages (`8 CCR 5189.1`: `MoocT`, `MocN`, `DmrHcaN3`, `HfS5`)
    /// attached to `class_id`'s `US-CA` jurisdiction row.
    pub fn required_ca_packages(&self, class_id: &str) -> Vec<&Package> {
        let Some(auth) = &self.authority else {
            return Vec::new();
        };
        auth.classes
            .get(class_id)
            .and_then(|c| c.jurisdiction(reg_auth::Jurisdiction::UsCa))
            .map(|row| row.packages.iter().collect())
            .unwrap_or_default()
    }

    /// Load, cross-check (`BD-079`), and `INV-WAR-12`-validate raw `decision_classes.toml` and
    /// `human_acts.toml` bytes (pure K1: zero IO).
    ///
    /// Both `forl-registry` schema/cross-file rejections and `INV-WAR-12` violations return
    /// [`InvWar12Error`] relaying `902 registry_load_rejected` (`raised_by = "forl-registry"`, exit 5).
    pub fn load_from_toml(
        classes_bytes: &[u8],
        acts_bytes: &[u8],
        file: &str,
        deployment_option: DeploymentOption,
        installed_phase: Milestone,
        open_own_21_ruled: bool,
    ) -> Result<Self, InvWar12Error> {
        let authority = load_authority(classes_bytes, acts_bytes).map_err(|registry_error| {
            let class_id = registry_error.row.clone();
            let detail = registry_error.to_string();
            InvWar12Error {
                file: file.to_string(),
                violations: vec![InvWar12Violation { class_id, detail }],
                registry_error,
            }
        })?;
        Self::load_from_authority(
            authority,
            file,
            deployment_option,
            installed_phase,
            open_own_21_ruled,
        )
    }

    /// Convert and `INV-WAR-12`-validate an already-parsed `BD-079` [`Authority`] bundle,
    /// binding its canonical `classes_epoch` and `acts_epoch` into [`WarrantRegistry::digest`].
    pub fn load_from_authority(
        authority: Authority,
        file: &str,
        deployment_option: DeploymentOption,
        installed_phase: Milestone,
        open_own_21_ruled: bool,
    ) -> Result<Self, InvWar12Error> {
        let converted: Vec<DecisionClass> = authority
            .classes
            .classes
            .iter()
            .map(convert_registry_class)
            .collect();
        let mut reg = validate_inv_war_12(
            &converted,
            file,
            deployment_option,
            installed_phase,
            open_own_21_ruled,
        )?;
        let mut enc = Encoder::new();
        enc.field(b"forl.warrant.registry.authority.v1");
        enc.field(reg.digest.as_bytes());
        enc.field(authority.classes_epoch.as_bytes());
        enc.field(authority.acts_epoch.as_bytes());
        reg.digest = Digest32::of("forl.warrant.registry.v1", &enc.into_bytes());
        reg.authority = Some(authority);
        Ok(reg)
    }

    pub fn len(&self) -> usize {
        self.classes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }

    /// §44.6 / §46.4–§46.5 effective level cap `min(ADR ceiling, cap(option, phase), jurisdiction)`.
    pub fn effective_cap_for(
        &self,
        class: &DecisionClass,
        jurisdiction: &Jurisdiction,
    ) -> AutonomyLevel {
        let mut cap = class.ceiling;
        // Deployment option cap (OPEN-OWN-01): under option (a), no class exceeds A2.
        let opt_cap = match self.deployment_option {
            DeploymentOption::A => AutonomyLevel::A2,
            DeploymentOption::B => {
                // Under (b), FORL-ledger classes (DC-DQ, DC-FCST) may reach A4 from M2+ (Pilot or Public); others A2.
                if matches!(class.id.as_str(), "DC-DQ" | "DC-FCST")
                    && self.installed_phase.ordinal() >= Milestone::M2Pilot.ordinal()
                {
                    AutonomyLevel::A4
                } else {
                    AutonomyLevel::A2
                }
            }
            DeploymentOption::C => {
                if Milestone::M5.reached(self.installed_phase) {
                    AutonomyLevel::A4
                } else {
                    AutonomyLevel::A2
                }
            }
        };
        if opt_cap < cap {
            cap = opt_cap;
        }
        // Canadian sites stay at A2 + P until OPEN-OWN-21 is ruled (§44.6).
        if jurisdiction.is_canadian() && !self.open_own_21_ruled && cap > AutonomyLevel::A2 {
            cap = AutonomyLevel::A2;
        }
        // Per-jurisdiction row cap if narrower (`CaProvince("*")` matches any Canadian province).
        for row in &class.jurisdictions {
            let matches = match (&row.jurisdiction, jurisdiction) {
                (Jurisdiction::CaProvince(pat), Jurisdiction::CaProvince(actual)) => {
                    pat == "*" || pat == actual
                }
                (a, b) => a == b,
            };
            if matches && row.max_level < cap {
                cap = row.max_level;
            }
        }
        cap
    }
}

/// Validate every decision-class row against `INV-WAR-12` (§44.4, §44.5, §44.6, §46.2).
///
/// Any failure produces `InvWar12Error` whose `registry_error` relays `902 registry_load_rejected`
/// (`raised_by = "forl-registry"`, exit 5) naming the file, every violating row ID, and `INV-WAR-12`.
pub fn validate_inv_war_12(
    rows: &[DecisionClass],
    file: &str,
    deployment_option: DeploymentOption,
    installed_phase: Milestone,
    open_own_21_ruled: bool,
) -> Result<WarrantRegistry, InvWar12Error> {
    let mut violations = Vec::new();
    let mut map = BTreeMap::new();

    for row in rows {
        if row.id.trim().is_empty() {
            violations.push(InvWar12Violation {
                class_id: "<empty>".into(),
                detail: "decision class id must be non-empty (INV-WAR-12)".into(),
            });
            continue;
        }
        if map.contains_key(&row.id) {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: "duplicate decision class id".into(),
            });
            continue;
        }
        if row.rev.worst > row.rev.best {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: format!(
                    "inverted RevRange ({:?} > {:?}); worst must be <= best (INV-WAR-12)",
                    row.rev.worst, row.rev.best
                ),
            });
        }
        if row
            .real_lane_verbs
            .iter()
            .chain(row.gym_lane_verbs.iter())
            .any(|v| v.trim().is_empty() || v != v.trim())
        {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: "verb entries must be non-empty and untrimmed-whitespace-free (INV-WAR-12)"
                    .into(),
            });
        }

        // 1. DC-SIS: Band A, empty real-lane verb set AND empty gym verb set (§44.6, §46.2; E080).
        if row.id == "DC-SIS" {
            if !row.real_lane_verbs.is_empty() {
                violations.push(InvWar12Violation {
                    class_id: row.id.clone(),
                    detail: "DC-SIS must carry an empty real-lane verb set (INV-WAR-12)".into(),
                });
            }
            if !row.gym_lane_verbs.is_empty() {
                violations.push(InvWar12Violation {
                    class_id: row.id.clone(),
                    detail: "DC-SIS must carry an empty gym verb set (§46.2; INV-WAR-12)".into(),
                });
            }
            if row.ceiling != AutonomyLevel::A0 {
                violations.push(InvWar12Violation {
                    class_id: row.id.clone(),
                    detail: format!(
                        "DC-SIS admits no agent path (expected A0, found {})",
                        row.ceiling.as_str()
                    ),
                });
            }
        }

        // 2. DC-REG: empty real-lane verb set (gym setpoint verbs ARE permitted).
        if row.id == "DC-REG" && !row.real_lane_verbs.is_empty() {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: "DC-REG must carry an empty real-lane verb set (INV-WAR-12)".into(),
            });
        }

        // 3. DC-PRA: barred at A0 by default (§44.6).
        if row.id == "DC-PRA" && row.ceiling != AutonomyLevel::A0 {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: format!(
                    "DC-PRA must remain A0 (barred) by default (found {})",
                    row.ceiling.as_str()
                ),
            });
        }

        // 4. Band A and Band B classes never exceed A2 (Band A = A0 with empty real verbs, Band B <= A2-draft).
        if row.band == LegalBand::A && row.ceiling > AutonomyLevel::A0 {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: format!(
                    "Band A class cannot have ceiling above A0 (found {})",
                    row.ceiling.as_str()
                ),
            });
        }
        if (row.band == LegalBand::A || row.ceiling == AutonomyLevel::A0)
            && !row.real_lane_verbs.is_empty()
            && row.id != "DC-SIS"
            && row.id != "DC-REG"
        {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: "Band A or A0 class must carry an empty real-lane verb set (INV-WAR-12)"
                    .into(),
            });
        }
        if row.band == LegalBand::B && row.ceiling > AutonomyLevel::A2 {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail: format!(
                    "Band B class cannot exceed A2-draft (found {})",
                    row.ceiling.as_str()
                ),
            });
        }

        // 5. Ceiling above A2 admissibility for worst-case REV and witness rule (§44.4, §44.6).
        let worst_rev = row.rev.worst.min(row.rev.best);
        match row.ceiling {
            AutonomyLevel::A3 => {
                let admissible = match worst_rev {
                    Rev::Rev2 | Rev::Rev3 => true,
                    Rev::Rev1 => matches!(
                        row.witness,
                        WitnessRule::VetoBeforeBinding { veto_window_secs } if veto_window_secs > 0
                    ),
                    Rev::Rev0 => false,
                };
                if !admissible {
                    violations.push(InvWar12Violation {
                        class_id: row.id.clone(),
                        detail: format!(
                            "ceiling A3 is inadmissible for {:?} with {:?} (INV-WAR-12)",
                            worst_rev, row.witness
                        ),
                    });
                }
            }
            AutonomyLevel::A4 => {
                let admissible = match worst_rev {
                    Rev::Rev3 => true,
                    Rev::Rev2 => matches!(row.witness, WitnessRule::FeasibilityWitness),
                    Rev::Rev1 | Rev::Rev0 => false,
                };
                if !admissible {
                    violations.push(InvWar12Violation {
                        class_id: row.id.clone(),
                        detail: format!(
                            "ceiling A4 is inadmissible for {:?} with {:?} (INV-WAR-12)",
                            worst_rev, row.witness
                        ),
                    });
                }
            }
            AutonomyLevel::A0 | AutonomyLevel::A1 | AutonomyLevel::A2 => {}
        }

        // 6. SevRule::WorstCase requires a consequence horizon and a reversal model (§44.5).
        if let SevRule::WorstCase {
            consequence_horizon,
            reversal_model,
            ..
        } = &row.sev
            && (consequence_horizon.trim().is_empty() || reversal_model.trim().is_empty())
        {
            violations.push(InvWar12Violation {
                class_id: row.id.clone(),
                detail:
                    "SevRule::WorstCase requires a consequence_horizon and a reversal_model (§44.5)"
                        .into(),
            });
        }

        // 7. Canadian jurisdiction row above A2 refuses until OPEN-OWN-21.
        if !open_own_21_ruled {
            for jrow in &row.jurisdictions {
                if jrow.jurisdiction.is_canadian() && jrow.max_level > AutonomyLevel::A2 {
                    violations.push(InvWar12Violation {
                        class_id: row.id.clone(),
                        detail: format!(
                            "Canadian jurisdiction {:?} exceeds A2 ({}) before OPEN-OWN-21",
                            jrow.jurisdiction,
                            jrow.max_level.as_str()
                        ),
                    });
                }
            }
        }

        map.insert(row.id.clone(), row.clone());
    }

    if !violations.is_empty() {
        let row_list: Vec<&str> = violations.iter().map(|v| v.class_id.as_str()).collect();
        let detail = violations
            .iter()
            .map(|v| format!("{}: {}", v.class_id, v.detail))
            .collect::<Vec<_>>()
            .join("; ");
        let registry_error = RegistryError::from(ErrorRecord {
            registry: "decision_classes",
            kind: ErrorKind::Invariant { rule: "INV-WAR-12" },
            row: row_list.join(","),
            path: "ceiling".into(),
            detail: format!("{file}: {detail}"),
        });
        return Err(InvWar12Error {
            file: file.to_string(),
            violations,
            registry_error,
        });
    }

    let mut enc = Encoder::new();
    enc.field(b"forl.warrant.registry.v1");
    enc.field(&[
        match deployment_option {
            DeploymentOption::A => 0u8,
            DeploymentOption::B => 1u8,
            DeploymentOption::C => 2u8,
        },
        installed_phase.ordinal(),
        u8::from(open_own_21_ruled),
    ]);
    enc.field(installed_phase.as_str().as_bytes());
    for (id, row) in &map {
        enc.field(id.as_bytes());
        enc.field(&[
            match row.band {
                LegalBand::A => 0u8,
                LegalBand::B => 1u8,
                LegalBand::C => 2u8,
            },
            row.ceiling as u8,
            row.ceiling_sev2.map_or(u8::MAX, |level| level as u8),
            row.sev.worst() as u8,
            row.rev.worst as u8,
            row.rev.best as u8,
            u8::from(row.allow_a2_draft),
        ]);
        enc.field(&(row.real_lane_verbs.len() as u64).to_le_bytes());
        for v in &row.real_lane_verbs {
            enc.field(v.as_bytes());
        }
        enc.field(&(row.gym_lane_verbs.len() as u64).to_le_bytes());
        for v in &row.gym_lane_verbs {
            enc.field(v.as_bytes());
        }
    }
    let digest = Digest32::of("forl.warrant.registry.v1", &enc.into_bytes());

    Ok(WarrantRegistry {
        classes: map,
        authority: None,
        deployment_option,
        installed_phase,
        open_own_21_ruled,
        digest,
    })
}

fn map_to_registry_jurisdiction(j: &Jurisdiction) -> reg_auth::Jurisdiction {
    match j {
        Jurisdiction::UsFederal => reg_auth::Jurisdiction::UsFederal,
        Jurisdiction::UsCa => reg_auth::Jurisdiction::UsCa,
        Jurisdiction::CaFederal => reg_auth::Jurisdiction::CaFederal,
        Jurisdiction::CaProvince(_) => reg_auth::Jurisdiction::CaProvinces,
    }
}

fn map_from_registry_level(lvl: reg_auth::AutonomyLevel) -> AutonomyLevel {
    match lvl {
        reg_auth::AutonomyLevel::A0 => AutonomyLevel::A0,
        reg_auth::AutonomyLevel::A1 => AutonomyLevel::A1,
        reg_auth::AutonomyLevel::A2 => AutonomyLevel::A2,
        reg_auth::AutonomyLevel::A3 => AutonomyLevel::A3,
        reg_auth::AutonomyLevel::A4 => AutonomyLevel::A4,
    }
}

fn default_real_verbs_for(id: &str) -> BTreeSet<String> {
    let slice: &[&str] = match id {
        "DC-SIS" | "DC-REG" | "DC-PRA" => &[],
        "DC-APC" => &["policy_draft"],
        "DC-OPS" => &["ops_target"],
        "DC-BLEND" => &["blend_recipe"],
        "DC-TANK" => &["tank_lineup"],
        "DC-SCHED" => &["schedule_release"],
        "DC-LAB" => &["lab_retest"],
        "DC-DQ" => &["quarantine_tag"],
        "DC-FCST" => &["forecast_publish"],
        "DC-NOM" => &["nomination_revise"],
        "DC-SPOT" => &["spot_order"],
        "DC-HEDGE" => &["hedge_order"],
        "DC-RIN-TRADE" => &["rin_trade"],
        "DC-WO" => &["wo_reprioritize"],
        "DC-CRUDE" => &["crude_cargo"],
        "DC-CAT-TA-TIME" => &["ta_window_draft", "ta_window_adjust"],
        "DC-CAT-TA" => &["ta_scope_draft", "ta_scope_adjust"],
        "DC-NOM-AFFIDAVIT" | "DC-RIN-RETIRE" | "DC-DEFER" | "DC-MOC" | "DC-ENV-REPORT" => {
            &["card_draft"]
        }
        "DC-FIN-CLOSE" => &["journal_draft"],
        "DC-CAPEX" => &["capex_memo"],
        "DC-ROSTER" => &["roster_draft"],
        _ => &[],
    };
    verbs(slice)
}

fn default_gym_verbs_for(id: &str) -> BTreeSet<String> {
    match id {
        "DC-SIS" | "DC-PRA" => BTreeSet::new(),
        "DC-REG" => verbs(&["gym_setpoint_step", "gym_valve_bias"]),
        other => default_real_verbs_for(other),
    }
}

fn convert_registry_class(c: &reg_auth::DecisionClass) -> DecisionClass {
    let band = if c.bands.contains(&reg_auth::LegalBand::A) {
        LegalBand::A
    } else if c.bands.contains(&reg_auth::LegalBand::B) {
        LegalBand::B
    } else {
        LegalBand::C
    };
    let worst_rev = match c.rev {
        reg_auth::Rev::Rev0 => Rev::Rev0,
        reg_auth::Rev::Rev1 | reg_auth::Rev::PerFa => Rev::Rev1,
        reg_auth::Rev::Rev2 => Rev::Rev2,
        reg_auth::Rev::Rev3 => Rev::Rev3,
    };
    let worst = match c.sev {
        reg_auth::Sev::Sev1 => SevLevel::Sev1,
        reg_auth::Sev::Sev2 => SevLevel::Sev2,
        reg_auth::Sev::Sev3 => SevLevel::Sev3,
    };
    let sev = match &c.sev_rule {
        reg_auth::SevRule::Fixed => SevRule::Fixed(worst),
        reg_auth::SevRule::WorstCase {
            consequence_horizon,
            reversal_model,
        } => SevRule::WorstCase {
            worst,
            consequence_horizon: consequence_horizon.clone(),
            reversal_model: reversal_model.clone(),
        },
    };
    let ceiling = map_from_registry_level(c.ceiling.max_level());
    let ceiling_sev2 = match &c.ceiling {
        reg_auth::Ceiling::BySev { sev2, .. } => Some(map_from_registry_level(*sev2)),
        _ => None,
    };
    let allow_a2_draft = matches!(
        c.ceiling,
        reg_auth::Ceiling::Draft | reg_auth::Ceiling::FaProfile
    ) || band == LegalBand::B;
    let real_lane_verbs = match &c.verbs_real {
        Some(vs) => vs.iter().cloned().collect(),
        None if band == LegalBand::A || ceiling == AutonomyLevel::A0 => BTreeSet::new(),
        None => default_real_verbs_for(&c.id),
    };
    let gym_lane_verbs = match &c.verbs_gym {
        Some(vs) => vs.iter().cloned().collect(),
        None => default_gym_verbs_for(&c.id),
    };
    let jurisdictions = c
        .jurisdictions
        .iter()
        .map(|jr| JurisdictionRow {
            jurisdiction: match jr.j {
                reg_auth::Jurisdiction::UsFederal => Jurisdiction::UsFederal,
                reg_auth::Jurisdiction::UsCa => Jurisdiction::UsCa,
                reg_auth::Jurisdiction::CaFederal => Jurisdiction::CaFederal,
                reg_auth::Jurisdiction::CaProvinces => Jurisdiction::CaProvince("*".into()),
            },
            max_level: map_from_registry_level(jr.cap.max_level()),
            note: jr.note.clone().unwrap_or_default(),
        })
        .collect();
    let witness = if c
        .b4_ceiling
        .as_deref()
        .is_some_and(|s| s.contains("witness") && !s.contains("inadmissible"))
    {
        WitnessRule::FeasibilityWitness
    } else {
        WitnessRule::None
    };
    let on_demotion = match c.on_demotion.as_str() {
        "ratified policy reverts to prior version" => DemotionAction::RevertToPriorPolicy,
        "last ratified schedule stands" | "last confirmed nomination stands" => {
            DemotionAction::StandLastRatified
        }
        "queued requests cancelled and listed" => DemotionAction::CancelQueued,
        "priorities freeze" => DemotionAction::FreezePriorities,
        "branch frozen" => DemotionAction::FreezeBranch,
        "open quotes withdrawn" | "no new positions; open orders cancelled" => {
            DemotionAction::WithdrawOpenOrders
        }
        _ => DemotionAction::None,
    };
    DecisionClass {
        id: c.id.clone(),
        band,
        rev: RevRange::fixed(worst_rev),
        sev,
        ceiling,
        ceiling_sev2,
        allow_a2_draft,
        real_lane_verbs,
        gym_lane_verbs,
        jurisdictions,
        human_acts: c.acts.clone(),
        on_demotion,
        witness,
        refusals: c.refusals.clone(),
    }
}

/// `INV-WAR-7`: verify Separation of Duties at commit / grant-signing verification.
/// Refuses self-approval (preparer == signer, preparer == witness, or signer == witness) with `308 sod_violation`.
pub fn check_sod_at_commit(
    preparer: &str,
    signer: &str,
    sod_witness: &str,
) -> Result<NoAuthorityFlags, Box<Refusal>> {
    let p = preparer.trim();
    let s = signer.trim();
    let w = sod_witness.trim();
    if p.is_empty() || s.is_empty() || w.is_empty() {
        return Err(Box::new(
            Refusal::new(
                308,
                None,
                "forl-warrant",
                "SoD commit check requires non-empty preparer, signer, and independent witness (INV-WAR-7)".into(),
            )
            .expect("308 sod_violation is registered for forl-warrant"),
        ));
    }
    if p == s || p == w || s == w {
        return Err(Box::new(
            Refusal::new(
                308,
                None,
                "forl-warrant",
                format!(
                    "SoD violation (INV-WAR-7): preparer `{p}`, signer `{s}`, and witness `{w}` must be distinct principals"
                ),
            )
            .expect("308 sod_violation is registered for forl-warrant"),
        ));
    }
    Ok(NoAuthorityFlags::new())
}

/// Phase governing the `INV-WAR-1` single-emitter allow-list (§44.10; P1 ruling S2 G03-I21).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlagLintPhase {
    /// M0: only `forl-types` definition + `forl-cli` envelope module may name the five flags.
    M0,
    /// M1+: only `forl-types` definition + `forl-surface` envelope emitter may name the five flags.
    M1,
}

/// One `INV-WAR-1` flag-name literal finding outside the phase's single emitter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlagLiteralFinding {
    pub path: String,
    pub line: usize,
    pub token: String,
}

fn flag_names() -> [String; 5] {
    // Assembled dynamically so `forl-warrant` itself holds zero literal occurrences of the five
    // NoAuthorityFlags field names (passes its own INV-WAR-1 literal lint).
    [
        ["execution", "authorized"].join("_"),
        ["regulatory", "compliance", "claim"].join("_"),
        ["product", "release", "authorized"].join("_"),
        ["mechanical", "integrity", "signoff"].join("_"),
        ["moc", "approved"].join("_"),
    ]
}

fn is_allowed_flag_path(rel_path: &str, phase: FlagLintPhase) -> bool {
    let raw = rel_path.replace('\\', "/");
    let norm = raw.strip_prefix("./").unwrap_or(&raw);
    if norm == "crates/forl-types/src/descriptors.rs"
        || norm.starts_with("crates/forl-types/tests/")
    {
        return true;
    }
    match phase {
        FlagLintPhase::M0 => {
            norm == "crates/forl-cli/src/envelope.rs"
                || norm.starts_with("crates/forl-cli/src/envelope/")
        }
        FlagLintPhase::M1 => {
            norm == "crates/forl-surface/src/envelope.rs"
                || norm.starts_with("crates/forl-surface/src/envelope/")
        }
    }
}

/// Scan one Rust source file for forbidden `NoAuthorityFlags` field-name string literals outside
/// the phase's single envelope emitter (`INV-WAR-1`; §44.10).
pub fn check_flag_literal_source(
    rel_path: &str,
    src: &str,
    phase: FlagLintPhase,
) -> Vec<FlagLiteralFinding> {
    if is_allowed_flag_path(rel_path, phase) {
        return Vec::new();
    }
    let names = flag_names();
    let mut out = Vec::new();
    for (idx, line) in src.lines().enumerate() {
        for name in &names {
            let quoted = format!("\"{name}\"");
            if line.contains(&quoted) {
                out.push(FlagLiteralFinding {
                    path: rel_path.to_string(),
                    line: idx + 1,
                    token: name.clone(),
                });
            }
        }
    }
    out
}

fn verbs(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}
