//! Single-home `forl.receipt.v1` (`ReproducibilityReceipt`) and EDR C12 `RunnerNeutralRun` (§62.6; BD-045).

use crate::budget::{JobBudgetDecl, WireError};
use forl_types::{DecodeErrorKind, Decoder, Digest32, Encoder};
use std::collections::BTreeMap;

/// Normative receipt schema tag (§62.6).
pub const RECEIPT_SCHEMA: &str = "forl.receipt.v1";
pub const RUNNER_NEUTRAL_DOMAIN: &str = "forl.runner-neutral-run.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildProfile {
    Dev,
    Release,
    Test,
    Bench,
}

impl BuildProfile {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Release => "release",
            Self::Test => "test",
            Self::Bench => "bench",
        }
    }

    fn parse(s: &str) -> Result<Self, WireError> {
        match s {
            "dev" => Ok(Self::Dev),
            "release" => Ok(Self::Release),
            "test" => Ok(Self::Test),
            "bench" => Ok(Self::Bench),
            other => Err(WireError::Decode(format!("unknown BuildProfile {other:?}"))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostScope {
    OneHost,
    SameIsa,
    CrossIsa,
}

impl HostScope {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OneHost => "OneHost",
            Self::SameIsa => "SameIsa",
            Self::CrossIsa => "CrossIsa",
        }
    }

    fn parse(s: &str) -> Result<Self, WireError> {
        match s {
            "OneHost" => Ok(Self::OneHost),
            "SameIsa" => Ok(Self::SameIsa),
            "CrossIsa" => Ok(Self::CrossIsa),
            other => Err(WireError::Decode(format!("unknown HostScope {other:?}"))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunResult {
    Pass,
    Fail,
}

impl RunResult {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }

    fn parse(s: &str) -> Result<Self, WireError> {
        match s {
            "pass" => Ok(Self::Pass),
            "fail" => Ok(Self::Fail),
            other => Err(WireError::Decode(format!("unknown RunResult {other:?}"))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerificationOrigin {
    CiRun { id: String, sha: String },
    LocalSelfVerified,
    IndependentAuditor { auditor_id: String },
}

/// EDR C12 runner-neutral execution record (§62.6): identical semantics under CI, DSR, or local runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerNeutralRun {
    pub source_commit: String,
    pub job_manifest: Digest32,
    pub dependency_closure: Digest32,
    pub toolchain: Digest32,
    pub host: HostScope,
    pub result: RunResult,
    /// Sorted canonical `(artifact_name -> Digest32)` map.
    pub artifacts: BTreeMap<String, Digest32>,
}

impl RunnerNeutralRun {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.source_commit.len() != 40
            || !self
                .source_commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(WireError::MissingRequired {
                field: "source_commit",
            });
        }
        Ok(())
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(RUNNER_NEUTRAL_DOMAIN.as_bytes());
        enc.field(self.source_commit.as_bytes());
        enc.field(self.job_manifest.as_bytes());
        enc.field(self.dependency_closure.as_bytes());
        enc.field(self.toolchain.as_bytes());
        enc.field(self.host.as_str().as_bytes());
        enc.field(self.result.as_str().as_bytes());
        let mut arts = Encoder::new();
        for (name, digest) in &self.artifacts {
            arts.field(name.as_bytes());
            arts.field(digest.as_bytes());
        }
        enc.field(&arts.into_bytes());
        enc.into_bytes()
    }

    #[must_use]
    pub fn semantic_digest(&self) -> Digest32 {
        Digest32::of(RUNNER_NEUTRAL_DOMAIN, &self.encode())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut d = Decoder::new(RUNNER_NEUTRAL_DOMAIN, bytes);
        if d.text().map_err(|e| WireError::Decode(e.to_string()))? != RUNNER_NEUTRAL_DOMAIN {
            return Err(WireError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let source_commit = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        let job_manifest =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let dependency_closure =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let toolchain =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let host = HostScope::parse(d.text().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let result = RunResult::parse(d.text().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let arts_bytes = d.field().map_err(|e| WireError::Decode(e.to_string()))?;
        let mut ad = Decoder::new(RUNNER_NEUTRAL_DOMAIN, arts_bytes);
        let mut artifacts = BTreeMap::new();
        let mut prev_name: Option<String> = None;
        while !ad.is_empty() {
            let name = ad
                .text()
                .map_err(|e| WireError::Decode(e.to_string()))?
                .to_owned();
            if prev_name.as_deref().is_some_and(|p| name.as_str() <= p) {
                return Err(WireError::Decode(
                    "artifacts map keys must be strictly ascending and unique".into(),
                ));
            }
            let digest =
                Digest32::from_bytes(ad.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
            prev_name = Some(name.clone());
            artifacts.insert(name, digest);
        }
        d.finish().map_err(|e| WireError::Decode(e.to_string()))?;
        let run = Self {
            source_commit,
            job_manifest,
            dependency_closure,
            toolchain,
            host,
            result,
            artifacts,
        };
        run.validate()?;
        Ok(run)
    }
}

/// §62.6 single-home `forl.receipt.v1` reproducibility receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReproducibilityReceipt {
    pub lane: String,
    pub gate_eligible: bool,
    pub target_triple: String,
    pub rustc_version: String,
    pub profile: BuildProfile,
    pub budget: JobBudgetDecl,
    pub stack_lock: Digest32,
    pub catalogue: Digest32,
    pub calendars: Digest32,
    pub battery_or_case: Digest32,
    pub input_root: Digest32,
    pub determinism_class: String,
    pub verified_by: VerificationOrigin,
    pub output: Digest32,
    pub run: RunnerNeutralRun,
}

impl ReproducibilityReceipt {
    pub fn validate(&self) -> Result<(), WireError> {
        self.budget.validate()?;
        self.run.validate()?;
        if self.target_triple.trim().is_empty() {
            return Err(WireError::MissingRequired {
                field: "target_triple",
            });
        }
        if self.rustc_version.trim().is_empty() {
            return Err(WireError::MissingRequired {
                field: "rustc_version",
            });
        }
        if self.lane.trim().is_empty() {
            return Err(WireError::MissingRequired { field: "lane" });
        }
        if self.determinism_class.trim().is_empty() {
            return Err(WireError::MissingRequired {
                field: "determinism_class",
            });
        }
        match &self.verified_by {
            VerificationOrigin::CiRun { id, sha } => {
                if id.trim().is_empty() {
                    return Err(WireError::MissingRequired {
                        field: "verified_by.id",
                    });
                }
                if sha.len() != 40
                    || !sha
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    return Err(WireError::MissingRequired {
                        field: "verified_by.sha",
                    });
                }
            }
            VerificationOrigin::LocalSelfVerified => {}
            VerificationOrigin::IndependentAuditor { auditor_id } => {
                if auditor_id.trim().is_empty() {
                    return Err(WireError::MissingRequired {
                        field: "verified_by.auditor_id",
                    });
                }
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(RECEIPT_SCHEMA.as_bytes());
        enc.field(self.lane.as_bytes());
        enc.field(&[u8::from(self.gate_eligible)]);
        enc.field(self.target_triple.as_bytes());
        enc.field(self.rustc_version.as_bytes());
        enc.field(self.profile.as_str().as_bytes());
        enc.field(&self.budget.encode());
        enc.field(self.stack_lock.as_bytes());
        enc.field(self.catalogue.as_bytes());
        enc.field(self.calendars.as_bytes());
        enc.field(self.battery_or_case.as_bytes());
        enc.field(self.input_root.as_bytes());
        enc.field(self.determinism_class.as_bytes());
        match &self.verified_by {
            VerificationOrigin::CiRun { id, sha } => {
                enc.field(&[0]);
                enc.field(id.as_bytes());
                enc.field(sha.as_bytes());
            }
            VerificationOrigin::LocalSelfVerified => {
                enc.field(&[1]);
            }
            VerificationOrigin::IndependentAuditor { auditor_id } => {
                enc.field(&[2]);
                enc.field(auditor_id.as_bytes());
            }
        }
        enc.field(self.output.as_bytes());
        enc.field(&self.run.encode());
        enc.into_bytes()
    }

    #[must_use]
    pub fn digest(&self) -> Digest32 {
        Digest32::of(RECEIPT_SCHEMA, &self.encode())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut d = Decoder::new(RECEIPT_SCHEMA, bytes);
        if d.text().map_err(|e| WireError::Decode(e.to_string()))? != RECEIPT_SCHEMA {
            return Err(WireError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let lane = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        let gate_eligible = match d
            .fixed::<1>()
            .map_err(|e| WireError::Decode(e.to_string()))?[0]
        {
            0 => false,
            1 => true,
            _ => return Err(WireError::Decode("invalid bool".into())),
        };
        let target_triple = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        let rustc_version = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        let profile = BuildProfile::parse(d.text().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let budget =
            JobBudgetDecl::decode(d.field().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let stack_lock =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let catalogue =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let calendars =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let battery_or_case =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let input_root =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let determinism_class = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        let verified_by = match d
            .fixed::<1>()
            .map_err(|e| WireError::Decode(e.to_string()))?[0]
        {
            0 => {
                let id = d
                    .text()
                    .map_err(|e| WireError::Decode(e.to_string()))?
                    .to_owned();
                let sha = d
                    .text()
                    .map_err(|e| WireError::Decode(e.to_string()))?
                    .to_owned();
                VerificationOrigin::CiRun { id, sha }
            }
            1 => VerificationOrigin::LocalSelfVerified,
            2 => {
                let auditor_id = d
                    .text()
                    .map_err(|e| WireError::Decode(e.to_string()))?
                    .to_owned();
                VerificationOrigin::IndependentAuditor { auditor_id }
            }
            _ => return Err(WireError::Decode("unknown VerificationOrigin tag".into())),
        };
        let output = Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let run =
            RunnerNeutralRun::decode(d.field().map_err(|e| WireError::Decode(e.to_string()))?)?;
        d.finish().map_err(|e| WireError::Decode(e.to_string()))?;
        let rec = Self {
            lane,
            gate_eligible,
            target_triple,
            rustc_version,
            profile,
            budget,
            stack_lock,
            catalogue,
            calendars,
            battery_or_case,
            input_root,
            determinism_class,
            verified_by,
            output,
            run,
        };
        rec.validate()?;
        Ok(rec)
    }
}
