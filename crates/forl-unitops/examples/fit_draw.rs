//! Fit a CDU recovery card from component rates and pre-evaluated odds on stdin.
//!
//! numbers: none (they come from standard input)
use forl_stream::ComponentIx;
use forl_unitops::cdu::{Draw, FeedAccount};
use forl_unitops::draw::{DrawFeed, fit_draw};
use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

const USAGE: &str = "fit_draw <off-gas|naphtha|kerosene|diesel|ago> <requested-rate> <tolerance>\n\
    Read component,rate,odds_numerator,odds_denominator CSV from stdin, in increasing component order.";

fn read_feed(input: impl BufRead) -> Result<Vec<DrawFeed>, String> {
    let mut lines = input.lines();
    let header = lines.next().transpose().map_err(|e| e.to_string())?;
    if header.as_deref() != Some("component,rate,odds_numerator,odds_denominator") {
        return Err(USAGE.to_owned());
    }
    let mut feed = Vec::new();
    for (i, line) in lines.enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let error = || format!("line {} requires four unsigned decimal integers", i + 2);
        let mut fields = line.split(',').map(str::trim);
        let row = DrawFeed {
            component: ComponentIx(
                fields
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(error)?,
            ),
            rate: fields
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(error)?,
            odds_numerator: fields
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(error)?,
            odds_denominator: fields
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(error)?,
        };
        if fields.next().is_some() {
            return Err(error());
        }
        feed.push(row);
    }
    Ok(feed)
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let outlet = match args.next().as_deref() {
        Some("off-gas") => Draw::OffGas,
        Some("naphtha") => Draw::Naphtha,
        Some("kerosene") => Draw::Kerosene,
        Some("diesel") => Draw::Diesel,
        Some("ago") => Draw::AtmosphericGasOil,
        _ => return Err(USAGE.to_owned()),
    };
    let mut rate = || {
        args.next()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(|| USAGE.to_owned())
    };
    let requested = rate()?;
    let tolerance = rate()?;
    if args.next().is_some() {
        return Err(USAGE.to_owned());
    }
    let feed = read_feed(io::stdin().lock())?;
    let fit = fit_draw(outlet, &feed, requested, tolerance, 32)
        .map_err(|e| format!("draw refused: {e:?}"))?;
    eprintln!(
        "requested={} achieved={} iterations={}",
        requested, fit.achieved_rate, fit.iterations
    );
    let mut output = io::BufWriter::new(io::stdout().lock());
    let header = "component,off_gas,naphtha,kerosene,diesel,atmospheric_gas_oil,atmospheric_residue,sour_water";
    writeln!(output, "{header}").map_err(|e| e.to_string())?;
    for (account, w) in fit.card_rows() {
        let FeedAccount::Component(ix) = account else {
            return Err("unexpected non-component recovery".to_owned());
        };
        writeln!(
            output,
            "{},{},{},{},{},{},{},{}",
            ix.0, w[0], w[1], w[2], w[3], w[4], w[5], w[6]
        )
        .map_err(|e| e.to_string())?;
    }
    output.flush().map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    eprintln!("lane=synthetic gate_eligible=false");
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
