//! BD-107: what an assay knows of its contaminants reaches every cut, what it does not know is never zero, and the screen for asphaltenes says what its
//! answer rests on. All numbers are made up. H and P are the TOY pair of §15.6.

use forl_assay::compat::{
    CardOrigin, CompatError, CompatMargin, CompatVerdict, FillAssessment, Fraction, Stock,
    WieheCard, WieheMethod, WieheScreen,
};
use forl_assay::contaminants::{
    BoundCurve, Contaminant, ContaminantError, ContaminantProfile, Reading,
};
use forl_assay::*;
use forl_balance::IntegerApportioner;
use forl_basis::cut::CutAccount;
use forl_basis::{ComponentIx, TbpBasisPair, TbpGrid};
use forl_types::WorldId;
use std::collections::{BTreeMap, BTreeSet};

fn name(s: &str) -> ReferenceKind {
    ReferenceKind::parse(s).unwrap()
}
fn digest(s: &str) -> Digest32 {
    Digest32::of("bd-107", s.as_bytes())
}
fn pin(s: &str) -> DependencyRef {
    DependencyRef {
        kind: name(s),
        digest: digest(s),
    }
}
fn at(ns: i64) -> AsOf<SimTimeNs> {
    let axis = TimeAxis::Sim(WorldId::parse("world-a").unwrap());
    AsOf::at(axis, SimTimeNs(ns)).unwrap()
}

fn evidence(rights: AssayRights) -> AssayEvidence {
    let lane = match rights {
        AssayRights::Synthetic => EvidenceLane::SyntheticTruth,
        _ => EvidenceLane::PublicObserved,
    };
    AssayEvidence {
        grade: GradeToken::parse("grade:toy").unwrap(),
        batch: name("batch-a"),
        method: pin("atmospheric-tbp"),
        sampling: digest("sampling"),
        custody: digest("custody"),
        source: digest("source"),
        rights,
        lane,
        stamp: QuadTemporalStamp::new(
            TimeAxis::Sim(WorldId::parse("world-a").unwrap()),
            (SimTimeNs(0), SimTimeNs(1000)),
            Some(SimTimeNs(1)),
            SimTimeNs(5),
            SimTimeNs(6),
            None,
        )
        .unwrap(),
    }
}

/// The temperatures between which the laboratory cut, and what each cut holds: C, H, S, N, O, Ni, V in µmol. The first and the third boundary lie
/// within a slot of five degrees.
const AT_C: [i16; 4] = [38, 150, 352, 550];
const CUTS: [[i64; 7]; 3] = [
    [9_000_001, 18_700_003, 40_001, 0, 1_003, 0, 0],
    [15_000_007, 28_000_001, 300_007, 5_003, 9_001, 0, 0],
    [17_000_003, 29_000_009, 520_009, 40_007, 80_021, 7, 19],
];
const REST: [i64; 7] = [19_000_013, 27_000_011, 900_001, 120_011, 60_013, 911, 2_803];
/// Refractory sulfur, basic nitrogen and acid of the three cuts and of the residue, µmol.
const BOUND: [(CutAccount, [i64; 3], i64); 3] = [
    (CutAccount::RefractorySulfur, [3, 60_001, 260_003], 610_007),
    (CutAccount::BasicNitrogen, [0, 1_009, 13_001], 41_011),
    (CutAccount::Acid, [499, 4_007, 40_009], 21_001),
];

fn amounts(bulk_umol: [i64; 7]) -> AssayAmounts {
    AssayAmounts {
        bulk_umol,
        ..AssayAmounts::default()
    }
}

fn assay_of(cuts: [[i64; 7]; 3], rest: Option<[i64; 7]>, rights: AssayRights) -> AssayRevision {
    let mut sum = [0; 7];
    let mut knots = vec![AssayKnot {
        temperature_c: AT_C[0],
        cumulative: AssayAmounts::default(),
    }];
    for (temperature_c, cut) in AT_C[1..].iter().zip(cuts) {
        for (sum, n) in sum.iter_mut().zip(cut) {
            *sum += n;
        }
        knots.push(AssayKnot {
            temperature_c: *temperature_c,
            cumulative: amounts(sum),
        });
    }
    AssayRevision::new(evidence(rights), knots, rest.map(amounts)).unwrap()
}
fn assay() -> AssayRevision {
    assay_of(CUTS, Some(REST), AssayRights::Synthetic)
}

