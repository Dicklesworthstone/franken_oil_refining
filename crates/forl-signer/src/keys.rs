//! Non-durable M0 Ed25519 development key management (`BD-083`, `OPEN-OWN-19` default).
//!
//! Private key material is generated from OS CSPRNG (`/dev/urandom`) and NEVER logged or printed
//! to stdout/stderr (`INV-STORE-03`). Every M0 key carries `forl_types::KeyClass::NonDurableDev`.

use ed25519_dalek::SigningKey;
use forl_types::{Digest32, Encoder, JsonValue, KeyClass};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

/// Provisional FD-21 candidate algorithm at M0 (dev keys only until `OPEN-OWN-19`).
pub const M0_ALGORITHM: &str = "Ed25519";

/// Schema tag for on-disk non-durable dev key envelopes written on `Z-SIGNER`.
pub const DEV_KEY_ENVELOPE_SCHEMA: &str = "forl.signer.dev-key.v1";

/// Public descriptor of a dev signing key (safe to export, log, and distribute to verifiers).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicKeyRecord {
    pub key_id: String,
    pub algorithm: String,
    pub key_class: KeyClass,
    pub role: String,
    pub scope: String,
    pub public_key_bytes: [u8; 32],
    pub fingerprint: Digest32,
}

impl PublicKeyRecord {
    pub fn to_json_value(&self) -> JsonValue {
        JsonValue::Object(vec![
            ("key_id".into(), JsonValue::String(self.key_id.clone())),
            (
                "algorithm".into(),
                JsonValue::String(self.algorithm.clone()),
            ),
            (
                "key_class".into(),
                JsonValue::String(key_class_str(self.key_class).into()),
            ),
            ("role".into(), JsonValue::String(self.role.clone())),
            ("scope".into(), JsonValue::String(self.scope.clone())),
            (
                "public_key_hex".into(),
                JsonValue::String(hex_encode(&self.public_key_bytes)),
            ),
            (
                "fingerprint".into(),
                JsonValue::String(self.fingerprint.to_string()),
            ),
        ])
    }
}

/// Complete non-durable dev keypair held exclusively on `Z-SIGNER`.
pub struct DevKeyPair {
    pub public: PublicKeyRecord,
    signing: SigningKey,
}

impl DevKeyPair {
    /// Generate a fresh non-durable Ed25519 dev keypair from OS CSPRNG (`/dev/urandom`).
    pub fn generate_dev(key_id: String, role: String, scope: String) -> Result<Self, String> {
        let id = key_id.trim();
        let r = role.trim();
        let s = scope.trim();
        if id.is_empty() || id != key_id || r.is_empty() || s.is_empty() {
            return Err(
                "key_id, role, and scope must be non-empty (key_id cannot have outer whitespace)"
                    .into(),
            );
        }
        let seed = os_random_bytes::<32>()?;
        Ok(Self::from_seed_dev(seed, key_id, role, scope))
    }

    /// Construct a non-durable dev keypair from a 32-byte seed (always `KeyClass::NonDurableDev`).
    pub fn from_seed_dev(seed: [u8; 32], key_id: String, role: String, scope: String) -> Self {
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        let pk_bytes = verifying.to_bytes();
        let fingerprint = compute_key_fingerprint(KeyClass::NonDurableDev, &pk_bytes);
        let public = PublicKeyRecord {
            key_id,
            algorithm: M0_ALGORITHM.into(),
            key_class: KeyClass::NonDurableDev,
            role,
            scope,
            public_key_bytes: pk_bytes,
            fingerprint,
        };
        Self { public, signing }
    }

    pub fn signing_key(&self) -> &SigningKey {
        &self.signing
    }

    /// Write the private key envelope to `path` with owner-only `0o600` permissions on Unix.
    /// Callers MUST invoke this ONLY after interactive presence succeeded.
    pub fn write_private_envelope(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create key parent dir: {e}"))?;
        }
        let doc = JsonValue::Object(vec![
            (
                "schema".into(),
                JsonValue::String(DEV_KEY_ENVELOPE_SCHEMA.into()),
            ),
            (
                "key_id".into(),
                JsonValue::String(self.public.key_id.clone()),
            ),
            (
                "algorithm".into(),
                JsonValue::String(self.public.algorithm.clone()),
            ),
            (
                "key_class".into(),
                JsonValue::String(key_class_str(self.public.key_class).into()),
            ),
            ("role".into(), JsonValue::String(self.public.role.clone())),
            ("scope".into(), JsonValue::String(self.public.scope.clone())),
            (
                "public_key_hex".into(),
                JsonValue::String(hex_encode(&self.public.public_key_bytes)),
            ),
            (
                "fingerprint".into(),
                JsonValue::String(self.public.fingerprint.to_string()),
            ),
            (
                "secret_seed_hex".into(),
                JsonValue::String(hex_encode(&self.signing.to_bytes())),
            ),
        ]);
        let mut opts = OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts
            .open(path)
            .map_err(|e| format!("failed to open key path {}: {e}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))
                .map_err(|e| format!("failed to tighten key file permissions: {e}"))?;
        }
        f.write_all(doc.render().as_bytes())
            .and_then(|()| f.write_all(b"\n"))
            .map_err(|e| format!("failed to write key file {}: {e}", path.display()))
    }

