#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API,
//! centered around [Checkout Sessions](https://stripe.com/docs/api/checkout/sessions).

extern crate self as stripe_checkout;

miniserde::make_place!(Place);
#[cfg(feature = "__checkout_session_types")]
pub use checkout_session::types::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__charge_types",
    feature = "__checkout_session_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__identity_verification_report_types",
    feature = "__identity_verification_session_types",
    feature = "__invoice_types",
    feature = "__issuing_authorization_types",
    feature = "__issuing_card_types",
    feature = "__issuing_cardholder_types",
    feature = "__payment_intent_types",
    feature = "__payment_method_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__tax_location_types",
    feature = "__tax_settings_types",
    feature = "__terminal_reader_types",
    feature = "__topup_types",
    feature = "__treasury_inbound_transfer_types",
    feature = "__treasury_outbound_payment_types",
    feature = "__treasury_outbound_transfer_types",
    feature = "__treasury_received_credit_types",
    feature = "__treasury_received_debit_types",
    feature = "__treasury_transaction_entry_types",
    feature = "__treasury_transaction_types"
))]
pub use stripe_shared::address::*;
pub mod checkout_session;
pub use stripe_shared::CheckoutSessionId;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_acss_debit_mandate_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_acss_debit_mandate_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_acss_debit_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_acss_debit_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_affirm_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_affirm_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_afterpay_clearpay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_afterpay_clearpay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_alipay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_alipay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_alma_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_alma_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_amazon_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_amazon_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_au_becs_debit_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_au_becs_debit_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_bacs_debit_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_bacs_debit_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_bancontact_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_bancontact_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_billie_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_billie_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_boleto_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_boleto_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_card_installments_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_card_installments_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_card_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_card_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_cashapp_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_cashapp_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_customer_balance_bank_transfer_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_customer_balance_bank_transfer_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_customer_balance_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_customer_balance_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_eps_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_eps_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_financial_connections_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_financial_connections_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_financial_connections_payment_method_options_filters;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_financial_connections_payment_method_options_filters::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_fpx_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_fpx_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_giropay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_giropay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_grab_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_grab_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_ideal_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_ideal_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_kakao_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_kakao_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_klarna_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_klarna_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_konbini_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_konbini_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_kr_card_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_kr_card_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_link_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_link_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_link_wallet_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_link_wallet_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_mobilepay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_mobilepay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_multibanco_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_multibanco_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_naver_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_naver_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_oxxo_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_oxxo_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_p24_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_p24_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_payco_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_payco_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_payment_method_options_mandate_options_bacs_debit;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_payment_method_options_mandate_options_bacs_debit::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_payment_method_options_mandate_options_sepa_debit;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_payment_method_options_mandate_options_sepa_debit::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_paynow_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_paynow_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_paypal_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_paypal_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_payto_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_payto_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_pix_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_pix_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_revolut_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_revolut_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_samsung_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_samsung_pay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_satispay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_satispay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_scalapay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_scalapay_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_sepa_debit_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_sepa_debit_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_sequra_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_sequra_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_session_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_session_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_session_wallet_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_session_wallet_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_sofort_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_sofort_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_sunbit_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_sunbit_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_swish_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_swish_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_twint_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_twint_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_upi_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_upi_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_us_bank_account_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_us_bank_account_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod checkout_wechat_pay_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use checkout_wechat_pay_payment_method_options::*;
pub use stripe_shared::CheckoutSessionItemId;
pub use stripe_shared::DiscountId;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_link_types",
    feature = "__quote_types"
))]
pub use stripe_shared::checkout_session_item::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::connect_account_reference::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__discount_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::discount::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__discount_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::discount_source::*;
#[cfg(any(feature = "__checkout_session_types", feature = "__payment_link_types"))]
pub use stripe_shared::invoice_setting_checkout_rendering_options::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__payment_link_types",
    feature = "__quote_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::invoice_setting_custom_field::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_link_types",
    feature = "__quote_types"
))]
pub use stripe_shared::line_items_adjustable_quantity::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_link_types",
    feature = "__quote_types"
))]
pub use stripe_shared::line_items_discount_amount::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__credit_note_types",
    feature = "__invoice_types",
    feature = "__payment_link_types",
    feature = "__quote_types"
))]
pub use stripe_shared::line_items_tax_amount::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod mandate_options_payto;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use mandate_options_payto::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod mandate_options_upi;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use mandate_options_upi::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__refund_types"
))]
pub use stripe_shared::payment_flows_payment_intent_presentment_details::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__setup_intent_types"
))]
pub use stripe_shared::payment_method_config_biz_payment_method_configuration_details::*;
#[cfg(any(feature = "__checkout_session_types", feature = "__payment_intent_types"))]
pub use stripe_shared::payment_method_options_customer_balance_eu_bank_account::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__setup_intent_types"
))]
pub use stripe_shared::payment_method_options_mandate_options_pix::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_adaptive_pricing;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_adaptive_pricing::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_after_expiration;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_after_expiration::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_after_expiration_recovery;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_after_expiration_recovery::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_automatic_tax;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_automatic_tax::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_branding_settings;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_branding_settings::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_branding_settings_icon;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_branding_settings_icon::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_branding_settings_logo;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_branding_settings_logo::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_business_name;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_business_name::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_checkout_address_details;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_checkout_address_details::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_collected_information;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_collected_information::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_consent;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_consent::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_consent_collection;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_consent_collection::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_currency_conversion;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_currency_conversion::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields_dropdown;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields_dropdown::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields_label;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields_label::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields_numeric;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields_numeric::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields_option;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields_option::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_fields_text;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_fields_text::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_text;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_text::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_custom_text_position;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_custom_text_position::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_customer_details;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_customer_details::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_discount;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_discount::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_individual_name;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_individual_name::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_invoice_creation;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_invoice_creation::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_invoice_settings;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_invoice_settings::*;
#[cfg(any(feature = "__checkout_session_types", feature = "__payment_link_types"))]
pub use stripe_shared::payment_pages_checkout_session_managed_payments::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_name_collection;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_name_collection::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_optional_item;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_optional_item::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_optional_item_adjustable_quantity;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_optional_item_adjustable_quantity::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_payment_method_reuse_agreement;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_payment_method_reuse_agreement::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_permissions;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_permissions::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_phone_number_collection;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_phone_number_collection::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_saved_payment_method_options;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_saved_payment_method_options::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_shipping_address_collection;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_shipping_address_collection::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_shipping_cost;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_shipping_cost::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_shipping_option;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_shipping_option::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_tax_id;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_tax_id::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_tax_id_collection;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_tax_id_collection::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_total_details;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_total_details::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_checkout_session_total_details_resource_breakdown;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_checkout_session_total_details_resource_breakdown::*;
#[cfg(feature = "__checkout_session_types")]
#[doc(hidden)]
pub mod payment_pages_private_card_payment_method_options_resource_restrictions;
#[cfg(feature = "__checkout_session_types")]
#[doc(inline)]
pub use payment_pages_private_card_payment_method_options_resource_restrictions::*;
