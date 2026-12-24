//! `xtask lint wip` (BD-037; plan §70.2 rule 2, §60.8 item 9, §64.5 G-VV-RGR-08 WIP arm; FE-04, FE-41; BET-18): the
//! share of active allocation going to work two or more phases ahead of the current phase.
//!
//! - **Allocation, never closes (FE-41).** The input is an append-only allocation log, one charge per line
//!   `{ts_utc, bead, kind, amount, source}`, `kind` being `AgentHours` or `Compute`. The share is computed on charged
//!   units over the rolling 7-day window ending at `--at`, so splitting a bead, closing exempt work or deferring a
//!   close cannot move it, and a week of effort on one open ahead blocker is visible before it closes. Close counts
//!   are a diagnostic column only.
//! - **Declared sources (P1 ruling S1 G02-Q7).** Each kind's source is declared before the run (`--source
//!   KIND=NAME`, both kinds). A kind with no declared source, or a charge whose source differs from the declared one,
//!   refuses the run (exit 2): no share is computed and none is reported as 0%. A declared kind with no charge in the
//!   window reads `no_allocation`, never 0%.
//! - **Units (P1 ruling S1 G02-29).** Shares are per kind. A combined share needs a conversion declared before the run
//!   (`--conversion R`: one unit of `Compute` counts as R agent-hours); without one the combined cell is `[U]`. The
//!   thresholds apply to each kind and to the combined share when it exists.
//! - **Phase.** A bead's phase is the highest first phase (`registries/crates.toml`) among the crates its `crate:`
//!   labels name; a bead with none falls back to its `phase:` label. `ahead = ord(phase) − ord(current)`, with WK0 = 0,
//!   M0 = 1, M1 = 2, M2 and both M2 branches = 3, M3 = 4 … M6 = 7. The current phase is the lowest ordinal whose exit
//!   bead (`exit:<PHASE>`) is open, M2's being `exit:M2` (BD-242); the pilot exit never holds M3 back (§70.2 rule 1).
//! - **Thresholds.** share > 15% warns and names the allocation; > 25% writes the BET-18 signal, recording whether an
//!   M0 gate is open (the M0 exit is open). Both are warnings: exit 0, never a refusal (FE-29; §69.7).
//! - **Deadlock (BET-18 kill).** The open M0/M1 blocker closure is the M0 and M1 exit beads and everything they
//!   transitively block on. If it holds a bead open at `--at` and none of its beads has closed for more than 14 days
//!   (counted from the closure's earliest creation when none has closed), the kill record is written; its fallback is
//!   an owner ADR that re-scopes the blocked gate, never a lifted budget.
//! - **The stall alone (RC-16).** [`stall`] needs close dates and the graph, no allocation log, so `lint wip --stall`
//!   runs from the tracker's export. The line was crossed on 2026-12-18 and nobody saw it, because no log exists.
//! - **Beside the share (§0.7 row; §60.8 item 9).** The record also carries the allocation to the active critical path
//!   (the current phase's exit beads and what they block on), each declared research allocation with its rationale
//!   and the allocation charged to it in the window, and the aged blockers.
//! - **Phase derivation.** `registries/crates.toml` is the source; milestone feature phases are not consulted, because
//!   beads carry crate labels and no feature labels.
//! - **Determinism.** Amounts are integer milli-units; the share is an exact rational with a rounded percentage.

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const KINDS: [&str; 2] = ["AgentHours", "Compute"];
pub const EXEMPT: [&str; 4] = [
    "exempt:outreach",
    "exempt:archive",
    "exempt:forecast",
    "exempt:blind-vintage",
];
pub const DAY: i64 = 86_400;
pub const WINDOW_DAYS: i64 = 7;
pub const DEADLOCK_DAYS: i64 = 14;
pub const WARN_PCT: u128 = 15;
pub const SIGNAL_PCT: u128 = 25;

