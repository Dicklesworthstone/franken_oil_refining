//! The registrations in a journal. What is typed is never stored: each replay reads the bytes that the tokens cover once
//! more, checks the tokens and judges both again, so a record says today what it said when it was written, or the journal is refused.

use super::{WK0_FORECAST, Wk0Admission, Wk0Files, Wk0Forecast, frozen_cutoff, parse, unsupported};
use crate::IngestError;
use crate::log::{body_bytes, expect_head, genesis, replay};
use forl_claim::{
    Admission, COMMITMENT_DOMAIN, ClaimError, Commitment, ForecastRegistration,
    ForecastRegistrationId, QuestionRef, ResolutionRule,
};
use forl_src::{
    AxisStamp, Digest32, FORECAST_LEDGER_SCHEMA, ForecastEntry, JsonValue, QuadTemporalStamp,
    RightsLabel, SchemaId, StoredForecast, TimeAxis, UtcInstant,
};
use forl_store::{Anchor, Journal, Metadata};
use std::collections::BTreeMap;

/// A registration that the journal holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptForecast {
    pub anchor: Anchor,
    pub standing: Standing,
    /// It lies in a public commit.
    pub published: bool,
    /// Its bytes and those of its tokens.
    pub stored: StoredForecast,
}

/// What became of a registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    Admitted(ForecastRegistration<UtcInstant>),
    /// It came too late (510), or its contract cannot score it (213). It keeps its place, because the forecast after it
    /// names it, and nothing scores it.
    Refused {
        id: ForecastRegistrationId,
        commitment: Commitment<UtcInstant>,
        proven: UtcInstant,
        why: ClaimError,
    },
}

impl KeptForecast {
    #[must_use]
    pub const fn id(&self) -> ForecastRegistrationId {
        match &self.standing {
            Standing::Admitted(registration) => registration.id(),
            Standing::Refused { id, .. } => *id,
        }
    }

    #[must_use]
    pub const fn commitment(&self) -> &Commitment<UtcInstant> {
        match &self.standing {
            Standing::Admitted(registration) => registration.commitment(),
            Standing::Refused { commitment, .. } => commitment,
        }
    }

    #[must_use]
    pub const fn proven(&self) -> UtcInstant {
        match &self.standing {
            Standing::Admitted(registration) => registration.proven(),
            Standing::Refused { proven, .. } => *proven,
        }
    }

    /// The rule of `forecasts/wk0/format.json`: in time, two independent receipts, and a public commit.
    #[must_use]
    pub fn counts(&self) -> bool {
        matches!(&self.standing, Standing::Admitted(registration) if registration.counts() && self.published)
    }
}

/// The forecasts of a journal in the order in which they were registered. Nothing changes or removes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForecastLedger {
    watermark: Anchor,
    documents: BTreeMap<Digest32, Vec<u8>>,
    kept: Vec<KeptForecast>,
    at: BTreeMap<ForecastRegistrationId, usize>,
}

impl ForecastLedger {
    /// Read the journal up to and with `through`.
    ///
    /// # Errors
    ///
    /// What [`Self::register`] refuses, and forl-store's 505 and 506 for bytes that are damaged or gone.
    pub fn rebuild(journal: &mut Journal, through: Anchor) -> Result<Self, IngestError> {
        let mut state = Self {
            watermark: genesis(),
            documents: BTreeMap::new(),
            kept: Vec::new(),
            at: BTreeMap::new(),
        };
        state.catch_up(journal, through)?;
        Ok(state)
    }

    #[must_use]
    pub const fn watermark(&self) -> Anchor {
        self.watermark
    }

    #[must_use]
    pub fn forecasts(&self) -> &[KeptForecast] {
        &self.kept
    }

    #[must_use]
    pub fn get(&self, id: ForecastRegistrationId) -> Option<&KeptForecast> {
        self.at.get(&id).map(|at| &self.kept[*at])
    }

    /// Keep a file that registrations name by its digest. One that is there already is not written again.
    ///
    /// # Errors
    ///
    /// 502 if the head of the journal is not `expected`.
    pub fn keep_document(
        &mut self,
        journal: &mut Journal,
        expected: Anchor,
        bytes: &[u8],
        rights: RightsLabel,
        recorded: UtcInstant,
    ) -> Result<Digest32, IngestError> {
        expect_head(journal, expected)?;
        self.catch_up(journal, expected)?;
        let digest = Digest32::of_content(bytes);
        if !self.documents.contains_key(&digest) {
            // A document is about no time but its own.
            let stamp = stamp((recorded, recorded), recorded, recorded)?;
            let entry = ForecastEntry::Document(bytes.to_vec());
            self.write(journal, expected, &entry, stamp, rights)?;
        }
        Ok(digest)
    }

