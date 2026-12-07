#![forbid(unsafe_code)]

//! Rust-owned domain engine for Idea Orchard.

mod engine;
mod model;
mod persist;

pub use engine::{analyze, seed_project, validate};
pub use model::*;
pub use persist::{mutate, restore, snapshot};

pub const CONTRACT_VERSION: &str = "idea-orchard.v1";
pub const MAX_IMPORT_BYTES: usize = 512 * 1024;

#[cfg(test)]
mod tests;
