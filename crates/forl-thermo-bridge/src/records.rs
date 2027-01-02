//! Enthalpy over temperature, in the nine-term form of NASA's records, and the records that a plant network needs.
//!
//! One form covers a gas from 300 to 3000 K, boiling water and a liquid oil whose heat capacity rises along a line:
//!
//! ```text
//! h / R = -a1/T + a2 ln T + a3 T + a4 T²/2 + a5 T³/3 + a6 T⁴/4 + a7 T⁵/5 + b1
//! ```
//!
//! Enthalpies are per mole and include the heat of formation from the elements at 298.15 K, so a reaction's heat is the
//! difference between what leaves and what enters.
//!
//! - Gases: FrankenSim's 53 species ([`GasData::record`]), the naphtha lumps ([`crate::naphtha`]), hydrogen sulfide, sulfur
//!   dioxide, propylene, three butenes, 1-pentene, 1-hexene, 1-octene and four branched paraffins. FrankenSim's gas data lack all from hydrogen sulfide on.
//! - Graphite, for coke.
//! - Liquids: water, benzene, toluene, heptane and octane. A lump between or above them continues the step from heptane to
//!   octane, one CH2 group. A naphthene boils off with the heat of its aromatic.
//! - What burns: [`bound_in_fuel`] gives an oil cut its heat of formation from its carbon, hydrogen and sulfur alone.
//!
//! The records are copied from the data file of NASA's CEA (`data/thermo.inp`, <https://github.com/nasa/cea>, Apache 2.0).
//! `tests/records.rs` compares them with a copy made by `scripts/plant/heat_records.py`.

use crate::caloric::CaloricError;
use crate::gas::{GasData, GasError};
use crate::naphtha::{self, Lump};
use forl_qty::det;
use forl_stream::BULK_ELEMENTS;

/// Joules per mole and kelvin.
pub const GAS_CONSTANT: f64 = 8.314_462_618;
/// The temperature at which the heats of formation are tabulated.
pub const STANDARD_K: f64 = 298.15;

/// `a1` to `a7` and `b1`.
pub type Terms = [f64; 8];

/// `h / R` in kelvin.
pub(crate) fn enthalpy_over_r(terms: &Terms, kelvin: f64) -> f64 {
    let [a1, a2, a3, a4, a5, a6, a7, b1] = *terms;
    let t = kelvin;
    let series = a3 + t * (a4 / 2.0 + t * (a5 / 3.0 + t * (a6 / 4.0 + t * a7 / 5.0)));
    a2 * det::ln(t) - a1 / t + t * series + b1
}

/// `cp / R`.
fn heat_capacity_over_r(terms: &Terms, kelvin: f64) -> f64 {
    let [a1, a2, a3, a4, a5, a6, a7, _] = *terms;
    let t = kelvin;
    (a1 / t + a2) / t + a3 + t * (a4 + t * (a5 + t * (a6 + t * a7)))
}

/// `∫ cp / (R T) dT`, without its constant.
pub(crate) fn entropy_over_r(terms: &Terms, kelvin: f64) -> f64 {
    let [a1, a2, a3, a4, a5, a6, a7, _] = *terms;
    let t = kelvin;
    let series = a4 + t * (a5 / 2.0 + t * (a6 / 3.0 + t * a7 / 4.0));
    a3 * det::ln(t) - (a1 / (2.0 * t) + a2) / t + t * series
}

/// The same sum of several records. A record is linear in its terms.
pub(crate) fn blend<const N: usize>(parts: [(f64, &Terms); N]) -> Terms {
    std::array::from_fn(|i| parts.iter().map(|(share, terms)| share * terms[i]).sum())
}

/// One temperature range of a record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub range_k: [f64; 2],
    pub terms: Terms,
}

/// The enthalpy of one substance in one phase, over one range of temperature or two that meet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatRecord {
    first: Span,
    second: Option<Span>,
}

impl HeatRecord {
    /// Refuses ranges that do not meet and a heat capacity that is not positive at the end of a range.
    pub fn new(first: Span, second: Option<Span>) -> Result<Self, CaloricError> {
        let whole = |span: &Span| {
            let [low, high] = span.range_k;
            low > 0.0
                && low < high
                && high.is_finite()
                && span.terms.iter().all(|t| t.is_finite())
                && span
                    .range_k
                    .iter()
                    .all(|&k| heat_capacity_over_r(&span.terms, k) > 0.0)
        };
        let meet = second.is_none_or(|next| whole(&next) && next.range_k[0] == first.range_k[1]);
        if whole(&first) && meet {
            Ok(Self { first, second })
        } else {
            Err(CaloricError::InvalidCoefficients)
        }
    }