fn curve((account, cuts, residue): (CutAccount, [i64; 3], i64)) -> BoundCurve {
    let through = [0, cuts[0], cuts[0] + cuts[1], cuts.iter().sum()];
    BoundCurve {
        account,
        through: through.into(),
        residue,
        estimated: false,
    }
}
fn readings() -> Vec<(Contaminant, Reading)> {
    let amounts = Contaminant::ALL.into_iter().zip(1..);
    let reading = |(contaminant, k)| {
        let estimated = contaminant == Contaminant::Arsenic;
        let amount = 1_000_i64 * k;
        (contaminant, Reading { amount, estimated })
    };
    amounts.map(reading).collect()
}
fn profile() -> ContaminantProfile {
    ContaminantProfile::new(digest("another laboratory"), readings(), BOUND.map(curve)).unwrap()
}

fn cut(assay: &AssayRevision) -> AssayCut<forl_balance::ApportionmentReceipt> {
    let pair = TbpBasisPair::new(&pin("basis"), &[]).unwrap();
    assay.cut_as_of(&at(7), &pair, &IntegerApportioner).unwrap()
}

/// The 5 °C slots that touch these temperatures.
fn slots(from_c: i16, to_c: i16) -> Vec<ComponentIx> {
    let of = |ix: &ComponentIx| {
        let (low, high) = TbpGrid::FiveDegrees.bounds_c(*ix).unwrap();
        low < to_c && high > from_c
    };
    (0..180).map(ComponentIx).filter(of).collect()
}

#[test]
fn tan_to_every_cut() {
    let known = assay().with_contaminants(profile()).unwrap();
    let (plain, cut) = (cut(&assay()), cut(&known));
    let residue = cut.residue_slot().unwrap();
    for (account, in_cuts, in_rest) in BOUND {
        let held = cut.bound(account).unwrap();
        let whole: i64 = in_cuts.iter().sum::<i64>() + in_rest;
        assert_eq!(held.values().sum::<i64>(), whole, "{account:?}");
        assert_eq!(held.get(&residue), Some(&in_rest));
        for (edges, amount) in AT_C.windows(2).zip(in_cuts) {
            let each = amount as f64 / f64::from(edges[1] - edges[0]);
            for ix in slots(edges[0], edges[1]) {
                let (low, high) = TbpGrid::FiveDegrees.bounds_c(ix).unwrap();
                if low < edges[0] || high > edges[1] {
                    continue; // It takes from two cuts of the laboratory.
                }
                let got = held.get(&ix).copied().unwrap_or(0) as f64;
                assert!(
                    (got - 5.0 * each).abs() < 5.0,
                    "{account:?} {low} °C: {got}"
                );
            }
        }
    }
    // Nobody gets a part without the atoms that it takes, in any slot.
    for (ix, row) in cut.rows() {
        let of = |account| cut.bound(account).unwrap().get(ix).copied().unwrap_or(0);
        let [_, _, s, n, o, ..] = row.bulk_umol;
        assert!(of(CutAccount::RefractorySulfur) <= s, "{ix:?}");
        assert!(of(CutAccount::BasicNitrogen) <= n, "{ix:?}");
        assert!(2 * of(CutAccount::Acid) <= o, "{ix:?}");
    }
    // The elements add up as they did, and move by no more than the grains of a slot.
    for (ix, row) in cut.rows() {
        for (now, then) in row.bulk_umol.iter().zip(plain.rows()[ix].bulk_umol) {
            assert!((now - then).abs() <= 15, "{ix:?}: {now} {then}");
        }
    }
    let total = |cut: &AssayCut<_>, i: usize| -> i64 {
        cut.rows().values().map(|row| row.bulk_umol[i]).sum()
    };
    for i in 0..7 {
        let whole = CUTS.iter().map(|cut| cut[i]).sum::<i64>() + REST[i];
        assert_eq!((total(&cut, i), total(&plain, i)), (whole, whole));
    }
}

