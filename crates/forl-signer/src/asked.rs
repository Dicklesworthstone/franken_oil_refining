//! What may be signed at M0, and how a person is shown it (`BD-083`).
//!
//! What is asked for becomes a signature in three steps, and each takes what only the one before it makes:
//! `SignParams::check` gives an `Asked`, a person at the terminal turns that into a `Confirmed`, and
//! `sign::sign_dev_artifact` signs it. Whoever reads an artifact holds it to the same check.

use crate::keys::{PublicKeyRecord, compute_key_fingerprint, hex_encode, key_class_str, plain};
use forl_types::{Digest32, KeyClass};

/// Maximum dev `ApproverSessionCert` lifetime (§44.2: <= 12 hours).
pub const MAX_SESSION_CERT_TTL_SECS: i64 = 12 * 3600;

/// Maximum dev `HumanAuthorityToken` lifetime (§44.3: <= 15 minutes).
pub const MAX_A2_TOKEN_TTL_SECS: i64 = 15 * 60;

/// Maximum dev `DelegationGrant` lifetime (§44.3: <= 90 days).
pub const MAX_GRANT_TTL_SECS: i64 = 90 * 24 * 3600;

/// The last second of the year 9999. No artifact names a later one, so each time can be shown as a date.
const LAST_SECOND: i64 = 253_402_300_799;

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

    /// How long one of this kind may last at most, where the plan says so.
    const fn longest(self) -> Option<i64> {
        match self {
            Self::SessionCert => Some(MAX_SESSION_CERT_TTL_SECS),
            Self::A2Token => Some(MAX_A2_TOKEN_TTL_SECS),
            Self::DelegationGrant => Some(MAX_GRANT_TTL_SECS),
            Self::DevKeyAttestation | Self::Ratification => None,
        }
    }

    /// Whether one of this kind names a decision class, a session certificate and a device's key. The kind that names a
    /// certificate, the A2 token, names its human too.
    const fn names(self) -> [bool; 3] {
        match self {
            Self::DevKeyAttestation | Self::SessionCert => [false, false, true],
            Self::A2Token => [true, true, false],
            Self::DelegationGrant => [true, false, false],
            Self::Ratification => [false, false, false],
        }
    }

    /// The subject of an attestation or a session certificate: the key that it names.
    pub fn subject(self, device: &[u8; 32]) -> Digest32 {
        match self {
            Self::DevKeyAttestation => compute_key_fingerprint(KeyClass::NonDurableDev, device),
            _ => Digest32::of("forl.signer.device-pub.v1", device),
        }
    }
}

/// What somebody asks to have signed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignParams {
    pub kind: ArtifactKind,
    pub artifact_id: String,
    /// The id of the person who releases, never their name (INV-STORE-03).
    pub human: Option<String>,
    pub role: String,
    pub scope: String,
    pub class_id: Option<String>,
    pub subject_digest: Digest32,
    pub session_cert_id: Option<String>,
    pub device_public_key: Option<[u8; 32]>,
    pub issued_utc_secs: i64,
    pub expires_utc_secs: i64,
}

/// `SignParams` that may be signed. Only `SignParams::check` makes one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Asked(SignParams);

