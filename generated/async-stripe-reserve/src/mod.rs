#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! centered around [Reserve](https://docs.stripe.com/api/reserves)

extern crate self as stripe_reserve;

miniserde::make_place!(Place);
#[cfg(feature = "__reserve_hold_types")]
#[doc(hidden)]
pub mod reserve_hold;
#[cfg(feature = "__reserve_hold_types")]
#[doc(inline)]
pub use reserve_hold::*;
pub use stripe_shared::ReserveHoldId;
#[cfg(feature = "__reserve_plan_types")]
#[doc(hidden)]
pub mod reserve_plan;
#[cfg(feature = "__reserve_plan_types")]
#[doc(inline)]
pub use reserve_plan::*;
pub use stripe_shared::ReservePlanId;
#[cfg(feature = "__reserve_release_types")]
#[doc(hidden)]
pub mod reserve_release;
#[cfg(feature = "__reserve_release_types")]
#[doc(inline)]
pub use reserve_release::*;
pub use stripe_shared::ReserveReleaseId;
#[cfg(feature = "__reserve_hold_types")]
#[doc(hidden)]
pub mod reserves_reserve_holds_resources_release_detail;
#[cfg(feature = "__reserve_hold_types")]
#[doc(inline)]
pub use reserves_reserve_holds_resources_release_detail::*;
#[cfg(feature = "__reserve_hold_types")]
#[doc(hidden)]
pub mod reserves_reserve_holds_resources_release_schedule;
#[cfg(feature = "__reserve_hold_types")]
#[doc(inline)]
pub use reserves_reserve_holds_resources_release_schedule::*;
#[cfg(feature = "__reserve_plan_types")]
#[doc(hidden)]
pub mod reserves_reserve_plans_resources_fixed_release;
#[cfg(feature = "__reserve_plan_types")]
#[doc(inline)]
pub use reserves_reserve_plans_resources_fixed_release::*;
#[cfg(feature = "__reserve_plan_types")]
#[doc(hidden)]
pub mod reserves_reserve_plans_resources_manual_release;
#[cfg(feature = "__reserve_plan_types")]
#[doc(inline)]
pub use reserves_reserve_plans_resources_manual_release::*;
#[cfg(feature = "__reserve_plan_types")]
#[doc(hidden)]
pub mod reserves_reserve_plans_resources_rolling_release;
#[cfg(feature = "__reserve_plan_types")]
#[doc(inline)]
pub use reserves_reserve_plans_resources_rolling_release::*;
#[cfg(feature = "__reserve_release_types")]
#[doc(hidden)]
pub mod reserves_reserve_releases_resources_source_transaction;
#[cfg(feature = "__reserve_release_types")]
#[doc(inline)]
pub use reserves_reserve_releases_resources_source_transaction::*;
