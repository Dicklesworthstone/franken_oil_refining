//! BD-023 fixture crate.
#![forbid(unsafe_code)]
use forl_basis::ExactApportioner as Kernel;

pub struct Own;

impl Kernel for Own {}

pub struct Judge;

impl forl_basis::RealizabilityOracle for Judge {}
