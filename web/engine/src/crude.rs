//! Real crude through FORL's own assay, distillation and blending code.
//!
//! The readings are the US Department of Energy's, from the eight crudes in the
//! Strategic Petroleum Reserve (data/assays.json). This file turns one barrel of
//! each into whole micromoles of atoms and hands them to the library. Two fills
//! are needed, because the laboratory leaves the cells blank: hydrogen in the
//! three lightest cuts, which comes from density, and carbon, which is the rest
//! of the measured mass.

use crate::json::{self, Json, Out};
use crate::{Reply, need_i64, refusal};
use forl_assay::{
    AsOf, AssayAmounts, AssayCut, AssayEvidence, AssayKnot, AssayRevision, AssayRights,
    DependencyRef, Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs,
    TimeAxis,
};
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, TbpBasisPair, TbpGrid};
use forl_stream::blend::{BlendGrade, BlendInput, CharacterizedStock, RefutasCard};
use forl_stream::{
    AtomicWeights, ElementMassFractionLimit, ElementQualitySpec, MaterialAmount, StreamInventory,
};
use forl_types::{PassportId, WorldId};
use forl_unitops::cdu::{
    Draw,
    assay::{AssayedCharge, AtmosphericCutpoints},
};
use std::fmt::Debug;

const ASSAYS: &str = include_str!("../../data/assays.json");
/// Upper edge of each measured cut, to the nearest whole degree Celsius. The
/// last is 1050 °F, on the five-degree grid the cutpoints use.
const EDGES_C: [i16; 9] = [-50, 20, 79, 121, 191, 277, 343, 454, 565];
/// Grams of water at 60 °F in a 42-gallon barrel, times 1000.
const BARREL_WATER_MG: i128 = 158_830_852;
/// Femtograms per nanomole: C, H, S, N, O, Ni, V.
const WEIGHTS: [(u8, i64); 7] = [
    (6, 12_011_000),
    (1, 1_008_000),
    (16, 32_060_000),
    (7, 14_007_000),
    (8, 15_999_000),
    (28, 58_693_400),
    (23, 50_941_500),
];

pub fn said<T, E: Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn pin(label: &str) -> Digest32 {
    Digest32::of("forl.web.crude", label.as_bytes())
}
fn kind(name: &str) -> Result<ReferenceKind, String> {
    said(ReferenceKind::parse(name))
}
pub fn weights() -> Result<AtomicWeights, String> {
    said(AtomicWeights::new(pin("standard-atomic-weights"), &WEIGHTS))
}

/// A decimal reading in millionths. Blank cells read as nothing found.
pub fn micro(row: &Json, key: &str) -> Result<i128, String> {
    let Some(text) = row.str(key) else {
        return Ok(0);
    };
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = format!(
        "{whole}{:0<6}",
        part.get(..part.len().min(6)).unwrap_or(part)
    );
    digits.parse().map_err(|_| format!("`{key}` reads {text}"))
}

pub fn table() -> Result<Json, String> {
    json::parse(ASSAYS)
}
pub fn find<'a>(all: &'a Json, id: &str) -> Result<&'a Json, String> {
    all.arr("crudes")
        .iter()
        .find(|c| c.str("id") == Some(id))
        .ok_or_else(|| format!("no assay for `{id}`"))
}

