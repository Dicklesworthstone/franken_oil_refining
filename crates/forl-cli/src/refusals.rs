//! The registered refusals, straight from the catalogue that is generated from `registries/refusals.toml`.

use crate::{Answer, quoted};
use forl_types::{FixKind, RefusalCatalogue, RefusalRow, refusal_catalogue};

/// What helps, in a line.
fn helps(fix: FixKind) -> String {
    match fix {
        FixKind::SupplyInput { field } => format!("supply {field}"),
        FixKind::HumanAct { act } => format!("a person has to act: {act}"),
        FixKind::NarrowClaim { class } => format!("claim less: {class}"),
        FixKind::None { why } => format!("no single call helps: {why}"),
        other => other.key().replace('_', " "),
    }
}

/// `CODE key (exit N): what helps`, or nothing for a number without a row.
#[cfg(feature = "refinery")]
pub(crate) fn line(code: u16) -> Option<String> {
    let row = refusal_catalogue().ok()?.row(code)?;
    Some(format!(
        "FORL-REF-{code} {} (exit {}): {}",
        row.key,
        row.exit,
        helps(row.fix)
    ))
}

#[cfg(feature = "refinery")]
pub(crate) fn exit(code: u16) -> Option<u8> {
    Some(refusal_catalogue().ok()?.row(code)?.exit)
}

fn with(answer: impl FnOnce(&RefusalCatalogue) -> Answer) -> Answer {
    match refusal_catalogue() {
        Ok(catalogue) => answer(catalogue),
        Err(error) => Answer {
            err: format!("forl: {error}\n"),
            exit: 8,
            ..Answer::default()
        },
    }
}

pub(crate) fn all() -> Answer {
    with(|catalogue| {
        let rows = catalogue.rows();
        let lines =
            rows.map(|row| format!("{}\t{}\t{}\t{}\n", row.code, row.exit, row.key, row.owner));
        Answer::told(format!(
            "code\texit\tkey\towner\n{}",
            lines.collect::<String>()
        ))
    })
}

pub(crate) fn one(words: &[&str]) -> Answer {
    let json = words.contains(&"--json");
    let words: Vec<&str> = words.iter().copied().filter(|w| *w != "--json").collect();
    let [asked] = words.as_slice() else {
        return Answer::misused("name one refusal, by its code or key", "forl refusal 903");
    };
    with(|catalogue| {
        let number = asked.strip_prefix("FORL-REF-").unwrap_or(asked);
        let found = match number.parse() {
            Ok(code) => catalogue.row(code),
            Err(_) => catalogue
                .rows()
                .find(|row| row.key == *asked || row.subcases.iter().any(|sub| sub.key == *asked)),
        };
        match found {
            Some(row) if json => Answer::told(as_json(row)),
            Some(row) => Answer::told(as_text(row)),
            None => Answer::misused(&format!("no refusal is called `{asked}`"), "forl refusals"),
        }
    })
}

fn as_text(row: &RefusalRow) -> String {
    let mut told = format!(
        "FORL-REF-{} {}\nexit       {}\nraised by  {}\nhelps      {}\n",
        row.code,
        row.key,
        row.exit,
        row.raised_by.join(", "),
        helps(row.fix)
    );
    for sub in &row.subcases {
        let fix = sub.fix.unwrap_or(row.fix);
        told += &format!("  {}: {}\n", sub.key, helps(fix));
    }
    told
}

fn as_json(row: &RefusalRow) -> String {
    let subcases = row.subcases.iter().map(|sub| {
        let (exit, fix) = (sub.exit.unwrap_or(row.exit), sub.fix.unwrap_or(row.fix));
        format!(
            r#"{{"key":{},"exit":{exit},"helps":{}}}"#,
            quoted(sub.key),
            quoted(&helps(fix))
        )
    });
    format!(
        r#"{{"code":{},"key":{},"exit":{},"helps":{},"subcases":[{}]}}"#,
        row.code,
        quoted(row.key),
        row.exit,
        quoted(&helps(row.fix)),
        subcases.collect::<Vec<_>>().join(",")
    ) + "\n"
}
