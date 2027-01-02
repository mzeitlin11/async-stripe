#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Billing` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_billing;

miniserde::make_place!(Place);
pub use stripe_shared::ApplicationId;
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
pub use stripe_shared::api_errors::*;
#[cfg(feature = "__application_types")]
pub use stripe_shared::application::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod automatic_tax;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use automatic_tax::*;
#[cfg(any(feature = "__billing_alert_triggered_types", feature = "__billing_alert_types"))]
pub use billing_alert::types::*;
pub mod billing_alert;
pub use stripe_shared::BillingAlertId;
#[cfg(feature = "__billing_alert_triggered_types")]
#[doc(hidden)]
pub mod billing_alert_triggered;
#[cfg(feature = "__billing_alert_triggered_types")]
#[doc(inline)]
pub use billing_alert_triggered::*;
#[cfg(feature = "__billing_credit_balance_summary_types")]
pub use billing_credit_balance_summary::types::*;
pub mod billing_credit_balance_summary;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
pub use billing_credit_balance_transaction::types::*;
pub mod billing_credit_balance_transaction;
#[cfg(feature = "__billing_credit_grant_types")]
pub use billing_credit_grant::types::*;
pub use stripe_shared::BillingCreditBalanceTransactionId;
pub mod billing_credit_grant;
#[cfg(feature = "__billing_feedback_option_types")]
pub use billing_feedback_option::types::*;
pub use stripe_shared::BillingCreditGrantId;
pub mod billing_feedback_option;
#[cfg(feature = "__billing_meter_types")]
pub use billing_meter::types::*;
pub use stripe_shared::BillingFeedbackOptionId;
pub mod billing_meter;
#[cfg(feature = "__billing_meter_event_types")]
pub use billing_meter_event::types::*;
pub use stripe_shared::BillingMeterId;
pub mod billing_meter_event;
#[cfg(feature = "__billing_meter_event_adjustment_types")]
pub use billing_meter_event_adjustment::types::*;
pub mod billing_meter_event_adjustment;
#[cfg(feature = "__billing_meter_event_summary_types")]
pub use billing_meter_event_summary::types::*;
pub mod billing_meter_event_summary;
pub use stripe_shared::BillingMeterEventSummaryId;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod billing_bill_resource_invoice_item_parents_invoice_item_parent;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use billing_bill_resource_invoice_item_parents_invoice_item_parent::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod billing_bill_resource_invoice_item_parents_invoice_item_subscription_parent;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use billing_bill_resource_invoice_item_parents_invoice_item_subscription_parent::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_lines_common_credited_items;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_lines_common_credited_items::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_lines_common_proration_details;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_lines_common_proration_details::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_lines_parents_invoice_line_item_invoice_item_parent;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_lines_parents_invoice_line_item_invoice_item_parent::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_lines_parents_invoice_line_item_parent;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_lines_parents_invoice_line_item_parent::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_lines_parents_invoice_line_item_subscription_item_parent;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_lines_parents_invoice_line_item_subscription_item_parent::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_parents_invoice_parent;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use billing_bill_resource_invoicing_parents_invoice_parent::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_parents_invoice_quote_parent;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use billing_bill_resource_invoicing_parents_invoice_quote_parent::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_parents_invoice_subscription_parent;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use billing_bill_resource_invoicing_parents_invoice_subscription_parent::*;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_pricing_pricing;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_pricing_pricing::*;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_pricing_pricing_price_details;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_pricing_pricing_price_details::*;
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_taxes_tax;
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_taxes_tax::*;
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod billing_bill_resource_invoicing_taxes_tax_rate_details;
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use billing_bill_resource_invoicing_taxes_tax_rate_details::*;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(hidden)]
pub mod billing_clocks_resource_status_details_advancing_status_details;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(inline)]
pub use billing_clocks_resource_status_details_advancing_status_details::*;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(hidden)]
pub mod billing_clocks_resource_status_details_status_details;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(inline)]
pub use billing_clocks_resource_status_details_status_details::*;
#[cfg(any(
    feature = "__billing_credit_balance_summary_types",
    feature = "__billing_credit_balance_transaction_types",
    feature = "__billing_credit_grant_types"
))]
#[doc(hidden)]
pub mod billing_credit_grants_resource_amount;
#[cfg(any(
    feature = "__billing_credit_balance_summary_types",
    feature = "__billing_credit_balance_transaction_types",
    feature = "__billing_credit_grant_types"
))]
#[doc(inline)]
pub use billing_credit_grants_resource_amount::*;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_applicability_config;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_applicability_config::*;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_applicable_price;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_applicable_price::*;
pub use stripe_shared::BillingCreditGrantsResourceApplicablePriceId;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_balance_credit;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_balance_credit::*;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_balance_credits_application_invoice_voided;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_balance_credits_application_invoice_voided::*;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_balance_credits_applied;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_balance_credits_applied::*;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_balance_debit;
#[cfg(feature = "__billing_credit_balance_transaction_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_balance_debit::*;
#[cfg(any(
    feature = "__billing_credit_balance_summary_types",
    feature = "__billing_credit_balance_transaction_types",
    feature = "__billing_credit_grant_types"
))]
#[doc(hidden)]
pub mod billing_credit_grants_resource_monetary_amount;
#[cfg(any(
    feature = "__billing_credit_balance_summary_types",
    feature = "__billing_credit_balance_transaction_types",
    feature = "__billing_credit_grant_types"
))]
#[doc(inline)]
pub use billing_credit_grants_resource_monetary_amount::*;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(hidden)]
pub mod billing_credit_grants_resource_scope;
#[cfg(feature = "__billing_credit_grant_types")]
#[doc(inline)]
pub use billing_credit_grants_resource_scope::*;
#[cfg(feature = "__billing_meter_types")]
#[doc(hidden)]
pub mod billing_meter_resource_aggregation_settings;
#[cfg(feature = "__billing_meter_types")]
#[doc(inline)]
pub use billing_meter_resource_aggregation_settings::*;
#[cfg(feature = "__billing_meter_event_adjustment_types")]
#[doc(hidden)]
pub mod billing_meter_resource_billing_meter_event_adjustment_cancel;
#[cfg(feature = "__billing_meter_event_adjustment_types")]
#[doc(inline)]
pub use billing_meter_resource_billing_meter_event_adjustment_cancel::*;
#[cfg(feature = "__billing_meter_types")]
#[doc(hidden)]
pub mod billing_meter_resource_billing_meter_status_transitions;
#[cfg(feature = "__billing_meter_types")]
#[doc(inline)]
pub use billing_meter_resource_billing_meter_status_transitions::*;
#[cfg(feature = "__billing_meter_types")]
#[doc(hidden)]
pub mod billing_meter_resource_billing_meter_value;
#[cfg(feature = "__billing_meter_types")]
#[doc(inline)]
pub use billing_meter_resource_billing_meter_value::*;
#[cfg(feature = "__billing_meter_types")]
#[doc(hidden)]
pub mod billing_meter_resource_customer_mapping_settings;
#[cfg(feature = "__billing_meter_types")]
#[doc(inline)]
pub use billing_meter_resource_customer_mapping_settings::*;
#[cfg(feature = "__billing_portal_configuration_types")]
pub use billing_portal_configuration::types::*;
pub mod billing_portal_configuration;
#[cfg(feature = "__billing_portal_session_types")]
pub use billing_portal_session::types::*;
pub use stripe_shared::BillingPortalConfigurationId;
pub mod billing_portal_session;
pub use stripe_shared::BillingPortalSessionId;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod cancellation_details;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use cancellation_details::*;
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
#[cfg(feature = "__billing_credit_balance_summary_types")]
#[doc(hidden)]
pub mod credit_balance;
#[cfg(feature = "__billing_credit_balance_summary_types")]
#[doc(inline)]
pub use credit_balance::*;
#[cfg(feature = "__credit_note_types")]
pub use credit_note::types::*;
pub mod credit_note;
#[cfg(any(feature = "__credit_note_line_item_types", feature = "__credit_note_types"))]
pub use credit_note_line_item::types::*;
pub use stripe_shared::CreditNoteId;
pub mod credit_note_line_item;
pub use stripe_shared::CreditNoteLineItemId;
#[cfg(feature = "__credit_note_types")]
#[doc(hidden)]
pub mod credit_note_refund;
#[cfg(feature = "__credit_note_types")]
#[doc(inline)]
pub use credit_note_refund::*;
#[cfg(feature = "__credit_note_types")]
#[doc(hidden)]
pub mod credit_notes_payment_record_refund;
#[cfg(feature = "__credit_note_types")]
#[doc(inline)]
pub use credit_notes_payment_record_refund::*;
#[cfg(any(feature = "__credit_note_line_item_types", feature = "__credit_note_types"))]
#[doc(hidden)]
pub mod credit_notes_pretax_credit_amount;
#[cfg(any(feature = "__credit_note_line_item_types", feature = "__credit_note_types"))]
#[doc(inline)]
pub use credit_notes_pretax_credit_amount::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod credited_items_invoice_line_items;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use credited_items_invoice_line_items::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
pub use stripe_shared::deleted_discount::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod deleted_invoice;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use deleted_invoice::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod deleted_invoiceitem;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use deleted_invoiceitem::*;
#[cfg(feature = "__plan_types")]
#[doc(hidden)]
pub mod deleted_plan;
#[cfg(feature = "__plan_types")]
#[doc(inline)]
pub use deleted_plan::*;
#[cfg(feature = "__subscription_item_types")]
#[doc(hidden)]
pub mod deleted_subscription_item;
#[cfg(feature = "__subscription_item_types")]
#[doc(inline)]
pub use deleted_subscription_item::*;
#[cfg(feature = "__tax_id_types")]
#[doc(hidden)]
pub mod deleted_tax_id;
#[cfg(feature = "__tax_id_types")]
#[doc(inline)]
pub use deleted_tax_id::*;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(hidden)]
pub mod deleted_test_helpers_test_clock;
#[cfg(feature = "__test_helpers_test_clock_types")]
#[doc(inline)]
pub use deleted_test_helpers_test_clock::*;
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
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod discounts_resource_discount_amount;
#[cfg(any(
    feature = "__credit_note_line_item_types",
    feature = "__credit_note_types",
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use discounts_resource_discount_amount::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod discounts_resource_stackable_discount_with_discount_end;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use discounts_resource_stackable_discount_with_discount_end::*;
#[cfg(feature = "__billing_feedback_option_types")]
#[doc(hidden)]
pub mod feedback_options_status_transitions;
#[cfg(feature = "__billing_feedback_option_types")]
#[doc(inline)]
pub use feedback_options_status_transitions::*;
#[cfg(feature = "__invoice_types")]
pub use invoice::types::*;
pub mod invoice;
pub use stripe_shared::InvoiceId;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_installments_card;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_installments_card::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod invoice_item_proration_credited_items;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use invoice_item_proration_credited_items::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_item_threshold_reason;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_item_threshold_reason::*;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(hidden)]
pub mod invoice_line_item_period;
#[cfg(any(
    feature = "__invoice_item_types",
    feature = "__invoice_line_item_types",
    feature = "__invoice_types"
))]
#[doc(inline)]
pub use invoice_line_item_period::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod invoice_mandate_options_card;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use invoice_mandate_options_card::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_mandate_options_payto;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_mandate_options_payto::*;
#[cfg(any(feature = "__invoice_payment_types", feature = "__invoice_types"))]
pub use invoice_payment::types::*;
pub mod invoice_payment;
pub use stripe_shared::InvoicePaymentId;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_acss_debit;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_acss_debit::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_acss_debit_mandate_options;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_acss_debit_mandate_options::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_bancontact;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_bancontact::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_billie;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_billie::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_billie_company_details;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_billie_company_details::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_billie_company_details_registered_address;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_billie_company_details_registered_address::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_blik;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_blik::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_card;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_card::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_customer_balance;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_customer_balance::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_customer_balance_bank_transfer;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_customer_balance_bank_transfer::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_customer_balance_bank_transfer_eu_bank_transfer;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_customer_balance_bank_transfer_eu_bank_transfer::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_konbini;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_konbini::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_mandate_options_upi;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_mandate_options_upi::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_payto;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_payto::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_pix;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_pix::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_sepa_debit;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_sepa_debit::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_payment_method_options_upi;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_payment_method_options_upi::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_us_bank_account;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_us_bank_account::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_us_bank_account_linked_account_options;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_us_bank_account_linked_account_options::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod invoice_payment_method_options_us_bank_account_linked_account_options_filters;
#[cfg(any(
    feature = "__customer_types",
    feature = "__invoice_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use invoice_payment_method_options_us_bank_account_linked_account_options_filters::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_rendering_pdf;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_rendering_pdf::*;
