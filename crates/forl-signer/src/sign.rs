//! Ed25519 asymmetric signing and public-key-only verification (`BD-083`, `INV-WAR-2`, `INV-WAR-7`).
//!
//! Every signature binds `forl_types::KeyClass::NonDurableDev` canonical bytes INSIDE the signed
//! message so stripping or modifying the key-class tag immediately breaks Ed25519 verification.

use crate::keys::{
    DevKeyPair, M0_ALGORITHM, compute_key_fingerprint, hex_decode_fixed, hex_encode, key_class_str,
    os_random_bytes, parse_key_class, req_str,
};
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use forl_types::{Digest32, Encoder, JsonValue, KeyClass};

/// Maximum dev `ApproverSessionCert` lifetime (§44.2: <= 12 hours).
pub const MAX_SESSION_CERT_TTL_SECS: i64 = 12 * 3600;

/// Maximum dev `HumanAuthorityToken` lifetime (§44.3: <= 15 minutes).
pub const MAX_A2_TOKEN_TTL_SECS: i64 = 15 * 60;

/// Signed artifact kinds minted on `Z-SIGNER` at M0 (dev test vectors only).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArtifactKind {
    DevKeyAttestation,
    SessionCert,
    A2Token,
    DelegationGrant,
    Ratification,
}

impl ArtifactKind {
    pub const fn domain(self) -> &'static str {
        match self {
            Self::DevKeyAttestation => "forl.signer.dev-key-attestation.v1",
            Self::SessionCert => "forl.signer.session-cert.v1",
            Self::A2Token => "forl.signer.a2-token.v1",
            Self::DelegationGrant => "forl.signer.delegation-grant.v1",
            Self::Ratification => "forl.signer.ratification.v1",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DevKeyAttestation => "dev_key_attestation",
            Self::SessionCert => "session_cert",
            Self::A2Token => "a2_token",
            Self::DelegationGrant => "delegation_grant",
            Self::Ratification => "ratification",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "dev_key_attestation" => Ok(Self::DevKeyAttestation),
            "session_cert" => Ok(Self::SessionCert),
            "a2_token" => Ok(Self::A2Token),
            "delegation_grant" => Ok(Self::DelegationGrant),
            "ratification" => Ok(Self::Ratification),
            other => Err(format!("unknown signed artifact kind `{other}`")),
        }
    }
}

/// Public signed artifact produced by `forl-signer` (carries ONLY public key + signature; zero secrets).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedArtifact {
    pub kind: ArtifactKind,
    pub artifact_id: String,
    pub algorithm: String,
    pub key_class: KeyClass,
    pub signer_key_id: String,
    pub signer_public_key: [u8; 32],
    pub signer_fingerprint: Digest32,
    pub role: String,
    pub scope: String,
    pub class_id: Option<String>,
    pub subject_digest: Digest32,
    pub session_cert_id: Option<String>,
    pub device_public_key: Option<[u8; 32]>,
    pub nonce: [u8; 32],
    pub issued_utc_secs: i64,
    pub expires_utc_secs: i64,
    pub signature: [u8; 64],
}

impl SignedArtifact {
    /// Canonical signing bytes: binds `domain`, `KeyClass` canonical encoding (`forl.key-class.v1`),
    /// algorithm, signer public key, and every subject field. Mutating `key_class` breaks verification.
    pub fn canonical_signing_bytes(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(self.kind.domain().as_bytes());
        enc.field(&self.key_class.encode());
        enc.field(self.algorithm.as_bytes());
        enc.field(self.artifact_id.as_bytes());
        enc.field(self.signer_key_id.as_bytes());
        enc.field(&self.signer_public_key);
        enc.field(self.role.as_bytes());
        enc.field(self.scope.as_bytes());
        enc.field(self.class_id.as_deref().unwrap_or("").as_bytes());
        enc.field(self.subject_digest.as_bytes());
        enc.field(self.session_cert_id.as_deref().unwrap_or("").as_bytes());
        match &self.device_public_key {
            Some(pk) => enc.field(pk),
            None => enc.field(&[]),
        }
        enc.field(&self.nonce);
        enc.field(&self.issued_utc_secs.to_le_bytes());
        enc.field(&self.expires_utc_secs.to_le_bytes());
        enc.into_bytes()
    }

