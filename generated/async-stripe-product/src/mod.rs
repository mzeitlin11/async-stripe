#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Products` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_product;

miniserde::make_place!(Place);
#[cfg(feature = "__coupon_types")]
pub use coupon::types::*;
pub mod coupon;
pub use stripe_shared::CouponId;
#[cfg(feature = "__coupon_types")]
#[doc(hidden)]
pub mod coupon_applies_to;
#[cfg(feature = "__coupon_types")]
#[doc(inline)]
pub use coupon_applies_to::*;
#[cfg(feature = "__coupon_types")]
#[doc(hidden)]
pub mod coupon_currency_option;
#[cfg(feature = "__coupon_types")]
#[doc(inline)]
pub use coupon_currency_option::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::currency_option::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::custom_unit_amount::*;
#[cfg(feature = "__coupon_types")]
#[doc(hidden)]
pub mod deleted_coupon;
#[cfg(feature = "__coupon_types")]
#[doc(inline)]
pub use deleted_coupon::*;
#[cfg(feature = "__product_types")]
#[doc(hidden)]
pub mod deleted_product;
#[cfg(feature = "__product_types")]
#[doc(inline)]
pub use deleted_product::*;
#[cfg(feature = "__product_feature_types")]
#[doc(hidden)]
pub mod deleted_product_feature;
#[cfg(feature = "__product_feature_types")]
#[doc(inline)]
pub use deleted_product_feature::*;
#[cfg(feature = "__product_types")]
#[doc(hidden)]
pub mod package_dimensions;
#[cfg(feature = "__product_types")]
#[doc(inline)]
pub use package_dimensions::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::price::*;
pub mod price;
#[cfg(feature = "__product_types")]
pub use product::types::*;
pub use stripe_shared::PriceId;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::price_tier::*;
pub mod product;
#[cfg(feature = "__product_catalog_trial_offer_types")]
pub use product_catalog_trial_offer::types::*;
pub use stripe_shared::ProductId;
pub mod product_catalog_trial_offer;
pub use stripe_shared::ProductCatalogTrialOfferId;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(hidden)]
pub mod product_catalog_impl_endpoints_trial_offer_resource_relative_duration;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(inline)]
pub use product_catalog_impl_endpoints_trial_offer_resource_relative_duration::*;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(hidden)]
pub mod product_catalog_impl_endpoints_trial_offer_resource_transition;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(inline)]
pub use product_catalog_impl_endpoints_trial_offer_resource_transition::*;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(hidden)]
pub mod product_catalog_impl_endpoints_trial_offer_resource_trial_offer_duration;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(inline)]
pub use product_catalog_impl_endpoints_trial_offer_resource_trial_offer_duration::*;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(hidden)]
pub mod product_catalog_impl_endpoints_trial_offer_resource_trial_offer_end_behavior;
#[cfg(feature = "__product_catalog_trial_offer_types")]
#[doc(inline)]
pub use product_catalog_impl_endpoints_trial_offer_resource_trial_offer_end_behavior::*;
#[cfg(feature = "__product_feature_types")]
pub use product_feature::types::*;
pub mod product_feature;
pub use stripe_shared::ProductFeatureId;
#[cfg(feature = "__product_types")]
#[doc(hidden)]
pub mod product_marketing_feature;
#[cfg(feature = "__product_types")]
#[doc(inline)]
pub use product_marketing_feature::*;
#[cfg(feature = "__promotion_code_types")]
pub use promotion_code::types::*;
pub mod promotion_code;
pub use stripe_shared::PromotionCodeId;
#[cfg(feature = "__promotion_code_types")]
#[doc(hidden)]
pub mod promotion_code_currency_option;
#[cfg(feature = "__promotion_code_types")]
#[doc(inline)]
pub use promotion_code_currency_option::*;
#[cfg(feature = "__promotion_code_types")]
#[doc(hidden)]
pub mod promotion_codes_resource_promotion;
#[cfg(feature = "__promotion_code_types")]
#[doc(inline)]
pub use promotion_codes_resource_promotion::*;
#[cfg(feature = "__promotion_code_types")]
#[doc(hidden)]
pub mod promotion_codes_resource_restrictions;
#[cfg(feature = "__promotion_code_types")]
#[doc(inline)]
pub use promotion_codes_resource_restrictions::*;
#[cfg(feature = "__shipping_rate_types")]
pub use shipping_rate::types::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::recurring::*;
pub mod shipping_rate;
pub use stripe_shared::ShippingRateId;
#[cfg(feature = "__shipping_rate_types")]
#[doc(hidden)]
pub mod shipping_rate_currency_option;
#[cfg(feature = "__shipping_rate_types")]
#[doc(inline)]
pub use shipping_rate_currency_option::*;
#[cfg(feature = "__shipping_rate_types")]
#[doc(hidden)]
pub mod shipping_rate_delivery_estimate;
#[cfg(feature = "__shipping_rate_types")]
#[doc(inline)]
pub use shipping_rate_delivery_estimate::*;
#[cfg(feature = "__shipping_rate_types")]
#[doc(hidden)]
pub mod shipping_rate_delivery_estimate_bound;
#[cfg(feature = "__shipping_rate_types")]
#[doc(inline)]
pub use shipping_rate_delivery_estimate_bound::*;
#[cfg(feature = "__shipping_rate_types")]
#[doc(hidden)]
pub mod shipping_rate_fixed_amount;
#[cfg(feature = "__shipping_rate_types")]
#[doc(inline)]
pub use shipping_rate_fixed_amount::*;
#[cfg(feature = "__tax_code_types")]
pub use tax_code::types::*;
pub mod tax_code;
pub use stripe_shared::TaxCodeId;
#[cfg(feature = "__tax_code_types")]
#[doc(hidden)]
pub mod tax_code_requirements;
#[cfg(feature = "__tax_code_types")]
#[doc(inline)]
pub use tax_code_requirements::*;
#[cfg(feature = "__product_types")]
#[doc(hidden)]
pub mod tax_product_tax_details_resource_tax_details;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__customer_types",
    feature = "__invoice_item_types",
    feature = "__invoice_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types",
    feature = "__tax_rate_types"
))]
pub use stripe_shared::tax_rate::*;
#[cfg(feature = "__product_types")]
#[doc(inline)]
pub use tax_product_tax_details_resource_tax_details::*;
pub mod tax_rate;
pub use stripe_shared::TaxRateId;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__customer_types",
    feature = "__invoice_item_types",
    feature = "__invoice_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types",
    feature = "__tax_calculation_types",
    feature = "__tax_rate_types"
))]
pub use stripe_shared::tax_rate_flat_amount::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__payment_link_types",
    feature = "__price_types",
    feature = "__quote_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::transform_quantity::*;
