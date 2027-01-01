//! Brings one observed tank of oil to its net standard volume (BD-044, plan §20.5), by the public equation for crude oil or
//! by the operator's own table:
//!
//! `standard_volume TOV_BBL FREE_WATER_BBL DEGF KG_M3_AT_60F PSI SW_PER_10000 [--ticket] [--table FILE --digest HEX [--fixture]]`
//!
//! `--ticket` asks for custody grade. HEX is the BLAKE3 that was noted when the table was installed, and `--fixture` says
//! that the table is made up. No other file is read, and none is looked for. The equation leaves pressure out, so without a
//! table PSI is 0.
//!
//! Prints the volumes as one line of JSON. Exits: 0 delivered as asked; 3 delivered without custody grade though a ticket was
//! asked for (209), or refused; 5 the table's file cannot be read; 2 anything else.
#![forbid(unsafe_code)]

use forl_qty::*;
use forl_types::{Digest32, LicenceObligationId, Refusal, RightsLabel};
use std::num::NonZeroU128;
use std::process::exit;

const BBL: i128 = 1_000_000;
const STD: StdTemp = StdTemp::Std60F;

fn stop(code: i32, what: String) -> ! {
    eprintln!("standard_volume: {what}");
    exit(code)
}

fn number<T: std::str::FromStr>(text: &str) -> T {
    let bad = || stop(2, format!("{text} is no such number"));
    text.parse().unwrap_or_else(|_| bad())
}

fn card(id: &str, method: VcfMethod, psi: f64) -> Result<VcfRuleCard, QtyError> {
    let ends = [(0.0, 300.0), (610.0, 1_075.0), (0.0, psi)];
    let inputs = VCF_INPUTS.into_iter().zip(ends);
    let ranges = inputs.map(|((input, unit), (from, to))| ValidRange::new(input, unit, from, to));
    let hundredths = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 10_000,
        at: RoundingPoint::CustodyTicket,
    };
    VcfRuleCard::new(
        VcfRuleId::parse(id)?,
        method,
        STD,
        ValidityBox::new(ranges.collect::<Result<_, _>>()?)?,
        hundredths,
        StandardRef::new("FORL's plan", "2026", "§20.5")?,
        RightsLabel::default(),
    )
}

struct Table {
    bytes: Vec<u8>,
    digest: Digest32,
    scope: TableScope,
}

fn net_volume(
    figures: &[&str; 6],
    ticket: bool,
    table: Option<&Table>,
) -> Result<(BasisVolumeAmount, StandardVolume, StandardVolume), QtyError> {
    let t_obs = ObservedTemp::from_fahrenheit(number(figures[2]))?;
    let basis = VolumeBasis::new(VolumeStage::Tov { t_obs }, Ideality::Measured);
    let barrels = |text| Amount::new(number::<i128>(text).saturating_mul(BBL));
    let tov = BasisVolumeAmount::new(barrels(figures[0]).value(), basis);
    let gov = to_gov(&tov, barrels(figures[1]))?;
    let kg_m3 = MeasureUnitId::parse("kg/m3")?;
    let seen = Observed {
        gov: gov.clone(),
        density_60: Quantity::new(number(figures[3]), kg_m3, NoBasis)?,
        gauge_psi: number(figures[4]),
        shell: Rational::from_int(1),
    };
    let form = VcfForm::crude(0.0);
    let open = card("vcf:open:crude", VcfMethod::PublicEquation { form }, 0.0)?;
    let convention = if ticket {
        ReportingConvention::CustodyTicket {
            rounding: open.rounding(),
        }
    } else {
        ReportingConvention::Internal
    };
    let hook = UserTableHookId::parse("site:table")?;
    let method = VcfMethod::LicensedTableHook { hook: hook.clone() };
    let site = card("vcf:site:table", method, 1_500.0)?;
    let receipt = table.map(|table| TableReceipt {
        hook,
        card: site.id().clone(),
        licence: LicenceObligationId::parse("lic:site-table").expect("an id"),
        scope: table.scope,
        table: table.digest,
    });
    let licensed = table
        .zip(receipt.as_ref())
        .map(|(table, receipt)| Licensed {
            card: &site,
            receipt,
            bytes: &table.bytes,
        });
    let scope = table.map_or(TableScope::Production, |table| table.scope);
    let gsv = to_gsv(&seen, &convention, scope, &open, licensed.as_ref())?;
    let per_10000 = NonZeroU128::new(10_000).expect("not zero");
    let nsv = gsv.net(Rational::new(number(figures[5]), per_10000))?;
    Ok((gov, gsv, nsv))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut rest: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |name: &str| {
        let at = rest.iter().position(|arg| *arg == name);
        at.map(|at| rest.remove(at)).is_some()
    };
    let (ticket, fixture) = (flag("--ticket"), flag("--fixture"));
    let (figures, table) = match rest[..] {
        [a, b, c, d, e, f] => ([a, b, c, d, e, f], None),
        [a, b, c, d, e, f, "--table", file, "--digest", hex] => {
            let bytes = std::fs::read(file).unwrap_or_else(|e| stop(5, format!("{file}: {e}")));
            let digest = hex.parse();
            let digest = digest.unwrap_or_else(|e| stop(2, format!("--digest {hex}: {e}")));
            let scope = if fixture {
                TableScope::Fixture
            } else {
                TableScope::Production
            };
            let table = Table {
                bytes,
                digest,
                scope,
            };
            ([a, b, c, d, e, f], Some(table))
        }
        _ => stop(2, "see the top of its source for the arguments".into()),
    };
    let (gov, gsv, nsv) = net_volume(&figures, ticket, table.as_ref()).unwrap_or_else(|error| {
        let code = Refusal::try_from(&error).map(|refusal| refusal.code().value());
        match code {
            Ok(code) => stop(3, format!("{code}: {error}")),
            Err(_) => stop(2, error.to_string()),
        }
    });
    let (custody, table, reason) = match gsv.custody() {
        CustodyStatus::CustodyGrade { table, scope, .. } => (
            format!("custody grade, {scope:?}"),
            table.to_string(),
            String::new(),
        ),
        CustodyStatus::NonCustody { reason } => {
            ("non-custody".into(), String::new(), reason.to_string())
        }
    };
    let refusal = gsv.refusal().map_or(0, |refusal| refusal.code().value());
    let licences = gsv.rights().licences.iter().map(|l| l.as_str());
    let shown = serde_json::json!({
        "card": gsv.card().as_str(),
        "gov_ubbl": gov.amount.value().to_string(),
        "gsv_ubbl": gsv.volume().amount.value().to_string(),
        "nsv_ubbl": nsv.volume().amount.value().to_string(),
        "custody": custody,
        "table": table,
        "licences": licences.collect::<Vec<_>>(),
        "reason": reason,
        "refusal": refusal,
    });
    println!("{shown}");
    if refusal != 0 {
        exit(3);
    }
}
