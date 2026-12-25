//! `forl.receipt.v1`: what ran, on what, under which budget, and what came out (§62.6, its single home; BD-045).
//!
//! Types of higher layers stand here as plain data that their owners check before they use it: the evidence lane
//! (`forl-claim`), what a receipt may be cited for (V&V, G-VV-RGR-03) and the gate runs it evidences (§66.1). This crate
//! checks that a receipt is complete and well formed, and nothing about whether it deserves to pass a gate.

use crate::budget::JobBudgetDecl;
use crate::codec::{
    FrameReader, frame, present, put_named_digests, put_optional_digest, put_optional_text, worded,
};
use crate::error::WireError;
use forl_types::{
    CanonicalRecord, DecodeErrorKind, DependencyRef, DescriptorDecodeError, DeterminismClaim,
    DeterminismClass, Digest32, Encoder, HostScope, LaneTag, ReferenceKind, UtcInstant,
    WorkerInvariance,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Normative receipt schema tag (§62.6).
pub const RECEIPT_SCHEMA: &str = "forl.receipt.v1";
pub const RUNNER_NEUTRAL_DOMAIN: &str = "forl.runner-neutral-run.v1";
pub const GATE_RUN_REF_SCHEMA: &str = "forl.wire.gate-run-ref.v1";
pub const ELIGIBILITY_SCHEMA: &str = "forl.wire.eligibility.v1";

/// The digest that says "this job had none" for an input, such as the calendars of a compile job. It differs from
/// field to field, and [`ReproducibilityReceipt::inputs_declared_none`] finds it again. A field left out is refused.
#[must_use]
pub fn declared_none(input: &str) -> Digest32 {
    Digest32::of("forl.wire.declared-none.v1", input.as_bytes())
}

/// The determinism of a run that nobody repeated: class C4, no worker count tried, and the dependencies as a whole as the
/// weakest part, since none of them was looked at.
pub fn no_determinism_claim(
    dependency_closure: Digest32,
    host: HostScope,
) -> Result<DeterminismClaim, WireError> {
    let refused = |detail| WireError::Invalid {
        frame: RECEIPT_SCHEMA,
        field: "determinism",
        detail,
    };
    Ok(DeterminismClaim {
        class: DeterminismClass::C4Uncontrolled,
        host,
        workers: WorkerInvariance::new(Vec::new(), false, false, false)
            .map_err(|_| refused("needs worker counts"))?,
        weakest: DependencyRef {
            kind: ReferenceKind::parse("dependency-closure")
                .map_err(|_| refused("needs another reference kind"))?,
            digest: dependency_closure,
        },
        denominator: 0,
    })
}

/// A git commit: 40 lowercase hex digits, and not the null id that git prints for "no commit".
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitRev(String);

impl GitRev {
    pub fn parse(text: &str) -> Option<Self> {
        let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        (text.len() == 40 && text.bytes().all(hex) && text.bytes().any(|b| b != b'0'))
            .then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn read(r: &mut FrameReader<'_>, field: &'static str) -> Result<Self, WireError> {
        let text = r.text(field)?;
        Self::parse(text).ok_or_else(|| r.refuse(field, DecodeErrorKind::InvalidValue, Some(text)))
    }
}

macro_rules! worded_enum {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                match text { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

worded_enum!(BuildProfile { Dev = "dev", Release = "release", Test = "test", Bench = "bench" });
worded_enum!(
    /// Whether the job did what it was started for. A job that ran to its end and found a failure is a `Fail`.
    RunResult { Pass = "pass", Fail = "fail" }
);

/// Who vouches for the run (§62.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerificationOrigin {
    CiRun { id: String, sha: GitRev },
    LocalSelfVerified,
    IndependentAuditor,
}

/// What ran, independent of the runner that ran it (EDR C12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerNeutralRun {
    pub source_commit: GitRev,
    /// The command or the job's specification.
    pub job_manifest: Digest32,
    pub dependency_closure: Digest32,
    pub toolchain: Digest32,
    pub host: HostScope,
    pub result: RunResult,
    pub artifacts: BTreeMap<String, Digest32>,
    pub job_budget: JobBudgetDecl,
}

impl RunnerNeutralRun {
    pub fn validate(&self) -> Result<(), WireError> {
        for (field, digest) in [
            ("job_manifest", self.job_manifest),
            ("dependency_closure", self.dependency_closure),
            ("toolchain", self.toolchain),
        ] {
            present(RUNNER_NEUTRAL_DOMAIN, field, digest)?;
        }
        for (name, digest) in &self.artifacts {
            worded(RUNNER_NEUTRAL_DOMAIN, "artifacts", name)?;
            present(RUNNER_NEUTRAL_DOMAIN, "artifacts", *digest)?;
        }
        self.job_budget.validate()
    }

    /// The same under every runner that ran the same job with the same result.
    #[must_use]
    pub fn semantic_digest(&self) -> Digest32 {
        Digest32::of(RUNNER_NEUTRAL_DOMAIN, &self.encode())
    }
}

impl CanonicalRecord for RunnerNeutralRun {
    type Error = WireError;
    const SCHEMA: &'static str = RUNNER_NEUTRAL_DOMAIN;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(RUNNER_NEUTRAL_DOMAIN);
        out.field(self.source_commit.as_str().as_bytes());
        out.field(self.job_manifest.as_bytes());
        out.field(self.dependency_closure.as_bytes());
        out.field(self.toolchain.as_bytes());
        out.field(&self.host.encode());
        out.field(self.result.as_str().as_bytes());
        put_named_digests(&mut out, &self.artifacts);
        out.field(&self.job_budget.encode());
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(RUNNER_NEUTRAL_DOMAIN, bytes)?;
        let run = Self {
            source_commit: GitRev::read(&mut r, "source_commit")?,
            job_manifest: r.digest("job_manifest")?,
            dependency_closure: r.digest("dependency_closure")?,
            toolchain: r.digest("toolchain")?,
            host: {
                let host = r.nested("host")?;
                descriptor(&r, "host", host, HostScope::decode)?
            },
            result: word(&mut r, "result", RunResult::parse)?,
            artifacts: r.named_digests("artifacts")?,
            job_budget: JobBudgetDecl::decode(r.nested("job_budget")?)?,
        };
        r.finish()?;
        run.validate()?;
        Ok(run)
    }
}

fn word<T>(
    r: &mut FrameReader<'_>,
    field: &'static str,
    parse: fn(&str) -> Option<T>,
) -> Result<T, WireError> {
    let text = r.text(field)?;
    parse(text).ok_or_else(|| r.refuse(field, DecodeErrorKind::InvalidValue, Some(text)))
}

/// A record of `forl-types` inside a frame. Its own refusal is quoted, and the field is ours.
fn descriptor<T>(
    r: &FrameReader<'_>,
    field: &'static str,
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, DescriptorDecodeError>,
) -> Result<T, WireError> {
    decode(bytes).map_err(|error| {
        let kind = match &error {
            DescriptorDecodeError::Encoding(codec) => codec.kind,
            _ => DecodeErrorKind::InvalidValue,
        };
        r.refuse(field, kind, Some(&error.to_string()))
    })
}

/// A set of frames as one field: its members in the order of their type, each once.
fn put_set<T: CanonicalRecord>(out: &mut Encoder, set: &BTreeSet<T>) {
    let mut members = Encoder::new();
    for member in set {
        members.field(&member.encode());
    }
    out.field(&members.into_bytes());
}

fn read_set<T: CanonicalRecord<Error = WireError> + Ord>(
    r: &mut FrameReader<'_>,
    field: &'static str,
) -> Result<BTreeSet<T>, WireError> {
    let members = r.members(field, |list| Ok((T::decode(list.nested(field)?)?, ())))?;
    Ok(members.into_keys().collect())
}

/// One use that a receipt may be cited for: a kind of claim, the lane its evidence came from, where the claim goes and
/// what its verifier covers (G-VV-RGR-03). A receipt without any may be cited for no claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EligibilityDto {
    pub claim_kind: String,
    pub provenance: LaneTag,
    pub destination: String,
    pub verifier_scope: String,
}

