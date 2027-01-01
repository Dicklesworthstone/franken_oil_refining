use crate::contaminants::{ContaminantError, ContaminantProfile};
use crate::{
    AsOf, DependencyRef, Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind,
    SimTimeNs,
};
use forl_types::{Encoder, FixKind, GradeTokenError, TimeRefusal};
use std::collections::BTreeMap;

/// Absolute inventories in a declared sample. The bulk element order matches
/// the physical stream ledger: C, H, S, N, O, Ni and V (µmol of atoms).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AssayAmounts {
    pub bulk_umol: [i64; 7],
    pub ash_ug: i64,
    pub organic_chlorine_nmol: i64,
}

impl AssayAmounts {
    pub(crate) fn columns(self) -> [i64; 9] {
        let [c, h, s, n, o, ni, v] = self.bulk_umol;
        [
            c,
            h,
            s,
            n,
            o,
            ni,
            v,
            self.ash_ug,
            self.organic_chlorine_nmol,
        ]
    }

    pub(crate) fn from_columns(
        [c, h, s, n, o, ni, v, ash_ug, organic_chlorine_nmol]: [i64; 9],
    ) -> Self {
        Self {
            bulk_umol: [c, h, s, n, o, ni, v],
            ash_ug,
            organic_chlorine_nmol,
        }
    }

    pub(crate) fn encode(self, out: &mut Encoder) {
        for value in self.columns() {
            out.field(&value.to_le_bytes());
        }
    }
}

/// Cumulative recovered accounts at an atmospheric-equivalent TBP cutpoint.
/// The subtracted adjacent readings describe the measured material interval.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssayKnot {
    pub temperature_c: i16,
    pub cumulative: AssayAmounts,
}

/// User-supplied, source-bound use declaration. The upstream source authority
/// verifies the named grant and its scope before admitting it here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssayRights {
    Synthetic,
    AdmittedForCutting { grant: Digest32 },
    ReferenceOnly,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssayEvidence {
    pub grade: GradeToken,
    pub batch: ReferenceKind,
    /// Revision of the method which produced these atmospheric-equivalent
    /// temperatures and exact element readings, including conversion support.
    pub method: DependencyRef,
    pub sampling: Digest32,
    pub custody: Digest32,
    pub source: Digest32,
    pub rights: AssayRights,
    pub lane: EvidenceLane,
    pub stamp: QuadTemporalStamp<SimTimeNs>,
}

/// Evidence admission shared by laboratory-to-TBP conversions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DerivedEvidenceError {
    Time(TimeRefusal),
    Unavailable,
    OutsideValidity { valid_at: SimTimeNs },
    ReferenceOnly,
}

impl DerivedEvidenceError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::ReferenceOnly => Some(509),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-assay",
        }
    }
}

impl AssayEvidence {
    pub(crate) fn derived_method(
        mut self,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
        kind: &'static str,
        domain: &'static str,
        conversion: Digest32,
    ) -> Result<Self, DerivedEvidenceError> {
        if !self
            .stamp
            .visible_as_of(cutoff)
            .map_err(DerivedEvidenceError::Time)?
        {
            return Err(DerivedEvidenceError::Unavailable);
        }
        let (start, end) = self.stamp.valid();
        if valid_at < start || valid_at >= end {
            return Err(DerivedEvidenceError::OutsideValidity { valid_at });
        }
        if self.rights == AssayRights::ReferenceOnly {
            return Err(DerivedEvidenceError::ReferenceOnly);
        }
        let mut method = Encoder::new();
        method.field(&self.method.encode());
        method.field(conversion.as_bytes());
        self.method = DependencyRef {
            kind: ReferenceKind::parse(kind).expect("static method reference"),
            digest: Digest32::of(domain, &method.into_bytes()),
        };
        Ok(self)
    }

