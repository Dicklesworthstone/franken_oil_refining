//! Whole-crude sulfur balance for the two selected charges. Only material
//! crossing the site boundary enters the sum. A stripped acid-gas stream is
//! a capacity draw and contributes no additional exported sulfur.

use super::{Grade, TARGET, train};
use forl_emissions::Pollutant;
use forl_flowsheet::network::{MaterialAmount, ProcessStream};
use forl_flowsheet::slate::{Limits, PlanError, Resource, SlatePlan};
use train::{H2S, MEA, OIL, SO2, SULFUR, port, species_nmol};

#[derive(Debug, Eq, PartialEq)]
pub enum SettlementError {
    Plan(PlanError),
    StalePhysics,
    InvalidBoundary,
    LoadMismatch(Resource),
    SulfurBalance {
        feed_nmol: i128,
        exported_nmol: i128,
    },
}

/// All sulfur quantities are nmol of S atoms. Each H2S and SO2 molecule
/// carries one S atom. The rich solvent is exported for treatment off site.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Settlement {
    pub feed_s_nmol: i128,
    pub oil_s_nmol: i128,
    pub marketable_s_nmol: i128,
    pub rich_h2s_nmol: i128,
    /// Treated residue gas, flash gas and stripped water.
    pub other_h2s_nmol: i128,
    pub stack_so2_nmol: i128,
    pub stack_h2s_nmol: i128,
    pub coke_s_nmol: i128,
    pub coker_gas_s_nmol: i128,
    pub naphtha_s_nmol: i128,
    pub gas_oil_s_nmol: i128,
    pub fuel_oil_s_nmol: i128,
    /// Companion measurements, excluded from the sulfur sum.
    pub active_amine_nmol: i128,
    pub on_spec_oil_fg: i128,
    pub downgraded_oil_fg: i128,
    stack_so2_fg: i128,
}

/// A product must still be the outlet of its recorded producer. A matching
/// total alone would not detect a swap between the gas and solvent outlets.
fn export<'a>(
    case: &'a train::Case,
    name: &str,
    index: usize,
) -> Result<&'a ProcessStream, SettlementError> {
    let key = port(name, index);
    let stream = case
        .plant
        .products
        .get(&key)
        .ok_or(SettlementError::InvalidBoundary)?;
    let produced = case
        .plant
        .units
        .get(&key.unit)
        .and_then(|u| u.outlets.get(index));
    if produced != Some(stream)
        || stream.inventory.layout_digest() != case.emissions.layout_digest()
    {
        return Err(SettlementError::InvalidBoundary);
    }
    Ok(stream)
}

impl Settlement {
    pub fn exported_s_nmol(&self) -> i128 {
        self.oil_s_nmol
            + self.marketable_s_nmol
            + self.rich_h2s_nmol
            + self.other_h2s_nmol
            + self.stack_so2_nmol
            + self.stack_h2s_nmol
            + self.coke_s_nmol
            + self.coker_gas_s_nmol
            + self.naphtha_s_nmol
            + self.gas_oil_s_nmol
            + self.fuel_oil_s_nmol
    }

    /// Actual molecular mass including oxygen, taken from the stack ledger.
    pub fn stack_so2_fg(&self) -> i128 {
        self.stack_so2_fg
    }