impl EligibilityDto {
    fn key(&self) -> (&str, u8, &str, &str) {
        (
            &self.claim_kind,
            self.provenance as u8,
            &self.destination,
            &self.verifier_scope,
        )
    }

    fn validate(&self) -> Result<(), WireError> {
        worded(ELIGIBILITY_SCHEMA, "claim_kind", &self.claim_kind)?;
        worded(ELIGIBILITY_SCHEMA, "destination", &self.destination)?;
        worded(ELIGIBILITY_SCHEMA, "verifier_scope", &self.verifier_scope)
    }
}

impl Ord for EligibilityDto {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl PartialOrd for EligibilityDto {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl CanonicalRecord for EligibilityDto {
    type Error = WireError;
    const SCHEMA: &'static str = ELIGIBILITY_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(ELIGIBILITY_SCHEMA);
        out.field(self.claim_kind.as_bytes());
        out.field(&self.provenance.encode());
        out.field(self.destination.as_bytes());
        out.field(self.verifier_scope.as_bytes());
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(ELIGIBILITY_SCHEMA, bytes)?;
        let use_ = Self {
            claim_kind: r.text("claim_kind")?.to_owned(),
            provenance: {
                let lane = r.nested("provenance")?;
                descriptor(&r, "provenance", lane, LaneTag::decode)?
            },
            destination: r.text("destination")?.to_owned(),
            verifier_scope: r.text("verifier_scope")?.to_owned(),
        };
        r.finish()?;
        use_.validate()?;
        Ok(use_)
    }
}

/// The plain data of a `GateRunRef` (§66.1, FE-41). `forl-vv` turns it into its own type and checks it there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GateRunRefDto {
    pub gate: String,
    pub predicate: Digest32,
    pub arm: Option<String>,
    pub scope: Digest32,
    pub configuration: Digest32,
    /// The receipts that the run read, by digest.
    pub inputs: BTreeSet<Digest32>,
    pub started: UtcInstant,
    /// `None` while the run is under way.
    pub finished: Option<UtcInstant>,
    pub revision: GitRev,
}

