//! One fetch, from the question whether it may run to the stored bytes (§49.4 steps 1 to 6).
//!
//! [`fetch`] asks in this order, and stops at the first no:
//! 1. the job has a budget (919) and was written for the catalogue that is loaded (915);
//! 2. the source has a row, and a grant permits `Fetch` (508);
//! 3. the address is on a host that the row names, and its key is in the key store (506);
//! 4. the terms page is the one that the row was classified by (514). It is read first, so a source whose terms have
//!    changed is not asked for its data;
//! 5. the payload: the publisher first, then the mirrors in their order;
//! 6. admission by [`Gatekeeper::admit`], with what the mirror's own terms ask for joined to the label.
//!
//! Every request stands in [`Fetching::attempts`], also when the fetch ends in a refusal. No attempt, receipt or error holds
//! a key. This module opens no connection itself: it asks an [`Outside`], and [`crate::Curl`] is the real one.

use crate::IngestError;
use crate::admit::{Admitted, Fetched, Gatekeeper, Stores, UseScope};
use crate::keys::{KeyStore, Secret};
use crate::vintage::{FetchReceipt, FetchSpec};
use forl_runtime::{BudgetLedger, JobBudget};
use forl_src::{
    Digest32, KeyRef, LicenceObligation, RightsLabel, SourceCatalogRow, UtcInstant, check_terms,
};
use std::num::NonZeroU32;

/// The word in an address in whose place the key goes. What is written down keeps the word.
pub const KEY: &str = "{key}";

/// What a fetch needs of the world.
pub trait Outside {
    /// The answer to one GET, whatever its status. A redirect is an answer and is not followed. `Err` says why there is no
    /// answer, and must not repeat the address, which may hold a key.
    fn get(&mut self, request: &Request<'_>) -> Result<Answer, String>;
    fn now(&mut self) -> UtcInstant;
    /// Nanoseconds since this was made, by a clock that never goes back.
    fn elapsed_ns(&mut self) -> u64;
    fn pause(&mut self, seconds: u32);
}

/// It has no `Debug`, because the address may hold a key.
pub struct Request<'a> {
    pub address: &'a str,
    /// An answer that is longer is none.
    pub max_bytes: u64,
    pub max_seconds: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Another place that holds the publisher's bytes, for a publisher that turns programs away.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mirror {
    pub id: String,
    pub address: String,
    /// What the mirror's own terms ask for. It joins the payload's label.
    pub rights: RightsLabel,
}

/// A fetch as somebody orders it.
#[derive(Clone, Debug)]
pub struct FetchJob<'a> {
    pub budget: Option<JobBudget>,
    /// [`forl_src::SourceCatalog::content`] of the catalogue that the job was written for.
    pub catalogue: Digest32,
    /// Its `at` is not read: each decision takes the time at which it is made.
    pub scope: UseScope<'a>,
    /// With [`KEY`] where the key goes, if the source asks for one.
    pub address: &'a str,
    pub terms_page: &'a str,
    /// The digest of the terms page that the row was classified by. `None` is for a row with unverified terms alone.
    pub classified_terms: Option<&'a Digest32>,
    pub mirrors: &'a [Mirror],
    /// The period that the payload describes.
    pub valid: (UtcInstant, UtcInstant),
    /// How often one address is asked while its answer says to come again.
    pub tries: NonZeroU32,
    pub max_bytes: u64,
}

/// Which address was asked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Asked {
    Terms,
    Publisher,
    Mirror(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Said {
    Answer {
        status: u16,
        bytes: u64,
        digest: Digest32,
    },
    Nothing(String),
}

/// One request, for the log.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub asked: Asked,
    /// The address as the job has it, with the word for the key.
    pub address: String,
    pub at: UtcInstant,
    pub said: Said,
}

/// What a fetch brought.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fetch {
    pub receipt: FetchReceipt,
    pub admitted: Admitted,
}

#[derive(Debug)]
pub struct Fetching {
    pub attempts: Vec<Attempt>,
    pub outcome: Result<Fetch, IngestError>,
}

/// Run one job. See the module's head for the order.
pub fn fetch(
    job: &FetchJob<'_>,
    gate: &Gatekeeper<'_>,
    keys: &KeyStore,
    outside: &mut dyn Outside,
    stores: &mut Stores<'_>,
) -> Fetching {
    let mut attempts = Vec::new();
    let outcome = run(job, gate, keys, outside, stores, &mut attempts);
    Fetching { attempts, outcome }
}

fn misuse(detail: impl Into<String>) -> IngestError {
    IngestError::Misuse {
        detail: detail.into(),
    }
}