/// Other acids than carboxylic ones take less oxygen, and many laboratories measure no oxygen at all.
#[test]
fn a_measured_crude_may_have_less_oxygen_than_its_acids_need() {
    let mut cuts = CUTS;
    cuts[1][4] = 0;
    cuts[2][4] = 40_010;
    let grant = digest("grant");
    let rights = AssayRights::AdmittedForCutting { grant };
    let real = assay_of(cuts, Some(REST), rights);
    let real = real.with_contaminants(profile()).unwrap();
    let cut = cut(&real);
    let acid = cut.bound(CutAccount::Acid).unwrap();
    assert_eq!(acid.values().sum::<i64>(), 499 + 4_007 + 40_009 + 21_001);
    let oxygen: i64 = cut.rows().values().map(|row| row.bulk_umol[4]).sum();
    assert_eq!(oxygen, 1_003 + 40_010 + 60_013);

    // Who makes up a crude says that its acids are carboxylic.
    let toy = assay_of(cuts, Some(REST), AssayRights::Synthetic);
    let error = toy.with_contaminants(profile()).unwrap_err();
    assert_eq!(
        error,
        ContaminantError::MoreThanItsElement(CutAccount::Acid, 1)
    );
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(
        (refusal.code().value(), refusal.raised_by()),
        (105, "forl-assay")
    );
}

#[test]
fn unknown_contaminant_203() {
    let code = |error: ContaminantError| {
        let refusal = error.to_refusal().unwrap().unwrap();
        (refusal.code().value(), refusal.exit().value())
    };
    // An assay without a word about them.
    let silent = cut(&assay());
    for contaminant in Contaminant::ALL {
        let error = silent.contaminant(contaminant).unwrap_err();
        assert_eq!(error, ContaminantError::Unknown(contaminant));
        assert_eq!(code(error), (203, 3));
    }
    // One that knows all but the mercury and the acid.
    let some = readings()
        .into_iter()
        .filter(|(c, _)| *c != Contaminant::Mercury);
    let curves = BOUND
        .into_iter()
        .filter(|(account, ..)| *account != CutAccount::Acid);
    let some = ContaminantProfile::new(digest("some"), some, curves.map(curve)).unwrap();
    let cut = cut(&assay().with_contaminants(some).unwrap());
    let mercury = cut.contaminant(Contaminant::Mercury).unwrap_err();
    assert_eq!(code(mercury), (203, 3));
    let acid = cut.bound(CutAccount::Acid).unwrap_err();
    assert_eq!(acid, ContaminantError::UnknownInCuts(CutAccount::Acid));
    assert_eq!(code(acid), (203, 3));
    let arsenic = cut.contaminant(Contaminant::Arsenic).unwrap();
    assert_eq!((arsenic.amount, arsenic.estimated), (6_000, true));
    // Zero is a reading like any other.
    let none = Reading {
        amount: 0,
        estimated: false,
    };
    let none = [(Contaminant::Mercury, none)];
    let none = ContaminantProfile::new(digest("none"), none, []).unwrap();
    assert_eq!(none.reading(Contaminant::Mercury).unwrap().amount, 0);
}

