//! The admission pipeline (§49.4 steps 1–6; §49.3; INV-DATA-06, INV-DATA-13). The steps run in this order:
//! 1. catalogue lookup (508 `UncataloguedSource`);
//! 2. `use_decision(Fetch)`;
//! 3. the fetch, which is the caller's ([`crate::fetch`] runs all seven steps);
//! 4. the terms-digest compare (514);
//! 5. BLAKE3 of the bytes;
//! 6. `use_decision(Retain)`;
//! 7. the CAS put and the vintage record.
//!
//! A fetch needs the [`FetchPermit`] that steps 1 and 2 issue. A payload retained under a `QuarantineCapture` grant
//! goes to the quarantine store, and the ordinary pipeline ends there (§49.3 rule 2; lead decision P3-L4): no parse,
//! no identifiers, no observation. Only a [`StoredPayload`] can be parsed. It reads its bytes back through CAS, so a
//! tampered blob refuses 505 and a missing one 506, both raised by forl-store.

use crate::IngestError;
use crate::table::{Table, TableSchema};
use crate::vintage::FetchReceipt;
use forl_src::{
    ArtifactType, AxisStamp, Digest32, GrantBasis, GrantContext, QuadTemporalStamp, Revocation,
    RightsLabel, SeriesId, SourceCatalog, SourceId, TenantId, TerritoryId, TimeAxis, UseAction,
    UseDecision, UseGrant, UseGrantId, UsePurpose, UseRequest, UtcInstant, VintageError, VintageId,
    check_terms,
};
use forl_store::{Anchor, CasRef, Journal, StoreError, Vintage};
use std::path::Path;

/// Who asks to use a source vintage, for what, and when.
#[derive(Clone, Copy, Debug)]
pub struct UseScope<'a> {
    pub tenant: &'a TenantId,
    pub source: &'a SourceId,
    pub vintage: &'a VintageId,
    pub purpose: UsePurpose,
    pub at: UtcInstant,
    pub series: Option<&'a SeriesId>,
    pub territory: Option<&'a TerritoryId>,
}

/// What admission consults: the catalogue, the recorded grants and their revocations.
#[derive(Clone, Copy)]
pub struct Gatekeeper<'a> {
    pub catalogue: &'a SourceCatalog,
    pub grants: &'a [UseGrant],
    pub revocations: &'a [Revocation],
}

/// Proof that the catalogue and a `Fetch` decision admitted this fetch. Only [`Gatekeeper::authorize_fetch`] makes
/// one, and [`Gatekeeper::admit`] takes it away: one permit, one payload.
#[derive(Debug, Eq, PartialEq)]
pub struct FetchPermit {
    source: SourceId,
    vintage: VintageId,
    tenant: TenantId,
    grant: UseGrantId,
}

impl FetchPermit {
    /// The grant that permitted the fetch.
    pub fn grant(&self) -> &UseGrantId {
        &self.grant
    }
}

/// The bytes a permitted fetch returned, and what admission checks them against.
#[derive(Clone, Copy, Debug)]
pub struct Fetched<'a> {
    pub receipt: &'a FetchReceipt,
    pub payload: &'a [u8],
    /// The terms-page digest the catalogue row was classified against, or `None` when none is recorded.
    pub classified_terms: Option<&'a Digest32>,
    /// The period the payload describes, for the vintage record's stamp.
    pub valid: (UtcInstant, UtcInstant),
}

/// The analysis store, and the quarantine store that only the rights-review role reads.
pub struct Stores<'a> {
    pub analysis: &'a mut Journal,
    pub quarantine: &'a mut Journal,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Admitted {
    Stored(StoredPayload),
    /// Terminal: the bytes went to the quarantine store only.
    Quarantined(QuarantineReceipt),
}

/// A payload retained for analysis. Parsing starts here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredPayload {
    source: SourceId,
    vintage: VintageId,
    blob: CasRef,
    anchor: Anchor,
    label: RightsLabel,
    receipt: Digest32,
}