#[cfg(feature = "__invoice_rendering_template_types")]
pub use invoice_rendering_template::types::*;
pub mod invoice_rendering_template;
pub use stripe_shared::InvoiceRenderingTemplateId;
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
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod invoice_setting_quote_setting;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use invoice_setting_quote_setting::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod invoice_setting_subscription_schedule_phase_setting;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use invoice_setting_subscription_schedule_phase_setting::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod invoice_setting_subscription_schedule_setting;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use invoice_setting_subscription_schedule_setting::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoice_threshold_reason;
#[cfg(feature = "__invoice_item_types")]
pub use invoice_item::types::*;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoice_threshold_reason::*;
pub mod invoice_item;
pub use stripe_shared::InvoiceItemId;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_payment_method_options;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_payment_method_options::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_payment_settings;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_payment_settings::*;
#[cfg(any(feature = "__invoice_payment_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod invoices_payments_invoice_payment_associated_payment;
#[cfg(any(feature = "__invoice_payment_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use invoices_payments_invoice_payment_associated_payment::*;
#[cfg(any(feature = "__invoice_payment_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod invoices_payments_invoice_payment_status_transitions;
#[cfg(any(feature = "__invoice_payment_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use invoices_payments_invoice_payment_status_transitions::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_confirmation_secret;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_confirmation_secret::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_from_invoice;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_from_invoice::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_invoice_rendering;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_invoice_rendering::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_invoice_tax_id;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_invoice_tax_id::*;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod invoices_resource_pretax_credit_amount;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use invoices_resource_pretax_credit_amount::*;
#[cfg(any(feature = "__credit_note_types", feature = "__invoice_types"))]
#[doc(hidden)]
pub mod invoices_resource_shipping_cost;
#[cfg(any(feature = "__credit_note_types", feature = "__invoice_types"))]
#[doc(inline)]
pub use invoices_resource_shipping_cost::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_status_details;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_status_details::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_status_transitions;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_status_transitions::*;
#[cfg(feature = "__invoice_types")]
#[doc(hidden)]
pub mod invoices_resource_uncollectible_status_details;
#[cfg(feature = "__invoice_types")]
#[doc(inline)]
pub use invoices_resource_uncollectible_status_details::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod invoicing_rule;
#[cfg(any(feature = "__invoice_line_item_types", feature = "__invoice_types"))]
pub use invoice_line_item::types::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use invoicing_rule::*;
pub use stripe_shared::CheckoutSessionItemId;
#[cfg(any(
    feature = "__checkout_session_types",
    feature = "__payment_link_types",
    feature = "__quote_types"
))]
pub use stripe_shared::checkout_session_item::*;
pub mod invoice_line_item;
#[cfg(any(
    feature = "__customer_types",
    feature = "__plan_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use plan::types::*;