#[test]
fn a_profile_that_cannot_be_is_refused() {
    use ContaminantError::*;
    let new = |whole: Vec<_>, curves: Vec<_>| ContaminantProfile::new(digest("p"), whole, curves);
    let water = |amount| {
        let estimated = false;
        (Contaminant::Water, Reading { amount, estimated })
    };
    let acid = curve(BOUND[2]);
    let coke = BoundCurve {
        account: CutAccount::ConradsonCarbon,
        ..acid.clone()
    };
    assert_eq!(new(vec![water(1), water(1)], vec![]), Err(Twice));
    assert_eq!(
        new(vec![water(-1)], vec![]),
        Err(Negative(Contaminant::Water))
    );
    assert_eq!(new(vec![], vec![acid.clone(); 2]), Err(Twice));
    assert_eq!(
        new(vec![], vec![coke]),
        Err(NoCurve(CutAccount::ConradsonCarbon))
    );

    let try_on = |assay: AssayRevision, change: &dyn Fn(&mut BoundCurve)| {
        let mut acid = acid.clone();
        change(&mut acid);
        let known = assay.with_contaminants(new(vec![], vec![acid]).unwrap());
        known.map(|_| ()).unwrap_err()
    };
    let malformed: [&dyn Fn(&mut BoundCurve); 6] = [
        &|c| _ = c.through.pop(),
        &|c| c.through.clear(),
        &|c| c.through[0] = 1,
        &|c| c.through[2] = c.through[1] - 1,
        &|c| c.residue = -1,
        &|c| c.residue = i64::MAX,
    ];
    for (i, change) in malformed.into_iter().enumerate() {
        assert_eq!(try_on(assay(), change), Malformed(CutAccount::Acid), "{i}");
    }
    let open = assay_of(CUTS, None, AssayRights::Synthetic);
    assert_eq!(try_on(open, &|_| {}), NoResidue(CutAccount::Acid));
    // One acid more than there are pairs of oxygen atoms, in the last cut and in the residue.
    let more = try_on(assay(), &|c| c.through[3] = c.through[2] + 40_011);
    assert_eq!(more, MoreThanItsElement(CutAccount::Acid, 2));
    let more = try_on(assay(), &|c| c.residue = 30_007);
    assert_eq!(more, MoreThanItsElement(CutAccount::Acid, 3));
    // What contains more sulfur than there is contradicts itself on a real crude too.
    let grant = digest("grant");
    let real = assay_of(CUTS, Some(REST), AssayRights::AdmittedForCutting { grant });
    let sulfur = curve((CutAccount::RefractorySulfur, [40_002, 0, 0], 0));
    let sulfur = new(vec![], vec![sulfur]).unwrap();
    let error = real.with_contaminants(sulfur).unwrap_err();
    assert_eq!(error, MoreThanItsElement(CutAccount::RefractorySulfur, 0));
}

type Change<'a> = &'a dyn Fn(&mut Vec<(Contaminant, Reading)>, &mut BoundCurve);

#[test]
fn what_is_known_is_part_of_the_identity() {
    let plain = assay();
    let known = plain.clone().with_contaminants(profile()).unwrap();
    assert_ne!(known.digest(), plain.digest());
    assert_ne!(cut(&known).digest(), cut(&plain).digest());
    assert_eq!(known.contaminants(), Some(&profile()));
    // The last word counts, however often somebody spoke.
    let again = known.clone().with_contaminants(profile()).unwrap();
    assert_eq!(again.digest(), known.digest());
    // Another oil of which the same is known is another oil.
    let mut cuts = CUTS;
    cuts[0][0] += 1;
    let other = assay_of(cuts, Some(REST), AssayRights::Synthetic);
    let other = other.with_contaminants(profile()).unwrap();
    assert_ne!(other.digest(), known.digest());

    let mut seen = BTreeSet::from([plain.digest(), known.digest()]);
    let with = |source: &str, change: Change| {
        let (mut whole, mut acid) = (readings(), curve(BOUND[2]));
        change(&mut whole, &mut acid);
        let curves = [curve(BOUND[0]), curve(BOUND[1]), acid];
        let profile = ContaminantProfile::new(digest(source), whole, curves).unwrap();
        plain.clone().with_contaminants(profile).unwrap().digest()
    };
    let changes: [(&str, Change); 7] = [
        ("a third laboratory", &|_, _| {}),
        ("another laboratory", &|whole, _| whole[4].1.amount += 1),
        ("another laboratory", &|whole, _| {
            whole[4].1.estimated = true
        }),
        ("another laboratory", &|whole, _| _ = whole.remove(4)),
        ("another laboratory", &|_, acid| acid.through[1] += 1),
        ("another laboratory", &|_, acid| acid.residue -= 1),
        ("another laboratory", &|_, acid| acid.estimated = true),
    ];
    for (i, (source, change)) in changes.into_iter().enumerate() {
        assert!(seen.insert(with(source, change)), "change {i}");
    }
}