impl StoredPayload {
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    pub fn vintage(&self) -> &VintageId {
        &self.vintage
    }

    pub fn blob(&self) -> CasRef {
        self.blob
    }

    /// The vintage record's position in the analysis journal.
    pub fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// The catalogue row's label joined with the retaining grant's output (INV-DATA-07).
    pub fn label(&self) -> &RightsLabel {
        &self.label
    }

    /// The same payload with what `more` asks for, such as the terms of the mirror that it came from.
    pub(crate) fn joined(mut self, more: &RightsLabel) -> Self {
        self.label = RightsLabel::union([&self.label, more]);
        self
    }

    /// The fetch receipt's digest.
    pub fn receipt(&self) -> Digest32 {
        self.receipt
    }

    /// Read the bytes back from the analysis journal's CAS, then parse them with `schema`. A tampered blob refuses
    /// 505 and a missing one 506 (forl-store's), a format outside the schema 902, and an identifier that is not
    /// strict text 511. This storage primitive does not authorize Analyze;
    /// [`crate::DurableVintageLedger::query_observations`] performs the complete
    /// tenant-facing historical read, including a separate Analyze decision.
    pub fn parse(&self, journal: &Journal, schema: &TableSchema) -> Result<Table, IngestError> {
        let bytes = journal
            .blobs()
            .read(self.blob)
            .map_err(|e| IngestError::Store(StoreError::Blob(e)))?;
        schema.parse_csv(&bytes)
    }
}

/// A quarantine capture: the bytes are in the quarantine store, under the grant that admitted them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuarantineReceipt {
    pub source: SourceId,
    pub vintage: VintageId,
    pub blob: CasRef,
    pub anchor: Anchor,
    pub grant: UseGrantId,
    pub receipt: Digest32,
}

