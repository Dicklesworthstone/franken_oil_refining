//! Solve three walls with FrankenSim's implicit conduction chain and print `tests/fixtures/plant/wall_reference.tsv` (RC-33.6).
//!
//! numbers: solver. The cases are those of `crates/forl-unitops/tests/slow_state.rs`, on the same cells and steps, so that the two
//! programs have to agree to the last digits that rounding leaves. This program is kept under `evidence/RC-33.6`, not in the build:
//! `fs-thermal` brings 37 FrankenSim crates with it, and one of them, `fs-exec`, looks for `asupersync` in a folder beside FrankenSim's own,
//! so that Cargo cannot take it from FrankenSim's repository alone. `build.sh` puts both in place.
mod wall;

use wall::{Layer, Side, Wall};

const STEEL: Layer = Layer {
    thickness_m: 0.031_75,
    density_kg_m3: 7_850.0,
    heat_j_kg_k: 620.0,
    conductivity_w_m_k: 36.0,
    cells: 4,
};
const COKE: Layer = Layer {
    thickness_m: 1.2,
    density_kg_m3: 900.0,
    heat_j_kg_k: 1_500.0,
    conductivity_w_m_k: 0.25,
    cells: 60,
};

fn main() {
    let air = Some(Side {
        temperature_k: 305.37,
        resistance_m2_k_w: 1.0 / 6.0,
    });
    let water = Some(Side {
        temperature_k: 373.15,
        resistance_m2_k_w: 1.0 / 500.0,
    });
    println!("case\tstep_s\thour\tcell\tkelvin");
    // The empty drum warms from its inside, coke stands behind the wall, and water quenches the empty wall.
    let cases = [
        (
            "warm",
            None,
            350.0,
            Some(Side {
                temperature_k: 700.0,
                resistance_m2_k_w: 1.0 / 80.0,
            }),
        ),
        ("stand", Some(COKE), 680.0, None),
        ("quench", None, 650.0, water),
    ];
    for (name, coke, start, inside) in cases {
        for step_s in [300_u32, 60] {
            let mut wall = Wall::new(&[STEEL], start).unwrap();
            if let Some(coke) = coke {
                wall.settle(coke, start).unwrap();
            }
            for step in 1..=4 * 3_600 / step_s {
                wall.step(f64::from(step_s), inside, air).unwrap();
                if step % (3_600 / step_s) == 0 {
                    let cells: Vec<f64> = wall.temperatures().collect();
                    let shown = [0, cells.len() / 2, cells.len() - 4, cells.len() - 1];
                    for (n, cell) in shown.iter().enumerate() {
                        if n == 0 || shown[n - 1] < *cell {
                            println!(
                                "{name}\t{step_s}\t{}\t{cell}\t{:.12e}",
                                step * step_s / 3_600,
                                cells[*cell]
                            );
                        }
                    }
                }
            }
        }
    }
}
