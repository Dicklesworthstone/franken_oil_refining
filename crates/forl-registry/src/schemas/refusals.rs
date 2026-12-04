//! `registries/refusals.toml` and `registries/aliases.toml` (BD-031; §60.9): the refusal codes, their subcases, and
//! the exact-string aliases and tombstones.

use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::RefusalClass;
use std::collections::BTreeMap;

const CLASSES: [RefusalClass; 11] = [
    RefusalClass::Law,
    RefusalClass::Evidence,
    RefusalClass::Authority,
    RefusalClass::Safety,
    RefusalClass::Integrity,
    RefusalClass::Inputs,
    RefusalClass::Rights,
    RefusalClass::Verification,
    RefusalClass::StudyLaw,
    RefusalClass::Commercial,
    RefusalClass::Substrate,
];

fn snake(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn code(o: &mut Obj<'_>, k: &str) -> R<u16> {
    let c: u16 = o.uint(k)?;
    match forl_types::RefusalCode::new(c) {
        Ok(_) => Ok(c),
        Err(e) => o.fail(ErrorKind::BadValue, k, e.detail),
    }
}

fn exit(o: &mut Obj<'_>, k: &str) -> R<u8> {
    let x: u8 = o.uint(k)?;
    match forl_types::ExitCode::new(x) {
        Ok(_) => Ok(x),
        Err(e) => o.fail(ErrorKind::BadValue, k, e.detail),
    }
}

fn key(o: &mut Obj<'_>, k: &str) -> R<String> {
    let s = o.str(k)?;
    if snake(&s) {
        Ok(s)
    } else {
        o.fail(
            ErrorKind::BadValue,
            k,
            format!("{s:?} is not a snake_case key"),
        )
    }
}

/// Who may raise a refusal, and from which phase: a milestone (`WK0`, `M0`, …, `M2-PILOT`, `M2-PUBLIC`, …) or `M2`,
/// the step both M2 branches share (`milestones.toml`'s `branch_of`), for a crate that raises it on either branch.
/// `command` narrows an `xtask` raiser to one command, the xtask module of that name with `_` for `-`
/// (`check-licence` is `src/check_licence.rs`): §60.9 names xtask raisers by command ("xtask (`check-licence`,
/// BD-092)"), and INV-OWN-07 must refuse the code from any other (BD-031). `None` admits every command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raiser {
    pub krate: String,
    pub phase: String,
    pub command: Option<String>,
}

/// A refusal's remedy template: the `FixKind` variant and, for the four variants that take one, its argument
/// (`SupplyInput.field`, `HumanAct.act`, `NarrowClaim.class`, `None.why`; see [`FIX_ARGUMENTS`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub kind: String,
    pub field: Option<String>,
    pub why: Option<String>,
    pub act: Option<String>,
    pub class: Option<String>,
}

