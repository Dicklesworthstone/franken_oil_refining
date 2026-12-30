//! Ed25519 asymmetric signing and public-key-only verification (`BD-083`, `INV-WAR-2`, `INV-WAR-7`).
//!
//! Every signature binds `forl_types::KeyClass::NonDurableDev` canonical bytes INSIDE the signed
//! message so stripping or modifying the key-class tag immediately breaks Ed25519 verification.

use crate::asked::{ArtifactKind, SignParams};
use crate::keys::{
    DevKeyPair, M0_ALGORITHM, compute_key_fingerprint, hex_decode_fixed, hex_encode, key_class_str,
    os_random_bytes, parse_key_class, plain, req_str,
};
use crate::presence::Confirmed;
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use forl_types::{Digest32, Encoder, JsonValue, KeyClass};

/// Public signed artifact produced by `forl-signer` (carries ONLY public key + signature; zero secrets).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedArtifact {
    pub asked: SignParams,
    pub algorithm: String,
    pub key_class: KeyClass,
    pub signer_key_id: String,
    pub signer_public_key: [u8; 32],
    pub signer_fingerprint: Digest32,
    pub nonce: [u8; 32],
    pub signature: [u8; 64],
}

impl SignedArtifact {
    /// Canonical signing bytes: binds `domain`, `KeyClass` canonical encoding (`forl.key-class.v1`),
    /// algorithm, signer public key, and every subject field. Mutating `key_class` breaks verification.
    pub fn canonical_signing_bytes(&self) -> Vec<u8> {
        let asked = &self.asked;
        let mut enc = Encoder::new();
        enc.field(asked.kind.domain().as_bytes());
        enc.field(&self.key_class.encode());
        enc.field(self.algorithm.as_bytes());
        enc.field(asked.artifact_id.as_bytes());
        enc.field(self.signer_key_id.as_bytes());
        enc.field(&self.signer_public_key);
        enc.field(asked.human.as_deref().unwrap_or("").as_bytes());
        enc.field(asked.role.as_bytes());
        enc.field(asked.scope.as_bytes());
        enc.field(asked.class_id.as_deref().unwrap_or("").as_bytes());
        enc.field(asked.subject_digest.as_bytes());
        enc.field(asked.session_cert_id.as_deref().unwrap_or("").as_bytes());
        match &asked.device_public_key {
            Some(pk) => enc.field(pk),
            None => enc.field(&[]),
        }
        enc.field(&self.nonce);
        enc.field(&asked.issued_utc_secs.to_le_bytes());
        enc.field(&asked.expires_utc_secs.to_le_bytes());
        enc.into_bytes()
    }

