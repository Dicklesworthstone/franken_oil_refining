//! Maps between the bases, and how they follow each other (§14.11). A map moves amounts between cuts and keeps every unit.

use crate::cut::{CutAmounts, CutSplitError, ElementWeights};
use crate::{ComponentIx, ExactApportioner, RecipientWeight, TbpGrid, TbpShape};
use forl_types::{Digest32, DigestEncoder, Refusal, RegistryError};
use std::sync::Arc;

const TABLE_TAG: &str = "forl.basis-table.provisional.v1";
const STEP_TAG: &str = "forl.basis-step.provisional.v1";
const MAP_TAG: &str = "forl.basis-map.provisional.v1";
const COLUMN_TAG: &str = "forl.basis-column.provisional.v1";

/// How many cuts of one degree make one of five.
const CHILDREN: usize = 5;

/// What every cut of one grid holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutTable {
    grid: TbpGrid,
    cuts: Box<[CutAmounts]>,
}

impl CutTable {
    /// The cuts in the order of the grid. Nothing comes back if there are more or fewer of them than the grid has.
    pub fn new(grid: TbpGrid, cuts: Vec<CutAmounts>) -> Option<Self> {
        (cuts.len() == usize::from(grid.bins())).then(|| Self {
            grid,
            cuts: cuts.into(),
        })
    }

    pub fn grid(&self) -> TbpGrid {
        self.grid
    }

    pub fn cuts(&self) -> &[CutAmounts] {
        &self.cuts
    }

    pub fn digest(&self) -> Digest32 {
        let mut record = DigestEncoder::new(TABLE_TAG);
        record.field(&self.grid.bins().to_le_bytes());
        for amount in self.cuts.iter().flat_map(|cut| cut.0) {
            record.field(&amount.to_le_bytes());
        }
        record.digest()
    }
}

/// A table that a map made, with the kernel's receipts in the order in which it was asked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mapped<R> {
    pub table: CutTable,
    pub receipts: Vec<R>,
}

enum Rule {
    /// Everything stays where it is.
    Stay(TbpGrid),
    /// Five cuts of one degree become one of five.
    Restrict,
    /// A cut of five degrees becomes five of one, by the shape of an assay's boiling curve.
    Prolong(TbpShape, ElementWeights),
}

/// One registered map. Its digest covers all that it does.
struct Step {
    rule: Rule,
    digest: Digest32,
}

impl Step {
    fn new(rule: Rule) -> Self {
        let mut record = DigestEncoder::new(STEP_TAG);
        match &rule {
            Rule::Stay(grid) => {
                record.field(b"identity");
                record.field(&grid.bins().to_le_bytes());
            }
            Rule::Restrict => record.field(b"restriction"),
            Rule::Prolong(shape, weights) => {
                record.field(b"prolongation");
                for weight in shape.weights().iter().flatten() {
                    record.field(&weight.to_le_bytes());
                }
                for weight in weights.0 {
                    record.field(&weight.to_le_bytes());
                }
            }
        }
        let digest = record.digest();
        Self { rule, digest }
    }

    fn ends(&self) -> (TbpGrid, TbpGrid) {
        match self.rule {
            Rule::Stay(grid) => (grid, grid),
            Rule::Restrict => (TbpGrid::OneDegree, TbpGrid::FiveDegrees),
            Rule::Prolong(..) => (TbpGrid::FiveDegrees, TbpGrid::OneDegree),
        }
    }
}

/// A map from one basis to another: registered maps, one after the other. Whoever puts maps together gets the same sequence and
/// so the same digest, wherever the brackets stood.
#[derive(Clone)]
pub struct BasisMap {
    /// The first one is applied first. Never empty.
    steps: Vec<Arc<Step>>,
}

impl BasisMap {
    fn of(rule: Rule) -> Self {
        Self {
            steps: vec![Arc::new(Step::new(rule))],
        }
    }

    pub fn identity(grid: TbpGrid) -> Self {
        Self::of(Rule::Stay(grid))
    }

    /// From one degree to five, exact.
    pub fn restriction() -> Self {
        Self::of(Rule::Restrict)
    }

    /// From five degrees to one. A restriction gives back exactly what was there before.
    pub fn prolongation(shape: TbpShape, weights: ElementWeights) -> Self {
        Self::of(Rule::Prolong(shape, weights))
    }

    pub fn source(&self) -> TbpGrid {
        self.steps[0].ends().0
    }

    pub fn target(&self) -> TbpGrid {
        self.steps[self.steps.len() - 1].ends().1
    }

    /// This map after `first`. Nothing comes back if `first` ends in another basis than this one begins in.
    pub fn after(&self, first: &Self) -> Option<Self> {
        (first.target() == self.source()).then(|| Self {
            steps: first.steps.iter().chain(&self.steps).cloned().collect(),
        })
    }

