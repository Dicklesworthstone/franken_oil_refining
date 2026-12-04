//! Interactive TTY presence-ceremony stub (`BD-083`, `P1 S2 G03-I28`).
//!
//! Every mint, sign, or certificate operation on `Z-SIGNER` MUST pass an interactive TTY
//! challenge-response. Piped stdin, absent TTY, environment-variable bypasses, EOF, or an
//! incorrect challenge refuse with registered `303 presence_step_missing` (exit 7) and write
//! zero key or signature files.

use crate::keys::{hex_encode, os_random_bytes};
use forl_types::{Fix, Refusal, RefusalPayload, refusal_catalogue};
use std::io::{self, BufRead, IsTerminal, Write};

/// Verbatim §60.9 fix text for `303 presence_step_missing` (P1 S2 G03-I28).
pub const PRESENCE_FIX_WHY: &str = "perform the presence step on Z-SIGNER";

/// Proof that an interactive presence challenge-response completed on a real terminal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresenceProof {
    pub role: String,
    pub challenge_hex: String,
}

/// Interactive terminal presence check over real stdin/stdout (fails closed if not a TTY).
pub fn require_tty_presence(role: &str) -> Result<PresenceProof, Box<RefusalPayload>> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let is_tty = stdin.is_terminal() && stdout.is_terminal();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    require_presence_with_io(role, is_tty, &mut reader, &mut writer)
}

/// Deterministic IO-abstracted core of the presence stub (refuses immediately whenever `is_tty`
/// is false — never reads piped stdin or any environment variable).
pub fn require_presence_with_io<R: BufRead, W: Write>(
    role: &str,
    is_tty: bool,
    reader: &mut R,
    writer: &mut W,
) -> Result<PresenceProof, Box<RefusalPayload>> {
    let role_trimmed = role.trim();
    if role_trimmed.is_empty() {
        return Err(Box::new(presence_refusal(
            "presence step requires a non-empty role",
        )));
    }
    if !is_tty {
        return Err(Box::new(presence_refusal(
            "interactive TTY required on Z-SIGNER; piped stdin or non-interactive execution is refused",
        )));
    }
    let challenge_bytes = match os_random_bytes::<6>() {
        Ok(b) => b,
        Err(e) => {
            return Err(Box::new(presence_refusal(&format!(
                "OS entropy unavailable: {e}"
            ))));
        }
    };
    let challenge_hex = hex_encode(&challenge_bytes);
    if write!(
        writer,
        "PRESENCE-CHALLENGE {challenge_hex} (role={role_trimmed}): "
    )
    .and_then(|()| writer.flush())
    .is_err()
    {
        return Err(Box::new(presence_refusal(
            "failed to emit presence challenge on TTY",
        )));
    }
    let mut response = String::new();
    match reader.read_line(&mut response) {
        Ok(0) => {
            return Err(Box::new(presence_refusal(
                "presence challenge received EOF without interactive response",
            )));
        }
        Err(_) => {
            return Err(Box::new(presence_refusal(
                "failed to read presence response from TTY",
            )));
        }
        Ok(_) => {}
    }
    let got = response.trim();
    if got.is_empty() || !ct_eq(got.as_bytes(), challenge_hex.as_bytes()) {
        return Err(Box::new(presence_refusal(
            "interactive presence challenge response did not match issued challenge",
        )));
    }
    Ok(PresenceProof {
        role: role_trimmed.to_owned(),
        challenge_hex,
    })
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Build the registered §60.9 `303 presence_step_missing` `RefusalPayload` (exit 7, `forl-signer`).
pub fn presence_refusal(detail: &str) -> RefusalPayload {
    let refusal = Refusal::new(
        303,
        Some("presence_step_missing"),
        "forl-signer",
        detail.to_owned(),
    )
    .expect("303/presence_step_missing is registered for forl-signer");
    let payload = RefusalPayload::from_refusal(
        &refusal,
        Some(Fix::None {
            why: PRESENCE_FIX_WHY.to_owned(),
        }),
        Vec::new(),
        Vec::new(),
    )
    .expect("303/presence_step_missing payload is valid");
    let cat = refusal_catalogue().expect("compiled refusal catalogue is valid");
    payload
        .check_registered(cat)
        .expect("303/presence_step_missing matches catalogue");
    payload
}