/// §70.2 rule 1's ordinal of a phase.
pub fn ordinal(phase: &str) -> Option<u32> {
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

/// Unix seconds of `YYYY-MM-DDTHH:MM:SS[.fff…]Z`; the fraction is dropped. `None` for any other shape.
pub fn unix_secs(text: &str) -> Option<i64> {
    let t = text.strip_suffix('Z')?;
    let t = t.split_once('.').map_or(t, |(a, _)| a);
    let (date, time) = t.split_once('T')?;
    let d: Vec<&str> = date.split('-').collect();
    let h: Vec<&str> = time.split(':').collect();
    if d.len() != 3 || h.len() != 3 || d[0].len() != 4 || d[1].len() != 2 || d[2].len() != 2 {
        return None;
    }
    let n = |s: &str| -> Option<i64> {
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
    };
    let (y, m, day) = (n(d[0])?, n(d[1])?, n(d[2])?);
    let (hh, mm, ss) = (n(h[0])?, n(h[1])?, n(h[2])?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&day) || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    // Days from the civil date (H. Hinnant's algorithm).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * DAY + hh * 3600 + mm * 60 + ss)
}

/// Milli-units of a non-negative decimal amount (`"1.5"` → 1500); at most three decimals.
pub fn milli(text: &str) -> Option<u128> {
    let (int, frac) = text.split_once('.').unwrap_or((text, ""));
    if int.is_empty()
        || frac.len() > 3
        || !int.bytes().all(|b| b.is_ascii_digit())
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let mut f = frac.to_string();
    while f.len() < 3 {
        f.push('0');
    }
    Some(int.parse::<u128>().ok()? * 1000 + f.parse::<u128>().ok()?)
}

/// One charge of the allocation log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    pub ts: i64,
    pub bead: String,
    pub kind: String,
    pub milli: u128,
    pub source: String,
}

/// Parse the allocation log. `Err` names the line and the defect (a malformed log refuses the run, exit 2).
pub fn parse_log(text: &str) -> Result<Vec<Charge>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = i + 1;
        let v: Value = serde_json::from_str(line).map_err(|e| format!("line {at}: {e}"))?;
        let s = |k: &str| -> Result<String, String> {
            v[k].as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("line {at}: `{k}` must be a non-empty string"))
        };
        let ts_text = s("ts_utc")?;
        let ts = unix_secs(&ts_text)
            .ok_or_else(|| format!("line {at}: ts_utc {ts_text:?} is not YYYY-MM-DDTHH:MM:SSZ"))?;
        let kind = s("kind")?;
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!(
                "line {at}: kind {kind:?} is not AgentHours or Compute"
            ));
        }
        let amount = match &v["amount"] {
            Value::Number(n) => n.to_string(),
            Value::String(t) => t.clone(),
            _ => return Err(format!("line {at}: `amount` must be a number")),
        };
        let milli = milli(&amount).ok_or_else(|| {
            format!(
                "line {at}: amount {amount} is not a non-negative decimal with at most three places"
            )
        })?;
        out.push(Charge {
            ts,
            bead: s("bead")?,
            kind,
            milli,
            source: s("source")?,
        });
    }
    Ok(out)
}

/// One bead of the tracker export, as the measure needs it.
#[derive(Clone, Debug)]
pub struct Bead {
    pub id: String,
    /// The plan's `BD-NNN[.N]` reference from the title, when it has one.
    pub bd: Option<String>,
    pub labels: Vec<String>,
    pub open: bool,
    pub created: Option<i64>,
    pub closed: Option<i64>,
    /// The beads this one is blocked by (`blocks` dependencies).
    pub blocked_by: Vec<String>,
    /// The close-time receipt that the close reason names.
    pub receipt: Option<String>,
}

