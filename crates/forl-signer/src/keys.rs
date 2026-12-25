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
        plain("key_id", &key_id)?;
        plain("role", &role)?;
        plain("scope", &scope)?;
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

    /// Write the private key envelope to `path`, a file that must not exist yet: a second key at the same place would
    /// destroy the first. On Unix only its owner may read it, from the moment it exists.
    /// Callers MUST invoke this ONLY after interactive presence succeeded.
    pub fn write_private_envelope(&self, path: &Path) -> Result<(), String> {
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
        write_new_file(path, &doc, 0o600)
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
        // Whoever confirms a signature is shown them.
        plain("key_id", &key_id)?;
        plain("role", &role)?;
        plain("scope", &scope)?;
        let seed_bytes = hex_decode_fixed::<32>(req_str(&val, "secret_seed_hex")?)?;
        let kp = Self::from_seed_dev(seed_bytes, key_id, role, scope);
        let expected_pub = hex_decode_fixed::<32>(req_str(&val, "public_key_hex")?)?;
        if kp.public.public_key_bytes != expected_pub {
            return Err("public_key_hex does not match secret_seed_hex".into());
        }
        if kp.public.fingerprint.to_string() != req_str(&val, "fingerprint")? {
            return Err("fingerprint does not match the key".into());
        }
        Ok(kp)
    }
}

/// Write `doc` to a file that is not there yet. Nothing that this program writes ever replaces something: it might be a key.
/// `mode` holds on Unix, from the moment the file exists.
pub fn write_new_file(path: &Path, doc: &JsonValue, mode: u32) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create the folder of {}: {e}", path.display()))?;
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, mode);
    #[cfg(not(unix))]
    let _ = mode;
    let mut f = opts
        .open(path)
        .map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    f.write_all(format!("{}\n", doc.render()).as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|e| {
            // `create_new` has just made this file, so it holds a part of ours and nothing else. Half a key is no key.
            let left = match fs::remove_file(path) {
                Ok(()) => "",
                Err(_) => ", and a part of it is still there",
            };
            format!("failed to write {}: {e}{left}", path.display())
        })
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

/// An id, a role or a scope: 1 to 128 printable ASCII signs without outer spaces. Such a text cannot paint over what a person
/// reads before confirming, does not push it off the screen, and looks like no other text.
pub fn plain(what: &str, text: &str) -> Result<(), String> {
    let printable = text.bytes().all(|byte| matches!(byte, b' '..=b'~'));
    if printable && text == text.trim() && matches!(text.len(), 1..=128) {
        return Ok(());
    }
    Err(format!(
        "{what} must be 1 to 128 printable ASCII signs without outer spaces, not \"{}\"",
        text.escape_default()
    ))
}

pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Lower-case digits only: one value has one spelling.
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
        _ => Err(format!("invalid hex byte 0x{b:02x}")),
    }
}