impl SignParams {
    /// Each kind has its own fields and no others. The signed bytes do not tell a missing field from an empty one, so an empty
    /// one is never good.
    pub fn check(self) -> Result<Asked, String> {
        let kind = self.kind.as_str();
        plain("artifact_id", &self.artifact_id)?;
        plain("role", &self.role)?;
        plain("scope", &self.scope)?;
        let class = self.class_id.as_deref();
        let cert = self.session_cert_id.as_deref();
        let human = self.human.as_deref();
        let [needs_class, needs_cert, needs_device] = self.kind.names();
        for (name, there, needed) in [
            ("class_id", class.is_some(), needs_class),
            ("session_cert_id", cert.is_some(), needs_cert),
            ("human", human.is_some(), needs_cert),
            (
                "device_public_key",
                self.device_public_key.is_some(),
                needs_device,
            ),
        ] {
            if there != needed {
                let verb = if needed { "needs a" } else { "has no" };
                return Err(format!("a {kind} {verb} {name}"));
            }
        }
        for (name, text) in [
            ("class_id", class),
            ("session_cert_id", cert),
            ("human", human),
        ] {
            if let Some(text) = text {
                plain(name, text)?;
            }
        }
        if let Some(device) = &self.device_public_key
            && self.subject_digest != self.kind.subject(device)
        {
            return Err(format!("the subject of a {kind} is its device's key"));
        }
        let (from, to) = (self.issued_utc_secs, self.expires_utc_secs);
        if from < 0 || to <= from || to > LAST_SECOND {
            return Err(format!(
                "a {kind} is issued in 1970 or later, and expires after that and before the year 10000, not {from} to {to}"
            ));
        }
        if let Some(longest) = self.kind.longest()
            && to - from > longest
        {
            let lasts = to - from;
            return Err(format!("a {kind} lasts at most {longest} s, not {lasts} s"));
        }
        Ok(Asked(self))
    }
}

impl Asked {
    pub fn role(&self) -> &str {
        &self.0.role
    }

    pub fn into_params(self) -> SignParams {
        self.0
    }

    /// Everything that will be signed, and with which key, for the person who has to confirm it.
    pub fn shown(&self, signer: &PublicKeyRecord) -> String {
        let asked = &self.0;
        let time = |secs: i64| format!("{} ({secs})", utc(secs));
        let mut lines = format!(
            "To be signed with a key of class {}:\n",
            key_class_str(signer.key_class)
        );
        for (name, value) in [
            ("kind", Some(asked.kind.as_str().to_owned())),
            ("id", Some(asked.artifact_id.clone())),
            ("human", asked.human.clone()),
            ("role", Some(asked.role.clone())),
            ("scope", Some(asked.scope.clone())),
            ("class", asked.class_id.clone()),
            ("session cert", asked.session_cert_id.clone()),
            (
                "device key",
                asked.device_public_key.map(|key| hex_encode(&key)),
            ),
            ("subject", Some(asked.subject_digest.to_string())),
            ("issued", Some(time(asked.issued_utc_secs))),
            ("expires", Some(time(asked.expires_utc_secs))),
            ("signing key", Some(signer.fingerprint.to_string())),
            ("its id", Some(signer.key_id.clone())),
            (
                "made for",
                Some(format!("{} at {}", signer.role, signer.scope)),
            ),
        ] {
            if let Some(value) = value {
                lines += &format!("  {name:<13} {value}\n");
            }
        }
        lines
    }
}