pub use stripe_shared::InvoiceLineItemId;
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
pub mod plan;
pub use stripe_shared::PlanId;
#[cfg(any(
    feature = "__customer_types",
    feature = "__plan_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod plan_tier;
#[cfg(any(
    feature = "__customer_types",
    feature = "__plan_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use plan_tier::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_after_expiration;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_after_expiration::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_after_expiration_customer_login;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_after_expiration_customer_login::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_business_profile;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_business_profile::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_customer_update;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_customer_update::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_features;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_features::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_after_completion_hosted_confirmation;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_after_completion_hosted_confirmation::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_after_completion_redirect;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_after_completion_redirect::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_coupon_offer;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_coupon_offer::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_after_completion;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_after_completion::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_customer_update;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_customer_update::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_subscription_cancel;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_subscription_cancel::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_subscription_pause;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_subscription_pause::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_subscription_update;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_subscription_update::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_flow_subscription_update_confirm;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_flow_subscription_update_confirm::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_retention;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_retention::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_subscription_update_confirm_discount;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_subscription_update_confirm_discount::*;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(hidden)]
pub mod portal_flows_subscription_update_confirm_item;
#[cfg(feature = "__billing_portal_session_types")]
#[doc(inline)]
pub use portal_flows_subscription_update_confirm_item::*;
pub use stripe_shared::PortalFlowsSubscriptionUpdateConfirmItemId;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_invoice_list;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_invoice_list::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_login_page;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_login_page::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_payment_method_update;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_payment_method_update::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_resource_schedule_update_at_period_end;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_resource_schedule_update_at_period_end::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_resource_schedule_update_at_period_end_condition;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_resource_schedule_update_at_period_end_condition::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_cancel;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_cancel::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_cancellation_reason;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_cancellation_reason::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_pause;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_pause::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_pause_duration;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_pause_duration::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_pause_interval_option;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_pause_interval_option::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_update;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_update::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_update_product;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_update_product::*;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(hidden)]
pub mod portal_subscription_update_product_adjustable_quantity;
#[cfg(feature = "__billing_portal_configuration_types")]
#[doc(inline)]
pub use portal_subscription_update_product_adjustable_quantity::*;
#[cfg(feature = "__invoice_item_types")]
#[doc(hidden)]
pub mod proration_details;
#[cfg(feature = "__invoice_item_types")]
#[doc(inline)]
pub use proration_details::*;
#[cfg(feature = "__quote_types")]
pub use quote::types::*;
pub mod quote;
pub use stripe_shared::QuoteId;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_automatic_tax;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_automatic_tax::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_computed;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_computed::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_from_quote;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_from_quote::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_recurring;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_recurring::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_status_transitions;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_status_transitions::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_subscription_data_billing_mode;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_subscription_data_billing_mode::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_subscription_data_subscription_data;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_subscription_data_subscription_data::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_total_details;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_total_details::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_total_details_resource_breakdown;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_total_details_resource_breakdown::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_transfer_data;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_transfer_data::*;
#[cfg(feature = "__quote_types")]
#[doc(hidden)]
pub mod quotes_resource_upfront;
#[cfg(feature = "__quote_types")]
#[doc(inline)]
pub use quotes_resource_upfront::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod schedules_phase_automatic_tax;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use schedules_phase_automatic_tax::*;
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
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod stackable_discount_with_discount_settings;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use stackable_discount_with_discount_settings::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod stackable_discount_with_discount_settings_and_discount_end;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use stackable_discount_with_discount_settings_and_discount_end::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
pub use subscription::types::*;
pub mod subscription;
pub use stripe_shared::SubscriptionId;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_automatic_tax;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_automatic_tax::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscription_billing_thresholds;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscription_billing_thresholds::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
pub use subscription_item::types::*;
pub mod subscription_item;
pub use stripe_shared::SubscriptionItemId;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_item_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscription_item_billing_thresholds;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_item_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscription_item_billing_thresholds::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_billie;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_billie::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_billie_company_details;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_billie_company_details::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_billie_company_details_registered_address;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_billie_company_details_registered_address::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_blik;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_blik::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_card;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_card::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_mandate_options_blik;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_mandate_options_blik::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_mandate_options_pix;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_mandate_options_pix::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_pix;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_pix::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_sepa_debit;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_sepa_debit::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_payment_method_options_upi;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_payment_method_options_upi::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscription_pending_invoice_item_interval;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscription_pending_invoice_item_interval::*;
#[cfg(feature = "__subscription_schedule_types")]
pub use subscription_schedule::types::*;
pub mod subscription_schedule;
pub use stripe_shared::SubscriptionScheduleId;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedule_add_invoice_item;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedule_add_invoice_item::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedule_add_invoice_item_period;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedule_add_invoice_item_period::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedule_configuration_item;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedule_configuration_item::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedule_current_phase;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedule_current_phase::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedule_phase_configuration;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedule_phase_configuration::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_default_settings;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_default_settings::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_default_settings_automatic_tax;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_default_settings_automatic_tax::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_invoice_item_period_resource_period_end;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_invoice_item_period_resource_period_end::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_invoice_item_period_resource_period_start;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_invoice_item_period_resource_period_start::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_bill_for;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_bill_for::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_outstanding_usage_through;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_outstanding_usage_through::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_pause;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_pause::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_pause_settings;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_pause_settings::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_pause_status;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_pause_status::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_resume;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_resume::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_resume_settings;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_resume_settings::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_resume_status;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_resume_status::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_status_error;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_status_error::*;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(hidden)]
pub mod subscription_schedules_resource_pause_schedule_unused_time_from;
#[cfg(feature = "__subscription_schedule_types")]
#[doc(inline)]
pub use subscription_schedules_resource_pause_schedule_unused_time_from::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscription_transfer_data;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscription_transfer_data::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_cycle_anchor_config;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_billing_cycle_anchor_config::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_mode;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscriptions_resource_billing_mode::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__quote_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_mode_flexible;
#[cfg(any(
    feature = "__customer_types",
    feature = "__quote_types",
    feature = "__subscription_schedule_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscriptions_resource_billing_mode_flexible::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_schedules;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_billing_schedules::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_schedules_applies_to;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_billing_schedules_applies_to::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_schedules_bill_until;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_billing_schedules_bill_until::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_billing_schedules_bill_until_duration;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_billing_schedules_bill_until_duration::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_pause_collection;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_pause_collection::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_paused_status_details_public;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_paused_status_details_public::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_paused_status_details_subscription;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_paused_status_details_subscription::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_payment_method_options;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_payment_method_options::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_payment_settings;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_payment_settings::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_pending_update;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_pending_update::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_status_details_public;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_status_details_public::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_subscription_invoice_settings;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_subscription_invoice_settings::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_subscription_presentment_details;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_subscription_presentment_details::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_trial_settings_end_behavior;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_trial_settings_end_behavior::*;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(hidden)]
