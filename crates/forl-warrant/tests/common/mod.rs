//! The shipped registries as the checker loads them (no test keeps a table of its own), and what every request needs.

use forl_registry::Milestone;
use forl_types::{Digest32, SeatScope, UtcInstant};
use forl_warrant::{
    ApproverSessionCert, AuthorityRoot, AutonomyLevel, CoveredChangeKind, CumulativeState,
    DelegationGrant, DeploymentOption, EffectIntent, HumanAuthorityToken, KillState, MocScreen,
    PublicKeyVerifier, SiteRecord, SiteRegister, StopWorkState, VerifiedEffect,
    WarrantCheckReceipt, WarrantRefusal, WarrantRegistry,
};

/// From M1 on the checker wants to know every probe (BD-158.2). Here there is none.
pub fn shipped(option: DeploymentOption, phase: Milestone) -> WarrantRegistry {
    let registry = without_probes(option, phase);
    #[cfg(feature = "full")]
    if Milestone::M1.reached(phase) {
        return registry.with_probes(forl_warrant::ProbeRegister::default());
    }
    registry
}

pub fn without_probes(option: DeploymentOption, phase: Milestone) -> WarrantRegistry {
    WarrantRegistry::load_from_toml(
        include_bytes!("../../../../registries/decision_classes.toml"),
        include_bytes!("../../../../registries/human_acts.toml"),
        option,
        phase,
        false,
    )
    .expect("the shipped registries load and satisfy INV-WAR-12")
}

/// A site with one record of each kind, named after its trigger, on a covered process; a variable that may lie between 900 and 1,000; and
/// one class that drafts.
pub fn register(rev: Digest32) -> SiteRegister {
    use CoveredChangeKind as Kind;
    let kinds = [
        Kind::IowChange,
        Kind::SolChange,
        Kind::RatifiedPolicyLogicChange,
        Kind::EnvelopeChange,
        Kind::ProcessChemistry,
        Kind::Procedure,
        Kind::ControlSoftware,
        Kind::Staffing,
    ];
    let record = |change: Kind| {
        let row = SiteRecord {
            change,
            covered_process: true,
            content: Digest32::of("forl.test.register", b"in force"),
        };
        (change.trigger_id().to_string(), row)
    };
    SiteRegister {
        rev,
        records: kinds.map(record).into(),
        windows: [("REACTOR-INLET".to_string(), (900, 1_000))].into(),
        levels: [("DC-OPS".to_string(), AutonomyLevel::A2)].into(),
    }
}

/// What the register says about an effect that changes none of that.
pub fn unchanged(rev: Digest32) -> MocScreen {
    MocScreen::of(&[], &register(rev))
}

/// A shift's certificate for one device, one hour old and valid for seven more.
pub fn session_cert(
    id: &str,
    scope: SeatScope,
    device_key: Digest32,
    now: UtcInstant,
) -> ApproverSessionCert {
    ApproverSessionCert {
        id: id.into(),
        role: "OpsManager".into(),
        scope,
        device_key,
        issued_utc: UtcInstant(now.0 - 3_600_000_000_000),
        expires_utc: UtcInstant(now.0 + 7 * 3_600_000_000_000),
        root_sig: vec![1],
    }
}

/// Takes every signature that is there at all, for the tests of the other steps. `bd_081` tests the signatures.
pub struct AnySignature;

impl PublicKeyVerifier for AnySignature {
    fn verify_session_cert(&self, cert: &ApproverSessionCert) -> bool {
        !cert.root_sig.is_empty()
    }

    fn verify_token(&self, _: &ApproverSessionCert, token: &HumanAuthorityToken) -> bool {
        !token.sig.is_empty()
    }

    fn verify_grant(&self, grant: &DelegationGrant) -> bool {
        !grant.sig.is_empty()
    }
}

/// `forl_warrant::check` with that verifier.
#[allow(
    clippy::too_many_arguments,
    reason = "the arguments of the function under test"
)]
pub fn check(
    intent: &EffectIntent,
    effect: &VerifiedEffect<UtcInstant>,
    root: AuthorityRoot<'_>,
    cumulative: &CumulativeState,
    now: UtcInstant,
    reg: &WarrantRegistry,
    kill: &KillState,
    stop: &StopWorkState,
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    forl_warrant::check(
        intent,
        effect,
        root,
        cumulative,
        now,
        reg,
        kill,
        stop,
        &AnySignature,
    )
}