fn card(grade: &str, method: WieheMethod, sbn: u32, ins: u32, density: u64) -> WieheCard {
    WieheCard {
        revision: digest(grade),
        evidence: digest("card"),
        method,
        density_fg_per_ul: density,
        sbn_milli: 1000 * sbn,
        in_milli: 1000 * ins,
    }
}
/// A litre of each weighs the same, so shares by mass are shares by volume.
fn toy(margin_milli: u32) -> WieheScreen {
    let cards = [
        card("H", WieheMethod::SyntheticFixture, 60, 40, 850),
        card("P", WieheMethod::SyntheticFixture, 20, 0, 850),
    ];
    WieheScreen::new(cards, margin_milli).unwrap()
}
/// H and P mixed at once, with this many hundredths of P.
fn blend(screen: &WieheScreen, p: i128) -> FillAssessment {
    let rows = [(digest("H"), 850 * (100 - p)), (digest("P"), 850 * p)];
    screen.assess_fill(&[], &rows).unwrap()
}

#[test]
fn the_toy_pair_of_the_plan() {
    let screen = toy(1400);
    let said: Vec<_> = [60, 50, 25, 10, 5].map(|p| blend(&screen, p)).into();
    let verdicts: Vec<_> = said.iter().map(FillAssessment::worst).collect();
    use CompatVerdict::*;
    assert_eq!(
        verdicts,
        [Incompatible, Incompatible, Marginal, Marginal, Compatible]
    );
    let quarter = CompatMargin::Ratio(Fraction {
        numerator: 5,
        denominator: 4,
    });
    assert_eq!(said[2].closing().margin, quarter);
    // Without the margin of the patents a quarter of P is well.
    assert_eq!(blend(&toy(1000), 25).worst(), Compatible);
    for one in &said {
        assert_eq!(one.card_origin().to_string(), "TOY");
    }
    // One oil alone is what it is.
    let alone = blend(&screen, 0).closing();
    assert_eq!(
        (alone.sbn_milli_times_ul.numerator, alone.max_in_milli),
        (60_000 * 100, 40_000)
    );
}

#[test]
fn order_of_addition() {
    let screen = toy(1000);
    let (h, p) = ([(digest("H"), 850 * 75)], [(digest("P"), 850 * 25)]);
    let h_into_p = screen.assess_fill(&p, &h).unwrap();
    let p_into_h = screen.assess_fill(&h, &p).unwrap();
    assert_eq!(h_into_p.closing(), p_into_h.closing());
    assert_eq!(h_into_p.worst(), CompatVerdict::Incompatible);
    assert_eq!(p_into_h.worst(), CompatVerdict::Compatible);
}

/// What comes in makes the mixture sound from the first drop, and the tank was at its limit before it came.
#[test]
fn a_heel_at_its_limit_counts() {
    let cards = [
        card("edge", WieheMethod::SyntheticFixture, 40, 40, 850),
        card("sound", WieheMethod::SyntheticFixture, 90, 20, 850),
    ];
    let screen = WieheScreen::new(cards, 1000).unwrap();
    let (edge, sound) = ([(digest("edge"), 850)], [(digest("sound"), 850)]);
    let fill = screen.assess_fill(&edge, &sound).unwrap();
    use CompatVerdict::*;
    assert_eq!(fill.opening().unwrap().verdict, Incompatible);
    assert_eq!(
        (fill.closing().verdict, fill.incompatible_span()),
        (Compatible, None)
    );
    assert_eq!(fill.worst(), Incompatible);
    assert!(screen.admit_fill(&edge, &sound).is_err());
}