    /// Canonical BLAKE3 digest of this signed artifact (including signature).
    pub fn artifact_digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(&self.canonical_signing_bytes());
        enc.field(&self.signature);
        Digest32::of(self.asked.kind.domain(), &enc.into_bytes())
    }

    /// Pure public-key-only Ed25519 verification (`verify_strict`; zero secret material), and that this program would have
    /// signed it: whoever has a key of their own can sign anything. It does not say whose key this is.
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
            .map_err(|e| format!("Ed25519 signature verification failed: {e}"))?;
        if self.key_class != KeyClass::NonDurableDev {
            return Err("no key is durable while OPEN-OWN-19 is unruled".into());
        }
        plain("signer_key_id", &self.signer_key_id)?;
        self.asked.clone().check()?;
        if self.asked.kind == ArtifactKind::DevKeyAttestation
            && self.asked.device_public_key != Some(self.signer_public_key)
        {
            return Err("a key attests itself and no other".into());
        }
        Ok(())
    }

    /// `verify_public`, and that `file` says what the artifact is: its domain and digest too, and nothing besides. Who
    /// reads the file does not see the signed bytes.
    pub fn verify_file(&self, file: &str) -> Result<(), String> {
        self.verify_public()?;
        if JsonValue::parse(file).is_ok_and(|read| read == self.to_json_value()) {
            Ok(())
        } else {
            Err("the file says something else than the artifact in it".into())
        }
    }

    pub fn to_json_value(&self) -> JsonValue {
        let asked = &self.asked;
        let text = |text: &str| JsonValue::String(text.to_owned());
        let mut fields = vec![
            ("kind", text(asked.kind.as_str())),
            ("domain", text(asked.kind.domain())),
            ("artifact_id", text(&asked.artifact_id)),
            ("algorithm", text(&self.algorithm)),
            ("key_class", text(key_class_str(self.key_class))),
            ("signer_key_id", text(&self.signer_key_id)),
            (
                "signer_public_key_hex",
                text(&hex_encode(&self.signer_public_key)),
            ),
            (
                "signer_fingerprint",
                text(&self.signer_fingerprint.to_string()),
            ),
            ("role", text(&asked.role)),
            ("scope", text(&asked.scope)),
            ("subject_digest", text(&asked.subject_digest.to_string())),
            ("nonce_hex", text(&hex_encode(&self.nonce))),
            (
                "issued_utc_secs",
                JsonValue::Number(asked.issued_utc_secs.to_string()),
            ),
            (
                "expires_utc_secs",
                JsonValue::Number(asked.expires_utc_secs.to_string()),
            ),
            ("signature_hex", text(&hex_encode(&self.signature))),
            ("artifact_digest", text(&self.artifact_digest().to_string())),
        ];
        if let Some(human) = &asked.human {
            fields.push(("human", text(human)));
        }
        if let Some(class) = &asked.class_id {
            fields.push(("class_id", text(class)));
        }
        if let Some(cert) = &asked.session_cert_id {
            fields.push(("session_cert_id", text(cert)));
        }
        if let Some(device) = &asked.device_public_key {
            fields.push(("device_public_key_hex", text(&hex_encode(device))));
        }
        let named = |(name, value): (&str, JsonValue)| (name.to_owned(), value);
        JsonValue::Object(fields.into_iter().map(named).collect())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let val = JsonValue::parse(text).map_err(|e| format!("invalid artifact JSON: {e}"))?;
        let own = |key: &str| req_str(&val, key).map(str::to_owned);
        let digest = |key: &str| {
            req_str(&val, key)?
                .parse::<Digest32>()
                .map_err(|e| format!("invalid {key}: {e}"))
        };
        let maybe = |key: &str| val.get(key).and_then(JsonValue::as_str);
        Ok(Self {
            asked: SignParams {
                kind: ArtifactKind::parse(req_str(&val, "kind")?)?,
                artifact_id: own("artifact_id")?,
                human: maybe("human").map(str::to_owned),
                role: own("role")?,
                scope: own("scope")?,
                class_id: maybe("class_id").map(str::to_owned),
                subject_digest: digest("subject_digest")?,
                session_cert_id: maybe("session_cert_id").map(str::to_owned),
                device_public_key: maybe("device_public_key_hex")
                    .map(hex_decode_fixed::<32>)
                    .transpose()?,
                issued_utc_secs: req_i64(&val, "issued_utc_secs")?,
                expires_utc_secs: req_i64(&val, "expires_utc_secs")?,
            },
            algorithm: own("algorithm")?,
            key_class: parse_key_class(req_str(&val, "key_class")?)?,
            signer_key_id: own("signer_key_id")?,
            signer_public_key: hex_decode_fixed(req_str(&val, "signer_public_key_hex")?)?,
            signer_fingerprint: digest("signer_fingerprint")?,
            nonce: hex_decode_fixed(req_str(&val, "nonce_hex")?)?,
            signature: hex_decode_fixed(req_str(&val, "signature_hex")?)?,
        })
    }
}