pub fn parse_issues(text: &str) -> Result<Vec<Bead>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("issues line {}: {e}", i + 1))?;
        let id = v["id"]
            .as_str()
            .ok_or_else(|| format!("issues line {}: no id", i + 1))?
            .to_owned();
        let title = v["title"].as_str().unwrap_or("");
        let bd = title
            .split_whitespace()
            .next()
            .filter(|w| w.starts_with("BD-"))
            .map(str::to_owned);
        let labels = v["labels"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|l| l.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let blocked_by = v["dependencies"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|d| {
                        d["type"] == "blocks" && d["issue_id"].as_str() == Some(id.as_str())
                    })
                    .filter_map(|d| d["depends_on_id"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        out.push(Bead {
            open: v["status"].as_str() != Some("closed"),
            created: v["created_at"].as_str().and_then(unix_secs),
            closed: v["closed_at"].as_str().and_then(unix_secs),
            receipt: v["close_reason"].as_str().and_then(|reason| {
                let named = reason.split_whitespace();
                named
                    .filter_map(|word| word.strip_prefix("receipt:"))
                    .next()
                    .map(str::to_owned)
            }),
            id,
            bd,
            labels,
            blocked_by,
        });
    }
    Ok(out)
}

/// The tracker, indexed for the measure.
pub struct Tracker {
    pub beads: BTreeMap<String, Bead>,
    by_bd: BTreeMap<String, String>,
}

impl Tracker {
    pub fn new(beads: Vec<Bead>) -> Self {
        let by_bd = beads
            .iter()
            .filter_map(|b| b.bd.clone().map(|r| (r, b.id.clone())))
            .collect();
        Self {
            beads: beads.into_iter().map(|b| (b.id.clone(), b)).collect(),
            by_bd,
        }
    }

    /// A bead by tracker id or by its `BD-NNN` reference.
    pub fn get(&self, key: &str) -> Option<&Bead> {
        self.beads
            .get(key)
            .or_else(|| self.by_bd.get(key).and_then(|id| self.beads.get(id)))
    }

    /// The current phase at `at`: the lowest ordinal whose exit bead is open (the pilot exit excluded).
    pub fn current_phase(&self, at: i64) -> Option<&'static str> {
        const ORDER: [&str; 8] = ["WK0", "M0", "M1", "M2", "M3", "M4", "M5", "M6"];
        ORDER
            .into_iter()
            .find(|p| self.exits(p).iter().any(|b| open_at(b, at)))
    }

    /// The exit beads of `phase`.
    pub fn exits(&self, phase: &str) -> Vec<&Bead> {
        self.beads
            .values()
            .filter(|b| b.labels.iter().any(|l| l == &format!("exit:{phase}")))
            .collect()
    }

    /// `roots` and everything they transitively block on.
    pub fn closure(&self, roots: &[&Bead]) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<String> = roots.iter().map(|b| b.id.clone()).collect();
        while let Some(id) = stack.pop() {
            if !seen.insert(id.clone()) {
                continue;
            }
            if let Some(b) = self.beads.get(&id) {
                stack.extend(b.blocked_by.iter().cloned());
            }
        }
        seen
    }
}

/// A bead's phase: the highest first phase among its crates, else its `phase:` label.
pub fn bead_phase(b: &Bead, crate_first: &BTreeMap<String, String>) -> Option<String> {
    let from_crates = b
        .labels
        .iter()
        .filter_map(|l| l.strip_prefix("crate:"))
        .filter_map(|c| crate_first.get(c))
        .filter(|p| ordinal(p).is_some())
        .max_by_key(|p| ordinal(p));
    from_crates.cloned().or_else(|| {
        b.labels
            .iter()
            .find_map(|l| l.strip_prefix("phase:"))
            .map(str::to_owned)
    })
}

/// Whether `b` is open at `at`: open now, or closed after `at`.
pub fn open_at(b: &Bead, at: i64) -> bool {
    b.open || b.closed.is_some_and(|t| t > at)
}

