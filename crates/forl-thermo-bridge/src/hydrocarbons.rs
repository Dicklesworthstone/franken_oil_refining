//! Light hydrocarbons as real fluids: which boils when, what the vapor holds, and with how much heat (RC-33.42).
//!
//! FrankenSim evaluates the equation of state of Peng and Robinson (1976), decides whether a mixture is one phase or two, and splits it. This module
//! brings the substances: critical data as Yaws collected them, heat capacities of the ideal gas from the TRC (1994), viscosities of the liquid from the
//! VDI Heat Atlas (2010). All stand in the Python package `chemicals` 1.5.2. No substance is fitted to another, so every interaction coefficient is zero in
//! [`Hydrocarbons::new`]. [`Hydrocarbons::with_cuts`] knows a cracker's gases and olefins and cuts of an oil as well, and there the coefficients that
//! ChemSep prints hold for every pair of which at least one is no hydrocarbon (RC-33.67).
//!
//! From 1 to 26 bar the equation gives the vapor pressures that McGarry's Wagner equations and Landolt-Börnstein's Antoine equations fit to
//! measurements within 1.6%, with four exceptions: trans-1,3-dimethylcyclopentane, whose critical data are a copy of its 1,2 isomer's, by 3.8% at 1 bar,
//! n-propylcyclopentane, by 3.3% at 5 bar and 10% at 20 and 26 bar, n-propylcyclohexane, by 2.3% at 5 bar, and 1,2,4-trimethylbenzene, by 2.5% at 20 bar.
//! The heats of vaporization of 29 substances agree with the CRC Handbook's within 2%, and that of ethylcyclohexane within 2.7%.
//! `scripts/plant/light_column_reference.py --pure` repeats this. Above 26 bar two phases can still be calculated, up to 60 bar, but no vapor pressure
//! holds them: all critical pressures lie below 50 bar. There only the gas of one plant tests the equation, at 57 bar (RC-33.45).
//!
//! Hydrogen and methane are here for what they do in a vapor and dissolved in a liquid. Both are far above their critical temperatures in all of this
//! range, so no vapor pressure holds them. Water is not in here, and what boils above 197 °C only as a cut.

use crate::gas::GasError;
use crate::moist_air::{root, within};
use crate::petroleum::Cut;
use crate::records::{GAS_CONSTANT, STANDARD_K};
use forl_qty::det;
use forl_qty::fs_boundary::{Density, MolarMass, Pressure, Temperature};
use fs_thermochem::eos::peng_robinson::flash::PengRobinsonFlashErrorV1;
use fs_thermochem::eos::peng_robinson::phase_screen::PengRobinsonPhaseScreenOptionsV1;
use fs_thermochem::eos::peng_robinson::{
    PengRobinsonComponentV1, PengRobinsonErrorV1, PengRobinsonMixtureV1, PengRobinsonPhaseV1,
};

mod gases;
mod machine;
mod stage;
pub use machine::{MACHINE_PA, Vapor, equal_ratios};
pub use stage::{Stage, off};

/// Where the equation was held against measured vapor pressures, K and Pa.
pub const RANGE_K: [f64; 2] = [230.0, 620.0];
pub const RANGE_PA: [f64; 2] = [100_000.0, 2_600_000.0];
/// Up to where a phase or a mixture at rest is calculated, Pa.
pub const PHASES_PA: [f64; 2] = [100_000.0, 6_000_000.0];
/// Kilograms in a mole of carbon and of hydrogen atoms, and of sulfur, nitrogen and oxygen.
const ATOMS_KG: [f64; 2] = [12.011e-3, 1.008e-3];
const OTHERS_KG: [f64; 3] = [32.06e-3, 14.007e-3, 15.999e-3];
/// O'Connell's correlation for the overall efficiency of a column's trays (1946), as Sloley prints it (Chemical Processing, 2021).
const OCONNELL: f64 = 0.503;
const OCONNELL_POWER: f64 = -0.226;
/// The solver's limits and tolerances.
const STEPS: usize = 500;
const TOLERANCE: f64 = 1e-13;
const LONGEST_STEP_K: f64 = 20.0;
/// How fast the logarithm of a vapor pressure rises at first guess, 1/K. It sets the solver's pace, not its result.
const RISE: f64 = 0.035;
/// Two phases differ in their compressibility by more than this. One phase alone is a liquid if its own is below `DENSE`: at its critical point, the
/// equation gives every substance 0.307.
const ONE_PHASE: f64 = 1e-6;
const DENSE: f64 = 0.3;
/// How far a feed may cool in its valve, K.
const VALVE_K: f64 = 120.0;

struct Record {
    name: &'static str,
    /// Of carbon and of hydrogen.
    atoms: [f64; 2],
    /// Temperature in K, pressure in Pa, acentric factor.
    critical: [f64; 3],
    /// The TRC's coefficients a0 to a7 of the ideal gas's heat capacity.
    heat: [f64; 8],
    /// Coefficients A to E of the VDI Heat Atlas. Where it has none, those of the normal alkane or ring with as many carbon atoms stand in.
    viscosity: [f64; 5],
}