    /// A heat capacity that rises along a line, in units of the gas constant: `cp / R = level + slope T`, with the enthalpy
    /// zero at 298.15 K.
    pub fn line(level: f64, slope: f64, range_k: [f64; 2]) -> Result<Self, CaloricError> {
        let mut terms = [0.0, 0.0, level, slope, 0.0, 0.0, 0.0, 0.0];
        terms[7] = -enthalpy_over_r(&terms, STANDARD_K);
        Self::new(Span { range_k, terms }, None)
    }

    /// The same substance with `joules` more in every mole, at every temperature. For an oil that holds more heat of formation than a law gives it.
    pub fn raised(mut self, joules: f64) -> Self {
        let spans = [Some(&mut self.first), self.second.as_mut()];
        for span in spans.into_iter().flatten() {
            span.terms[7] += joules / GAS_CONSTANT;
        }
        self
    }

    pub fn range_k(&self) -> [f64; 2] {
        let last = self.second.unwrap_or(self.first);
        [self.first.range_k[0], last.range_k[1]]
    }

    fn terms_at(&self, kelvin: f64) -> Result<&Terms, CaloricError> {
        let [low, high] = self.range_k();
        if !(low..=high).contains(&kelvin) {
            return Err(CaloricError::OutsideDomain);
        }
        Ok(match &self.second {
            Some(second) if kelvin > second.range_k[0] => &second.terms,
            _ => &self.first.terms,
        })
    }

    /// Joules per mole.
    pub fn enthalpy(&self, kelvin: f64) -> Result<f64, CaloricError> {
        Ok(GAS_CONSTANT * enthalpy_over_r(self.terms_at(kelvin)?, kelvin))
    }

    /// Joules per mole and kelvin.
    pub fn heat_capacity(&self, kelvin: f64) -> Result<f64, CaloricError> {
        Ok(GAS_CONSTANT * heat_capacity_over_r(self.terms_at(kelvin)?, kelvin))
    }

    /// `∫ cp / T dT` from the start of the record, joules per mole and kelvin: what the entropy of a gas gains at constant pressure.
    pub fn entropy(&self, kelvin: f64) -> Result<f64, CaloricError> {
        let mut sum = entropy_over_r(self.terms_at(kelvin)?, kelvin);
        if let Some(second) = &self.second
            && kelvin > second.range_k[0]
        {
            let join = second.range_k[0];
            sum += entropy_over_r(&self.first.terms, join) - entropy_over_r(&second.terms, join);
        }
        Ok(GAS_CONSTANT * (sum - entropy_over_r(&self.first.terms, self.first.range_k[0])))
    }

    /// The heat of formation. A record that starts at 300 K is read 1.85 K below its range.
    pub fn formation(&self) -> f64 {
        GAS_CONSTANT * enthalpy_over_r(&self.first.terms, STANDARD_K)
    }

    pub(crate) fn numbers(&self) -> impl Iterator<Item = f64> {
        let spans = [Some(self.first), self.second];
        spans
            .into_iter()
            .flatten()
            .flat_map(|span| span.range_k.into_iter().chain(span.terms))
    }
}

impl GasData {
    /// The record of a gas, over the range that its source prints. FrankenSim shifts each range so that the enthalpy does not jump where two meet, and the
    /// shift is part of the record.
    pub fn record(&self, species: &str) -> Result<HeatRecord, GasError> {
        let bank = self.bank();
        let row = bank
            .elemental_matrix()
            .species()
            .iter()
            .position(|id| id.as_str() == species)
            .ok_or_else(|| GasError::UnknownSpecies(species.to_owned()))?;
        let model = &bank.models()[row];
        let shifts = model.caloric_reference().map(|r| r.regions());
        let mut spans = model.regions().iter().enumerate().map(|(i, region)| {
            let [a1, a2, a3, a4, a5, a6, a7, b1, _] = *region.coefficients();
            let shift = shifts.map_or(0.0, |r| r[i].enthalpy_offset().value());
            Span {
                range_k: [
                    region.temperature_min().value(),
                    region.temperature_max().value(),
                ],
                terms: [a1, a2, a3, a4, a5, a6, a7, b1 + shift / GAS_CONSTANT],
            }
        });
        let missing = || GasError::Refused(format!("{species} has no record of one or two ranges"));
        let (first, second) = (spans.next().ok_or_else(missing)?, spans.next());
        if spans.next().is_some() {
            return Err(missing());
        }
        HeatRecord::new(first, second).map_err(|_| missing())
    }
}

