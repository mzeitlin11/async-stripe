#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Payment Methods` and `Payment Links` sections
//! of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_payment;

miniserde::make_place!(Place);
pub use stripe_shared::ApplicationId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__capability_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__financial_connections_session_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types",
    feature = "__token_types"
))]
pub use stripe_shared::account_requirements_error::*;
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
#[cfg(feature = "__application_types")]
pub use stripe_shared::application::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__financial_connections_session_types",
    feature = "__payment_source_types",
    feature = "__source_types",
    feature = "__token_types"
))]
pub use stripe_shared::bank_account::*;
pub mod bank_account;
pub use stripe_shared::BankAccountId;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::billing_details::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__financial_connections_session_types",
    feature = "__payment_source_types",
    feature = "__source_types",
    feature = "__token_types"
))]
pub use stripe_shared::card::*;
pub mod card;
pub use stripe_shared::CardId;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod card_generated_from_payment_method_details;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use card_generated_from_payment_method_details::*;
#[cfg(feature = "__confirmation_token_types")]
pub use confirmation_token::types::*;
pub mod confirmation_token;
pub use stripe_shared::ConfirmationTokenId;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_token_payment_method_preview_card;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_token_payment_method_preview_card::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_token_payment_method_preview_card_wallet;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_token_payment_method_preview_card_wallet::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_token_payment_method_preview_card_wallet_link;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_token_payment_method_preview_card_wallet_link::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_token_payment_method_preview_link;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_token_payment_method_preview_link::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_mandate_data;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_mandate_data::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_mandate_data_resource_customer_acceptance;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_mandate_data_resource_customer_acceptance::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_mandate_data_resource_customer_acceptance_resource_online;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_mandate_data_resource_customer_acceptance_resource_online::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_payment_method_options;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_payment_method_options::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_payment_method_options_resource_card;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_payment_method_options_resource_card::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_payment_method_options_resource_card_resource_installment;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_payment_method_options_resource_card_resource_installment::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_payment_method_preview;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_payment_method_preview::*;
#[cfg(feature = "__confirmation_token_types")]
#[doc(hidden)]
pub mod confirmation_tokens_resource_shipping;
#[cfg(feature = "__confirmation_token_types")]
#[doc(inline)]
pub use confirmation_tokens_resource_shipping::*;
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
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod custom_logo;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use custom_logo::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__source_types"
))]
pub use stripe_shared::deleted_bank_account::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__source_types"
))]
pub use stripe_shared::deleted_card::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types"
))]
pub use stripe_shared::deleted_external_account::*;
#[cfg(any(feature = "__bank_account_types", feature = "__card_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod deleted_payment_source;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__source_types"
))]
#[doc(inline)]
pub use deleted_payment_source::*;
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
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__financial_connections_session_types",
    feature = "__payment_source_types",
    feature = "__source_types",
    feature = "__token_types"
))]
pub use stripe_shared::external_account_requirements::*;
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
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod networks;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use networks::*;
#[cfg(feature = "__payment_attempt_record_types")]
pub use payment_attempt_record::types::*;
pub mod payment_attempt_record;
pub use stripe_shared::PaymentAttemptRecordId;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_alipay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_alipay::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_method_types",
    feature = "__payment_record_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::payment_flows_private_payment_methods_card_present_common_wallet::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_klarna_dob;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_klarna_dob::*;
