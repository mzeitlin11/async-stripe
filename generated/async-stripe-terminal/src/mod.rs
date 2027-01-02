#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Terminal` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_terminal;

miniserde::make_place!(Place);
#[cfg(feature = "__terminal_location_types")]
#[doc(hidden)]
pub mod address_api_resource_terminal;
#[cfg(feature = "__terminal_location_types")]
#[doc(inline)]
pub use address_api_resource_terminal::*;
pub use stripe_shared::api_errors::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod deleted_terminal_configuration;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use deleted_terminal_configuration::*;
#[cfg(feature = "__terminal_location_types")]
#[doc(hidden)]
pub mod deleted_terminal_location;
#[cfg(feature = "__terminal_location_types")]
#[doc(inline)]
pub use deleted_terminal_location::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod deleted_terminal_reader;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use deleted_terminal_reader::*;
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
#[cfg(feature = "__terminal_configuration_types")]
pub use terminal_configuration::types::*;
pub mod terminal_configuration;
pub use stripe_shared::TerminalConfigurationId;
#[cfg(feature = "__terminal_connection_token_types")]
pub use terminal_connection_token::types::*;
pub mod terminal_connection_token;
#[cfg(feature = "__terminal_location_types")]
pub use terminal_location::types::*;
pub mod terminal_location;
pub use stripe_shared::TerminalLocationId;
#[cfg(feature = "__terminal_onboarding_link_types")]
pub use terminal_onboarding_link::types::*;
pub mod terminal_onboarding_link;
#[cfg(feature = "__terminal_reader_types")]
pub use terminal_reader::types::*;
pub mod terminal_reader;
pub use stripe_shared::TerminalReaderId;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_cellular_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_cellular_config::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_currency_specific_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_currency_specific_config::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_device_type_specific_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_device_type_specific_config::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_enterprise_peap_wifi;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_enterprise_peap_wifi::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_enterprise_tls_wifi;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_enterprise_tls_wifi::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_offline_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_offline_config::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_personal_psk_wifi;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_personal_psk_wifi::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_reader_security_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_reader_security_config::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_reboot_window;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_reboot_window::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_tipping;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_tipping::*;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_wifi_config;
#[cfg(feature = "__terminal_configuration_types")]
#[doc(inline)]
pub use terminal_configuration_configuration_resource_wifi_config::*;
#[cfg(feature = "__terminal_onboarding_link_types")]
#[doc(hidden)]
pub mod terminal_onboarding_link_apple_terms_and_conditions;
#[cfg(feature = "__terminal_onboarding_link_types")]
#[doc(inline)]
pub use terminal_onboarding_link_apple_terms_and_conditions::*;
#[cfg(feature = "__terminal_onboarding_link_types")]
#[doc(hidden)]
pub mod terminal_onboarding_link_link_options;
#[cfg(feature = "__terminal_onboarding_link_types")]
#[doc(inline)]
pub use terminal_onboarding_link_link_options::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_cart;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_cart::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_choice;
pub use stripe_shared::TerminalReaderReaderResourceChoiceId;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_choice::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_inputs_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_inputs_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_payment_method_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_payment_method_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_confirm_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_confirm_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_confirm_payment_intent_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_confirm_payment_intent_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_custom_text;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_custom_text::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_email;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_email::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_file_metadata;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_file_metadata::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_input;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_input::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_line_item;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_line_item::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_numeric;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_numeric::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_phone;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_phone::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_print_content;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_print_content::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_process_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_payment_intent_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_process_payment_intent_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_setup_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_process_setup_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_setup_intent_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_process_setup_intent_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_reader_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_reader_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_refund_payment_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_refund_payment_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_refund_payment_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_refund_payment_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_selection;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_selection::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_set_reader_display_action;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_set_reader_display_action::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_signature;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_signature::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_text;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_text::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_tipping_config;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_tipping_config::*;
#[cfg(feature = "__terminal_reader_types")]
#[doc(hidden)]
pub mod terminal_reader_reader_resource_toggle;
#[cfg(feature = "__terminal_reader_types")]
#[doc(inline)]
pub use terminal_reader_reader_resource_toggle::*;
