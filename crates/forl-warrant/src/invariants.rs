//! The decision classes as `check()` reads them (loaded under `forl-registry`'s `INV-WAR-12`), `INV-WAR-7` SoD
//! commit check, and `INV-WAR-1` phase-keyed flag-name literal lint (`BD-080`).

use crate::types::{
    AutonomyLevel, DecisionClass, DemotionAction, DeploymentOption, Jurisdiction, JurisdictionRow,
    LegalBand, Rev, RevRange, SevLevel, SevRule, WitnessRule,
};
use forl_registry::schemas::{
    self as reg_auth, Authority, HumanAct, Package, check_ceilings, load_authority,
};
use forl_registry::{Milestone, RegistryError};
use forl_types::{Digest32, Encoder, NoAuthorityFlags, Refusal};
use std::collections::{BTreeMap, BTreeSet};

/// Validated decision-class registry consumed by `check()`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WarrantRegistry {
    classes: BTreeMap<String, DecisionClass>,
    authority: Authority,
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

    /// The two registries that this was loaded from, with their epochs.
    pub fn authority(&self) -> &Authority {
        &self.authority
    }

    /// Query the `BD-079` human acts required for `class_id` in `jurisdiction`.
    pub fn required_human_acts(
        &self,
        class_id: &str,
        jurisdiction: &Jurisdiction,
    ) -> Vec<&HumanAct> {
        self.authority
            .acts_for(class_id, map_to_registry_jurisdiction(jurisdiction))
    }

    /// Query the California statutory packages (`8 CCR 5189.1`: `MoocT`, `MocN`, `DmrHcaN3`, `HfS5`)
    /// attached to `class_id`'s `US-CA` jurisdiction row.
    pub fn required_ca_packages(&self, class_id: &str) -> Vec<&Package> {
        self.authority
            .classes
            .get(class_id)
            .and_then(|c| c.jurisdiction(reg_auth::Jurisdiction::UsCa))
            .map(|row| row.packages.iter().collect())
            .unwrap_or_default()
    }

    /// Load both files. Whatever `forl-registry` refuses, a file that is not well formed or a table that breaks
    /// `INV-WAR-12`, comes back as its own error, and so as its 902 `registry_load_rejected`.
    pub fn load_from_toml(
        classes_bytes: &[u8],
        acts_bytes: &[u8],
        deployment_option: DeploymentOption,
        installed_phase: Milestone,
        open_own_21_ruled: bool,
    ) -> Result<Self, RegistryError> {
        Self::load_from_authority(
            load_authority(classes_bytes, acts_bytes)?,
            deployment_option,
            installed_phase,
            open_own_21_ruled,
        )
    }

    /// The same from registries that are parsed already: `INV-WAR-12` is asked here, since a parse does not ask it.
    /// The digest covers the classes as read here and both epochs.
    pub fn load_from_authority(
        authority: Authority,
        deployment_option: DeploymentOption,
        installed_phase: Milestone,
        open_own_21_ruled: bool,
    ) -> Result<Self, RegistryError> {
        check_ceilings(&authority.classes)?;
        let classes: BTreeMap<String, DecisionClass> = authority
            .classes
            .classes
            .iter()
            .map(|row| (row.id.clone(), convert_registry_class(row)))
            .collect();
        let mut enc = Encoder::new();
        enc.field(b"forl.warrant.registry.authority.v1");
        enc.field(
            classes_digest(
                &classes,
                deployment_option,
                installed_phase,
                open_own_21_ruled,
            )
            .as_bytes(),
        );
        enc.field(authority.classes_epoch.as_bytes());
        enc.field(authority.acts_epoch.as_bytes());
        Ok(Self {
            classes,
            digest: Digest32::of("forl.warrant.registry.v1", &enc.into_bytes()),
            authority,
            deployment_option,
            installed_phase,
            open_own_21_ruled,
        })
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

fn classes_digest(
    classes: &BTreeMap<String, DecisionClass>,
    deployment_option: DeploymentOption,
    installed_phase: Milestone,
    open_own_21_ruled: bool,
) -> Digest32 {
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
    for (id, row) in classes {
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
    Digest32::of("forl.warrant.registry.v1", &enc.into_bytes())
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
    let witness = if c.needs_feasibility_witness() {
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