fn single(range_k: [f64; 2], terms: Terms) -> HeatRecord {
    HeatRecord {
        first: Span { range_k, terms },
        second: None,
    }
}

/// Hydrogen sulfide gas, 300 to 6000 K (Gurvich 1989).
pub fn hydrogen_sulfide() -> HeatRecord {
    HeatRecord {
        first: Span {
            range_k: [300.0, 1000.0],
            terms: [
                9.543808810e3,
                -6.875175080e1,
                4.054921960,
                -3.014557336e-4,
                3.768497750e-6,
                -2.239358925e-9,
                3.086859108e-13,
                -3.278457280e3,
            ],
        },
        second: Some(Span {
            range_k: [1000.0, 6000.0],
            terms: [
                1.430040220e6,
                -5.284028650e3,
                1.016182124e1,
                -9.703849960e-4,
                2.154003405e-7,
                -2.169695700e-11,
                9.318163070e-16,
                2.908696214e4,
            ],
        }),
    }
}

/// Propylene gas, 300 to 6000 K (Chao 1975).
pub fn propylene() -> HeatRecord {
    HeatRecord {
        first: Span {
            range_k: [300.0, 1000.0],
            terms: [
                -1.912462174e5,
                3.542074240e3,
                -2.114878626e1,
                8.901484790e-2,
                -1.001429154e-4,
                6.267959390e-8,
                -1.637870781e-11,
                -1.529961824e4,
            ],
        },
        second: Some(Span {
            range_k: [1000.0, 6000.0],
            terms: [
                5.017620340e6,
                -2.086084035e4,
                3.644156340e1,
                -3.881191170e-3,
                7.278677190e-7,
                -7.321204500e-11,
                3.052176369e-15,
                1.261245355e5,
            ],
        }),
    }
}

/// Butane gas, 300 to 1000 K (Chen 1975), as the naphtha lumps have it.
pub fn butane() -> HeatRecord {
    single([300.0, 1000.0], naphtha::BUTANE)
}

/// Isobutane gas, 300 to 1000 K (Chen 1975).
pub fn isobutane() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -3.834469330e5,
            7.000039640e3,
            -4.440026900e1,
            1.746183447e-1,
            -2.078195348e-4,
            1.339792433e-7,
            -3.551681630e-11,
            -5.034018890e4,
        ],
    )
}

/// Isobutene gas, 300 to 1000 K (TRC 1988).
pub fn isobutene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -2.327205032e5,
            3.941994240e3,
            -2.224581184e1,
            1.012790864e-1,
            -1.073194065e-4,
            6.454696910e-8,
            -1.646330345e-11,
            -2.233766063e4,
        ],
    )
}

/// cis-2-Butene gas, 300 to 1000 K (TRC 1988).
pub fn cis_2_butene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -2.773870877e5,
            5.382384040e3,
            -3.375188100e1,
            1.322980623e-1,
            -1.490975922e-4,
            9.277722000e-8,
            -2.408282948e-11,
            -2.715884347e4,
        ],
    )
}

/// trans-2-Butene gas, 300 to 1000 K (TRC 1988).
pub fn trans_2_butene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -3.594644110e5,
            5.930972080e3,
            -3.255825290e1,
            1.254957780e-1,
            -1.374705365e-4,
            8.407341350e-8,
            -2.163047345e-11,
            -3.113296523e4,
        ],
    )
}

/// 1-Pentene gas, 300 to 1000 K (TRC 1987).
pub fn pentene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -5.340548130e5,
            9.298917380e3,
            -5.667792450e1,
            2.123100266e-1,
            -2.571298290e-4,
            1.666834304e-7,
            -4.434080470e-11,
            -4.790682180e4,
        ],
    )
}

