//! Decides which crate and file everything is written to.
//!
//! `crate_inference` chooses the crate of every component's requests,
//! `component_layout` the crate of its types and `item_layout` the file of every
//! item. `crate_dependencies` follows from these.

pub mod component_layout;
pub mod crate_dependencies;
pub mod crate_inference;
pub mod item_layout;