const HEPTANE: [f64; 5] = [2.960_02, 0.247_15, 553.942, 62.172, 0.000_014_24];
const METHYLCYCLOHEXANE: [f64; 5] = [-0.746_19, 6.010_59, 429.985, -152.623, 0.000_346_47];
const OCTANE: [f64; 5] = [2.870_88, 0.354_83, 577.534, 48.983, 0.000_017_22];
/// Hydrogen is no liquid at any temperature that this module covers. For the substances in `gases` it means that no viscosity is known here.
const NO_LIQUID: [f64; 5] = [0.0; 5];
const RECORDS: [Record; 40] = [
    Record {
        name: "hydrogen",
        atoms: [0.0, 2.0],
        critical: [33.18, 1_313_000.0, -0.215],
        heat: [
            4.7,
            2_311_000.0,
            1_150.0,
            -10.157,
            11.235,
            -1_640_000.0,
            39.0,
            41.0,
        ],
        viscosity: NO_LIQUID,
    },
    Record {
        name: "methane",
        atoms: [1.0, 4.0],
        critical: [190.56, 4_599_000.0, 0.012],
        heat: [
            4.0,
            22_350_000.0,
            2_018.0,
            32.767,
            -31.098,
            1_346_090_000.0,
            1_229.0,
            473.0,
        ],
        viscosity: [2.313_65, 0.668_03, 200.211, -19.178, 0.000_010_39],
    },
    Record {
        name: "ethane",
        atoms: [2.0, 6.0],
        critical: [305.32, 4_872_000.0, 0.1],
        heat: [
            4.0,
            1_425_000.0,
            698.0,
            30.552,
            -18.331,
            28_980_000.0,
            325.0,
            199.0,
        ],
        viscosity: [2.435_91, 0.097_1, 309.734, 33.467, 0.000_015_54],
    },
    Record {
        name: "propane",
        atoms: [3.0, 8.0],
        critical: [369.83, 4_248_000.0, 0.152],
        heat: [
            4.0,
            786_000.0,
            438.0,
            49.724,
            -33.223,
            75_640_000.0,
            341.0,
            145.0,
        ],
        viscosity: [2.563_44, 0.161_37, 372.533, 38.033, 0.000_017_51],
    },
    Record {
        name: "isobutane",
        atoms: [4.0, 10.0],
        critical: [407.8, 3_640_000.0, 0.184],
        heat: [
            4.0,
            1_329_000.0,
            435.0,
            73.368,
            -59.346,
            150_690_000.0,
            357.0,
            141.0,
        ],
        viscosity: [2.795_29, 0.373_15, 419.63, 28.072, 0.000_015_67],
    },
    Record {
        name: "n-butane",
        atoms: [4.0, 10.0],
        critical: [425.12, 3_796_000.0, 0.2],
        heat: [
            4.0,
            554_000.0,
            301.0,
            80.471,
            -72.77,
            243_490_000.0,
            478.0,
            91.0,
        ],
        viscosity: [2.629_24, 0.237_03, 428.069, 37.093, 0.000_018_01],
    },
    Record {
        name: "isopentane",
        atoms: [5.0, 12.0],
        critical: [460.4, 3_380_000.0, 0.228],
        heat: [
            4.0,
            2_211_000.0,
            480.0,
            87.596,
            -61.089,
            132_670_000.0,
            363.0,
            134.0,
        ],
        viscosity: [1.341_55, 1.335_84, 426.654, -16.753, 0.000_052_8],
    },
    Record {
        name: "n-pentane",
        atoms: [5.0, 12.0],
        critical: [469.7, 3_370_000.0, 0.252],
        heat: [
            4.0,
            722_000.0,
            251.0,
            50.157,
            2.998,
            -8_770_000.0,
            176.0,
            123.0,
        ],
        viscosity: [2.803_31, 0.250_74, 474.455, 32.856, 0.000_016_53],
    },
    Record {
        name: "cyclopentane",
        atoms: [5.0, 10.0],
        critical: [511.7, 4_510_000.0, 0.195],
        heat: [
            4.0,
            466_000.0,
            391.0,
            54.533,
            -16.805,
            5_260_000.0,
            199.0,
            154.0,
        ],
        viscosity: [0.873_41, 38.244_51, 488.485, -1_832.85, 0.000_059_95],
    },
    Record {
        name: "2,2-dimethylbutane",
        atoms: [6.0, 14.0],
        critical: [489.0, 3_100_000.0, 0.234],
        heat: [
            4.0,
            810_000.0,
            301.0,
            67.621,
            6.46,
            -1_390_000.0,
            223.0,
            101.0,
        ],
        viscosity: [0.783_35, 1.797_19, 521.065, -50.88, 0.000_066_06],
    },
    Record {
        name: "2,3-dimethylbutane",
        atoms: [6.0, 14.0],
        critical: [500.0, 3_150_000.0, 0.25],
        heat: [
            4.0,
            1_755_000.0,
            480.0,
            69.981,
            -3.046,
            -2_120_000.0,
            252.0,
            103.0,
        ],
        viscosity: [2.407_2, 2.470_24, 483.731, -163.832, 0.000_029_48],
    },
    Record {
        name: "2-methylpentane",
        atoms: [6.0, 14.0],
        critical: [497.7, 3_040_000.0, 0.279],
        heat: [
            4.0,
            154_000.0,
            241.0,
            48.286,
            28.172,
            -55_310_000.0,
            307.0,
            14.0,
        ],
        viscosity: [1.254_43, 1.202_25, 495.37, -20.972, 0.000_050_66],
    },
    Record {
        name: "3-methylpentane",
        atoms: [6.0, 14.0],
        critical: [504.43, 3_124_000.0, 0.274],
        heat: [
            4.0,
            348_000.0,
            354.0,
            51.217,
            23.085,
            -55_660_000.0,
            309.0,
            25.0,
        ],
        viscosity: [-1.652_66, 4.711_53, 545.792, -273.697, 0.000_215_98],
    },
    Record {
        name: "n-hexane",
        atoms: [6.0, 14.0],
        critical: [507.6, 3_025_000.0, 0.301],
        heat: [
            4.0,
            232_000.0,
            124.0,
            38.434,
            38.156,
            -79_930_000.0,
            295.0,
            16.0,
        ],
        viscosity: [0.695_08, 0.536_65, 704.295, 16.747, 0.000_056_57],
    },
    Record {
        name: "methylcyclopentane",
        atoms: [6.0, 12.0],
        critical: [532.79, 3_785_000.0, 0.23],
        heat: [
            4.0,
            219_000.0,
            215.0,
            52.983,
            0.729,
            -37_570_000.0,
            231.0,
            98.0,
        ],
        viscosity: [2.032_41, 1.346_58, 511.445, -48.471, 0.000_041_78],
    },
    Record {
        name: "benzene",
        atoms: [6.0, 6.0],
        critical: [562.05, 4_895_000.0, 0.21],
        heat: [
            4.0,
            5_884_000.0,
            824.0,
            29.455,
            10.246,
            -20_750_000.0,
            99.0,
            202.0,
        ],
        viscosity: [2.357_43, 2.431_22, 760.674, -267.449, 0.000_010_31],
    },
    Record {
        name: "cyclohexane",
        atoms: [6.0, 12.0],
        critical: [553.8, 4_080_000.0, 0.208],
        heat: [
            4.0,
            1_483_000.0,
            482.0,
            57.775,
            -6.023,
            -33_430_000.0,
            172.0,
            155.0,
        ],
        viscosity: [0.756_9, 2.027_79, 787.882, -117.742, 0.000_032_21],
    },
    Record {
        name: "2-methylhexane",
        atoms: [7.0, 16.0],
        critical: [530.4, 2_740_000.0, 0.328],
        heat: [
            4.0,
            1_177_000.0,
            305.0,
            67.678,
            7.81,
            -10_650_000.0,
            165.0,
            113.0,
        ],
        viscosity: HEPTANE,
    },
    Record {
        name: "trans-1,2-dimethylcyclopentane",
        atoms: [7.0, 14.0],
        critical: [553.15, 3_445_000.0, 0.27],
        heat: [
            4.0,
            370_000.0,
            236.0,
            65.133,
            -3.1,
            -34_500_000.0,
            238.0,
            89.0,
        ],
        viscosity: METHYLCYCLOHEXANE,
    },
    Record {
        name: "trans-1,3-dimethylcyclopentane",
        atoms: [7.0, 14.0],
        critical: [553.0, 3_445_000.0, 0.27],
        heat: [
            4.0,
            278_000.0,
            221.0,
            68.321,
            -8.134,
            -26_420_000.0,
            250.0,
            84.0,
        ],
        viscosity: METHYLCYCLOHEXANE,
    },
    Record {
        name: "3-methylhexane",
        atoms: [7.0, 16.0],
        critical: [535.2, 2_810_000.0, 0.32],
        heat: [
            4.0,
            1_428_000.0,
            346.0,
            66.542,
            9.71,
            -12_770_000.0,
            160.0,
            117.0,
        ],
        viscosity: HEPTANE,
    },
    Record {
        name: "n-heptane",
        atoms: [7.0, 16.0],
        critical: [540.2, 2_740_000.0, 0.35],
        heat: [
            4.0,
            618_000.0,
            197.0,
            53.954,
            25.747,
            -43_090_000.0,
            204.0,
            73.0,
        ],
        viscosity: HEPTANE,
    },
    Record {
        name: "methylcyclohexane",
        atoms: [7.0, 14.0],
        critical: [572.1, 3_480_000.0, 0.236],
        heat: [
            4.0,
            1_922_000.0,
            440.0,
            77.796,
            -21.162,
            1_560_000.0,
            181.0,
            150.0,
        ],
        viscosity: METHYLCYCLOHEXANE,
    },
    Record {
        name: "toluene",
        atoms: [7.0, 8.0],
        critical: [591.75, 4_108_000.0, 0.264],
        heat: [
            4.0,
            87_000.0,
            204.0,
            34.095,
            17.743,
            -35_740_000.0,
            209.0,
            71.0,
        ],
        viscosity: [2.954_8, 0.000_03, 1_048.107, 137.144, 0.000_003_97],
    },
    Record {
        name: "2-methylheptane",
        atoms: [8.0, 18.0],
        critical: [559.64, 2_484_000.0, 0.377],
        heat: [
            4.0,
            960_000.0,
            293.0,
            63.284,
            29.234,
            -47_730_000.0,
            210.0,
            69.0,
        ],
        viscosity: OCTANE,
    },
    Record {
        name: "3-methylheptane",
        atoms: [8.0, 18.0],
        critical: [563.67, 2_546_000.0, 0.372],
        heat: [
            4.0,
            740_000.0,
            303.0,
            61.391,
            33.45,
            -62_380_000.0,
            248.0,
            45.0,
        ],
        viscosity: OCTANE,
    },
    Record {
        name: "n-octane",
        atoms: [8.0, 18.0],
        critical: [568.7, 2_490_000.0, 0.4],
        heat: [
            4.0,
            722_000.0,
            189.0,
            67.065,
            17.357,
            -38_530_000.0,
            198.0,
            79.0,
        ],
        viscosity: OCTANE,
    },
    Record {
        name: "n-propylcyclopentane",
        atoms: [8.0, 16.0],
        critical: [596.0, 3_020_000.0, 0.327],
        heat: [
            4.0,
            508_000.0,
            223.0,
            77.64,
            -7.558,
            -30_790_000.0,
            241.0,
            85.0,
        ],
        viscosity: [-0.106_99, 1.303_24, 655.283, -17.596, 0.000_154_05],
    },
    Record {
        name: "ethylbenzene",
        atoms: [8.0, 10.0],
        critical: [617.15, 3_609_000.0, 0.304],
        heat: [
            4.0,
            195_000.0,
            206.0,
            42.4,
            19.967,
            -45_270_000.0,
            222.0,
            62.0,
        ],
        viscosity: [1.624_69, 0.792_36, 745.185, -16.276, 0.000_028_99],
    },
    Record {
        name: "p-xylene",
        atoms: [8.0, 10.0],
        critical: [616.2, 3_511_000.0, 0.322],
        heat: [
            4.0,
            115_000.0,
            177.0,
            53.172,
            1.821,
            -33_950_000.0,
            266.0,
            56.0,
        ],
        viscosity: [0.807_2, 1.376_88, 638.213, -40.858, 0.000_067_87],
    },
    Record {
        name: "m-xylene",
        atoms: [8.0, 10.0],
        critical: [617.0, 3_541_000.0, 0.327],
        heat: [
            4.0,
            160_000.0,
            201.0,
            54.421,
            -0.12,
            -33_130_000.0,
            272.0,
            58.0,
        ],
        viscosity: [0.835_92, 1.331_99, 637.761, -46.156, 0.000_068_47],
    },
    Record {
        name: "o-xylene",
        atoms: [8.0, 10.0],
        critical: [630.3, 3_732_000.0, 0.31],
        heat: [
            4.0,
            443_000.0,
            267.0,
            61.872,
            -11.899,
            -12_380_000.0,
            274.0,
            71.0,
        ],
        viscosity: [1.884_79, 0.236_39, 1_377.129, 22.892, 0.000_009_03],
    },
    Record {
        name: "1,2,4-trimethylbenzene",
        atoms: [9.0, 12.0],
        critical: [649.1, 3_230_000.0, 0.379],
        heat: [
            4.0,
            274_000.0,
            196.0,
            59.851,
            8.181,
            -51_810_000.0,
            272.0,
            50.0,
        ],
        viscosity: [1.533_46, 1.543_07, 674.26, -51.363, 0.000_033_57],
    },
    Record {
        name: "1,2,4,5-tetramethylbenzene",
        atoms: [10.0, 14.0],
        critical: [676.0, 2_900_000.0, 0.422],
        heat: [
            4.0,
            966_000.0,
            261.0,
            149.413,
            -141.036,
            376_300_000.0,
            468.0,
            56.0,
        ],
        viscosity: [0.994_13, 2.503_37, 681.125, -109.874, 0.000_043_5],
    },
    Record {
        name: "n-nonane",
        atoms: [9.0, 20.0],
        critical: [594.6, 2_290_000.0, 0.444],
        heat: [
            4.0,
            493_000.0,
            155.0,
            54.801,
            52.27,
            -120_580_000.0,
            286.0,
            13.0,
        ],
        viscosity: [2.914_97, 0.498_5, 609.361, 38.982, 0.000_015_62],
    },
    Record {
        name: "n-decane",
        atoms: [10.0, 22.0],
        critical: [617.7, 2_110_000.0, 0.492],
        heat: [
            4.0,
            2_880_000.0,
            313.0,
            87.438,
            10.758,
            -21_990_000.0,
            97.0,
            150.0,
        ],
        viscosity: [2.768_1, 0.646_46, 621.362, 24.17, 0.000_021_07],
    },
    Record {
        name: "n-undecane",
        atoms: [11.0, 24.0],
        critical: [639.0, 1_950_000.0, 0.53],
        heat: [
            4.0,
            3_128_000.0,
            310.0,
            94.635,
            12.956,
            -26_790_000.0,
            98.0,
            147.0,
        ],
        viscosity: [1.427_89, 1.369_23, 615.194, -0.597, 0.000_058_25],
    },
    Record {
        name: "ethylcyclohexane",
        atoms: [8.0, 16.0],
        critical: [609.15, 3_040_000.0, 0.246],
        heat: [
            4.0,
            502_000.0,
            271.0,
            85.139,
            -17.367,
            -17_940_000.0,
            262.0,
            77.0,
        ],
        viscosity: [1.529_1, 0.512_11, 842.298, 28.257, 0.000_030_76],
    },
    Record {
        name: "n-propylcyclohexane",
        atoms: [9.0, 18.0],
        critical: [639.15, 2_807_000.0, 0.26],
        heat: [
            4.0,
            672_000.0,
            276.0,
            93.643,
            -18.563,
            -27_130_000.0,
            259.0,
            74.0,
        ],
        viscosity: [-0.557_11, 1.642_2, 646.674, -10.66, 0.000_241_5],
    },
    Record {
        name: "n-butylcyclohexane",
        atoms: [10.0, 20.0],
        critical: [667.0, 2_570_000.0, 0.274],
        heat: [
            4.0,
            866_000.0,
            280.0,
            103.981,
            -22.715,
            -31_110_000.0,
            256.0,
            74.0,
        ],
        viscosity: [-0.870_38, 1.867_12, 617.939, 2.177, 0.000_368_52],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Liquid,
    Vapor,
}

/// One phase of a mixture.
#[derive(Clone, Debug, PartialEq)]
pub struct Phase {
    /// Logarithm of each substance's fugacity coefficient.
    pub ln_fugacity: Vec<f64>,
    /// Above the ideal gases at 25 °C, J/mol.
    pub j_mol: f64,
    /// Its volume over that of an ideal gas.
    pub compressibility: f64,
}

/// One phase, and what each substance does in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Partials {
    /// Logarithm of each substance's fugacity coefficient, and how it rises with temperature, 1/K.
    pub ln_fugacity: Vec<f64>,
    pub slope: Vec<f64>,
    /// What each substance brings to the phase's heat, above the ideal gas at 25 °C, J/mol.
    pub j_mol: Vec<f64>,
    pub compressibility: f64,
}

