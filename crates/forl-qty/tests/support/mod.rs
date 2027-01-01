//! Cards and made-up tables for the tests of BD-043 and BD-044. No number of a licensed standard is in them.

use forl_qty::*;
use forl_types::{Digest32, LicenceObligationId, RightsLabel};
use std::num::NonZeroU128;

/// To a hundredth of a barrel, at the custody ticket.
pub const TICKET: RoundingRule = RoundingRule {
    mode: RoundingMode::HalfEven,
    granularity_minor: 10_000,
    at: RoundingPoint::CustodyTicket,
};

pub fn over(num: i128, den: u128) -> Rational {
    Rational::new(num, NonZeroU128::new(den).unwrap())
}

/// 0 to 300 °F, 610 to 1,075 kg/m³ and 0 to `psi`.
pub fn limits(psi: f64) -> ValidityBox {
    let range = |(input, unit), (from, to)| ValidRange::new(input, unit, from, to).unwrap();
    let ends = [(0.0, 300.0), (610.0, 1_075.0), (0.0, psi)];
    let ranges = VCF_INPUTS.into_iter().zip(ends);
    ValidityBox::new(ranges.map(|(input, ends)| range(input, ends)).collect()).unwrap()
}

/// Up to 1,500 psi, unless its equation leaves pressure out.
pub fn card(id: &str, method: VcfMethod, std: StdTemp) -> Result<VcfRuleCard, QtyError> {
    let psi = match method {
        VcfMethod::PublicEquation { form } if form.per_psi == 0.0 => 0.0,
        _ => 1_500.0,
    };
    VcfRuleCard::new(
        VcfRuleId::parse(id)?,
        method,
        std,
        limits(psi),
        TICKET,
        StandardRef::new("FORL's plan", "2026", "§20.5")?,
        RightsLabel::default(),
    )
}

/// The public equation for crude oil, which gives no custody grade. How far pressure squeezes the oil is made up.
pub fn open(std: StdTemp) -> VcfRuleCard {
    let form = VcfForm::crude(0.000_004_5);
    card("vcf:open:crude", VcfMethod::PublicEquation { form }, std).unwrap()
}

/// What a site would install: its card, its table and the receipt for both.
pub struct Site {
    pub card: VcfRuleCard,
    pub receipt: TableReceipt,
    pub table: Vec<u8>,
}

impl Site {
    /// `lines` are °F, kg/m³ at 60 °F, psi and the factor, divided by tabs.
    pub fn new(lines: &str) -> Self {
        let hook = UserTableHookId::parse("site:toy-table").unwrap();
        let method = VcfMethod::LicensedTableHook { hook: hook.clone() };
        let card = card("vcf:site:toy", method, StdTemp::Std60F).unwrap();
        let head = "forl.vcf_table.v1\ntemperature_degF\tdensity_60_kg_m3\tgauge_psi\tctpl\n";
        let table = [head, lines].concat().into_bytes();
        let receipt = TableReceipt {
            hook,
            card: card.id().clone(),
            licence: LicenceObligationId::parse("lic:toy-table").unwrap(),
            scope: TableScope::Fixture,
            table: Digest32::of_content(&table),
        };
        Self {
            card,
            receipt,
            table,
        }
    }

    pub fn licensed(&self) -> Licensed<'_> {
        Licensed {
            card: &self.card,
            receipt: &self.receipt,
            bytes: &self.table,
        }
    }
}

/// Seen at a meter, of oil with 850 kg/m³ at 60 °F, and without pressure.
pub fn metered(gov: &BasisVolumeAmount) -> Observed {
    let unit = MeasureUnitId::parse("kg/m3").unwrap();
    Observed {
        gov: gov.clone(),
        density_60: Quantity::new(850.0, unit, NoBasis).unwrap(),
        gauge_psi: 0.0,
        shell: Rational::from_int(1),
    }
}

/// By the site's table, for a ticket.
pub fn by_table(site: &Site, gov: &BasisVolumeAmount) -> Result<StandardVolume, QtyError> {
    let convention = ReportingConvention::CustodyTicket { rounding: TICKET };
    let open = open(StdTemp::Std60F);
    let table = site.licensed();
    to_gsv(
        &metered(gov),
        &convention,
        TableScope::Fixture,
        &open,
        Some(&table),
    )
}
