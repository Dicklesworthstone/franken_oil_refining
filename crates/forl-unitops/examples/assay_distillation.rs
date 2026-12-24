//! Distill a measured synthetic assay at sample size or a declared cargo mass.
//!
//! numbers: invented
use forl_assay::{
    AsOf, AssayAmounts, AssayBook, AssayEvidence, AssayKnot, AssayRevision, AssayRights,
    DependencyRef, Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs,
    TimeAxis,
};
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_stream::{AtomicWeights, StreamInventory};
use forl_types::WorldId;
use forl_unitops::cdu::{
    Draw,
    assay::{AssayedCharge, AtmosphericCutpoints},
};

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.example.assay-distillation", label.as_bytes())
}

pub fn fixture() -> (AssayBook, ReferenceKind, TbpBasisPair, TimeAxis) {
    let axis = TimeAxis::Sim(WorldId::parse("synthetic-assay").unwrap());
    let batch = ReferenceKind::parse("cargo-001").unwrap();
    let method = DependencyRef {
        kind: ReferenceKind::parse("measured-atmospheric-tbp").unwrap(),
        digest: digest("measured-AET-and-element-columns"),
    };
    let evidence = AssayEvidence {
        grade: GradeToken::parse("grade:synthetic-medium").unwrap(),
        batch: batch.clone(),
        method: method.clone(),
        sampling: digest("sample-001"),
        custody: digest("sample-custody-001"),
        source: digest("synthetic-75-25"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(100)),
            Some(SimTimeNs(0)),
            SimTimeNs(5),
            SimTimeNs(7),
            None,
        )
        .unwrap(),
    };
    // The same elemental composition at each cut makes the mass fractions
    // independently checkable. One unit contains 1 µmol C and 2 µmol H.
    let amount = |units| AssayAmounts {
        bulk_umol: [units, 2 * units, 0, 0, 0, 0, 0],
        ..Default::default()
    };
    let knots =
        [(100, 0), (150, 20), (200, 45), (250, 75)].map(|(temperature_c, units)| AssayKnot {
            temperature_c,
            cumulative: amount(units),
        });
    let revision = AssayRevision::new(evidence, knots.to_vec(), Some(amount(25))).unwrap();
    let book = AssayBook::new(EvidenceLane::SyntheticTruth, vec![revision]).unwrap();
    (book, batch, TbpBasisPair::new(&method, &[]).unwrap(), axis)
}

fn checked<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|error| format!("{error:?}"))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let final_cut = match args.next() {
        Some(value) => checked(value.parse::<i16>())?,
        None => 250,
    };
    let cargo_request = match (args.next(), args.next(), args.next()) {
        (None, None, None) => None,
        (Some(kg), Some(tolerance_mg), None) => Some((
            i128::from(checked(kg.parse::<u64>())?) * 1_000_000_000_000_000_000,
            u128::from(checked(tolerance_mg.parse::<u64>())?) * 1_000_000_000_000,
        )),
        _ => {
            return Err(
                "usage: assay_distillation [final-cut-degrees-C [cargo-kg tolerance-mg]]".into(),
            );
        }
    };
    let (book, batch, basis, axis) = fixture();
    let cutoff = checked(AsOf::at(axis, SimTimeNs(7)))?;
    let revision = checked(book.select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff))?;
    let cut = checked(revision.cut_at(SimTimeNs(0), &cutoff, &basis, &IntegerApportioner))?;
    let companions = checked(StreamInventory::new(cut.layout(), [], []))?;
    let sample = checked(AssayedCharge::from_cut(&cut, &companions))?;
    let weights = checked(AtomicWeights::new(
        digest("integer-weights"),
        &[(6, 12_000_000), (1, 1_000_000)],
    ))?;
    let cargo = match cargo_request {
        Some((mass, tolerance)) => Some(checked(sample.scale_to_cargo(
            digest("synthetic-lift-001"),
            &weights,
            mass,
            tolerance,
        ))?),
        None => None,
    };
    let charge = match cargo.as_ref() {
        Some(cargo) => {
            println!(
                "requested_cargo_fg={} realized_cargo_fg={}",
                cargo.requested_mass_fg(),
                cargo.realized_mass_fg()
            );
            cargo.charge()
        }
        None => &sample,
    };
    let bounds = checked(AtmosphericCutpoints::new([-50, 150, 150, 200, final_cut]))?;
    let products = checked(charge.distill(bounds, []))?;
    println!(
        "lane=synthetic gate_eligible=false measured_endpoint_c={} assay={} projection={}",
        cut.endpoint_c(),
        charge.revision_digest(),
        charge.projection_digest()
    );
    println!("draw,mass_fg");
    for draw in Draw::ALL {
        let atoms = checked(products.stream(draw).elements(charge.layout()))?;
        println!("{draw:?},{}", checked(weights.mass_fg(&atoms))?);
    }
    let recovered = checked(StreamInventory::mix(charge.layout(), &products.streams))?;
    if &recovered != charge.inventory() {
        return Err("draw inventories do not reconstruct the admitted assay charge".into());
    }
    Ok(())
}
