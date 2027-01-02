//! Decides which crate and file everything is written to.
//!
//! `component_owners` finds the crates that need each component, `component_layout`
//! chooses one of them or the shared crate, `item_layout` then chooses the file of
//! every item, and `crate_dependencies` follows from both.
//! `resource_features` finds the types that each resource needs, `features` turns
//! that into the features of each crate, and `facade` chooses what the crates
//! that users depend on export. `gate_check` then checks the result.

pub mod component_layout;
pub mod component_owners;
pub mod crate_dependencies;
pub mod facade;
pub mod features;
pub mod gate_check;
pub mod item_layout;
pub mod resource_features;
