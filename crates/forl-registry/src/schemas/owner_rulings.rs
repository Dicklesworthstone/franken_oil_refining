//! `registries/owner_rulings.toml` (BD-001; §69, §70.2 rule 7): the owner's open rulings, their fail-closed defaults,
//! and what each one holds back.
//!
//! The typed parse reads every field strictly (unknown fields refuse, ids go through the §60.9 grammar, digests are
//! `blake3:<hex>`), then applies BD-001's Day-1 rules ([`crate::owner_lint`]) to the whole registry. A rule failure
//! is a 902 whose lint id is `owner_rulings/<rule>`, the same rule the standalone checker names. Three of the
//! checker's rules need inputs a bytes-only parse does not have and are left to [`crate::owner_lint::check`]: the
//! §69.2 R1 aliases (the plan), the existence of ADR files and evidence links (the repository), and bead ids against
//! the tracker's map.

use crate::ids::IdKind;
use crate::owner_lint;
use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::Digest32;
use std::collections::BTreeMap;

/// The owner-ruling registry's schema.
pub struct OwnerRulings;

/// Who answers a ruling. Rows name roles only, never people (§72.2 rule 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerRole {
    DeliveryLead,
    Owner,
    Lead,
    ArchiveOwner,
}

/// Where the rendered packet lists a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacketSection {
    Queue,
    Lead,
    Superseded,
}

/// A ruling's state (§69.1): a `Default` is in force until an ADR, a `Ruled` row names its ADR, a `Superseded`
/// record names its evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RulingStatus {
    Default,
    Ruled,
    Superseded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecideBy {
    pub beads: Vec<String>,
    pub text: String,
    /// A `YYYY-MM-DD` date when the ask is date-bound.
    pub date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocks {
    pub beads: Vec<String>,
    pub artifact_classes: Vec<String>,
    /// `(code, name)` pairs, written `"<NNN> <name>"`.
    pub refusal_codes: Vec<(u16, String)>,
}

/// One ruling row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruling {
    pub id: String,
    pub alias: Vec<String>,
    pub claims: Vec<String>,
    pub owner_role: OwnerRole,
    pub decider: String,
    pub status: RulingStatus,
    /// `"until ADR"` on every `Default` row.
    pub in_force: Option<String>,
    /// The ADR file a `Ruled` row names.
    pub adr: Option<String>,
    /// The evidence links of a `Superseded` record.
    pub evidence: Vec<String>,
    pub durable_output_blocker: bool,
    pub queue_rank: Option<u32>,
    pub packet_section: PacketSection,
    pub question: String,
    pub options: Vec<String>,
    /// The fail-closed default, bound to [`Ruling::default_digest`].
    pub default: String,
    pub default_digest: Digest32,
    pub deciding_evidence: String,
    pub recommendation: String,
    pub cost_of_default: String,
    pub cost_detail: Vec<String>,
    pub reversible: String,
    pub read_by: Vec<String>,
    pub notes: Vec<String>,
    pub decide_by: DecideBy,
    pub blocks: Blocks,
    /// Field name to the plan location it was transcribed from.
    pub sources: BTreeMap<String, String>,
    pub row_digest: Digest32,
}

/// The registry's rows, by id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerRulingsRows {
    pub plan_sections: Vec<String>,
    pub adr_dir: String,
    pub adr_numbering: String,
    pub statuses: Vec<String>,
    pub rulings: BTreeMap<String, Ruling>,
}

impl OwnerRulingsRows {
    /// The rows that block durable output (§69.4; FE-17).
    pub fn durable_output_blockers(&self) -> impl Iterator<Item = &Ruling> {
        self.rulings.values().filter(|r| r.durable_output_blocker)
    }
}

const NAME: &str = "owner_rulings";

impl RegistrySchema for OwnerRulings {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-001";
    type Rows = OwnerRulingsRows;

    fn parse(bytes: &[u8]) -> R<OwnerRulingsRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        let mut reg = root.table("registry")?;
        reg.schema("schema", owner_lint::SCHEMA)?;
        let _row_count: usize = reg.uint("row_count")?;
        let plan_sections = reg.strs("plan_sections")?;
        let adr_dir = reg.text("adr_dir")?;
        let adr_numbering = reg.text("adr_numbering")?;
        let statuses = reg.strs("statuses")?;
        reg.finish()?;
        let mut rulings = BTreeMap::new();
        for o in root.tables("ruling")? {
            let r = ruling(o)?;
            if rulings.contains_key(&r.id) {
                return Err(invariant(
                    NAME,
                    owner_lint::lint_id("duplicate_id"),
                    &r.id,
                    "id",
                    "a second row with this id",
                ));
            }
            rulings.insert(r.id.clone(), r);
        }
        root.finish()?;
        let mut v = owner_lint::Verdict {
            rejections: Vec::new(),
        };
        owner_lint::lint_rows(&t, None, None, None, &mut v);
        if let Some(r) = v.rejections.first() {
            return Err(invariant(
                NAME,
                owner_lint::lint_id(&r.rule),
                &r.row,
                &r.field,
                r.detail.clone(),
            ));
        }
        Ok(OwnerRulingsRows {
            plan_sections,
            adr_dir,
            adr_numbering,
            statuses,
            rulings,
        })
    }

    fn count(rows: &OwnerRulingsRows) -> usize {
        rows.rulings.len()
    }
}