    fn add_treating(&mut self, grade: &Grade, choice: usize) -> Result<(), SettlementError> {
        use SettlementError::*;
        let case = grade.treating.get(choice).ok_or(StalePhysics)?;
        if case.plant.products.len() != 7 {
            return Err(InvalidBoundary);
        }
        let oil = export(case, "SEP", 0)?;
        let Some(MaterialAmount::Attributed { bulk_umol, .. }) = oil.inventory.rows().get(&OIL)
        else {
            return Err(InvalidBoundary);
        };
        let rich = export(case, "AMINE", 1)?;
        let stack = export(case, "INCINERATOR", 0)?;
        let emissions =
            train::parcel_emissions(&grade.parcel, &case.plant).map_err(|_| StalePhysics)?;
        if emissions.digest() != case.emissions.digest() {
            return Err(StalePhysics);
        }
        let so2 = emissions
            .total()
            .pollutant(Pollutant::So2)
            .ok_or(InvalidBoundary)?;
        let h2s = emissions
            .total()
            .pollutant(Pollutant::H2s)
            .ok_or(InvalidBoundary)?;
        if so2.amount_nmol() != species_nmol(stack, SO2)
            || h2s.amount_nmol() != species_nmol(stack, H2S)
            || so2.amount_nmol() + h2s.amount_nmol() != emissions.total().elements().atoms_nmol[16]
        {
            return Err(InvalidBoundary);
        }

        self.oil_s_nmol += 1000 * i128::from(bulk_umol[2]);
        let quality = case
            .parcel_oil(&grade.parcel, TARGET)
            .map_err(|_| StalePhysics)?;
        if TARGET.accepts(&quality) {
            self.on_spec_oil_fg += quality.oil_fg;
        } else {
            self.downgraded_oil_fg += quality.oil_fg;
        }
        self.marketable_s_nmol += species_nmol(export(case, "CLAUS", 1)?, SULFUR);
        self.rich_h2s_nmol += species_nmol(rich, H2S);
        self.active_amine_nmol += species_nmol(rich, MEA);
        for (unit, outlet) in [("AMINE", 0), ("FLASH", 1), ("SWS", 0)] {
            self.other_h2s_nmol += species_nmol(export(case, unit, outlet)?, H2S);
        }
        self.stack_so2_nmol += so2.amount_nmol();
        self.stack_h2s_nmol += h2s.amount_nmol();
        self.stack_so2_fg += so2.mass_fg();
        Ok(())
    }
}

