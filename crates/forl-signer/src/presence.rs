//! Interactive TTY presence-ceremony stub (`BD-083`, `P1 S2 G03-I28`).
//!
//! Every mint, sign, or certificate operation on `Z-SIGNER` MUST pass an interactive TTY
//! challenge-response. Piped stdin, absent TTY, environment-variable bypasses, EOF, or an
//! incorrect challenge refuse with registered `303 presence_step_missing` (exit 7) and write
//! zero key or signature files.
//!
//! The person sees everything that will be signed, and with which key, before the challenge. Answering it makes a
//! `Confirmed`, which nothing else makes and which is the only thing that `sign::sign_dev_artifact` signs.

use crate::asked::Asked;
use crate::keys::{PublicKeyRecord, hex_encode, os_random_bytes};
use forl_types::{Fix, Refusal, RefusalPayload, refusal_catalogue};
use std::io::{self, BufRead, IsTerminal, Write};

/// Verbatim §60.9 fix text for `303 presence_step_missing` (P1 S2 G03-I28).
pub const PRESENCE_FIX_WHY: &str = "perform the presence step on Z-SIGNER";

/// What a person confirmed at a terminal, together with the key that was shown to them.
#[derive(Debug)]
pub struct Confirmed {
    asked: Asked,
    signer: PublicKeyRecord,
    challenge_hex: String,
}

impl Confirmed {
    pub fn challenge(&self) -> &str {
        &self.challenge_hex
    }

    /// What was confirmed, to be signed with `signer`, which must be the key that was shown.
    pub fn with_key(self, signer: &PublicKeyRecord) -> Result<Asked, String> {
        if self.signer == *signer {
            Ok(self.asked)
        } else {
            Err("another key was shown to whoever confirmed this".into())
        }
    }
}

/// Whether anybody can be asked at all. Without a terminal the program does not even look at a key.
pub fn require_terminal() -> Result<(), Box<RefusalPayload>> {
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        return Ok(());
    }
    Err(presence_refusal(
        "interactive TTY required on Z-SIGNER; piped stdin or non-interactive execution is refused",
    ))
}

/// Interactive terminal presence check over real stdin/stdout (fails closed if not a TTY).
pub fn confirm_at_terminal(
    asked: Asked,
    signer: &PublicKeyRecord,
) -> Result<Confirmed, Box<RefusalPayload>> {
    let there = require_terminal();
    confirm(
        asked,
        signer,
        there,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )
}

