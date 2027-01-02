//! `forl refinery sulfur`: one of the two sulfur trains stops, and the crude has to come down until the other takes all hydrogen sulfide.
//!
//! numbers: none (they stand in `forl_archetype::sulfur_trip`)

use super::{Answer, Asked, as_json, as_page, mixture, quoted, refused};
use forl_archetype::choice::Built;
use forl_archetype::flare::Release;
use forl_archetype::sulfur_trip::{FLARED_KG, TRAINS, Trip, trip, usual_load};

pub(super) const WORDS: [&str; 2] = ["--merey", "--json"];

/// What the page shows of both hours, with the names it gives them. `--json` shows all rows.
const SHOWN: [(&str, &str); 2] = [("sulfur_made", "sulfur"), ("power_left", "power left")];

pub(super) fn sulfur(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let (setting, merey) = mixture(asked)?;
    let found = Built::for_leona().and_then(|built| trip(&built, merey, TRAINS - 1));
    let trip = found.map_err(|refusal| refused(refusal, asked.json))?;
    Ok(if asked.json {
        as_json(setting, merey, &json(&trip))
    } else {
        as_page(setting, merey, &page(&trip))
    })
}

fn json(trip: &Trip) -> String {
    let rows = trip.before.rows.iter().map(|(name, before, unit)| {
        let (name, unit, after) = (quoted(name), quoted(unit), trip.after.of(name));
        format!(r#"{{"name":{name},"before":{before},"after":{after},"unit":{unit}}}"#)
    });
    let rows = rows.collect::<Vec<_>>().join(",");
    let minutes = trip.minutes().map_or("null".into(), |one| one.to_string());
    let (crude, least) = (trip.after.hour.crude, trip.after.of("least_crude") / 100.0);
    let (train, flared) = (trip.train_t, trip.flared_kg_h());
    format!(
        r#""trains":{TRAINS},"running":{},"train_t_h":{train},"crude":{crude},"least_crude":{least},"flared_kg_h":{flared},"flare_rule_minutes":{minutes},"flare":{},"rows":[{rows}]"#,
        trip.running,
        trip.release.as_ref().map_or("null".into(), flare)
    )
}

/// The flare in a minute, and what the rule says of a quarter of an hour with its steam, without natural gas and with it.
fn flare(release: &Release) -> String {
    let blocks = [&release.alone, &release.mended].map(|block| {
        let limits = block.limits().map(|one| {
            let [least, most] = one.supported().map(|end| match end.is_finite() {
                true => end.to_string(),
                false => "null".into(),
            });
            let (name, value, holds) = (quoted(one.name), one.value(), one.holds());
            format!(
                r#"{{"name":{name},"value":{value},"least":{least},"most":{most},"holds":{holds}}}"#
            )
        });
        limits.collect::<Vec<_>>().join(",")
    });
    let (gas, [alone, mended]) = (release.gas, blocks);
    format!(
        r#"{{"gas_scf_min":{},"gas_btu_min":{},"steam_scf_min":{},"natural_gas_scf_min":{},"natural_gas_kg_h":{},"without_natural_gas":[{alone}],"with_it":[{mended}]}}"#,
        gas.scf,
        gas.btu,
        release.steam_scf,
        release.along_scf,
        release.along_kg_h()
    )
}

/// Two lines about what the steam leaves of the gas's heat.
fn burns(release: &Release) -> String {
    let zone = release.alone.zone.limit();
    let zone = zone.expect("a release of more than a quarter of an hour");
    let (left, least) = (zone.value(), zone.supported()[0]);
    let gas = release.gas.btu_scf().expect("a release has gas");
    let told = format!(
        "That gas holds {gas:.0} Btu in a cubic foot. A flare with the tip of Detroit's never gets less than {:.0} kg/h of steam, which leaves {left:.0}. ",
        release.steam_kg_h()
    );
    told + &match zone.holds() {
        true => format!("The rule for refineries asks for {least:.0}, so it is kept.\n"),
        false => format!(
            "The rule for refineries\nasks for {least:.0}, so {:.0} kg/h of natural gas have to burn along.\n",
            release.along_kg_h()
        ),
    }
}

fn page(trip: &Trip) -> String {
    let (before, after) = (&trip.before, &trip.after);
    let crude = after.hour.crude;
    let mut told = format!(
        "In that hour one of the refinery's {TRAINS} sulfur trains stops. Both made {:.2} t/h of sulfur, and one alone can make {:.2}.\n",
        before.sulfur_t(),
        trip.train_t,
    );
    told += &match trip.minutes() {
        None => "That is enough, and the crude stays as it is.\n".to_owned(),
        Some(minutes) => format!(
            "The crude has to come down to {:.1}% of the usual. Below {:.1}% the crude tower would weep and the refinery would stop.\nUntil then a flare sends up {:.0} kg/h of sulfur dioxide, and after {minutes:.0} minutes it is the {FLARED_KG} kg at which the rule for flares in the United States asks for the cause.\n",
            100.0 * crude,
            after.of("least_crude"),
            trip.flared_kg_h(),
        ),
    };
    told += &trip.release.as_ref().map_or(String::new(), burns);
    told += &format!("\n{:34}{:>10}{:>10}\n", "", "before", "after");
    // What would stand there as 0.00 is left out. `--json` has it.
    let large = before.rows.iter().filter(|row| row.1 >= 0.005);
    let products = large.filter_map(|row| {
        let name = row.0.strip_prefix("product.")?;
        Some((row.0.as_str(), name.replace('_', " "), row.2))
    });
    let shown = SHOWN.iter().filter_map(|&(name, said)| {
        let row = before.rows.iter().find(|row| row.0 == name)?;
        Some((name, said.to_owned(), row.2))
    });
    for (name, said, unit) in products.chain(shown) {
        told += &format!(
            "  {said:32}{:>10.2}{:>10.2} {unit}\n",
            before.of(name),
            after.of(name)
        );
    }
    told += &format!(
        "\nNobody prints how large the sulfur trains of an invented refinery are. Together they are as full as those of all refineries in the United States were in 2018, {:.0}%.\nThe towers' flows go with the crude, and the reactors stand as they were built. How long it takes to come down is not in it.\n",
        100.0 * usual_load()
    );
    told
}