/// A mixture at rest, with whatever phases it has.
#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    pub kelvin: f64,
    /// Moles of vapor in a mole of the mixture.
    pub vapor: f64,
    /// What the liquid holds, in moles per mole. All of the mixture if there is no liquid.
    pub liquid_shares: Vec<f64>,
    /// The same for the vapor.
    pub vapor_shares: Vec<f64>,
    /// Both phases together, above the ideal gases at 25 °C, J/mol.
    pub j_mol: f64,
}

#[derive(Clone, Debug)]
enum Substance {
    /// With its atoms of sulfur, nitrogen and oxygen.
    Listed(&'static Record, [f64; 3]),
    Cut(Cut),
}

/// A list of substances. Every slice of shares has one number for each, in the same order.
#[derive(Clone, Debug)]
pub struct Hydrocarbons {
    substances: Vec<Substance>,
    components: Vec<PengRobinsonComponentV1>,
    /// Interaction coefficients, row by row. None if all are zero.
    pairs: Vec<f64>,
    kg_mol: Vec<f64>,
    /// Of the ideal gas at 25 °C, J/mol.
    standard: Vec<f64>,
}

impl std::fmt::Debug for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

impl From<PengRobinsonErrorV1> for GasError {
    fn from(error: PengRobinsonErrorV1) -> Self {
        match error {
            PengRobinsonErrorV1::TooManyComponents { offered, limit } => Self::OutsideDomain {
                variable: "substances",
                value: offered as f64,
                supported: [1.0, limit as f64],
            },
            other => Self::Refused(other.to_string()),
        }
    }
}

impl From<PengRobinsonFlashErrorV1> for GasError {
    fn from(error: PengRobinsonFlashErrorV1) -> Self {
        use PengRobinsonFlashErrorV1::{FugacityIterationStalled, StabilityIterationStalled};
        match error {
            FugacityIterationStalled { iterations, .. }
            | StabilityIterationStalled { iterations, .. } => Self::NoConvergence { iterations },
            other => Self::Refused(other.to_string()),
        }
    }
}

impl Record {
    /// The integral of the TRC's heat capacity from absolute zero, J/mol.
    fn gas_j_mol(&self, kelvin: f64) -> f64 {
        let [a0, a1, a2, a3, a4, a5, a6, a7] = self.heat;
        let y = ((kelvin - a7) / (kelvin + a6)).max(0.0);
        let s = 1.0 / (1.0 - y);
        let series = y * y * (3.0 + y * (5.0 / 3.0 + y * (1.0 + y * (0.6 + y / 3.0))));
        let cube = y * y * y;
        let wide = a6 + a7;
        let integral = wide
            * ((2.0 * a3 + 8.0 * a4) * det::ln(1.0 - y)
                + (a3 * (1.0 + s) + a4 * (7.0 + s)) * y
                + a4 * series
                + (a4 - a5 / (wide * wide)) * cube * cube * y / 7.0);
        GAS_CONSTANT * (a0 * kelvin + a1 * det::exp(-a2 / kelvin) / a2 + integral)
    }