#[cfg(feature = "__payment_link_types")]
pub use payment_link::types::*;
pub mod payment_link;
pub use stripe_shared::PaymentLinkId;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_after_completion;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_after_completion::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_automatic_tax;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_automatic_tax::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_business_name;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_business_name::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_card_payment_method_options;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_card_payment_method_options::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_card_restrictions;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_card_restrictions::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_completed_sessions;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_completed_sessions::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_completion_behavior_confirmation_page;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_completion_behavior_confirmation_page::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_completion_behavior_redirect;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_completion_behavior_redirect::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_consent_collection;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_consent_collection::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields_dropdown;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields_dropdown::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields_dropdown_option;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields_dropdown_option::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields_label;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields_label::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields_numeric;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields_numeric::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_fields_text;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_fields_text::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_text;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_text::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_custom_text_position;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_custom_text_position::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_individual_name;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_individual_name::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_invoice_creation;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_invoice_creation::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_invoice_settings;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_invoice_settings::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_name_collection;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_name_collection::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_optional_item;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_optional_item::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_optional_item_adjustable_quantity;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_optional_item_adjustable_quantity::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_payment_intent_data;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_payment_intent_data::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_payment_method_options;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_payment_method_options::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_payment_method_reuse_agreement;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_payment_method_reuse_agreement::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_phone_number_collection;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_phone_number_collection::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_restrictions;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_restrictions::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_shipping_address_collection;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_shipping_address_collection::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_shipping_option;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_shipping_option::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_subscription_data;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_subscription_data::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_subscription_data_invoice_settings;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_subscription_data_invoice_settings::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_tax_id_collection;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_tax_id_collection::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod payment_links_resource_transfer_data;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use payment_links_resource_transfer_data::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
pub use payment_method::types::*;
pub mod payment_method;
pub use stripe_shared::PaymentMethodId;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_acss_debit;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_acss_debit::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_affirm;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_affirm::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_afterpay_clearpay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_afterpay_clearpay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_alma;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_alma::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_amazon_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_amazon_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_au_becs_debit;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_au_becs_debit::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_bacs_debit;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_bacs_debit::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_bancontact;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_bancontact::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_billie;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_billie::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_bizum;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_bizum::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_blik;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_blik::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_boleto;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_boleto::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_checks;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_checks::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_generated_card;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_generated_card::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_present;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_present::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_present_networks;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_present_networks::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_amex_express_checkout;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_amex_express_checkout::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_apple_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_apple_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_google_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_google_pay::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_link;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_link::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_masterpass;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_masterpass::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_samsung_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_samsung_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_card_wallet_visa_checkout;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_card_wallet_visa_checkout::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_cashapp;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_cashapp::*;
#[cfg(feature = "__payment_method_configuration_types")]
#[doc(hidden)]
pub mod payment_method_config_resource_display_preference;
#[cfg(feature = "__payment_method_configuration_types")]
#[doc(inline)]
pub use payment_method_config_resource_display_preference::*;
#[cfg(feature = "__payment_method_configuration_types")]
#[doc(hidden)]
pub mod payment_method_config_resource_payment_method_properties;
#[cfg(feature = "__payment_method_configuration_types")]
#[doc(inline)]
pub use payment_method_config_resource_payment_method_properties::*;
#[cfg(feature = "__payment_method_configuration_types")]
pub use payment_method_configuration::types::*;
pub mod payment_method_configuration;
pub use stripe_shared::PaymentMethodConfigurationId;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_crypto;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_crypto::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_custom;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_custom::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_customer_balance;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_customer_balance::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_ach_credit_transfer::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_ach_debit::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__payment_intent_types"
))]
pub use stripe_shared::payment_method_details_card_installments_plan::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_method_types",
    feature = "__payment_record_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::payment_method_details_card_present::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_method_types",
    feature = "__payment_record_types",
    feature = "__setup_attempt_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::payment_method_details_card_present_offline::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_method_types",
    feature = "__payment_record_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::payment_method_details_card_present_receipt::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_crypto::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_customer_balance::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_fpx::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_grabpay::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_interac_present::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_interac_present_receipt::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_kr_card::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_acss_debit;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_acss_debit::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_affirm;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_affirm::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_afterpay_clearpay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_afterpay_clearpay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_alipay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_alipay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_alma;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_alma::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_amazon_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_amazon_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_au_becs_debit;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_au_becs_debit::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_bacs_debit;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_bacs_debit::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_bancontact;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_bancontact::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_billie;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_billie::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_bizum;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_bizum::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_blik;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_blik::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_boleto;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_boleto::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_cashapp;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_cashapp::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_eps;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_eps::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_giropay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_giropay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_ideal;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_ideal::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_kakao_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_kakao_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_klarna;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_klarna::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_konbini;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_konbini::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_link;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_link::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_mb_way;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_mb_way::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_mobilepay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_mobilepay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_momo;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_momo::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_multibanco;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_multibanco::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_naver_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_naver_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_nz_bank_account;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_nz_bank_account::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_oxxo;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_oxxo::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_p24;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_p24::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_pay_by_bank;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_pay_by_bank::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_payco;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_payco::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_paynow;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_paynow::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_paypay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_paypay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_payto;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_payto::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_pix;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_pix::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_promptpay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_promptpay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_revolut_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_revolut_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_samsung_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_samsung_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_satispay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_satispay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_scalapay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_scalapay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_sepa_debit;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_sepa_debit::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_sequra;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_sequra::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_sofort;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_sofort::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_sunbit;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_sunbit::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_swish;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_swish::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_twint;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_twint::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_upi;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_upi::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_us_bank_account;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_us_bank_account::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_wechat_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_wechat_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payment_method_details_payment_record_zip;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payment_method_details_payment_record_zip::*;