/// One made-up card is enough to make the answer TOY, and only if its oil is there.
#[test]
fn an_answer_says_what_it_rests_on() {
    let screen = WieheScreen::new(
        [
            card("A", WieheMethod::D7157, 70, 30, 900),
            card("B", WieheMethod::HeptaneDilution, 90, 50, 950),
            card("P", WieheMethod::SyntheticFixture, 20, 0, 850),
        ],
        1000,
    )
    .unwrap();
    let origin = |heel: &str, cargo: &str| {
        let fill = screen.assess_fill(&[(digest(heel), 9)], &[(digest(cargo), 9)]);
        fill.unwrap().card_origin()
    };
    assert_eq!(origin("A", "B"), CardOrigin::Sourced);
    assert_eq!(origin("A", "B").to_string(), "SOURCED");
    assert_eq!(origin("A", "P"), CardOrigin::Toy);
    assert_eq!(origin("P", "B"), CardOrigin::Toy);
    let empty = screen.assess_fill(&[(digest("P"), 0)], &[(digest("B"), 9)]);
    assert_eq!(empty.unwrap().card_origin(), CardOrigin::Sourced);

    let missing = screen
        .assess_fill(&[], &[(digest("nobody"), 1)])
        .unwrap_err();
    let refusal = missing.to_refusal().unwrap().unwrap();
    assert_eq!(
        (refusal.code().value(), refusal.raised_by()),
        (203, "forl-assay")
    );
    assert_eq!(CompatError::EmptyFill.to_refusal().unwrap(), None);
}

fn known<'a>(rows: &'a [(Digest32, i128)], none: &'a BTreeSet<Digest32>) -> Stock<'a> {
    Stock {
        known: rows,
        rest_fg: 0,
        may_be: none,
    }
}

#[test]
fn residual_origin_unresolved() {
    let (screen, none) = (toy(1000), BTreeSet::new());
    let grades = |names: &[&str]| names.iter().map(|n| digest(n)).collect::<BTreeSet<_>>();
    let either = grades(&["H", "P"]);
    // 55 parts of H, 40 of P, and 5 of which nobody knows whether they are H or P: S_BN 44 or 42, over 40 either way.
    let mix = [(digest("H"), 850 * 55), (digest("P"), 850 * 40)];
    let rest = |parts: i128, may_be| Stock {
        known: &mix,
        rest_fg: 850 * parts,
        may_be,
    };
    let nothing = known(&[], &none);
    let few = screen.assess_with_rest(nothing, rest(5, &either)).unwrap();
    assert_eq!(few.verdict, CompatVerdict::Compatible);
    // With 20 parts it depends.
    let many = screen.assess_with_rest(nothing, rest(20, &either)).unwrap();
    assert_eq!(many.verdict, CompatVerdict::Unresolved);
    assert_eq!(many.worst.worst(), CompatVerdict::Incompatible);
    // If it can only be H, it does not.
    let h = grades(&["H"]);
    let sure = screen.assess_with_rest(nothing, rest(20, &h)).unwrap();
    assert_eq!(sure.verdict, CompatVerdict::Compatible);
    // A tank of P takes no H, whatever else is in it.
    let p = [(digest("P"), 850 * 90)];
    let tank = Stock {
        known: &p,
        rest_fg: 850,
        may_be: &either,
    };
    let cargo = [(digest("H"), 850 * 10)];
    let said = screen.assess_with_rest(tank, known(&cargo, &none)).unwrap();
    assert_eq!(said.verdict, CompatVerdict::Incompatible);
    // P with a rest that may be a trace of H: nothing falls out of P alone, and out of the trace something does.
    let trace = screen.assess_with_rest(nothing, Stock { known: &p, ..tank });
    assert_eq!(trace.unwrap().verdict, CompatVerdict::Unresolved);

    // With no rest it is the plain screen.
    let plain = screen.assess_fill(&p, &cargo).unwrap();
    let same = screen.assess_with_rest(known(&p, &none), known(&cargo, &none));
    assert_eq!(same.unwrap().worst, plain);
    // Only what is safe whatever the rest is gets in, and the refusal says whether it is certain.
    let admit = |heel, cargo| screen.admit_with_rest(heel, cargo);
    let (worst, evidence) = admit(nothing, rest(5, &either)).unwrap();
    assert_eq!((&worst, evidence), (&few.worst, few.worst.digest()));
    let open = Err(CompatError::Unresolved(Box::new(many.worst)));
    assert_eq!(admit(nothing, rest(20, &either)), open);
    let shut = Err(CompatError::PathRefused(Box::new(said.worst)));
    assert_eq!(admit(tank, known(&cargo, &none)), shut);
    let nobody = Stock {
        known: &p,
        rest_fg: 1,
        may_be: &none,
    };
    let error = screen.assess_with_rest(nothing, nobody);
    assert_eq!(error, Err(CompatError::NoCandidates));
    let stranger = grades(&["H", "nobody"]);
    let error = screen.assess_with_rest(nothing, rest(1, &stranger));
    assert_eq!(error, Err(CompatError::UnknownCard(digest("nobody"))));
}

