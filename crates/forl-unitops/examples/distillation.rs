//! Synthetic two-component distillation train for exercising the operating controls.
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::cdu::Draw;
use forl_unitops::column::{ColumnBoundary, run_column};
use forl_unitops::pumparound::PumparoundCard;
use forl_unitops::separation::{FlashBinding, FlashConditions, flash_inventory};
use forl_unitops::vacuum::wash_flash_products;
use forl_unitops::wash::WashZoneLaw;
use std::collections::BTreeMap;

fn checked<T, E: std::fmt::Debug>(value: Result<T, E>) -> Result<T, String> {
    value.map_err(|error| format!("{error:?}"))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        return Err(
            "usage: distillation <first-draw-K> <pumparound-J/h> <vacuum-Pa> <wash-kg/h>".into(),
        );
    }
    let first_draw_k = checked(args[0].parse())?;
    let duty = checked(args[1].parse())?;
    let vacuum_pa = checked(args[2].parse())?;
    let wash = checked(args[3].parse())?;
    let revision = DependencyRef {
        kind: checked(ReferenceKind::parse("example-assay"))?,
        digest: Digest32::of("example", b"two-component-distillation-v1"),
    };
    let mut slots = Vec::new();
    for (i, (name, h, c)) in [("fixture.light", 14, 6), ("fixture.heavy", 22, 10)]
        .into_iter()
        .enumerate()
    {
        slots.push((
            ComponentIx(i as u32),
            ComponentKind::DefinedSpecies {
                species: checked(SpeciesToken::parse(name))?,
                atoms: vec![(1, h), (6, c)].into(),
                standard_state: checked(ReferenceKind::parse("liquid"))?,
            },
        ));
    }
    let weights = checked(AtomicWeights::new(
        revision.digest,
        &[(1, 1_000_000), (6, 12_000_000)],
    ))?;
    let layout = checked(ComponentLayout::new(revision, slots))?;
    // One hour of feed. Each species supplies 1000 mol using the fixture weights.
    let feed = checked(StreamInventory::new(
        &layout,
        [0, 1].map(|i| {
            (
                ComponentIx(i),
                MaterialAmount::Species {
                    umol: 1_000_000_000,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    ))?;
    let properties = BTreeMap::from([
        (
            ComponentIx(0),
            checked(LeeKeslerCard::new(510.0, 3.0e6, 0.30, 300.0, 495.0))?,
        ),
        (
            ComponentIx(1),
            checked(LeeKeslerCard::new(620.0, 2.1e6, 0.49, 300.0, 495.0))?,
        ),
    ]);
    let pump = checked(PumparoundCard::new(100, 300_000, 2.0, 1.0, 2, 32))?;
    let column = checked(run_column(
        &layout,
        &feed,
        &weights,
        3600,
        &properties,
        &BTreeMap::new(),
        &[
            ColumnBoundary {
                outlet: Draw::Naphtha,
                temperature_k: first_draw_k,
                requested_kg_per_hour: 64,
                duty_j_per_hour: duty,
                pumparound: pump,
            },
            ColumnBoundary {
                outlet: Draw::Diesel,
                temperature_k: 420.0,
                requested_kg_per_hour: 40,
                duty_j_per_hour: 0,
                pumparound: pump,
            },
        ],
    ))?;
    let bindings = properties
        .into_iter()
        .map(|(i, card)| (i, FlashBinding::Defined(card)))
        .collect();
    let flash = checked(flash_inventory(
        &layout,
        column.products.stream(Draw::AtmosphericResidue),
        &weights,
        &bindings,
        &BTreeMap::new(),
        FlashConditions {
            temperature_k: 390.0,
            pressure_pa: vacuum_pa,
            beta_tolerance: 1e-12,
            iterations: 48,
            recovery_denominator: 1_000_000,
        },
    ))?;
    let law = checked(WashZoneLaw::new(5.0, 0.02, 0.10, 1_000_000))?;
    let vacuum = checked(wash_flash_products(&layout, flash, &law, wash))?;
    let naphtha = column.products.stream(Draw::Naphtha);
    let diesel = column.products.stream(Draw::Diesel);
    let products = [
        naphtha.clone(),
        diesel.clone(),
        vacuum.overhead,
        vacuum.bottoms,
    ];
    if checked(StreamInventory::mix(&layout, &products))? != feed {
        return Err("product material differs from feed".into());
    }
    println!("product,mass_kg,light_component_kg");
    for (name, product) in ["naphtha", "diesel", "vacuum_overhead", "vacuum_residue"]
        .into_iter()
        .zip(&products)
    {
        let mass = checked(weights.mass_fg(&checked(product.elements(&layout))?))?;
        let light = checked(product.cut_mass_fg(&layout, &weights, ComponentIx(0)))?;
        println!(
            "{name},{:.6},{:.6}",
            mass as f64 / 1.0e18,
            light as f64 / 1.0e18
        );
    }
    eprintln!(
        "vacuum phase={:?} vapor mole fraction={:.6} entrained parts={}/{}",
        vacuum.equilibrium.phase,
        vacuum.equilibrium.vapor_fraction,
        vacuum.applied_entrained_parts,
        vacuum.wash.total_parts
    );
    Ok(())
}