impl GateRunRefDto {
    fn validate(&self) -> Result<(), WireError> {
        worded(GATE_RUN_REF_SCHEMA, "gate", &self.gate)?;
        if let Some(arm) = &self.arm {
            worded(GATE_RUN_REF_SCHEMA, "arm", arm)?;
        }
        present(GATE_RUN_REF_SCHEMA, "predicate", self.predicate)?;
        present(GATE_RUN_REF_SCHEMA, "scope", self.scope)?;
        present(GATE_RUN_REF_SCHEMA, "configuration", self.configuration)?;
        for input in &self.inputs {
            present(GATE_RUN_REF_SCHEMA, "inputs", *input)?;
        }
        if self.finished.is_some_and(|end| end < self.started) {
            return Err(WireError::Invalid {
                frame: GATE_RUN_REF_SCHEMA,
                field: "finished",
                detail: "lies before the run's start",
            });
        }
        Ok(())
    }
}

impl CanonicalRecord for GateRunRefDto {
    type Error = WireError;
    const SCHEMA: &'static str = GATE_RUN_REF_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(GATE_RUN_REF_SCHEMA);
        out.field(self.gate.as_bytes());
        out.field(self.predicate.as_bytes());
        put_optional_text(&mut out, self.arm.as_deref());
        out.field(self.scope.as_bytes());
        out.field(self.configuration.as_bytes());
        let mut inputs = Encoder::new();
        for input in &self.inputs {
            inputs.field(input.as_bytes());
        }
        out.field(&inputs.into_bytes());
        out.field(&self.started.0.to_le_bytes());
        match self.finished {
            None => out.field(&[]),
            Some(end) => out.field(&end.0.to_le_bytes()),
        }
        out.field(self.revision.as_str().as_bytes());
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(GATE_RUN_REF_SCHEMA, bytes)?;
        let run = Self {
            gate: r.text("gate")?.to_owned(),
            predicate: r.digest("predicate")?,
            arm: r.optional_text("arm")?,
            scope: r.digest("scope")?,
            configuration: r.digest("configuration")?,
            inputs: r
                .members("inputs", |list| Ok((list.digest("inputs")?, ())))?
                .into_keys()
                .collect(),
            started: UtcInstant(i64::from_le_bytes(r.fixed("started")?)),
            finished: match r.bytes("finished")? {
                [] => None,
                end => Some(UtcInstant(i64::from_le_bytes(end.try_into().map_err(
                    |_| r.refuse("finished", DecodeErrorKind::InvalidValue, None),
                )?))),
            },
            revision: GitRev::read(&mut r, "revision")?,
        };
        r.finish()?;
        run.validate()?;
        Ok(run)
    }
}

/// §62.6's reproducibility receipt, field by field in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReproducibilityReceipt {
    /// The world that supplied the evidence. `None` for a job that read no world, such as a build or a key ceremony;
    /// such a receipt may be cited for no claim.
    pub lane: Option<LaneTag>,
    pub gate_eligible: BTreeSet<EligibilityDto>,
    pub target_triple: String,
    pub rustc_version: String,
    pub profile: BuildProfile,
    pub stack_lock: Digest32,
    pub catalogue: Digest32,
    pub calendars: Digest32,
    pub battery_or_case: Digest32,
    pub transcript_or_input_root: Digest32,
    pub determinism: DeterminismClaim,
    /// The scope manifest's digest (§63.5).
    pub scope: Option<Digest32>,
    pub verified_by: VerificationOrigin,
    pub output: Digest32,
    /// Checked by `fa-verify`, not here.
    pub fa_bundle: Option<Digest32>,
    pub run: RunnerNeutralRun,
    pub gate_runs: BTreeSet<GateRunRefDto>,
}