/// Sign what a person confirmed, with the key that was shown to them (always binds `KeyClass::NonDurableDev`).
pub fn sign_dev_artifact(
    signer: &DevKeyPair,
    confirmed: Confirmed,
) -> Result<SignedArtifact, String> {
    if signer.public.key_class != KeyClass::NonDurableDev {
        return Err("M0 forl-signer never signs with Durable keys".into());
    }
    let mut artifact = SignedArtifact {
        asked: confirmed.with_key(&signer.public)?.into_params(),
        algorithm: M0_ALGORITHM.into(),
        key_class: KeyClass::NonDurableDev,
        signer_key_id: signer.public.key_id.clone(),
        signer_public_key: signer.public.public_key_bytes,
        signer_fingerprint: signer.public.fingerprint,
        nonce: os_random_bytes()?,
        signature: [0; 64],
    };
    let msg = artifact.canonical_signing_bytes();
    artifact.signature = signer.signing_key().sign(&msg).to_bytes();
    // What nobody could verify is never handed out.
    artifact.verify_public()?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asked::tests::{KINDS, changes, key, params};
    use crate::presence::tests::confirmed;

    fn signed(kind: ArtifactKind) -> SignedArtifact {
        sign_dev_artifact(&key(), confirmed(params(kind), &key())).expect("signed")
    }

    /// What a program that checks nothing signs with a key of its own.
    fn forged(asked: SignParams, key_class: KeyClass) -> SignedArtifact {
        let own = key();
        let mut artifact = SignedArtifact {
            asked,
            key_class,
            signer_fingerprint: compute_key_fingerprint(key_class, &own.public.public_key_bytes),
            ..signed(ArtifactKind::Ratification)
        };
        let msg = artifact.canonical_signing_bytes();
        artifact.signature = own.signing_key().sign(&msg).to_bytes();
        artifact
    }

    fn read(artifact: &SignedArtifact) -> Result<(), String> {
        let file = artifact.to_json_value().render();
        SignedArtifact::from_json(&file)?.verify_file(&file)
    }

    /// Every field is under the signature, and the file says exactly what was signed.
    #[test]
    fn nothing_signed_can_be_changed() {
        let refused = |file: JsonValue| {
            let file = file.render();
            SignedArtifact::from_json(&file).map_or(true, |read| read.verify_file(&file).is_err())
        };
        for kind in KINDS {
            assert_eq!(ArtifactKind::parse(kind.as_str()), Ok(kind));
            let artifact = signed(kind);
            let file = artifact.to_json_value().render();
            artifact.verify_file(&file).expect("verified");
            assert_eq!(SignedArtifact::from_json(&file).as_ref(), Ok(&artifact));

            let JsonValue::Object(fields) = artifact.to_json_value() else {
                panic!("an artifact is an object");
            };
            for at in 0..fields.len() {
                let mut changed = fields.clone();
                changed[at].1 = match &changed[at].1 {
                    JsonValue::Number(number) => JsonValue::Number(format!("{number}1")),
                    JsonValue::String(text) => {
                        // Another text of the same shape: its last sign becomes another digit.
                        let mut text = text.clone();
                        let last = text.pop().expect("not empty");
                        text.push(if last == '0' { '1' } else { '0' });
                        JsonValue::String(text)
                    }
                    other => panic!("{other:?}"),
                };
                let name = changed[at].0.clone();
                assert!(refused(JsonValue::Object(changed)), "{kind:?}: {name}");
                let mut without = fields.clone();
                without.remove(at);
                let without = JsonValue::Object(without);
                assert!(refused(without), "{kind:?}: without {name}");
            }
            // An empty field is signed with the same bytes as none.
            for (name, value) in [
                ("human", ""),
                ("approved_by", "nobody"),
                ("class_id", ""),
                ("session_cert_id", ""),
                ("device_public_key_hex", ""),
            ] {
                if artifact.to_json_value().get(name).is_none() {
                    let mut more = fields.clone();
                    more.push((name.into(), JsonValue::String(value.into())));
                    assert!(refused(JsonValue::Object(more)), "{kind:?}: and {name}");
                }
            }
        }
    }

    /// The same with the digest worked out again, as a forger would do it: then only the signature stands in the way.
    #[test]
    fn a_changed_artifact_does_not_verify() {
        type Change = fn(&mut SignedArtifact);
        let changes: [(&str, Change); 18] = [
            ("kind", |a| a.asked.kind = ArtifactKind::DelegationGrant),
            ("artifact_id", |a| a.asked.artifact_id.push('x')),
            ("algorithm", |a| a.algorithm = "Ed448".into()),
            ("key_class", |a| a.key_class = KeyClass::Durable),
            ("signer_key_id", |a| a.signer_key_id.push('x')),
            ("signer_public_key", |a| a.signer_public_key = [9; 32]),
            ("signer_fingerprint", |a| {
                a.signer_fingerprint = Digest32::of("test", b"another");
            }),
            ("human", |a| a.asked.human = Some("H-0008".into())),
            ("no human", |a| a.asked.human = None),
            ("role", |a| a.asked.role.push('x')),
            ("scope", |a| a.asked.scope.push('x')),
            ("class_id", |a| a.asked.class_id = None),
            ("subject_digest", |a| {
                a.asked.subject_digest = Digest32::of("test", b"another");
            }),
            ("session_cert_id", |a| a.asked.session_cert_id = None),
            ("device_public_key", |a| {
                a.asked.device_public_key = Some([9; 32]);
            }),
            ("nonce", |a| a.nonce[31] ^= 1),
            ("issued", |a| a.asked.issued_utc_secs -= 1),
            ("expires", |a| a.asked.expires_utc_secs += 1),
        ];
        let artifact = signed(ArtifactKind::A2Token);
        for (field, change) in changes {
            let mut forged = artifact.clone();
            change(&mut forged);
            let says = match field {
                "algorithm" => "unsupported algorithm",
                "key_class" | "signer_public_key" | "signer_fingerprint" => "signer_fingerprint",
                _ => "signature verification failed",
            };
            let error = read(&forged).expect_err(field);
            assert!(error.contains(says), "{field}: {error}");
        }
        for at in [0, 31, 32, 63] {
            let mut forged = artifact.clone();
            forged.signature[at] ^= 1;
            assert!(forged.verify_public().is_err(), "signature byte {at}");
        }
        // A key that signs for itself does not become another key of the same class.
        let mut own = artifact;
        let other =
            DevKeyPair::from_seed_dev([8; 32], "dev-1".into(), "Role".into(), "Site".into());
        own.signer_public_key = other.public.public_key_bytes;
        own.signer_fingerprint = other.public.fingerprint;
        assert!(own.verify_public().is_err());
    }

    /// Who reads an artifact refuses whatever this program would not have signed, also when the signature is good. The
    /// questions are those of BD-083's second reader.
    #[test]
    fn a_good_signature_under_a_bad_artifact_does_not_verify() {
        for (row, (change, may)) in changes().iter().enumerate() {
            for kind in KINDS {
                let mut asked = params(kind);
                change(&mut asked);
                // `changes` puts another device's key in here, and a key attests only itself.
                let own = asked.device_public_key != Some([8; 32]);
                let good = may.contains(&kind) && (own || kind != ArtifactKind::DevKeyAttestation);
                let verdict = read(&forged(asked, KeyClass::NonDurableDev));
                assert_eq!(verdict.is_ok(), good, "row {row}, {kind:?}: {verdict:?}");
            }
        }
        for kind in KINDS {
            let error = read(&forged(params(kind), KeyClass::Durable)).expect_err("durable");
            assert!(error.contains("OPEN-OWN-19"), "{error}");
        }
        let mut nameless = signed(ArtifactKind::Ratification);
        nameless.signer_key_id = "\r".into();
        nameless.signature = {
            let msg = nameless.canonical_signing_bytes();
            key().signing_key().sign(&msg).to_bytes()
        };
        let error = read(&nameless).expect_err("a key id that paints over the screen");
        assert!(error.contains("signer_key_id must be"), "{error}");
    }

    /// Nothing is signed with another key than the one that was shown.
    #[test]
    fn only_the_key_that_was_shown_signs() {
        let asked = || params(ArtifactKind::Ratification);
        let named = |seed: u8, id: &str, role: &str, scope: &str| {
            DevKeyPair::from_seed_dev([seed; 32], id.into(), role.into(), scope.into())
        };
        assert!(sign_dev_artifact(&key(), confirmed(asked(), &key())).is_ok());
        for other in [
            named(8, "dev-1", "Role", "Site"),
            named(7, "dev-2", "Role", "Site"),
            named(7, "dev-1", "Another", "Site"),
            named(7, "dev-1", "Role", "Another"),
        ] {
            let error = sign_dev_artifact(&other, confirmed(asked(), &key())).expect_err("other");
            assert!(error.contains("another key"), "{error}");
        }
        let mut durable = key();
        durable.public.key_class = KeyClass::Durable;
        let error = sign_dev_artifact(&durable, confirmed(asked(), &durable)).expect_err("durable");
        assert!(error.contains("never signs with Durable"), "{error}");
        // An attestation of another key than the one that signs would verify nowhere, so it is not handed out.
        let mut of_another = params(ArtifactKind::DevKeyAttestation);
        of_another.device_public_key = Some([8; 32]);
        of_another.subject_digest = of_another.kind.subject(&[8; 32]);
        let error = sign_dev_artifact(&key(), confirmed(of_another, &key())).expect_err("another");
        assert!(error.contains("attests itself"), "{error}");
    }
}
