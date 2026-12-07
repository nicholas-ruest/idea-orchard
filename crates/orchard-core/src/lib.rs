#![forbid(unsafe_code)]

//! Rust-owned domain engine for Idea Orchard.

pub mod benchmark;
mod engine;
mod model;
mod persist;

pub use engine::{analyze, seed_project, source_content_hash, validate};
pub use model::*;
pub use persist::{mutate, restore, revision, snapshot};

pub const CONTRACT_VERSION: &str = "idea-orchard.v2";
pub const MAX_IMPORT_BYTES: usize = 512 * 1024;

#[cfg(test)]
mod tests;