pub fn req_str<'a>(obj: &'a JsonValue, key: &str) -> Result<&'a str, String> {
    obj.get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| format!("missing or non-string JSON field `{key}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str) -> std::path::PathBuf {
        let name = format!("forl-signer-keys-{}-{tag}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    fn pair(seed: u8) -> DevKeyPair {
        DevKeyPair::from_seed_dev([seed; 32], "dev-1".into(), "Role".into(), "Site".into())
    }

    #[test]
    fn a_key_needs_an_id_a_role_and_a_scope() {
        let make = |id: &str, role: &str, scope: &str| {
            DevKeyPair::generate_dev(id.into(), role.into(), scope.into())
        };
        let key = make("dev-1", "Role", "Site").expect("a key");
        assert_eq!(key.public.key_class, KeyClass::NonDurableDev);
        let again = make("dev-1", "Role", "Site").expect("a key");
        assert_ne!(key.signing.to_bytes(), again.signing.to_bytes());
        for (id, role, scope) in [
            ("", "Role", "Site"),
            (" ", "Role", "Site"),
            (" dev-1", "Role", "Site"),
            ("dev-1", " ", "Site"),
            ("dev-1", "Role", ""),
        ] {
            assert!(make(id, role, scope).is_err(), "{id:?} {role:?} {scope:?}");
        }
    }

    #[test]
    fn a_plain_text_shows_as_what_it_is() {
        for good in ["a", "OpsManager", "SITE-000412", "Vp Operations~!"] {
            assert_eq!(plain("role", good), Ok(()));
        }
        assert_eq!(plain("role", &"x".repeat(128)), Ok(()));
        let long = "x".repeat(129);
        for bad in [
            "",
            " a",
            "a ",
            // Back to the start of the line, wipe the line, delete.
            "a\rb",
            "\u{1b}[2K",
            "a\u{7f}",
            // A Cyrillic letter that looks like a Latin one, and a text that runs backwards.
            "\u{41e}ps",
            "a\u{202e}b",
            &long,
        ] {
            let error = plain("role", bad).expect_err(bad);
            assert!(error.starts_with("role must be 1 to 128"), "{error}");
            assert!(error.bytes().all(|byte| matches!(byte, b' '..=b'~')));
        }
    }

    /// Only its owner may read the file, and nothing that is there already is written over.
    #[test]
    fn a_key_file_is_private_and_never_replaced() {
        let folder = folder("private");
        let path = folder.join("new/deep/dev.key.json");
        pair(1).write_private_envelope(&path).expect("written");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).expect("the file").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let first = fs::read(&path).expect("the file");
        let error = pair(2)
            .write_private_envelope(&path)
            .expect_err("a second key");
        assert!(error.contains("failed to create"), "{error}");
        assert_eq!(fs::read(&path).expect("the file"), first);
        let read = DevKeyPair::read_private_envelope(&path).expect("the key");
        assert_eq!(read.public, pair(1).public);
        assert_eq!(read.signing.to_bytes(), [1; 32]);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_key_file_that_contradicts_itself_is_refused() {
        let folder = folder("altered");
        let path = folder.join("dev.key.json");
        pair(1).write_private_envelope(&path).expect("written");
        let whole = fs::read_to_string(&path).expect("the file");
        let hex = |key: &DevKeyPair| hex_encode(&key.public.public_key_bytes);
        for (old, new, says) in [
            (
                DEV_KEY_ENVELOPE_SCHEMA.into(),
                "forl.signer.dev-key.v2".into(),
                "schema",
            ),
            (
                "\"NonDurableDev\"".into(),
                "\"Durable\"".into(),
                "NonDurableDev",
            ),
            (
                "\"NonDurableDev\"".into(),
                "\"Dev\"".into(),
                "unknown KeyClass",
            ),
            ("\"Ed25519\"".into(), "\"Ed448\"".into(), "algorithm"),
            (hex(&pair(1)), hex(&pair(2)), "public_key_hex"),
            (hex_encode(&[1; 32]), hex_encode(&[2; 32]), "public_key_hex"),
            (
                hex_encode(&[1; 32]),
                hex_encode(&[1; 31]),
                "expected 32 bytes",
            ),
            (
                pair(1).public.fingerprint.to_string(),
                pair(2).public.fingerprint.to_string(),
                "fingerprint",
            ),
            ("\"scope\"".to_owned(), "\"site\"".to_owned(), "scope"),
            ("\"dev-1\"".into(), "\"\"".into(), "key_id must be"),
            ("\"Role\"".into(), "\"Role \"".into(), "role must be"),
            ("\"Site\"".into(), "\"S\\u001b\"".into(), "scope must be"),
        ] {
            let (old, new): (String, String) = (old, new);
            let altered = whole.replace(&old, &new);
            assert_ne!(altered, whole, "{old}");
            fs::write(&path, altered).expect("written");
            let error = DevKeyPair::read_private_envelope(&path)
                .err()
                .expect("refused");
            assert!(error.contains(says), "{new}: {error}");
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn hex_has_one_spelling() {
        assert_eq!(hex_encode(&[0, 9, 10, 0xaf, 0xff]), "00090aafff");
        assert_eq!(hex_decode("00090aafff"), Ok(vec![0, 9, 10, 0xaf, 0xff]));
        for bad in ["0", "00090aaff", "0A", "0g", "0/", "0:", "0`"] {
            assert!(hex_decode(bad).is_err(), "{bad}");
        }
    }
}