/// Isopentane gas, 2-methylbutane, 300 to 1000 K (TRC 1985).
pub fn isopentane() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -4.231903390e5,
            6.497189100e3,
            -3.681126970e1,
            1.532424729e-1,
            -1.548790714e-4,
            8.749897120e-8,
            -2.070547710e-11,
            -5.155416590e4,
        ],
    )
}

/// 1-Hexene gas, 300 to 1000 K (TRC 1987).
pub fn hexene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -6.668831650e5,
            1.176864939e4,
            -7.270998330e1,
            2.709398396e-1,
            -3.333246400e-4,
            2.182347097e-7,
            -5.859468820e-11,
            -6.215780540e4,
        ],
    )
}

/// 2-Methylhexane gas, 300 to 1000 K (TRC 1985).
pub fn methylhexane() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -7.104777770e5,
            1.191251120e4,
            -7.345339440e1,
            2.902952369e-1,
            -3.462767680e-4,
            2.260184498e-7,
            -6.128813920e-11,
            -8.202147700e4,
        ],
    )
}

/// 1-Octene gas, 300 to 1000 K (TRC 1987).
pub fn octene() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -9.281905220e5,
            1.640974476e4,
            -1.015939534e2,
            3.748001410e-1,
            -4.590829400e-4,
            2.965335340e-7,
            -7.840445210e-11,
            -8.952426080e4,
        ],
    )
}

/// Isooctane gas, 2,2,4-trimethylpentane, 300 to 1000 K (TRC 1985).
pub fn isooctane() -> HeatRecord {
    single(
        [300.0, 1000.0],
        [
            -1.688758565e5,
            3.126903227e3,
            -2.123502828e1,
            1.489151508e-1,
            -1.151180135e-4,
            4.473216170e-8,
            -5.554882070e-12,
            -4.468060620e4,
        ],
    )
}

/// Graphite, 300 to 2000 K. The nearest published record to a coke's.
pub fn graphite() -> HeatRecord {
    HeatRecord {
        first: Span {
            range_k: [300.0, 600.0],
            terms: [
                1.132856760e5,
                -1.980421677e3,
                1.365384188e1,
                -4.636096440e-2,
                1.021333011e-4,
                -1.082893179e-7,
                4.472258860e-11,
                8.943859760e3,
            ],
        },
        second: Some(Span {
            range_k: [600.0, 2000.0],
            terms: [
                3.356004410e5,
                -2.596528368e3,
                6.948841910,
                -3.484836090e-3,
                1.844192445e-6,
                -5.055205960e-10,
                5.750639010e-14,
                1.398412456e4,
            ],
        }),
    }
}

/// Free energy of graphite, joules per mole, on the scale of the gases: nothing for the elements' heat at 298.15 K, and entropy from absolute zero.
pub fn graphite_free_energy(kelvin: f64) -> Result<f64, CaloricError> {
    // The last number of NASA's record, which the heat does not need.
    const ENTROPY_TERM: f64 = -7.295_824_740e1;
    let record = graphite();
    let first = &record.first;
    let at_start = entropy_over_r(&first.terms, first.range_k[0]) + ENTROPY_TERM;
    let entropy = record.entropy(kelvin)? + GAS_CONSTANT * at_start;
    Ok(record.enthalpy(kelvin)? - kelvin * entropy)
}

/// Sulfur dioxide gas, 300 to 6000 K (Gurvich 1989).
pub fn sulfur_dioxide() -> HeatRecord {
    HeatRecord {
        first: Span {
            range_k: [300.0, 1000.0],
            terms: [
                -5.310842140e4,
                9.090311670e2,
                -2.356891244,
                2.204449885e-2,
                -2.510781471e-5,
                1.446300484e-8,
                -3.369070940e-12,
                -4.113752080e4,
            ],
        },
        second: Some(Span {
            range_k: [1000.0, 6000.0],
            terms: [
                -1.127640116e5,
                -8.252261380e2,
                7.616178630,
                -1.999327610e-4,
                5.655631430e-8,
                -5.454316610e-12,
                2.918294102e-16,
                -3.351308690e4,
            ],
        }),
    }
}

