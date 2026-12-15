//! The [rikaitan] format.
//!
//! [rikaitan]: https://github.com/Ajatt-Tools/rikaitan

// Pub because the Rikaitan model is used as one of the definition kinds.
pub(crate) mod model;

pub(crate) mod files;
mod reader;
mod renderer;
mod writer;

pub use model::*;

pub struct RikaitanFormat;
