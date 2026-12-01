//! `human_budget.toml` (BD-018), `open_data_02_rows.toml` (BD-342), `premise_attribution.toml` (BD-020) and
//! `tenants.toml` (rows from BD-331).

use crate::ids::{self, IdKind};
use crate::read::{Obj, R, document, invariant, is_utc_instant};
use crate::toml::Value;
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::{Digest32, IdCell, RegionId, TenantId};
use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------------------------------------------------
// human_budget.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The human-review budget's schema (BD-018).
pub struct HumanBudget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approver {
    pub cards_per_day_cap: u32,
    pub minutes_per_card: u32,
    pub minutes_per_day: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Role {
    pub role: String,
    pub label: String,
    pub owner_confirmed: bool,
    pub quota: u32,
    pub source: String,
    pub unit: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Demand {
    pub role: String,
    pub label: String,
    pub consumer: String,
    pub approvers: Option<u32>,
    pub arm: Option<String>,
    pub audit_minutes_per_task: Option<u32>,
    pub lambda_class: Option<u32>,
    pub owner_confirmed: Option<bool>,
    pub salt_fraction: Option<f64>,
    pub salts: Option<u32>,
    pub tasks: Option<u32>,
    pub window_weeks: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HumanBudgetRows {
    pub bead: String,
    pub roles_only: bool,
    pub approver: Approver,
    pub roles: BTreeMap<String, Role>,
    /// Demand rows in file order (labels repeat; the order is the table's).
    pub demands: Vec<Demand>,
}

const BUDGET: &str = "human_budget";

fn strings<'v>(v: &'v Value, out: &mut Vec<&'v str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Table(t) => t.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

impl RegistrySchema for HumanBudget {
    const NAME: &'static str = BUDGET;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-018";
    type Rows = HumanBudgetRows;

    fn count(rows: &HumanBudgetRows) -> usize {
        rows.roles.len() + rows.demands.len()
    }

    fn parse(bytes: &[u8]) -> R<HumanBudgetRows> {
        let t = document(BUDGET, bytes)?;
        let mut root = Obj::root(BUDGET, &t);
        let mut m = root.table("meta")?;
        m.version("version", 1)?;
        let bead = m.id("bead", IdKind::Bead)?;
        let roles_only = m.bool("roles_only")?;
        m.finish()?;
        let mut a = root.table("approver")?;
        let approver = Approver {
            cards_per_day_cap: a.uint("cards_per_day_cap")?,
            minutes_per_card: a.uint("minutes_per_card")?,
            minutes_per_day: a.uint("minutes_per_day")?,
        };
        a.finish()?;
        let mut roles = BTreeMap::new();
        for mut o in root.tables("role")? {
            let role = o.text("role")?;
            o.set_row(role.clone());
            let r = Role {
                role: role.clone(),
                label: o.text("label")?,
                owner_confirmed: o.bool("owner_confirmed")?,
                quota: o.uint("quota")?,
                source: o.text("source")?,
                unit: o.text("unit")?,
            };
            o.finish()?;
            if roles.insert(role.clone(), r).is_some() {
                return Err(invariant(
                    BUDGET,
                    "human_budget/duplicate-role",
                    &role,
                    "role",
                    "a second row for this role",
                ));
            }
        }
        let mut demands = Vec::new();
        for mut o in root.tables("demand")? {
            let role = o.text("role")?;
            o.set_row(role.clone());
            let d = Demand {
                role: role.clone(),
                label: o.text("label")?,
                consumer: o.text("consumer")?,
                approvers: o.opt_uint("approvers")?,
                arm: o.opt_str("arm")?,
                audit_minutes_per_task: o.opt_uint("audit_minutes_per_task")?,
                lambda_class: o.opt_uint("lambda_class")?,
                owner_confirmed: o.opt_bool("owner_confirmed")?,
                salt_fraction: o.opt_float("salt_fraction")?,
                salts: o.opt_uint("salts")?,
                tasks: o.opt_uint("tasks")?,
                window_weeks: o.opt_uint("window_weeks")?,
            };
            if d.salt_fraction.is_some_and(|f| !(0.0..=1.0).contains(&f)) {
                return o.fail(ErrorKind::BadValue, "salt_fraction", "a fraction in [0, 1]");
            }
            if !roles.contains_key(&role) {
                return Err(o.invariant(
                    "human_budget/demand-role-unknown",
                    "role",
                    format!("no [[role]] row {role:?}"),
                ));
            }
            o.finish()?;
            demands.push(d);
        }
        root.finish()?;
        if roles_only {
            let mut all = Vec::new();
            for v in t.values() {
                strings(v, &mut all);
            }
            if all.iter().any(|s| s.contains('@')) {
                return Err(invariant(
                    BUDGET,
                    "human_budget/personal-data",
                    "-",
                    "-",
                    "roles_only: rows name roles, never an address",
                ));
            }
        }
        Ok(HumanBudgetRows {
            bead,
            roles_only,
            approver,
            roles,
            demands,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// open_data_02_rows.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The OPEN-DATA-02 rights packet's schema (BD-342).
pub struct OpenData02Rows;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    pub bead: String,
    pub captured_utc: String,
    pub open_item: String,
    pub phase: Milestone,
    pub rows: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotKind {
    TermsPage,
    DatasetPage,
    CaptureFailureRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermsSnapshot {
    pub url: String,
    pub kind: SnapshotKind,
    pub http_status: u16,
    pub bytes: u64,
    pub blake3: Digest32,
    pub captured_utc: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataRow {
    pub src_id: String,
    pub dataset: String,
    pub publisher: String,
    pub priority: u32,
    pub pp: bool,
    pub public_products: Vec<String>,
    pub rights_current: String,
    pub rights_d10v2: String,
    pub rr5_licence_terms: String,
    pub ruling: String,
    pub fail_closed_default: String,
    pub decide_by_before: String,
    pub terms_snapshot: TermsSnapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenData02RowsRows {
    pub packet: Packet,
    pub rows: BTreeMap<String, DataRow>,
}

const OD02: &str = "open_data_02_rows";

impl RegistrySchema for OpenData02Rows {
    const NAME: &'static str = OD02;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-342";
    type Rows = OpenData02RowsRows;

    fn count(rows: &OpenData02RowsRows) -> usize {
        rows.rows.len()
    }

    fn parse(bytes: &[u8]) -> R<OpenData02RowsRows> {
        let t = document(OD02, bytes)?;
        let mut root = Obj::root(OD02, &t);
        let mut p = root.table("packet")?;
        let ph = p.str("phase")?;
        let Some(phase) = Milestone::parse(&ph) else {
            return p.fail(
                ErrorKind::BadValue,
                "phase",
                format!("{ph:?} is not a milestone"),
            );
        };
        let packet = Packet {
            bead: p.id("bead", IdKind::Bead)?,
            captured_utc: p.str("captured_utc")?,
            open_item: p.id("open_item", IdKind::Open)?,
            phase,
            rows: p.uint("rows")?,
        };
        if !is_utc_instant(&packet.captured_utc) {
            return p.fail(
                ErrorKind::BadValue,
                "captured_utc",
                "not YYYY-MM-DDTHH:MM:SSZ",
            );
        }
        p.finish()?;
        let mut rows = BTreeMap::new();
        for mut o in root.tables("row")? {
            let src_id = o.id("src_id", IdKind::Source)?;
            o.set_row(src_id.clone());
            let mut d = o.table("decide_by")?;
            let decide_by_before = d.text("before")?;
            d.finish()?;
            let mut s = o.table("terms_snapshot")?;
            let hex = s.str("blake3")?;
            let blake3 = match hex.parse::<Digest32>() {
                Ok(h) if hex.len() == 64 => h,
                _ => {
                    return s.fail(
                        ErrorKind::BadValue,
                        "blake3",
                        format!("{hex:?} is not 64 lowercase hex digits"),
                    );
                }
            };
            let terms_snapshot = TermsSnapshot {
                url: s.text("url")?,
                kind: s.pick(
                    "kind",
                    &[
                        ("terms_page", SnapshotKind::TermsPage),
                        ("dataset_page", SnapshotKind::DatasetPage),
                        ("capture_failure_record", SnapshotKind::CaptureFailureRecord),
                    ],
                )?,
                http_status: s.uint("http_status")?,
                bytes: s.uint("bytes")?,
                blake3,
                captured_utc: s.str("captured_utc")?,
            };
            if !is_utc_instant(&terms_snapshot.captured_utc) {
                return s.fail(
                    ErrorKind::BadValue,
                    "captured_utc",
                    "not YYYY-MM-DDTHH:MM:SSZ",
                );
            }
            s.finish()?;
            let row = DataRow {
                src_id: src_id.clone(),
                dataset: o.text("dataset")?,
                publisher: o.text("publisher")?,
                priority: o.uint("priority")?,
                pp: o.bool("pp")?,
                public_products: o.strs("public_products")?,
                rights_current: o.text("rights_current")?,
                rights_d10v2: o.text("rights_d10v2")?,
                rr5_licence_terms: o.text("rr5_licence_terms")?,
                ruling: o.text("ruling")?,
                fail_closed_default: o.text("fail_closed_default")?,
                decide_by_before,
                terms_snapshot,
            };
            o.finish()?;
            if rows.insert(src_id.clone(), row).is_some() {
                return Err(invariant(
                    OD02,
                    "open_data_02_rows/duplicate",
                    &src_id,
                    "src_id",
                    "a second row for this source",
                ));
            }
        }
        root.finish()?;
        if rows.len() != packet.rows as usize {
            return Err(invariant(
                OD02,
                "open_data_02_rows/row-count",
                "-",
                "packet.rows",
                format!("declared {}, found {}", packet.rows, rows.len()),
            ));
        }
        Ok(OpenData02RowsRows { packet, rows })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// premise_attribution.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The premise-attribution record's schema (BD-020; FE-17, OPEN-OWN-15).
pub struct PremiseAttribution;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PremiseKind {
    Nongoal,
    Adr,
    DataLaneSchema,
}

/// Who a premise is attributed to. Until OPEN-OWN-15 is ruled, every row is `LeadDefault`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attribution {
    LeadDefault,
    Owner,
}

/// A record's policy. `decision` is the record's own word (`refuse`, `out_of_scope`, `refuse_route_upstream_ask`,
/// `route_to_sibling_owner`, …), snake_case and never empty; `refusal` names a `FORL-REF-<NNN>` code when the record
/// has one (`""` in the file is none, as BD-020's `lock_drafts.py` reads it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PremisePolicy {
    pub action: String,
    pub decision: String,
    pub refusal: Option<String>,
}

fn snake_word(s: &str) -> bool {
    s.split('_').all(|w| {
        !w.is_empty()
            && w.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PremiseRecord {
    pub id: String,
    pub kind: PremiseKind,
    pub premise: String,
    pub text: String,
    pub source: String,
    pub attribution: Attribution,
    pub why: String,
    pub policy: PremisePolicy,
    pub lanes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PremiseAttributionRows {
    pub owner_ruling: String,
    pub records: BTreeMap<String, PremiseRecord>,
}

const PREMISE: &str = "premise_attribution";

impl RegistrySchema for PremiseAttribution {
    const NAME: &'static str = PREMISE;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-020";
    type Rows = PremiseAttributionRows;

    fn count(rows: &PremiseAttributionRows) -> usize {
        rows.records.len()
    }

    fn parse(bytes: &[u8]) -> R<PremiseAttributionRows> {
        let t = document(PREMISE, bytes)?;
        let mut root = Obj::root(PREMISE, &t);
        root.schema("schema", "forl.premise_attribution.v1")?;
        let owner_ruling = root.id("owner_ruling", IdKind::Open)?;
        let mut records = BTreeMap::new();
        for mut o in root.tables("record")? {
            let id = o.text("id")?;
            o.set_row(id.clone());
            let mut p = o.table("policy")?;
            let action = p.text("action")?;
            let decision = p.str("decision")?;
            if !snake_word(&decision) {
                return p.fail(
                    ErrorKind::BadValue,
                    "decision",
                    format!("{decision:?} is not a snake_case decision"),
                );
            }
            let refusal = match p.opt_str("refusal")?.filter(|r| !r.is_empty()) {
                None => None,
                Some(r) => match ids::check(IdKind::Refusal, &r) {
                    Ok(()) => Some(r),
                    Err(why) => {
                        return p.fail(ErrorKind::BadId, "refusal", format!("{r:?}: {why}"));
                    }
                },
            };
            let policy = PremisePolicy {
                action,
                decision,
                refusal,
            };
            p.finish()?;
            let r = PremiseRecord {
                id: id.clone(),
                kind: o.pick(
                    "kind",
                    &[
                        ("nongoal", PremiseKind::Nongoal),
                        ("adr", PremiseKind::Adr),
                        ("data_lane_schema", PremiseKind::DataLaneSchema),
                    ],
                )?,
                premise: o.text("premise")?,
                text: o.text("text")?,
                source: o.text("source")?,
                attribution: o.pick(
                    "attribution",
                    &[
                        ("lead_default", Attribution::LeadDefault),
                        ("owner", Attribution::Owner),
                    ],
                )?,
                why: o.text("why")?,
                policy,
                lanes: o.opt_strs("lanes")?.unwrap_or_default(),
            };
            o.finish()?;
            if records.insert(id.clone(), r).is_some() {
                return Err(invariant(
                    PREMISE,
                    "premise_attribution/duplicate",
                    &id,
                    "id",
                    "a second record with this id",
                ));
            }
        }
        root.finish()?;
        Ok(PremiseAttributionRows {
            owner_ruling,
            records,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// tenants.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The tenant-to-region registry's schema (§47.5; GRD-CONDUCT-01). The schema ships at WK0; its rows are BD-331's
/// (M2-PILOT, conditional), so a loader at an earlier phase gets `NotInstalled`. Rows carry `forl-types` ids only:
/// this crate has no edge to `forl-market` or any crate above S0.
pub struct Tenants;

/// One `(TenantId, RegionId)` row.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TenantRow {
    pub tenant: TenantId,
    pub region: RegionId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TenantsRows {
    pub rows: BTreeSet<TenantRow>,
}

const TENANTS: &str = "tenants";

fn cell(v: Option<&Value>) -> IdCell<'_> {
    match v {
        Some(Value::String(s)) => IdCell::Text(s),
        Some(Value::Integer(i)) => IdCell::Integer(i128::from(*i)),
        Some(Value::Float(f)) => IdCell::Float(*f),
        _ => IdCell::Missing,
    }
}

impl RegistrySchema for Tenants {
    const NAME: &'static str = TENANTS;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M2Pilot;
    const OWNER: &'static str = "BD-331";
    type Rows = TenantsRows;

    fn count(rows: &TenantsRows) -> usize {
        rows.rows.len()
    }

    fn parse(bytes: &[u8]) -> R<TenantsRows> {
        let t = document(TENANTS, bytes)?;
        let mut root = Obj::root(TENANTS, &t);
        root.schema("schema", "forl.tenants.v1")?;
        let mut rows = BTreeSet::new();
        for mut o in root.opt_tables("tenant")? {
            let tv = o.opt_value("tenant");
            let rv = o.opt_value("region");
            let tenant = match TenantId::from_cell(cell(tv)) {
                Ok(id) => id,
                Err(e) if tv.is_none() => {
                    return o.fail(ErrorKind::MissingField, "tenant", e.to_string());
                }
                Err(e) => return o.fail(ErrorKind::BadId, "tenant", e.to_string()),
            };
            o.set_row(tenant.as_str());
            let region = match RegionId::from_cell(cell(rv)) {
                Ok(id) => id,
                Err(e) if rv.is_none() => {
                    return o.fail(ErrorKind::MissingField, "region", e.to_string());
                }
                Err(e) => return o.fail(ErrorKind::BadId, "region", e.to_string()),
            };
            o.finish()?;
            let row = TenantRow { tenant, region };
            if rows.contains(&row) {
                return Err(invariant(
                    TENANTS,
                    "tenants/duplicate-row",
                    row.tenant.as_str(),
                    "tenant",
                    format!("a second ({}, {}) row", row.tenant, row.region),
                ));
            }
            rows.insert(row);
        }
        root.finish()?;
        Ok(TenantsRows { rows })
    }
}