    /// The digests of the registered maps, the first applied first.
    pub fn steps(&self) -> impl ExactSizeIterator<Item = Digest32> + '_ {
        self.steps.iter().map(|step| step.digest)
    }

    /// Over the number of registered maps and the digest of each, in the order in which they are applied.
    pub fn digest(&self) -> Digest32 {
        let mut record = DigestEncoder::new(MAP_TAG);
        record.field(&(self.steps.len() as u64).to_le_bytes());
        for digest in self.steps() {
            record.field(digest.as_bytes());
        }
        record.digest()
    }

    /// The table in the target basis.
    ///
    /// # Errors
    ///
    /// 104 if the table is in another basis, or if no whole units keep every account and every bound. The kernel's own refusal
    /// comes back as it is.
    pub fn apply<A: ExactApportioner>(
        &self,
        table: &CutTable,
        kernel: &A,
    ) -> Result<Mapped<A::Receipt>, BasisMapError<A::Error>> {
        if table.grid != self.source() {
            return Err(BasisMapError::OtherBasis);
        }
        let mut table = table.clone();
        let mut receipts = Vec::new();
        for step in &self.steps {
            match &step.rule {
                Rule::Stay(_) => {}
                Rule::Restrict => table = restricted(&table)?,
                Rule::Prolong(shape, weights) => {
                    table = prolonged(&table, step.digest, shape, weights, kernel, &mut receipts)?;
                }
            }
        }
        Ok(Mapped { table, receipts })
    }
}

/// Refusal 104, except where a kernel refuses by itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BasisMapError<E> {
    OtherBasis,
    /// The children of this cut hold more together than an account can.
    OutOfRange(ComponentIx),
    Split {
        /// The registered map that failed.
        map: Digest32,
        cut: ComponentIx,
        error: CutSplitError<E>,
    },
}

impl<E: std::fmt::Debug> BasisMapError<E> {
    /// The kernel's refusal, if it was one. It keeps its own code, subcase and raise site.
    pub fn kernel(&self) -> Option<&E> {
        match self {
            Self::Split {
                error: CutSplitError::Apportionment(error),
                ..
            } => Some(error),
            _ => None,
        }
    }

    /// Nothing for the kernel's own refusal.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        if self.kernel().is_some() {
            return Ok(None);
        }
        not_conservative(self).map(Some)
    }
}

/// Refusal 104. A crate that applies one of these maps to a wider record, such as a whole stream, refuses with it too.
///
/// # Errors
///
/// The catalogue does not know the code.
pub fn not_conservative(what: &impl std::fmt::Debug) -> Result<Refusal, RegistryError> {
    Refusal::new(104, None, "forl-basis", format!("{what:?}"))
}

fn restricted<E>(table: &CutTable) -> Result<CutTable, BasisMapError<E>> {
    let add = |(parent, children): (usize, &[CutAmounts; CHILDREN])| {
        let sum = |sum: CutAmounts, child: &CutAmounts| sum.mixed(child);
        let all = children.iter().try_fold(CutAmounts::default(), sum);
        all.ok_or(BasisMapError::OutOfRange(ComponentIx(parent as u32)))
    };
    let parents = table.cuts.as_chunks().0.iter().enumerate().map(add);
    Ok(CutTable {
        grid: TbpGrid::FiveDegrees,
        cuts: parents.collect::<Result<_, _>>()?,
    })
}

fn prolonged<A: ExactApportioner>(
    table: &CutTable,
    map: Digest32,
    shape: &TbpShape,
    weights: &ElementWeights,
    kernel: &A,
    receipts: &mut Vec<A::Receipt>,
) -> Result<CutTable, BasisMapError<A::Error>> {
    let mut cuts = Vec::with_capacity(table.cuts.len() * CHILDREN);
    for (parent, (cut, shape)) in table.cuts.iter().zip(shape.weights()).enumerate() {
        if *cut == CutAmounts::default() {
            cuts.extend([*cut; CHILDREN]);
            continue;
        }
        let recipients: [_; CHILDREN] = std::array::from_fn(|child| RecipientWeight {
            component: ComponentIx((parent * CHILDREN + child) as u32),
            weight: shape[child],
        });
        let name = |column: crate::cut::SplitColumn| {
            let mut key = DigestEncoder::new(COLUMN_TAG);
            key.field(map.as_bytes());
            key.field(&(parent as u32).to_le_bytes());
            key.field(&column.key());
            key.digest()
        };
        let split = cut.split(kernel, weights, name, &recipients);
        let split = split.map_err(|error| BasisMapError::Split {
            map,
            cut: ComponentIx(parent as u32),
            error,
        })?;
        cuts.extend(split.children);
        receipts.extend(split.receipts);
    }
    Ok(CutTable {
        grid: TbpGrid::OneDegree,
        cuts: cuts.into(),
    })
}