/// The atoms in one measured fraction. Carbon is whatever mass the other
/// readings leave, so the fraction weighs what the laboratory weighed.
fn atoms(row: &Json, mass_ug: i128) -> Result<AssayAmounts, String> {
    let density = micro(row, "density")?;
    let hydrogen_pct = match micro(row, "hydrogen")? {
        // Butane, for the gas. Below 250 °F: 26 − 15 × density, by mass.
        0 if density == 0 => 17_340_000,
        0 => 26_000_000 - 15 * density,
        read => read,
    };
    // Millionths of a percent, and millionths of a part per million.
    let percent = |pct: i128, z: usize| mass_ug * pct / (100 * i128::from(WEIGHTS[z].1));
    let ppm = |v: i128, z: usize| mass_ug * v / (1_000_000 * i128::from(WEIGHTS[z].1));
    let [h, s, n] = [
        percent(hydrogen_pct, 1),
        percent(micro(row, "sulfur")?, 2),
        percent(micro(row, "nitrogen")?, 3),
    ];
    let [ni, v] = [
        ppm(micro(row, "nickel")?, 5),
        ppm(micro(row, "vanadium")?, 6),
    ];
    let weigh = |umol: i128, z: usize| umol * i128::from(WEIGHTS[z].1);
    let rest =
        mass_ug * 1_000_000 - weigh(h, 1) - weigh(s, 2) - weigh(n, 3) - weigh(ni, 5) - weigh(v, 6);
    let c = rest / i128::from(WEIGHTS[0].1);
    let mut bulk_umol = [0; 7];
    for (to, from) in bulk_umol.iter_mut().zip([c, h, s, n, 0, ni, v]) {
        *to = said(i64::try_from(from))?;
    }
    Ok(AssayAmounts {
        bulk_umol,
        ..Default::default()
    })
}

/// One barrel's fractions in micrograms: eight distilled cuts, then the residue.
fn masses(crude: &Json) -> Result<Vec<i128>, String> {
    let barrel_ug = micro(crude, "density")? * BARREL_WATER_MG / 1000;
    let mut parts = Vec::new();
    for row in crude.arr("cuts") {
        parts.push(micro(row, "mass")?);
    }
    parts.push(micro(
        crude.get("vacuum_residue").ok_or("no residue")?,
        "mass",
    )?);
    let whole: i128 = parts.iter().sum();
    Ok(parts.into_iter().map(|p| barrel_ug * p / whole).collect())
}

/// The barrel as FORL's own measured revision: cumulative atoms by temperature.
fn revision(crude: &Json) -> Result<(AssayRevision, TbpBasisPair, AsOf<SimTimeNs>), String> {
    let id = crude.str("id").unwrap_or("");
    let method = DependencyRef {
        kind: kind("measured-atmospheric-tbp")?,
        digest: pin("spr-comprehensive-analysis"),
    };
    let axis = TimeAxis::Sim(said(WorldId::parse("spr-assays"))?);
    let evidence = AssayEvidence {
        grade: said(GradeToken::parse(&format!("grade:{id}")))?,
        batch: kind(id)?,
        method: method.clone(),
        sampling: pin("spr-stream-sample"),
        custody: pin("doe-spr-crude-oil-assays"),
        source: Digest32::of("forl.web.assays", ASSAYS.as_bytes()),
        // A United States government publication.
        rights: AssayRights::AdmittedForCutting {
            grant: pin("us-government-work"),
        },
        lane: EvidenceLane::PublicObserved,
        stamp: said(QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(100)),
            Some(SimTimeNs(0)),
            SimTimeNs(1),
            SimTimeNs(1),
            None,
        ))?,
    };
    let parts = masses(crude)?;
    let mut sum = [0i64; 7];
    let mut knots = vec![AssayKnot {
        temperature_c: EDGES_C[0],
        cumulative: AssayAmounts::default(),
    }];
    for ((row, &mass), &temperature_c) in crude.arr("cuts").iter().zip(&parts).zip(&EDGES_C[1..]) {
        for (total, more) in sum.iter_mut().zip(atoms(row, mass)?.bulk_umol) {
            *total += more;
        }
        knots.push(AssayKnot {
            temperature_c,
            cumulative: AssayAmounts {
                bulk_umol: sum,
                ..Default::default()
            },
        });
    }
    let residue = atoms(crude.get("vacuum_residue").ok_or("no residue")?, parts[8])?;
    Ok((
        said(AssayRevision::new(evidence, knots, Some(residue)))?,
        said(TbpBasisPair::new(&method, &[]))?,
        said(AsOf::at(axis, SimTimeNs(1)))?,
    ))
}

