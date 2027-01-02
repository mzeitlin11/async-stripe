#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Fraud` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_fraud;

miniserde::make_place!(Place);
#[cfg(feature = "__radar_value_list_types")]
#[doc(hidden)]
pub mod deleted_radar_value_list;
#[cfg(feature = "__radar_value_list_types")]
#[doc(inline)]
pub use deleted_radar_value_list::*;
#[cfg(feature = "__radar_value_list_item_types")]
#[doc(hidden)]
pub mod deleted_radar_value_list_item;
#[cfg(feature = "__radar_value_list_item_types")]
#[doc(inline)]
pub use deleted_radar_value_list_item::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_address;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_address::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_billing_details;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_billing_details::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_client_device_metadata;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_client_device_metadata::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_customer_details;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_customer_details::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_dispute_opened;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_dispute_opened::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_early_fraud_warning_received;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_early_fraud_warning_received::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_event;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_event::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_merchant_blocked;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_merchant_blocked::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_money_movement_card;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_money_movement_card::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_money_movement_details;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_money_movement_details::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_outcome;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_outcome::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_payment_details;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_payment_details::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_payment_method_details;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_payment_method_details::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_refunded;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_refunded::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_rejected;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_rejected::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_rejected_card;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_rejected_card::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_shipping;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_shipping::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_signal_v2;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_signal_v2::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_signals;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_signals::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_succeeded;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_succeeded::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_succeeded_card;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_succeeded_card::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_user_intervention_raised;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_user_intervention_raised::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_user_intervention_raised_custom;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_user_intervention_raised_custom::*;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(hidden)]
pub mod insights_resources_payment_evaluation_user_intervention_resolved;
#[cfg(feature = "__radar_payment_evaluation_types")]
#[doc(inline)]
pub use insights_resources_payment_evaluation_user_intervention_resolved::*;
#[cfg(feature = "__radar_early_fraud_warning_types")]
pub use radar_early_fraud_warning::types::*;
pub mod radar_early_fraud_warning;
#[cfg(feature = "__radar_payment_evaluation_types")]
pub use radar_payment_evaluation::types::*;
pub use stripe_shared::RadarEarlyFraudWarningId;
pub mod radar_payment_evaluation;
pub use stripe_shared::RadarPaymentEvaluationId;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod radar_rule;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use radar_rule::*;
#[cfg(feature = "__radar_value_list_types")]
pub use radar_value_list::types::*;
pub use stripe_shared::RadarRuleId;
pub mod radar_value_list;
#[cfg(any(feature = "__radar_value_list_item_types", feature = "__radar_value_list_types"))]
pub use radar_value_list_item::types::*;
pub use stripe_shared::RadarValueListId;
pub mod radar_value_list_item;
pub use stripe_shared::RadarValueListItemId;
#[cfg(feature = "__review_types")]
#[doc(hidden)]
pub mod radar_review_resource_location;
#[cfg(feature = "__review_types")]
#[doc(inline)]
pub use radar_review_resource_location::*;
#[cfg(feature = "__review_types")]
#[doc(hidden)]
pub mod radar_review_resource_session;
#[cfg(feature = "__review_types")]
#[doc(inline)]
pub use radar_review_resource_session::*;
#[cfg(feature = "__review_types")]
pub use review::types::*;
pub mod review;
pub use stripe_shared::ReviewId;