pub mod subscriptions_resource_trial_settings_trial_settings;
#[cfg(any(feature = "__customer_types", feature = "__subscription_types"))]
#[doc(inline)]
pub use subscriptions_resource_trial_settings_trial_settings::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod subscriptions_trials_resource_current_trial;
#[cfg(any(
    feature = "__customer_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use subscriptions_trials_resource_current_trial::*;
#[cfg(any(feature = "__customer_types", feature = "__tax_id_types"))]
#[doc(hidden)]
pub mod tax_i_ds_owner;
#[cfg(any(feature = "__customer_types", feature = "__tax_id_types"))]
#[doc(inline)]
pub use tax_i_ds_owner::*;
#[cfg(any(feature = "__customer_types", feature = "__tax_id_types"))]
pub use tax_id::types::*;
pub mod tax_id;
pub use stripe_shared::TaxIdId;
#[cfg(any(feature = "__customer_types", feature = "__tax_id_types"))]
#[doc(hidden)]
pub mod tax_id_verification;
#[cfg(any(feature = "__customer_types", feature = "__tax_id_types"))]
#[doc(inline)]
pub use tax_id_verification::*;
#[cfg(feature = "__test_helpers_test_clock_types")]
pub use test_helpers_test_clock::types::*;
pub mod test_helpers_test_clock;
pub use stripe_shared::TestHelpersTestClockId;
#[cfg(any(feature = "__billing_alert_triggered_types", feature = "__billing_alert_types"))]
#[doc(hidden)]
pub mod thresholds_resource_usage_alert_filter;
#[cfg(any(feature = "__billing_alert_triggered_types", feature = "__billing_alert_types"))]
#[doc(inline)]
pub use thresholds_resource_usage_alert_filter::*;
#[cfg(any(feature = "__billing_alert_triggered_types", feature = "__billing_alert_types"))]
#[doc(hidden)]
pub mod thresholds_resource_usage_threshold_config;
#[cfg(any(feature = "__billing_alert_triggered_types", feature = "__billing_alert_types"))]
#[doc(inline)]
pub use thresholds_resource_usage_threshold_config::*;
#[cfg(any(
    feature = "__customer_types",
    feature = "__plan_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(hidden)]
pub mod transform_usage;
#[cfg(any(
    feature = "__customer_types",
    feature = "__plan_types",
    feature = "__subscription_item_types",
    feature = "__subscription_types"
))]
#[doc(inline)]
pub use transform_usage::*;