/// Declared research allocations, one JSON object per line `{bead, rationale, window}`; the rationale must be visible
/// (a non-empty string).
pub fn parse_research(text: &str) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("research line {}: {e}", i + 1))?;
        for k in ["bead", "rationale", "window"] {
            if v[k].as_str().is_none_or(|s| s.trim().is_empty()) {
                return Err(format!(
                    "research line {}: `{k}` must be a non-empty string",
                    i + 1
                ));
            }
        }
        out.push(v);
    }
    Ok(out)
}

pub fn exempt(b: &Bead) -> bool {
    b.labels.iter().any(|l| EXEMPT.contains(&l.as_str()))
}

/// A share as an exact rational with its state.
fn share(num: u128, den: u128) -> Value {
    if den == 0 {
        return json!({"num_milli": 0, "den_milli": 0, "share": Value::Null, "state": "no_allocation"});
    }
    let state = if num * 100 > den * SIGNAL_PCT {
        "signal"
    } else if num * 100 > den * WARN_PCT {
        "warn"
    } else {
        "ok"
    };
    let pct = (num * 10_000 + den / 2) / den; // hundredths of a percent, rounded
    json!({"num_milli": num, "den_milli": den, "share": format!("{num}/{den}"),
           "percent": format!("{}.{:02}", pct / 100, pct % 100), "state": state})
}

/// Inputs of one weekly run.
pub struct Run<'a> {
    pub at: i64,
    pub charges: &'a [Charge],
    pub sources: &'a BTreeMap<String, String>,
    /// Agent-hours per unit of compute, in milli-units, when declared.
    pub conversion_milli: Option<u128>,
    pub research: &'a [Value],
    pub tracker: &'a Tracker,
    pub crate_first: &'a BTreeMap<String, String>,
}

