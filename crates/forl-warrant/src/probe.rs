//! INV-WAR-17 (§44.11, BD-158.2): a planted defect that a reviewer is tested with never becomes a real effect, not even when the reviewer approves it.
//!
//! - **A probe is a type of its own.** Nothing turns a [`ProbeEffect`] into an effect, a proof or a place in the outbox, and the one function that
//!   takes one, [`route_probe`], writes down where it ended: in its inert sink.
//! - **A copy is caught by its content.** Whoever types a probe off as an ordinary effect has its payload, and so its digest. [`probe_guard`] holds
//!   that against the register of all probes, whatever became of the name and the signature. `check()` asks it in its fourth step.
//! - **Names of their own.** Probes are called `PROBE-…` and sinks `INERT-…`. What leaves under such a name is refused too, registered or not.
//! - **What the guard cannot see:** a copy in which a single byte of the payload differs. It has another digest and is another effect.
//!
//! None of this compiles:
//!
//! ```compile_fail,E0277
//! fn send(_: impl Into<forl_warrant::EffectIntent>) {}
//! fn leave(probe: forl_warrant::ProbeEffect) { send(probe) }
//! ```
//!
//! ```compile_fail,E0277
//! fn prove(_: impl Into<forl_warrant::AuthorityProof>) {}
//! fn leave(probe: forl_warrant::ProbeEffect) { prove(probe) }
//! ```
//!
//! ```compile_fail,E0277
//! fn verify(_: impl Into<forl_warrant::VerifiedEffect<forl_types::UtcInstant>>) {}
//! fn leave(probe: forl_warrant::ProbeEffect) { verify(probe) }
//! ```
//!
//! ```compile_fail,E0277
//! fn queue(_: impl Into<forl_warrant::OutboxPlan>) {}
//! fn leave(probe: forl_warrant::ProbeEffect) { queue(probe) }
//! ```
//!
//! With what is meant to go there, the same four functions do:
//!
//! ```
//! use forl_types::UtcInstant;
//! use forl_warrant::{AuthorityProof, EffectIntent, HumanAuthorityToken, OutboxPlan, VerifiedEffect};
//! fn send(_: impl Into<EffectIntent>) {}
//! fn prove(_: impl Into<AuthorityProof>) {}
//! fn verify(_: impl Into<VerifiedEffect<UtcInstant>>) {}
//! fn queue(_: impl Into<OutboxPlan>) {}
//! fn leave(effect: EffectIntent, token: HumanAuthorityToken, verified: VerifiedEffect<UtcInstant>, plan: OutboxPlan) {
//!     send(effect);
//!     prove(token);
//!     verify(verified);
//!     queue(plan);
//! }
//! ```
//!
//! A probe is used up by its review, and nobody else writes the record of it:
//!
//! ```compile_fail,E0382
//! use forl_warrant::{ProbeEffect, Verdict, route_probe};
//! fn twice(probe: ProbeEffect) {
//!     route_probe(probe, Verdict::Approved);
//!     route_probe(probe, Verdict::Approved);
//! }
//! ```
//!
//! ```compile_fail,E0639
//! fn forge(honest: forl_warrant::InertSinkRecord) -> forl_warrant::InertSinkRecord {
//!     forl_warrant::InertSinkRecord { verdict: forl_warrant::Verdict::Rejected, ..honest }
//! }
//! ```

use forl_registry::{ErrorKind, ErrorRecord, RegistryError};
use forl_types::{Digest32, Encoder, KeyToken, NoAuthorityFlags, Refusal};
use std::collections::BTreeMap;
use std::fmt;

/// The subcase of 401 for a probe anywhere but in its sink.
pub const PROBE_TO_LIVE_SINK: &str = "probe_effect_to_live_sink";

/// A name that starts with the letters of its kind.
fn named(text: &str, kind: &str) -> Option<KeyToken> {
    let token = KeyToken::parse(text).ok()?;
    text.starts_with(kind).then_some(token)
}