/// Deterministic IO-abstracted core of the presence stub (refuses immediately without a terminal: it never reads piped
/// stdin or any environment variable).
pub fn confirm<R: BufRead, W: Write>(
    asked: Asked,
    signer: &PublicKeyRecord,
    terminal: Result<(), Box<RefusalPayload>>,
    reader: &mut R,
    writer: &mut W,
) -> Result<Confirmed, Box<RefusalPayload>> {
    terminal?;
    let challenge = os_random_bytes::<6>()
        .map_err(|e| presence_refusal(&format!("OS entropy unavailable: {e}")))?;
    let challenge_hex = hex_encode(&challenge);
    write!(
        writer,
        "{}Type the challenge to have exactly this signed, or anything else to refuse.\nPRESENCE-CHALLENGE {challenge_hex} (role={}): ",
        asked.shown(signer),
        asked.role()
    )
    .and_then(|()| writer.flush())
    .map_err(|_| presence_refusal("failed to emit presence challenge on TTY"))?;
    let mut response = String::new();
    let read = reader
        .read_line(&mut response)
        .map_err(|_| presence_refusal("failed to read presence response from TTY"))?;
    if read == 0 {
        return Err(presence_refusal(
            "presence challenge received EOF without interactive response",
        ));
    }
    if !ct_eq(response.trim().as_bytes(), challenge_hex.as_bytes()) {
        return Err(presence_refusal(
            "interactive presence challenge response did not match issued challenge",
        ));
    }
    Ok(Confirmed {
        asked,
        signer: signer.clone(),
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
fn presence_refusal(detail: &str) -> Box<RefusalPayload> {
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
    Box::new(payload)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::asked::tests::{KINDS, key, params};
    use crate::asked::{ArtifactKind, SignParams};
    use crate::keys::DevKeyPair;
    use std::cell::RefCell;
    use std::io::Read;

    /// What a person makes of the challenge.
    type Answer = fn(&str) -> String;

    /// A person at the terminal: reads the challenge there and answers with what `answer` makes of it.
    struct Person<'a> {
        screen: &'a RefCell<Vec<u8>>,
        answer: Answer,
        line: Vec<u8>,
        asked: bool,
    }

    impl Read for Person<'_> {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            unreachable!("a line is read through the buffer")
        }
    }

    impl BufRead for Person<'_> {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            if !self.asked {
                self.asked = true;
                let screen = String::from_utf8(self.screen.borrow().clone()).expect("text");
                let (_, prompt) = screen
                    .split_once("PRESENCE-CHALLENGE ")
                    .expect("a challenge");
                let challenge = prompt.split(' ').next().expect("a word");
                self.line = (self.answer)(challenge).into_bytes();
            }
            Ok(&self.line)
        }

        fn consume(&mut self, count: usize) {
            self.line.drain(..count);
        }
    }

    struct Screen<'a>(&'a RefCell<Vec<u8>>);

    impl Write for Screen<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// What comes of the question, and what stood on the screen.
    fn ask(
        asked: SignParams,
        signer: &DevKeyPair,
        terminal: Result<(), Box<RefusalPayload>>,
        answer: Answer,
    ) -> (Result<Confirmed, Box<RefusalPayload>>, String) {
        let screen = RefCell::new(Vec::new());
        let mut person = Person {
            screen: &screen,
            answer,
            line: Vec::new(),
            asked: false,
        };
        let answered = confirm(
            asked.check().expect("a good request"),
            &signer.public,
            terminal,
            &mut person,
            &mut Screen(&screen),
        );
        let shown = String::from_utf8(screen.into_inner()).expect("text");
        (answered, shown)
    }

    /// `asked`, confirmed by somebody who was shown `signer`.
    pub fn confirmed(asked: SignParams, signer: &DevKeyPair) -> Confirmed {
        let (answered, _) = ask(asked, signer, Ok(()), |c| format!("{c}\n"));
        answered.expect("confirmed")
    }

    /// Only the whole challenge is the answer: no part of it, nothing more, and not another one.
    #[test]
    fn only_the_whole_challenge_answers_it() {
        let ask = |terminal: Result<(), Box<RefusalPayload>>, answer: Answer| {
            ask(params(ArtifactKind::Ratification), &key(), terminal, answer).0
        };
        let whole = ask(Ok(()), |c| format!("{c}\n")).expect("present");
        assert_eq!(whole.challenge().len(), 12);
        let next = ask(Ok(()), |c| format!("  {c}")).expect("present");
        assert_ne!(next.challenge(), whole.challenge());
        let wrong: [(Answer, &str); 7] = [
            (|c| format!("{c}0\n"), "did not match"),
            (|c| format!("{c}{c}\n"), "did not match"),
            (|c| format!("{}\n", &c[..11]), "did not match"),
            (|c| format!("{}\n", &c[..1]), "did not match"),
            (
                |c| c.chars().rev().chain("x".chars()).collect(),
                "did not match",
            ),
            (|_| "\n".into(), "did not match"),
            (|_| String::new(), "EOF"),
        ];
        for (answer, says) in wrong {
            let refusal = ask(Ok(()), answer).expect_err("not present");
            assert_eq!(refusal.subcase(), Some("presence_step_missing"));
            assert!(refusal.what().contains(says), "{}", refusal.what());
        }
        let nobody = presence_refusal("nobody there");
        let refusal = ask(Err(nobody.clone()), |c| format!("{c}\n")).expect_err("no terminal");
        assert_eq!(refusal, nobody);
    }

    /// Before the challenge stands all that will be signed, and what was confirmed is just that.
    #[test]
    fn a_person_sees_what_is_signed_before_the_challenge() {
        for kind in KINDS {
            let good = params(kind).check().expect("good");
            let shown = good.shown(&key().public);
            let (answered, screen) = ask(params(kind), &key(), Ok(()), |c| format!("{c}\n"));
            let answered = answered.expect("confirmed");
            let challenge = answered.challenge().to_owned();
            let (before, after) = screen
                .split_once("PRESENCE-CHALLENGE ")
                .expect("a challenge");
            assert!(before.starts_with(&shown), "{screen}");
            assert_eq!(after, format!("{challenge} (role=OpsManager): "));
            assert_eq!(answered.with_key(&key().public), Ok(good));
        }
        let (refused, screen) = ask(
            params(ArtifactKind::Ratification),
            &key(),
            Err(presence_refusal("nobody there")),
            |c| format!("{c}\n"),
        );
        assert!(refused.is_err() && screen.is_empty(), "{screen}");
    }
}