fn run(
    job: &FetchJob<'_>,
    gate: &Gatekeeper<'_>,
    keys: &KeyStore,
    outside: &mut dyn Outside,
    stores: &mut Stores<'_>,
    attempts: &mut Vec<Attempt>,
) -> Result<Fetch, IngestError> {
    let ledger = BudgetLedger::new(job.budget, 1).map_err(IngestError::Budget)?;
    gate.catalogue
        .require(job.catalogue)
        .map_err(IngestError::Catalogue)?;
    let source = job.scope.source;
    let permit = gate.authorize_fetch(&UseScope {
        at: outside.now(),
        ..job.scope
    })?;
    let row = gate.catalogue.row(source).map_err(IngestError::Rights)?;
    gate.classified(source, job.classified_terms)?;
    let publisher = place(job.address)?;
    if !names(row, publisher) {
        return Err(misuse(format!(
            "the row of {source} names no address at {}://{}",
            publisher.0, publisher.1
        )));
    }
    // A publisher's terms often stand on another host than its data, so the row need not name that one.
    let others = job.mirrors.iter().map(|mirror| mirror.address.as_str());
    for address in others.chain([job.terms_page]) {
        let (scheme, host) = place(address)?;
        if scheme != "https" && !this_machine(host) {
            return Err(misuse(format!("{address} is no https")));
        }
        if address.contains(KEY) {
            return Err(misuse(format!(
                "only the publisher's address gets the key, not {address}"
            )));
        }
    }
    let key = match job.address.matches(KEY).count() {
        0 => None,
        1 => Some(key_of(row)?),
        _ => return Err(misuse("the address has two places for a key")),
    };
    let secret = key.as_ref().map(|key| keys.secret(key)).transpose()?;

    let mut line = Line {
        outside,
        ledger,
        attempts,
        tries: job.tries,
        max_bytes: job.max_bytes,
    };
    let Some((_, page)) = line.ask(Asked::Terms, job.terms_page, None)? else {
        return Err(line.without(&format!("the terms page of {source}")));
    };
    let terms_snapshot = Digest32::of_content(&page);
    check_terms(source, job.classified_terms, &terms_snapshot).map_err(IngestError::Terms)?;

    let mut got = line
        .ask(Asked::Publisher, job.address, secret.as_ref())?
        .map(|answer| (answer, None));
    for mirror in job.mirrors {
        if got.is_some() {
            break;
        }
        got = line
            .ask(Asked::Mirror(mirror.id.clone()), &mirror.address, None)?
            .map(|answer| (answer, Some(mirror)));
    }
    let Some(((status, payload), mirror)) = got else {
        return Err(line.without(&format!("{source} {}", job.scope.vintage)));
    };
    if let Some(secret) = &secret
        && secret.stands_in(&payload)
    {
        return Err(IngestError::InputMissing {
            input: format!("{source} {}", job.scope.vintage),
            detail: "the answer repeats the key, so it cannot be kept".into(),
        });
    }
    let now = line.outside.now();
    let receipt = FetchReceipt::new(
        FetchSpec {
            source: source.clone(),
            route: mirror.map_or(job.address, |mirror| &mirror.address).into(),
            fetched_utc: now,
            http_status: status,
            mirror: mirror.map(|mirror| mirror.id.clone()),
            key_ref: if mirror.is_none() { key } else { None },
            terms_snapshot,
        },
        &payload,
    );
    let admitted = gate.admit(
        permit,
        &UseScope {
            at: now,
            ..job.scope
        },
        &Fetched {
            receipt: &receipt,
            payload: &payload,
            classified_terms: job.classified_terms,
            valid: job.valid,
        },
        stores,
    )?;
    Ok(Fetch {
        receipt,
        admitted: match (admitted, mirror) {
            (Admitted::Stored(stored), Some(mirror)) => {
                Admitted::Stored(stored.joined(&mirror.rights))
            }
            (admitted, _) => admitted,
        },
    })
}

/// The scheme and the host of an address, with its port. Everything that a shell, a log or a config file could read otherwise
/// is refused, and so is a user name, behind which the real host can hide.
fn place(address: &str) -> Result<(&str, &str), IngestError> {
    let wrong = || misuse(format!("{address:?} is no web address"));
    if !address
        .bytes()
        .all(|byte| byte.is_ascii_graphic() && !b"\"\\<>^`".contains(&byte))
    {
        return Err(wrong());
    }
    let (scheme, rest) = address.split_once("://").ok_or_else(wrong)?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let known = host
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b".-:".contains(&byte));
    if !["https", "http"].contains(&scheme) || host.is_empty() || !known {
        return Err(wrong());
    }
    Ok((scheme, host))
}