/// Settle each lot before adding the next. Inputs and product amounts are
/// bounded by two i64-micromole assay charges, well inside i128 in nmol.
pub fn settle(
    grade: &Grade,
    limits: &Limits,
    plan: &SlatePlan,
) -> Result<Settlement, SettlementError> {
    use SettlementError::*;
    grade
        .book
        .check(&grade.parcel, limits, plan)
        .map_err(Plan)?;
    if grade.coker.parcel_digest() != grade.parcel.digest()
        || grade.coker.weights_digest() != train::atomic_weights().digest()
        || plan.choices.len() != 4
    {
        return Err(StalePhysics);
    }
    let mut result = Settlement::default();
    for lot in plan.choices.as_chunks::<2>().0 {
        result.feed_s_nmol += 1000 * i128::from(grade.parcel.whole().bulk_umol[2]);
        result.add_treating(grade, lot[0])?;
        match lot[1] {
            0 => {
                let out = grade.coker.output();
                result.coke_s_nmol += 1000 * out.coke_lump.s;
                result.coker_gas_s_nmol += 1000 * out.gas.s;
                result.naphtha_s_nmol += 1000 * out.naphtha.s;
                result.gas_oil_s_nmol += 1000 * out.gas_oil.s;
            }
            1 => result.fuel_oil_s_nmol += 1000 * i128::from(grade.parcel.bottoms().bulk_umol[2]),
            _ => return Err(StalePhysics),
        }
        let exported_nmol = result.exported_s_nmol();
        if result.feed_s_nmol != exported_nmol {
            return Err(SulfurBalance {
                feed_nmol: result.feed_s_nmol,
                exported_nmol,
            });
        }
    }
    // Repricing reads measurements from both alternatives, including any
    // unused one. Reject detached unit outputs before looking them up.
    for case in &grade.treating {
        for name in ["AMINE", "CLAUS", "SWS"] {
            let measured = case
                .plant
                .units
                .get(&train::id(name))
                .and_then(|u| u.outlets.get(1));
            if measured
                .is_none_or(|s| s.inventory.layout_digest() != case.emissions.layout_digest())
            {
                return Err(StalePhysics);
            }
        }
    }
    if grade.requote().map(|book| book.digest()) != Ok(grade.book.digest()) {
        return Err(StalePhysics);
    }
    let sru = result.marketable_s_nmol + result.stack_so2_nmol + result.stack_h2s_nmol;
    for (row, amount) in [
        (Resource::SulfurNmol, sru),
        (Resource::AmineNmol, result.active_amine_nmol),
    ] {
        if plan.used.get(&row) != Some(&amount) {
            return Err(LoadMismatch(row));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::super::{grade, study};
    use super::*;

    #[test]
    fn coking_or_selling_both_bottoms_preserves_sulfur_once() {
        for heavy in [false, true] {
            let g = grade(heavy);
            let mut limits = study().limits().clone();
            let mut balances = Vec::new();
            let bottoms = 2000 * i128::from(g.parcel.bottoms().bulk_umol[2]);
            for coke in [true, false] {
                let feed = 2 * g.coker.feed_fg();
                limits
                    .capacity
                    .insert(Resource::CokerFeedFg, if coke { feed } else { 0 });
                limits
                    .capacity
                    .insert(Resource::FuelOilFg, if coke { 0 } else { feed });
                let plan = g.book.solve(&limits, &mut train::Meter(1000)).unwrap();
                let s = settle(&g, &limits, &plan).unwrap();
                assert_eq!(
                    s.feed_s_nmol,
                    2000 * i128::from(g.parcel.whole().bulk_umol[2])
                );
                assert_eq!(s.exported_s_nmol(), s.feed_s_nmol);
                assert_eq!(s.fuel_oil_s_nmol, if coke { 0 } else { bottoms });
                assert_eq!(
                    s.coke_s_nmol + s.coker_gas_s_nmol + s.naphtha_s_nmol + s.gas_oil_s_nmol,
                    if coke { bottoms } else { 0 }
                );
                assert!(s.rich_h2s_nmol > 0 && s.other_h2s_nmol > 0);
                assert!(s.marketable_s_nmol > 0 && s.stack_so2_nmol > 0);
                assert_eq!(s.on_spec_oil_fg > 0, !heavy);
                assert_eq!(s.downgraded_oil_fg > 0, heavy);
                assert_eq!(s.stack_so2_fg(), 64_000_000 * s.stack_so2_nmol);
                balances.push(s);
            }
            assert_eq!(balances[0].stack_so2_nmol, balances[1].stack_so2_nmol);
            assert_eq!(balances[0].oil_s_nmol, balances[1].oil_s_nmol);
        }
    }

    #[test]
    fn partial_relief_grades_each_oil_lot_before_combining_the_tonnage() {
        let mut g = grade(true);
        let mut limits = study().limits().clone();
        limits
            .capacity
            .insert(Resource::HydrogenNmol, 4_000_000_000);
        limits.capacity.insert(Resource::AmineNmol, 150_000_000);
        let plan = g.book.solve(&limits, &mut train::Meter(1000)).unwrap();
        let s = settle(&g, &limits, &plan).unwrap();
        assert!(s.on_spec_oil_fg > 0 && s.downgraded_oil_fg > 0);
        assert_eq!(s.active_amine_nmol, 150_000_000);
        assert_eq!(
            s.fuel_oil_s_nmol,
            1000 * i128::from(g.parcel.bottoms().bulk_umol[2])
        );
        assert_eq!(s.coke_s_nmol, 1000 * g.coker.output().coke_lump.s);
        g.prices.amine += 1;
        assert_eq!(
            settle(&g, &limits, &plan),
            Err(SettlementError::StalePhysics)
        );
    }

    #[test]
    fn a_stale_choice_or_detached_export_cannot_be_settled() {
        let mut g = grade(true);
        let study = study();
        let limits = study.limits();
        let plan = g.book.solve(limits, &mut train::Meter(1000)).unwrap();
        let mut edited = plan.clone();
        edited.choices[0] = usize::MAX;
        assert_eq!(
            settle(&g, limits, &edited),
            Err(SettlementError::Plan(PlanError::StalePlan))
        );
        let chosen = &mut g.treating[plan.choices[0]];
        chosen.plant.products.remove(&port("AMINE", 1));
        assert_eq!(
            settle(&g, limits, &plan),
            Err(SettlementError::InvalidBoundary)
        );
    }
}