/// The weekly record, or `Err((exit, why))` when the run must refuse (an undeclared source, or a charge or research
/// allocation naming a bead the tracker does not hold: 2).
pub fn measure(r: &Run<'_>) -> Result<Value, (i32, String)> {
    if let Some(k) = KINDS.iter().find(|k| !r.sources.contains_key(**k)) {
        return Err((
            2,
            format!("{k} has no declared source (--source {k}=NAME); no share is computed"),
        ));
    }
    if let Some(k) = r.sources.keys().find(|k| !KINDS.contains(&k.as_str())) {
        return Err((2, format!("source declared for unknown kind {k:?}")));
    }
    for c in r.charges {
        if r.sources.get(&c.kind) != Some(&c.source) {
            return Err((
                2,
                format!(
                    "a {} charge names source {:?}, but the declared source is {:?}",
                    c.kind, c.source, r.sources[&c.kind]
                ),
            ));
        }
    }
    let current = r.tracker.current_phase(r.at).ok_or((
        2,
        "no exit bead is open, so the current phase is undefined".to_string(),
    ))?;
    let cur = ordinal(current).unwrap_or(0);
    let start = r.at - WINDOW_DAYS * DAY;
    // The active critical path: the current phase's exit beads and everything they block on (§0.7 row).
    let critical = r.tracker.closure(&r.tracker.exits(current));
    // Declared research allocations, each resolved to a tracker bead (an unknown bead refuses, as for a charge).
    let mut research_ids = Vec::new();
    for v in r.research {
        let key = v["bead"].as_str().unwrap_or("");
        let b = r.tracker.get(key).ok_or((
            2,
            format!("a research allocation names {key:?}, which is not in the tracker"),
        ))?;
        research_ids.push(b.id.clone());
    }
    let mut critical_alloc: BTreeMap<&str, u128> = BTreeMap::new();
    let mut research_alloc: BTreeMap<(String, &str), u128> = BTreeMap::new();
    let mut num: BTreeMap<&str, u128> = BTreeMap::new();
    let mut den: BTreeMap<&str, u128> = BTreeMap::new();
    let mut ahead_alloc: BTreeMap<(String, &str), u128> = BTreeMap::new();
    let mut ahead_of: BTreeMap<String, (String, i64)> = BTreeMap::new();
    for c in r.charges.iter().filter(|c| c.ts > start && c.ts <= r.at) {
        let b = r.tracker.get(&c.bead).ok_or((
            2,
            format!("the log charges {:?}, which is not in the tracker", c.bead),
        ))?;
        let phase =
            bead_phase(b, r.crate_first).ok_or((2, format!("{} has no derivable phase", b.id)))?;
        let ahead = i64::from(ordinal(&phase).unwrap_or(0)) - i64::from(cur);
        let kind = KINDS
            .iter()
            .find(|k| **k == c.kind)
            .copied()
            .unwrap_or("AgentHours");
        *den.entry(kind).or_default() += c.milli;
        if critical.contains(&b.id) {
            *critical_alloc.entry(kind).or_default() += c.milli;
        }
        if research_ids.contains(&b.id) {
            *research_alloc.entry((b.id.clone(), kind)).or_default() += c.milli;
        }
        if ahead >= 2 && !exempt(b) {
            *num.entry(kind).or_default() += c.milli;
            *ahead_alloc.entry((b.id.clone(), kind)).or_default() += c.milli;
            ahead_of.insert(b.id.clone(), (phase, ahead));
        }
    }
    let per_kind: BTreeMap<&str, Value> = KINDS
        .iter()
        .map(|k| {
            (
                *k,
                share(
                    num.get(k).copied().unwrap_or(0),
                    den.get(k).copied().unwrap_or(0),
                ),
            )
        })
        .collect();
    let combined = match r.conversion_milli {
        None => json!("[U]"),
        Some(conv) => {
            let n = num.get("AgentHours").copied().unwrap_or(0) * 1000
                + num.get("Compute").copied().unwrap_or(0) * conv;
            let d = den.get("AgentHours").copied().unwrap_or(0) * 1000
                + den.get("Compute").copied().unwrap_or(0) * conv;
            share(n, d)
        }
    };
    let states: Vec<&str> = per_kind
        .values()
        .chain(std::iter::once(&combined))
        .filter_map(|v| v["state"].as_str())
        .collect();
    let warn = states.iter().any(|s| *s == "warn" || *s == "signal");
    let signal = states.contains(&"signal");
    let named: Vec<Value> = ahead_alloc
        .iter()
        .map(|((bead, kind), m)| {
            let (phase, ahead) = &ahead_of[bead];
            json!({"bead": bead, "kind": kind, "milli": m, "phase": phase, "ahead": ahead})
        })
        .collect();
    let per_kind_milli = |m: &BTreeMap<&str, u128>| -> Value {
        KINDS
            .iter()
            .map(|k| ((*k).to_string(), json!(m.get(k).copied().unwrap_or(0))))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let research: Vec<Value> = r
        .research
        .iter()
        .zip(&research_ids)
        .map(|(v, id)| {
            let mut v = v.clone();
            let m: BTreeMap<&str, u128> = KINDS
                .iter()
                .map(|k| {
                    (
                        *k,
                        research_alloc.get(&(id.clone(), *k)).copied().unwrap_or(0),
                    )
                })
                .collect();
            v["tracker_id"] = json!(id);
            v["allocation_milli"] = per_kind_milli(&m);
            v
        })
        .collect();
    let critical_path = json!({
        "exit_phase": current, "beads": critical.len(),
        "open": critical.iter().filter_map(|id| r.tracker.beads.get(id)).filter(|b| open_at(b, r.at)).count(),
        "allocation_milli": per_kind_milli(&critical_alloc),
    });
    let stall = stall(r.tracker, r.at);
    let aged: Vec<Value> = blockers(r.tracker, r.at)
        .iter()
        .filter(|b| open_at(b, r.at) && b.created.is_some_and(|c| r.at - c > DEADLOCK_DAYS * DAY))
        .map(|b| json!({"bead": b.id, "bd": b.bd, "age_days": (r.at - b.created.unwrap_or(r.at)) / DAY}))
        .collect();
    let closes_in_window: usize = r
        .tracker
        .beads
        .values()
        .filter(|b| b.closed.is_some_and(|t| t > start && t <= r.at))
        .count();
    Ok(json!({
        "kind": "wip", "tool": "xtask lint wip", "at": crate::roster::utc(r.at.max(0) as u64),
        "window_days": WINDOW_DAYS, "current_phase": current, "sources": r.sources,
        "per_kind": per_kind, "combined": combined,
        "warning": warn, "bet18_signal": signal, "m0_gate_open": r.tracker.exits("M0").iter().any(|b| open_at(b, r.at)),
        "ahead_allocations": named, "research_allocations": research, "critical_path": critical_path,
        "aged_blockers": aged, "blocker_closure": stall["blocker_closure"],
        "closes_in_window_diagnostic": closes_in_window, "kill": stall["kill"],
    }))
}

/// The M0/M1 blocker closure at `at`: both exits and everything they transitively block on, without the beads that did
/// not exist yet.
fn blockers(tracker: &Tracker, at: i64) -> Vec<&Bead> {
    let mut roots = tracker.exits("M0");
    roots.extend(tracker.exits("M1"));
    tracker
        .closure(&roots)
        .iter()
        .filter_map(|id| tracker.beads.get(id))
        .filter(|b| b.created.is_none_or(|created| created <= at))
        .collect()
}

/// The BET-18 kill line (§70.2 rule 2) from the tracker alone: how long no bead of the open M0/M1 blocker closure has
/// closed. An exempt bead inside the closure counts like any other, because the rule names no exemption for it.
///
/// `state` is `stalled` past 14 days, `moving` before that, and `nothing_open` if no bead of the closure is open, which
/// also holds when the tracker has no exit bead. `closes` lists each close of the last 14 days with its receipt, so a
/// bulk close that silences the guard can be seen. A bead that was reopened counts at its latest close.
pub fn stall(tracker: &Tracker, at: i64) -> Value {
    let utc = |t: i64| crate::roster::utc(t.max(0) as u64);
    let members = blockers(tracker, at);
    let open = members.iter().filter(|b| open_at(b, at)).count();
    let mut closes: Vec<(i64, &Bead)> = members
        .iter()
        .filter_map(|b| b.closed.filter(|t| *t <= at).map(|t| (t, *b)))
        .collect();
    closes.sort_by_key(|(t, b)| (*t, &b.id));
    let last = closes.last().map(|(t, _)| *t);
    let since = last.or_else(|| members.iter().filter_map(|b| b.created).min());
    let past = since.is_some_and(|s| at - s > DEADLOCK_DAYS * DAY);
    let ids: Vec<&str> = members.iter().map(|b| b.id.as_str()).collect();
    let digest = format!("blake3:{}", blake3::hash(ids.join("\n").as_bytes()));
    let days = since.map(|s| (at - s) / DAY);
    let kill = match since {
        Some(s) if open > 0 && past => json!({
            "kill_state": "Fired", "kill": "BET-18", "first_day": utc(s), "last_close": last.map(utc),
            "days": days, "blocker_closure_digest": digest,
            "fallback": "owner ADR that re-scopes the blocked gate"}),
        _ => Value::Null,
    };
    let state = match (open, past) {
        (0, _) => "nothing_open",
        (_, true) => "stalled",
        (_, false) => "moving",
    };
    let recent: Vec<Value> = closes
        .iter()
        .filter(|(t, _)| at - t <= DEADLOCK_DAYS * DAY)
        .map(|(t, b)| json!({"bead": b.id, "bd": b.bd, "closed_at": utc(*t), "receipt": b.receipt}))
        .collect();
    json!({
        "kind": "wip_stall", "tool": "xtask lint wip --stall", "at": utc(at), "state": state,
        "last_close": last.map(utc), "days": days,
        "line_falls_at": since.map(|s| utc(s + DEADLOCK_DAYS * DAY)),
        "blocker_closure": {"beads": members.len(), "open": open, "digest": digest},
        "closes": recent, "kill": kill,
    })
}
