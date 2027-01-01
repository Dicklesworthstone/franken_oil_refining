//! Chronological whole-oil receipts for an existing commitment and a bid.
//! A shared tank screens the transient blend. Separate tanks allow both
//! original assays to be dispatched intact to the treating and residue routes.

use super::{assays, train};
use forl_assay::compat::{CompatError, FillAssessment, Stock, WieheCard, WieheMethod, WieheScreen};
use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_tankage::{
    CrudeScreenError, DrawFraction, GradeMasses, MassEnvelope, MovementError, OriginId,
    OriginPolicy, OriginVec, ReceiptInput, SegClassId, SegregationRegistry, TankContents,
    TankError, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SimTimeNs};
use forl_unitops::slate::CrudeParcel;
use std::sync::LazyLock;

#[derive(Debug)]
pub enum ReceivingError {
    Commitment(Box<ReceivingError>),
    InvalidCapacity,
    Tank(TankError),
    Compatibility(CompatError),
    IncompleteOrigins,
    Withdrawal(MovementError<ApportionmentError>),
    StockMismatch,
}

impl From<TankError> for ReceivingError {
    fn from(e: TankError) -> Self {
        Self::Tank(e)
    }
}

impl From<InventoryError> for ReceivingError {
    fn from(e: InventoryError) -> Self {
        Self::Tank(TankError::Inventory(e))
    }
}

impl From<CrudeScreenError<TankError, CompatError>> for ReceivingError {
    fn from(e: CrudeScreenError<TankError, CompatError>) -> Self {
        match e {
            CrudeScreenError::Native(error) => Self::Tank(error),
            CrudeScreenError::Screen(error) => Self::Compatibility(error),
            CrudeScreenError::MassOverflow => Self::Tank(TankError::Overflow),
            CrudeScreenError::MissingOriginAttribution => Self::IncompleteOrigins,
        }
    }
}

