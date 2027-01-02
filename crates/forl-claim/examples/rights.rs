//! What may be done with a claim, and who may read a count over two pilots (BD-048). scripts/e2e/bd_048_rights_propagation.sh runs it.
//!
//!     cargo run --locked -p forl-claim --example rights -- publish SRC:GEO-04 SRC:EIA-15
//!
//! - `publish`, `pack`, `fit` or `factor`, then sources: is this allowed for a claim made from these rows of the catalogue in
//!   `tests/fixtures/bd_048`? `factor` fits a market factor and publishes it.
//! - `count` or `absence`, then tenants: how many claims of two pilots say that heavy crude ran, for a reader who holds these.
//! - `ask TENANT [--planted]`: the same question about what the reader may see. `--planted` puts a second pilot's claims beside.
//!
//! It prints one line of JSON, as the operator's log has it: with the ids of the label, and with those that the reader lacks. The
//! reader itself is told `what` alone. Exit 0: allowed. 2: used wrongly. 7: refused.

#[path = "../tests/bd_048/scene.rs"]
#[allow(dead_code)] // the tests use the rest of it
mod scene;

use forl_claim::{EdgeKind, Population, Viewer};
use forl_src::{DerivationKind, LicenceId, LicenceObligation, PublicRelease, RightsOps};
use forl_src::{PublicationVerdict, RightsRefusal};
use forl_types::{Digest32, JsonValue, LaneTag, Refusal, RightsLabel};
use scene::{HEAVY, NORTH, Passes, Ran, SOUTH};
use std::process::ExitCode;

type Line = Vec<(String, JsonValue)>;

fn text(name: &str, value: impl ToString) -> (String, JsonValue) {
    (name.to_owned(), JsonValue::String(value.to_string()))
}

fn number(name: &str, value: impl ToString) -> (String, JsonValue) {
    (name.to_owned(), JsonValue::Number(value.to_string()))
}

fn ids<T: ToString>(name: &str, ids: impl IntoIterator<Item = T>) -> (String, JsonValue) {
    let ids = ids.into_iter().map(|id| JsonValue::String(id.to_string()));
    (name.to_owned(), JsonValue::Array(ids.collect()))
}

fn of_label(label: &RightsLabel) -> Line {
    vec![
        ids("tenants", &label.tenants),
        ids("walls", &label.walls),
        ids("licences", &label.licences),
        ids("sources", &label.sources),
        text("label", Digest32::of("forl.rights.v1", &label.encode())),
    ]
}

/// Rule 5 of §49.3, with every notice rendered and under the label's own share-alike licence.
fn publish(label: &RightsLabel) -> Result<(), RightsRefusal> {
    let (mut notices, mut licence): (_, Option<LicenceId>) =
        (std::collections::BTreeSet::new(), None);
    for obligation in label.obligations()? {
        match obligation {
            LicenceObligation::Attribution(notice) => {
                notices.insert(notice);
            }
            LicenceObligation::ShareAlike(its) => licence = Some(its),
            _ => {}
        }
    }
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence: licence.as_ref(),
        rendered_notices: &notices,
    };
    match label.publication_verdict(&release, &Passes) {
        PublicationVerdict::Publishable => Ok(()),
        PublicationVerdict::Refused(refusal) => Err(refusal),
    }
}

/// The label that this would have, and why it is refused if it is.
fn sources(what: &str, sources: &[String]) -> Option<(Line, Option<Refusal>)> {
    let claims: Vec<Ran> = sources
        .iter()
        .map(|source| scene::imported(HEAVY, scene::row(source), None))
        .collect();
    let edge = EdgeKind::NumericDependency;
    let parents: Vec<_> = claims.iter().map(|claim| claim.parent(edge)).collect();
    let made = RightsLabel::union(parents.iter().map(|parent| parent.rights()));
    let inputs: Vec<_> = parents.iter().map(|parent| parent.rights()).collect();
    let (label, verdict) = match what {
        "publish" => (made.clone(), publish(&made)),
        "pack" => (
            made,
            RightsLabel::derive(DerivationKind::Pack, &inputs).map(drop),
        ),
        "fit" => (
            made,
            RightsLabel::derive(DerivationKind::Fit, &inputs).map(drop),
        ),
        "factor" => match scene::catalogue().market_factor(&inputs) {
            Ok(label) => {
                let verdict = publish(&label);
                (label, verdict)
            }
            Err(refusal) => (made, Err(refusal)),
        },
        _ => return None,
    };
    let refused = verdict
        .err()
        .map(|e| e.to_refusal().expect("a registered refusal"));
    Some((of_label(&label), refused))
}

fn count(what: &str, tenants: &[String]) -> (Line, Option<Refusal>) {
    let heavy = usize::from(what == "count");
    let claims = [
        scene::runs(NORTH, 2 * heavy, 3),
        scene::runs(SOUTH, heavy, 2),
    ]
    .concat();
    let tally = Population::new(&claims).tally(|claim| claim.value == HEAVY);
    let viewer = Viewer::auditor(tenants.iter().map(|t| scene::tenant(t)), [scene::wall()]);
    let mut line = of_label(tally.rights());
    line.push(ids("viewer", tenants));
    match tally.read(&viewer) {
        Ok(counted) => {
            line.push(number("yes", counted.yes));
            line.push(number("asked", counted.asked));
            (line, None)
        }
        Err(wall) => {
            let (tenants, walls) = wall.uncovered();
            line.push(ids("lacks_tenants", tenants));
            line.push(ids("lacks_walls", walls));
            (line, Some(wall.refusal().expect("a registered refusal")))
        }
    }
}

fn ask(tenant: &str, planted: bool) -> Line {
    let mut claims = scene::runs(NORTH, 2, 3);
    if planted {
        claims.extend(scene::runs(SOUTH, 40, 90));
    }
    let viewer = scene::reader(tenant);
    let all = Population::new(&claims);
    let answer = all.ask(&viewer, |claim| claim.value == HEAVY);
    let bytes = scene::bytes(&answer);
    let mut line = of_label(&answer.rights);
    line.push(number("yes", answer.counted.yes));
    line.push(number("asked", answer.counted.asked));
    line.push(number("bytes", bytes.len()));
    line.push(text("answer", Digest32::of_content(&bytes)));
    line
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (what, rest) = args
        .split_first()
        .map_or(("", &[][..]), |(what, rest)| (what.as_str(), rest));
    let said = match (what, rest) {
        ("count" | "absence", _) => Some(count(what, rest)),
        ("ask", [tenant]) => Some((ask(tenant, false), None)),
        ("ask", [tenant, planted]) if planted == "--planted" => Some((ask(tenant, true), None)),
        (_, [_, ..]) => sources(what, rest),
        _ => None,
    };
    let Some((mut line, refused)) = said else {
        eprintln!(
            "rights: publish|pack|fit|factor SOURCE... | count|absence [TENANT]... | ask TENANT [--planted]"
        );
        return ExitCode::from(2);
    };
    let exit = refused.as_ref().map_or(0, |refusal| refusal.exit().value());
    if let Some(refusal) = refused {
        line.push(number("code", refusal.code().value()));
        line.push(text("key", refusal.key()));
        line.push(text("what", refusal.what()));
    }
    line.push(number("exit", exit));
    println!("{}", JsonValue::Object(line).render());
    ExitCode::from(exit)
}