    /// Write a forecast of week 0 with its tokens behind the others. One that is there already with the same files is not
    /// written again, so a migration can run twice. One that came too late is written too: its [`Standing`] says so.
    ///
    /// # Errors
    ///
    /// 502 if the head of the journal is not `expected`. 902 for bytes that say something else than they should: an
    /// unknown field, a token that is not the verified one, a forecast that does not follow the one before it, one that
    /// replaces none that is there, a baseline that is not there or is about something else. 506 for a document that the ledger does not hold.
    pub fn register(
        &mut self,
        journal: &mut Journal,
        expected: Anchor,
        files: Wk0Files<'_>,
        rights: RightsLabel,
        recorded: UtcInstant,
    ) -> Result<&KeptForecast, IngestError> {
        expect_head(journal, expected)?;
        self.catch_up(journal, expected)?;
        let forecast = Wk0Forecast::read(files.body)?;
        let mut tokens: Vec<_> = files
            .tokens
            .iter()
            .map(|(authority, token)| ((*authority).to_owned(), token.to_vec()))
            .collect();
        tokens.sort();
        let stored = StoredForecast {
            body: files.body.to_vec(),
            reader: WK0_FORECAST.to_string(),
            typed: forecast.commitment.id().0,
            format: files.format,
            envelope: files.envelope.to_vec(),
            tokens,
        };
        if let Some(at) = self.at.get(&forecast.id) {
            if self.kept[*at].stored != stored {
                return Err(unsupported("this forecast is registered with other files"));
            }
        } else {
            let judged = self.judge(expected, stored)?;
            let stamp = stamp(judged.commitment().horizon, judged.proven(), recorded)?;
            let entry = ForecastEntry::Registration(judged.stored);
            self.write(journal, expected, &entry, stamp, rights)?;
        }
        Ok(&self.kept[self.at[&forecast.id]])
    }

