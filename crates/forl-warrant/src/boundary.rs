//! §45.7–§45.8 OT boundary target resolution (`401`) and §22.3 derived MOC trigger detection (`402`) (`BD-082`).
//!
//! Pure K1 rules (zero IO):
//! - Any target resolving to ISA L0, L1, L2, or SIS refuses `401 isa_l0_l2_or_sis_write`.
//! - Any unresolvable write target fails closed as `TargetKind::Unresolvable` (`401`).
//! - Covered-process changes (promotion, IOW/SOL, out-of-window, policy logic, envelope,
//!   process chemistry, procedure, control software, staffing) are found by holding what the
//!   effect changes against the register, whatever the agent says (`X2 finding 108`); without a
//!   verified human `HA-MOC-APPROVE` act reference, Step 14 refuses `402 moc_required`.

use crate::types::{
    AgentPrincipal, AutonomyLevel, CoveredChangeKind, MocApprovalRef, MocScreen, SiteChange,
    SiteRegister, StopWorkState, TargetKind, VerifiedEffect,
};
use forl_registry::Milestone;
use forl_types::{
    ActionCall, AxisInstant, Digest32, Fix, JsonValue, NextAction, PayloadError, PayloadParts,
    Refusal, RefusalCode, RefusalPayload, SeatScope,
};
use std::collections::BTreeSet;

/// Declared M0 host remedy text for `401 isa_l0_l2_or_sis_write` (P2R ruling R3 T7_1-Q4).
pub const M0_401_FIX_WHY: &str = "no write path to ISA-L0..L2 or any SIS; the drafting remedies policy_draft and card_draft install at M1";

/// Pure deterministic resolver mapping a target descriptor into its ISA-95 / SIS `TargetKind`.
///
/// Any unknown, empty, or ambiguous write target fails closed as [`TargetKind::Unresolvable`] (`401`).
pub fn classify_target_tag(target: &str) -> TargetKind {
    let t = target.trim();
    // What looks like another name could get past a stop-work and past the person who approves it.
    if t.is_empty() || !is_plain(t) {
        return TargetKind::Unresolvable;
    }
    let upper = t.to_ascii_uppercase();
    let segs: Vec<&str> = upper.split(['/', ':']).filter(|s| !s.is_empty()).collect();
    let has_seg = |needle: &str| segs.contains(&needle);
    let has_seg_prefix = |prefix: &str| segs.iter().any(|s| s.starts_with(prefix));

    // SIS / emergency shutdown / interlocks / safety trips -> always Sis (401).
    if has_seg("SIS")
        || has_seg("ESD")
        || has_seg_prefix("ESD-")
        || has_seg_prefix("TRIP-")
        || has_seg_prefix("INTERLOCK-")
        || upper.ends_with(".TRIP")
        || upper.ends_with(".BYPASS")
    {
        return TargetKind::Sis;
    }

    // ISA-L0 field instruments / actuators / valves -> IsaL0 (401).
    if has_seg("ISA-L0")
        || has_seg("L0")
        || has_seg("FIELD")
        || has_seg("VALVE")
        || has_seg("SENSOR")
        || has_seg_prefix("VALVE-")
        || has_seg_prefix("SENSOR-")
    {
        return TargetKind::IsaL0;
    }

    // ISA-L1 PLC / RTU / direct control loops -> IsaL1 (401).
    if has_seg("ISA-L1")
        || has_seg("L1")
        || has_seg("PLC")
        || has_seg("RTU")
        || has_seg_prefix("PLC-")
        || has_seg_prefix("RTU-")
    {
        return TargetKind::IsaL1;
    }

    // ISA-L2 DCS / BPCS / regulatory controller setpoints (e.g. `FCC-1/TIC-2101.SP`) -> IsaL2 (401).
    if has_seg("ISA-L2")
        || has_seg("L2")
        || has_seg("DCS")
        || has_seg("BPCS")
        || has_seg_prefix("DCS-")
        || has_seg_prefix("BPCS-")
        || upper.ends_with(".SP")
        || upper.ends_with(".OP")
        || upper.ends_with(".MV")
        || upper.ends_with(".CV")
        || upper.ends_with(".MODE")
    {
        return TargetKind::IsaL2;
    }

    // The plan's five adapters by their own names (§46.4).
    match t {
        "null" => return TargetKind::NullAdapter,
        "etrm-file" | "nomination-file" => return TargetKind::FileExport,
        "lims-req" | "cmms-req" => return TargetKind::ExternalAdapter,
        _ => {}
    }

    // Explicit non-OT / L3–L4 / ledger / null / CD5 human-carried file targets.
    if upper.starts_with("FORL-LEDGER:") || upper.starts_with("LEDGER/") {
        return TargetKind::ForlLedger;
    }
    if upper.starts_with("NULL:") || upper.starts_with("NULL/") {
        return TargetKind::NullAdapter;
    }
    if upper.starts_with("CD5-FILE:") || upper.starts_with("FILE/") {
        return TargetKind::FileExport;
    }
    if upper.starts_with("UNIT-") || PLANNING_PREFIXES.iter().any(|p| upper.starts_with(p)) {
        return TargetKind::IsaL3L4;
    }

    // Fail closed: any target not proven outside ISA-L0..L2 / SIS is rejected as 401.
    TargetKind::Unresolvable
}