/// A second since 1970 as a date and a time of day. A year begins in March here, so that a leap day is its last.
fn utc(secs: i64) -> String {
    let (days, second) = (secs.div_euclid(86_400) + 719_468, secs.rem_euclid(86_400));
    let (era, day) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 {
        (month + 3, 0)
    } else {
        (month - 9, 1)
    };
    let year = 400 * era + year + next;
    let (hour, minute, second) = (second / 3_600, second / 60 % 60, second % 60);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::keys::DevKeyPair;

    pub const START: i64 = 1_760_000_000;
    pub const KINDS: [ArtifactKind; 5] = [
        ArtifactKind::DevKeyAttestation,
        ArtifactKind::SessionCert,
        ArtifactKind::A2Token,
        ArtifactKind::DelegationGrant,
        ArtifactKind::Ratification,
    ];

    pub fn key() -> DevKeyPair {
        DevKeyPair::from_seed_dev([7; 32], "dev-1".into(), "Role".into(), "Site".into())
    }

    /// A good request of this kind, for the key above.
    pub fn params(kind: ArtifactKind) -> SignParams {
        let [class, cert, device] = kind.names();
        let device = device.then(|| match kind {
            ArtifactKind::DevKeyAttestation => key().public.public_key_bytes,
            _ => [9; 32],
        });
        SignParams {
            kind,
            artifact_id: "a-1".into(),
            human: cert.then(|| "H-0007".into()),
            role: "OpsManager".into(),
            scope: "SITE-1".into(),
            class_id: class.then(|| "DC-OPS".into()),
            subject_digest: device
                .map_or(Digest32::of("test", b"subject"), |key| kind.subject(&key)),
            session_cert_id: cert.then(|| "cert-1".into()),
            device_public_key: device,
            issued_utc_secs: START,
            expires_utc_secs: START + 60,
        }
    }

    pub type Change = Box<dyn Fn(&mut SignParams)>;

    /// One change each to a good request, and the kinds that may be signed with it.
    pub fn changes() -> Vec<(Change, Vec<ArtifactKind>)> {
        use ArtifactKind::*;
        let (minutes, hours, days) = (900, 43_200, 7_776_000);
        let lasts = |seconds: i64| -> Change {
            Box::new(move |p| p.expires_utc_secs = p.issued_utc_secs + seconds)
        };
        let from = |from: i64, to: i64| -> Change {
            Box::new(move |p| (p.issued_utc_secs, p.expires_utc_secs) = (from, to))
        };
        let class = |text: Option<&'static str>| -> Change {
            Box::new(move |p| p.class_id = text.map(str::to_owned))
        };
        let cert = |text: Option<&'static str>| -> Change {
            Box::new(move |p| p.session_cert_id = text.map(str::to_owned))
        };
        let human = |id: Option<&'static str>| -> Change {
            Box::new(move |p| p.human = id.map(str::to_owned))
        };
        let device = |key: Option<[u8; 32]>| -> Change {
            Box::new(move |p| {
                p.device_public_key = key;
                if let Some(key) = key {
                    p.subject_digest = p.kind.subject(&key);
                }
            })
        };
        vec![
            (lasts(1), KINDS.into()),
            (lasts(0), vec![]),
            (lasts(-1), vec![]),
            (lasts(minutes), KINDS.into()),
            (
                lasts(minutes + 1),
                vec![
                    DevKeyAttestation,
                    SessionCert,
                    DelegationGrant,
                    Ratification,
                ],
            ),
            (
                lasts(hours),
                vec![
                    DevKeyAttestation,
                    SessionCert,
                    DelegationGrant,
                    Ratification,
                ],
            ),
            (
                lasts(hours + 1),
                vec![DevKeyAttestation, DelegationGrant, Ratification],
            ),
            (
                lasts(days),
                vec![DevKeyAttestation, DelegationGrant, Ratification],
            ),
            (lasts(days + 1), vec![DevKeyAttestation, Ratification]),
            (from(0, 1), KINDS.into()),
            (from(-1, 1), vec![]),
            (from(i64::MIN, i64::MAX), vec![]),
            (from(LAST_SECOND - 1, LAST_SECOND), KINDS.into()),
            (from(LAST_SECOND - 1, LAST_SECOND + 1), vec![]),
            (Box::new(|p| p.artifact_id = String::new()), vec![]),
            (Box::new(|p| p.artifact_id = "a-1 ".into()), vec![]),
            (Box::new(|p| p.role = " ".into()), vec![]),
            (Box::new(|p| p.role = "Ops\r".into()), vec![]),
            (Box::new(|p| p.scope = "\u{1b}[2K".into()), vec![]),
            (
                class(None),
                vec![DevKeyAttestation, SessionCert, Ratification],
            ),
            (class(Some("DC-1")), vec![A2Token, DelegationGrant]),
            (class(Some("")), vec![]),
            (class(Some(" DC-1")), vec![]),
            (
                cert(None),
                vec![
                    DevKeyAttestation,
                    SessionCert,
                    DelegationGrant,
                    Ratification,
                ],
            ),
            (cert(Some("cert-2")), vec![A2Token]),
            (cert(Some("")), vec![]),
            (cert(Some("cert-2 ")), vec![]),
            (
                human(None),
                vec![
                    DevKeyAttestation,
                    SessionCert,
                    DelegationGrant,
                    Ratification,
                ],
            ),
            (human(Some("H-0008")), vec![A2Token]),
            (human(Some("")), vec![]),
            (human(Some("H-0008\n")), vec![]),
            (device(None), vec![A2Token, DelegationGrant, Ratification]),
            (device(Some([8; 32])), vec![DevKeyAttestation, SessionCert]),
            (
                Box::new(|p| p.subject_digest = Digest32::of("test", b"another")),
                vec![A2Token, DelegationGrant, Ratification],
            ),
        ]
    }

    #[test]
    fn what_may_be_signed() {
        for (row, (change, may)) in changes().iter().enumerate() {
            for kind in KINDS {
                let mut asked = params(kind);
                change(&mut asked);
                let checked = asked.clone().check();
                assert_eq!(checked.is_ok(), may.contains(&kind), "row {row}, {kind:?}");
                if let Ok(checked) = checked {
                    assert_eq!(checked.into_params(), asked);
                }
            }
        }
    }

    /// Whatever is asked for stands on the screen, each on a line of its own.
    #[test]
    fn everything_that_is_signed_is_shown() {
        let signer = key().public;
        for kind in KINDS {
            let asked = params(kind);
            let shown = asked.clone().check().expect("good").shown(&signer);
            let lines: Vec<&str> = shown.lines().collect();
            assert_eq!(lines[0], "To be signed with a key of class NonDurableDev:");
            let mut wanted = vec![
                ("kind", kind.as_str().to_owned()),
                ("id", asked.artifact_id),
                ("role", asked.role),
                ("scope", asked.scope),
                ("subject", asked.subject_digest.to_string()),
                ("issued", "2025-10-09 08:53:20 UTC (1760000000)".into()),
                ("expires", "2025-10-09 08:54:20 UTC (1760000060)".into()),
                ("signing key", signer.fingerprint.to_string()),
                ("its id", "dev-1".into()),
                ("made for", "Role at Site".into()),
            ];
            wanted.extend(asked.human.map(|text| ("human", text)));
            wanted.extend(asked.class_id.map(|text| ("class", text)));
            wanted.extend(asked.session_cert_id.map(|text| ("session cert", text)));
            let device = asked.device_public_key;
            wanted.extend(device.map(|key| ("device key", hex_encode(&key))));
            assert_eq!(lines.len(), wanted.len() + 1, "{shown}");
            for (name, value) in wanted {
                let line = format!("  {name:<13} {value}");
                assert!(lines.contains(&line.as_str()), "{line}\nin\n{shown}");
            }
        }
    }

    #[test]
    fn a_time_is_shown_as_its_date() {
        for (secs, says) in [
            (0, "1970-01-01 00:00:00 UTC"),
            (68_169_600, "1972-02-29 00:00:00 UTC"),
            (951_782_400, "2000-02-29 00:00:00 UTC"),
            (START, "2025-10-09 08:53:20 UTC"),
            (4_102_444_799, "2099-12-31 23:59:59 UTC"),
            (4_107_542_399, "2100-02-28 23:59:59 UTC"),
            (4_107_542_400, "2100-03-01 00:00:00 UTC"),
            (LAST_SECOND, "9999-12-31 23:59:59 UTC"),
        ] {
            assert_eq!(utc(secs), says);
        }
        // Each day follows the one before it, over the 400 years after which the calendar repeats.
        let (mut before, mut lengths) = (utc(0), Vec::new());
        for day in 1..=146_097 {
            let now = utc(day * 86_400);
            if now[8..10] == *"01" {
                lengths.push(before[8..10].parse::<u32>().expect("a day"));
            } else {
                let next = before[8..10].parse::<u32>().expect("a day") + 1;
                assert_eq!(now[8..10], format!("{next:02}"), "{before}, {now}");
                assert_eq!(now[..8], before[..8]);
            }
            before = now;
        }
        assert_eq!(
            (before.as_str(), lengths.len()),
            ("2370-01-01 00:00:00 UTC", 4_800)
        );
        let of = |days: u32| lengths.iter().filter(|length| **length == days).count();
        assert_eq!([28, 29, 30, 31].map(of), [303, 97, 1_600, 2_800]);
    }
}
