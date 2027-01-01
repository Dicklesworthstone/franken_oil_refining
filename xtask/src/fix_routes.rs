//! The phase-aware fix-route check: BD-031's WK0 slice of §60.9's fix routes (INV-SG-7 is BD-196's).
//!
//! Every `FixKind` variant has exactly one route class (§60.9):
//! - a registered verb;
//! - a registered human act;
//! - a retry of the refusing verb with typed parameter changes;
//! - or a host or manifest remedy.
//!
//! A verb route resolves only to a verb installed at or before the earliest phase the refusal can be raised in, so a
//! verb installed at M1 never satisfies an M0 row. §60.9 preserves two row routes: 705 → `confirm_commit` and 713 →
//! `entrant_register --training-cutoff`.
//!
//! `registries/verbs.toml` arrives with BD-101/BD-196. Until then the verb table is a phase-tagged fixture
//! (`tests/fixtures/bd_031/routes/`), as BD-031 directs. The check is re-run against the live verb registry when
//! BD-196 lands. Human acts are the live `registries/human_acts.toml` (§44.7; ADR-030).

use forl_registry::schemas::{Fix, HumanActsRows, Raiser, RefusalsRows};
use forl_types::FixKind;
use std::collections::{BTreeMap, BTreeSet};

/// How a remedy is carried out (§60.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteClass {
    /// A registered verb: any one of these, where installed. A `--flag` token must be a flag of that verb.
    Verb(&'static [&'static str]),
    /// A registered human act.
    HumanAct,
    /// A retry of the refusing verb with typed parameter changes.
    ParameterRetry,
    /// A host or manifest remedy, `Fix::None { why }` included.
    HostRemedy,
}

/// §60.9's route for each `FixKind` variant. The match has no wildcard arm, so a new variant does not compile until it
/// is routed.
pub const fn route_class(kind: FixKind) -> RouteClass {
    match kind {
        FixKind::OpenReconCase => RouteClass::Verb(&["investigate_open"]),
        FixKind::RegisterStudy => RouteClass::Verb(&["study_declare"]),
        FixKind::ObtainGrant => RouteClass::Verb(&["grant sign"]),
        FixKind::ReplanAfter => RouteClass::Verb(&["sitrep", "state_query"]),
        FixKind::RunSimulation => RouteClass::Verb(&["plan_solve", "whatif", "sandbox_step"]),
        FixKind::AddMeasurement => RouteClass::Verb(&["effect_prepare --class"]),
        FixKind::HumanAct { .. } => RouteClass::HumanAct,
        FixKind::SupplyInput { .. }
        | FixKind::NarrowDomain
        | FixKind::RaiseWorkBudget
        | FixKind::Reanchor
        | FixKind::NarrowClaim { .. }
        | FixKind::ResolveEffectFirst
        | FixKind::AttachAdmissibleClaimOrRemoveDecisiveness
        | FixKind::ResolveOrAcknowledgeGap => RouteClass::ParameterRetry,
        FixKind::UseAttestedOsEntropy
        | FixKind::UseAdmittedPin
        | FixKind::RerunOnAdmittedCatalogue
        | FixKind::DeclareIntegralPeriod
        | FixKind::DeclarePrecedence
        | FixKind::FixBasisMap
        | FixKind::SourceBinaryInteraction
        | FixKind::ObtainRights
        | FixKind::None { .. } => RouteClass::HostRemedy,
    }
}