    /// Of the boiling liquid, Pa s.
    fn viscosity(&self, kelvin: f64) -> Result<f64, GasError> {
        let [a, b, c, d, e] = self.viscosity;
        within("temperature_k", kelvin, [d.max(0.0), c])?;
        let r = ((c - kelvin) / (kelvin - d)).max(f64::MIN_POSITIVE);
        let third = det::exp(det::ln(r) / 3.0);
        Ok(e * det::exp(third * (a + b * r)))
    }
}

impl Substance {
    fn name(&self) -> &str {
        match self {
            Self::Listed(record, _) => record.name,
            Self::Cut(cut) => &cut.name,
        }
    }

    fn component(&self) -> Result<PengRobinsonComponentV1, GasError> {
        match self {
            Self::Listed(record, others) => {
                let [kelvin, pascal, acentric_factor] = record.critical;
                let kg = mean(&record.atoms, ATOMS_KG.into_iter());
                Ok(PengRobinsonComponentV1 {
                    critical_temperature: Temperature::new(kelvin),
                    critical_pressure: Pressure::new(pascal),
                    acentric_factor,
                    molar_mass: MolarMass::new(kg + mean(others, OTHERS_KG.into_iter())),
                })
            }
            Self::Cut(cut) => cut.component(),
        }
    }

