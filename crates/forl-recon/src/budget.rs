//! How much arithmetic a reconciliation may spend, and what it came to.
//!
//! The mining code stops at 128 observations and 64 balances. Here whoever asks declares the work, and a problem that needs more is refused before anything is
//! solved or set aside for it. Nothing is cut short.

use crate::codes::{Refusal, RefusalCode};

/// Who solves. The dense factorization of `ldlt.rs` is the only one so far.
pub const BACKEND: &str = "dense LDL^T";

/// Work that somebody has declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Multiplications, as [`Budget::admit`] counts them.
    pub multiplications: u64,
}

/// The size of a problem that was solved, and its cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SolveRecord {
    /// Everything that was measured or had to be inferred.
    pub observations: usize,
    pub constraints: usize,
    pub multiplications: u64,
    pub backend: &'static str,
}

impl Budget {
    /// Lets a problem of `n` unknowns and `m` balances in that is solved at most `rounds` times.
    ///
    /// The count is an upper one. Carrying the covariance through costs 2 n³, the balances 4 n² m and 2 n m², and their factorization less than m³.
    pub fn admit(
        declared: Option<Self>,
        n: usize,
        m: usize,
        rounds: usize,
    ) -> Result<SolveRecord, Refusal> {
        let size = format!("{n} observations and {m} balances, {BACKEND}");
        let Some(Self { multiplications }) = declared else {
            let what = format!("no budget of work is declared for {size}");
            return Err(Refusal::new(RefusalCode::BudgetUndeclared, what));
        };
        let [wide, tall] = [n as u128, m as u128];
        let once = [
            [2, wide, wide, wide],
            [4, wide, wide, tall],
            [2, wide, tall, tall],
            [1, tall, tall, tall],
        ]
        .map(|term| term.into_iter().fold(1, u128::saturating_mul));
        let needed = once.into_iter().fold(0, u128::saturating_add);
        let needed = needed.saturating_mul(rounds as u128);
        match u64::try_from(needed) {
            Ok(needed) if needed <= multiplications => Ok(SolveRecord {
                observations: n,
                constraints: m,
                multiplications: needed,
                backend: BACKEND,
            }),
            _ => Err(Refusal::new(
                RefusalCode::BudgetExhausted,
                format!("{size}: {needed} multiplications, and {multiplications} are declared"),
            )),
        }
    }
}
