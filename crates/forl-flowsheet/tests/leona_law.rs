//! The refinery's own crude keeps its boiling law as three numbers. They are what the fit finds, to the last bit.
#[path = "../../forl-unitops/tests/crude/mod.rs"]
mod crude;
mod crudes;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;
#[path = "../../forl-unitops/tests/vacuum/mod.rs"]
mod vacuum;

/// If Leona's figures change, this fails and prints the three new numbers. They then go into `LEONA_LAW`.
#[test]
fn leona_s_kept_law_is_the_fitted_one() {
    let [kept, fitted] =
        [crudes::law("leona"), crudes::fitted("leona")].map(|law| law.parameters());
    assert_eq!(
        kept.map(f64::to_bits),
        fitted.map(f64::to_bits),
        "kept {kept:?}, fitted {fitted:?}"
    );
}
