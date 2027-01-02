//! Who may read a claim, and what a count over claims gives away (§7.6, §47.2; BD-048).
//!
//! A claim has the rights of everything that it was made from, along every edge ([`Claim::from_origin`]). Here a reader is
//! held against them (GRD-RET-WALL). "None of five tenants" tells as much as "three of five tenants" (C091), so a count
//! has the rights of all that was searched, whether it said yes or no.

use crate::claim::{Claim, ClaimBody};
use crate::entry::{Nobody, Statement};
use crate::evidence::{ClaimError, ClaimOrigin, SubjectWorld};
use crate::no_launder::{EdgeKind, Parent};
use crate::value::ClaimPayload;
use forl_types::{Refusal, RefusalAdapterError, RightsLabel, TenantId, WallId};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// What a reader was granted. The warrant decides that, and this crate only holds a reader to it. The default is the
/// public, which was granted nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Viewer {
    tenants: BTreeSet<TenantId>,
    walls: BTreeSet<WallId>,
}

impl Viewer {
    /// A reader of one tenant, inside of these walls. It has no way to hold a second tenant.
    pub fn of_tenant(tenant: TenantId, walls: impl IntoIterator<Item = WallId>) -> Self {
        Self::auditor([tenant], walls)
    }

    /// The only reader of what the data of several tenants went into (§7.6).
    pub fn auditor(
        tenants: impl IntoIterator<Item = TenantId>,
        walls: impl IntoIterator<Item = WallId>,
    ) -> Self {
        Self {
            tenants: tenants.into_iter().collect(),
            walls: walls.into_iter().collect(),
        }
    }

    /// GRD-RET-WALL: does this reader hold every tenant and every wall of the label?
    pub fn check(&self, label: &RightsLabel) -> Result<(), InfoWall> {
        let tenants: BTreeSet<_> = label.tenants.difference(&self.tenants).cloned().collect();
        let walls: BTreeSet<_> = label.walls.difference(&self.walls).cloned().collect();
        if tenants.is_empty() && walls.is_empty() {
            return Ok(());
        }
        Err(InfoWall { tenants, walls })
    }

    /// The claim, for a reader who may see all that it was made from.
    pub fn read<'a, T: ClaimPayload>(
        &self,
        claim: &'a Claim<T>,
    ) -> Result<&'a ClaimBody<T>, InfoWall> {
        self.check(&claim.body().rights)?;
        Ok(claim.body())
    }
}

/// 301 `info_wall`. It says the same to every reader about every claim, because a refusal that names a tenant gives away
/// what it hides. The value itself stays with whoever serves the readers: only its text and [`InfoWall::refusal`] go to
/// them.
#[derive(Clone)]
pub struct InfoWall {
    tenants: BTreeSet<TenantId>,
    walls: BTreeSet<WallId>,
}

impl InfoWall {
    /// The tenants and walls that the reader does not hold. For the operator's own log, never for the reader.
    #[must_use]
    pub const fn uncovered(&self) -> (&BTreeSet<TenantId>, &BTreeSet<WallId>) {
        (&self.tenants, &self.walls)
    }

    pub fn refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        Ok(Refusal::new(301, None, "forl-claim", self.to_string())?)
    }
}

impl fmt::Display for InfoWall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("info_wall: this rests on data that the reader was not granted")
    }
}

impl fmt::Debug for InfoWall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for InfoWall {}

/// How many of the claims that were asked said yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counted {
    pub yes: usize,
    pub asked: usize,
}

impl Counted {
    /// Not one of them.
    #[must_use]
    pub const fn absent(self) -> bool {
        self.yes == 0
    }
}

/// A count over everybody's claims, with the rights of all that were asked. The number comes out only for a reader who
/// holds them. No text of this type shows it, and two of them cannot be compared, or a guess would find it out. Like a
/// claim, a tally stays with whoever serves the readers: its label names the tenants.
#[derive(Clone)]
pub struct Tally {
    counted: Counted,
    rights: RightsLabel,
}

impl Tally {
    /// For whoever has to ask the catalogue or keeps the log.
    #[must_use]
    pub const fn rights(&self) -> &RightsLabel {
        &self.rights
    }

    pub fn read(&self, viewer: &Viewer) -> Result<Counted, InfoWall> {
        viewer.check(&self.rights)?;
        Ok(self.counted)
    }
}

impl fmt::Debug for Tally {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tally").finish_non_exhaustive()
    }
}

/// What one reader's question finds. Nothing in it says that there are claims which the reader may not see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer<'a, T: ClaimPayload> {
    /// The claims that said yes, in an order that depends on them alone.
    pub found: Vec<&'a Claim<T>>,
    pub counted: Counted,
    /// Of all that were asked. The reader holds every tenant and wall of it.
    pub rights: RightsLabel,
}