/// Every `FixKind` variant, in §60.9's order, with placeholder arguments. [`route_class`]'s match forces a route for a
/// new variant; `xtask/tests/bd_031_routes.rs` checks this list against §60.9's enum and the catalogue generator's.
pub const ALL: [FixKind; 24] = [
    FixKind::OpenReconCase,
    FixKind::FixBasisMap,
    FixKind::NarrowDomain,
    FixKind::RaiseWorkBudget,
    FixKind::SupplyInput { field: "" },
    FixKind::Reanchor,
    FixKind::RerunOnAdmittedCatalogue,
    FixKind::UseAdmittedPin,
    FixKind::ObtainGrant,
    FixKind::HumanAct { act: "" },
    FixKind::NarrowClaim { class: "" },
    FixKind::AddMeasurement,
    FixKind::DeclareIntegralPeriod,
    FixKind::DeclarePrecedence,
    FixKind::ResolveEffectFirst,
    FixKind::RegisterStudy,
    FixKind::ObtainRights,
    FixKind::ReplanAfter,
    FixKind::AttachAdmissibleClaimOrRemoveDecisiveness,
    FixKind::ResolveOrAcknowledgeGap,
    FixKind::RunSimulation,
    FixKind::SourceBinaryInteraction,
    FixKind::UseAttestedOsEntropy,
    FixKind::None { why: "" },
];

/// The registry's spelling of a variant (`SupplyInput`), from forl-types' snake key (`supply_input`).
pub fn variant_name(kind: FixKind) -> String {
    kind.key()
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// The variant a registry `fix.kind` names, if any.
pub fn variant_of(kind: &str) -> Option<FixKind> {
    ALL.into_iter().find(|k| variant_name(*k) == kind)
}

/// Row routes §60.9 preserves ahead of the row's `FixKind`.
pub const PRESERVED: [(u16, &[&str]); 2] = [
    (705, &["confirm_commit"]),
    (713, &["entrant_register --training-cutoff"]),
];

/// An input that a verb buys (§60.9's row 212). It can be supplied by hand before that verb is there.
pub const BOUGHT: (u16, &str, &str) = (212, "assay_missing", "effect_prepare --class DC-LAB");

/// The phases in order. `M2` is the step both M2 branches share.
pub fn phase_rank(phase: &str) -> Option<u8> {
    Some(match phase {
        "WK0" => 0,
        "M0" => 1,
        "M1" => 2,
        "M2" | "M2-PILOT" | "M2-PUBLIC" => 3,
        "M3" => 4,
        "M4" => 5,
        "M5" => 6,
        "M6" => 7,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Verb {
    phase: String,
    rank: u8,
    flags: BTreeSet<String>,
}

/// A phase-tagged verb table: `[[verb]] name, phase, flags`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VerbTable {
    verbs: BTreeMap<String, Verb>,
}

impl VerbTable {
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc: toml::Table = text.parse().map_err(|e| format!("verb table: {e}"))?;
        if let Some(k) = doc.keys().find(|k| *k != "verb") {
            return Err(format!(
                "unknown key `{k}` (a verb table has [[verb]] rows)"
            ));
        }
        let mut table = Self::default();
        let rows = match doc.get("verb") {
            None => &[][..],
            Some(toml::Value::Array(rows)) => rows,
            Some(_) => return Err("`verb` must be an array of tables".to_owned()),
        };
        let text_of = |t: &toml::Table, key: &str| -> Result<String, String> {
            t.get(key)
                .and_then(toml::Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("missing or empty `{key}`"))
        };
        for row in rows {
            let row = row.as_table().ok_or("[[verb]] must be tables")?;
            let known = |k: &String| ["name", "phase", "flags"].contains(&k.as_str());
            if let Some(k) = row.keys().find(|k| !known(k)) {
                return Err(format!("unknown field `{k}`"));
            }
            let name = text_of(row, "name")?;
            let phase = text_of(row, "phase")?;
            let rank =
                phase_rank(&phase).ok_or_else(|| format!("verb {name}: unknown phase {phase}"))?;
            let flags = match row.get("flags") {
                None => BTreeSet::new(),
                Some(toml::Value::Array(items)) => items
                    .iter()
                    .map(|f| {
                        f.as_str()
                            .filter(|s| s.starts_with("--"))
                            .map(str::to_owned)
                            .ok_or_else(|| format!("verb {name}: a flag must be a `--name` string"))
                    })
                    .collect::<Result<_, _>>()?,
                Some(_) => return Err(format!("verb {name}: `flags` must be an array")),
            };
            if table
                .verbs
                .insert(name.clone(), Verb { phase, rank, flags })
                .is_some()
            {
                return Err(format!("verb {name} is listed twice"));
            }
        }
        Ok(table)
    }

    /// Whether `target` (`verb words [--flag [value] ...]`) is installed by phase rank `rank`, and if not, why.
    fn resolves(&self, target: &str, rank: u8) -> Result<(), String> {
        let words: Vec<&str> = target.split_whitespace().collect();
        let split = words
            .iter()
            .position(|w| w.starts_with("--"))
            .unwrap_or(words.len());
        let name = words[..split].join(" ");
        let Some(verb) = self.verbs.get(&name) else {
            return Err(format!("`{name}` is not registered"));
        };
        if verb.rank > rank {
            return Err(format!("`{name}` is installed only from {}", verb.phase));
        }
        let mut flags = words[split..].iter().filter(|w| w.starts_with("--"));
        if let Some(flag) = flags.find(|f| !verb.flags.contains(**f)) {
            return Err(format!("`{name}` has no flag {flag}"));
        }
        Ok(())
    }
}

/// The registered human acts by id and by act text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActTable(BTreeMap<String, String>);

impl ActTable {
    /// Refuses two acts with one text: a remedy naming it would have no single owner.
    pub fn new(rows: &HumanActsRows) -> Result<Self, String> {
        let mut names = BTreeMap::new();
        for a in &rows.acts {
            for name in [&a.id, &a.act] {
                if let Some(other) = names.insert(name.clone(), a.id.clone()) {
                    return Err(format!("{other} and {} are both named {name:?}", a.id));
                }
            }
        }
        Ok(Self(names))
    }

    /// The id of the act a remedy names: a registered id, or a registered act's text. Open-question ids after the text
    /// (`owner ruling OPEN-OWN-19`) say which question the act is for.
    pub fn resolve(&self, named: &str) -> Option<&str> {
        let mut words: Vec<&str> = named.split_whitespace().collect();
        while words.len() > 1
            && words
                .last()
                .is_some_and(|w| *w == "/" || w.starts_with("OPEN-"))
        {
            words.pop();
        }
        let text = words.join(" ");
        self.0.get(text.trim_end_matches(',')).map(String::as_str)
    }
}

/// One route the check could not resolve.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RouteFinding {
    pub code: u16,
    pub subcase: Option<String>,
    pub rule: &'static str,
    pub detail: String,
}

/// A resolved route, for the report.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Resolved {
    pub code: u16,
    pub subcase: Option<String>,
    pub phase: String,
    pub route: String,
}

