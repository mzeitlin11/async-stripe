#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Connect` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_connect;

miniserde::make_place!(Place);
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account::*;
pub mod account;
pub use stripe_shared::AccountId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_annual_revenue::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_bacs_debit_payments_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_branding_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_business_profile::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_capabilities::*;
#[cfg(any(feature = "__account_types", feature = "__capability_types"))]
#[doc(hidden)]
pub mod account_capability_future_requirements;
#[cfg(any(feature = "__account_types", feature = "__capability_types"))]
#[doc(inline)]
pub use account_capability_future_requirements::*;
#[cfg(any(feature = "__account_types", feature = "__capability_types"))]
#[doc(hidden)]
pub mod account_capability_requirements;
#[cfg(any(feature = "__account_types", feature = "__capability_types"))]
#[doc(inline)]
pub use account_capability_requirements::*;
#[cfg(feature = "__account_link_types")]
pub use account_link::types::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_card_issuing_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_card_payments_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_dashboard_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_decline_charge_on::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_future_requirements::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_group_membership::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_invoices_settings::*;
pub mod account_link;
#[cfg(feature = "__account_session_types")]
pub use account_session::types::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_monthly_estimated_revenue::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_payments_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_payout_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_paypay_payments_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_paypay_site_accessible_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_paypay_site_in_development_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_paypay_site_restricted_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_paypay_site_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_requirements::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__capability_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_requirements_alternative::*;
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
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_sepa_debit_payments_settings::*;
pub mod account_session;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_terms_of_service::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_tos_acceptance::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_treasury_settings::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_unification_account_controller::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_unification_account_controller_fees::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_unification_account_controller_losses::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::account_unification_account_controller_stripe_dashboard::*;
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
#[cfg(feature = "__apps_install_types")]
#[doc(hidden)]
pub mod app_service_resource_install_content_security_policy;
#[cfg(feature = "__apps_install_types")]
#[doc(inline)]
pub use app_service_resource_install_content_security_policy::*;
#[cfg(feature = "__application_fee_types")]
pub use application_fee::types::*;
pub use stripe_shared::ApplicationId;
#[cfg(feature = "__application_types")]
pub use stripe_shared::application::*;
pub mod application_fee;
#[cfg(feature = "__apps_install_types")]
pub use apps_install::types::*;
pub use stripe_shared::ApplicationFeeId;
pub mod apps_install;
#[cfg(feature = "__apps_secret_types")]
pub use apps_secret::types::*;
pub use stripe_shared::AppsInstallId;
pub mod apps_secret;
#[cfg(any(feature = "__account_types", feature = "__capability_types"))]
pub use capability::types::*;
pub use stripe_shared::AppsSecretId;
pub mod capability;
pub use stripe_shared::CapabilityId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::card_issuing_account_terms_of_service::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_account_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_account_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_account_features_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_account_features_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_account_session_create_components;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_account_session_create_components::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_base_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_base_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_base_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_base_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_base_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_base_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_disputes_list_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_disputes_list_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_disputes_list_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_disputes_list_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_financial_account_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_financial_account_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_financial_account_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_financial_account_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_financial_account_transactions_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_financial_account_transactions_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_financial_account_transactions_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_financial_account_transactions_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_instant_payouts_promotion_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_instant_payouts_promotion_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_instant_payouts_promotion_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_instant_payouts_promotion_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_issuing_card_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_issuing_card_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_issuing_card_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_issuing_card_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_issuing_cards_list_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_issuing_cards_list_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_issuing_cards_list_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_issuing_cards_list_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_notification_banner_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_notification_banner_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_notification_banner_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_notification_banner_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payment_disputes_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payment_disputes_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payment_disputes_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payment_disputes_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payment_method_settings_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payment_method_settings_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payment_method_settings_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payment_method_settings_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payments_config_claim;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payments_config_claim::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payments_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payments_features::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payouts_config;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payouts_config::*;
#[cfg(feature = "__account_session_types")]
#[doc(hidden)]
pub mod connect_embedded_payouts_features;
#[cfg(feature = "__account_session_types")]
#[doc(inline)]
pub use connect_embedded_payouts_features::*;
#[cfg(feature = "__country_spec_types")]
pub use country_spec::types::*;
pub mod country_spec;
pub use stripe_shared::CountrySpecId;
#[cfg(feature = "__country_spec_types")]
#[doc(hidden)]
pub mod country_spec_verification_field_details;
#[cfg(feature = "__country_spec_types")]
#[doc(inline)]
pub use country_spec_verification_field_details::*;
#[cfg(feature = "__country_spec_types")]
#[doc(hidden)]
pub mod country_spec_verification_fields;
#[cfg(feature = "__country_spec_types")]
#[doc(inline)]
pub use country_spec_verification_fields::*;
#[cfg(feature = "__account_types")]
#[doc(hidden)]
pub mod deleted_account;
#[cfg(feature = "__account_types")]
#[doc(inline)]
pub use deleted_account::*;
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
#[cfg(feature = "__person_types")]
#[doc(hidden)]
pub mod deleted_person;
#[cfg(feature = "__person_types")]
#[doc(inline)]
pub use deleted_person::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__external_account_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::external_account::*;
pub mod external_account;
#[cfg(any(feature = "__application_fee_refund_types", feature = "__application_fee_types"))]
pub use application_fee_refund::types::*;
pub use stripe_shared::ExternalAccountId;
pub mod application_fee_refund;
#[cfg(feature = "__login_link_types")]
pub use login_link::types::*;
pub use stripe_shared::ApplicationFeeRefundId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_company::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_company_verification::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_company_verification_document::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_directorship_declaration::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_dob::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types",
    feature = "__terminal_location_types"
))]
pub use stripe_shared::legal_entity_japan_address::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_person_verification::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_person_verification_document::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_registration_date::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_representative_declaration::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::legal_entity_ubo_declaration::*;
pub mod login_link;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person::*;
pub mod person;
pub use stripe_shared::PersonId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_additional_tos_acceptance::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_additional_tos_acceptances::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_ethnicity_details::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_future_requirements::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_race_details::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_relationship::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_requirements::*;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__person_types",
    feature = "__source_types"
))]
pub use stripe_shared::person_us_cfpb_data::*;
#[cfg(feature = "__application_fee_types")]
#[doc(hidden)]
pub mod platform_earning_fee_source;
#[cfg(feature = "__application_fee_types")]
#[doc(inline)]
pub use platform_earning_fee_source::*;
#[cfg(feature = "__apps_secret_types")]
#[doc(hidden)]
pub mod secret_service_resource_scope;
#[cfg(feature = "__apps_secret_types")]
#[doc(inline)]
pub use secret_service_resource_scope::*;
#[cfg(feature = "__topup_types")]
pub use topup::types::*;
pub mod topup;
pub use stripe_shared::TopupId;
#[cfg(feature = "__topup_types")]
#[doc(hidden)]
pub mod topup_resource_payment_method_options;
#[cfg(feature = "__topup_types")]
#[doc(inline)]
pub use topup_resource_payment_method_options::*;
#[cfg(feature = "__topup_types")]
#[doc(hidden)]
pub mod topup_resource_us_bank_account;
#[cfg(feature = "__topup_types")]
#[doc(inline)]
pub use topup_resource_us_bank_account::*;
#[cfg(feature = "__transfer_types")]
pub use transfer::types::*;
pub mod transfer;
pub use stripe_shared::TransferId;
#[cfg(any(feature = "__transfer_reversal_types", feature = "__transfer_types"))]
pub use transfer_reversal::types::*;
pub mod transfer_reversal;
pub use stripe_shared::TransferReversalId;
#[cfg(any(
    feature = "__account_types",
    feature = "__bank_account_types",
    feature = "__card_types",
    feature = "__payment_source_types",
    feature = "__source_types"
))]
pub use stripe_shared::transfer_schedule::*;
