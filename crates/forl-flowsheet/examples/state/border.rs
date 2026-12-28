//! The heat over the refinery's border in the rows of `crude_state.rs` (RC-33.89): `site/border/mod.rs` says what each line is.
//!
//! - **`BORDER/in.crude`** and its like have `heat`, counted from the elements like every `enthalpy` in this file, so most of them are below zero.
//!   `BORDER/out.…` leaves.
//! - **`BORDER/named.…`** are the places where FORL still gives heat for nothing, or loses it when below zero.
//! - **`BORDER open`** is what is missing between both sides when these are counted. It is rounding, and no unit's heat is worked out from it.

use super::rows::{Origin, Rows};
use super::site::border::Border;
use super::site::own_gas::HOUR_S;

const COUNTED: Origin<'static> = (
    Some(1),
    "model:crates/forl-flowsheet/examples/border/mod.rs",
);

pub fn write(rows: &mut Rows<'_>, border: &Border) {
    let sides = [
        ("in", &border.into),
        ("out", &border.out),
        ("named", &border.named),
    ];
    for (side, lines) in sides {
        for (name, watt) in lines {
            let name = name.replace(' ', "-").replace('\'', "");
            rows.row(
                &format!("BORDER/{side}.{name}"),
                "heat",
                watt * HOUR_S,
                "J",
                COUNTED,
            );
        }
    }
    rows.row("BORDER", "burnt", border.gross_w * HOUR_S, "J", COUNTED);
    rows.row("BORDER", "open", border.gap_w() * HOUR_S, "J", COUNTED);
}
