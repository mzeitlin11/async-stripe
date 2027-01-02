#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Core Resources` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_core;

miniserde::make_place!(Place);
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
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod amazon_pay_underlying_payment_method_funding_details;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use amazon_pay_underlying_payment_method_funding_details::*;
#[cfg(feature = "__balance_types")]
pub use balance::types::*;
pub use stripe_shared::ApplicationId;
pub use stripe_shared::api_errors::*;
#[cfg(feature = "__application_types")]
pub use stripe_shared::application::*;
pub mod balance;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_amount;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_amount::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_amount_available;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_amount_available::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_amount_by_source_type;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_amount_by_source_type::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_amount_net;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_amount_net::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_detail;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_detail::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_detail_ungated;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_detail_ungated::*;
#[cfg(feature = "__balance_types")]
#[doc(hidden)]
pub mod balance_net_available;
#[cfg(feature = "__balance_types")]
#[doc(inline)]
pub use balance_net_available::*;
#[cfg(feature = "__balance_settings_types")]
pub use balance_settings::types::*;
pub mod balance_settings;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_automatic_transfer_rule;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_automatic_transfer_rule::*;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_payments;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_payments::*;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_payout_schedule;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_payout_schedule::*;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_payouts;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_payouts::*;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_settlement_timing;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_settlement_timing::*;
#[cfg(feature = "__balance_settings_types")]
#[doc(hidden)]
pub mod balance_settings_resource_start_of_day;
#[cfg(feature = "__balance_settings_types")]
#[doc(inline)]
pub use balance_settings_resource_start_of_day::*;
#[cfg(any(
    feature = "__balance_transaction_types",
    feature = "__dispute_types",
    feature = "__issuing_authorization_types",
    feature = "__issuing_dispute_types",
    feature = "__treasury_transaction_entry_types",
    feature = "__treasury_transaction_types"
))]
pub use stripe_shared::balance_transaction::*;
pub mod balance_transaction;
pub use stripe_shared::BalanceTransactionId;
pub use stripe_shared::BalanceTransactionSourceId;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__customer_types",
    feature = "__payment_method_types",
    feature = "__terminal_reader_types"
))]
pub use stripe_shared::billing_details::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod card_mandate_payment_method_details;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use card_mandate_payment_method_details::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod card_mandate_payment_method_details_india;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use card_mandate_payment_method_details_india::*;
#[cfg(any(feature = "__cash_balance_types", feature = "__customer_types"))]
pub use cash_balance::types::*;
pub mod cash_balance;
#[cfg(feature = "__charge_types")]
pub use charge::types::*;
pub mod charge;
pub use stripe_shared::ChargeId;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod charge_fraud_details;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use charge_fraud_details::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod charge_outcome;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use charge_outcome::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod charge_transfer_data;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use charge_transfer_data::*;
#[cfg(feature = "__balance_transaction_types")]
#[doc(hidden)]
pub mod connect_collection_transfer;
#[cfg(feature = "__balance_transaction_types")]
#[doc(inline)]
pub use connect_collection_transfer::*;
#[cfg(feature = "__customer_types")]
pub use customer::types::*;
pub use stripe_shared::ConnectCollectionTransferId;
pub mod customer;
pub use stripe_shared::CustomerId;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod customer_acceptance;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use customer_acceptance::*;
#[cfg(any(feature = "__cash_balance_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_customer_balance_settings;
#[cfg(any(feature = "__cash_balance_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_customer_balance_settings::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_adjusted_for_overdraft;
#[cfg(any(
    feature = "__customer_cash_balance_transaction_types",
    feature = "__customer_types"
))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_adjusted_for_overdraft::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_applied_to_payment_transaction;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_applied_to_payment_transaction::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction;
#[cfg(any(
    feature = "__customer_cash_balance_transaction_types",
    feature = "__customer_types"
))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_eu_bank_transfer;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_eu_bank_transfer::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_gb_bank_transfer;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_gb_bank_transfer::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_jp_bank_transfer;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_jp_bank_transfer::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_us_bank_transfer;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_funded_transaction_resource_bank_transfer_resource_us_bank_transfer::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_refunded_from_payment_transaction;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_refunded_from_payment_transaction::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_transferred_to_balance;
#[cfg(any(
    feature = "__customer_cash_balance_transaction_types",
    feature = "__customer_types"
))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_transferred_to_balance::*;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(hidden)]
pub mod customer_balance_resource_cash_balance_transaction_resource_unapplied_from_payment_transaction;
#[cfg(any(feature = "__customer_cash_balance_transaction_types", feature = "__customer_types"))]
#[doc(inline)]
pub use customer_balance_resource_cash_balance_transaction_resource_unapplied_from_payment_transaction::*;#[cfg(any(feature = "__customer_balance_transaction_types", feature = "__customer_types"))]
pub use customer_balance_transaction::types::*;
pub mod customer_balance_transaction;
#[cfg(any(
    feature = "__customer_cash_balance_transaction_types",
    feature = "__customer_types"
))]
pub use customer_cash_balance_transaction::types::*;
pub use stripe_shared::CustomerBalanceTransactionId;
pub mod customer_cash_balance_transaction;
#[cfg(feature = "__customer_session_types")]
pub use customer_session::types::*;
pub use stripe_shared::CustomerCashBalanceTransactionId;
pub mod customer_session;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_active_entitlements;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_active_entitlements::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_buy_button;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_buy_button::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_customer_portal;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_customer_portal::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_customer_sheet;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_customer_sheet::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_customer_sheet_resource_features;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_customer_sheet_resource_features::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_mobile_payment_element;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_mobile_payment_element::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_mobile_payment_element_resource_features;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_mobile_payment_element_resource_features::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_payment_element;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_payment_element::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_payment_element_resource_features;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_payment_element_resource_features::*;
#[cfg(feature = "__customer_session_types")]
#[doc(hidden)]
pub mod customer_session_resource_components_resource_pricing_table;
#[cfg(feature = "__customer_session_types")]
#[doc(inline)]
pub use customer_session_resource_components_resource_pricing_table::*;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod customer_tax;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use customer_tax::*;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod customer_tax_location;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use customer_tax_location::*;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod deleted_customer;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use deleted_customer::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
pub use stripe_shared::deleted_discount::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod destination_details_unimplemented;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use destination_details_unimplemented::*;
#[cfg(feature = "__dispute_types")]
pub use dispute::types::*;
pub use stripe_shared::DiscountId;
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
pub mod dispute;
pub use stripe_shared::DisputeId;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_appeal;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_appeal::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_appeal_card;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_appeal_card::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_eligibility;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_eligibility::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_eligibility_mastercard_compliance;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_eligibility_mastercard_compliance::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_eligibility_visa_compelling_evidence3;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_eligibility_visa_compelling_evidence3::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_eligibility_visa_compliance;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_eligibility_visa_compliance::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_evidence;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_evidence::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_evidence_mastercard_compliance;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_evidence_mastercard_compliance::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_evidence_visa_compelling_evidence3;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_evidence_visa_compelling_evidence3::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_enhanced_evidence_visa_compliance;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_enhanced_evidence_visa_compliance::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_evidence;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_evidence::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_evidence_details;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_evidence_details::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_payment_method_details;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_payment_method_details::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_payment_method_details_amazon_pay;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_payment_method_details_amazon_pay::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_payment_method_details_card;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_payment_method_details_card::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_payment_method_details_klarna;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_payment_method_details_klarna::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_payment_method_details_paypal;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_payment_method_details_paypal::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_transaction_shipping_address;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_transaction_shipping_address::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_visa_compelling_evidence3_disputed_transaction;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_visa_compelling_evidence3_disputed_transaction::*;
#[cfg(feature = "__dispute_types")]
#[doc(hidden)]
pub mod dispute_visa_compelling_evidence3_prior_undisputed_transaction;
#[cfg(feature = "__dispute_types")]
#[doc(inline)]
pub use dispute_visa_compelling_evidence3_prior_undisputed_transaction::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod email_sent;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use email_sent::*;
#[cfg(feature = "__event_types")]
pub use stripe_shared::event::*;
pub mod event;
pub use stripe_shared::EventId;
#[cfg(any(
    feature = "__balance_transaction_types",
    feature = "__dispute_types",
    feature = "__issuing_authorization_types",
    feature = "__issuing_dispute_types",
    feature = "__treasury_transaction_entry_types",
    feature = "__treasury_transaction_types"
))]
pub use stripe_shared::fee::*;
#[cfg(any(
    feature = "__file_types",
    feature = "__reporting_report_run_types",
    feature = "__scheduled_query_run_types"
))]
pub use stripe_shared::file::*;
pub mod file;
pub use stripe_shared::FileId;
#[cfg(any(
    feature = "__file_link_types",
    feature = "__file_types",
    feature = "__reporting_report_run_types",
    feature = "__scheduled_query_run_types"
))]
pub use stripe_shared::file_link::*;
pub mod file_link;
pub use stripe_shared::FileLinkId;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod funding_instructions;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use funding_instructions::*;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use funding_instructions_bank_transfer::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_aba_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_aba_record::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_financial_address;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_financial_address::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_iban_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_iban_record::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_sort_code_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_sort_code_record::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_spei_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_spei_record::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_swift_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_swift_record::*;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(hidden)]
pub mod funding_instructions_bank_transfer_zengin_record;
#[cfg(any(feature = "__customer_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use funding_instructions_bank_transfer_zengin_record::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod internal_card;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use internal_card::*;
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
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod invoice_setting_customer_rendering_options;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use invoice_setting_customer_rendering_options::*;
#[cfg(feature = "__customer_types")]
#[doc(hidden)]
pub mod invoice_setting_customer_setting;
#[cfg(feature = "__customer_types")]
#[doc(inline)]
pub use invoice_setting_customer_setting::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod klarna_address;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use klarna_address::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod klarna_payer_details;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use klarna_payer_details::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod level3;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use level3::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod level3_line_items;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use level3_line_items::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod linked_account_options_common;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use linked_account_options_common::*;
#[cfg(feature = "__mandate_types")]
pub use mandate::types::*;
pub mod mandate;
pub use stripe_shared::MandateId;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_acss_debit;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_acss_debit::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_amazon_pay;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_amazon_pay::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_au_becs_debit;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_au_becs_debit::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_bacs_debit;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_bacs_debit::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_blik;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_blik::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_cashapp;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_cashapp::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_kakao_pay;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_kakao_pay::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_klarna;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_klarna::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_kr_card;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_kr_card::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_link;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_link::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_multi_use;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_multi_use::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_naver_pay;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_naver_pay::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_nz_bank_account;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_nz_bank_account::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_payment_method_details;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_payment_method_details::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_paypal;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_paypal::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_payto;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_payto::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_pix;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_pix::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_revolut_pay;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_revolut_pay::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_sepa_debit;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_sepa_debit::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_single_use;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_single_use::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_twint;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_twint::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_upi;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_upi::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod mandate_us_bank_account;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use mandate_us_bank_account::*;
#[cfg(feature = "__event_types")]
pub use stripe_shared::notification_event_data::*;
#[cfg(feature = "__event_types")]
pub use stripe_shared::notification_event_request::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod offline_acceptance;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use offline_acceptance::*;
#[cfg(feature = "__mandate_types")]
#[doc(hidden)]
pub mod online_acceptance;
#[cfg(feature = "__mandate_types")]
#[doc(inline)]
pub use online_acceptance::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_data;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_data::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_amount_details;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_amount_details::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_amount_details_client_resource_tip;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_amount_details_client_resource_tip::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_amount_details_resource_error;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_amount_details_resource_error::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_amount_details_resource_line_items_list_resource_line_item_resource_payment_method_options;
#[cfg(any(feature = "__payment_intent_amount_details_line_item_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use payment_flows_amount_details_resource_line_items_list_resource_line_item_resource_payment_method_options::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_amount_details_resource_line_items_list_resource_line_item_resource_tax;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(inline)]
pub use payment_flows_amount_details_resource_line_items_list_resource_line_item_resource_tax::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_amount_details_resource_shipping;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_amount_details_resource_shipping::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_amount_details_resource_tax;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_amount_details_resource_tax::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_automatic_payment_methods_payment_intent;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_automatic_payment_methods_payment_intent::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod payment_flows_automatic_payment_methods_setup_intent;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use payment_flows_automatic_payment_methods_setup_intent::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_affiliate;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_affiliate::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_date_of_birth;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_date_of_birth::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_discounts;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_discounts::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_distance;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_distance::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_driver;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_driver::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_extra_charge;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_extra_charge::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_insurance;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_insurance::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_location;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_location::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_tax;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_tax::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_tax_item;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_tax_item::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_total;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_total::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_vehicle;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_car_rental_data_resource_car_rental_supplementary_vehicle::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_accommodation;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_accommodation::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_affiliate;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_affiliate::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_discount;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_discount::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_extra_charge;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_extra_charge::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_guest;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_guest::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_host;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_host::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_insurance;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_insurance::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_tax;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_tax::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_tax_item;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_tax_item::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_total;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_industry_metadata_lodging_data_resource_lodging_supplementary_total::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_payment_details;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_payment_details::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_payment_intent_async_workflows;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_payment_intent_async_workflows::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_payment_intent_async_workflows_resource_inputs;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_payment_intent_async_workflows_resource_inputs::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_payment_intent_async_workflows_resource_inputs_resource_tax;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_payment_intent_async_workflows_resource_inputs_resource_tax::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__refund_types"
))]
pub use stripe_shared::payment_flows_payment_intent_presentment_details::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_alma_details_resource_installments;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_alma_details_resource_installments::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_billie_payment_method_options_resource_company_details;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_billie_payment_method_options_resource_company_details::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_billie_payment_method_options_resource_company_details_resource_company_details_registered_address;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_billie_payment_method_options_resource_company_details_resource_company_details_registered_address::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_extended_authorization_extended_authorization;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_extended_authorization_extended_authorization::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_incremental_authorization_incremental_authorization;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_incremental_authorization_incremental_authorization::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_overcapture_overcapture;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_details_api_resource_enterprise_features_overcapture_overcapture::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_details_api_resource_multicapture;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_details_api_resource_multicapture::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_payment_intent_amount_details_line_item_payment_method_options;
#[cfg(any(feature = "__payment_intent_amount_details_line_item_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_payment_intent_amount_details_line_item_payment_method_options::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_card_present_amount_details_line_item_payment_method_options;
#[cfg(any(feature = "__payment_intent_amount_details_line_item_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_card_present_amount_details_line_item_payment_method_options::*;#[cfg(any(feature = "__charge_types", feature = "__confirmation_token_types", feature = "__customer_types", feature = "__payment_attempt_record_types", feature = "__payment_method_types", feature = "__payment_record_types", feature = "__terminal_reader_types"))]
pub use stripe_shared::payment_flows_private_payment_methods_card_present_common_wallet::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_financial_connections_common_linked_account_options_filters;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_financial_connections_common_linked_account_options_filters::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_kakao_pay_payment_method_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_kakao_pay_payment_method_options::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_klarna_payment_intent_amount_details_line_item_payment_method_options;
#[cfg(any(feature = "__payment_intent_amount_details_line_item_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_klarna_payment_intent_amount_details_line_item_payment_method_options::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_konbini_details_resource_store;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_konbini_details_resource_store::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_naver_pay_payment_method_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_naver_pay_payment_method_options::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_payco_payment_method_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_payco_payment_method_options::*;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_paypal_amount_details_line_item_payment_method_options;
#[cfg(any(feature = "__payment_intent_amount_details_line_item_types", feature = "__payment_intent_types"))]
#[doc(inline)]
pub use payment_flows_private_payment_methods_paypal_amount_details_line_item_payment_method_options::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_samsung_pay_payment_method_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_samsung_pay_payment_method_options::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod payment_flows_private_payment_methods_satispay_setup_attempt_details;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use payment_flows_private_payment_methods_satispay_setup_attempt_details::*;
#[cfg(feature = "__payment_intent_types")]
pub use payment_intent::types::*;
pub mod payment_intent;
#[cfg(any(
    feature = "__payment_intent_amount_details_line_item_types",
    feature = "__payment_intent_types"
))]
pub use payment_intent_amount_details_line_item::types::*;
pub use stripe_shared::PaymentIntentId;
pub mod payment_intent_amount_details_line_item;
pub use stripe_shared::PaymentIntentAmountDetailsLineItemId;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_card_processing;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_card_processing::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_alipay_handle_redirect;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_alipay_handle_redirect::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_intent_next_action_blik_authorize;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_intent_next_action_blik_authorize::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_boleto;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_boleto::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_card_await_notification;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_card_await_notification::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_intent_next_action_cashapp_handle_redirect_or_display_qr_code;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_intent_next_action_cashapp_handle_redirect_or_display_qr_code::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_intent_next_action_cashapp_qr_code;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_intent_next_action_cashapp_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_display_bank_transfer_instructions;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_display_bank_transfer_instructions::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_display_multibanco_details;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_display_multibanco_details::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_display_oxxo_details;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_display_oxxo_details::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_klarna_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_klarna_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini_familymart;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini_familymart::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini_lawson;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini_lawson::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini_ministop;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini_ministop::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini_seicomart;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini_seicomart::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_konbini_stores;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_konbini_stores::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_paynow_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_paynow_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_pix_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_pix_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_promptpay_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_promptpay_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_redirect_to_url;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_redirect_to_url::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_swish_handle_redirect_or_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_swish_handle_redirect_or_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_swish_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_swish_qr_code::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_intent_next_action_upi_handle_redirect_or_display_qr_code;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_intent_next_action_upi_handle_redirect_or_display_qr_code::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_intent_next_action_upiqr_code;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_intent_next_action_upiqr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_verify_with_microdeposits;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_verify_with_microdeposits::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_wechat_pay_display_qr_code;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_wechat_pay_display_qr_code::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_wechat_pay_redirect_to_android_app;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_wechat_pay_redirect_to_android_app::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_next_action_wechat_pay_redirect_to_ios_app;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_next_action_wechat_pay_redirect_to_ios_app::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_acss_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_acss_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_au_becs_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_au_becs_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_bacs_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_bacs_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_blik;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_blik::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_card;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_card::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_eps;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_eps::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_link;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_link::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mandate_options_acss_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mandate_options_acss_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mandate_options_bacs_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mandate_options_bacs_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mandate_options_blik;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mandate_options_blik::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mandate_options_payto;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mandate_options_payto::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mandate_options_sepa_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mandate_options_sepa_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_mobilepay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_mobilepay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_nz_bank_account;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_nz_bank_account::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_payto;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_payto::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_sepa_debit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_sepa_debit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_swish;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_swish::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_payment_method_options_us_bank_account;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_payment_method_options_us_bank_account::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_processing;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_processing::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_intent_processing_customer_notification;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_intent_processing_customer_notification::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__setup_intent_types"
))]
pub use stripe_shared::payment_method_config_biz_payment_method_configuration_details::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details::*;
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
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_acss_debit;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_acss_debit::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_affirm;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_affirm::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_afterpay_clearpay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_afterpay_clearpay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_alipay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_alipay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_alma;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_alma::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_amazon_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_amazon_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_au_becs_debit;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_au_becs_debit::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_bacs_debit;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_bacs_debit::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_bancontact;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_bancontact::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_billie;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_billie::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_bizum;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_bizum::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_blik;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_blik::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_boleto;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_boleto::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_checks;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_checks::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_installments;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_installments::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__confirmation_token_types",
    feature = "__payment_intent_types"
))]
pub use stripe_shared::payment_method_details_card_installments_plan::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_network_token;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_network_token::*;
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
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_amex_express_checkout;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet_amex_express_checkout::*;
#[cfg(any(feature = "__charge_types", feature = "__setup_attempt_types"))]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_apple_pay;
#[cfg(any(feature = "__charge_types", feature = "__setup_attempt_types"))]
#[doc(inline)]
pub use payment_method_details_card_wallet_apple_pay::*;
#[cfg(any(feature = "__charge_types", feature = "__setup_attempt_types"))]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_google_pay;
#[cfg(any(feature = "__charge_types", feature = "__setup_attempt_types"))]
#[doc(inline)]
pub use payment_method_details_card_wallet_google_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_link;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet_link::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_masterpass;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet_masterpass::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_samsung_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet_samsung_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_card_wallet_visa_checkout;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_card_wallet_visa_checkout::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_cashapp;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_cashapp::*;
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
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_eps;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_eps::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_fpx::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_giropay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_giropay::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_grabpay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_ideal;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_ideal::*;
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
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_kakao_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_kakao_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_klarna;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_klarna::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_konbini;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_konbini::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_kr_card::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_link;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_link::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_link_funding_source;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_link_funding_source::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_link_funding_source_card;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_link_funding_source_card::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_mb_way;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_mb_way::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_mobilepay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_mobilepay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_multibanco;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_multibanco::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_naver_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_naver_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_nz_bank_account;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_nz_bank_account::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_oxxo;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_oxxo::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_p24;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_p24::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_passthrough_card;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_passthrough_card::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_pay_by_bank;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_pay_by_bank::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_payco;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_payco::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_paynow;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_paynow::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_paypal::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_paypay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_paypay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_payto;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_payto::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_pix;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_pix::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_promptpay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_promptpay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_revolut_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_revolut_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_samsung_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_samsung_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_satispay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_satispay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_scalapay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_scalapay::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_sepa_credit_transfer::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_sepa_debit;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_sepa_debit::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_sequra;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_sequra::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_sofort;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_sofort::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_stripe_account::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_sunbit;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_sunbit::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_swish;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_swish::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_twint;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_twint::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_upi;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_upi::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_us_bank_account;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_us_bank_account::*;
#[cfg(any(
    feature = "__charge_types",
    feature = "__payment_attempt_record_types",
    feature = "__payment_record_types"
))]
pub use stripe_shared::payment_method_details_wechat::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_wechat_pay;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_wechat_pay::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod payment_method_details_zip;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use payment_method_details_zip::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_affirm;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_affirm::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_afterpay_clearpay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_afterpay_clearpay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_alipay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_alipay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_alma;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_alma::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_amazon_pay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_amazon_pay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_bancontact;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_bancontact::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_billie;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_billie::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_bizum;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_bizum::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_boleto;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_boleto::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_card_installments;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_card_installments::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_card_mandate_options;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_card_mandate_options::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_card_present;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_card_present::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_card_present_routing;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_card_present_routing::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_cashapp;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_cashapp::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_crypto;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_crypto::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_customer_balance;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_customer_balance::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_customer_balance_bank_transfer;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_customer_balance_bank_transfer::*;
#[cfg(any(feature = "__checkout_session_types", feature = "__payment_intent_types"))]
pub use stripe_shared::payment_method_options_customer_balance_eu_bank_account::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_fpx;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_fpx::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_giropay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_giropay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_grabpay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_grabpay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_ideal;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_ideal::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_interac_present;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_interac_present::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_klarna;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_klarna::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_konbini;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_konbini::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_kr_card;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_kr_card::*;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_intent_types",
    feature = "__setup_intent_types"
))]
pub use stripe_shared::payment_method_options_mandate_options_pix::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_mandate_options_upi;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use payment_method_options_mandate_options_upi::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_mb_way;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_mb_way::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_multibanco;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_multibanco::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_oxxo;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_oxxo::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_p24;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_p24::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_pay_by_bank;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_pay_by_bank::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_paynow;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_paynow::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_paypal;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_paypal::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_paypay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_paypay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_pix;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_pix::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_promptpay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_promptpay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_revolut_pay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_revolut_pay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_satispay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_satispay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_scalapay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_scalapay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_sequra;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_sequra::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_sofort;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_sofort::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_sunbit;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_sunbit::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_twint;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_twint::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_upi;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_upi::*;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(hidden)]
pub mod payment_method_options_us_bank_account_mandate_options;
#[cfg(any(feature = "__payment_intent_types", feature = "__setup_intent_types"))]
#[doc(inline)]
pub use payment_method_options_us_bank_account_mandate_options::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_wechat_pay;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_wechat_pay::*;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod payment_method_options_zip;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use payment_method_options_zip::*;
#[cfg(any(
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::payment_source::*;
pub mod payment_source;
pub use stripe_shared::PaymentSourceId;
#[cfg(any(
    feature = "__payout_types",
    feature = "__treasury_received_credit_types",
    feature = "__treasury_transaction_entry_types",
    feature = "__treasury_transaction_types"
))]
pub use stripe_shared::payout::*;
pub mod payout;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
pub use refund::types::*;
pub use stripe_shared::PayoutId;
#[cfg(any(
    feature = "__payout_types",
    feature = "__treasury_received_credit_types",
    feature = "__treasury_transaction_entry_types",
    feature = "__treasury_transaction_types"
))]
pub use stripe_shared::payouts_trace_id::*;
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
pub mod refund;
pub use stripe_shared::RefundId;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_afterpay_clearpay;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_afterpay_clearpay::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_bizum;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_bizum::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_blik;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_blik::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_br_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_br_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_card;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_card::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_crypto;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_crypto::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_eu_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_eu_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_gb_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_gb_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_jp_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_jp_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_klarna;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_klarna::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_mb_way;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_mb_way::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_multibanco;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_multibanco::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_mx_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_mx_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_p24;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_p24::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_paypal;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_paypal::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_swish;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_swish::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_th_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_th_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_upi;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_upi::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_destination_details_us_bank_transfer;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_destination_details_us_bank_transfer::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_next_action;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_next_action::*;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(hidden)]
pub mod refund_next_action_display_details;
#[cfg(any(feature = "__charge_types", feature = "__refund_types"))]
#[doc(inline)]
pub use refund_next_action_display_details::*;
#[cfg(feature = "__balance_transaction_types")]
#[doc(hidden)]
pub mod reserve_transaction;
#[cfg(feature = "__balance_transaction_types")]
#[doc(inline)]
pub use reserve_transaction::*;
pub use stripe_shared::ReserveTransactionId;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod revolut_pay_underlying_payment_method_funding_details;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use revolut_pay_underlying_payment_method_funding_details::*;
#[cfg(feature = "__setup_attempt_types")]
pub use setup_attempt::types::*;
pub mod setup_attempt;
pub use stripe_shared::SetupAttemptId;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_acss_debit;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_acss_debit::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_amazon_pay;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_amazon_pay::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_au_becs_debit;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_au_becs_debit::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_bacs_debit;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_bacs_debit::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_bancontact;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_bancontact::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_blik;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_blik::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_boleto;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_boleto::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_card;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_card::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_card_checks;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_card_checks::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_card_present;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_card_present::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_card_wallet;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_card_wallet::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_cashapp;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_cashapp::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_ideal;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_ideal::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_kakao_pay;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_kakao_pay::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_klarna;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_klarna::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_kr_card;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_kr_card::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_link;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_link::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_naver_pay;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_naver_pay::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_nz_bank_account;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_nz_bank_account::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_paypal;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_paypal::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_payto;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_payto::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_pix;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_pix::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_revolut_pay;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_revolut_pay::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_sepa_debit;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_sepa_debit::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_sofort;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_sofort::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_twint;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_twint::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_upi;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_upi::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod setup_attempt_payment_method_details_us_bank_account;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use setup_attempt_payment_method_details_us_bank_account::*;
#[cfg(feature = "__setup_intent_types")]
pub use setup_intent::types::*;
pub mod setup_intent;
pub use stripe_shared::SetupIntentId;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_next_action;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_next_action::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_next_action_pix_display_qr_code;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_next_action_pix_display_qr_code::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_next_action_redirect_to_url;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_next_action_redirect_to_url::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_next_action_verify_with_microdeposits;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_next_action_verify_with_microdeposits::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_acss_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_acss_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_amazon_pay;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_amazon_pay::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_bacs_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_bacs_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_bizum;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_bizum::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_blik;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_blik::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_card;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_card::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_card_mandate_options;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_card_mandate_options::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_card_present;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_card_present::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_klarna;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_klarna::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_link;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_link::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_mandate_options_acss_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_mandate_options_acss_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_mandate_options_bacs_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_mandate_options_bacs_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_mandate_options_blik;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_mandate_options_blik::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_mandate_options_payto;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_mandate_options_payto::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_mandate_options_sepa_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_mandate_options_sepa_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_paypal;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_paypal::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_payto;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_payto::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_pix;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_pix::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_sepa_debit;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_sepa_debit::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_upi;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_upi::*;
#[cfg(feature = "__setup_intent_types")]
#[doc(hidden)]
pub mod setup_intent_payment_method_options_us_bank_account;
#[cfg(feature = "__setup_intent_types")]
#[doc(inline)]
pub use setup_intent_payment_method_options_us_bank_account::*;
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
    feature = "__customer_types",
    feature = "__payment_intent_types",
    feature = "__setup_intent_types",
    feature = "__subscription_types"
))]
pub use stripe_shared::smor_resource_managed_payments::*;
#[cfg(feature = "__balance_transaction_types")]
#[doc(hidden)]
pub mod tax_deducted_at_source;
pub use stripe_shared::TaxDeductedAtSourceId;
#[cfg(feature = "__balance_transaction_types")]
#[doc(inline)]
pub use tax_deducted_at_source::*;
#[cfg(feature = "__setup_attempt_types")]
#[doc(hidden)]
pub mod three_d_secure_details;
#[cfg(feature = "__setup_attempt_types")]
#[doc(inline)]
pub use three_d_secure_details::*;
#[cfg(feature = "__charge_types")]
#[doc(hidden)]
pub mod three_d_secure_details_charge;
#[cfg(any(feature = "__financial_connections_session_types", feature = "__token_types"))]
pub use stripe_shared::token::*;
#[cfg(feature = "__charge_types")]
#[doc(inline)]
pub use three_d_secure_details_charge::*;
pub mod token;
pub use stripe_shared::TokenId;
#[cfg(feature = "__payment_intent_types")]
#[doc(hidden)]
pub mod transfer_data;
#[cfg(feature = "__payment_intent_types")]
#[doc(inline)]
pub use transfer_data::*;