type Shelf<'a, T> = Vec<&'a Claim<T>>;

/// Claims to search, on one shelf for each combination of tenants and walls that a reader must hold. A question is
/// answered from the shelves that its reader may open. The others are passed over whole: no claim there is looked at, so
/// neither the answer nor the work of finding it depends on how many there are.
#[derive(Clone)]
pub struct Population<'a, T: ClaimPayload> {
    shelves: BTreeMap<(BTreeSet<TenantId>, BTreeSet<WallId>), Shelf<'a, T>>,
}

impl<'a, T: ClaimPayload> Population<'a, T> {
    /// The order of the claims does not matter, and one that comes twice counts once.
    pub fn new(claims: impl IntoIterator<Item = &'a Claim<T>>) -> Self {
        let by_id: BTreeMap<_, _> = claims.into_iter().map(|c| (c.id(), c)).collect();
        let mut shelves: BTreeMap<_, Shelf<'a, T>> = BTreeMap::new();
        for claim in by_id.into_values() {
            let rights = &claim.body().rights;
            let key = (rights.tenants.clone(), rights.walls.clone());
            shelves.entry(key).or_default().push(claim);
        }
        Self { shelves }
    }

    /// An ordinary question: which of the claims that this reader may see say yes? Its bytes are the same whether or not
    /// others have claims here (§47.2).
    pub fn ask(&self, viewer: &Viewer, yes: impl Fn(&ClaimBody<T>) -> bool) -> Answer<'a, T> {
        search(self.open_to(viewer), yes)
    }

    /// A question about everybody's claims, whoever puts it.
    pub fn tally(&self, yes: impl Fn(&ClaimBody<T>) -> bool) -> Tally {
        let Answer {
            counted, rights, ..
        } = search(self.shelves.values().flatten().copied(), yes);
        Tally { counted, rights }
    }

    /// The count of [`Population::ask`] as a claim that others can build on. Every claim that was asked is an input of it, so
    /// it takes over their evidence, lanes and rights, and is refused where a sum of them would be. The value of `says` is
    /// put in here. It covers what `viewer` may see, so that no error speaks of anything else. An auditor's count over two
    /// tenants is a claim that neither of them can read. The data of two pilots do not enter one claim (LN-5), so a count
    /// over pilots stays a [`Tally`].
    pub fn count(
        &self,
        viewer: &Viewer,
        subject: SubjectWorld,
        says: Statement<i64>,
        yes: impl Fn(&ClaimBody<T>) -> bool,
    ) -> Result<Claim<i64>, ClaimError> {
        let asked = self.open_to(viewer);
        let parents = asked.map(|c| c.parent(EdgeKind::NumericDependency));
        let origin = ClaimOrigin::DeterministicTransform {
            parents: parents.collect(),
            subject,
        };
        let counted = self.ask(viewer, yes).counted;
        let value =
            i64::try_from(counted.yes).map_err(|_| ClaimError::WireMalformed { field: "value" })?;
        Claim::from_origin(origin, Statement { value, ..says }, None, &Nobody)
    }

    fn open_to(&self, viewer: &Viewer) -> impl Iterator<Item = &'a Claim<T>> {
        let open = |key: &(BTreeSet<TenantId>, BTreeSet<WallId>)| {
            key.0.is_subset(&viewer.tenants) && key.1.is_subset(&viewer.walls)
        };
        let shelves = self.shelves.iter().filter(move |(key, _)| open(key));
        shelves.flat_map(|(_, shelf)| shelf).copied()
    }
}

fn search<'a, T: ClaimPayload>(
    claims: impl Iterator<Item = &'a Claim<T>>,
    yes: impl Fn(&ClaimBody<T>) -> bool,
) -> Answer<'a, T> {
    let asked: Vec<&Claim<T>> = claims.collect();
    let found: Vec<&Claim<T>> = asked.iter().copied().filter(|c| yes(c.body())).collect();
    Answer {
        counted: Counted {
            yes: found.len(),
            asked: asked.len(),
        },
        rights: RightsLabel::union(asked.iter().map(|c| &c.body().rights)),
        found,
    }
}

impl Parent {
    /// What this input hands on. Whoever fits, packs or publishes asks the catalogue about it first: `forl-src` has the
    /// obligations behind the ids and refuses 508 or 509 (§49.3), and this crate cannot look them up.
    #[must_use]
    pub const fn rights(&self) -> &RightsLabel {
        &self.rights
    }
}
