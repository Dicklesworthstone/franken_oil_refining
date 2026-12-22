//! The §60.9 per-kind id grammar (ADR-007, §0.8), as the one check every registry id field goes through.
//!
//! Ids are exact text: zero padding is never normalised (`INV-WAR-1` and `INV-WAR-01` are different ids), and an
//! adjudication citation (`INT-cc2-4`, `INT-cc3-3`) is never a registry id, whatever kind the field expects.

/// The id kinds the registries use in id fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdKind {
    /// An open item: `OPEN-<AREA>-<NN>`, including the owner rulings `OPEN-OWN-<NN>`.
    Open,
    /// An alias of an open item: `OPEN-OWN-U<NN>`, another `OPEN-<AREA>-<NN>`, `DR-<NN>` or `DR-X<n>-<n>`.
    OpenAlias,
    /// A bead: `BD-<NNN>`, optionally `.<n>`.
    Bead,
    /// A tracker reference that a close may carry: a bead, or a reality-check bead `RC-<NN>`, optionally `.<n>`.
    /// RC beads are not plan rows and are outside the §60.9 grammar, so only the close policy's
    /// `target_override.bead` uses this kind.
    ClosableBead,
    /// An invariant: `INV-<AREA>-<n>`.
    Invariant,
    /// A gate: `G-<AREA>-<NN|NAME>`.
    Gate,
    /// A refusal: `FORL-REF-<NNN>`.
    Refusal,
    /// A WK0 archive snapshot row: `WK0-<NN>`.
    Snapshot,
    /// A public source: `<AGENCY>-<NN>`, bare (archive rows) or as `SRC:<AGENCY>-<NN>` (Appendix I).
    Source,
}

impl IdKind {
    pub const fn name(self) -> &'static str {
        match self {
            IdKind::Open => "OPEN",
            IdKind::OpenAlias => "OPEN alias",
            IdKind::Bead => "BD",
            IdKind::ClosableBead => "BD or RC",
            IdKind::Invariant => "INV",
            IdKind::Gate => "G",
            IdKind::Refusal => "FORL-REF",
            IdKind::Snapshot => "WK0 snapshot",
            IdKind::Source => "SRC",
        }
    }
}

fn digits(s: &str, n: Option<usize>) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && n.is_none_or(|n| s.len() == n)
}

/// `[A-Z][A-Z0-9]*`.
fn area(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// `INT-cc<n>-<n>`: an adjudication settlement citation.
pub fn is_adjudication_citation(s: &str) -> bool {
    s.strip_prefix("INT-cc")
        .and_then(|r| r.split_once('-'))
        .is_some_and(|(a, b)| digits(a, None) && digits(b, None))
}

/// `PREFIX-<AREA>-<tail>` with `tail` checked by `ok_tail`.
fn area_tail(s: &str, prefix: &str, ok_tail: impl Fn(&str) -> bool) -> bool {
    s.strip_prefix(prefix)
        .and_then(|r| r.split_once('-'))
        .is_some_and(|(a, t)| area(a) && ok_tail(t))
}

/// `PREFIX` and `width` digits, optionally `.<n>`.
fn bead(s: &str, prefix: &str, width: usize) -> bool {
    s.strip_prefix(prefix)
        .is_some_and(|t| match t.split_once('.') {
            Some((n, sub)) => digits(n, Some(width)) && digits(sub, None),
            None => digits(t, Some(width)),
        })
}

/// Check `s` against `kind`'s production. `Err` carries the reason.
pub fn check(kind: IdKind, s: &str) -> Result<(), String> {
    if is_adjudication_citation(s) {
        return Err("an adjudication citation (INT-cc<n>-<n>) is not a registry id (§60.9)".into());
    }
    let ok = match kind {
        IdKind::Open => area_tail(s, "OPEN-", |t| digits(t, Some(2))),
        IdKind::OpenAlias => {
            s.strip_prefix("OPEN-OWN-U")
                .is_some_and(|t| digits(t, Some(2)))
                || area_tail(s, "OPEN-", |t| digits(t, Some(2)))
                || s.strip_prefix("DR-").is_some_and(|t| digits(t, Some(2)))
                || s.strip_prefix("DR-X")
                    .and_then(|r| r.split_once('-'))
                    .is_some_and(|(a, b)| digits(a, None) && digits(b, None))
        }
        IdKind::Bead => bead(s, "BD-", 3),
        IdKind::ClosableBead => bead(s, "BD-", 3) || bead(s, "RC-", 2),
        IdKind::Invariant => area_tail(s, "INV-", |t| digits(t, None)),
        IdKind::Gate => area_tail(s, "G-", |t| {
            digits(t, Some(2))
                || (t.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                    && t.bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
                    && !t.ends_with('-'))
        }),
        IdKind::Refusal => s
            .strip_prefix("FORL-REF-")
            .is_some_and(|t| digits(t, Some(3))),
        IdKind::Snapshot => s.strip_prefix("WK0-").is_some_and(|t| digits(t, Some(2))),
        IdKind::Source => s
            .strip_prefix("SRC:")
            .unwrap_or(s)
            .split_once('-')
            .is_some_and(|(a, n)| area(a) && digits(n, Some(2))),
    };
    if ok {
        Ok(())
    } else {
        Err(format!("not a {} id (§60.9)", kind.name()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn productions() {
        assert!(check(IdKind::Open, "OPEN-OWN-02").is_ok());
        assert!(check(IdKind::Open, "OPEN-DATA-03").is_ok());
        assert!(
            check(IdKind::Open, "OPEN-OWN-2").is_err(),
            "zero padding is part of the id"
        );
        assert!(check(IdKind::OpenAlias, "OPEN-OWN-U03").is_ok());
        assert!(check(IdKind::OpenAlias, "DR-X3-12").is_ok());
        assert!(check(IdKind::Bead, "BD-133.2").is_ok());
        assert!(check(IdKind::Bead, "BD-33").is_err());
        assert!(check(IdKind::Bead, "RC-01").is_err());
        for id in ["BD-040", "RC-01", "RC-15.1"] {
            assert!(check(IdKind::ClosableBead, id).is_ok(), "{id}");
        }
        for id in ["RC-1", "RC-001", "RC-01.", "XX-01"] {
            assert!(check(IdKind::ClosableBead, id).is_err(), "{id}");
        }
        assert!(check(IdKind::Invariant, "INV-WAR-1").is_ok());
        assert!(check(IdKind::Invariant, "INV-WAR-01").is_ok());
        assert_ne!(
            "INV-WAR-1", "INV-WAR-01",
            "both parse; neither is rewritten into the other"
        );
        assert!(check(IdKind::Gate, "G-WS-01").is_ok());
        assert!(check(IdKind::Gate, "G-VV-RGR-09").is_ok());
        assert!(check(IdKind::Refusal, "FORL-REF-902").is_ok());
        assert!(check(IdKind::Source, "EPA-21").is_ok());
        assert!(check(IdKind::Source, "SRC:ST-25").is_ok());
        for kind in [IdKind::Open, IdKind::Invariant, IdKind::Gate, IdKind::Bead] {
            let e = check(kind, "INT-cc3-7").unwrap_err();
            assert!(e.contains("adjudication citation"), "{e}");
        }
    }
}