/// The earliest phase any raiser can raise in, by rank and name.
fn earliest(raisers: &[Raiser]) -> Result<(u8, String), String> {
    let mut best: Option<(u8, String)> = None;
    for r in raisers {
        let rank = phase_rank(&r.phase)
            .ok_or_else(|| format!("{} has unknown phase {}", r.krate, r.phase))?;
        if best.as_ref().is_none_or(|(b, _)| rank < *b) {
            best = Some((rank, r.phase.clone()));
        }
    }
    best.ok_or_else(|| "no raiser".to_owned())
}

/// The route for one remedy raised from phase rank `rank`, or the rule it breaks and why.
fn route(
    fix: &Fix,
    preserved: Option<&'static [&'static str]>,
    table: &VerbTable,
    acts: &ActTable,
    rank: u8,
) -> Result<String, (&'static str, String)> {
    let class = match preserved {
        Some(targets) => RouteClass::Verb(targets),
        None => match variant_of(&fix.kind) {
            Some(kind) => route_class(kind),
            None => {
                return Err((
                    "fix_unrouted",
                    format!("fix kind {} is not a FixKind variant", fix.kind),
                ));
            }
        },
    };
    match class {
        RouteClass::Verb(targets) => {
            let mut why = Vec::new();
            for target in targets {
                match table.resolves(target, rank) {
                    Ok(()) => return Ok(format!("verb: {target}")),
                    Err(e) => why.push(e),
                }
            }
            Err((
                "route_unresolved",
                format!("offers {}; {}", targets.join(" | "), why.join("; ")),
            ))
        }
        RouteClass::HumanAct => {
            let act = fix.act.as_deref().unwrap_or_default();
            match acts.resolve(act) {
                Some(id) => Ok(format!("act: {id}")),
                None => Err((
                    "act_unregistered",
                    format!("human act {act:?} is not registered"),
                )),
            }
        }
        RouteClass::ParameterRetry => {
            // SupplyInput and NarrowClaim retry with a named parameter; the other retries are typed by their kind.
            let parameter = match fix.kind.as_str() {
                "SupplyInput" => fix.field.as_deref(),
                "NarrowClaim" => fix.class.as_deref(),
                _ => return Ok(format!("retry: {}", fix.kind)),
            };
            match parameter.filter(|p| !p.trim().is_empty()) {
                Some(p) => Ok(format!("retry: {} {p}", fix.kind)),
                None => Err((
                    "untyped_retry",
                    format!("{} names no typed parameter", fix.kind),
                )),
            }
        }
        RouteClass::HostRemedy => {
            if fix.kind == "None" && fix.why.as_deref().is_none_or(|w| w.trim().is_empty()) {
                Err((
                    "host_remedy_unexplained",
                    "Fix::None carries no `why`".to_owned(),
                ))
            } else {
                Ok(format!("host: {}", fix.kind))
            }
        }
    }
}

