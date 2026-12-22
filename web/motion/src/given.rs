//! What the twin is given: the numbers that set its flows, its weather and its light, each with its unit and where it was
//! published. The sizes of a machine's own parts, and the properties of hydrogen, steel and sulfur, stand beside their use.
//!
//! The physics reads these entries themselves, so the list cannot drift from what is computed. `web/TWIN.md` is
//! written from it, and a test holds each entry to having a source.

/// A published source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub key: &'static str,
    pub title: &'static str,
    pub url: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Given {
    pub what: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub source: Source,
    /// Table, section or column of the source.
    pub at: &'static str,
}

pub const IBRAHIM: Source = Source {
    key: "Ibrahim 2023",
    title: "Ibrahim, Ashour, Gadalla and Abdelhaleem, Performance assessment and process optimization of a sulfur recovery unit: a real starting up plant, Environmental Monitoring and Assessment 195:358 (2023), CC BY 4.0",
    url: "https://doi.org/10.1007/s10661-023-10955-x",
};
pub const EIA: Source = Source {
    key: "EIA-820 2026",
    title: "US Energy Information Administration, Refinery Capacity Report, January 1, 2026",
    url: "https://www.eia.gov/petroleum/refinerycapacity/",
};
pub const EIA_DIESEL: Source = Source {
    key: "EIA 2001",
    title: "US Energy Information Administration, The Transition to Ultra-Low-Sulfur Diesel Fuel: Effects on Prices and Supply (2001), Appendix D",
    url: "https://webarchive.library.unt.edu/eot2008/20090119204323mp_/http:/www.eia.doe.gov/oiaf/servicerpt/ulsd/pdf/appendix_d.pdf",
};
pub const OBSERVATORY: Source = Source {
    key: "USNO 171",
    title: "Janiczek and DeYoung, Computer Programs for Sun and Moon Illuminance, US Naval Observatory Circular 171 (1987)",
    url: "https://archive.org/details/DTIC_ADA182110",
};
pub const NOAA: Source = Source {
    key: "NOAA GHCNh",
    title: "NOAA NCEI, Global Historical Climatology Network hourly, Lake Charles Regional Airport (USW00003937)",
    url: "https://www.ncei.noaa.gov/products/global-historical-climatology-network-hourly",
};
pub const ATMOSPHERE: Source = Source {
    key: "USSA 1976",
    title: "NOAA, NASA and US Air Force, U.S. Standard Atmosphere, 1976",
    url: "https://ntrs.nasa.gov/citations/19770009539",
};
pub const SI: Source = Source {
    key: "NIST SP 811",
    title: "NIST Special Publication 811, Guide for the Use of the International System of Units",
    url: "https://www.nist.gov/pml/special-publication-811",
};

