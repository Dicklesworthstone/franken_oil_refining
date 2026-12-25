//! Reads and writes `forl-wire` frames on standard input and output, for `scripts/e2e/bd_045_wire_golden.sh`.
//!
//! An S0 crate does no IO, its examples included (L-2), so this program of `forl-wire` stands with the crate that links it.
//!
//! - `wire goldens`: the golden frames, one a line: name, schema, digest, bytes in hex.
//! - `wire planted`: the frames with a planted fault: name, schema, code, field, bytes in hex.
//! - `wire read SCHEMA`: one frame in hex on standard input. Prints its digest; a refusal is one line of JSON, and its
//!   registered exit code is the program's.
//! - `wire supersede NAME`: the bytes of a WK0 receipt file on standard input. Prints the ledger's line for it.

#[path = "../../forl-wire/tests/support/samples.rs"]
mod samples;

use forl_types::{Digest32, JsonValue, Refusal};
use forl_wire::{WireError, read_wk0_receipt};
use samples::{golden_line, goldens, hex, planted, reader, superseding_line};
use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "usage: wire goldens | wire planted | wire read SCHEMA | wire supersede NAME";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["goldens"] => {
            for golden in goldens() {
                println!("{}", golden_line(&golden));
            }
            Ok(())
        }
        ["planted"] => {
            for plant in planted() {
                let (_, field) = plant.at;
                let bytes = hex(&plant.bytes);
                println!(
                    "{}\t{}\t{}\t{field}\t{bytes}",
                    plant.name, plant.schema, plant.code
                );
            }
            Ok(())
        }
        ["read", schema] => read(schema),
        ["supersede", name] => supersede(name),
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) if why == USAGE => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
        Err(refused) => {
            let exit = refused
                .rsplit(' ')
                .next()
                .and_then(|exit| exit.parse().ok());
            ExitCode::from(exit.unwrap_or(1))
        }
    }
}

fn input() -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn read(schema: &str) -> Result<(), String> {
    let Some((schema, reread)) = reader(schema) else {
        return Err(USAGE.to_owned());
    };
    let text = String::from_utf8(input()?).map_err(|e| e.to_string())?;
    let bytes = unhex(text.trim()).ok_or("the input is no hex")?;
    let again = reread(&bytes).map_err(|error| refuse(schema, &error))?;
    println!("{schema}\t{}", Digest32::of(schema, &again));
    Ok(())
}

fn supersede(name: &str) -> Result<(), String> {
    let reading = read_wk0_receipt(&input()?).map_err(|error| refuse(name, &error))?;
    println!("{}", superseding_line(name, &reading));
    Ok(())
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = text
        .chars()
        .map(|c| c.to_digit(16).and_then(|digit| u8::try_from(digit).ok()))
        .collect();
    let (pairs, rest) = digits.as_deref()?.as_chunks::<2>();
    rest.is_empty()
        .then(|| pairs.iter().map(|[high, low]| high << 4 | low).collect())
}

/// Prints the refusal in §72.3's `refusal` profile and returns its exit code as the last word.
fn refuse(input: &str, error: &WireError) -> String {
    let refusal = match Refusal::try_from(error) {
        Ok(refusal) => refusal,
        Err(unregistered) => return unregistered.to_string(),
    };
    let (frame, field) = error.at();
    let text = |text: &str| JsonValue::String(text.to_owned());
    let number = |n: u32| JsonValue::Number(n.to_string());
    let exit = refusal.exit().value();
    let line = JsonValue::Object(vec![
        ("profile".into(), text("refusal")),
        ("bead".into(), text("BD-045")),
        ("code".into(), number(refusal.code().value().into())),
        ("key".into(), text(refusal.key())),
        (
            "subcase".into(),
            refusal.subcase().map_or(JsonValue::Null, text),
        ),
        ("class".into(), text(refusal.class().key())),
        ("exit".into(), number(exit.into())),
        ("owner".into(), text(refusal.owner())),
        ("raised_by".into(), text(refusal.raised_by())),
        ("fix".into(), text(refusal.fix().key())),
        ("frame".into(), text(frame)),
        ("field".into(), text(field)),
        ("what".into(), text(refusal.what())),
        ("triggering_input".into(), text(input)),
    ]);
    println!("{}", line.render());
    format!("exit {exit}")
}