type Cut = AssayCut<ApportionmentReceipt>;
fn cut(crude: &Json) -> Result<Cut, String> {
    let (revision, basis, cutoff) = revision(crude)?;
    said(revision.cut_at(SimTimeNs(0), &cutoff, &basis, &IntegerApportioner))
}

/// Liquid volume below each boundary, in microbarrels. The laboratory measured
/// a volume for each cut; inside a cut it spreads evenly by temperature.
fn volume_below(crude: &Json, at_c: i16) -> Result<i128, String> {
    let mut below = 0;
    let mut whole = micro(crude.get("vacuum_residue").ok_or("no residue")?, "volume")?;
    for (row, edge) in crude.arr("cuts").iter().zip(EDGES_C.windows(2)) {
        let volume = micro(row, "volume")?;
        whole += volume;
        let inside = i128::from(at_c.clamp(edge[0], edge[1]) - edge[0]);
        below += volume * inside / i128::from(edge[1] - edge[0]);
    }
    Ok(below * 1_000_000 / whole)
}

const DRAWS: [(Draw, &str); 6] = [
    (Draw::OffGas, "gas"),
    (Draw::Naphtha, "naphtha"),
    (Draw::Kerosene, "kerosene"),
    (Draw::Diesel, "diesel"),
    (Draw::AtmosphericGasOil, "gasoil"),
    (Draw::AtmosphericResidue, "residue"),
];

/// Distil one barrel at the visitor's cutpoints, and count what came out.
pub fn barrel(req: &Json, out: &mut Out) -> Reply {
    let all = table()?;
    let crude = find(&all, req.str("crude").unwrap_or(""))?;
    let cut = cut(crude)?;
    let mut bounds = [20i16; 5];
    for (to, key) in bounds[1..]
        .iter_mut()
        .zip(["naphtha_c", "kerosene_c", "diesel_c", "gasoil_c"])
    {
        *to = said(i16::try_from(need_i64(req, key)?))?;
    }
    let empty = said(StreamInventory::new(cut.layout(), [], []))?;
    let charge = said(AssayedCharge::from_cut(&cut, &empty))?;
    let weights = weights()?;
    let count = |s: &StreamInventory| -> Result<([i128; 7], i128), String> {
        let mut sum = [0i128; 7];
        for row in s.rows().values() {
            if let MaterialAmount::Attributed { bulk_umol, .. } = row {
                for (total, &more) in sum.iter_mut().zip(bulk_umol) {
                    *total += i128::from(more);
                }
            }
        }
        Ok((
            sum,
            said(weights.mass_fg(&said(s.elements(charge.layout()))?))?,
        ))
    };
    let (fed, fed_fg) = count(charge.inventory())?;
    out.big("mass_fg", fed_fg).arr_at("charge_umol");
    for n in fed {
        out.item_big(n);
    }
    out.end_arr()
        .n("endpoint_c", cut.endpoint_c().into())
        .s("assay", &cut.revision_digest().to_string());

    // The boiling curve: how much of the barrel boils off in each five degrees.
    out.arr_at("curve_ug");
    for (&ix, row) in cut.rows() {
        if Some(ix) == cut.residue_slot() {
            continue;
        }
        let Some((lower_c, _)) = TbpGrid::FiveDegrees.bounds_c(ix) else {
            continue;
        };
        let fg: i128 = row
            .bulk_umol
            .iter()
            .zip(WEIGHTS)
            .map(|(&n, (_, w))| i128::from(n) * i128::from(w))
            .sum();
        out.arr()
            .item_n(lower_c.into())
            .item_n(said(i64::try_from(fg / 1_000_000))?)
            .end_arr();
    }
    out.end_arr();

    let products = match AtmosphericCutpoints::new(bounds).and_then(|b| charge.distill(b, [])) {
        Ok(products) => products,
        Err(e) => {
            refusal(out, e.refusal_code(), &e);
            return Ok(());
        }
    };
    let recovered = said(StreamInventory::mix(charge.layout(), &products.streams))?;
    out.b("exact", &recovered == charge.inventory())
        .arr_at("products");
    let mut lower = 0;
    for (i, (draw, name)) in DRAWS.into_iter().enumerate() {
        let (umol, mass_fg) = count(products.stream(draw))?;
        let upper = if i < 5 {
            volume_below(crude, bounds[i])?
        } else {
            1_000_000
        };
        out.obj()
            .s("name", name)
            .big("mass_fg", mass_fg)
            .n("microbarrels", said(i64::try_from(upper - lower))?)
            .arr_at("umol");
        lower = upper;
        for n in umol {
            out.item_big(n);
        }
        out.end_arr().end_obj();
    }
    out.end_arr();
    Ok(())
}

