//! Period contribution from measured products and resource withdrawals.
//!
//! Signed prices are caller-supplied net values in microUSD per kg of
//! material or per mol of hydrogen and active amine. Add all credits and
//! charges exactly before rounding each alternative once to microUSD,
//! nearest with ties to even. These development values exclude any fees,
//! costs or obligations absent from the supplied prices and physical loads.

use super::{Loads, PlanError, Resource, Route};
use crate::hydroprocessing::{OilQuality, ProductLimits};
use crate::network::{Digest32, Encoder};
use forl_unitops::coker::parcel::CokerParcelRun;
use forl_unitops::slate::CrudeParcel;

const FG_PER_KG: i128 = 1_000_000_000_000_000_000;
const NMOL_PER_MOL: i128 = 1_000_000_000;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PriceDeck {
    pub treated_oil: i128,
    pub downgraded_oil: i128,
    /// MicroUSD paid per mol supplied to the train.
    pub hydrogen: i128,
    /// MicroUSD paid per mol of circulating active solvent.
    pub amine: i128,
    pub recovered_sulfur: i128,
    pub untreated_residue: i128,
    pub coke: i128,
    pub gas: i128,
    pub naphtha: i128,
    pub gas_oil: i128,
}

/// One physical run. The caller supplies the actual audited measurements
/// and their process receipt, including any recovery and circulation loops.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreatingPoint {
    pub name: String,
    pub parcel: Digest32,
    pub physical: Digest32,
    pub oil: OilQuality,
    pub limits: ProductLimits,
    pub hydrogen_nmol: i128,
    pub amine_nmol: i128,
    pub sru_sulfur_nmol: i128,
    pub recovered_sulfur_fg: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteQuote {
    pub route: Route,
    /// Exact contribution minus the rounded route value in 10⁻¹⁸ microUSD.
    pub residual: i128,
}

// Each term is (signed native quantity, unit price, native grains per unit).
// Splitting both operands avoids forming a potentially overflowing q * p.
// The common denominator is 10^18 because both unit scales divide it.
fn quote<const N: usize>(
    mut route: Route,
    terms: [(i128, i128, i128); N],
) -> Result<RouteQuote, PlanError> {
    use PlanError::Overflow;
    let mut whole = 0i128;
    let mut remainder = 0i128;
    for (q, p, unit) in terms {
        // Both residual operands have magnitude < 10^18.
        let small = (q % unit) * (p % unit);
        let line = (q / unit)
            .checked_mul(p)
            .and_then(|v| v.checked_add((q % unit).checked_mul(p / unit)?))
            .and_then(|v| v.checked_add(small / unit))
            .ok_or(Overflow)?;
        whole = whole.checked_add(line).ok_or(Overflow)?;
        remainder = remainder
            .checked_add((small % unit) * (FG_PER_KG / unit))
            .ok_or(Overflow)?;
    }
    whole = whole.checked_add(remainder / FG_PER_KG).ok_or(Overflow)?;
    let tail = remainder % FG_PER_KG;
    let adjust = if tail.abs() * 2 > FG_PER_KG || (tail.abs() * 2 == FG_PER_KG && whole % 2 != 0) {
        tail.signum()
    } else {
        0
    };
    route.value_micro_usd = whole.checked_add(adjust).ok_or(Overflow)?;
    Ok(RouteQuote {
        route,
        residual: tail - adjust * FG_PER_KG,
    })
}

