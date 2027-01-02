//! Why an ingest step refused. forl-ingest raises §60.9 rows 506, 510, 511 and 902 itself. It relays 505 and 506 from
//! forl-store, 508, 514 and 915 from forl-src, and 903 and 919 from forl-runtime, each with its own raise site. There is no silent fallback (INV-DATA-02):
//! wrong catalogue, wrong digest, missing input and lookahead are different codes with different owners.

use crate::ParserId;
use forl_claim::ClaimError;
use forl_runtime::BudgetError;
use forl_src::{
    CatalogueChanged, Refusal, RefusalAdapterError, RightsRefusal, SourceId, StampError,
    TermsChanged, UseRefusal, UtcInstant,
};
use forl_store::StoreError;
use std::fmt;

#[derive(Debug)]
pub enum IngestError {
    /// 506: a named input is missing or unreadable. No empty stand-in is substituted.
    InputMissing { input: String, detail: String },
    /// 902: the bytes are not the parser's declared format, or their header names a column the schema does not
    /// declare or omits one it requires. There is no fallback parser.
    SchemaUnsupported { parser: ParserId, detail: String },
    /// 511: an identifier cell that is not its original strict text (RR5 §8.1).
    IdentifierNotStrict {
        column: String,
        record: usize,
        cell: String,
        detail: &'static str,
    },
    /// 510 `observation`: every observed vintage of the source becomes available after the cutoff.
    Lookahead {
        source: SourceId,
        t_dec: UtcInstant,
        next_available: UtcInstant,
    },
    /// 510 `vintage_not_observed`: the vintage a read needs was never observed in these bytes (FE-37; §49.6). Either a
    /// payload does not match the release evidence it claims, or a `ReconstructedLatest` stands where only an
    /// `ObservedPayload` was knowable, or no vintage meets the read's selection mode.
    VintageNotObserved { source: SourceId, detail: String },
    /// forl-runtime's 919 for a job without a declared budget, or its 903 for one that has used up its attempts, relayed.
    /// The end of the declared time has no row in the catalogue of refusals.
    Budget(BudgetError),
    /// forl-src's 915: the job was written for another source catalogue, relayed.
    Catalogue(CatalogueChanged),
    /// forl-src's 508 for an uncatalogued source, relayed.
    Rights(RightsRefusal),
    /// forl-src's 508 `use_grant_missing` or `use_action_not_granted`, or its 514 for grants the changed terms
    /// suspended, relayed.
    Use(UseRefusal),
    /// forl-src's 514: the terms page no longer hashes to the digest the row was classified against.
    Terms(TermsChanged),
    /// forl-store's refusals, relayed: 505 for a tampered blob, 506 for a missing one, 502 for a stale anchor.
    Store(StoreError),
    /// forl-claim's refusals of a forecast, relayed: 213 for one that cannot be scored, 510 for one that came too late.
    Claim(ClaimError),
    /// Not a refusal: the catalogue row publishes no data, so it has no rights to label a vintage with.
    NoData { source: SourceId },
    /// Not a refusal: a caller defect, such as a vintage id reused for other bytes, a correction naming an unknown
    /// vintage, a world lane on public data, or a payload passed with another payload's receipt.
    Misuse { detail: String },
    /// Not a refusal: an observation stamp the caller's period makes invalid.
    Stamp(StampError),
    /// 506: a parser author's read outside the authoring view. The payload is withheld by the stratum-3b seal, or the
    /// view does not hold that locator or blob (BD-345's leakage probe).
    OutsideAuthoringView { asked: String },
    /// Not a refusal: a seal that does not count, or whose unseal check failed. Its family is a stratum-3b gap.
    SealInvalid { detail: String },
}

impl IngestError {
    /// The registered refusal, or `None` for an error with no catalogue row (a caller defect or an unclassified
    /// storage failure). `None` never means success.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RefusalAdapterError> {
        let what = self.to_string();
        let refusal = match self {
            Self::InputMissing { .. } | Self::OutsideAuthoringView { .. } => {
                Refusal::new(506, None, "forl-ingest", what)?
            }
            Self::SchemaUnsupported { .. } => Refusal::new(902, None, "forl-ingest", what)?,
            Self::IdentifierNotStrict { .. } => Refusal::new(511, None, "forl-ingest", what)?,
            Self::Lookahead { .. } => Refusal::new(510, Some("observation"), "forl-ingest", what)?,
            Self::VintageNotObserved { .. } => {
                Refusal::new(510, Some("vintage_not_observed"), "forl-ingest", what)?
            }
            Self::Budget(error) => return Ok(error.refusal().cloned()),
            Self::Catalogue(error) => error.to_refusal()?,
            Self::Rights(error) => error.to_refusal()?,
            Self::Use(error) => error.to_refusal()?,
            Self::Terms(error) => error.to_refusal()?,
            Self::Store(error) => return error.to_refusal(),
            Self::Claim(error) => error.refusal()?,
            Self::NoData { .. }
            | Self::Misuse { .. }
            | Self::Stamp(_)
            | Self::SealInvalid { .. } => {
                return Ok(None);
            }
        };
        Ok(Some(refusal))
    }
}

impl fmt::Display for IngestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputMissing { input, detail } => {
                write!(f, "input {input} is missing or unreadable: {detail}")
            }
            Self::SchemaUnsupported { parser, detail } => {
                write!(f, "parser {parser} does not support this input: {detail}")
            }
            Self::IdentifierNotStrict {
                column,
                record,
                cell,
                detail,
            } => write!(
                f,
                "column {column}, record {record}: identifier cell {cell:?} is not a strict string: {detail}"
            ),
            Self::Lookahead {
                source,
                t_dec,
                next_available,
            } => write!(
                f,
                "{source}: no observed vintage is available at {} ns; the next becomes available at {} ns",
                t_dec.0, next_available.0
            ),
            Self::VintageNotObserved { source, detail } => write!(f, "{source}: {detail}"),
            Self::Budget(error) => write!(f, "{error}"),
            Self::Catalogue(error) => write!(f, "{error}"),
            Self::Rights(error) => write!(f, "{error}"),
            Self::Use(error) => write!(f, "{error}"),
            Self::Terms(error) => write!(f, "{error}"),
            Self::Store(error) => write!(f, "{error}"),
            Self::Claim(error) => write!(f, "{error}"),
            Self::NoData { source } => write!(
                f,
                "{source} is a no-data catalogue row, with no rights to label a vintage with"
            ),
            Self::Misuse { detail } => write!(f, "ingest misuse: {detail}"),
            Self::Stamp(error) => write!(f, "observation stamp: {error}"),
            Self::OutsideAuthoringView { asked } => write!(
                f,
                "{asked} is outside the authoring view: the stratum-3b seal withholds it, or the view does not hold it"
            ),
            Self::SealInvalid { detail } => write!(f, "seal does not count: {detail}"),
        }
    }
}

impl std::error::Error for IngestError {}
