//! The typed schema of every registry, one [`crate::RegistrySchema`] each.

mod archive;
mod data;
mod owner_rulings;
mod refusals;
mod workspace;

pub use archive::*;
pub use data::*;
pub use owner_rulings::*;
pub use refusals::*;
pub use workspace::*;