impl PriceDeck {
    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        for price in [
            self.treated_oil,
            self.downgraded_oil,
            self.hydrogen,
            self.amine,
            self.recovered_sulfur,
            self.untreated_residue,
            self.coke,
            self.gas,
            self.naphtha,
            self.gas_oil,
        ] {
            bytes.field(&price.to_le_bytes());
        }
        Digest32::of("forl.slate.prices.micro-usd.v1", &bytes.into_bytes())
    }

    pub fn treat(&self, parcel: &CrudeParcel, point: TreatingPoint) -> Result<Route, PlanError> {
        Ok(self.quote_treating(parcel, point)?.route)
    }

    /// The separated oil earns one grade price. Only actual sulfur product
    /// earns a credit. The SRU inlet load is a capacity draw, not a second sale.
    pub fn quote_treating(
        &self,
        parcel: &CrudeParcel,
        point: TreatingPoint,
    ) -> Result<RouteQuote, PlanError> {
        if point.parcel != parcel.digest() {
            return Err(PlanError::StaleParcel);
        }
        let limits = point.limits;
        if limits.sulfur_ppbw.max(limits.nitrogen_ppbw) > 1_000_000_000 {
            return Err(PlanError::InvalidLimits);
        }
        let oil = point.oil;
        if point.name.trim().is_empty()
            || oil.oil_fg <= 0
            || oil.sulfur_fg < 0
            || oil.nitrogen_fg < 0
            || oil.sulfur_fg > oil.oil_fg - oil.nitrogen_fg
            || point.hydrogen_nmol < 0
            || point.amine_nmol < 0
            || point.sru_sulfur_nmol < 0
            || point.recovered_sulfur_fg < 0
            || (point.sru_sulfur_nmol == 0 && point.recovered_sulfur_fg > 0)
        {
            return Err(PlanError::InvalidRoutes);
        }
        let price = if limits.accepts(&oil) {
            self.treated_oil
        } else {
            self.downgraded_oil
        };
        let mut bytes = Encoder::new();
        bytes.field(point.parcel.as_bytes());
        bytes.field(point.physical.as_bytes());
        bytes.field(&limits.sulfur_ppbw.to_le_bytes());
        bytes.field(&limits.nitrogen_ppbw.to_le_bytes());
        for amount in [
            oil.oil_fg,
            oil.sulfur_fg,
            oil.nitrogen_fg,
            point.hydrogen_nmol,
            point.amine_nmol,
            point.sru_sulfur_nmol,
            point.recovered_sulfur_fg,
        ] {
            bytes.field(&amount.to_le_bytes());
        }
        let route = Route {
            name: point.name,
            parcel: point.parcel,
            physical: Digest32::of("forl.slate.treating.v1", &bytes.into_bytes()),
            value_micro_usd: 0,
            loads: Loads::from([
                (Resource::HydrogenNmol, point.hydrogen_nmol),
                (Resource::AmineNmol, point.amine_nmol),
                (Resource::SulfurNmol, point.sru_sulfur_nmol),
            ]),
        };
        quote(
            route,
            [
                (oil.oil_fg, price, FG_PER_KG),
                (point.recovered_sulfur_fg, self.recovered_sulfur, FG_PER_KG),
                (-point.hydrogen_nmol, self.hydrogen, NMOL_PER_MOL),
                (-point.amine_nmol, self.amine, NMOL_PER_MOL),
            ],
        )
    }

    /// One mutually exclusive block, coking first and direct residue sale second.
    pub fn bottoms(
        &self,
        parcel: &CrudeParcel,
        run: &CokerParcelRun,
    ) -> Result<Vec<Route>, PlanError> {
        Ok(self
            .quote_bottoms(parcel, run)?
            .into_iter()
            .map(|q| q.route)
            .collect())
    }

    pub fn quote_bottoms(
        &self,
        parcel: &CrudeParcel,
        run: &CokerParcelRun,
    ) -> Result<[RouteQuote; 2], PlanError> {
        if parcel.digest() != run.parcel_digest()
            || parcel.revision_digest() != run.revision_digest()
        {
            return Err(PlanError::StaleParcel);
        }
        let route = |name: &str, physical, row| Route {
            name: name.into(),
            parcel: parcel.digest(),
            physical,
            value_micro_usd: 0,
            loads: Loads::from([(row, run.feed_fg())]),
        };
        let mut sale = Encoder::new();
        sale.field(parcel.digest().as_bytes());
        sale.field(run.weights_digest().as_bytes());
        sale.field(&run.feed_fg().to_le_bytes());
        let sale = Digest32::of("forl.slate.residue-sale.v1", &sale.into_bytes());
        Ok([
            quote(
                route("coker", run.digest(), Resource::CokerFeedFg),
                [
                    (run.coke_fg(), self.coke, FG_PER_KG),
                    (run.gas_fg(), self.gas, FG_PER_KG),
                    (run.naphtha_fg(), self.naphtha, FG_PER_KG),
                    (run.gas_oil_fg(), self.gas_oil, FG_PER_KG),
                ],
            )?,
            quote(
                route("residue-sale", sale, Resource::FuelOilFg),
                [(run.feed_fg(), self.untreated_residue, FG_PER_KG)],
            )?,
        ])
    }
}