    fn gas_j_mol(&self, kelvin: f64) -> f64 {
        match self {
            Self::Listed(record, _) => record.gas_j_mol(kelvin),
            Self::Cut(cut) => cut.gas_j_mol(kelvin),
        }
    }

    fn viscosity(&self, kelvin: f64) -> Result<f64, GasError> {
        match self {
            Self::Listed(record, _) => record.viscosity(kelvin),
            Self::Cut(cut) => Err(GasError::UnknownSpecies(cut.name.clone())),
        }
    }
}

fn sum(shares: &[f64]) -> f64 {
    shares.iter().sum()
}

fn mean(shares: &[f64], values: impl Iterator<Item = f64>) -> f64 {
    shares.iter().zip(values).map(|(x, v)| x * v).sum()
}

/// O'Connell's number: how many ideal stages a tray is worth. It takes the viscosity of the liquid feed in Pa s and the volatility of the lighter key over
/// the heavier one, both at the mean of the column's end temperatures.
pub fn tray_efficiency(viscosity_pa_s: f64, volatility: f64) -> Result<f64, GasError> {
    // The correlation wants centipoise. The limits are our choice: Sloley prints none.
    let product = 1_000.0 * viscosity_pa_s * volatility;
    within("viscosity_cp_times_volatility", product, [0.05, 10.0])?;
    Ok(OCONNELL * det::exp(OCONNELL_POWER * det::ln(product)))
}

impl Hydrocarbons {
    /// The substances of [`RECORDS`] alone, with which the columns were judged. Gases and olefins are known to [`Self::with_cuts`].
    pub fn new(names: &[&str]) -> Result<Self, GasError> {
        let find = |name: &&str| {
            let found = RECORDS.iter().find(|record| record.name == *name);
            found.ok_or_else(|| GasError::UnknownSpecies((*name).to_owned()))
        };
        let listed = |name| find(name).map(|record| Substance::Listed(record, [0.0; 3]));
        let substances = names.iter().map(listed).collect::<Result<Vec<_>, _>>()?;
        Self::of(substances, vec![])
    }