    fn encode(&self, out: &mut Encoder) {
        out.field(&self.grade.encode());
        out.field(self.batch.as_str().as_bytes());
        out.field(&self.method.encode());
        out.field(self.sampling.as_bytes());
        out.field(self.custody.as_bytes());
        out.field(self.source.as_bytes());
        match self.rights {
            AssayRights::Synthetic => out.field(b"synthetic"),
            AssayRights::AdmittedForCutting { grant } => {
                out.field(b"admitted-for-cutting");
                out.field(grant.as_bytes());
            }
            AssayRights::ReferenceOnly => out.field(b"reference-only"),
        }
        out.field(self.lane.label().as_bytes());
        out.field(&self.stamp.encode());
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssayRevisionError {
    MissingSampleTime,
    EmptyValidity,
    SyntheticLaneRequired,
    InsufficientKnots,
    TemperatureOutsideBasis(i16),
    DuplicateTemperature(i16),
    NonzeroFirstReading,
    DecreasingAccount { at_c: i16, column: usize },
    NegativeResidue,
    EmptySample,
    AccountOverflow { column: usize },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssayRevision {
    evidence: AssayEvidence,
    knots: Box<[AssayKnot]>,
    residue: Option<AssayAmounts>,
    totals: AssayAmounts,
    contaminants: Option<ContaminantProfile>,
    /// The digest of the readings alone.
    readings: Digest32,
    digest: Digest32,
}

impl AssayRevision {
    /// The measured open-ended residue, if supplied, is additional to the last
    /// cumulative reading. Missing assay material is never estimated here.
    pub fn new(
        evidence: AssayEvidence,
        mut knots: Vec<AssayKnot>,
        residue: Option<AssayAmounts>,
    ) -> Result<Self, AssayRevisionError> {
        use AssayRevisionError::*;
        if evidence.stamp.collected().is_none() {
            return Err(MissingSampleTime);
        }
        if evidence.stamp.valid().0 == evidence.stamp.valid().1 {
            return Err(EmptyValidity);
        }
        if evidence.rights == AssayRights::Synthetic
            && evidence.lane != EvidenceLane::SyntheticTruth
        {
            return Err(SyntheticLaneRequired);
        }
        if knots.len() < 2 {
            return Err(InsufficientKnots);
        }
        knots.sort_by_key(|knot| knot.temperature_c);
        for knot in &knots {
            if !(-50..=850).contains(&knot.temperature_c) {
                return Err(TemperatureOutsideBasis(knot.temperature_c));
            }
        }
        if knots[0].cumulative != AssayAmounts::default() {
            return Err(NonzeroFirstReading);
        }
        for edge in knots.windows(2) {
            let [low, high] = [edge[0], edge[1]];
            if low.temperature_c == high.temperature_c {
                return Err(DuplicateTemperature(high.temperature_c));
            }
            for (column, (start, end)) in low
                .cumulative
                .columns()
                .into_iter()
                .zip(high.cumulative.columns())
                .enumerate()
            {
                if end < start {
                    return Err(DecreasingAccount {
                        at_c: high.temperature_c,
                        column,
                    });
                }
            }
        }
        let mut totals = knots
            .last()
            .expect("at least two knots")
            .cumulative
            .columns();
        if let Some(measured) = residue {
            for (column, amount) in measured.columns().into_iter().enumerate() {
                if amount < 0 {
                    return Err(NegativeResidue);
                }
                totals[column] = totals[column]
                    .checked_add(amount)
                    .ok_or(AccountOverflow { column })?;
            }
        }
        if totals == [0; 9] {
            return Err(EmptySample);
        }
        let mut out = Encoder::new();
        evidence.encode(&mut out);
        out.field(&(knots.len() as u64).to_le_bytes());
        for knot in &knots {
            out.field(&knot.temperature_c.to_le_bytes());
            knot.cumulative.encode(&mut out);
        }
        out.field(&[u8::from(residue.is_some())]);
        if let Some(measured) = residue {
            measured.encode(&mut out);
        }
        let readings = Digest32::of(
            "forl.assay.measured-tbp-revision.provisional.v1",
            &out.into_bytes(),
        );
        Ok(Self {
            evidence,
            knots: knots.into(),
            residue,
            totals: AssayAmounts::from_columns(totals),
            contaminants: None,
            readings,
            digest: readings,
        })
    }

    /// The same assay, of whose contaminants this is known and nothing else. It is another revision.
    ///
    /// # Errors
    ///
    /// The curves do not have the temperatures of this assay, or a cut would hold more of something than of its element.
    pub fn with_contaminants(
        mut self,
        profile: ContaminantProfile,
    ) -> Result<Self, ContaminantError> {
        let read: Vec<_> = self.knots.iter().map(|k| k.cumulative.columns()).collect();
        let between = |two: &[[i64; 9]]| std::array::from_fn(|i| two[1][i] - two[0][i]);
        let intervals: Vec<_> = read.windows(2).map(between).collect();
        let residue = self.residue.map(AssayAmounts::columns);
        profile.fits(&intervals, residue, self.evidence.rights)?;
        let mut out = Encoder::new();
        out.field(self.readings.as_bytes());
        profile.encode(&mut out);
        let domain = "forl.assay.contaminated-revision.provisional.v1";
        self.digest = Digest32::of(domain, &out.into_bytes());
        self.contaminants = Some(profile);
        Ok(self)
    }

    pub fn contaminants(&self) -> Option<&ContaminantProfile> {
        self.contaminants.as_ref()
    }
    pub fn evidence(&self) -> &AssayEvidence {
        &self.evidence
    }
    pub fn knots(&self) -> &[AssayKnot] {
        &self.knots
    }
    pub fn residue(&self) -> Option<AssayAmounts> {
        self.residue
    }
    pub fn totals(&self) -> AssayAmounts {
        self.totals
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn endpoint_c(&self) -> i16 {
        self.knots[self.knots.len() - 1].temperature_c
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum AssayLookupError {
    Grade(GradeTokenError),
    Time(TimeRefusal),
    Missing,
    Ambiguous {
        available_at: SimTimeNs,
        recorded_at: SimTimeNs,
    },
}

impl AssayLookupError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Grade(_) => Some(112),
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::Missing => Some(212),
            Self::Ambiguous { .. } => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            Self::Missing => Some("assay_missing"),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-assay",
        }
    }

    pub fn missing_fix(&self) -> Option<FixKind> {
        matches!(self, Self::Missing).then_some(FixKind::SupplyInput { field: "assay" })
    }
}

/// Immutable catalog for a single evidence lane. Decisions explicitly name the
/// batch/composite, valid instant and clock cutoffs. Equally-ranked conflicting
/// revisions refuse instead of choosing a row by insertion order or digest.
#[derive(Debug)]
pub struct AssayBook {
    lane: EvidenceLane,
    by_batch: BTreeMap<(GradeToken, ReferenceKind), Vec<AssayRevision>>,
}

impl AssayBook {
    pub fn new(lane: EvidenceLane, revisions: Vec<AssayRevision>) -> Result<Self, EvidenceLane> {
        let mut by_batch = BTreeMap::<_, Vec<AssayRevision>>::new();
        for revision in revisions {
            let e = revision.evidence();
            if e.lane != lane {
                return Err(e.lane);
            }
            by_batch
                .entry((e.grade.clone(), e.batch.clone()))
                .or_default()
                .push(revision);
        }
        Ok(Self { lane, by_batch })
    }

    pub fn lane(&self) -> EvidenceLane {
        self.lane
    }

    pub fn select(
        &self,
        grade: &str,
        batch: &ReferenceKind,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
    ) -> Result<&AssayRevision, AssayLookupError> {
        let key = (
            GradeToken::parse(grade).map_err(AssayLookupError::Grade)?,
            batch.clone(),
        );
        let revisions = self.by_batch.get(&key).ok_or(AssayLookupError::Missing)?;
        let mut best: Option<&AssayRevision> = None;
        let mut ambiguous = false;
        for revision in revisions {
            let stamp = &revision.evidence.stamp;
            if !stamp
                .visible_as_of(cutoff)
                .map_err(AssayLookupError::Time)?
            {
                continue;
            }
            let (start, end) = stamp.valid();
            if valid_at < start || valid_at >= end {
                continue;
            }
            let rank = (stamp.available(), stamp.recorded());
            if let Some(current) = best {
                let other = &current.evidence.stamp;
                let current_rank = (other.available(), other.recorded());
                if rank == current_rank {
                    ambiguous |= revision.digest() != current.digest();
                    continue;
                }
                if rank < current_rank {
                    continue;
                }
            }
            best = Some(revision);
            ambiguous = false;
        }
        let revision = best.ok_or(AssayLookupError::Missing)?;
        if ambiguous {
            let stamp = &revision.evidence.stamp;
            return Err(AssayLookupError::Ambiguous {
                available_at: stamp.available(),
                recorded_at: stamp.recorded(),
            });
        }
        Ok(revision)
    }
}