impl Gatekeeper<'_> {
    /// Steps 1–2, before any fetch: the source must be catalogued with data, and a grant must permit `Fetch`.
    pub fn authorize_fetch(&self, scope: &UseScope<'_>) -> Result<FetchPermit, IngestError> {
        let row = self
            .catalogue
            .row(scope.source)
            .map_err(IngestError::Rights)?;
        if row.rights().is_none() {
            return Err(IngestError::NoData {
                source: scope.source.clone(),
            });
        }
        let (grant, _) = self.decide(scope, UseAction::Fetch, None)?;
        Ok(FetchPermit {
            source: scope.source.clone(),
            vintage: scope.vintage.clone(),
            tenant: scope.tenant.clone(),
            grant,
        })
    }

    /// The terms page that the row was classified by has to be named, or nothing would be compared with the page of
    /// today. Only a row whose terms nobody has verified has none.
    pub(crate) fn classified(
        &self,
        source: &SourceId,
        named: Option<&Digest32>,
    ) -> Result<(), IngestError> {
        let row = self.catalogue.row(source).map_err(IngestError::Rights)?;
        if named.is_some() || row.terms_unverified() {
            return Ok(());
        }
        Err(IngestError::Misuse {
            detail: format!(
                "{source} is classified, and the fetch does not say by which terms page"
            ),
        })
    }

    /// Steps 4–7 for the bytes a permitted fetch returned.
    pub fn admit(
        &self,
        permit: FetchPermit,
        scope: &UseScope<'_>,
        fetched: &Fetched<'_>,
        stores: &mut Stores<'_>,
    ) -> Result<Admitted, IngestError> {
        let receipt = fetched.receipt;
        if permit.source != *scope.source
            || permit.vintage != *scope.vintage
            || permit.tenant != *scope.tenant
            || receipt.source() != scope.source
        {
            return Err(IngestError::Misuse {
                detail: "the permit, scope and receipt name different sources, vintages or tenants"
                    .into(),
            });
        }
        if Digest32::of_content(fetched.payload) != receipt.bytes()
            || fetched.payload.len() as u64 != receipt.byte_len()
        {
            return Err(IngestError::Misuse {
                detail: "the payload is not the bytes its receipt records".into(),
            });
        }
        let status = receipt.spec().http_status;
        if !(200..300).contains(&status) {
            return Err(IngestError::Misuse {
                detail: format!(
                    "an HTTP {status} response body is not a payload; only a 2xx body is admitted"
                ),
            });
        }
        let terms = receipt.spec().terms_snapshot;
        self.classified(scope.source, fetched.classified_terms)?;
        check_terms(scope.source, fetched.classified_terms, &terms).map_err(IngestError::Terms)?;
        let (grant, output) = self.decide(scope, UseAction::Retain, Some(&terms))?;
        let rights = self
            .catalogue
            .row(scope.source)
            .map_err(IngestError::Rights)?
            .rights()
            .ok_or_else(|| IngestError::NoData {
                source: scope.source.clone(),
            })?;
        let quarantine = self
            .grants
            .iter()
            .any(|g| g.id() == &grant && matches!(g.spec().basis, GrantBasis::QuarantineCapture));
        // The stamp is checked before any byte is written, so a refused admission leaves no orphan blob.
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Utc,
            fetched.valid,
            None,
            receipt.fetched_utc(),
            scope.at,
            Some(scope.vintage.clone()),
        )
        .map_err(IngestError::Stamp)?;
        let journal: &mut Journal = if quarantine {
            stores.quarantine
        } else {
            stores.analysis
        };
        let blob = journal
            .blobs()
            .put(fetched.payload)
            .map_err(|e| IngestError::Store(StoreError::Blob(e)))?;
        let record = Vintage {
            source: scope.source.clone(),
            vintage: scope.vintage.clone(),
            payload: blob,
        };
        let head = journal.head();
        let anchor = self
            .catalogue
            .append_vintage(journal, head, &record, AxisStamp::Utc(stamp))
            .map_err(|e| match e {
                VintageError::Rights(refusal) => IngestError::Rights(refusal),
                VintageError::NoData { source } => IngestError::NoData { source },
                VintageError::Store(error) => IngestError::Store(error),
            })?;
        if quarantine {
            return Ok(Admitted::Quarantined(QuarantineReceipt {
                source: scope.source.clone(),
                vintage: scope.vintage.clone(),
                blob,
                anchor,
                grant,
                receipt: receipt.digest(),
            }));
        }
        Ok(Admitted::Stored(StoredPayload {
            source: scope.source.clone(),
            vintage: scope.vintage.clone(),
            blob,
            anchor,
            label: RightsLabel::union([&rights.label(), &output]),
            receipt: receipt.digest(),
        }))
    }

    pub(crate) fn decide(
        &self,
        scope: &UseScope<'_>,
        action: UseAction,
        observed_terms: Option<&Digest32>,
    ) -> Result<(UseGrantId, RightsLabel), IngestError> {
        let request = UseRequest {
            tenant: scope.tenant,
            source: scope.source,
            vintage: scope.vintage,
            action,
            purpose: scope.purpose,
            at: scope.at,
            series: scope.series,
            territory: scope.territory,
            artifact: ArtifactType::Bytes,
        };
        let context = GrantContext {
            observed_terms,
            revocations: self.revocations,
        };
        let decision = self.catalogue.decide(self.grants, &request, &context);
        match decision.map_err(IngestError::Rights)? {
            UseDecision::Permit { grant, output } => Ok((grant, output)),
            UseDecision::Refuse(refusal) => Err(IngestError::Use(refusal)),
        }
    }
}

/// Read a local input, such as a file in the WK0 archive: 506 when it is missing or unreadable. No empty content is
/// substituted.
pub fn read_input(path: &Path) -> Result<Vec<u8>, IngestError> {
    std::fs::read(path).map_err(|e| IngestError::InputMissing {
        input: path.display().to_string(),
        detail: e.to_string(),
    })
}
