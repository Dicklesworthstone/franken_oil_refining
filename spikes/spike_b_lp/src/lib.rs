//! Spike B (BD-096; plan §61.2, §66.3): 365 planning problems of 500 rows and 1,500 columns, each solved cold and by one thread
//! on each solver that FORL may use. BET-06 says that an existing solver is fast enough, at most 100 ms for one problem in the
//! median and in the mean, so that nobody has to write a simplex for M0 and M1.
//!
//! - [`family`] makes the problems from seeds, in integers.
//! - `reference.txt` holds the exact optimum of each. `reference.py` proved them in fractions, and no solver is believed.
//! - [`check`] looks at a solver's answer without the solver: its rows, its bounds and what it costs.
//! - [`judge`] turns 365 results into a verdict. A wrong or missing answer is a miss, and stays in the count.
//! - [`solvers`] hands a problem to a solver and times it until the status comes back.
#![forbid(unsafe_code)]

pub mod check;
pub mod family;
pub mod judge;
pub mod solvers;