/// Every rest that can be, in steps of a quarter, says what the screen says of all of them. And where it says that it depends, it does.
#[test]
fn the_rest_is_no_better_and_no_worse_than_said() {
    let grades = ["a", "b", "c"];
    let mut dice = 88_172_645_463_325_252_u64;
    let mut roll = |n: u64| {
        dice ^= dice << 13;
        dice ^= dice >> 7;
        dice ^= dice << 17;
        dice % n
    };
    let mut counts = BTreeMap::<CompatVerdict, u32>::new();
    let mut open_and_shut = 0;
    for _ in 0..400 {
        let cards = grades.map(|grade| {
            let (sbn, ins) = (20 + roll(60) as u32, roll(50) as u32);
            card(
                grade,
                WieheMethod::SyntheticFixture,
                sbn,
                ins,
                800 + roll(200),
            )
        });
        let screen = WieheScreen::new(cards, 1200).unwrap();
        let heel = [(digest("a"), 1_000 * roll(40) as i128)];
        let cargo = [(digest("b"), 1_000 * (1 + roll(40)) as i128)];
        let may_be: BTreeSet<_> = grades.iter().map(|g| digest(g)).collect();
        let rests = [4_000 * roll(4) as i128, 4_000 * roll(4) as i128];
        let stock = |known, rest_fg| Stock {
            known,
            rest_fg,
            may_be: &may_be,
        };
        let said = screen.assess_with_rest(stock(&heel, rests[0]), stock(&cargo, rests[1]));
        let said = said.unwrap();
        // The ways to put four quarters into three grades.
        let shares = (0..5).flat_map(|a| (0..5 - a).map(move |b| [a, b, 4 - a - b]));
        let shares: Vec<[i128; 3]> = shares.collect();
        let mut seen = BTreeSet::new();
        for of_heel in &shares {
            for of_cargo in &shares {
                let with = |known: &[(Digest32, i128)], rest: i128, share: &[i128; 3]| {
                    let parts = grades.iter().zip(share);
                    let parts = parts.map(|(grade, n)| (digest(grade), rest / 4 * n));
                    known.iter().copied().chain(parts).collect::<Vec<_>>()
                };
                let heel = with(&heel, rests[0], of_heel);
                let cargo = with(&cargo, rests[1], of_cargo);
                let fill = screen.assess_fill(&heel, &cargo).unwrap();
                assert!(fill.worst() <= said.worst.worst(), "{said:?} {fill:?}");
                seen.insert(fill.worst());
            }
        }
        *counts.entry(said.verdict).or_default() += 1;
        if said.verdict == CompatVerdict::Unresolved {
            open_and_shut += u32::from(seen.len() == 1);
        } else {
            assert_eq!(seen, BTreeSet::from([said.verdict]), "{said:?}");
        }
    }
    // It leaves open what the quarters do not show only for a trace, or where no single rest is best everywhere on the way.
    assert!(open_and_shut <= 40, "{open_and_shut}");
    assert!(
        counts.len() == 4 && counts.values().all(|n| *n > 8),
        "{counts:?}"
    );
}
