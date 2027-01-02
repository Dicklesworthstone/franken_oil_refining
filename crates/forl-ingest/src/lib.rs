//! `forl-ingest` (V, M0; Fenceline): the ingest framework every public-data family parser builds on (BD-062; §49.4,
//! §49.6, §49.9; FE-02, FE-05, FE-06, FE-37).
//!
//! - the fetch run: terms page, publisher and mirrors, on the job's declared budget (919), with the key out of sight;
//! - strict-string identifiers (511);
//! - schema-versioned RFC 4180 tables (902), with no fallback parser;
//! - payload vintages bound to release evidence by digest, with republication and correction;
//! - the as-known confirmation and exploratory reads (510 `observation` and `vintage_not_observed`);
//! - stamping with vintage, `QuadTemporalStamp<UtcInstant>`, lane, evidence class and rights label;
//! - the admission pipeline over forl-src's catalogue and use grants (508, 514) and forl-store's CAS and journal
//!   (505, 506), with the quarantine branch terminal;
//! - provisional, self-contained durable captures and vintage-ledger replay, with
//!   independent decision-time and journal-recording cutoffs;
//! - verified historical table queries that compose those cutoffs, exact parser
//!   identity, affirmative Analyze grants, retained rights and capture provenance;
//! - the forecast ledger (BD-049): week 0's registrations in the journal, read and admitted from their bytes again;
//! - a verifier of RFC 3161 time stamps (BD-049), which can only take away what `openssl ts` accepted;
//! - the stratum-3b holdout seal (BD-345): listed and sealed-hash partitions, custody and authoring stores, the
//!   authoring view with its leakage probe, gap reports and the two-TSA validity rule.
//!
//! `CONTRACT.md` has the detail.
#![forbid(unsafe_code)]

mod admit;
mod curl;
mod durable;
mod error;
mod fetch;
mod forecast_ledger;
mod holdout;
mod id;
mod keys;
mod log;
mod observe;
mod rfc3161;
mod schedule;
mod table;
mod vintage;

pub use admit::{
    Admitted, FetchPermit, Fetched, Gatekeeper, QuarantineReceipt, StoredPayload, Stores, UseScope,
    read_input,
};
pub use curl::Curl;
pub use durable::{
    AnalysisUse, AnalyzedCapture, CaptureProof, DurableCapture, DurableRecorded,
    DurableVintageLedger, ObservationFields, ObservationQuery, ObservationRead,
    ObservationReadContext,
};
pub use error::IngestError;
pub use fetch::{
    Answer, Asked, Attempt, Fetch, FetchJob, Fetching, KEY, Mirror, Outside, Request, Said, fetch,
};
pub use forecast_ledger::{
    ForecastLedger, KeptForecast, Standing, WK0_FORECAST, Wk0Admission, Wk0Files, Wk0Forecast,
    frozen_cutoff,
};
pub use holdout::{
    AuthoringView, DEFAULT_WITHHELD_PER_MILLE, HOLDOUT_SPLITTER, HoldoutPayload, HoldoutStores,
    Manifest, ManifestEntry, Partition, PartitionRule, SealOutcome, SealRecord, SealSalt, SealSpec,
    Sealed, StratumGap, TimestampPolicy, TimestampReceipt, Withholding, seal, universe,
    verify_unseal,
};
pub use id::{Cell, ExternalId, IdCharset, IdShape, IdWidth, StrictIdError};
pub use keys::KeyStore;
pub use observe::{ObservationSpec, PublicObservation, canonical_digest, observe};
pub use rfc3161::{NoTimeStamp, TIME_STAMP_VERIFIER, TimeStamp, check_time_stamp};
pub use schedule::IngestSchedule;
pub use table::{Column, ColumnKind, ParserId, Record, Table, TableSchema};
pub use vintage::{
    AvailabilityBasis, AvailabilityEvidence, AvailabilityInterval, ExploratoryRead, FetchReceipt,
    FetchSpec, IngestVintage, PayloadKind, ReceiptRef, Recorded, ReleaseBasis, ReleaseEvidence,
    SelectionMode, VintageLedger,
};