    /// Canonical BLAKE3 digest of this signed artifact (including signature).
    pub fn artifact_digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(&self.canonical_signing_bytes());
        enc.field(&self.signature);
        Digest32::of(self.kind.domain(), &enc.into_bytes())
    }

    /// Pure public-key-only Ed25519 verification (`verify_strict`; zero secret material).
    pub fn verify_public(&self) -> Result<(), String> {
        if self.algorithm != M0_ALGORITHM {
            return Err(format!("unsupported algorithm `{}`", self.algorithm));
        }
        let expected_fp = compute_key_fingerprint(self.key_class, &self.signer_public_key);
        if expected_fp != self.signer_fingerprint {
            return Err("signer_fingerprint disagrees with (key_class, signer_public_key)".into());
        }
        let vk = VerifyingKey::from_bytes(&self.signer_public_key)
            .map_err(|e| format!("invalid Ed25519 verifying key: {e}"))?;
        let sig = Signature::from_bytes(&self.signature);
        let msg = self.canonical_signing_bytes();
        vk.verify_strict(&msg, &sig)
            .map_err(|e| format!("Ed25519 signature verification failed: {e}"))
    }

    pub fn to_json_value(&self) -> JsonValue {
        let mut fields = vec![
            ("kind".into(), JsonValue::String(self.kind.as_str().into())),
            (
                "domain".into(),
                JsonValue::String(self.kind.domain().into()),
            ),
            (
                "artifact_id".into(),
                JsonValue::String(self.artifact_id.clone()),
            ),
            (
                "algorithm".into(),
                JsonValue::String(self.algorithm.clone()),
            ),
            (
                "key_class".into(),
                JsonValue::String(key_class_str(self.key_class).into()),
            ),
            (
                "signer_key_id".into(),
                JsonValue::String(self.signer_key_id.clone()),
            ),
            (
                "signer_public_key_hex".into(),
                JsonValue::String(hex_encode(&self.signer_public_key)),
            ),
            (
                "signer_fingerprint".into(),
                JsonValue::String(self.signer_fingerprint.to_string()),
            ),
            ("role".into(), JsonValue::String(self.role.clone())),
            ("scope".into(), JsonValue::String(self.scope.clone())),
            (
                "subject_digest".into(),
                JsonValue::String(self.subject_digest.to_string()),
            ),
            (
                "nonce_hex".into(),
                JsonValue::String(hex_encode(&self.nonce)),
            ),
            (
                "issued_utc_secs".into(),
                JsonValue::Number(self.issued_utc_secs.to_string()),
            ),
            (
                "expires_utc_secs".into(),
                JsonValue::Number(self.expires_utc_secs.to_string()),
            ),
            (
                "signature_hex".into(),
                JsonValue::String(hex_encode(&self.signature)),
            ),
            (
                "artifact_digest".into(),
                JsonValue::String(self.artifact_digest().to_string()),
            ),
        ];
        if let Some(c) = &self.class_id {
            fields.push(("class_id".into(), JsonValue::String(c.clone())));
        }
        if let Some(sc) = &self.session_cert_id {
            fields.push(("session_cert_id".into(), JsonValue::String(sc.clone())));
        }
        if let Some(dpk) = &self.device_public_key {
            fields.push((
                "device_public_key_hex".into(),
                JsonValue::String(hex_encode(dpk)),
            ));
        }
        JsonValue::Object(fields)
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let val = JsonValue::parse(text).map_err(|e| format!("invalid artifact JSON: {e}"))?;
        let kind = ArtifactKind::parse(req_str(&val, "kind")?)?;
        let artifact_id = req_str(&val, "artifact_id")?.to_owned();
        let algorithm = req_str(&val, "algorithm")?.to_owned();
        let key_class = parse_key_class(req_str(&val, "key_class")?)?;
        let signer_key_id = req_str(&val, "signer_key_id")?.to_owned();
        let signer_public_key = hex_decode_fixed::<32>(req_str(&val, "signer_public_key_hex")?)?;
        let signer_fingerprint = req_str(&val, "signer_fingerprint")?
            .parse::<Digest32>()
            .map_err(|e| format!("invalid signer_fingerprint: {e}"))?;
        let role = req_str(&val, "role")?.to_owned();
        let scope = req_str(&val, "scope")?.to_owned();
        let class_id = val
            .get("class_id")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let subject_digest = req_str(&val, "subject_digest")?
            .parse::<Digest32>()
            .map_err(|e| format!("invalid subject_digest: {e}"))?;
        let session_cert_id = val
            .get("session_cert_id")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let device_public_key = match val.get("device_public_key_hex").and_then(JsonValue::as_str) {
            Some(h) => Some(hex_decode_fixed::<32>(h)?),
            None => None,
        };
        let nonce = hex_decode_fixed::<32>(req_str(&val, "nonce_hex")?)?;
        let issued_utc_secs = req_i64(&val, "issued_utc_secs")?;
        let expires_utc_secs = req_i64(&val, "expires_utc_secs")?;
        let signature = hex_decode_fixed::<64>(req_str(&val, "signature_hex")?)?;
        Ok(Self {
            kind,
            artifact_id,
            algorithm,
            key_class,
            signer_key_id,
            signer_public_key,
            signer_fingerprint,
            role,
            scope,
            class_id,
            subject_digest,
            session_cert_id,
            device_public_key,
            nonce,
            issued_utc_secs,
            expires_utc_secs,
            signature,
        })
    }
}