/// Liquid water, 273.15 to 600 K, along its boiling curve above 373.15 K.
pub fn liquid_water() -> HeatRecord {
    HeatRecord {
        first: Span {
            range_k: [273.15, 373.15],
            terms: [
                1.326371304e9,
                -2.448295388e7,
                1.879428776e5,
                -7.678995050e2,
                1.761556813,
                -2.151167128e-3,
                1.092570813e-6,
                1.101760476e8,
            ],
        },
        second: Some(Span {
            range_k: [373.15, 600.0],
            terms: [
                1.263631001e9,
                -1.680380249e7,
                9.278234790e4,
                -2.722373950e2,
                4.479243760e-1,
                -3.919397430e-4,
                1.425743266e-7,
                8.113176880e7,
            ],
        }),
    }
}

/// Benzene at 278.68 to 500 K, toluene at 178.15 to 500 K, heptane at 182.58 to 380 K and octane at 216.37 to 400 K.
const LIQUIDS: [Terms; 4] = [
    [
        -2.291003940e6,
        3.692058160e4,
        -1.820019971e2,
        2.634137216e-1,
        9.742585920e-4,
        -3.307909150e-6,
        2.888191394e-9,
        -1.730169095e5,
    ],
    [
        -3.713549510e6,
        7.772529030e4,
        -6.312269860e2,
        2.724391982,
        -6.103535080e-3,
        7.022421900e-6,
        -3.113715680e-9,
        -3.452115500e5,
    ],
    [
        1.759947367e6,
        -3.749396790e4,
        3.963064900e2,
        -2.117827431,
        6.828248670e-3,
        -1.131862116e-5,
        7.736860130e-9,
        1.269072572e5,
    ],
    [
        -1.683314826e7,
        3.532615080e5,
        -2.967857531e3,
        1.316703807e1,
        -3.186822410e-2,
        4.075748010e-5,
        -2.153277285e-8,
        -1.588494258e6,
    ],
];
/// Where the four liquids and the gases beside them all have records.
const LIQUID_RANGE_K: [f64; 2] = [300.0, 380.0];

/// A naphtha lump as a liquid, for C5 and heavier. Hydrogen and C1 to C4 have none.
pub fn liquid(lump: Lump) -> Option<HeatRecord> {
    let [benzene, toluene, heptane, octane] = &LIQUIDS;
    let aromatic = |n: u8| match n {
        6 => *benzene,
        _ => {
            let more = f64::from(n) - 7.0;
            blend([(1.0, toluene), (more, octane), (-more, heptane)])
        }
    };
    let terms = match lump {
        Lump::Paraffin(n @ 5..=10) => {
            let more = f64::from(n) - 7.0;
            blend([(1.0 - more, heptane), (more, octane)])
        }
        Lump::Aromatic(n @ 6..=10) => aromatic(n),
        Lump::Naphthene(n @ 6..=10) => blend([(1.0, &aromatic(n)), (1.0, &naphtha::ring())]),
        _ => return None,
    };
    Some(single(LIQUID_RANGE_K, terms))
}

/// Megajoules per kilogram and percent by weight, in the order of [`BULK_ELEMENTS`] up to oxygen: the higher heating value of
/// fuels by Channiwala and Parikh (Fuel 81, 1051, 2002).
pub const HEATING_VALUE: [f64; 5] = [0.3491, 1.1783, 0.1005, -0.0151, -0.1034];

/// The heat of formation that each mole of an element brings to a liquid fuel, J/mol, for carbon, hydrogen, sulfur, nitrogen and
/// oxygen: what it gives off in burning by [`HEATING_VALUE`], plus the heat of formation of what it burns to (carbon dioxide,
/// liquid water, sulfur dioxide and nitrogen). `kg_per_mol` follows the same order.
///
/// Because the correlation is linear, the heat of a reaction that moves hydrogen into the oil and sulfur out of it does not
/// depend on the oil: 48 kJ per mole of hydrogen taken up.
pub fn bound_in_fuel(kg_per_mol: [f64; 5]) -> [(u8, f64); 5] {
    // Carbon dioxide and sulfur dioxide as NASA tabulates them; water from its own record.
    let burned = [
        -393_510.0,
        liquid_water().formation() / 2.0,
        -296_810.0,
        0.0,
        0.0,
    ];
    std::array::from_fn(|i| {
        (
            BULK_ELEMENTS[i],
            HEATING_VALUE[i] * 1e8 * kg_per_mol[i] + burned[i],
        )
    })
}