/// The `FixKind` variants that take an argument, and its key: the pairs forl-types' catalogue generator
/// (`scripts/registry/generate_refusals.py`) reads from the same file. Every other variant takes none.
pub const FIX_ARGUMENTS: [(&str, &str); 4] = [
    ("SupplyInput", "field"),
    ("HumanAct", "act"),
    ("NarrowClaim", "class"),
    ("None", "why"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalRow {
    pub code: u16,
    pub key: String,
    pub class: RefusalClass,
    pub exit: u8,
    pub owner: String,
    pub status: String,
    pub fix: Fix,
    pub raised_by: Vec<Raiser>,
    pub plan_text: String,
    pub exit_exception: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subcase {
    pub code: u16,
    pub key: String,
    pub plan_text: String,
    pub fix: Option<Fix>,
    pub raised_by: Vec<Raiser>,
    pub exit: Option<u8>,
    pub exit_exception: Option<String>,
}

/// The refusal registry's schema.
pub struct Refusals;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalsRows {
    pub provisional: bool,
    pub scope: String,
    pub source: String,
    pub rows: BTreeMap<u16, RefusalRow>,
    /// Subcases by `(code, key)`.
    pub subcases: BTreeMap<(u16, String), Subcase>,
}

fn fix(o: &mut Obj<'_>) -> R<Fix> {
    let mut f = o.table("fix")?;
    let kind = f.str("kind")?;
    if !(kind.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && kind.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return f.fail(
            ErrorKind::BadValue,
            "kind",
            format!("{kind:?} is not a Fix variant name"),
        );
    }
    let takes = FIX_ARGUMENTS
        .iter()
        .find(|(variant, _)| *variant == kind)
        .map(|&(_, key)| key);
    for (_, key) in FIX_ARGUMENTS {
        if Some(key) != takes && f.has(key) {
            let detail = match takes {
                Some(own) => format!("{kind} takes `{own}`, not `{key}`"),
                None => format!("{kind} takes no argument"),
            };
            return f.fail(ErrorKind::UnknownField, key, detail);
        }
    }
    if let Some(key) = takes
        && !f.has(key)
    {
        return f.fail(
            ErrorKind::MissingField,
            key,
            format!("{kind} needs its `{key}` argument"),
        );
    }
    let out = Fix {
        kind,
        field: f.opt_str("field")?,
        why: f.opt_str("why")?,
        act: f.opt_str("act")?,
        class: f.opt_str("class")?,
    };
    f.finish()?;
    Ok(out)
}

fn raisers(o: &mut Obj<'_>) -> R<Vec<Raiser>> {
    let mut out = Vec::new();
    for mut r in o.opt_tables("raised_by")? {
        let krate = r.str("crate")?;
        let phase = r.str("phase")?;
        if Milestone::parse(&phase).is_none() && phase != "M2" {
            return r.fail(
                ErrorKind::BadValue,
                "phase",
                format!("{phase:?} is not a milestone or M2"),
            );
        }
        let command = r.opt_str("command")?;
        if let Some(c) = &command {
            if krate != "xtask" {
                return r.fail(
                    ErrorKind::BadValue,
                    "command",
                    format!("only an xtask raiser names a command; {krate} has {c:?}"),
                );
            }
            let word = c.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            });
            if !word {
                return r.fail(
                    ErrorKind::BadValue,
                    "command",
                    format!("{c:?} is not a kebab-case command name"),
                );
            }
        }
        r.finish()?;
        out.push(Raiser {
            krate,
            phase,
            command,
        });
    }
    Ok(out)
}

const REFUSALS: &str = "refusals";

impl RegistrySchema for Refusals {
    const NAME: &'static str = REFUSALS;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-031";
    type Rows = RefusalsRows;

    fn count(rows: &RefusalsRows) -> usize {
        rows.rows.len() + rows.subcases.len()
    }

    fn parse(bytes: &[u8]) -> R<RefusalsRows> {
        let t = document(REFUSALS, bytes)?;
        let mut root = Obj::root(REFUSALS, &t);
        root.version("schema_version", 1)?;
        let provisional = root.bool("provisional")?;
        let scope = root.text("scope")?;
        let source = root.text("source")?;
        let mut rows = BTreeMap::new();
        let mut keys = BTreeMap::new();
        for mut o in root.tables("refusal")? {
            let code = code(&mut o, "code")?;
            o.set_row(code.to_string());
            let key = key(&mut o, "key")?;
            let class_s = o.str("class")?;
            // The registry spells a class as its variant name (`Law`, `StudyLaw`), the generated catalogue's spelling.
            let Some(class) = CLASSES.into_iter().find(|c| format!("{c:?}") == class_s) else {
                return o.fail(
                    ErrorKind::BadValue,
                    "class",
                    format!("{class_s:?} is not a refusal class"),
                );
            };
            let row = RefusalRow {
                code,
                key: key.clone(),
                class,
                exit: exit(&mut o, "exit")?,
                owner: o.text("owner")?,
                status: o
                    .pick("status", &[("Active", "Active"), ("Proposed", "Proposed")])?
                    .to_string(),
                fix: fix(&mut o)?,
                raised_by: raisers(&mut o)?,
                plan_text: o.text("plan_text")?,
                exit_exception: o.opt_str("exit_exception")?,
            };
            o.finish()?;
            if rows.contains_key(&code) {
                return Err(invariant(
                    REFUSALS,
                    "refusals/duplicate-code",
                    &code.to_string(),
                    "code",
                    "a second row with this code",
                ));
            }
            if let Some(other) = keys.insert(key.clone(), code) {
                return Err(invariant(
                    REFUSALS,
                    "refusals/duplicate-key",
                    &code.to_string(),
                    "key",
                    format!("{key} is also {other}'s key"),
                ));
            }
            rows.insert(code, row);
        }
        let mut subcases = BTreeMap::new();
        for mut o in root.tables("subcase")? {
            let code = code(&mut o, "code")?;
            let key = key(&mut o, "key")?;
            o.set_row(format!("{code}/{key}"));
            let fix = if o.has("fix") {
                Some(fix(&mut o)?)
            } else {
                None
            };
            let sub = Subcase {
                code,
                key: key.clone(),
                plan_text: o.text("plan_text")?,
                fix,
                raised_by: raisers(&mut o)?,
                exit: if o.has("exit") {
                    Some(exit(&mut o, "exit")?)
                } else {
                    None
                },
                exit_exception: o.opt_str("exit_exception")?,
            };
            if !rows.contains_key(&code) {
                return Err(o.invariant(
                    "refusals/subcase-orphan",
                    "code",
                    format!("no refusal row {code}"),
                ));
            }
            o.finish()?;
            if subcases.insert((code, key.clone()), sub).is_some() {
                return Err(invariant(
                    REFUSALS,
                    "refusals/duplicate-subcase",
                    &format!("{code}/{key}"),
                    "key",
                    "a second subcase with this key",
                ));
            }
        }
        root.finish()?;
        Ok(RefusalsRows {
            provisional,
            scope,
            source,
            rows,
            subcases,
        })
    }
}

/// The alias registry's schema.
pub struct Aliases;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasRow {
    /// The exact alias text.
    pub source: String,
    pub target: u16,
    pub subcase: Option<String>,
    pub plan_text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TombstoneStatus {
    Reserved,
    Retired,
    Unassigned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tombstone {
    pub code: u16,
    pub status: TombstoneStatus,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasesRows {
    pub provisional: bool,
    pub source: String,
    /// Aliases by their exact source text; no normalisation.
    pub aliases: BTreeMap<String, AliasRow>,
    pub tombstones: BTreeMap<u16, Tombstone>,
}

const ALIASES: &str = "aliases";

impl RegistrySchema for Aliases {
    const NAME: &'static str = ALIASES;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-031";
    type Rows = AliasesRows;

    fn count(rows: &AliasesRows) -> usize {
        rows.aliases.len() + rows.tombstones.len()
    }

    fn parse(bytes: &[u8]) -> R<AliasesRows> {
        let t = document(ALIASES, bytes)?;
        let mut root = Obj::root(ALIASES, &t);
        root.version("schema_version", 1)?;
        let provisional = root.bool("provisional")?;
        let source = root.text("source")?;
        let mut aliases = BTreeMap::new();
        for mut o in root.tables("alias")? {
            let src = o.text("source")?;
            o.set_row(src.clone());
            let row = AliasRow {
                source: src.clone(),
                target: code(&mut o, "target")?,
                subcase: match o.opt_str("subcase")? {
                    Some(s) if snake(&s) => Some(s),
                    Some(s) => {
                        return o.fail(
                            ErrorKind::BadValue,
                            "subcase",
                            format!("{s:?} is not a snake_case key"),
                        );
                    }
                    None => None,
                },
                plan_text: o.text("plan_text")?,
            };
            o.finish()?;
            if aliases.insert(src.clone(), row).is_some() {
                return Err(invariant(
                    ALIASES,
                    "aliases/duplicate-source",
                    &src,
                    "source",
                    "a second alias with this text",
                ));
            }
        }
        let mut tombstones = BTreeMap::new();
        for mut o in root.tables("tombstone")? {
            let c = code(&mut o, "code")?;
            o.set_row(c.to_string());
            let row = Tombstone {
                code: c,
                status: o.pick(
                    "status",
                    &[
                        ("Reserved", TombstoneStatus::Reserved),
                        ("Retired", TombstoneStatus::Retired),
                        ("Unassigned", TombstoneStatus::Unassigned),
                    ],
                )?,
                reason: o.text("reason")?,
            };
            o.finish()?;
            if tombstones.insert(c, row).is_some() {
                return Err(invariant(
                    ALIASES,
                    "aliases/duplicate-tombstone",
                    &c.to_string(),
                    "code",
                    "a second tombstone for this code",
                ));
            }
        }
        root.finish()?;
        Ok(AliasesRows {
            provisional,
            source,
            aliases,
            tombstones,
        })
    }
}