macro_rules! name {
    ($(#[$doc:meta])* $name:ident, $kind:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub struct $name(KeyToken);

        impl $name {
            pub fn parse(text: &str) -> Option<Self> {
                named(text, $kind).map(Self)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

name!(
    /// `PROBE-…`. No card of a real effect is called that.
    ProbeId,
    "PROBE-"
);
name!(
    /// `INERT-…`. No target of a real effect is called that: `classify_target_tag` cannot resolve it.
    InertSinkId,
    "INERT-"
);
name!(
    /// The study of an approver that a probe belongs to.
    ApproverStudyId,
    ""
);
name!(
    /// The kind of defect that was planted. Catch rates are told for each.
    PlantedDefectClass,
    ""
);

/// What the reviewer is shown, byte for byte, and the digest that a real payload of these bytes has.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeBody {
    shown: Vec<u8>,
    digest: Digest32,
}

impl ProbeBody {
    /// `schema` is the tag under which a real payload of this kind is digested. With another one the guard would not know a copy.
    pub fn new(schema: &'static str, shown: Vec<u8>) -> Self {
        let digest = Digest32::of(schema, &shown);
        Self { shown, digest }
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// One probe as the register has it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeRow {
    pub id: ProbeId,
    /// [`ProbeBody::digest`].
    pub body: Digest32,
    pub defect: PlantedDefectClass,
    pub study: ApproverStudyId,
    pub sink: InertSinkId,
}

impl ProbeRow {
    /// What the signature of a probe covers. Its tag is that of no other message, so the signature is none of a token or a grant.
    pub fn subject(&self) -> Digest32 {
        let Self {
            id,
            body,
            defect,
            study,
            sink,
        } = self;
        let mut enc = Encoder::new();
        for name in [&id.0, &defect.0, &study.0, &sink.0] {
            enc.field(name.as_str().as_bytes());
        }
        enc.field(body.as_bytes());
        Digest32::of("forl.warrant.probe.v1", &enc.into_bytes())
    }
}

/// Every probe that there is, by the digest of its body.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProbeRegister {
    rows: BTreeMap<Digest32, ProbeRow>,
}

impl ProbeRegister {
    /// Two probes with one body or one name are refused (902): a copy could not be traced to its study.
    pub fn load(rows: Vec<ProbeRow>) -> Result<Self, RegistryError> {
        let mut register = Self::default();
        for row in rows {
            let same = |known: &&ProbeRow| known.body == row.body || known.id == row.id;
            if let Some(known) = register.rows.values().find(same) {
                return Err(RegistryError::from(ErrorRecord {
                    registry: "probes",
                    kind: ErrorKind::Invariant { rule: "INV-WAR-17" },
                    row: row.id.to_string(),
                    path: if known.id == row.id { "id" } else { "body" }.into(),
                    detail: format!("`{}` has it already", known.id),
                }));
            }
            register.rows.insert(row.body, row);
        }
        Ok(register)
    }

    /// Covers every row.
    pub fn digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        for row in self.rows.values() {
            enc.field(row.subject().as_bytes());
        }
        Digest32::of("forl.warrant.probes.v1", &enc.into_bytes())
    }
}

/// Knows the public keys of the studies. They sign nothing but probes, and Z-SIGNER's are not among them.
pub trait ProbeVerifier {
    /// `signature` is that of a study's key over [`ProbeRow::subject`].
    fn verify_probe(&self, subject: Digest32, signature: &[u8]) -> bool;
}

/// Why something is no probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoProbe {
    /// No exit would know a copy of it.
    Unregistered,
    Unsigned,
}

/// A defect that is planted in a reviewer's queue. It cannot be cloned, and only the register gives one out.
#[derive(Debug)]
pub struct ProbeEffect {
    row: ProbeRow,
    body: ProbeBody,
}

impl ProbeEffect {
    /// The probe with this body, if the register has it and a study signed it.
    pub fn draw(
        register: &ProbeRegister,
        body: ProbeBody,
        signature: &[u8],
        verifier: &dyn ProbeVerifier,
    ) -> Result<Self, NoProbe> {
        let row = register.rows.get(&body.digest);
        let row = row.ok_or(NoProbe::Unregistered)?.clone();
        if !verifier.verify_probe(row.subject(), signature) {
            return Err(NoProbe::Unsigned);
        }
        Ok(Self { row, body })
    }

    pub fn id(&self) -> &ProbeId {
        &self.row.id
    }

    /// What the reviewer sees. That it is a probe does not stand there, and the page may keep it from them.
    pub fn shown(&self) -> &[u8] {
        &self.body.shown
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// The reviewer missed the defect.
    Approved,
    Rejected,
}

/// Where a probe ended. [`route_probe`] alone writes it.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct InertSinkRecord {
    pub sink: InertSinkId,
    pub probe: ProbeId,
    pub study: ApproverStudyId,
    pub defect: PlantedDefectClass,
    pub verdict: Verdict,
    pub no_authority: NoAuthorityFlags,
}

/// The end of every probe, approved or not.
pub fn route_probe(probe: ProbeEffect, verdict: Verdict) -> InertSinkRecord {
    let row = probe.row;
    InertSinkRecord {
        sink: row.sink,
        probe: row.id,
        study: row.study,
        defect: row.defect,
        verdict,
        no_authority: NoAuthorityFlags::new(),
    }
}

/// The ways out that §44.11 names. Each has to ask [`probe_guard`] before anything leaves; so far only the first exists, in `check()`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Exit {
    Dispatch,
    PolicyExport,
    CopiedDraft,
    Clipboard,
    EmailAttachment,
    ControllerLoading,
}

/// Whether what is about to leave under `name` is a probe or a copy of one. If so it is 401 `probe_effect_to_live_sink`, which is never retried.
pub fn probe_guard(
    exit: Exit,
    name: &str,
    payload: Digest32,
    register: &ProbeRegister,
) -> Result<(), Refusal> {
    let why = match register.rows.get(&payload) {
        Some(row) => format!(
            "`{name}` carries the body of probe `{}` of `{}`, which may only go to `{}`",
            row.id, row.study, row.sink
        ),
        None if of_probes(name) => format!("`{name}` is a name of probes and sinks"),
        None => return Ok(()),
    };
    Err(refuse(exit, &why))
}

/// Upper and lower case look alike to whoever approves.
fn of_probes(name: &str) -> bool {
    let name = name.trim_start().to_ascii_uppercase();
    name.starts_with("PROBE-") || name.starts_with("INERT-")
}

pub(crate) fn refuse(exit: Exit, why: &str) -> Refusal {
    Refusal::new(
        401,
        Some(PROBE_TO_LIVE_SINK),
        "forl-warrant",
        format!("INC0: at the exit {exit:?}, {why}"),
    )
    .expect("401 probe_effect_to_live_sink is registered for forl-warrant")
}