    /// Append an entry, once this ledger has taken it as it would when it reads the journal.
    fn write(
        &mut self,
        journal: &mut Journal,
        expected: Anchor,
        entry: &ForecastEntry,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<(), IngestError> {
        let meta = Metadata {
            schema: SchemaId::parse(FORECAST_LEDGER_SCHEMA).expect("constant schema id"),
            stamp,
            rights,
            corrects: None,
        };
        let bytes = entry.encode();
        let mut staged = self.clone();
        staged.take(expected, &meta, &bytes)?;
        let anchor = journal
            .append(expected, meta, &bytes)
            .map_err(IngestError::Store)?;
        if let (ForecastEntry::Registration(_), Some(last)) = (entry, staged.kept.last_mut()) {
            last.anchor = anchor;
        }
        staged.watermark = anchor;
        *self = staged;
        Ok(())
    }

    fn catch_up(&mut self, journal: &mut Journal, through: Anchor) -> Result<(), IngestError> {
        let mut staged = self.clone();
        let from = staged.watermark;
        replay(journal, from, through, |journal, anchor, meta, body| {
            if meta.schema.as_str() == FORECAST_LEDGER_SCHEMA {
                return staged.take(anchor, &meta, &body_bytes(journal, body)?);
            }
            if meta.schema.as_str().starts_with("forl.forecast.ledger.") {
                return Err(unsupported(format!("an entry of {}", meta.schema.as_str())));
            }
            Ok(())
        })?;
        staged.watermark = through;
        *self = staged;
        Ok(())
    }

    /// Take one entry, written or read.
    fn take(&mut self, anchor: Anchor, meta: &Metadata, bytes: &[u8]) -> Result<(), IngestError> {
        let AxisStamp::Utc(when) = &meta.stamp else {
            return Err(unsupported("an entry that is not on the public axis"));
        };
        if meta.corrects.is_some() {
            return Err(unsupported("no entry of this ledger corrects another"));
        }
        match ForecastEntry::decode(bytes).map_err(|error| unsupported(error.to_string()))? {
            ForecastEntry::Document(bytes) => {
                self.documents.insert(Digest32::of_content(&bytes), bytes);
            }
            ForecastEntry::Registration(stored) => {
                let kept = self.judge(anchor, stored)?;
                let said = kept.commitment();
                if when.valid() != said.horizon || when.available() != kept.proven() {
                    return Err(unsupported("the journal dates this forecast otherwise"));
                }
                if when.recorded() < kept.proven() {
                    return Err(unsupported("recorded before the forecast was there"));
                }
                if let ResolutionRule::Release { source, .. } = &said.resolution
                    && !meta.rights.sources.contains(source)
                {
                    let detail = format!("the rights label does not carry {source}");
                    return Err(unsupported(detail));
                }
                self.at.insert(kept.id(), self.kept.len());
                self.kept.push(kept);
            }
        }
        Ok(())
    }

    fn document(&self, digest: Digest32, what: &str) -> Result<&[u8], IngestError> {
        let missing = || IngestError::InputMissing {
            input: format!("{what} {digest}"),
            detail: "the ledger does not hold it".into(),
        };
        self.documents
            .get(&digest)
            .map(Vec::as_slice)
            .ok_or_else(missing)
    }

    /// Read a registration from its bytes and judge it behind those that are there.
    fn judge(&self, anchor: Anchor, stored: StoredForecast) -> Result<KeptForecast, IngestError> {
        if stored.reader != WK0_FORECAST.to_string() {
            return Err(unsupported(format!("read by {}", stored.reader)));
        }
        let Wk0Forecast {
            id,
            commitment,
            first_available,
        } = Wk0Forecast::read(&stored.body)?;
        stored
            .typed
            .verify(COMMITMENT_DOMAIN, &commitment.canonical_bytes())
            .map_err(|error| IngestError::Claim(ClaimError::from(error)))?;

        let format = self.document(stored.format, "the ledger's format")?;
        let before = match self.kept.last() {
            Some(last) => last.id().0,
            None => first_link(format)?,
        };
        if commitment.chain_prev != before {
            return Err(unsupported("it does not follow the forecast before it"));
        }
        for (kind, beside) in &commitment.beside {
            let there = self.get(*beside).map(KeptForecast::commitment);
            let same = there.is_some_and(|other| {
                // A forecast that has baselines of its own is none, though it names the kind.
                other.beside.is_empty()
                    && other.baseline == *kind
                    && other.question == commitment.question
                    && other.observable == commitment.observable
                    && other.horizon == commitment.horizon
            });
            if !same {
                return Err(unsupported(format!(
                    "no baseline {kind:?} stands beside it"
                )));
            }
        }

        // A correction is a forecast of its own that names the one it corrects. Nobody corrects somebody else.
        if let Some(prior) = commitment.replaces {
            let prior = self.get(prior).map(KeptForecast::commitment);
            let own = prior.is_some_and(|prior| {
                prior.author == commitment.author && prior.question == commitment.question
            });
            if !own {
                return Err(unsupported(
                    "it replaces no forecast of its author on this question",
                ));
            }
        }

        let tokens = stored.tokens.iter();
        let tokens: Vec<_> = tokens.map(|(n, t)| (n.as_str(), t.as_slice())).collect();
        let files = Wk0Files {
            body: &stored.body,
            envelope: &stored.envelope,
            tokens: &tokens,
            format: stored.format,
        };
        let Wk0Admission {
            receipts,
            published,
        } = Wk0Admission::read(format, files)?;
        let QuestionRef::Public { frozen, .. } = &commitment.question else {
            return Err(unsupported("a slot of the gym in the public ledger"));
        };
        let questions = self.document(*frozen, "the question set")?;
        let known = Admission {
            cutoff: frozen_cutoff(questions, &commitment)?,
            first_available,
            published,
        };
        let proven = commitment.proven_by(&receipts);
        let said = commitment.clone();
        let standing = match ForecastRegistration::admit_projected(id, commitment, receipts, &known)
        {
            Ok(registration) => Standing::Admitted(registration),
            Err(why) => Standing::Refused {
                id,
                commitment: said,
                proven,
                why,
            },
        };
        Ok(KeptForecast {
            anchor,
            standing,
            published,
            stored,
        })
    }
}

/// What the first registration names as the one before it.
fn first_link(format: &[u8]) -> Result<Digest32, IngestError> {
    let format = parse(format)?;
    let text = format.get("genesis").and_then(JsonValue::as_str);
    text.and_then(|text| text.strip_prefix("blake3:")?.parse().ok())
        .ok_or_else(|| unsupported("the format names no genesis"))
}

fn stamp(
    valid: (UtcInstant, UtcInstant),
    available: UtcInstant,
    recorded: UtcInstant,
) -> Result<AxisStamp, IngestError> {
    QuadTemporalStamp::new(TimeAxis::Utc, valid, None, available, recorded, None)
        .map(AxisStamp::Utc)
        .map_err(IngestError::Stamp)
}