/// What a tank says of an oil, as the screen asks for it.
fn screened(oil: &GradeMasses) -> Stock<'_> {
    Stock {
        known: &oil.known,
        rest_fg: oil.rest_fg,
        may_be: &oil.may_be,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Admission {
    mass_fg: [i128; 2],
    closing_fg: i128,
    assessment: FillAssessment,
    dispatch: Option<[Digest32; 2]>,
    digest: Digest32,
}

impl Admission {
    pub fn committed_fg(&self) -> i128 {
        self.mass_fg[0]
    }
    pub fn candidate_fg(&self) -> i128 {
        self.mass_fg[1]
    }
    /// Total farm stock after both receipts, before any draws.
    pub fn closing_fg(&self) -> i128 {
        self.closing_fg
    }
    pub fn assessment(&self) -> &FillAssessment {
        &self.assessment
    }
    /// Separate whole-parcel dispatch is available only under segregation.
    pub fn dispatch(&self) -> Option<[Digest32; 2]> {
        self.dispatch
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

// Synthetic whole-oil data are supplied independently of elemental content.
// Only the original and reissued assay fixtures have compatibility cards.
// An unfamiliar assay cannot inherit a card by matching another oil's sulfur.
static SCREEN: LazyLock<WieheScreen> = LazyLock::new(|| {
    let cards = [(false, 1), (true, 1), (false, 2), (true, 2)].map(|(heavy, edition)| {
        let revision = assays::parcel_at(heavy, edition).revision_digest();
        WieheCard {
            revision,
            evidence: Digest32::of("forl.slate.synthetic-wiehe.v1", revision.as_bytes()),
            method: WieheMethod::SyntheticFixture,
            density_fg_per_ul: if heavy {
                940_000_000_000
            } else {
                810_000_000_000
            },
            sbn_milli: if heavy { 95_000 } else { 45_000 },
            in_milli: if heavy { 55_000 } else { 20_000 },
        }
    });
    WieheScreen::new(cards, 1200).expect("four distinct synthetic oil revisions")
});

fn name(value: &str) -> ReferenceKind {
    ReferenceKind::parse(value).expect("fixture name")
}

fn stock(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    ix: ComponentIx,
    parcel: &CrudeParcel,
) -> Result<TankContents, ReceivingError> {
    let whole = parcel.whole();
    let oil = MaterialAmount::Attributed {
        bulk_umol: whole.bulk_umol,
        ash_ug: whole.ash_ug,
    };
    let inventory = StreamInventory::new(
        layout,
        [(ix, oil)],
        [(
            TraceAccount::OrganicChlorine(ix),
            whole.organic_chlorine_nmol,
        )],
    )?;
    let mass = weights.mass_fg(&inventory.elements(layout)?)?;
    let origin = OriginId {
        source: parcel.digest(),
        card: parcel.revision_digest(),
    };
    let origins = OriginVec::single(origin, mass).map_err(TankError::Origin)?;
    Ok(TankContents::tracked(inventory, origins))
}

/// Shared-tank preview. Compatibility must hold throughout the fill even
/// when the proposed closing composition clears the declared 1.2 margin.
pub fn receive(
    committed: &CrudeParcel,
    candidate: &CrudeParcel,
    tank_capacity_fg: i128,
) -> Result<Admission, ReceivingError> {
    admit([committed, candidate], tank_capacity_fg, None)
}

/// Two tanks with the stated individual limit. Each full draw must return
/// the original measured inventory and origins before either can be routed.
pub fn segregated(
    committed: &CrudeParcel,
    candidate: &CrudeParcel,
    tank_capacity_fg: i128,
) -> Result<Admission, ReceivingError> {
    segregated_at(committed, candidate, tank_capacity_fg, SimTimeNs(8))
}

/// Keep the second parcel intact until its proposed processing time.
pub fn segregated_at(
    committed: &CrudeParcel,
    candidate: &CrudeParcel,
    tank_capacity_fg: i128,
    draw: SimTimeNs,
) -> Result<Admission, ReceivingError> {
    admit([committed, candidate], tank_capacity_fg, Some(draw))
}

fn admit(
    lots: [&CrudeParcel; 2],
    capacity_fg: i128,
    candidate_draw: Option<SimTimeNs>,
) -> Result<Admission, ReceivingError> {
    let separate = candidate_draw.is_some();
    let maximum_fg = u128::try_from(capacity_fg).map_err(|_| ReceivingError::InvalidCapacity)?;
    let slots = [0, 1].map(|i| {
        (
            ComponentIx(i as u32),
            ComponentKind::Pseudocomponent {
                cut: name("whole-crude"),
                characterization: DependencyRef {
                    kind: name("assay-parcel"),
                    digest: lots[i].digest(),
                },
            },
        )
    });
    let layout = ComponentLayout::new(
        DependencyRef {
            kind: name("synthetic"),
            digest: Digest32::of("forl.slate.receiving-layout", b"v1"),
        },
        slots.into(),
    )
    .expect("two ordered whole-oil slots");
    let weights = train::atomic_weights();
    let stocks = [
        stock(&layout, &weights, ComponentIx(0), lots[0])?,
        stock(&layout, &weights, ComponentIx(1), lots[1])?,
    ];
    let class = SegClassId::parse("whole-crude").unwrap();
    let tanks = [
        TankId::parse("slate/TK-1").unwrap(),
        TankId::parse("slate/TK-2").unwrap(),
    ];
    let empty = StreamInventory::new(&layout, [], [])?;
    let seeds = tanks
        .iter()
        .take(if separate { 2 } else { 1 })
        .map(|tank| TankSeed {
            spec: TankSpec {
                id: tank.clone(),
                service: TankService::Crude,
                segregation: class.clone(),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg,
                },
            },
            contents: TankContents::tracked(empty.clone(), OriginVec::default()),
        })
        .collect();
    let registry =
        SegregationRegistry::new(vec![class.clone()], vec![(class.clone(), class.clone())])?;
    let policy = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 2,
    };
    let mut farm = TankFarm::new(&layout, &weights, registry, policy, seeds)?;
    let mut evidence = Encoder::new();
    let mut mass_fg = [0; 2];
    let mut fill = |i: usize, at, label| {
        let input = ReceiptInput {
            id: name(label),
            segregation: class.clone(),
            contents: stocks[i].clone(),
        };
        let destination = &tanks[if separate { i } else { 0 }];
        let admitted =
            farm.receive_screened_crude(destination, at, vec![input], |heel, incoming| {
                SCREEN.admit_with_rest(screened(heel), screened(incoming))
            })?;
        mass_fg[i] =
            i128::try_from(admitted.movement().moved_mass_fg()).map_err(|_| TankError::Overflow)?;
        evidence.field(admitted.digest().as_bytes());
        Ok::<_, ReceivingError>(admitted.into_parts().1)
    };
    // An infeasible commitment invalidates the base. Only the incoming
    // candidate may be dropped from a comparison after a capacity refusal.
    fill(0, SimTimeNs(5), "commitment").map_err(|e| ReceivingError::Commitment(Box::new(e)))?;
    let assessment = fill(1, SimTimeNs(6), "candidate")?;
    let held: Vec<_> = farm
        .tanks()
        .values()
        .map(|tank| tank.inventory().clone())
        .collect();
    let actual = StreamInventory::mix(&layout, &held)?;
    let expected =
        StreamInventory::mix(&layout, &stocks.each_ref().map(|s| s.inventory().clone()))?;
    let closing_fg = weights.mass_fg(&actual.elements(&layout)?)?;
    if actual != expected || mass_fg[0].checked_add(mass_fg[1]) != Some(closing_fg) {
        return Err(ReceivingError::StockMismatch);
    }
    let dispatch = if let Some(candidate_at) = candidate_draw {
        let mut draw = |i: usize, at| {
            let out = farm
                .withdraw(&tanks[i], at, DrawFraction::new(1, 0)?, &IntegerApportioner)
                .map_err(ReceivingError::Withdrawal)?;
            if out.contents != stocks[i] {
                return Err(ReceivingError::StockMismatch);
            }
            evidence.field(out.receipt.digest().as_bytes());
            Ok(out.receipt.digest())
        };
        Some([draw(0, SimTimeNs(7))?, draw(1, candidate_at)?])
    } else {
        None
    };
    Ok(Admission {
        mass_fg,
        closing_fg,
        assessment,
        dispatch,
        digest: Digest32::of("forl.slate.receiving.v1", &evidence.into_bytes()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use forl_assay::compat::CompatVerdict;

    const LIGHT: i128 = 1_685_540_000_000_000_000;
    const HEAVY: i128 = 2_136_600_000_000_000_000;

    #[test]
    fn identical_final_blend_can_be_unreachable_in_reverse_order() {
        let light = assays::parcel(false);
        let heavy = assays::parcel(true);
        let forward = receive(&heavy, &light, LIGHT + HEAVY).unwrap();
        assert_eq!(forward.committed_fg(), HEAVY);
        assert_eq!(forward.candidate_fg(), LIGHT);
        assert_eq!(forward.closing_fg(), HEAVY + LIGHT);
        assert!(forward.dispatch().is_none());
        let err = receive(&light, &heavy, LIGHT + HEAVY).unwrap_err();
        let ReceivingError::Compatibility(CompatError::PathRefused(path)) = err else {
            panic!("expected an incompatible initial fill");
        };
        assert_eq!(path.closing(), forward.assessment().closing());
        assert_eq!(path.closing().verdict, CompatVerdict::Compatible);
        assert_eq!(path.worst(), CompatVerdict::Incompatible);
        let span = path.incompatible_span().unwrap();
        assert_eq!(span.start.numerator, 0);
        assert!(span.end.numerator > 0 && span.end.numerator < span.end.denominator);
        let err = receive(&heavy, &light, HEAVY + LIGHT - 1).unwrap_err();
        assert!(
            matches!(err, ReceivingError::Tank(TankError::MaximumMassExceeded {
            actual_fg, maximum_fg, ..
        }) if actual_fg == (HEAVY + LIGHT) as u128 && actual_fg == maximum_fg + 1)
        );
    }

    #[test]
    fn separate_tanks_return_each_measurement_and_enforce_individual_capacity() {
        let light = assays::parcel(false);
        let heavy = assays::parcel(true);
        let received = segregated(&light, &heavy, HEAVY).unwrap();
        assert_eq!(received.closing_fg(), LIGHT + HEAVY);
        assert_eq!(received.assessment().opening(), None);
        let [a, b] = received.dispatch().unwrap();
        assert_ne!(a, b);
        assert_eq!(received, segregated(&light, &heavy, HEAVY).unwrap());
        let err = segregated(&light, &heavy, HEAVY - 1).unwrap_err();
        assert!(
            matches!(err, ReceivingError::Tank(TankError::MaximumMassExceeded {
            actual_fg, maximum_fg, ..
        }) if actual_fg == HEAVY as u128 && actual_fg == maximum_fg + 1)
        );
        assert!(matches!(
            segregated(&light, &heavy, -1),
            Err(ReceivingError::InvalidCapacity)
        ));
    }

    #[test]
    fn same_grade_is_counted_twice_and_unknown_revisions_have_no_compatibility_default() {
        let light = assays::parcel(false);
        let two = receive(&light, &light, 2 * LIGHT).unwrap();
        assert_eq!(two.closing_fg(), 2 * LIGHT);
        let reissue = receive(&light, &assays::parcel_at(false, 2), 2 * LIGHT).unwrap();
        assert_eq!(two.closing_fg(), reissue.closing_fg());
        assert_ne!(two.digest(), reissue.digest());
        let unknown = assays::parcel_at(false, 3);
        assert!(matches!(segregated(&light, &unknown, LIGHT),
            Err(ReceivingError::Compatibility(CompatError::UnknownCard(digest)))
                if digest == unknown.revision_digest()));
    }
}
