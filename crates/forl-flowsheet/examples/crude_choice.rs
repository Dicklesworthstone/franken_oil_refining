//! What the refinery makes of a mixture of crudes lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests and examples that take it in from here, and prints it.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-archetype/src/lib.rs"]
mod archetype;

pub use archetype::Crew;
#[path = "../../forl-cli/src/refinery/threads.rs"]
mod threads;
pub use threads::Threads;

pub use archetype::choice::*;

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let step = std::env::args().nth(1).map(|step| step.parse());
    let step: u32 = step.unwrap_or(Ok(50)).map_err(|e| format!("a step: {e}"))?;
    if step == 0 {
        return Err("a step above 0".into());
    }
    let built = Built::for_leona().map_err(|refusal| format!("{refusal:?}"))?;
    let shares: Vec<_> = (0..=1000).step_by(step as usize).collect();
    let texts = Threads.each(&shares, |merey| {
        let taken = built.takes(*merey);
        MENU.map(|setting| {
            let found = match &taken {
                Ok((basis, site)) => rows(basis, site, setting),
                Err(refusal) => Err(refusal.clone()),
            };
            let [kerosene, diesel, gas_oil] = setting;
            let start = format!("{merey}\t{kerosene}\t{diesel}\t{gas_oil}");
            let line = |(name, value, unit): Row| format!("{start}\t{name}\t{value}\t{unit}\n");
            match found {
                Ok(rows) => rows.into_iter().map(line).collect::<String>(),
                Err((code, words)) => {
                    format!("{start}\trefused\t{}\t{words}\n", code.unwrap_or(0))
                }
            }
        })
        .concat()
    });
    println!("merey\tkerosene\tdiesel\tgas_oil\tname\tvalue\tunit");
    print!("{}", texts.concat());
    Ok(())
}