    /// Named substances, gases and olefins among them, and behind them cuts of oils. A cut's interaction coefficients are zero.
    pub fn with_cuts(names: &[&str], cuts: &[Cut]) -> Result<Self, GasError> {
        let find = |name: &&str| {
            let light = RECORDS.iter().map(|record| (record, [0.0; 3]));
            let gases = gases::GASES
                .iter()
                .map(|(record, others)| (record, *others));
            let found = light.chain(gases).find(|(record, _)| record.name == *name);
            let found = found.map(|(record, others)| Substance::Listed(record, others));
            found.ok_or_else(|| GasError::UnknownSpecies((*name).to_owned()))
        };
        let mut substances = names.iter().map(find).collect::<Result<Vec<_>, _>>()?;
        for cut in cuts {
            cut.sound()?;
            substances.push(Substance::Cut(cut.clone()));
        }
        let many = substances.len();
        let mut pairs = vec![0.0; many * many];
        for (first, second, coefficient) in gases::PAIRS {
            let place = |name: &str| names.iter().position(|known| *known == name);
            if let (Some(i), Some(j)) = (place(first), place(second)) {
                pairs[i * many + j] = coefficient;
                pairs[j * many + i] = coefficient;
            }
        }
        Self::of(substances, pairs)
    }

    fn of(substances: Vec<Substance>, pairs: Vec<f64>) -> Result<Self, GasError> {
        let components = substances.iter().map(Substance::component);
        let components = components.collect::<Result<Vec<_>, _>>()?;
        let gases = substances.iter().map(|s| s.gas_j_mol(STANDARD_K));
        Ok(Self {
            standard: gases.collect(),
            kg_mol: components.iter().map(|c| c.molar_mass.value()).collect(),
            components,
            pairs,
            substances,
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> + '_ {
        self.substances.iter().map(Substance::name)
    }

    /// Atoms of carbon, hydrogen, sulfur, nitrogen and oxygen in a molecule of each. A cut has no formula.
    pub fn atoms(&self) -> impl Iterator<Item = Option<[u16; 5]>> + '_ {
        self.substances.iter().map(|substance| match substance {
            Substance::Listed(record, [s, n, o]) => {
                let [c, h] = record.atoms;
                Some([c, h, *s, *n, *o].map(|atoms| atoms as u16))
            }
            Substance::Cut(_) => None,
        })
    }

    /// Kilograms in a mole of each.
    pub fn kg_mol(&self) -> &[f64] {
        &self.kg_mol
    }

    /// Critical temperatures, K.
    pub fn critical_k(&self) -> impl Iterator<Item = f64> + '_ {
        let each = self.components.iter();
        each.map(|component| component.critical_temperature.value())
    }

    fn mixture(&self, shares: &[f64]) -> Result<PengRobinsonMixtureV1, GasError> {
        let all = sum(shares);
        let shares = shares.iter().map(|x| x / all).collect();
        Ok(PengRobinsonMixtureV1::new(
            self.components.clone(),
            shares,
            self.pairs.clone(),
        )?)
    }

    /// J in a mole of the ideal gas above 25 °C, which is where the heats of [`Phase`] begin. The shares may stand on any scale.
    pub fn ideal_j_mol(&self, kelvin: f64, shares: &[f64]) -> Result<f64, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        Ok(self.ideal(kelvin, shares))
    }

    fn ideal(&self, kelvin: f64, shares: &[f64]) -> f64 {
        let gas = self.substances.iter().zip(&self.standard);
        mean(shares, gas.map(|(r, zero)| r.gas_j_mol(kelvin) - zero)) / sum(shares)
    }