/* ---------- Thinning a heavy residue to a fuel-oil specification ---------- */

const OIL: ComponentIx = ComponentIx(0);
const FIFTY_C_MK: u32 = 323_150;

/// Viscosity at 50 °C from two readings, by the ASTM D341 straight line.
fn at_fifty(cool: (f64, f64), hot: (f64, f64)) -> f64 {
    let z = |cst: f64| (cst + 0.7).log10().log10();
    let t = |f: f64| ((f - 32.0) / 1.8 + 273.15).log10();
    let slope = (z(hot.1) - z(cool.1)) / (t(hot.0) - t(cool.0));
    let at = z(cool.1) + slope * (323.15f64.log10() - t(cool.0));
    10f64.powf(10f64.powf(at)) - 0.7
}
fn cst(row: &Json, key: &str) -> Result<f64, String> {
    Ok(micro(row, key)? as f64 / 1e6)
}

struct Bench {
    layout: ComponentLayout,
    weights: AtomicWeights,
    card: RefutasCard,
    grade: BlendGrade,
    sulfur: ElementQualitySpec,
}

/// One trial blend, in thousandths of a barrel of cutter per barrel of blend.
struct Trial {
    cst: f64,
    sulfur_ppm: i128,
    thin: bool,
    clean: bool,
}

