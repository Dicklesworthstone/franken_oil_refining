//! What nobody at the refinery is told: how active the hydrotreater's catalyst really is (RC-37).
//!
//! The book's catalyst is that of Bandar Abbas's diesel unit on the first of its printed runs. The paper prints eight runs more (Daneshvar and Fatemi
//! 2011). FORL's bed gives back what each of them left of the sulfur with a catalyst from three quarters to one and a half times as active. The paper
//! does not say why: the oil, the catalyst's age and the gauges may all have a part in it. A sealed month has one of these nine catalysts, each as
//! likely as the others.
//!
//! `forl-truth` seals which one it is. Only [`Hidden`] opens the seal: for the refinery that runs, and for the line after the month. Managers and players
//! hold the book's refinery and read the lab.

use super::hours::Works;
use super::site::refinery::{hds_kinetics, plant::plant};
use forl_flowsheet::network::{Digest32, Encoder};
use forl_truth::{Reader, SealedTruth, Theta, TruthReadCap};
use forl_unitops::hydrotreater::bed::AdiabaticBed;
use forl_unitops::hydrotreater::{HdsDomain, HdsKinetics, HydrotreaterConditions};
use std::sync::LazyLock;

const ACTIVITY: &str = "hydrotreater/catalyst-activity";

/// How many times as active as the book's catalyst each run's must have been.
pub static CATALYSTS: LazyLock<[f64; 9]> = LazyLock::new(catalysts);

fn catalysts() -> [f64; 9] {
    let bandar = |quantity: &str| plant("hydrotreater/bandar-abbas", quantity);
    let [inlet, lhsv, pressure] = ["inlet_temperature", "lhsv", "pressure"].map(bandar);
    // The drawings start at slightly other sulfurs, and their axis is good for ratios only.
    let ppm = 1e4 * bandar("sulfur_in") / bandar("sulfur_start");
    let runs = [
        ("sulfur_start", "sulfur_end", inlet, lhsv, pressure),
        ("temperature", "sulfur_end_340_degC", 340.0, lhsv, pressure),
        ("temperature", "sulfur_end_334_degC", 334.0, lhsv, pressure),
        ("pressure", "sulfur_end_5.17_MPa", inlet, lhsv, 5.17),
        ("pressure", "sulfur_end_6.1_MPa", inlet, lhsv, 6.1),
        ("gas", "sulfur_end_gas_184", inlet, lhsv, pressure),
        ("gas", "sulfur_end_gas_156", inlet, lhsv, pressure),
        ("flow", "sulfur_end_lhsv_2.34", inlet, 2.34, pressure),
        ("flow", "sulfur_end_lhsv_2.1", inlet, 2.1, pressure),
    ];
    // The bed warms in step with the sulfur that it removes, as the plant's two thermometers say.
    let [start, end] = ["sulfur_start", "sulfur_end"].map(|name| ppm * bandar(name));
    let warming = (bandar("temperature_end") - inlet) / (start - end);
    let everywhere = HdsDomain {
        temperature_k: [580.0, 680.0],
        hydrogen_partial_pressure_pa: [1e6, 1e7],
        lhsv_per_hour: [0.01, 10.0],
        inlet_sulfur_ppmw: [1.0, 30_000.0],
    };
    let law = hds_kinetics(everywhere.lhsv_per_hour, everywhere.inlet_sulfur_ppmw).coefficients();
    let kinetics = HdsKinetics::new(law, everywhere).expect("the same law in a wider range");
    let activities = runs.map(|(from, to, celsius, lhsv, megapascal)| {
        let from = match from {
            "sulfur_start" => start,
            pair => ppm * bandar(&format!("sulfur_start_{pair}_pair")),
        };
        let bed = AdiabaticBed {
            kinetics,
            warming_k: warming * from,
        };
        let leaves = |activity| {
            let on_top = HydrotreaterConditions {
                temperature_k: celsius + 273.15,
                hydrogen_partial_pressure_pa: megapascal * 1e6,
                lhsv_per_hour: lhsv,
                activity,
            };
            let down = bed.run(from, on_top, 200).expect("a run of the refinery");
            down.last().expect("a bottom").sulfur_ppmw
        };
        let [mut slow, mut fast] = [1e-3, 10.0_f64];
        for _ in 0..60 {
            let middle = (slow * fast).sqrt();
            if leaves(middle) > ppm * bandar(to) {
                slow = middle;
            } else {
                fast = middle;
            }
        }
        slow
    });
    activities.map(|activity| activity / activities[0])
}

/// The hidden part of one month, and the only credential that opens it.
pub struct Hidden {
    seal: SealedTruth<Theta>,
    credential: TruthReadCap,
}

impl Hidden {
    /// The secret alone decides which catalyst it is. Whoever knows it can make this again and compare the commitments.
    pub fn new(secret: u64) -> Self {
        // The secret is in the world's name. Without it nine tries would tell the catalyst from the commitment.
        let mut world = Encoder::new();
        world.field(&secret.to_le_bytes());
        let world = Digest32::of("forl.refinery-month.sealed-world.v1", &world.into_bytes());
        let drawn = Digest32::of("forl.refinery-month.catalyst.v1", world.as_bytes());
        let drawn = u64::from_le_bytes(drawn.as_bytes()[..8].try_into().expect("eight bytes"));
        let activity = CATALYSTS[(drawn % 9) as usize];
        let theta = Theta::new([(ACTIVITY, activity)]).expect("a number");
        Self {
            seal: SealedTruth::seal(world, &[Reader::Runner], theta),
            credential: TruthReadCap::issue(world, Reader::Runner),
        }
    }

    /// May be told before the month begins.
    pub fn commitment(&self) -> Digest32 {
        self.seal.commitment()
    }

    /// Ends the secret: for the refinery itself, and for everybody when the month is over.
    pub fn activity(&self) -> f64 {
        let read = |theta: &Theta| theta.get(ACTIVITY);
        let opened = self.seal.with_payload(Some(&self.credential), read);
        opened.expect("its own credential").expect("its one number")
    }

    /// The refinery as it really is.
    pub fn works(&self, book: &Works) -> Works {
        book.with_catalyst(self.activity())
    }
}