    /// Load a non-durable dev keypair from an existing `forl.signer.dev-key.v1` file.
    /// Refuses any key envelope whose `key_class` is not `NonDurableDev`.
    pub fn read_private_envelope(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("failed to read key file {}: {e}", path.display()))?;
        let val = JsonValue::parse(&raw)
            .map_err(|e| format!("invalid key JSON {}: {e}", path.display()))?;
        let schema = req_str(&val, "schema")?;
        if schema != DEV_KEY_ENVELOPE_SCHEMA {
            return Err(format!("unexpected key schema `{schema}`"));
        }
        let kc = parse_key_class(req_str(&val, "key_class")?)?;
        if kc != KeyClass::NonDurableDev {
            return Err("M0 forl-signer only loads KeyClass::NonDurableDev keys".into());
        }
        let algo = req_str(&val, "algorithm")?;
        if algo != M0_ALGORITHM {
            return Err(format!("unsupported algorithm `{algo}`; expected Ed25519"));
        }
        let key_id = req_str(&val, "key_id")?.to_owned();
        let role = req_str(&val, "role")?.to_owned();
        let scope = req_str(&val, "scope")?.to_owned();
        let seed_bytes = hex_decode_fixed::<32>(req_str(&val, "secret_seed_hex")?)?;
        let kp = Self::from_seed_dev(seed_bytes, key_id, role, scope);
        let expected_pub = hex_decode_fixed::<32>(req_str(&val, "public_key_hex")?)?;
        if kp.public.public_key_bytes != expected_pub {
            return Err("public_key_hex does not match secret_seed_hex".into());
        }
        Ok(kp)
    }
}

/// Compute canonical public-key fingerprint binding `KeyClass` canonical bytes + public key.
pub fn compute_key_fingerprint(key_class: KeyClass, public_key: &[u8; 32]) -> Digest32 {
    let mut enc = Encoder::new();
    enc.field(b"forl.signer.pubkey.v1");
    enc.field(&key_class.encode());
    enc.field(M0_ALGORITHM.as_bytes());
    enc.field(public_key);
    Digest32::of("forl.signer.pubkey.v1", &enc.into_bytes())
}

/// Read `N` cryptographically strong random bytes from OS kernel CSPRNG (`/dev/urandom`).
pub fn os_random_bytes<const N: usize>() -> Result<[u8; N], String> {
    let mut buf = [0u8; N];
    let mut f =
        File::open("/dev/urandom").map_err(|e| format!("failed to open /dev/urandom: {e}"))?;
    f.read_exact(&mut buf)
        .map_err(|e| format!("failed to read {N} bytes from /dev/urandom: {e}"))?;
    Ok(buf)
}

pub fn key_class_str(kc: KeyClass) -> &'static str {
    match kc {
        KeyClass::NonDurableDev => "NonDurableDev",
        KeyClass::Durable => "Durable",
    }
}

pub fn parse_key_class(s: &str) -> Result<KeyClass, String> {
    match s {
        "NonDurableDev" => Ok(KeyClass::NonDurableDev),
        "Durable" => Ok(KeyClass::Durable),
        other => Err(format!("unknown KeyClass `{other}`")),
    }
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("hex string must have even length".into());
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for &[hi_b, lo_b] in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(hi_b)?;
        let lo = hex_nibble(lo_b)?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

pub fn hex_decode_fixed<const N: usize>(s: &str) -> Result<[u8; N], String> {
    let v = hex_decode(s)?;
    v.try_into()
        .map_err(|v: Vec<u8>| format!("expected {N} bytes, got {}", v.len()))
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("invalid hex byte 0x{b:02x}")),
    }
}

pub fn req_str<'a>(obj: &'a JsonValue, key: &str) -> Result<&'a str, String> {
    obj.get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| format!("missing or non-string JSON field `{key}`"))
}
