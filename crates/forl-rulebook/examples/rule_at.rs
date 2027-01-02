//! Ask a rule pack: `rule_at PACK CONTEXT governs PROGRAM/JURISDICTION/PARAM...`, `rule_at PACK CONTEXT read EDITION` or `rule_at PACK CONTEXT binds`.
//!
//! PACK is a `forl.rule-pack.v1` and CONTEXT a `forl.rule-context.v1`. Each answer is a line of JSON. A refusal is one too, and its exit code is the
//! program's. A file that cannot be read ends it with 5, and a wrong command line with 2.

use forl_rulebook::gazette::{
    CompositionEdge, NoRule, Proposition, RuleEdition, RuleEvaluationContext, RulePack,
};
use forl_types::{Digest32, JsonValue, Refusal};
use std::process::ExitCode;

fn text(value: impl Into<String>) -> JsonValue {
    JsonValue::String(value.into())
}

fn object(members: Vec<(&str, JsonValue)>) -> JsonValue {
    let members = members.into_iter();
    JsonValue::Object(members.map(|(name, value)| (name.into(), value)).collect())
}

fn edges(via: &[CompositionEdge]) -> JsonValue {
    JsonValue::Array(via.iter().map(|edge| text(format!("{edge:?}"))).collect())
}

fn row(kind: &str, edition: &RuleEdition, more: Vec<(&str, JsonValue)>) {
    let mut members = vec![
        ("answer", text(kind)),
        ("what", text(edition.what.to_string())),
        ("edition", text(&edition.id)),
        ("document", text(&edition.source.document)),
        ("paragraph", text(&edition.source.paragraph)),
        ("reading", text(format!("{:?}", edition.reading))),
        ("digest", text(edition.digest.to_string())),
    ];
    members.extend(more);
    println!("{}", object(members).render());
}

/// The registered refusal as a line, and its exit code.
fn refuse(why: &NoRule, ctx: &RuleEvaluationContext, asked: &str) -> ExitCode {
    let refusal = match Refusal::try_from(why) {
        Ok(refusal) => refusal,
        Err(error) => {
            eprintln!("rule_at: {error}");
            return ExitCode::from(5);
        }
    };
    let line = object(vec![
        ("answer", text("refused")),
        (
            "code",
            JsonValue::Number(refusal.code().value().to_string()),
        ),
        ("key", text(refusal.key())),
        ("subcase", refusal.subcase().map_or(JsonValue::Null, text)),
        ("class", text(format!("{:?}", refusal.class()))),
        (
            "exit",
            JsonValue::Number(refusal.exit().value().to_string()),
        ),
        ("owner", text(refusal.owner())),
        ("raised_by", text(refusal.raised_by())),
        ("fix", text(refusal.fix().key())),
        ("what", text(refusal.what())),
        ("asked", text(asked)),
        ("valid_at_ns", JsonValue::Number(ctx.valid_at.0.to_string())),
        ("known_at_ns", JsonValue::Number(ctx.known_at.0.to_string())),
    ]);
    println!("{}", line.render());
    ExitCode::from(refusal.exit().value())
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"))
}

fn load(pack: &str, ctx: &str) -> Result<(RulePack, RuleEvaluationContext), String> {
    let (pack_text, ctx_text) = (read(pack)?, read(ctx)?);
    let inputs = object(vec![
        ("answer", text("inputs")),
        (
            "pack",
            text(Digest32::of_content(pack_text.as_bytes()).to_string()),
        ),
        (
            "context",
            text(Digest32::of_content(ctx_text.as_bytes()).to_string()),
        ),
    ]);
    let read_pack = RulePack::parse(&pack_text).map_err(|why| format!("{pack}: {why}"))?;
    let read_ctx =
        RuleEvaluationContext::parse(&ctx_text).map_err(|why| format!("{ctx}: {why}"))?;
    println!("{}", inputs.render());
    Ok((read_pack, read_ctx))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let [pack, ctx, verb, asked @ ..] = &words[..] else {
        eprintln!(
            "rule_at PACK CONTEXT governs PROGRAM/JURISDICTION/PARAM... | read EDITION | binds"
        );
        return ExitCode::from(2);
    };
    let (pack, ctx) = match load(pack, ctx) {
        Ok(both) => both,
        Err(why) => {
            eprintln!("rule_at: {why}");
            return ExitCode::from(5);
        }
    };
    match (*verb, asked) {
        ("governs", [_, ..]) => {
            for one in asked {
                let parts: Vec<&str> = one.split('/').collect();
                let [program, jurisdiction, param] = parts[..] else {
                    eprintln!("rule_at: {one} is no PROGRAM/JURISDICTION/PARAM");
                    return ExitCode::from(2);
                };
                match pack.edition_at(&Proposition::new(program, jurisdiction, param), &ctx) {
                    Ok(found) => row("governs", found.edition, vec![("via", edges(&found.via))]),
                    Err(why) => return refuse(&why, &ctx, one),
                }
            }
        }
        ("read", [id]) => match pack.read(id, ctx.known_at) {
            Ok(edition) => row("read", edition, Vec::new()),
            Err(why) => return refuse(&why, &ctx, id),
        },
        ("binds", []) => match pack.obligations_at(&ctx) {
            Ok(found) => {
                for one in &found.active {
                    let read = one.depends_on.iter().map(|edition| text(&edition.id));
                    let more = vec![
                        ("via", edges(&one.via)),
                        ("depends_on", JsonValue::Array(read.collect())),
                    ];
                    row("binds", one.edition, more);
                }
                for (what, by) in &found.lifted {
                    let line = object(vec![
                        ("answer", text("lifted")),
                        ("what", text(what.to_string())),
                        ("by", text(format!("{by:?}"))),
                    ]);
                    println!("{}", line.render());
                }
            }
            Err(why) => return refuse(&why, &ctx, "binds"),
        },
        _ => {
            eprintln!("rule_at: {verb} cannot be asked like this");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