#[cfg(feature = "__payment_method_domain_types")]
pub use payment_method_domain::types::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_paypal::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_sepa_credit_transfer::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_stripe_account::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_wechat::*;
pub mod payment_method_domain;
pub use stripe_shared::PaymentMethodDomainId;
#[cfg(feature = "__payment_method_domain_types")]
#[doc(hidden)]
pub mod payment_method_domain_resource_payment_method_status;
#[cfg(feature = "__payment_method_domain_types")]
#[doc(inline)]
pub use payment_method_domain_resource_payment_method_status::*;
#[cfg(feature = "__payment_method_domain_types")]
#[doc(hidden)]
pub mod payment_method_domain_resource_payment_method_status_details;
#[cfg(feature = "__payment_method_domain_types")]
#[doc(inline)]
pub use payment_method_domain_resource_payment_method_status_details::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_eps;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_eps::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_fpx;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_fpx::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_giropay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_giropay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_grabpay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_grabpay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_ideal;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_ideal::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_interac_present;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_interac_present::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_kakao_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_kakao_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_klarna;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_klarna::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_konbini;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_konbini::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_kr_card;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_kr_card::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_link;
#[cfg(any(
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_link::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_mb_way;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_mb_way::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_mobilepay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_mobilepay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_multibanco;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_multibanco::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_naver_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_naver_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_nz_bank_account;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_nz_bank_account::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_oxxo;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_oxxo::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_p24;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_p24::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_pay_by_bank;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_pay_by_bank::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_payco;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_payco::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_paynow;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_paynow::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_paypal;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_paypal::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_paypay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_paypay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_payto;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_payto::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_pix;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_pix::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_promptpay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_promptpay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_revolut_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_revolut_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_samsung_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_samsung_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_satispay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_satispay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_scalapay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_scalapay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_sepa_debit;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_sepa_debit::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_sequra;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_sequra::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_sofort;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_sofort::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_sunbit;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_sunbit::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_swish;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_swish::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_twint;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_twint::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_upi;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_upi::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_us_bank_account;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_us_bank_account::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_us_bank_account_blocked;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_us_bank_account_blocked::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_us_bank_account_status_details;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_us_bank_account_status_details::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_wechat_pay;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_wechat_pay::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod payment_method_zip;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use payment_method_zip::*;
#[cfg(feature = "__payment_record_types")]
pub use payment_record::types::*;
#[cfg(any(feature = "__checkout_session_types", feature = "__payment_link_types"))]
pub use stripe_shared::payment_pages_checkout_session_managed_payments::*;
pub mod payment_record;
pub use stripe_shared::PaymentRecordId;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_address;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_address::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_amount;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_amount::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_billing_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_billing_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_customer_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_customer_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_alma_details_resource_installments;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_alma_details_resource_installments::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_amazon_pay_details_resource_funding;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_amazon_pay_details_resource_funding::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_amazon_pay_details_resource_funding_resource_funding_card;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_amazon_pay_details_resource_funding_resource_funding_card::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_checks;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_checks::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_installment_plan;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_installment_plan::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_installments;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_installments::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_network_token;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_network_token::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_three_d_secure;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_three_d_secure::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_apple_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_apple_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_google_pay;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_google_pay::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_link;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_card_details_resource_wallet_resource_link::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_custom_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_custom_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_klarna_details_resource_payer_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_klarna_details_resource_payer_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_klarna_details_resource_payer_details_resource_payer_details_address;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_klarna_details_resource_payer_details_resource_payer_details_address::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_konbini_details_resource_store;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_konbini_details_resource_store::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_mobilepay_details_resource_card;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_mobilepay_details_resource_card::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_revolut_pay_details_resource_funding;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_revolut_pay_details_resource_funding::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_payment_method_revolut_pay_details_resource_funding_resource_funding_card;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_payment_method_revolut_pay_details_resource_funding_resource_funding_card::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_processor_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_processor_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_processor_details_resource_custom_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_processor_details_resource_custom_details::*;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(hidden)]
pub mod payments_primitives_payment_records_resource_shipping_details;
#[cfg(any(feature = "__payment_attempt_record_types", feature = "__payment_record_types"))]
#[doc(inline)]
pub use payments_primitives_payment_records_resource_shipping_details::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::paypal_seller_protection::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::radar_radar_options::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod sepa_debit_generated_from;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use sepa_debit_generated_from::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__charge_types",
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__payment_intent_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::shipping::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source::*;
pub mod source;
pub use stripe_shared::SourceId;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_code_verification_flow::*;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(hidden)]
pub mod source_mandate_notification;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(inline)]
pub use source_mandate_notification::*;
pub use stripe_shared::SourceMandateNotificationId;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(hidden)]
pub mod source_mandate_notification_acss_debit_data;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(inline)]
pub use source_mandate_notification_acss_debit_data::*;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(hidden)]
pub mod source_mandate_notification_bacs_debit_data;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(inline)]
pub use source_mandate_notification_bacs_debit_data::*;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(hidden)]
pub mod source_mandate_notification_sepa_debit_data;
#[cfg(feature = "__source_mandate_notification_types")]
#[doc(inline)]
pub use source_mandate_notification_sepa_debit_data::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_order::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_order_item::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_owner::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_receiver_flow::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_redirect_flow::*;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction::*;
pub use stripe_shared::SourceTransactionId;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction_ach_credit_transfer_data;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction_ach_credit_transfer_data::*;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction_chf_credit_transfer_data;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction_chf_credit_transfer_data::*;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction_gbp_credit_transfer_data;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction_gbp_credit_transfer_data::*;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction_paper_check_data;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction_paper_check_data::*;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(hidden)]
pub mod source_transaction_sepa_credit_transfer_data;
#[cfg(any(feature = "__source_transaction_types", feature = "__source_types"))]
#[doc(inline)]
pub use source_transaction_sepa_credit_transfer_data::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_ach_credit_transfer::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_ach_debit::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_acss_debit::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_alipay::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_au_becs_debit::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_bancontact::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_card::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_card_present::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_eps::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_giropay::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_ideal::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_klarna::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_multibanco::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_p24::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_sepa_credit_transfer::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_sepa_debit::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_sofort::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_three_d_secure::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_mandate_notification_types",
    feature = "__source_types",
    feature = "__topup_types"
))]
pub use stripe_shared::source_type_wechat::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod subscriptions_trials_resource_end_behavior;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use subscriptions_trials_resource_end_behavior::*;
#[cfg(feature = "__payment_link_types")]
#[doc(hidden)]
pub mod subscriptions_trials_resource_trial_settings;
#[cfg(feature = "__payment_link_types")]
#[doc(inline)]
pub use subscriptions_trials_resource_trial_settings::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
pub use three_d_secure_authentication::types::*;
pub mod three_d_secure_authentication;
pub use stripe_shared::ThreeDSecureAuthenticationId;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_acquirer_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_acquirer_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_browser_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_browser_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_cartes_bancaires;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_cartes_bancaires::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_challenge_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_challenge_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_channel;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_channel::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_data_share_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_data_share_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_expiry;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_expiry::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_flow_preference;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_flow_preference::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_frictionless_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_frictionless_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_future_usage;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_future_usage::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_installment;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_installment::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_network_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_network_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_outcome_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_outcome_details::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_recurring;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_recurring::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_shipping_address;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_shipping_address::*;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(hidden)]
pub mod three_d_secure_standalone_resource_three_ri_details;
#[cfg(feature = "__three_d_secure_authentication_types")]
#[doc(inline)]
pub use three_d_secure_standalone_resource_three_ri_details::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod three_d_secure_usage;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__financial_connections_session_types",
    feature = "__payment_source_types",
    feature = "__source_types",
    feature = "__token_types"
))]
pub use stripe_shared::token_card_networks::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use three_d_secure_usage::*;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(hidden)]
pub mod us_bank_account_networks;
#[cfg(any(
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
#[doc(inline)]
pub use us_bank_account_networks::*;