/// Route every row and subcase of `rows` against `table` and `acts`. A subcase without its own `fix` takes its row's, preserved
/// route included; a subcase without its own raisers takes its row's. Returns the resolved routes and the findings,
/// both sorted.
pub fn check(
    rows: &RefusalsRows,
    table: &VerbTable,
    acts: &ActTable,
) -> (Vec<Resolved>, Vec<RouteFinding>) {
    /// (code, subcase, the fix that applies, the raisers that apply, whether the row's preserved route applies).
    type Entry<'r> = (u16, Option<&'r str>, &'r Fix, &'r [Raiser], bool);
    let mut resolved = Vec::new();
    let mut findings = Vec::new();
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (code, row) in &rows.rows {
        entries.push((*code, None, &row.fix, &row.raised_by, true));
    }
    for ((code, key), sub) in &rows.subcases {
        let Some(row) = rows.rows.get(code) else {
            continue;
        };
        let raisers: &[Raiser] = if sub.raised_by.is_empty() {
            &row.raised_by
        } else {
            &sub.raised_by
        };
        entries.push((
            *code,
            Some(key.as_str()),
            sub.fix.as_ref().unwrap_or(&row.fix),
            raisers,
            sub.fix.is_none(),
        ));
    }
    for (code, subcase, fix, raisers, row_fix) in entries {
        let subcase = subcase.map(str::to_owned);
        let preserved = PRESERVED
            .iter()
            .find(|(c, _)| row_fix && *c == code)
            .map(|(_, target)| *target);
        match earliest(raisers) {
            Err(why) => findings.push(RouteFinding {
                code,
                subcase,
                rule: "phase_unknown",
                detail: why,
            }),
            Ok((rank, phase)) => match route(fix, preserved, table, acts, rank).and_then(|route| {
                if (code, subcase.as_deref()) != (BOUGHT.0, Some(BOUGHT.1)) {
                    return Ok(route);
                }
                // The verb that buys the input has to be there when the last of the raisers is.
                let last = raisers.iter().filter_map(|r| phase_rank(&r.phase)).max();
                let found = table.resolves(BOUGHT.2, last.unwrap_or(rank));
                found.map_err(|why| ("route_unresolved", why))?;
                Ok(format!("{route}, bought by {}", BOUGHT.2))
            }) {
                Ok(route) => resolved.push(Resolved {
                    code,
                    subcase,
                    phase,
                    route,
                }),
                Err((rule, detail)) => findings.push(RouteFinding {
                    code,
                    subcase,
                    rule,
                    detail: format!("raised from {phase}: {detail}"),
                }),
            },
        }
    }
    resolved.sort();
    findings.sort();
    (resolved, findings)
}