pub const BOILER_PAPER: Source = Source {
    key: "Andoglu Coskun 2024",
    title: "Andoglu Coskun and others, Using Reduced Kinetic Model for the Multi-Objective Optimization of Thermal Section of the Claus Process, Processes 12, 197 (2024), CC BY 4.0",
    url: "https://doi.org/10.3390/pr12010197",
};
pub const USGS: Source = Source {
    key: "USGS 1963",
    title: "L. E. Otts, Water Requirements of the Petroleum Refining Industry, Geological Survey Water-Supply Paper 1330-G (1963)",
    url: "https://pubs.usgs.gov/wsp/1330g/report.pdf",
};
pub const DRIFT: Source = Source {
    key: "MRI 1987",
    title: "Midwest Research Institute for the Cooling Tower Institute, Drift Test Report (1987), reference 17 of EPA AP-42, section 13.4",
    url: "https://gaftp.epa.gov/ap42/ch13/s03/s04/reference/bref17_c13s04_ch4.pdf",
};
pub const ASHRAE: Source = Source {
    key: "ASHRAE 2016",
    title: "ASHRAE Handbook, HVAC Systems and Equipment (2016), Chapter 40, Cooling Towers",
    url: "https://handbook.ashrae.org/Handbooks/S16/IP/S16_Ch40/s16_ch40_ip.aspx",
};
pub const TOPSOE: Source = Source {
    key: "US 11,691,877",
    title: "Haldor Topsoe, Method for production of sulfur and sulfuric acid, US patent 11,691,877 B2 (2023)",
    url: "https://patents.google.com/patent/US11691877B2/en",
};
pub const IAU: Source = Source {
    key: "IAU 2015 B3",
    title: "Prsa and others, Nominal values for selected solar and planetary quantities: IAU 2015 Resolution B3, The Astronomical Journal 152:41 (2016)",
    url: "https://doi.org/10.3847/0004-6256/152/2/41",
};
pub const BODHAINE: Source = Source {
    key: "Bodhaine 1999",
    title: "Bodhaine, Wood, Dutton and Slusser, On Rayleigh optical depth calculations, Journal of Atmospheric and Oceanic Technology 16, 1854-1861 (1999)",
    url: "https://doi.org/10.1175/1520-0426(1999)016%3C1854:ORODC%3E2.0.CO;2",
};
pub const BRUNETON: Source = Source {
    key: "Bruneton 2017",
    title: "Bruneton, Precomputed Atmospheric Scattering: a New Implementation (2017), with the ozone spectra of the University of Bremen",
    url: "https://ebruneton.github.io/precomputed_atmospheric_scattering/atmosphere/demo/demo.cc.html",
};
pub const KASTEN: Source = Source {
    key: "Kasten 1980",
    title: "Kasten and Czeplak, Solar and terrestrial radiation dependent on the amount and type of cloud, Solar Energy 24, 177-189 (1980)",
    url: "https://doi.org/10.1016/0038-092X(80)90391-6",
};
pub const AERONET: Source = Source {
    key: "NASA AERONET",
    title: "NASA AERONET, UH Liberty sun photometer (James Flynn, University of Houston), version 3 level 2.0, 2021 to 2026",
    url: "https://aeronet.gsfc.nasa.gov/",
};
pub const FAO: Source = Source {
    key: "FAO 56",
    title: "Allen, Pereira, Raes and Smith, Crop evapotranspiration, FAO Irrigation and Drainage Paper 56 (1998)",
    url: "https://www.fao.org/4/x0490e/x0490e00.htm",
};
/// For what no source could settle, because it is ours to settle: this refinery is a sample. The reason stands in `at`.
pub const OURS: Source = Source {
    key: "Our choice",
    title: "Chosen for this sample plant; the reason is given beside the number",
    url: "",
};

const fn given(
    what: &'static str,
    value: f64,
    unit: &'static str,
    source: Source,
    at: &'static str,
) -> Given {
    Given {
        what,
        value,
        unit,
        source,
        at,
    }
}