impl ReproducibilityReceipt {
    fn inputs(&self) -> [(&'static str, Digest32); 5] {
        [
            ("stack_lock", self.stack_lock),
            ("catalogue", self.catalogue),
            ("calendars", self.calendars),
            ("battery_or_case", self.battery_or_case),
            ("transcript_or_input_root", self.transcript_or_input_root),
        ]
    }

    /// The inputs of which the receipt says that the job had none.
    #[must_use]
    pub fn inputs_declared_none(&self) -> Vec<&'static str> {
        self.inputs()
            .into_iter()
            .filter(|(field, digest)| *digest == declared_none(field))
            .map(|(field, _)| field)
            .collect()
    }

    pub fn validate(&self) -> Result<(), WireError> {
        worded(RECEIPT_SCHEMA, "target_triple", &self.target_triple)?;
        worded(RECEIPT_SCHEMA, "rustc_version", &self.rustc_version)?;
        for (field, digest) in self.inputs() {
            present(RECEIPT_SCHEMA, field, digest)?;
        }
        present(RECEIPT_SCHEMA, "output", self.output)?;
        for (field, digest) in [("scope", self.scope), ("fa_bundle", self.fa_bundle)] {
            if let Some(digest) = digest {
                present(RECEIPT_SCHEMA, field, digest)?;
            }
        }
        if let VerificationOrigin::CiRun { id, .. } = &self.verified_by {
            worded(RECEIPT_SCHEMA, "verified_by", id)?;
        }
        if self.lane.is_none() && !self.gate_eligible.is_empty() {
            return Err(WireError::Invalid {
                frame: RECEIPT_SCHEMA,
                field: "gate_eligible",
                detail: "names a use, but no lane supplied evidence",
            });
        }
        self.gate_eligible
            .iter()
            .try_for_each(EligibilityDto::validate)?;
        self.gate_runs
            .iter()
            .try_for_each(GateRunRefDto::validate)?;
        self.run.validate()
    }

    #[must_use]
    pub fn digest(&self) -> Digest32 {
        Digest32::of(RECEIPT_SCHEMA, &self.encode())
    }
}

impl CanonicalRecord for ReproducibilityReceipt {
    type Error = WireError;
    const SCHEMA: &'static str = RECEIPT_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(RECEIPT_SCHEMA);
        match self.lane {
            None => out.field(&[]),
            Some(lane) => out.field(&lane.encode()),
        }
        put_set(&mut out, &self.gate_eligible);
        out.field(self.target_triple.as_bytes());
        out.field(self.rustc_version.as_bytes());
        out.field(self.profile.as_str().as_bytes());
        for (_, digest) in self.inputs() {
            out.field(digest.as_bytes());
        }
        out.field(&self.determinism.encode());
        put_optional_digest(&mut out, self.scope);
        match &self.verified_by {
            VerificationOrigin::CiRun { id, sha } => {
                out.field(&[0]);
                out.field(id.as_bytes());
                out.field(sha.as_str().as_bytes());
            }
            VerificationOrigin::LocalSelfVerified => out.field(&[1]),
            VerificationOrigin::IndependentAuditor => out.field(&[2]),
        }
        out.field(self.output.as_bytes());
        put_optional_digest(&mut out, self.fa_bundle);
        out.field(&self.run.encode());
        put_set(&mut out, &self.gate_runs);
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(RECEIPT_SCHEMA, bytes)?;
        let receipt = Self {
            lane: match r.bytes("lane")? {
                [] => None,
                lane => Some(descriptor(&r, "lane", lane, LaneTag::decode)?),
            },
            gate_eligible: read_set(&mut r, "gate_eligible")?,
            target_triple: r.text("target_triple")?.to_owned(),
            rustc_version: r.text("rustc_version")?.to_owned(),
            profile: word(&mut r, "profile", BuildProfile::parse)?,
            stack_lock: r.digest("stack_lock")?,
            catalogue: r.digest("catalogue")?,
            calendars: r.digest("calendars")?,
            battery_or_case: r.digest("battery_or_case")?,
            transcript_or_input_root: r.digest("transcript_or_input_root")?,
            determinism: {
                let claim = r.nested("determinism")?;
                descriptor(&r, "determinism", claim, DeterminismClaim::decode)?
            },
            scope: r.optional_digest("scope")?,
            verified_by: match r.fixed::<1>("verified_by")? {
                [0] => VerificationOrigin::CiRun {
                    id: r.text("verified_by")?.to_owned(),
                    sha: GitRev::read(&mut r, "verified_by")?,
                },
                [1] => VerificationOrigin::LocalSelfVerified,
                [2] => VerificationOrigin::IndependentAuditor,
                _ => return Err(r.refuse("verified_by", DecodeErrorKind::InvalidValue, None)),
            },
            output: r.digest("output")?,
            fa_bundle: r.optional_digest("fa_bundle")?,
            run: RunnerNeutralRun::decode(r.nested("run")?)?,
            gate_runs: read_set(&mut r, "gate_runs")?,
        };
        r.finish()?;
        receipt.validate()?;
        Ok(receipt)
    }
}