    /// A phase that is asked for as a liquid or as a vapor. Where the equation knows only one of them, it is that one.
    pub fn phase(
        &self,
        kelvin: f64,
        pascal: f64,
        shares: &[f64],
        side: Side,
    ) -> Result<Phase, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        within("pressure_pa", pascal, PHASES_PA)?;
        let state = self
            .mixture(shares)?
            .evaluate_pt(Temperature::new(kelvin), Pressure::new(pascal))?;
        let found = state.select(match side {
            Side::Liquid => PengRobinsonPhaseV1::Liquid,
            Side::Vapor => PengRobinsonPhaseV1::Vapor,
        });
        Ok(Phase {
            ln_fugacity: found.log_fugacity_coefficients().to_vec(),
            j_mol: self.ideal(kelvin, shares) + found.residual_enthalpy_j_mol(),
            compressibility: found.compressibility_factor(),
        })
    }

    /// The same phase, substance by substance. FrankenSim derives each one's part of the heat, and that is also what turns its fugacity with temperature.
    pub fn partials(
        &self,
        kelvin: f64,
        pascal: f64,
        shares: &[f64],
        side: Side,
    ) -> Result<Partials, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        within("pressure_pa", pascal, PHASES_PA)?;
        let (mixture, warm) = (self.mixture(shares)?, Temperature::new(kelvin));
        let state = mixture.evaluate_pt(warm, Pressure::new(pascal))?;
        let found = state.select(match side {
            Side::Liquid => PengRobinsonPhaseV1::Liquid,
            Side::Vapor => PengRobinsonPhaseV1::Vapor,
        });
        let density = Density::new(found.mass_density_kg_per_m3());
        let heats = mixture.evaluate_density_partial_calorics(warm, density)?;
        let residual = heats.components().iter();
        let residual: Vec<f64> = residual.map(|c| c.residual_enthalpy_j_mol()).collect();
        let turns = residual
            .iter()
            .map(|h| -h / (GAS_CONSTANT * kelvin * kelvin));
        let gas = self.substances.iter().zip(&self.standard);
        let gas = gas.map(|(s, zero)| s.gas_j_mol(kelvin) - zero);
        Ok(Partials {
            ln_fugacity: found.log_fugacity_coefficients().to_vec(),
            slope: turns.collect(),
            j_mol: residual
                .iter()
                .zip(gas)
                .map(|(h, ideal)| h + ideal)
                .collect(),
            compressibility: found.compressibility_factor(),
        })
    }

    /// Each substance's share in the vapor over its share in the liquid, where neither gains by changing sides.
    pub fn ratios(
        &self,
        kelvin: f64,
        pascal: f64,
        liquid: &[f64],
        vapor: &[f64],
    ) -> Result<Vec<f64>, GasError> {
        let below = self.phase(kelvin, pascal, liquid, Side::Liquid)?;
        let above = self.phase(kelvin, pascal, vapor, Side::Vapor)?;
        Ok(ratios(&below, &above))
    }

    /// Where a liquid begins to boil, K, and what its first vapor holds.
    pub fn boils(&self, pascal: f64, shares: &[f64]) -> Result<(f64, Vec<f64>), GasError> {
        self.first_drop(pascal, shares, Side::Liquid)
    }

    /// Where a vapor begins to condense, K, and what its first drop holds.
    pub fn condenses(&self, pascal: f64, shares: &[f64]) -> Result<(f64, Vec<f64>), GasError> {
        self.first_drop(pascal, shares, Side::Vapor)
    }

    fn first_drop(
        &self,
        pascal: f64,
        shares: &[f64],
        from: Side,
    ) -> Result<(f64, Vec<f64>), GasError> {
        within("pressure_pa", pascal, RANGE_PA)?;
        let all = sum(shares);
        let shares: Vec<f64> = shares.iter().map(|x| x / all).collect();
        let (mut kelvin, mut other) = (350.0, shares.clone());
        for _ in 0..STEPS {
            let (liquid, vapor) = match from {
                Side::Liquid => (&shares, &other),
                Side::Vapor => (&other, &shares),
            };
            let below = self.phase(kelvin, pascal, liquid, Side::Liquid)?;
            let above = self.phase(kelvin, pascal, vapor, Side::Vapor)?;
            if above.compressibility - below.compressibility < ONE_PHASE {
                // The equation knows one phase only here: all shares would look balanced. It is the liquid as long as it is dense.
                let step = if above.compressibility < DENSE {
                    5.0
                } else {
                    -5.0
                };
                kelvin = (kelvin + step).clamp(RANGE_K[0], RANGE_K[1]);
                other.clone_from(&shares);
                continue;
            }
            let k = ratios(&below, &above);
            let (next, sign): (Vec<f64>, f64) = match from {
                Side::Liquid => (shares.iter().zip(k).map(|(x, k)| x * k).collect(), -1.0),
                Side::Vapor => (shares.iter().zip(k).map(|(x, k)| x / k).collect(), 1.0),
            };
            let total = sum(&next);
            let miss = det::ln(total);
            other = next.iter().map(|x| x / total).collect();
            if miss.abs() < TOLERANCE {
                return Ok((kelvin, other));
            }
            let step = (sign * miss / RISE).clamp(-LONGEST_STEP_K, LONGEST_STEP_K);
            kelvin = (kelvin + step).clamp(RANGE_K[0], RANGE_K[1]);
        }
        Err(GasError::NoConvergence { iterations: STEPS })
    }

    /// The phases of a mixture at rest, from FrankenSim's search for the state of least Gibbs energy.
    pub fn split(&self, kelvin: f64, pascal: f64, shares: &[f64]) -> Result<Split, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        within("pressure_pa", pascal, PHASES_PA)?;
        let mixture = self.mixture(shares)?;
        let whole = mixture.mole_fractions().to_vec();
        let mut options = PengRobinsonPhaseScreenOptionsV1::default();
        options.stability.maximum_iterations = 1_024;
        options.flash.maximum_iterations = 256;
        options.flash.log_k_tolerance = 1e-12;
        let screen = mixture.phase_screen_pt_cancellable(
            Temperature::new(kelvin),
            Pressure::new(pascal),
            options,
            || false,
        )?;
        let Some(both) = screen.two_phase() else {
            let one = screen.stability().feed();
            let vapor = if one.compressibility_factor() < DENSE {
                0.0
            } else {
                1.0
            };
            return Ok(Split {
                kelvin,
                vapor,
                j_mol: self.ideal(kelvin, &whole) + one.residual_enthalpy_j_mol(),
                liquid_shares: whole.clone(),
                vapor_shares: whole,
            });
        };
        let vapor = both.vapor_fraction_mol();
        let departure = (1.0 - vapor) * both.liquid().residual_enthalpy_j_mol()
            + vapor * both.vapor().residual_enthalpy_j_mol();
        Ok(Split {
            kelvin,
            vapor,
            liquid_shares: both.liquid_mole_fractions().to_vec(),
            vapor_shares: both.vapor_mole_fractions().to_vec(),
            j_mol: self.ideal(kelvin, &whole) + departure,
        })
    }

    /// A mixture that is as cold as it must be for this part of its weight to be vapor. With none, it is a liquid that begins to boil. The search begins
    /// at `near`, or where the mixture as a vapor begins to condense.
    pub fn holding(
        &self,
        kg_kg: f64,
        pascal: f64,
        shares: &[f64],
        near: Option<&Split>,
    ) -> Result<Split, GasError> {
        within("vapor_kg_kg", kg_kg, [0.0, 1.0])?;
        within("pressure_pa", pascal, RANGE_PA)?;
        let all = sum(shares);
        let shares: Vec<f64> = shares.iter().map(|x| x / all).collect();
        let kg_mol = |shares: &[f64]| mean(shares, self.kg_mol.iter().copied());
        let mut now = if let Some(near) = near {
            near.clone()
        } else {
            let (kelvin, liquid_shares) = self.condenses(pascal, &shares)?;
            Split {
                kelvin,
                vapor: 1.0,
                liquid_shares,
                vapor_shares: shares.clone(),
                j_mol: 0.0,
            }
        };
        for _ in 0..STEPS {
            let below = self.phase(now.kelvin, pascal, &now.liquid_shares, Side::Liquid)?;
            let above = self.phase(now.kelvin, pascal, &now.vapor_shares, Side::Vapor)?;
            let vapor = (kg_kg * kg_mol(&shares) / kg_mol(&now.vapor_shares)).min(1.0);
            let k = ratios(&below, &above);
            let liquid = shares.iter().zip(&k);
            let liquid: Vec<f64> = liquid.map(|(z, k)| z / (1.0 + vapor * (k - 1.0))).collect();
            let gas: Vec<f64> = liquid.iter().zip(&k).map(|(x, k)| x * k).collect();
            let (wet, dry) = (sum(&liquid), sum(&gas));
            let miss = det::ln(dry / wet);
            let settled = miss.abs() < TOLERANCE && (vapor - now.vapor).abs() < TOLERANCE;
            now.vapor = vapor;
            now.liquid_shares = liquid.iter().map(|x| x / wet).collect();
            now.vapor_shares = gas.iter().map(|y| y / dry).collect();
            if settled {
                if above.compressibility - below.compressibility < ONE_PHASE {
                    break;
                }
                now.j_mol = (1.0 - vapor) * below.j_mol + vapor * above.j_mol;
                return Ok(now);
            }
            let step = (-miss / RISE).clamp(-LONGEST_STEP_K, LONGEST_STEP_K);
            now.kelvin = (now.kelvin + step).clamp(RANGE_K[0], RANGE_K[1]);
        }
        Err(GasError::NoConvergence { iterations: STEPS })
    }

    /// What becomes of a mixture that loses pressure in a valve and keeps its heat.
    pub fn through_valve(
        &self,
        before: &Split,
        shares: &[f64],
        pascal: f64,
    ) -> Result<Split, GasError> {
        let low = (before.kelvin - VALVE_K).max(RANGE_K[0]);
        // A dense liquid may warm a little.
        let high = (before.kelvin + 5.0).min(RANGE_K[1]);
        let kelvin = root([low, high], |kelvin| {
            Ok(self.split(kelvin, pascal, shares)?.j_mol - before.j_mol)
        })?;
        self.split(kelvin, pascal, shares)
    }

    /// A mixture at rest that holds this heat, J in a mole.
    pub fn with_heat(&self, j_mol: f64, pascal: f64, shares: &[f64]) -> Result<Split, GasError> {
        let kelvin = root(RANGE_K, |kelvin| {
            Ok(self.split(kelvin, pascal, shares)?.j_mol - j_mol)
        })?;
        self.split(kelvin, pascal, shares)
    }

    /// Of a liquid, as the mean of its substances by moles, Pa s.
    pub fn viscosity(&self, kelvin: f64, shares: &[f64]) -> Result<f64, GasError> {
        let each = self.substances.iter().map(|s| s.viscosity(kelvin));
        let each = each.collect::<Result<Vec<_>, _>>()?;
        Ok(mean(shares, each.into_iter()) / sum(shares))
    }
}

/// The same as [`Hydrocarbons::ratios`], from two phases that are already known.
pub fn ratios(liquid: &Phase, vapor: &Phase) -> Vec<f64> {
    let pairs = liquid.ln_fugacity.iter().zip(&vapor.ln_fugacity);
    pairs
        .map(|(below, above)| det::exp(below - above))
        .collect()
}