pub const AMINE_GAS: Given = given(
    "Amine acid gas to the furnace",
    11_975.0,
    "kg/h",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_GAS_C: Given = given(
    "Amine acid gas, temperature",
    55.0,
    "°C",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_GAS_P: Given = given(
    "Amine acid gas, pressure",
    0.75,
    "kg/cm² gauge",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_H2S: Given = given(
    "Amine acid gas, hydrogen sulfide",
    0.912,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_H2O: Given = given(
    "Amine acid gas, water",
    0.083,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_H2: Given = given(
    "Amine acid gas, hydrogen",
    0.003,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const AMINE_CH4: Given = given(
    "Amine acid gas, methane",
    0.001,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const SOUR_GAS: Given = given(
    "Sour water stripper gas to the furnace",
    3_674.0,
    "kg/h",
    IBRAHIM,
    "Table 1",
);
pub const SOUR_GAS_C: Given = given(
    "Sour water stripper gas, temperature",
    92.0,
    "°C",
    IBRAHIM,
    "Table 1",
);
pub const SOUR_H2S: Given = given(
    "Sour water stripper gas, hydrogen sulfide",
    0.334,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const SOUR_NH3: Given = given(
    "Sour water stripper gas, ammonia",
    0.327,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const SOUR_H2O: Given = given(
    "Sour water stripper gas, water",
    0.339,
    "mole fraction",
    IBRAHIM,
    "Table 1",
);
pub const AIR_C: Given = given(
    "Combustion air at the burner, temperature",
    227.0,
    "°C",
    IBRAHIM,
    "Table 4, plant conditions",
);
/// These four are what the model is judged by. Nothing in the physics reads them.
pub const FURNACE_OUT_C: Given = given(
    "Furnace outlet, as the plant reports it",
    1_353.0,
    "°C",
    IBRAHIM,
    "Table 3, industrial",
);
pub const SULFUR_OUT: Given = given(
    "Sulfur made, as the plant reports it",
    12_430.0,
    "kg/h",
    IBRAHIM,
    "Table 2, industrial",
);
pub const RECOVERY: Given = given(
    "Sulfur recovered, as the plant reports it",
    0.999,
    "fraction",
    IBRAHIM,
    "Results",
);
pub const FURNACE_CONVERSION: Given = given(
    "Furnace sulfur conversion, simulated by the authors",
    0.690_7,
    "fraction",
    IBRAHIM,
    "Table 5",
);

pub const PLANT_SULFUR: Given = given(
    "Sulfur recovery capacity of the median US refinery that has any",
    224.0,
    "short tons a day",
    EIA,
    "web/data/refineries.json",
);

pub const OIL_RATE: Given = given(
    "Diesel that the yard's two reactors clean",
    20_000.0,
    "barrels a day",
    OURS,
    "The two hold about 100 cubic metres of catalyst as drawn, so each cubic metre cleans 1.3 an hour",
);
pub const OIL_SULFUR: Given = given(
    "Sulfur in that diesel",
    1.0,
    "% by weight",
    OURS,
    "A round figure. Half a percent more would take an eighth more hydrogen",
);
pub const OIL_CRACKED: Given = given(
    "Share of it that is cracked stock",
    0.333,
    "fraction",
    EIA_DIESEL,
    "Survey by API and NPRA: about one-third of the total",
);
pub const H2_STRAIGHT: Given = given(
    "Hydrogen for straight-run diesel, for each percent of sulfur",
    120.0,
    "ft³/barrel",
    EIA_DIESEL,
    "Hydrogen consumption, straight-run highway required",
);
pub const H2_STRAIGHT_BASE: Given = given(
    "Hydrogen for straight-run diesel besides that",
    140.0,
    "ft³/barrel",
    EIA_DIESEL,
    "The same line: 40 + 50 + 50",
);
pub const H2_CRACKED: Given = given(
    "Hydrogen for cracked stock, for each percent of sulfur",
    150.0,
    "ft³/barrel",
    EIA_DIESEL,
    "Hydrogen consumption, LCO and coker distillate highway required",
);
pub const H2_CRACKED_BASE: Given = given(
    "Hydrogen for cracked stock besides that",
    840.0,
    "ft³/barrel",
    EIA_DIESEL,
    "The same line: 40 + 150 + 650",
);
pub const DAWN_C: Given = given(
    "Air at 6:53 am on January 1, 2026",
    2.8,
    "°C",
    NOAA,
    "web/data/weather.json, opening",
);
pub const DAWN_DEW_C: Given = given(
    "Dew point at the same time",
    2.8,
    "°C",
    NOAA,
    "web/data/weather.json, opening",
);
pub const DAWN_P: Given = given(
    "Sea level pressure at the same time",
    1_021.7,
    "hPa",
    NOAA,
    "web/data/weather.json, opening",
);

pub const DAWN_RH: Given = given(
    "Relative humidity at the same time",
    1.0,
    "fraction",
    NOAA,
    "web/data/weather.json, opening",
);
pub const DAWN_WIND: Given = given(
    "Wind ten metres up at the same time",
    0.0,
    "m/s",
    NOAA,
    "web/data/weather.json, opening",
);
pub const DAWN_FROM: Given = given(
    "Where that wind comes from, had there been any",
    0.0,
    "° from north",
    NOAA,
    "web/data/weather.json, opening",
);
pub const DAWN: Given = given(
    "6:53 am on January 1, 2026, in Louisiana",
    1_767_271_980.0,
    "s since 1970, UTC",
    NOAA,
    "web/data/weather.json, opening",
);
pub const LATITUDE: Given = given(
    "Latitude of the station",
    30.125_3,
    "° north",
    NOAA,
    "web/data/weather.json, station",
);
pub const LONGITUDE: Given = given(
    "Longitude of the station",
    -93.215_8,
    "° east",
    NOAA,
    "web/data/weather.json, station",
);
pub const VIEW: Given = given(
    "Compass bearing that the page looks along",
    111.0,
    "° from north",
    OURS,
    "The plan of the yard is ours to turn: this way the sunrise and the steam that the wind carries are both in the picture",
);
pub const HOT_DAY_C: Given = given(
    "Air that one hour in a hundred is hotter than",
    35.0,
    "°C",
    NOAA,
    "web/data/weather.json, year, 99th percentile",
);

pub const FLUE_C: Given = given(
    "Stack gas, temperature",
    652.0,
    "°C",
    IBRAHIM,
    "Table 2, industrial",
);
pub const FLUE_H2O: Given = given(
    "Stack gas, water",
    0.116,
    "mole fraction",
    IBRAHIM,
    "Table 2, industrial",
);
pub const FLUE_GAS: Given = given(
    "Stack gas at the published plant's rate",
    41_283.0,
    "kg/h",
    IBRAHIM,
    "Table 2, industrial",
);
pub const RESIDENCE: Given = given(
    "Shortest time that gas should spend in the furnace",
    1.0,
    "s",
    TOPSOE,
    "Description: 1-2 seconds",
);
pub const AMMONIA_C: Given = given(
    "Furnace temperature that destroys ammonia in that time",
    1_250.0,
    "°C",
    TOPSOE,
    "Description: 1,200-1,250 °C",
);

pub const BOILER_OUT_C: Given = given(
    "Gas behind the waste-heat boiler",
    300.0,
    "°C",
    BOILER_PAPER,
    "Waste heat boiler model: \"to the range of 250-300 °C\"",
);
pub const COOLER_C: Given = given(
    "Overhead vapor in the air cooler",
    60.0,
    "°C",
    OURS,
    "Warm enough that the hottest hour in a hundred still leaves 25 °C to cool with",
);

pub const TOWER_HOT: Given = given(
    "Cooling tower's nominal rating, water in",
    95.0,
    "°F",
    ASHRAE,
    "Section 2, Design Conditions",
);
pub const TOWER_COLD: Given = given(
    "Cooling tower's nominal rating, water out",
    85.0,
    "°F",
    ASHRAE,
    "Section 2, Design Conditions",
);
pub const TOWER_WET: Given = given(
    "Cooling tower's nominal rating, wet bulb",
    78.0,
    "°F",
    ASHRAE,
    "Section 2, Design Conditions",
);
pub const TOWER_RATIO: Given = given(
    "Water to air in a tower's cell, measured",
    1.23,
    "kg/kg",
    DRIFT,
    "Appendix B: 7,386 gal/min of water, 666,444 dry standard ft3/min of air",
);
pub const TOWER_RANGE: Given = given(
    "Warming of a refinery's cooling water",
    30.0,
    "°F",
    USGS,
    "How water is used, page 290, from R. N. Simonsen (1952)",
);
pub const TOWER_SLOPE: Given = given(
    "Power of water to air in the tower's characteristic",
    -0.6,
    "",
    ASHRAE,
    "Section 10, Available Coefficients",
);
pub const TOWER_FAN: Given = given(
    "Cooling tower's fan, diameter",
    5.5,
    "m",
    OURS,
    "One cell, a little smaller than the measured one, whose fan is 7.08 m across",
);
pub const TOWER_SPEED: Given = given(
    "Air in the fan's mouth at full speed",
    8.0,
    "m/s",
    OURS,
    "Gives 2.3 m/s through a fill 9 m square, inside ASHRAE's 300 to 700 ft/min for counterflow",
);
pub const TOWER_HOLD: Given = given(
    "Cold water below which the fan slows down",
    20.0,
    "°C",
    OURS,
    "Colder water would do no more for the coolers and costs power",
);
pub const DROPLET: Given = given(
    "Droplets in the cloud over the cooling tower, radius",
    8.0,
    "µm",
    OURS,
    "Of the size that droplets in fog have. A smaller one would make the same water look whiter",
);
pub const FURNACE_BORE: Given = given(
    "Furnace, inside its brick",
    2.2,
    "m",
    OURS,
    "Holds the gas for the time that destroys ammonia, at the length that the yard has room for",
);
pub const AIR_LOSS: Given = given(
    "Pressure lost in the air heater, duct and burner at full load",
    9_000.0,
    "Pa",
    OURS,
    "What is left for them under the blower's curve on the hottest day",
);

pub const SUN_K: Given = given(
    "Sun's surface",
    5_772.0,
    "K",
    IAU,
    "Table 1, nominal effective temperature",
);
pub const SUN_W: Given = given(
    "Sunlight above the air",
    1_361.0,
    "W/m²",
    IAU,
    "Table 1, nominal total solar irradiance",
);
pub const AIR_REFRACTS: Given = given(
    "Refractivity of dry air at 550 nm, 15 °C and one atmosphere",
    2.778_2e-4,
    "n - 1",
    BODHAINE,
    "Equation 4, after Peck and Reeder",
);
pub const AIR_DEPOLARIZES: Given = given(
    "Depolarization of light that dry air scatters, at 550 nm",
    0.028_3,
    "ratio",
    BODHAINE,
    "Equations 5, 6 and 23: a King factor of 1.0488",
);
pub const OZONE: Given = given(
    "Ozone over the plant",
    300.0,
    "Dobson units",
    BRUNETON,
    "kMaxOzoneNumberDensity, in its layer from 10 to 40 km",
);
pub const HAZE_FALL: Given = given(
    "Height in which haze thins out by a factor of e",
    1_200.0,
    "m",
    BRUNETON,
    "kMieScaleHeight",
);
pub const HAZE_FORWARD: Given = given(
    "How far haze throws light forward",
    0.8,
    "mean cosine",
    BRUNETON,
    "kMiePhaseFunctionG",
);
pub const HAZE_KEEPS: Given = given(
    "Light that haze scatters and does not absorb",
    0.9,
    "fraction",
    BRUNETON,
    "kMieSingleScatteringAlbedo",
);
pub const GROUND_KEEPS: Given = given(
    "Light that the country round the plant gives back",
    0.1,
    "fraction",
    BRUNETON,
    "kGroundAlbedo",
);
pub const HAZE_JANUARY: Given = given(
    "Haze over the plant in January, optical depth at 500 nm",
    0.052,
    "",
    AERONET,
    "web/data/haze.txt, which holds every month",
);
pub const HAZE_EXPONENT: Given = given(
    "How much more of the blue it takes, in January",
    1.28,
    "Ångström exponent",
    AERONET,
    "web/data/haze.txt, which holds every month",
);
pub const CLOUD_TAKES: Given = given(
    "Light that a full cover of cloud takes",
    0.75,
    "fraction",
    KASTEN,
    "G(N)/G(0) = 1 - 0.75 (N/8)^3.4",
);
pub const CLOUD_POWER: Given = given(
    "How that grows with the share of the sky covered",
    3.4,
    "power",
    KASTEN,
    "G(N)/G(0) = 1 - 0.75 (N/8)^3.4",
);
pub const SUN_GROUND: Given = given(
    "Sun and clear sky on level ground, for each unit of the sine of the sun's height",
    910.0,
    "W/m²",
    KASTEN,
    "G(0) = 910 sin h - 30",
);
pub const AIR_HOLDS: Given = given(
    "Resistance of the air over wet ground, times the wind two metres up",
    208.0,
    "",
    FAO,
    "Chapter 2, aerodynamic resistance",
);
pub const POOL: Given = given(
    "Rain that the slab holds before it runs off",
    1.0,
    "mm",
    OURS,
    "What stays in the pores and the shallow hollows of broom-finished concrete that drains",
);
pub const LAMP_LUX: Given = given(
    "One unit of the traced lamplight",
    45.0,
    "lux",
    OURS,
    "A lamp pole 9.5 m high then gives about 50 lux at its foot, as area lights of its size do",
);

pub const DRY_O2: Given = given(
    "Oxygen in dry air",
    0.209_476,
    "mole fraction",
    ATMOSPHERE,
    "Table 3",
);
pub const SHORT_TON: Given = given("Short ton", 907.184_74, "kg", SI, "Appendix B.8");
pub const KGF_CM2: Given = given(
    "Kilogram-force per square centimetre",
    98_066.5,
    "Pa",
    SI,
    "Appendix B.8",
);
pub const ATM: Given = given("Standard atmosphere", 101_325.0, "Pa", SI, "Appendix B.8");

/// Ozone's absorption at a wavelength [m2 for each molecule]: the University of Bremen's measurements at 233 K, every
/// 10 nm from 360 nm, as `BRUNETON` lists them.
#[must_use]
pub fn ozone(nm: f64) -> f64 {
    const TABLE: [f64; 48] = [
        1.18e-27, 2.182e-28, 2.818e-28, 6.636e-28, 1.527e-27, 2.763e-27, 5.52e-27, 8.451e-27,
        1.582e-26, 2.316e-26, 3.669e-26, 4.924e-26, 7.752e-26, 9.016e-26, 1.48e-25, 1.602e-25,
        2.139e-25, 2.755e-25, 3.091e-25, 3.5e-25, 4.266e-25, 4.672e-25, 4.398e-25, 4.701e-25,
        5.019e-25, 4.305e-25, 3.74e-25, 3.215e-25, 2.662e-25, 2.238e-25, 1.852e-25, 1.473e-25,
        1.209e-25, 9.423e-26, 7.455e-26, 6.566e-26, 5.105e-26, 4.15e-26, 4.228e-26, 3.237e-26,
        2.451e-26, 2.801e-26, 2.534e-26, 1.624e-26, 1.465e-26, 2.078e-26, 1.383e-26, 7.105e-27,
    ];
    let at = ((nm - 360.0) / 10.0).clamp(0.0, 46.999);
    let i = at as usize;
    TABLE[i] + (TABLE[i + 1] - TABLE[i]) * (at - i as f64)
}

/// Everything above, in the order in which the document lists it.
pub const ALL: &[Given] = &[
    PLANT_SULFUR,
    OIL_RATE,
    OIL_SULFUR,
    OIL_CRACKED,
    H2_STRAIGHT,
    H2_STRAIGHT_BASE,
    H2_CRACKED,
    H2_CRACKED_BASE,
    AMINE_GAS,
    AMINE_GAS_C,
    AMINE_GAS_P,
    AMINE_H2S,
    AMINE_H2O,
    AMINE_H2,
    AMINE_CH4,
    SOUR_GAS,
    SOUR_GAS_C,
    SOUR_H2S,
    SOUR_NH3,
    SOUR_H2O,
    AIR_C,
    FURNACE_BORE,
    RESIDENCE,
    AMMONIA_C,
    AIR_LOSS,
    BOILER_OUT_C,
    FLUE_C,
    FLUE_H2O,
    FLUE_GAS,
    COOLER_C,
    TOWER_HOT,
    TOWER_COLD,
    TOWER_WET,
    TOWER_RATIO,
    TOWER_RANGE,
    TOWER_SLOPE,
    TOWER_FAN,
    TOWER_SPEED,
    TOWER_HOLD,
    DROPLET,
    LATITUDE,
    LONGITUDE,
    DAWN,
    DAWN_C,
    DAWN_DEW_C,
    DAWN_P,
    DAWN_RH,
    DAWN_WIND,
    DAWN_FROM,
    HOT_DAY_C,
    VIEW,
    SUN_K,
    SUN_W,
    AIR_REFRACTS,
    AIR_DEPOLARIZES,
    OZONE,
    HAZE_FALL,
    HAZE_FORWARD,
    HAZE_KEEPS,
    GROUND_KEEPS,
    HAZE_JANUARY,
    HAZE_EXPONENT,
    CLOUD_TAKES,
    CLOUD_POWER,
    SUN_GROUND,
    AIR_HOLDS,
    POOL,
    LAMP_LUX,
    DRY_O2,
    SHORT_TON,
    KGF_CM2,
    ATM,
    FURNACE_OUT_C,
    SULFUR_OUT,
    RECOVERY,
    FURNACE_CONVERSION,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_given_number_says_where_it_is_from() {
        for g in ALL {
            assert!(
                g.value.is_finite() && !g.at.is_empty() && g.source.title.len() > 20,
                "{}",
                g.what
            );
            // What is ours says why, and everything else says where.
            assert!(
                if g.source == OURS {
                    g.at.len() > 40
                } else {
                    g.source.url.starts_with("https://")
                },
                "{}",
                g.what
            );
        }
        for (i, a) in ALL.iter().enumerate() {
            assert!(
                ALL[..i].iter().all(|b| b.what != a.what),
                "{} is listed twice",
                a.what
            );
        }
        // Whatever is given in this file is in the list.
        let here = include_str!("given.rs")
            .lines()
            .filter(|l| l.starts_with("pub const ") && l.contains(": Given = "));
        assert_eq!(here.count(), ALL.len());
    }

    /// The published feeds hold the sulfur that the plant says it makes.
    #[test]
    fn the_plants_own_numbers_agree() {
        let amine = AMINE_GAS.value
            / (AMINE_H2S.value * 34.081
                + AMINE_H2O.value * 18.015
                + AMINE_H2.value * 2.016
                + AMINE_CH4.value * 16.043);
        let sour = SOUR_GAS.value
            / (SOUR_H2S.value * 34.081 + SOUR_NH3.value * 17.031 + SOUR_H2O.value * 18.015);
        let fed = (amine * AMINE_H2S.value + sour * SOUR_H2S.value) * 32.065;
        assert!(
            (SULFUR_OUT.value / fed - RECOVERY.value).abs() < 0.003,
            "{} of {fed}",
            SULFUR_OUT.value
        );
    }
}