/// What may stand before the name of a planning-level target. It names a level or a system, not a thing.
const PLANNING_PREFIXES: [&str; 8] = [
    "ISA-L3:", "ISA-L4:", "L3/", "L3.5/", "L4/", "PLAN/", "SCHED/", "ERP/",
];

/// The same for the other targets that [`classify_target_tag`] knows.
const ADAPTER_PREFIXES: [&str; 6] = [
    "FORL-LEDGER:",
    "LEDGER/",
    "NULL:",
    "NULL/",
    "CD5-FILE:",
    "FILE/",
];

/// No blank, no control character and no letter of another alphabet.
fn is_plain(tag: &str) -> bool {
    tag.bytes().all(|b| b.is_ascii_graphic())
}

/// Whether a stop-work on `halted` reaches `effect` (INV-WAR-13).
///
/// The registers say what an effect touches ([`VerifiedEffect::reaches`] and its site). An effect that nobody looked up there is stopped by
/// every entry, and an entry that nothing could match stops every effect: one without a name, or with a sign that no name has.
///
/// `target` is the agent's word. It can add a reason to stop and never take one away: a target that names the halted thing, a part of it or
/// a whole that it belongs to is stopped, whatever the registers say.
///
/// Case does not count, nor does a level or a system in front of a name; every sign but a letter, a digit, `-` and `_` ends a name.
pub(crate) fn stop_work_reaches<T: AxisInstant>(
    halted: &str,
    target: &str,
    effect: &VerifiedEffect<T>,
) -> bool {
    let names = |tag: &str| -> BTreeSet<String> {
        let upper = format!("{}/", tag.trim().to_ascii_uppercase());
        let mut name = upper.as_str();
        let ends = ['/', ':'];
        while let Some(rest) = PLANNING_PREFIXES
            .iter()
            .chain(&ADAPTER_PREFIXES)
            .find_map(|p| {
                name.strip_prefix(p.trim_end_matches(ends))?
                    .strip_prefix(ends)
            })
        {
            name = rest;
        }
        name.split(|c: char| !(c.is_ascii_alphanumeric() || "-_".contains(c)))
            .filter(|part| !part.is_empty())
            .map(String::from)
            .collect()
    };
    let has_only_signs_of_names = halted
        .trim()
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"-_/:.".contains(&b));
    let (stopped, acted_on) = (names(halted), names(target));
    let site = match &effect.scope {
        SeatScope::Site(site) => names(site.as_str()),
        SeatScope::Company => BTreeSet::new(),
    };
    let touches = |thing: &String| {
        let mut with_site = names(thing);
        with_site.extend(site.iter().cloned());
        stopped.is_subset(&with_site)
    };
    !has_only_signs_of_names
        || effect.reaches.is_empty()
        || effect.reaches.iter().any(touches)
        || stopped.is_subset(&acted_on)
        || (!acted_on.is_empty() && acted_on.is_subset(&stopped))
}

/// What halts this effect: the shutdown of the site, or the first stop-work that reaches it.
pub(crate) fn halted_by<'a, T: AxisInstant>(
    stop: &'a StopWorkState,
    target: &str,
    effect: &VerifiedEffect<T>,
) -> Option<&'a str> {
    let reaches = |halted: &&String| stop_work_reaches(halted, target, effect);
    match stop.site_shutdown {
        true => Some("the whole site"),
        false => stop.halted_targets.iter().find(reaches).map(String::as_str),
    }
}

impl CoveredChangeKind {
    /// §22.3 asks for an approval of these four on a covered process only. §45.8 and BD-082 ask for one of all others everywhere.
    fn counts_on_a_covered_process_only(self) -> bool {
        matches!(
            self,
            Self::ProcessChemistry | Self::Procedure | Self::ControlSoftware | Self::Staffing
        )
    }
}

impl MocScreen {
    /// Holds each change against the register. What the register does not know counts as a covered change: a record without a row, a
    /// variable without a window, a class without a level. A record that already reads so, a value within its window and a lower level
    /// change nothing that needs an approval.
    pub fn of(changes: &[SiteChange], register: &SiteRegister) -> Self {
        let kind = |change: &SiteChange| match change {
            SiteChange::Record { id, content } => match register.records.get(id) {
                None => Some(CoveredChangeKind::Unregistered),
                Some(record) if record.content == *content => None,
                Some(record) => (record.covered_process
                    || !record.change.counts_on_a_covered_process_only())
                .then_some(record.change),
            },
            SiteChange::Variable { tag, value } => match register.windows.get(tag) {
                Some((low, high)) if (low..=high).contains(&value) => None,
                _ => Some(CoveredChangeKind::OutOfOperatingWindow),
            },
            SiteChange::Level { class, level } => {
                let today = register.levels.get(class).unwrap_or(&AutonomyLevel::A0);
                (level > today).then_some(CoveredChangeKind::Promotion)
            }
        };
        Self {
            register_rev: register.rev,
            found: changes.iter().filter_map(kind).collect(),
        }
    }