fn this_machine(host: &str) -> bool {
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    ["127.0.0.1", "localhost"].contains(&name)
}

/// Whether the row writes an address with this scheme and host. Its columns are texts that hold addresses.
fn names(row: &SourceCatalogRow, (scheme, host): (&str, &str)) -> bool {
    let start = format!("{scheme}://");
    ["url", "api_or_download_route"]
        .iter()
        .filter_map(|column| row.csv(column))
        .flat_map(|text| text.split(start.as_str()).skip(1))
        .any(|rest| {
            let end = rest.find(|one: char| !(one.is_ascii_alphanumeric() || ".-:".contains(one)));
            let found = rest[..end.unwrap_or(rest.len())].trim_end_matches(['.', ':']);
            found.eq_ignore_ascii_case(host)
        })
}

fn key_of(row: &SourceCatalogRow) -> Result<KeyRef, IngestError> {
    row.obligations
        .iter()
        .find_map(|one| match one {
            LicenceObligation::KeyRequired(key) => Some(key.clone()),
            _ => None,
        })
        .ok_or_else(|| misuse(format!("the row of {} names no key", row.source_id)))
}

/// The requests of one job, on one budget.
struct Line<'a> {
    outside: &'a mut dyn Outside,
    ledger: BudgetLedger,
    attempts: &'a mut Vec<Attempt>,
    tries: NonZeroU32,
    max_bytes: u64,
}

impl Line<'_> {
    /// The status and the bytes of a 2xx answer, or `None` when this address has none to give. What may pass is asked again,
    /// after 2, 4, 8 … seconds. `Err` is the end of the budget.
    fn ask(
        &mut self,
        asked: Asked,
        address: &str,
        secret: Option<&Secret>,
    ) -> Result<Option<(u16, Vec<u8>)>, IngestError> {
        let whole = match secret {
            Some(secret) => address.replace(KEY, &secret.in_address()),
            None => address.to_owned(),
        };
        for tried in 1..=self.tries.get() {
            let wall = self.ledger.budget().declaration().wall_ns;
            self.spent()?;
            let left = wall.saturating_sub(self.ledger.elapsed_ns());
            let at = self.outside.now();
            let go_on = &mut || false;
            let attempt = self
                .ledger
                .begin_attempt(go_on)
                .map_err(IngestError::Budget)?;
            let answer = self.outside.get(&Request {
                address: &whole,
                max_bytes: self.max_bytes,
                max_seconds: (left / 1_000_000_000).max(1),
            });
            let ended = attempt.finish(self.outside.elapsed_ns());
            let said = match &answer {
                Ok(answer) => Said::Answer {
                    status: answer.status,
                    bytes: answer.body.len() as u64,
                    digest: Digest32::of_content(&answer.body),
                },
                Err(why) => Said::Nothing(why.clone()),
            };
            self.attempts.push(Attempt {
                asked: asked.clone(),
                address: address.to_owned(),
                at,
                said,
            });
            ended.map_err(IngestError::Budget)?;
            let again = match answer {
                Ok(answer) if (200..300).contains(&answer.status) => {
                    return Ok(Some((answer.status, answer.body)));
                }
                Ok(answer) => matches!(answer.status, 408 | 429 | 500 | 502 | 503 | 504),
                Err(_) => true,
            };
            if !again {
                break;
            }
            if tried < self.tries.get() {
                self.outside.pause(2_u32.saturating_pow(tried));
            }
        }
        Ok(None)
    }

    fn spent(&mut self) -> Result<(), IngestError> {
        let elapsed = self.outside.elapsed_ns();
        self.ledger
            .report_elapsed(elapsed)
            .map_err(IngestError::Budget)
    }

    /// 506: nobody gave `input`, with the last word of each address.
    fn without(&self, input: &str) -> IngestError {
        let mut last: Vec<(&Asked, &Said)> = Vec::new();
        for one in self.attempts.iter() {
            if last.last().is_some_and(|(asked, _)| **asked == one.asked) {
                last.pop();
            }
            last.push((&one.asked, &one.said));
        }
        let told: Vec<String> = last
            .iter()
            .map(|(asked, said)| {
                let who = match asked {
                    Asked::Terms => "terms page".to_owned(),
                    Asked::Publisher => "publisher".to_owned(),
                    Asked::Mirror(id) => format!("mirror {id}"),
                };
                match said {
                    Said::Answer { status, .. } => format!("{who}: HTTP {status}"),
                    Said::Nothing(why) => format!("{who}: {why}"),
                }
            })
            .collect();
        IngestError::InputMissing {
            input: input.to_owned(),
            detail: told.join("; "),
        }
    }
}