/// Parameters for minting a non-durable M0 Ed25519 signed artifact.
pub struct SignParams {
    pub kind: ArtifactKind,
    pub artifact_id: String,
    pub role: String,
    pub scope: String,
    pub class_id: Option<String>,
    pub subject_digest: Digest32,
    pub session_cert_id: Option<String>,
    pub device_public_key: Option<[u8; 32]>,
    pub issued_utc_secs: i64,
    pub expires_utc_secs: i64,
}

/// Sign an artifact with a non-durable dev keypair (always binds `KeyClass::NonDurableDev`).
pub fn sign_dev_artifact(
    signer: &DevKeyPair,
    params: SignParams,
) -> Result<SignedArtifact, String> {
    if signer.public.key_class != KeyClass::NonDurableDev {
        return Err("M0 forl-signer never signs with Durable keys".into());
    }
    let id = params.artifact_id.trim();
    if id.is_empty() || id != params.artifact_id {
        return Err("artifact_id must be non-empty without outer whitespace".into());
    }
    if params.role.trim().is_empty() || params.scope.trim().is_empty() {
        return Err("role and scope must be non-empty".into());
    }
    let ttl = params
        .expires_utc_secs
        .checked_sub(params.issued_utc_secs)
        .ok_or_else(|| "timestamp overflow computing TTL".to_string())?;
    if ttl <= 0 {
        return Err("expires_utc_secs must be strictly greater than issued_utc_secs".into());
    }
    if params.kind == ArtifactKind::SessionCert {
        if ttl > MAX_SESSION_CERT_TTL_SECS {
            return Err(format!(
                "ApproverSessionCert TTL {ttl}s exceeds 12h cap ({MAX_SESSION_CERT_TTL_SECS}s)"
            ));
        }
        if params.device_public_key.is_none() {
            return Err("ApproverSessionCert requires device_public_key".into());
        }
    }
    if params.kind == ArtifactKind::A2Token {
        if ttl > MAX_A2_TOKEN_TTL_SECS {
            return Err(format!(
                "A2 HumanAuthorityToken TTL {ttl}s exceeds 15m cap ({MAX_A2_TOKEN_TTL_SECS}s)"
            ));
        }
        if params
            .session_cert_id
            .as_deref()
            .is_none_or(|s| s.trim().is_empty() || s != s.trim())
        {
            return Err("A2 token requires canonical non-empty session_cert_id".into());
        }
        if params
            .class_id
            .as_deref()
            .is_none_or(|s| s.trim().is_empty() || s != s.trim())
        {
            return Err("A2 token requires canonical non-empty class_id".into());
        }
    }
    let mut nonce = os_random_bytes::<32>()?;
    if nonce == [0u8; 32] {
        nonce[0] = 1;
    }

    let mut artifact = SignedArtifact {
        kind: params.kind,
        artifact_id: params.artifact_id,
        algorithm: M0_ALGORITHM.into(),
        key_class: KeyClass::NonDurableDev,
        signer_key_id: signer.public.key_id.clone(),
        signer_public_key: signer.public.public_key_bytes,
        signer_fingerprint: signer.public.fingerprint,
        role: params.role,
        scope: params.scope,
        class_id: params.class_id,
        subject_digest: params.subject_digest,
        session_cert_id: params.session_cert_id,
        device_public_key: params.device_public_key,
        nonce,
        issued_utc_secs: params.issued_utc_secs,
        expires_utc_secs: params.expires_utc_secs,
        signature: [0u8; 64],
    };
    let msg = artifact.canonical_signing_bytes();
    let sig = signer.signing_key().sign(&msg);
    artifact.signature = sig.to_bytes();
    Ok(artifact)
}

fn req_i64(val: &JsonValue, key: &str) -> Result<i64, String> {
    match val.get(key) {
        Some(JsonValue::Number(n)) => n
            .parse::<i64>()
            .map_err(|e| format!("invalid integer `{key}`: {e}")),
        _ => Err(format!("missing or non-number JSON field `{key}`")),
    }
}