/// Blend residue from a real crude with ultra-low-sulfur diesel. FORL mixes the
/// atoms exactly, checks sulfur as a ratio of whole numbers, and estimates
/// viscosity with the Refutas rule.
pub fn blend(req: &Json, out: &mut Out) -> Reply {
    let all = table()?;
    let crude = find(&all, req.str("crude").unwrap_or(""))?;
    let residue = crude.get("atmospheric_residue").ok_or("no residue")?;
    let thin = crude.get("diesel_cst").ok_or("no diesel")?;
    let limit_ppm = need_i64(req, "sulfur_ppm")? as u64;
    let limit_cst = need_i64(req, "cst")? as f64;
    let share = need_i64(req, "cutter_thousandths")?.clamp(0, 1000);

    let source = |name: &str| -> Result<DependencyRef, String> {
        Ok(DependencyRef {
            kind: kind(name)?,
            digest: pin(name),
        })
    };
    let bench = Bench {
        layout: said(ComponentLayout::new(
            source("fuel-oil")?,
            vec![(
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: kind("oil")?,
                    characterization: source("fuel-oil")?,
                },
            )],
        ))?,
        weights: weights()?,
        card: said(RefutasCard::new(
            source("refutas")?,
            FIFTY_C_MK,
            [0.3, 1_000_000.0],
        ))?,
        grade: said(BlendGrade::new(FIFTY_C_MK, [0.0, limit_cst]))?,
        sulfur: said(ElementQualitySpec::new(vec![ElementMassFractionLimit {
            passport: said(PassportId::parse("PP-SITE-000001-BLEND-1-sulfur"))?,
            element: 16,
            maximum_numerator: limit_ppm,
            maximum_denominator: 1_000_000,
        }]))?,
    };
    // The cutter is the same crude's diesel cut, desulfurized to 10 ppm.
    let mut cutter_row = crude.arr("cuts").get(5).cloned().ok_or("no diesel cut")?;
    if let Json::Obj(fields) = &mut cutter_row {
        for (key, value) in fields.iter_mut() {
            if key == "sulfur" {
                *value = Json::Str("0.001".into());
            }
        }
    }
    let heavy_cst = at_fifty(
        (130.0, cst(residue, "cst_130f")?),
        (180.0, cst(residue, "cst_180f")?),
    );
    let light_cst = at_fifty(
        (100.0, cst(thin, "cst_100f")?),
        (130.0, cst(thin, "cst_130f")?),
    );
    let stock = |row: &Json,
                 thousandths: i64,
                 name: &str,
                 viscosity: f64|
     -> Result<CharacterizedStock, String> {
        let mass_ug =
            micro(row, "density")? * BARREL_WATER_MG / 1000 * i128::from(thousandths) / 1000;
        let inventory = said(StreamInventory::new(
            &bench.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: atoms(row, mass_ug)?.bulk_umol,
                    ash_ug: 0,
                },
            )],
            [],
        ))?;
        said(CharacterizedStock::new(
            &bench.layout,
            &bench.weights,
            inventory,
            source(name)?,
            FIFTY_C_MK,
            viscosity,
        ))
    };
    let trial = |thousandths: i64| -> Result<Trial, String> {
        let heavy = stock(residue, 1000 - thousandths, "residue", heavy_cst)?;
        let light = stock(&cutter_row, thousandths, "cutter", light_cst)?;
        let mixed = said(bench.card.blend(
            &bench.layout,
            &bench.weights,
            &[
                BlendInput {
                    id: kind("residue")?,
                    stock: &heavy,
                },
                BlendInput {
                    id: kind("cutter")?,
                    stock: &light,
                },
            ],
        ))?;
        let tested = said(bench.sulfur.evaluate(
            &bench.layout,
            &bench.weights,
            mixed.stock.inventory(),
        ))?;
        let found = &tested.checks()[0];
        Ok(Trial {
            cst: mixed.quality.viscosity_cst(),
            sulfur_ppm: said(i128::try_from(
                found.element_mass_fg * 1_000_000 / found.total_mass_fg,
            ))?,
            thin: said(bench.grade.evaluate(&mixed.quality))?.passed(),
            clean: tested.passed(),
        })
    };
    // Both properties fall as diesel goes in, so the least that passes is a halving search.
    let least = |passes: &dyn Fn(&Trial) -> bool| -> Result<Option<i64>, String> {
        let (mut short, mut enough) = (-1, 1000);
        if !passes(&trial(1000)?) {
            return Ok(None);
        }
        while enough - short > 1 {
            let middle = (short + enough) / 2;
            if passes(&trial(middle)?) {
                enough = middle
            } else {
                short = middle
            }
        }
        Ok(Some(enough))
    };
    let milli = |v: f64| (v * 1000.0).round() as i64;
    let write = |out: &mut Out, at: i64, t: &Trial| {
        out.n("cutter", at)
            .n("cst_milli", milli(t.cst))
            .big("sulfur_ppm", t.sulfur_ppm)
            .b("thin", t.thin)
            .b("clean", t.clean);
    };
    out.n("residue_cst_milli", milli(heavy_cst))
        .n("cutter_cst_milli", milli(light_cst));
    let here = trial(share)?;
    out.obj_at("yours");
    write(out, share, &here);
    out.end_obj().arr_at("sweep");
    for at in (0..=1000).step_by(20) {
        out.obj();
        write(out, at, &trial(at)?);
        out.end_obj();
    }
    out.end_arr()
        .opt_n("least_thin", least(&|t| t.thin)?)
        .opt_n("least_clean", least(&|t| t.clean)?)
        .opt_n("least_both", least(&|t| t.thin && t.clean)?);
    Ok(())
}