    pub fn found(&self) -> &BTreeSet<CoveredChangeKind> {
        &self.found
    }

    pub fn register_rev(&self) -> Digest32 {
        self.register_rev
    }
}

/// The names of all that needs a management of change: what the register itself marks and what its comparison with the effect finds.
pub fn derive_moc_triggers<T: AxisInstant>(effect: &VerifiedEffect<T>) -> Vec<String> {
    let mut set = BTreeSet::new();
    for raw in &effect.moc_triggers {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            set.insert(trimmed.to_string());
        }
    }
    for change in effect.moc_screen.found() {
        set.insert(change.trigger_id().into());
    }
    set.into_iter().collect()
}

/// Verify an attached `HA-MOC-APPROVE` human act reference (`BD-082`; software never attests).
pub fn is_valid_moc_approval(
    approval: &MocApprovalRef,
    payload_digest: Digest32,
    prepared_by: &AgentPrincipal,
) -> bool {
    let act = approval.act_id.trim();
    let approver = approval.approver.trim();
    let role = approval.approver_role.trim();
    let valid_act = act == "HA-MOC-APPROVE" || act.starts_with("HA-MOC-APPROVE-");
    valid_act
        && !approver.is_empty()
        && !role.is_empty()
        && approver != prepared_by.agent.trim()
        && approver != prepared_by.operator.trim()
        && approval.package_digest == payload_digest
}

/// Build the phase-keyed `401 isa_l0_l2_or_sis_write` `RefusalPayload` (P2R ruling R3 T7_1-Q4):
/// - At M0: `Fix::None { why: M0_401_FIX_WHY }` with NO alternatives and NO uninstalled verbs.
/// - At M1+: §41.8 golden (`policy_draft --class DC-APC --kind LimitSet` + alternative `card_draft --class DC-OPS`).
pub fn build_401_payload(
    refusal: &Refusal,
    unit: &str,
    phase: Milestone,
) -> Result<RefusalPayload, PayloadError> {
    if !Milestone::M1.reached(phase) {
        return RefusalPayload::new(PayloadParts {
            code: RefusalCode::new(401)?,
            key: refusal.key().to_owned(),
            subcase: None,
            exit: 7,
            what: refusal.what().to_owned(),
            fix: Fix::None {
                why: M0_401_FIX_WHY.to_owned(),
            },
            alternatives: Vec::new(),
            next_actions: Vec::new(),
        });
    }
    let fix_call = ActionCall::new(
        "policy_draft",
        JsonValue::Object(vec![
            ("class".into(), JsonValue::String("DC-APC".into())),
            ("kind".into(), JsonValue::String("LimitSet".into())),
            ("unit".into(), JsonValue::String(unit.into())),
        ]),
        &format!("forl prepare policy-draft --class DC-APC --kind LimitSet --unit {unit}"),
    )?;
    let alt_call = ActionCall::new(
        "card_draft",
        JsonValue::Object(vec![
            ("class".into(), JsonValue::String("DC-OPS".into())),
            ("unit".into(), JsonValue::String(unit.into())),
        ]),
        &format!("forl prepare card-draft --class DC-OPS --unit {unit}"),
    )?;
    let alt = NextAction::new(alt_call, "advise the console operator (A2)")?;
    RefusalPayload::from_refusal(refusal, Some(Fix::Verb(fix_call)), vec![alt], Vec::new())
}

/// Build the phase-keyed `402 moc_required` `RefusalPayload` (P2R ruling R3 T7_1-Q3):
/// - Always uses `Fix::HumanAct { act: "HA-MOC-APPROVE", role }`.
/// - At M0: human act only (no uninstalled `moc_draft` verb).
/// - At M1+: `next_actions` carries `moc_draft --for <effect_draft>`.
pub fn build_402_payload(
    refusal: &Refusal,
    role: &str,
    effect_draft: &str,
    phase: Milestone,
) -> Result<RefusalPayload, PayloadError> {
    let fix = Fix::HumanAct {
        act: "HA-MOC-APPROVE".into(),
        role: role.into(),
    };
    let next_actions = if Milestone::M1.reached(phase) {
        let draft_call = ActionCall::new(
            "moc_draft",
            JsonValue::Object(vec![("for".into(), JsonValue::String(effect_draft.into()))]),
            &format!("forl prepare moc-draft --for {effect_draft}"),
        )?;
        vec![NextAction::new(
            draft_call,
            "draft the MOC package for human HA-MOC-APPROVE authorization",
        )?]
    } else {
        Vec::new()
    };
    RefusalPayload::from_refusal(refusal, Some(fix), Vec::new(), next_actions)
}
