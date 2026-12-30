//! Settled hours as a text, so that a month can begin without settling any: a second time, or in a browser.
//!
//! The first line names the format. Each other line is one setting, its parts behind tabs: the setting, and then either `refused` and the reason, or the heat [J], the
//! power left over [W], the hour's digest, and a part for each stream: `comes` or `leaves`, its name, its enthalpy [J], and its rows. A row is the
//! component's place in the layout and its quanta. The last line is the digest of all the others. Whoever reads the text makes every digest again, so a changed
//! character is found, unless somebody made the digests for it too: the text proves nothing about who settled the hours.

use super::*;
use forl_flowsheet::network::ComponentIx;

const FORMAT: &str = "forl.refinery-month.hours.v1";
const END: &str = "digest\t";

impl Works {
    /// Every setting that runs, of all that were settled so far.
    pub fn known(&self) -> Vec<(Setting, Arc<Hour>)> {
        let book = self.book.lock().unwrap();
        let runs = book
            .iter()
            .filter_map(|(setting, hour)| Some((*setting, hour.as_ref().ok()?.clone())));
        runs.collect()
    }

    /// Every hour that was settled or refused so far, for [`Works::kept`].
    pub fn keep(&self) -> Result<String, String> {
        let mut out = format!("{FORMAT}\n");
        for (setting, answer) in &*self.book.lock().unwrap() {
            out += &self.line(*setting, answer)?;
        }
        let digest = Digest32::of(FORMAT, out.as_bytes());
        Ok(out + &format!("{END}{digest}\n"))
    }

    /// Which settings somebody can run here: any that can be settled, or none but those of a text.
    pub fn knows(&self) -> Result<String, String> {
        if self.settles() {
            return Ok("settles any setting".into());
        }
        self.keep()
    }

    /// The line of one setting.
    pub fn line(&self, setting: Setting, answer: &Answer) -> Result<String, String> {
        let parts = match answer {
            Err(why) => vec!["refused".into(), why.to_string()],
            Ok(hour) => {
                let mut parts = vec![
                    hour.heat_j.to_string(),
                    hour.left_w.to_string(),
                    hour.digest.to_string(),
                ];
                for (side, streams) in [("comes", &hour.comes), ("leaves", &hour.leaves)] {
                    for named in streams {
                        parts.push(format!("{side}|{}", self.line_of(named)?));
                    }
                }
                parts
            }
        };
        Ok(format!("{setting}\t{}\n", parts.join("\t")))
    }

    fn line_of(&self, (name, stream): &Named) -> Result<String, String> {
        if !stream.inventory.traces().is_empty() {
            return Err(format!(
                "{name} has traces, and the text has no place for them"
            ));
        }
        let joules = stream.flow_enthalpy_on(self.basis.caloric.reference());
        let joules = joules.map_err(|error| format!("{name}: {error:?}"))?;
        let rows = stream.inventory.rows().iter().map(|(ix, amount)| {
            let quanta = match amount {
                MaterialAmount::Species { umol, carry_nmol } => format!("{umol},{carry_nmol}"),
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    let umol = bulk_umol.map(|umol| umol.to_string());
                    format!("{},{ash_ug}", umol.join(","))
                }
            };
            format!("{}:{quanta}", ix.0)
        });
        let rows = rows.collect::<Vec<_>>().join(" ");
        Ok(format!("{name}|{joules}|{rows}"))
    }

    /// A refinery that knows the hours of such a text and can settle no other.
    pub fn kept(text: &str) -> Result<Self, String> {
        let lines = text.strip_prefix(FORMAT);
        let lines = lines.and_then(|rest| rest.strip_prefix('\n'));
        let lines = lines.ok_or(format!("the first line is not {FORMAT}"))?;
        let end = text.rfind(&format!("\n{END}"));
        let end = end.ok_or("the last line is no digest")? + 1;
        let digest = Digest32::of(FORMAT, &text.as_bytes()[..end]);
        if text[end..].trim_end() != format!("{END}{digest}") {
            return Err("the text is not the one that its digest names".into());
        }
        let basis = site::basis();
        let mut book = BTreeMap::new();
        for line in lines[..end - FORMAT.len() - 1].lines() {
            let (setting, answer) = answer(&basis, line)
                .map_err(|why| format!("{why}: {}", line.split('\t').next().unwrap_or(line)))?;
            if book.insert(setting, answer).is_some() {
                return Err(format!("{setting} stands there twice"));
            }
        }
        if !matches!(book.get(&Setting::USUAL), Some(Ok(_))) {
            return Err("the usual hour is missing".into());
        }
        Ok(Self {
            basis,
            built: None,
            opens: Setting::USUAL,
            usual: OnceLock::new(),
            size: Size::USUAL,
            terms: OnceLock::new(),
            book: Mutex::new(book),
        })
    }
}

fn answer(basis: &Basis, line: &str) -> Result<(Setting, Answer), String> {
    let mut parts = line.split('\t');
    let mut part = || parts.next().ok_or("a part is missing");
    let setting = super::super::outside::setting(part()?)?;
    let first = part()?;
    if first == "refused" {
        return Ok((setting, Err(part()?.into())));
    }
    let (heat_j, left_w) = (number(first)?, number(part()?)?);
    let digest: Digest32 = number(part()?)?;
    let (mut comes, mut leaves) = (Vec::new(), Vec::new());
    for stream in parts {
        let (side, stream) = stream.split_once('|').ok_or("a stream without a side")?;
        let side = match side {
            "comes" => &mut comes,
            "leaves" => &mut leaves,
            _ => return Err(format!("no side is called {side}")),
        };
        side.push(named_stream(basis, stream)?);
    }
    let hour = Hour::of(basis, setting, comes, leaves, heat_j, left_w)?;
    match hour.digest == digest {
        true => Ok((setting, Ok(Arc::new(hour)))),
        false => Err("the hour is not the one that its digest names".into()),
    }
}

fn named_stream(basis: &Basis, text: &str) -> Result<Named, String> {
    let [name, joules, rows] = text.split('|').collect::<Vec<_>>()[..] else {
        return Err("a stream has a name, an enthalpy and rows".into());
    };
    let rows = rows.split_whitespace().map(|row| {
        let (ix, quanta) = row.split_once(':').ok_or("a row without a place")?;
        let quanta: Vec<i64> = quanta.split(',').map(number).collect::<Result<_, _>>()?;
        let amount = match quanta[..] {
            [umol, carry] => MaterialAmount::Species {
                umol,
                carry_nmol: i16::try_from(carry).map_err(|_| "a carry of a whole micromole")?,
            },
            [c, h, s, n, o, ni, v, ash_ug] => MaterialAmount::Attributed {
                bulk_umol: [c, h, s, n, o, ni, v],
                ash_ug,
            },
            _ => return Err("a row has two quanta or eight".into()),
        };
        Ok((ComponentIx(number(ix)?), amount))
    });
    let rows = rows.collect::<Result<Vec<_>, String>>()?;
    let inventory = StreamInventory::new(&basis.layout, rows, []);
    let joules = number(joules)?;
    let nothing = TotalEnthalpy::sum(basis.caloric.reference(), &[]);
    let enthalpy = nothing.and_then(|nothing| nothing.add_heat(joules));
    let stream = ProcessStream {
        inventory: inventory.map_err(|error| format!("{name}: {error:?}"))?,
        enthalpy: enthalpy.map_err(|error| format!("{name}: {error:?}"))?,
    };
    // A program reads one such text, so its few names may stay for good.
    Ok((name.to_string().leak(), stream))
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{text} is no such number"))
}