fn refusal_code(s: &str) -> Option<(u16, String)> {
    let (n, name) = s.split_once(' ')?;
    let ok = n.len() == 3
        && n.bytes().all(|x| x.is_ascii_digit())
        && !name.is_empty()
        && name.bytes().all(|x| x.is_ascii_lowercase() || x == b'_');
    if ok {
        n.parse::<u16>().ok().map(|n| (n, name.to_string()))
    } else {
        None
    }
}

fn ruling(mut o: Obj<'_>) -> R<Ruling> {
    let id = o.id("id", IdKind::Open)?;
    o.set_row(id.clone());
    let alias = o.ids("alias", IdKind::OpenAlias)?;
    let claims = o.opt_strs("claims")?.unwrap_or_default();
    let owner_role = o.pick(
        "owner_role",
        &[
            ("delivery lead", OwnerRole::DeliveryLead),
            ("owner", OwnerRole::Owner),
            ("lead", OwnerRole::Lead),
            ("archive owner", OwnerRole::ArchiveOwner),
        ],
    )?;
    let decider = o.text("decider")?;
    let status = o.pick(
        "status",
        &[
            ("Default", RulingStatus::Default),
            ("Ruled", RulingStatus::Ruled),
            ("Superseded", RulingStatus::Superseded),
        ],
    )?;
    let in_force = o.opt_str("in_force")?;
    let adr = o.opt_str("adr")?;
    let evidence = o.opt_strs("evidence")?.unwrap_or_default();
    let durable_output_blocker = o.bool("durable_output_blocker")?;
    let queue_rank = o.opt_uint::<u32>("queue_rank")?;
    let packet_section = o.pick(
        "packet_section",
        &[
            ("queue", PacketSection::Queue),
            ("lead", PacketSection::Lead),
            ("superseded", PacketSection::Superseded),
        ],
    )?;
    let question = o.text("question")?;
    let options = o.strs("options")?;
    let default = o.text("default")?;
    let default_digest = o.digest("default_digest")?;
    let deciding_evidence = o.text("deciding_evidence")?;
    let recommendation = o.text("recommendation")?;
    let cost_of_default = o.text("cost_of_default")?;
    let cost_detail = o.opt_strs("cost_detail")?.unwrap_or_default();
    let reversible = o.text("reversible")?;
    let read_by = o.opt_ids("read_by", IdKind::Bead)?;
    let notes = o.opt_strs("notes")?.unwrap_or_default();
    let mut d = o.table("decide_by")?;
    let decide_by = DecideBy {
        beads: d.ids("bead", IdKind::Bead)?,
        text: d.text("text")?,
        date: d.opt_str("date")?,
    };
    d.finish()?;
    let mut b = o.table("blocks")?;
    let beads = b.ids("beads", IdKind::Bead)?;
    let artifact_classes = b.strs("artifact_classes")?;
    let mut refusal_codes = Vec::new();
    for c in b.strs("refusal_codes")? {
        match refusal_code(&c) {
            Some(p) => refusal_codes.push(p),
            None => {
                return b.fail(
                    ErrorKind::BadValue,
                    "refusal_codes",
                    format!("{c:?} is not \"<NNN> <name>\""),
                );
            }
        }
    }
    b.finish()?;
    let blocks = Blocks {
        beads,
        artifact_classes,
        refusal_codes,
    };
    let sources = o.map_str("sources")?;
    let row_digest = o.digest("row_digest")?;
    o.finish()?;
    Ok(Ruling {
        id,
        alias,
        claims,
        owner_role,
        decider,
        status,
        in_force,
        adr,
        evidence,
        durable_output_blocker,
        queue_rank,
        packet_section,
        question,
        options,
        default,
        default_digest,
        deciding_evidence,
        recommendation,
        cost_of_default,
        cost_detail,
        reversible,
        read_by,
        notes,
        decide_by,
        blocks,
        sources,
        row_digest,
    })
}
