#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Tax`, `Identity`, `Reporting`, `Sigma`, `Financial Connections`
//! and `Webhooks` sections of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_misc;

miniserde::make_place!(Place);
#[cfg(feature = "__apple_pay_domain_types")]
pub use apple_pay_domain::types::*;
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
pub mod apple_pay_domain;
pub use stripe_shared::ApplePayDomainId;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_account_number_details;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_account_number_details::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_account_status_details;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_account_status_details::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_account_status_details_api_resource_active_status_details;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_account_status_details_api_resource_active_status_details::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_accountholder;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_accountholder::*;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(hidden)]
pub mod bank_connections_resource_authorization_status_details;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(inline)]
pub use bank_connections_resource_authorization_status_details::*;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(hidden)]
pub mod bank_connections_resource_authorization_status_details_api_resource_active_status_details;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(inline)]
pub use bank_connections_resource_authorization_status_details_api_resource_active_status_details::*;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(hidden)]
pub mod bank_connections_resource_authorization_status_details_api_resource_inactive_status_details;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(inline)]
pub use bank_connections_resource_authorization_status_details_api_resource_inactive_status_details::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_balance;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_balance::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_balance_api_resource_cash_balance;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_balance_api_resource_cash_balance::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_balance_api_resource_credit_balance;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_balance_api_resource_credit_balance::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_balance_refresh;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_balance_refresh::*;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(hidden)]
pub mod bank_connections_resource_link_account_session_filters;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(inline)]
pub use bank_connections_resource_link_account_session_filters::*;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(hidden)]
pub mod bank_connections_resource_link_account_session_limits;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(inline)]
pub use bank_connections_resource_link_account_session_limits::*;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(hidden)]
pub mod bank_connections_resource_link_account_session_manual_entry;
#[cfg(feature = "__financial_connections_session_types")]
#[doc(inline)]
pub use bank_connections_resource_link_account_session_manual_entry::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_ownership_refresh;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_ownership_refresh::*;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(hidden)]
pub mod bank_connections_resource_transaction_refresh;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
#[doc(inline)]
pub use bank_connections_resource_transaction_refresh::*;
pub use stripe_shared::BankConnectionsResourceTransactionRefreshId;
#[cfg(feature = "__financial_connections_transaction_types")]
#[doc(hidden)]
pub mod bank_connections_resource_transaction_resource_status_transitions;
#[cfg(feature = "__financial_connections_transaction_types")]
#[doc(inline)]
pub use bank_connections_resource_transaction_resource_status_transitions::*;
#[cfg(feature = "__climate_order_types")]
pub use climate_order::types::*;
pub mod climate_order;
#[cfg(feature = "__climate_product_types")]
pub use climate_product::types::*;
pub use stripe_shared::ClimateOrderId;
pub mod climate_product;
#[cfg(any(
    feature = "__climate_order_types",
    feature = "__climate_product_types",
    feature = "__climate_supplier_types"
))]
pub use climate_supplier::types::*;
pub use stripe_shared::ClimateProductId;
pub mod climate_supplier;
pub use stripe_shared::ClimateSupplierId;
#[cfg(feature = "__climate_order_types")]
#[doc(hidden)]
pub mod climate_removals_beneficiary;
#[cfg(feature = "__climate_order_types")]
#[doc(inline)]
pub use climate_removals_beneficiary::*;
#[cfg(any(
    feature = "__climate_order_types",
    feature = "__climate_product_types",
    feature = "__climate_supplier_types"
))]
#[doc(hidden)]
pub mod climate_removals_location;
#[cfg(any(
    feature = "__climate_order_types",
    feature = "__climate_product_types",
    feature = "__climate_supplier_types"
))]
#[doc(inline)]
pub use climate_removals_location::*;
#[cfg(feature = "__climate_order_types")]
#[doc(hidden)]
pub mod climate_removals_order_deliveries;
#[cfg(feature = "__climate_order_types")]
#[doc(inline)]
pub use climate_removals_order_deliveries::*;
#[cfg(feature = "__climate_product_types")]
#[doc(hidden)]
pub mod climate_removals_products_price;
#[cfg(feature = "__climate_product_types")]
#[doc(inline)]
pub use climate_removals_products_price::*;
#[cfg(feature = "__apple_pay_domain_types")]
#[doc(hidden)]
pub mod deleted_apple_pay_domain;
#[cfg(feature = "__apple_pay_domain_types")]
#[doc(inline)]
pub use deleted_apple_pay_domain::*;
#[cfg(feature = "__webhook_endpoint_types")]
#[doc(hidden)]
pub mod deleted_webhook_endpoint;
#[cfg(feature = "__webhook_endpoint_types")]
#[doc(inline)]
pub use deleted_webhook_endpoint::*;
#[cfg(any(
    feature = "__entitlements_active_entitlement_summary_types",
    feature = "__entitlements_active_entitlement_types"
))]
pub use entitlements_active_entitlement::types::*;
pub mod entitlements_active_entitlement;
pub use stripe_shared::EntitlementsActiveEntitlementId;
#[cfg(feature = "__entitlements_active_entitlement_summary_types")]
#[doc(hidden)]
pub mod entitlements_active_entitlement_summary;
#[cfg(feature = "__entitlements_active_entitlement_summary_types")]
#[doc(inline)]
pub use entitlements_active_entitlement_summary::*;
#[cfg(any(feature = "__entitlements_feature_types", feature = "__product_feature_types"))]
pub use stripe_shared::entitlements_feature::*;
pub mod entitlements_feature;
#[cfg(feature = "__ephemeral_key_types")]
pub use ephemeral_key::types::*;
pub use stripe_shared::EntitlementsFeatureId;
pub mod ephemeral_key;
#[cfg(feature = "__exchange_rate_types")]
pub use exchange_rate::types::*;
pub use stripe_shared::EphemeralKeyId;
pub mod exchange_rate;
#[cfg(any(
    feature = "__financial_connections_account_types",
    feature = "__financial_connections_session_types"
))]
pub use financial_connections_account::types::*;
pub use stripe_shared::ExchangeRateId;
pub mod financial_connections_account;
pub use stripe_shared::FinancialConnectionsAccountId;
#[cfg(feature = "__financial_connections_account_types")]
#[doc(hidden)]
pub mod financial_connections_account_owner;
#[cfg(feature = "__financial_connections_account_types")]
#[doc(inline)]
pub use financial_connections_account_owner::*;
pub use stripe_shared::FinancialConnectionsAccountOwnerId;
#[cfg(feature = "__financial_connections_account_types")]
#[doc(hidden)]
pub mod financial_connections_account_ownership;
#[cfg(feature = "__financial_connections_account_types")]
#[doc(inline)]
pub use financial_connections_account_ownership::*;
pub use stripe_shared::FinancialConnectionsAccountOwnershipId;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(hidden)]
pub mod financial_connections_authorization;
#[cfg(feature = "__financial_connections_authorization_types")]
#[doc(inline)]
pub use financial_connections_authorization::*;
#[cfg(feature = "__financial_connections_session_types")]
pub use financial_connections_session::types::*;
pub use stripe_shared::FinancialConnectionsAuthorizationId;
pub mod financial_connections_session;
#[cfg(feature = "__financial_connections_transaction_types")]
pub use financial_connections_transaction::types::*;
pub use stripe_shared::FinancialConnectionsSessionId;
pub mod financial_connections_transaction;
pub use stripe_shared::FinancialConnectionsTransactionId;
#[cfg(feature = "__reporting_report_run_types")]
#[doc(hidden)]
pub mod financial_reporting_finance_report_run_run_parameters;
#[cfg(feature = "__reporting_report_run_types")]
#[doc(inline)]
pub use financial_reporting_finance_report_run_run_parameters::*;
#[cfg(feature = "__forwarding_request_types")]
#[doc(hidden)]
pub mod forwarded_request_context;
#[cfg(feature = "__forwarding_request_types")]
#[doc(inline)]
pub use forwarded_request_context::*;
#[cfg(feature = "__forwarding_request_types")]
#[doc(hidden)]
pub mod forwarded_request_details;
#[cfg(feature = "__forwarding_request_types")]
#[doc(inline)]
pub use forwarded_request_details::*;
#[cfg(feature = "__forwarding_request_types")]
#[doc(hidden)]
pub mod forwarded_request_header;
#[cfg(feature = "__forwarding_request_types")]
#[doc(inline)]
pub use forwarded_request_header::*;
#[cfg(feature = "__forwarding_request_types")]
#[doc(hidden)]
pub mod forwarded_response_details;
#[cfg(feature = "__forwarding_request_types")]
#[doc(inline)]
pub use forwarded_response_details::*;
#[cfg(feature = "__forwarding_request_types")]
pub use forwarding_request::types::*;
pub mod forwarding_request;
pub use stripe_shared::ForwardingRequestId;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_data_document_report_date_of_birth;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_data_document_report_date_of_birth::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_data_document_report_expiration_date;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_data_document_report_expiration_date::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_data_document_report_issued_date;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_data_document_report_issued_date::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_data_id_number_report_date;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_data_id_number_report_date::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_data_verified_outputs_date;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_data_verified_outputs_date::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_document_report;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_document_report::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_document_report_error;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_document_report_error::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_email_report;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_email_report::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_email_report_error;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_email_report_error::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_id_number_report;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_id_number_report::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_id_number_report_error;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_id_number_report_error::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_phone_report;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_phone_report::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_phone_report_error;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_phone_report_error::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_provided_details;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_provided_details::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_related_person;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_related_person::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_report_document_options;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_report_document_options::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_report_id_number_options;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_report_id_number_options::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_selfie_report;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_selfie_report::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_selfie_report_error;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_selfie_report_error::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_document_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_document_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_email_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_email_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_id_number_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_id_number_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_last_error;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_last_error::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_matching_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_matching_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_session_phone_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_session_phone_options::*;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(hidden)]
pub mod gelato_verification_report_options;
#[cfg(feature = "__identity_verification_report_types")]
#[doc(inline)]
pub use gelato_verification_report_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_verification_session_options;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_verification_session_options::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod gelato_verified_outputs;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use gelato_verified_outputs::*;
#[cfg(feature = "__identity_verification_report_types")]
pub use identity_verification_report::types::*;
pub mod identity_verification_report;
#[cfg(feature = "__identity_verification_session_types")]
pub use identity_verification_session::types::*;
pub use stripe_shared::IdentityVerificationReportId;
pub mod identity_verification_session;
#[cfg(feature = "__reporting_report_run_types")]
pub use reporting_report_run::types::*;
pub use stripe_shared::IdentityVerificationSessionId;
pub mod reporting_report_run;
#[cfg(feature = "__reporting_report_type_types")]
pub use reporting_report_type::types::*;
pub use stripe_shared::ReportingReportRunId;
pub mod reporting_report_type;
#[cfg(feature = "__scheduled_query_run_types")]
pub use scheduled_query_run::types::*;
pub use stripe_shared::ReportingReportTypeId;
pub mod scheduled_query_run;
pub use stripe_shared::ScheduledQueryRunId;
#[cfg(feature = "__scheduled_query_run_types")]
#[doc(hidden)]
pub mod sigma_scheduled_query_run_error;
#[cfg(feature = "__scheduled_query_run_types")]
#[doc(inline)]
pub use sigma_scheduled_query_run_error::*;
#[cfg(feature = "__tax_association_types")]
pub use tax_association::types::*;
pub mod tax_association;
pub use stripe_shared::TaxAssociationId;
#[cfg(feature = "__tax_calculation_types")]
pub use tax_calculation::types::*;
pub mod tax_calculation;
pub use stripe_shared::TaxCalculationId;
#[cfg(feature = "__tax_calculation_types")]
#[doc(hidden)]
pub mod tax_calculation_line_item;
pub use stripe_shared::TaxCalculationLineItemId;
#[cfg(feature = "__tax_calculation_types")]
#[doc(inline)]
pub use tax_calculation_line_item::*;
#[cfg(feature = "__tax_location_types")]
pub use tax_location::types::*;
pub mod tax_location;
pub use stripe_shared::TaxLocationId;
#[cfg(feature = "__tax_registration_types")]
pub use tax_registration::types::*;
pub mod tax_registration;
pub use stripe_shared::TaxRegistrationId;
#[cfg(feature = "__tax_settings_types")]
pub use tax_settings::types::*;
pub mod tax_settings;
#[cfg(feature = "__tax_transaction_types")]
pub use tax_transaction::types::*;
pub mod tax_transaction;
pub use stripe_shared::TaxTransactionId;
#[cfg(feature = "__tax_transaction_types")]
#[doc(hidden)]
pub mod tax_transaction_line_item;
pub use stripe_shared::TaxTransactionLineItemId;
#[cfg(feature = "__tax_transaction_types")]
#[doc(inline)]
pub use tax_transaction_line_item::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_ca_province_standard;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_ca_province_standard::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_canada;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_canada::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_default;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_default::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_default_inbound_goods;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_default_inbound_goods::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_default_standard;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_default_standard::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_eu_standard;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_eu_standard::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_europe;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_europe::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_igic;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_igic::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_simplified;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_simplified::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_spain;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_spain::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_thailand;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_thailand::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_united_states;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_united_states::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_admissions_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_admissions_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_attendance_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_attendance_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_entertainment_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_entertainment_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_gross_receipts_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_gross_receipts_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_hospitality_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_hospitality_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_local_amusement_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_local_amusement_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_local_lease_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_local_lease_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_luxury_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_luxury_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_mass_transit_parking_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_mass_transit_parking_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_parking_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_parking_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_resort_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_resort_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_state_sales_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_state_sales_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_state_sales_tax_election;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_state_sales_tax_election::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_tourism_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_tourism_tax::*;
#[cfg(feature = "__tax_registration_types")]
#[doc(hidden)]
pub mod tax_product_registrations_resource_country_options_us_utility_users_tax;
#[cfg(feature = "__tax_registration_types")]
#[doc(inline)]
pub use tax_product_registrations_resource_country_options_us_utility_users_tax::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_customer_details;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_customer_details::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_customer_details_resource_tax_id;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_customer_details_resource_tax_id::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_jurisdiction;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_jurisdiction::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_line_item_tax_breakdown;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_line_item_tax_breakdown::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_line_item_tax_rate_details;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_line_item_tax_rate_details::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_postal_address;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_postal_address::*;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(hidden)]
pub mod tax_product_resource_ship_from_details;
#[cfg(any(feature = "__tax_calculation_types", feature = "__tax_transaction_types"))]
#[doc(inline)]
pub use tax_product_resource_ship_from_details::*;
#[cfg(feature = "__tax_association_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_association_transaction_attempts;
#[cfg(feature = "__tax_association_types")]
#[doc(inline)]
pub use tax_product_resource_tax_association_transaction_attempts::*;
#[cfg(feature = "__tax_association_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_association_transaction_attempts_resource_committed;
#[cfg(feature = "__tax_association_types")]
#[doc(inline)]
pub use tax_product_resource_tax_association_transaction_attempts_resource_committed::*;
#[cfg(feature = "__tax_association_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_association_transaction_attempts_resource_errored;
#[cfg(feature = "__tax_association_types")]
#[doc(inline)]
pub use tax_product_resource_tax_association_transaction_attempts_resource_errored::*;
#[cfg(feature = "__tax_calculation_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_breakdown;
#[cfg(feature = "__tax_calculation_types")]
#[doc(inline)]
pub use tax_product_resource_tax_breakdown::*;
#[cfg(feature = "__tax_calculation_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_calculation_shipping_cost;
#[cfg(feature = "__tax_calculation_types")]
#[doc(inline)]
pub use tax_product_resource_tax_calculation_shipping_cost::*;
#[cfg(feature = "__tax_calculation_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_rate_details;
#[cfg(feature = "__tax_calculation_types")]
#[doc(inline)]
pub use tax_product_resource_tax_rate_details::*;
#[cfg(feature = "__tax_settings_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_settings_defaults;
#[cfg(feature = "__tax_settings_types")]
#[doc(inline)]
pub use tax_product_resource_tax_settings_defaults::*;
#[cfg(feature = "__tax_settings_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_settings_head_office;
#[cfg(feature = "__tax_settings_types")]
#[doc(inline)]
pub use tax_product_resource_tax_settings_head_office::*;
#[cfg(feature = "__tax_settings_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_settings_status_details;
#[cfg(feature = "__tax_settings_types")]
#[doc(inline)]
pub use tax_product_resource_tax_settings_status_details::*;
#[cfg(feature = "__tax_settings_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_settings_status_details_resource_active;
#[cfg(feature = "__tax_settings_types")]
#[doc(inline)]
pub use tax_product_resource_tax_settings_status_details_resource_active::*;
#[cfg(feature = "__tax_settings_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_settings_status_details_resource_pending;
#[cfg(feature = "__tax_settings_types")]
#[doc(inline)]
pub use tax_product_resource_tax_settings_status_details_resource_pending::*;
#[cfg(feature = "__tax_transaction_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_transaction_line_item_resource_reversal;
#[cfg(feature = "__tax_transaction_types")]
#[doc(inline)]
pub use tax_product_resource_tax_transaction_line_item_resource_reversal::*;
#[cfg(feature = "__tax_transaction_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_transaction_resource_reversal;
#[cfg(feature = "__tax_transaction_types")]
#[doc(inline)]
pub use tax_product_resource_tax_transaction_resource_reversal::*;
#[cfg(feature = "__tax_transaction_types")]
#[doc(hidden)]
pub mod tax_product_resource_tax_transaction_shipping_cost;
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
#[cfg(feature = "__tax_transaction_types")]
#[doc(inline)]
pub use tax_product_resource_tax_transaction_shipping_cost::*;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(hidden)]
pub mod verification_session_redaction;
#[cfg(feature = "__identity_verification_session_types")]
#[doc(inline)]
pub use verification_session_redaction::*;
#[cfg(feature = "__webhook_endpoint_types")]
pub use webhook_endpoint::types::*;
pub mod webhook_endpoint;
pub use stripe_shared::WebhookEndpointId;
