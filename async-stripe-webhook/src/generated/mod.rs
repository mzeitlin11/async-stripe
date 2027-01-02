#[cfg(feature = "external_account")]
mod external_account;
#[cfg(feature = "external_account")]
pub use external_account::*;
#[cfg(feature = "payment_source")]
mod payment_source;
#[cfg(feature = "payment_source")]
pub use payment_source::*;
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(any(feature = "serialize", feature = "deserialize"), serde(untagged))]
#[non_exhaustive]
/// The event data for a webhook event. If a variant is missing, enable the feature of the
/// resource it contains.
pub enum EventObject {
    /// Occurs whenever a user authorizes an application. Sent to the related application only.
    ///
    /// Requires the `application` feature.
    #[cfg(feature = "application")]
    AccountApplicationAuthorized(Box<stripe_shared::Application>),
    /// Occurs whenever a user deauthorizes an application. Sent to the related application only.
    ///
    /// Requires the `application` feature.
    #[cfg(feature = "application")]
    AccountApplicationDeauthorized(Box<stripe_shared::Application>),
    /// Occurs whenever an external account is created.
    ///
    /// Requires the `external_account` feature.
    #[cfg(feature = "external_account")]
    AccountExternalAccountCreated(Box<AccountExternalAccountCreated>),
    /// Occurs whenever an external account is deleted.
    ///
    /// Requires the `external_account` feature.
    #[cfg(feature = "external_account")]
    AccountExternalAccountDeleted(Box<AccountExternalAccountDeleted>),
    /// Occurs whenever an external account is updated.
    ///
    /// Requires the `external_account` feature.
    #[cfg(feature = "external_account")]
    AccountExternalAccountUpdated(Box<AccountExternalAccountUpdated>),
    /// Occurs whenever an account status or property has changed.
    ///
    /// Requires the `account` feature.
    #[cfg(feature = "account")]
    AccountUpdated(Box<stripe_shared::Account>),
    /// Occurs whenever an application fee is created on a charge.
    ///
    /// Requires the `application_fee` feature.
    #[cfg(feature = "application_fee")]
    ApplicationFeeCreated(Box<stripe_connect::ApplicationFee>),
    /// Occurs whenever an application fee refund is updated.
    ///
    /// Requires the `application_fee_refund` feature.
    #[cfg(feature = "application_fee_refund")]
    ApplicationFeeRefundUpdated(Box<stripe_connect::ApplicationFeeRefund>),
    /// Occurs whenever an application fee is refunded, whether from refunding a charge or from [refunding the application fee directly](#fee_refunds).
    /// This includes partial refunds.
    ///
    /// Requires the `application_fee` feature.
    #[cfg(feature = "application_fee")]
    ApplicationFeeRefunded(Box<stripe_connect::ApplicationFee>),
    /// Occurs whenever a user installs a Stripe app.
    /// Sent to the app developer, embedding platform, and installing merchant.
    ///
    /// Requires the `apps_install` feature.
    #[cfg(feature = "apps_install")]
    AppsInstallCreated(Box<stripe_connect::AppsInstall>),
    /// Occurs whenever a user uninstalls a Stripe app.
    /// Sent to the app developer, embedding platform, and installing merchant.
    ///
    /// Requires the `apps_install` feature.
    #[cfg(feature = "apps_install")]
    AppsInstallDeleted(Box<stripe_connect::AppsInstall>),
    /// Occurs whenever a user updates a Stripe app.
    /// Sent to the app developer, embedding platform, and installing merchant.
    ///
    /// Requires the `apps_install` feature.
    #[cfg(feature = "apps_install")]
    AppsInstallUpdated(Box<stripe_connect::AppsInstall>),
    /// Occurs whenever your Stripe balance has been updated (e.g., when a charge is available to be paid out).
    /// By default, Stripe automatically transfers funds in your balance to your bank account on a daily basis.
    /// This event is not fired for negative transactions.
    ///
    /// Requires the `balance` feature.
    #[cfg(feature = "balance")]
    BalanceAvailable(Box<stripe_core::Balance>),
    /// Occurs whenever a balance settings status or property has changed.
    ///
    /// Requires the `balance_settings` feature.
    #[cfg(feature = "balance_settings")]
    BalanceSettingsUpdated(Box<stripe_core::BalanceSettings>),
    /// Occurs whenever your custom alert threshold is met.
    ///
    /// Requires the `billing_alert_triggered` feature.
    #[cfg(feature = "billing_alert_triggered")]
    BillingAlertTriggered(Box<stripe_billing::BillingAlertTriggered>),
    /// Occurs when a credit balance transaction is created
    ///
    /// Requires the `billing_credit_balance_transaction` feature.
    #[cfg(feature = "billing_credit_balance_transaction")]
    BillingCreditBalanceTransactionCreated(Box<stripe_billing::BillingCreditBalanceTransaction>),
    /// Occurs when a credit grant is created
    ///
    /// Requires the `billing_credit_grant` feature.
    #[cfg(feature = "billing_credit_grant")]
    BillingCreditGrantCreated(Box<stripe_billing::BillingCreditGrant>),
    /// Occurs when a credit grant is updated
    ///
    /// Requires the `billing_credit_grant` feature.
    #[cfg(feature = "billing_credit_grant")]
    BillingCreditGrantUpdated(Box<stripe_billing::BillingCreditGrant>),
    /// Occurs when a meter is created
    ///
    /// Requires the `billing_meter` feature.
    #[cfg(feature = "billing_meter")]
    BillingMeterCreated(Box<stripe_billing::BillingMeter>),
    /// Occurs when a meter is deactivated
    ///
    /// Requires the `billing_meter` feature.
    #[cfg(feature = "billing_meter")]
    BillingMeterDeactivated(Box<stripe_billing::BillingMeter>),
    /// Occurs when a meter is reactivated
    ///
    /// Requires the `billing_meter` feature.
    #[cfg(feature = "billing_meter")]
    BillingMeterReactivated(Box<stripe_billing::BillingMeter>),
    /// Occurs when a meter is updated
    ///
    /// Requires the `billing_meter` feature.
    #[cfg(feature = "billing_meter")]
    BillingMeterUpdated(Box<stripe_billing::BillingMeter>),
    /// Occurs whenever a portal configuration is created.
    ///
    /// Requires the `billing_portal_configuration` feature.
    #[cfg(feature = "billing_portal_configuration")]
    BillingPortalConfigurationCreated(Box<stripe_billing::BillingPortalConfiguration>),
    /// Occurs whenever a portal configuration is updated.
    ///
    /// Requires the `billing_portal_configuration` feature.
    #[cfg(feature = "billing_portal_configuration")]
    BillingPortalConfigurationUpdated(Box<stripe_billing::BillingPortalConfiguration>),
    /// Occurs whenever a portal session is created.
    ///
    /// Requires the `billing_portal_session` feature.
    #[cfg(feature = "billing_portal_session")]
    BillingPortalSessionCreated(Box<stripe_billing::BillingPortalSession>),
    /// Occurs whenever a capability has new requirements or a new status.
    ///
    /// Requires the `capability` feature.
    #[cfg(feature = "capability")]
    CapabilityUpdated(Box<stripe_connect::Capability>),
    /// Occurs whenever there is a positive remaining cash balance after Stripe automatically reconciles new funds into the cash balance.
    /// If you enabled manual reconciliation, this webhook will fire whenever there are new funds into the cash balance.
    ///
    /// Requires the `cash_balance` feature.
    #[cfg(feature = "cash_balance")]
    CashBalanceFundsAvailable(Box<stripe_core::CashBalance>),
    /// Occurs whenever a previously uncaptured charge is captured.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeCaptured(Box<stripe_core::Charge>),
    /// Occurs when a dispute is closed and the dispute status changes to `lost`, `warning_closed`, or `won`.
    ///
    /// Requires the `dispute` feature.
    #[cfg(feature = "dispute")]
    ChargeDisputeClosed(Box<stripe_core::Dispute>),
    /// Occurs whenever a customer disputes a charge with their bank.
    ///
    /// Requires the `dispute` feature.
    #[cfg(feature = "dispute")]
    ChargeDisputeCreated(Box<stripe_core::Dispute>),
    /// Occurs when funds are reinstated to your account after a dispute is closed.
    /// This includes [partially refunded payments](https://docs.stripe.com/disputes#disputes-on-partially-refunded-payments).
    ///
    /// Requires the `dispute` feature.
    #[cfg(feature = "dispute")]
    ChargeDisputeFundsReinstated(Box<stripe_core::Dispute>),
    /// Occurs when funds are removed from your account due to a dispute.
    ///
    /// Requires the `dispute` feature.
    #[cfg(feature = "dispute")]
    ChargeDisputeFundsWithdrawn(Box<stripe_core::Dispute>),
    /// Occurs when the dispute is updated (usually with evidence).
    ///
    /// Requires the `dispute` feature.
    #[cfg(feature = "dispute")]
    ChargeDisputeUpdated(Box<stripe_core::Dispute>),
    /// Occurs whenever an uncaptured charge expires.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeExpired(Box<stripe_core::Charge>),
    /// Occurs whenever a failed charge attempt occurs.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeFailed(Box<stripe_core::Charge>),
    /// Occurs whenever a pending charge is created.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargePending(Box<stripe_core::Charge>),
    /// Occurs whenever a refund is updated on selected payment methods.
    /// For updates on all refunds, listen to `refund.updated` instead.
    ///
    /// Requires the `refund` feature.
    #[cfg(feature = "refund")]
    ChargeRefundUpdated(Box<stripe_core::Refund>),
    /// Occurs whenever a charge is refunded, including partial refunds.
    /// Listen to `refund.created` for information about the refund.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeRefunded(Box<stripe_core::Charge>),
    /// Occurs whenever a charge is successful.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeSucceeded(Box<stripe_core::Charge>),
    /// Occurs whenever a charge description or metadata is updated, or upon an asynchronous capture.
    ///
    /// Requires the `charge` feature.
    #[cfg(feature = "charge")]
    ChargeUpdated(Box<stripe_core::Charge>),
    /// Occurs when a payment intent using a delayed payment method fails.
    ///
    /// Requires the `checkout_session` feature.
    #[cfg(feature = "checkout_session")]
    CheckoutSessionAsyncPaymentFailed(Box<stripe_checkout::CheckoutSession>),
    /// Occurs when a payment intent using a delayed payment method finally succeeds.
    ///
    /// Requires the `checkout_session` feature.
    #[cfg(feature = "checkout_session")]
    CheckoutSessionAsyncPaymentSucceeded(Box<stripe_checkout::CheckoutSession>),
    /// Occurs when a Checkout Session has been successfully completed.
    ///
    /// Requires the `checkout_session` feature.
    #[cfg(feature = "checkout_session")]
    CheckoutSessionCompleted(Box<stripe_checkout::CheckoutSession>),
    /// Occurs when a Checkout Session is expired.
    ///
    /// Requires the `checkout_session` feature.
    #[cfg(feature = "checkout_session")]
    CheckoutSessionExpired(Box<stripe_checkout::CheckoutSession>),
    /// Occurs when a Climate order is canceled.
    ///
    /// Requires the `climate_order` feature.
    #[cfg(feature = "climate_order")]
    ClimateOrderCanceled(Box<stripe_misc::ClimateOrder>),
    /// Occurs when a Climate order is created.
    ///
    /// Requires the `climate_order` feature.
    #[cfg(feature = "climate_order")]
    ClimateOrderCreated(Box<stripe_misc::ClimateOrder>),
    /// Occurs when a Climate order is delayed.
    ///
    /// Requires the `climate_order` feature.
    #[cfg(feature = "climate_order")]
    ClimateOrderDelayed(Box<stripe_misc::ClimateOrder>),
    /// Occurs when a Climate order is delivered.
    ///
    /// Requires the `climate_order` feature.
    #[cfg(feature = "climate_order")]
    ClimateOrderDelivered(Box<stripe_misc::ClimateOrder>),
    /// Occurs when a Climate order's product is substituted for another.
    ///
    /// Requires the `climate_order` feature.
    #[cfg(feature = "climate_order")]
    ClimateOrderProductSubstituted(Box<stripe_misc::ClimateOrder>),
    /// Occurs when a Climate product is created.
    ///
    /// Requires the `climate_product` feature.
    #[cfg(feature = "climate_product")]
    ClimateProductCreated(Box<stripe_misc::ClimateProduct>),
    /// Occurs when a Climate product is updated.
    ///
    /// Requires the `climate_product` feature.
    #[cfg(feature = "climate_product")]
    ClimateProductPricingUpdated(Box<stripe_misc::ClimateProduct>),
    /// Occurs whenever a coupon is created.
    ///
    /// Requires the `coupon` feature.
    #[cfg(feature = "coupon")]
    CouponCreated(Box<stripe_product::Coupon>),
    /// Occurs whenever a coupon is deleted.
    ///
    /// Requires the `coupon` feature.
    #[cfg(feature = "coupon")]
    CouponDeleted(Box<stripe_product::Coupon>),
    /// Occurs whenever a coupon is updated.
    ///
    /// Requires the `coupon` feature.
    #[cfg(feature = "coupon")]
    CouponUpdated(Box<stripe_product::Coupon>),
    /// Occurs whenever a credit note is created.
    ///
    /// Requires the `credit_note` feature.
    #[cfg(feature = "credit_note")]
    CreditNoteCreated(Box<stripe_billing::CreditNote>),
    /// Occurs whenever a credit note is updated.
    ///
    /// Requires the `credit_note` feature.
    #[cfg(feature = "credit_note")]
    CreditNoteUpdated(Box<stripe_billing::CreditNote>),
    /// Occurs whenever a credit note is voided.
    ///
    /// Requires the `credit_note` feature.
    #[cfg(feature = "credit_note")]
    CreditNoteVoided(Box<stripe_billing::CreditNote>),
    /// Occurs whenever a new customer is created.
    ///
    /// Requires the `customer` feature.
    #[cfg(feature = "customer")]
    CustomerCreated(Box<stripe_core::Customer>),
    /// Occurs whenever a customer is deleted.
    ///
    /// Requires the `customer` feature.
    #[cfg(feature = "customer")]
    CustomerDeleted(Box<stripe_core::Customer>),
    /// Occurs whenever a coupon is attached to a customer.
    ///
    /// Requires the `discount` feature.
    #[cfg(feature = "discount")]
    CustomerDiscountCreated(Box<stripe_shared::Discount>),
    /// Occurs whenever a coupon is removed from a customer.
    ///
    /// Requires the `discount` feature.
    #[cfg(feature = "discount")]
    CustomerDiscountDeleted(Box<stripe_shared::Discount>),
    /// Occurs whenever a customer is switched from one coupon to another.
    ///
    /// Requires the `discount` feature.
    #[cfg(feature = "discount")]
    CustomerDiscountUpdated(Box<stripe_shared::Discount>),
    /// Occurs whenever a new source is created for a customer.
    ///
    /// Requires the `payment_source` feature.
    #[cfg(feature = "payment_source")]
    CustomerSourceCreated(Box<CustomerSourceCreated>),
    /// Occurs whenever a source is removed from a customer.
    ///
    /// Requires the `payment_source` feature.
    #[cfg(feature = "payment_source")]
    CustomerSourceDeleted(Box<CustomerSourceDeleted>),
    /// Occurs whenever a card or source will expire at the end of the month.
    /// This event only works with legacy integrations using Card or Source objects.
    /// If you use the PaymentMethod API, this event won't occur.
    ///
    /// Requires the `payment_source` feature.
    #[cfg(feature = "payment_source")]
    CustomerSourceExpiring(Box<CustomerSourceExpiring>),
    /// Occurs whenever a source's details are changed.
    ///
    /// Requires the `payment_source` feature.
    #[cfg(feature = "payment_source")]
    CustomerSourceUpdated(Box<CustomerSourceUpdated>),
    /// Occurs whenever a customer is signed up for a new plan.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionCreated(Box<stripe_billing::Subscription>),
    /// Occurs whenever a customer's subscription ends.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionDeleted(Box<stripe_billing::Subscription>),
    /// Occurs whenever a customer's subscription is paused.
    /// Only applies when subscriptions enter `status=paused`, not when [payment collection](https://docs.stripe.com/billing/subscriptions/pause) is paused.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionPaused(Box<stripe_billing::Subscription>),
    /// Occurs whenever a customer's subscription's pending update is applied, and the subscription is updated.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionPendingUpdateApplied(Box<stripe_billing::Subscription>),
    /// Occurs whenever a customer's subscription's pending update expires before the related invoice is paid.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionPendingUpdateExpired(Box<stripe_billing::Subscription>),
    /// Occurs whenever a customer's subscription is no longer paused.
    /// Only applies when a `status=paused` subscription is [resumed](https://docs.stripe.com/api/subscriptions/resume), not when [payment collection](https://docs.stripe.com/billing/subscriptions/pause) is resumed.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionResumed(Box<stripe_billing::Subscription>),
    /// Occurs three days before a subscription's trial period is scheduled to end, or immediately when a trial is ended early (for example, with `trial_end=now` or when a Customer Portal plan change ends a trial).
    /// If a trial is shortened so that fewer than three days remain, this event can fire immediately, including during the same transaction that collects payment.
    /// Before sending payment-reminder communications from this webhook, check the subscription status and latest invoice to determine whether payment has already been collected.
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionTrialWillEnd(Box<stripe_billing::Subscription>),
    /// Occurs whenever a subscription changes (e.g., switching from one plan to another, or changing the status from trial to active).
    ///
    /// Requires the `subscription` feature.
    #[cfg(feature = "subscription")]
    CustomerSubscriptionUpdated(Box<stripe_billing::Subscription>),
    /// Occurs whenever a tax ID is created for a customer.
    ///
    /// Requires the `tax_id` feature.
    #[cfg(feature = "tax_id")]
    CustomerTaxIdCreated(Box<stripe_billing::TaxId>),
    /// Occurs whenever a tax ID is deleted from a customer.
    ///
    /// Requires the `tax_id` feature.
    #[cfg(feature = "tax_id")]
    CustomerTaxIdDeleted(Box<stripe_billing::TaxId>),
    /// Occurs whenever a customer's tax ID is updated.
    ///
    /// Requires the `tax_id` feature.
    #[cfg(feature = "tax_id")]
    CustomerTaxIdUpdated(Box<stripe_billing::TaxId>),
    /// Occurs whenever any property of a customer changes.
    ///
    /// Requires the `customer` feature.
    #[cfg(feature = "customer")]
    CustomerUpdated(Box<stripe_core::Customer>),
    /// Occurs whenever a new customer cash balance transactions is created.
    ///
    /// Requires the `customer_cash_balance_transaction` feature.
    #[cfg(feature = "customer_cash_balance_transaction")]
    CustomerCashBalanceTransactionCreated(Box<stripe_core::CustomerCashBalanceTransaction>),
    /// Occurs whenever a customer's entitlements change.
    ///
    /// Requires the `entitlements_active_entitlement_summary` feature.
    #[cfg(feature = "entitlements_active_entitlement_summary")]
    EntitlementsActiveEntitlementSummaryUpdated(
        Box<stripe_misc::EntitlementsActiveEntitlementSummary>,
    ),
    /// Occurs whenever a new Stripe-generated file is available for your account.
    ///
    /// Requires the `file` feature.
    #[cfg(feature = "file")]
    FileCreated(Box<stripe_shared::File>),
    /// Occurs when a Financial Connections account's account numbers are updated.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountAccountNumbersUpdated(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when a new Financial Connections account is created.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountCreated(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when a Financial Connections account's status is updated from `active` to `inactive`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountDeactivated(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when a Financial Connections account is disconnected.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountDisconnected(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when a Financial Connections account’s `expected_deactivation_date` changes.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountExpectedDeactivationDateUpdated(
        Box<stripe_misc::FinancialConnectionsAccount>,
    ),
    /// Occurs when a Financial Connections account's status is updated from `inactive` to `active`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountReactivated(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when an Account’s `balance_refresh` status transitions from `pending` to either `succeeded` or `failed`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountRefreshedBalance(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when an Account’s `ownership_refresh` status transitions from `pending` to either `succeeded` or `failed`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountRefreshedOwnership(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when an Account’s `transaction_refresh` status transitions from `pending` to either `succeeded` or `failed`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountRefreshedTransactions(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when the supported_payment_method_types array on a Financial Connections account changes.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountSupportedPaymentMethodTypesUpdated(
        Box<stripe_misc::FinancialConnectionsAccount>,
    ),
    /// Occurs when an Account’s tokenized account number is about to expire.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountUpcomingAccountNumberExpiry(
        Box<stripe_misc::FinancialConnectionsAccount>,
    ),
    /// Occurs when a Financial Connections account is about to become `inactive`.
    ///
    /// Requires the `financial_connections_account` feature.
    #[cfg(feature = "financial_connections_account")]
    FinancialConnectionsAccountUpcomingDeactivation(Box<stripe_misc::FinancialConnectionsAccount>),
    /// Occurs when a Financial Connections authorization’s `expected_deactivation_date` changes.
    ///
    /// Requires the `financial_connections_authorization` feature.
    #[cfg(feature = "financial_connections_authorization")]
    FinancialConnectionsAuthorizationExpectedDeactivationDateUpdated(
        Box<stripe_misc::FinancialConnectionsAuthorization>,
    ),
    /// Occurs when a Financial Connections authorization is about to become `inactive`.
    ///
    /// Requires the `financial_connections_authorization` feature.
    #[cfg(feature = "financial_connections_authorization")]
    FinancialConnectionsAuthorizationUpcomingDeactivation(
        Box<stripe_misc::FinancialConnectionsAuthorization>,
    ),
    /// Occurs whenever a VerificationSession is canceled
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionCanceled(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a VerificationSession is created
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionCreated(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a VerificationSession transitions to processing
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionProcessing(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a VerificationSession is redacted.
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionRedacted(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a VerificationSession transitions to require user input
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionRequiresInput(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a VerificationSession transitions to verified
    ///
    /// Requires the `identity_verification_session` feature.
    #[cfg(feature = "identity_verification_session")]
    IdentityVerificationSessionVerified(Box<stripe_misc::IdentityVerificationSession>),
    /// Occurs whenever a new invoice is created.
    /// To learn how webhooks can be used with this event, and how they can affect it, see [Using Webhooks with Subscriptions](https://docs.stripe.com/subscriptions/webhooks).
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceCreated(Box<stripe_billing::Invoice>),
    /// Occurs whenever a draft invoice is deleted.
    /// Note: This event is not sent for [invoice previews](https://docs.stripe.com/api/invoices/create_preview).
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceDeleted(Box<stripe_billing::Invoice>),
    /// Occurs whenever a draft invoice cannot be finalized.
    /// See the invoice’s [last finalization error](https://docs.stripe.com/api/invoices/object#invoice_object-last_finalization_error) for details.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceFinalizationFailed(Box<stripe_billing::Invoice>),
    /// Occurs whenever a draft invoice is finalized and updated to be an open invoice.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceFinalized(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice is marked uncollectible.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceMarkedUncollectible(Box<stripe_billing::Invoice>),
    /// Occurs X number of days after an invoice becomes due&mdash;where X is determined by Automations
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceOverdue(Box<stripe_billing::Invoice>),
    /// Occurs when an invoice transitions to paid with a non-zero amount_overpaid.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceOverpaid(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice payment attempt succeeds or an invoice is marked as paid out-of-band.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoicePaid(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice payment attempt requires further user action to complete.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoicePaymentActionRequired(Box<stripe_billing::Invoice>),
    /// Occurs when an invoice requires a payment using a payment method that cannot be processed by Stripe.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoicePaymentAttemptRequired(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice payment attempt fails, due to either a declined payment, including soft decline, or to the lack of a stored payment method.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoicePaymentFailed(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice payment attempt succeeds.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoicePaymentSucceeded(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice email is sent out.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceSent(Box<stripe_billing::Invoice>),
    /// Occurs X number of days before a subscription is scheduled to create an invoice that is automatically charged&mdash;where X is determined by your [subscriptions settings](https://dashboard.stripe.com/account/billing/automatic).
    /// Note: The received `Invoice` object will not have an invoice ID.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceUpcoming(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice changes (e.g., the invoice amount).
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceUpdated(Box<stripe_billing::Invoice>),
    /// Occurs whenever an invoice is voided.
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceVoided(Box<stripe_billing::Invoice>),
    /// Occurs X number of days before an invoice becomes due&mdash;where X is determined by Automations
    ///
    /// Requires the `invoice` feature.
    #[cfg(feature = "invoice")]
    InvoiceWillBeDue(Box<stripe_billing::Invoice>),
    /// Occurs when an InvoicePayment is successfully paid.
    ///
    /// Requires the `invoice_payment` feature.
    #[cfg(feature = "invoice_payment")]
    InvoicePaymentPaid(Box<stripe_billing::InvoicePayment>),
    /// Occurs whenever an invoice item is created.
    ///
    /// Requires the `invoice_item` feature.
    #[cfg(feature = "invoice_item")]
    InvoiceitemCreated(Box<stripe_billing::InvoiceItem>),
    /// Occurs whenever an invoice item is deleted.
    ///
    /// Requires the `invoice_item` feature.
    #[cfg(feature = "invoice_item")]
    InvoiceitemDeleted(Box<stripe_billing::InvoiceItem>),
    /// Occurs whenever an authorization is created.
    /// For verification authorizations, this event is only accessible via private preview.
    ///
    /// Requires the `issuing_authorization` feature.
    #[cfg(feature = "issuing_authorization")]
    IssuingAuthorizationCreated(Box<stripe_issuing::IssuingAuthorization>),
    /// Represents a synchronous request for authorization, see [Using your integration to handle authorization requests](https://docs.stripe.com/issuing/purchases/authorizations#authorization-handling).
    ///
    /// Requires the `issuing_authorization` feature.
    #[cfg(feature = "issuing_authorization")]
    IssuingAuthorizationRequest(Box<stripe_issuing::IssuingAuthorization>),
    /// Occurs whenever an authorization is updated.
    /// For verification authorizations, this event is only accessible via private preview.
    ///
    /// Requires the `issuing_authorization` feature.
    #[cfg(feature = "issuing_authorization")]
    IssuingAuthorizationUpdated(Box<stripe_issuing::IssuingAuthorization>),
    /// Occurs whenever a card is created.
    ///
    /// Requires the `issuing_card` feature.
    #[cfg(feature = "issuing_card")]
    IssuingCardCreated(Box<stripe_issuing::IssuingCard>),
    /// Occurs whenever a card is updated.
    ///
    /// Requires the `issuing_card` feature.
    #[cfg(feature = "issuing_card")]
    IssuingCardUpdated(Box<stripe_issuing::IssuingCard>),
    /// Occurs whenever a cardholder is created.
    ///
    /// Requires the `issuing_cardholder` feature.
    #[cfg(feature = "issuing_cardholder")]
    IssuingCardholderCreated(Box<stripe_issuing::IssuingCardholder>),
    /// Occurs whenever a cardholder is updated.
    ///
    /// Requires the `issuing_cardholder` feature.
    #[cfg(feature = "issuing_cardholder")]
    IssuingCardholderUpdated(Box<stripe_issuing::IssuingCardholder>),
    /// Occurs whenever a dispute is won, lost or expired.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeClosed(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever a dispute is created.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeCreated(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever funds are reinstated to your account for an Issuing dispute.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeFundsReinstated(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever funds are deducted from your account for an Issuing dispute.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeFundsRescinded(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever a dispute is submitted.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeSubmitted(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever a dispute is updated.
    ///
    /// Requires the `issuing_dispute` feature.
    #[cfg(feature = "issuing_dispute")]
    IssuingDisputeUpdated(Box<stripe_issuing::IssuingDispute>),
    /// Occurs whenever a personalization design is activated following the activation of the physical bundle that belongs to it.
    ///
    /// Requires the `issuing_personalization_design` feature.
    #[cfg(feature = "issuing_personalization_design")]
    IssuingPersonalizationDesignActivated(Box<stripe_issuing::IssuingPersonalizationDesign>),
    /// Occurs whenever a personalization design is deactivated following the deactivation of the physical bundle that belongs to it.
    ///
    /// Requires the `issuing_personalization_design` feature.
    #[cfg(feature = "issuing_personalization_design")]
    IssuingPersonalizationDesignDeactivated(Box<stripe_issuing::IssuingPersonalizationDesign>),
    /// Occurs whenever a personalization design is rejected by design review.
    ///
    /// Requires the `issuing_personalization_design` feature.
    #[cfg(feature = "issuing_personalization_design")]
    IssuingPersonalizationDesignRejected(Box<stripe_issuing::IssuingPersonalizationDesign>),
    /// Occurs whenever a personalization design is updated.
    ///
    /// Requires the `issuing_personalization_design` feature.
    #[cfg(feature = "issuing_personalization_design")]
    IssuingPersonalizationDesignUpdated(Box<stripe_issuing::IssuingPersonalizationDesign>),
    /// Occurs whenever an issuing digital wallet token is created.
    ///
    /// Requires the `issuing_token` feature.
    #[cfg(feature = "issuing_token")]
    IssuingTokenCreated(Box<stripe_issuing::IssuingToken>),
    /// Occurs whenever an issuing digital wallet token is updated.
    ///
    /// Requires the `issuing_token` feature.
    #[cfg(feature = "issuing_token")]
    IssuingTokenUpdated(Box<stripe_issuing::IssuingToken>),
    /// Occurs whenever an issuing transaction is created.
    ///
    /// Requires the `issuing_transaction` feature.
    #[cfg(feature = "issuing_transaction")]
    IssuingTransactionCreated(Box<stripe_issuing::IssuingTransaction>),
    /// Occurs whenever an issuing transaction is updated with receipt data.
    ///
    /// Requires the `issuing_transaction` feature.
    #[cfg(feature = "issuing_transaction")]
    IssuingTransactionPurchaseDetailsReceiptUpdated(Box<stripe_issuing::IssuingTransaction>),
    /// Occurs whenever an issuing transaction is updated.
    ///
    /// Requires the `issuing_transaction` feature.
    #[cfg(feature = "issuing_transaction")]
    IssuingTransactionUpdated(Box<stripe_issuing::IssuingTransaction>),
    /// Occurs whenever a Mandate is updated.
    ///
    /// Requires the `mandate` feature.
    #[cfg(feature = "mandate")]
    MandateUpdated(Box<stripe_core::Mandate>),
    /// Occurs when a PaymentIntent has funds to be captured.
    /// Check the `amount_capturable` property on the PaymentIntent to determine the amount that can be captured.
    /// You may capture the PaymentIntent with an `amount_to_capture` value up to the specified amount.
    /// [Learn more about capturing PaymentIntents.](https://docs.stripe.com/api/payment_intents/capture).
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentAmountCapturableUpdated(Box<stripe_core::PaymentIntent>),
    /// Occurs when a PaymentIntent is canceled.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentCanceled(Box<stripe_core::PaymentIntent>),
    /// Occurs when a new PaymentIntent is created.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentCreated(Box<stripe_core::PaymentIntent>),
    /// Occurs when funds are applied to a customer_balance PaymentIntent and the 'amount_remaining' changes.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentPartiallyFunded(Box<stripe_core::PaymentIntent>),
    /// Occurs when a PaymentIntent has failed the attempt to create a payment method or a payment.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentPaymentFailed(Box<stripe_core::PaymentIntent>),
    /// Occurs when a PaymentIntent has started processing.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentProcessing(Box<stripe_core::PaymentIntent>),
    /// Occurs when a PaymentIntent transitions to requires_action state
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentRequiresAction(Box<stripe_core::PaymentIntent>),
    /// Occurs when a PaymentIntent has successfully completed payment.
    ///
    /// Requires the `payment_intent` feature.
    #[cfg(feature = "payment_intent")]
    PaymentIntentSucceeded(Box<stripe_core::PaymentIntent>),
    /// Occurs when a payment link is created.
    ///
    /// Requires the `payment_link` feature.
    #[cfg(feature = "payment_link")]
    PaymentLinkCreated(Box<stripe_payment::PaymentLink>),
    /// Occurs when a payment link is updated.
    ///
    /// Requires the `payment_link` feature.
    #[cfg(feature = "payment_link")]
    PaymentLinkUpdated(Box<stripe_payment::PaymentLink>),
    /// Occurs whenever a new payment method is attached to a customer.
    ///
    /// Requires the `payment_method` feature.
    #[cfg(feature = "payment_method")]
    PaymentMethodAttached(Box<stripe_payment::PaymentMethod>),
    /// Occurs whenever a payment method's details are automatically updated by the network.
    ///
    /// Requires the `payment_method` feature.
    #[cfg(feature = "payment_method")]
    PaymentMethodAutomaticallyUpdated(Box<stripe_payment::PaymentMethod>),
    /// Occurs whenever a payment method is detached from a customer.
    ///
    /// Requires the `payment_method` feature.
    #[cfg(feature = "payment_method")]
    PaymentMethodDetached(Box<stripe_payment::PaymentMethod>),
    /// Occurs whenever a payment method is updated via the [PaymentMethod update API](https://docs.stripe.com/api/payment_methods/update).
    ///
    /// Requires the `payment_method` feature.
    #[cfg(feature = "payment_method")]
    PaymentMethodUpdated(Box<stripe_payment::PaymentMethod>),
    /// Occurs whenever a payout is canceled.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutCanceled(Box<stripe_shared::Payout>),
    /// Occurs whenever a payout is created.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutCreated(Box<stripe_shared::Payout>),
    /// Occurs whenever a payout attempt fails.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutFailed(Box<stripe_shared::Payout>),
    /// Occurs whenever a payout is *expected* to be available in the destination account.
    /// If the payout fails, a `payout.failed` notification is also sent, at a later time.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutPaid(Box<stripe_shared::Payout>),
    /// Occurs whenever balance transactions paid out in an automatic payout can be queried.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutReconciliationCompleted(Box<stripe_shared::Payout>),
    /// Occurs whenever a payout is updated.
    ///
    /// Requires the `payout` feature.
    #[cfg(feature = "payout")]
    PayoutUpdated(Box<stripe_shared::Payout>),
    /// Occurs whenever a person associated with an account is created.
    ///
    /// Requires the `person` feature.
    #[cfg(feature = "person")]
    PersonCreated(Box<stripe_shared::Person>),
    /// Occurs whenever a person associated with an account is deleted.
    ///
    /// Requires the `person` feature.
    #[cfg(feature = "person")]
    PersonDeleted(Box<stripe_shared::Person>),
    /// Occurs whenever a person associated with an account is updated.
    ///
    /// Requires the `person` feature.
    #[cfg(feature = "person")]
    PersonUpdated(Box<stripe_shared::Person>),
    /// Occurs whenever a plan is created.
    ///
    /// Requires the `plan` feature.
    #[cfg(feature = "plan")]
    PlanCreated(Box<stripe_billing::Plan>),
    /// Occurs whenever a plan is deleted.
    ///
    /// Requires the `plan` feature.
    #[cfg(feature = "plan")]
    PlanDeleted(Box<stripe_billing::Plan>),
    /// Occurs whenever a plan is updated.
    ///
    /// Requires the `plan` feature.
    #[cfg(feature = "plan")]
    PlanUpdated(Box<stripe_billing::Plan>),
    /// Occurs whenever a price is created.
    ///
    /// Requires the `price` feature.
    #[cfg(feature = "price")]
    PriceCreated(Box<stripe_shared::Price>),
    /// Occurs whenever a price is deleted.
    ///
    /// Requires the `price` feature.
    #[cfg(feature = "price")]
    PriceDeleted(Box<stripe_shared::Price>),
    /// Occurs whenever a price is updated.
    ///
    /// Requires the `price` feature.
    #[cfg(feature = "price")]
    PriceUpdated(Box<stripe_shared::Price>),
    /// Occurs whenever a product is created.
    ///
    /// Requires the `product` feature.
    #[cfg(feature = "product")]
    ProductCreated(Box<stripe_product::Product>),
    /// Occurs whenever a product is deleted.
    ///
    /// Requires the `product` feature.
    #[cfg(feature = "product")]
    ProductDeleted(Box<stripe_product::Product>),
    /// Occurs whenever a product is updated.
    ///
    /// Requires the `product` feature.
    #[cfg(feature = "product")]
    ProductUpdated(Box<stripe_product::Product>),
    /// Occurs whenever a promotion code is created.
    ///
    /// Requires the `promotion_code` feature.
    #[cfg(feature = "promotion_code")]
    PromotionCodeCreated(Box<stripe_product::PromotionCode>),
    /// Occurs whenever a promotion code is updated.
    ///
    /// Requires the `promotion_code` feature.
    #[cfg(feature = "promotion_code")]
    PromotionCodeUpdated(Box<stripe_product::PromotionCode>),
    /// Occurs whenever a quote is accepted.
    ///
    /// Requires the `quote` feature.
    #[cfg(feature = "quote")]
    QuoteAccepted(Box<stripe_billing::Quote>),
    /// Occurs whenever a quote is canceled.
    ///
    /// Requires the `quote` feature.
    #[cfg(feature = "quote")]
    QuoteCanceled(Box<stripe_billing::Quote>),
    /// Occurs whenever a quote is created.
    ///
    /// Requires the `quote` feature.
    #[cfg(feature = "quote")]
    QuoteCreated(Box<stripe_billing::Quote>),
    /// Occurs whenever a quote is finalized.
    ///
    /// Requires the `quote` feature.
    #[cfg(feature = "quote")]
    QuoteFinalized(Box<stripe_billing::Quote>),
    /// Occurs whenever an early fraud warning is created.
    ///
    /// Requires the `radar_early_fraud_warning` feature.
    #[cfg(feature = "radar_early_fraud_warning")]
    RadarEarlyFraudWarningCreated(Box<stripe_fraud::RadarEarlyFraudWarning>),
    /// Occurs whenever an early fraud warning is updated.
    ///
    /// Requires the `radar_early_fraud_warning` feature.
    #[cfg(feature = "radar_early_fraud_warning")]
    RadarEarlyFraudWarningUpdated(Box<stripe_fraud::RadarEarlyFraudWarning>),
    /// Occurs whenever a refund is created.
    ///
    /// Requires the `refund` feature.
    #[cfg(feature = "refund")]
    RefundCreated(Box<stripe_core::Refund>),
    /// Occurs whenever a refund has failed.
    ///
    /// Requires the `refund` feature.
    #[cfg(feature = "refund")]
    RefundFailed(Box<stripe_core::Refund>),
    /// Occurs whenever a refund is updated.
    ///
    /// Requires the `refund` feature.
    #[cfg(feature = "refund")]
    RefundUpdated(Box<stripe_core::Refund>),
    /// Occurs whenever a requested `ReportRun` failed to complete.
    ///
    /// Requires the `reporting_report_run` feature.
    #[cfg(feature = "reporting_report_run")]
    ReportingReportRunFailed(Box<stripe_misc::ReportingReportRun>),
    /// Occurs whenever a requested `ReportRun` completed successfully.
    ///
    /// Requires the `reporting_report_run` feature.
    #[cfg(feature = "reporting_report_run")]
    ReportingReportRunSucceeded(Box<stripe_misc::ReportingReportRun>),
    /// Occurs whenever a `ReportType` is updated (typically to indicate that a new day's data has come available).
    ///
    /// Requires the `reporting_report_type` feature.
    #[cfg(feature = "reporting_report_type")]
    ReportingReportTypeUpdated(Box<stripe_misc::ReportingReportType>),
    /// Occurs when a reserve hold is created.
    ///
    /// Requires the `reserve_hold` feature.
    #[cfg(feature = "reserve_hold")]
    ReserveHoldCreated(Box<stripe_reserve::ReserveHold>),
    /// Occurs when a reserve hold is updated.
    ///
    /// Requires the `reserve_hold` feature.
    #[cfg(feature = "reserve_hold")]
    ReserveHoldUpdated(Box<stripe_reserve::ReserveHold>),
    /// Occurs when a reserve plan is created.
    ///
    /// Requires the `reserve_plan` feature.
    #[cfg(feature = "reserve_plan")]
    ReservePlanCreated(Box<stripe_reserve::ReservePlan>),
    /// Occurs when a reserve plan is disabled.
    ///
    /// Requires the `reserve_plan` feature.
    #[cfg(feature = "reserve_plan")]
    ReservePlanDisabled(Box<stripe_reserve::ReservePlan>),
    /// Occurs when a reserve plan expires.
    ///
    /// Requires the `reserve_plan` feature.
    #[cfg(feature = "reserve_plan")]
    ReservePlanExpired(Box<stripe_reserve::ReservePlan>),
    /// Occurs when a reserve plan is updated.
    ///
    /// Requires the `reserve_plan` feature.
    #[cfg(feature = "reserve_plan")]
    ReservePlanUpdated(Box<stripe_reserve::ReservePlan>),
    /// Occurs when a reserve release is created.
    ///
    /// Requires the `reserve_release` feature.
    #[cfg(feature = "reserve_release")]
    ReserveReleaseCreated(Box<stripe_reserve::ReserveRelease>),
    /// Occurs whenever a review is closed.
    /// The review's `reason` field indicates why: `approved`, `disputed`, `refunded`, `refunded_as_fraud`, or `canceled`.
    ///
    /// Requires the `review` feature.
    #[cfg(feature = "review")]
    ReviewClosed(Box<stripe_fraud::Review>),
    /// Occurs whenever a review is opened.
    ///
    /// Requires the `review` feature.
    #[cfg(feature = "review")]
    ReviewOpened(Box<stripe_fraud::Review>),
    /// Occurs when a SetupIntent is canceled.
    ///
    /// Requires the `setup_intent` feature.
    #[cfg(feature = "setup_intent")]
    SetupIntentCanceled(Box<stripe_core::SetupIntent>),
    /// Occurs when a new SetupIntent is created.
    ///
    /// Requires the `setup_intent` feature.
    #[cfg(feature = "setup_intent")]
    SetupIntentCreated(Box<stripe_core::SetupIntent>),
    /// Occurs when a SetupIntent is in requires_action state.
    ///
    /// Requires the `setup_intent` feature.
    #[cfg(feature = "setup_intent")]
    SetupIntentRequiresAction(Box<stripe_core::SetupIntent>),
    /// Occurs when a SetupIntent has failed the attempt to setup a payment method.
    ///
    /// Requires the `setup_intent` feature.
    #[cfg(feature = "setup_intent")]
    SetupIntentSetupFailed(Box<stripe_core::SetupIntent>),
    /// Occurs when a SetupIntent has successfully setup a payment method.
    ///
    /// Requires the `setup_intent` feature.
    #[cfg(feature = "setup_intent")]
    SetupIntentSucceeded(Box<stripe_core::SetupIntent>),
    /// Occurs whenever a Sigma scheduled query run finishes.
    ///
    /// Requires the `scheduled_query_run` feature.
    #[cfg(feature = "scheduled_query_run")]
    SigmaScheduledQueryRunCreated(Box<stripe_misc::ScheduledQueryRun>),
    /// Occurs whenever a source is canceled.
    ///
    /// Requires the `source` feature.
    #[cfg(feature = "source")]
    SourceCanceled(Box<stripe_shared::Source>),
    /// Occurs whenever a source transitions to chargeable.
    ///
    /// Requires the `source` feature.
    #[cfg(feature = "source")]
    SourceChargeable(Box<stripe_shared::Source>),
    /// Occurs whenever a source fails.
    ///
    /// Requires the `source` feature.
    #[cfg(feature = "source")]
    SourceFailed(Box<stripe_shared::Source>),
    /// Occurs whenever a source mandate notification method is set to manual.
    ///
    /// Requires the `source_mandate_notification` feature.
    #[cfg(feature = "source_mandate_notification")]
    SourceMandateNotification(Box<stripe_payment::SourceMandateNotification>),
    /// Occurs whenever the refund attributes are required on a receiver source to process a refund or a mispayment.
    ///
    /// Requires the `source` feature.
    #[cfg(feature = "source")]
    SourceRefundAttributesRequired(Box<stripe_shared::Source>),
    /// Occurs whenever a source transaction is created.
    ///
    /// Requires the `source_transaction` feature.
    #[cfg(feature = "source_transaction")]
    SourceTransactionCreated(Box<stripe_payment::SourceTransaction>),
    /// Occurs whenever a source transaction is updated.
    ///
    /// Requires the `source_transaction` feature.
    #[cfg(feature = "source_transaction")]
    SourceTransactionUpdated(Box<stripe_payment::SourceTransaction>),
    /// Occurs whenever a subscription schedule is canceled due to the underlying subscription being canceled because of delinquency.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleAborted(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever a subscription schedule is canceled.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleCanceled(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever a new subscription schedule is completed.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleCompleted(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever a new subscription schedule is created.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleCreated(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs 7 days before a subscription schedule will expire.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleExpiring(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever a new subscription schedule is released.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleReleased(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever a subscription schedule is updated.
    ///
    /// Requires the `subscription_schedule` feature.
    #[cfg(feature = "subscription_schedule")]
    SubscriptionScheduleUpdated(Box<stripe_billing::SubscriptionSchedule>),
    /// Occurs whenever tax settings is updated.
    ///
    /// Requires the `tax_settings` feature.
    #[cfg(feature = "tax_settings")]
    TaxSettingsUpdated(Box<stripe_misc::TaxSettings>),
    /// Occurs whenever a new tax rate is created.
    ///
    /// Requires the `tax_rate` feature.
    #[cfg(feature = "tax_rate")]
    TaxRateCreated(Box<stripe_shared::TaxRate>),
    /// Occurs whenever a tax rate is updated.
    ///
    /// Requires the `tax_rate` feature.
    #[cfg(feature = "tax_rate")]
    TaxRateUpdated(Box<stripe_shared::TaxRate>),
    /// Occurs whenever an action sent to a Terminal reader failed.
    ///
    /// Requires the `terminal_reader` feature.
    #[cfg(feature = "terminal_reader")]
    TerminalReaderActionFailed(Box<stripe_terminal::TerminalReader>),
    /// Occurs whenever an action sent to a Terminal reader was successful.
    ///
    /// Requires the `terminal_reader` feature.
    #[cfg(feature = "terminal_reader")]
    TerminalReaderActionSucceeded(Box<stripe_terminal::TerminalReader>),
    /// Occurs whenever an action sent to a Terminal reader is updated.
    ///
    /// Requires the `terminal_reader` feature.
    #[cfg(feature = "terminal_reader")]
    TerminalReaderActionUpdated(Box<stripe_terminal::TerminalReader>),
    /// Occurs whenever a test clock starts advancing.
    ///
    /// Requires the `test_helpers_test_clock` feature.
    #[cfg(feature = "test_helpers_test_clock")]
    TestHelpersTestClockAdvancing(Box<stripe_billing::TestHelpersTestClock>),
    /// Occurs whenever a test clock is created.
    ///
    /// Requires the `test_helpers_test_clock` feature.
    #[cfg(feature = "test_helpers_test_clock")]
    TestHelpersTestClockCreated(Box<stripe_billing::TestHelpersTestClock>),
    /// Occurs whenever a test clock is deleted.
    ///
    /// Requires the `test_helpers_test_clock` feature.
    #[cfg(feature = "test_helpers_test_clock")]
    TestHelpersTestClockDeleted(Box<stripe_billing::TestHelpersTestClock>),
    /// Occurs whenever a test clock fails to advance its frozen time.
    ///
    /// Requires the `test_helpers_test_clock` feature.
    #[cfg(feature = "test_helpers_test_clock")]
    TestHelpersTestClockInternalFailure(Box<stripe_billing::TestHelpersTestClock>),
    /// Occurs whenever a test clock transitions to a ready status.
    ///
    /// Requires the `test_helpers_test_clock` feature.
    #[cfg(feature = "test_helpers_test_clock")]
    TestHelpersTestClockReady(Box<stripe_billing::TestHelpersTestClock>),
    /// Occurs when a 3DS Authentication's status transitions to 'canceled'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationCanceled(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's 'challenge_url' was loaded.
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationChallengeStarted(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's status transitions to 'error'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationErrored(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's status transitions to 'failed'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationFailed(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's status transitions to 'requires_challenge'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationRequiresChallenge(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's status transitions to 'requires_submission'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationRequiresSubmission(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs when a 3DS Authentication's status transitions to 'succeeded'
    ///
    /// Requires the `three_d_secure_authentication` feature.
    #[cfg(feature = "three_d_secure_authentication")]
    ThreeDSecureAuthenticationSucceeded(Box<stripe_payment::ThreeDSecureAuthentication>),
    /// Occurs whenever a top-up is canceled.
    ///
    /// Requires the `topup` feature.
    #[cfg(feature = "topup")]
    TopupCanceled(Box<stripe_connect::Topup>),
    /// Occurs whenever a top-up is created.
    ///
    /// Requires the `topup` feature.
    #[cfg(feature = "topup")]
    TopupCreated(Box<stripe_connect::Topup>),
    /// Occurs whenever a top-up fails.
    ///
    /// Requires the `topup` feature.
    #[cfg(feature = "topup")]
    TopupFailed(Box<stripe_connect::Topup>),
    /// Occurs whenever a top-up is reversed.
    ///
    /// Requires the `topup` feature.
    #[cfg(feature = "topup")]
    TopupReversed(Box<stripe_connect::Topup>),
    /// Occurs whenever a top-up succeeds.
    ///
    /// Requires the `topup` feature.
    #[cfg(feature = "topup")]
    TopupSucceeded(Box<stripe_connect::Topup>),
    /// Occurs whenever a transfer is created.
    ///
    /// Requires the `transfer` feature.
    #[cfg(feature = "transfer")]
    TransferCreated(Box<stripe_connect::Transfer>),
    /// Occurs whenever a transfer is reversed, including partial reversals.
    ///
    /// Requires the `transfer` feature.
    #[cfg(feature = "transfer")]
    TransferReversed(Box<stripe_connect::Transfer>),
    /// Occurs whenever a transfer's description or metadata is updated.
    ///
    /// Requires the `transfer` feature.
    #[cfg(feature = "transfer")]
    TransferUpdated(Box<stripe_connect::Transfer>),
    /// Occurs whenever a CreditReversal is submitted and created.
    ///
    /// Requires the `treasury_credit_reversal` feature.
    #[cfg(feature = "treasury_credit_reversal")]
    TreasuryCreditReversalCreated(Box<stripe_treasury::TreasuryCreditReversal>),
    /// Occurs whenever a CreditReversal post is posted.
    ///
    /// Requires the `treasury_credit_reversal` feature.
    #[cfg(feature = "treasury_credit_reversal")]
    TreasuryCreditReversalPosted(Box<stripe_treasury::TreasuryCreditReversal>),
    /// Occurs whenever a DebitReversal is completed.
    ///
    /// Requires the `treasury_debit_reversal` feature.
    #[cfg(feature = "treasury_debit_reversal")]
    TreasuryDebitReversalCompleted(Box<stripe_treasury::TreasuryDebitReversal>),
    /// Occurs whenever a DebitReversal is created.
    ///
    /// Requires the `treasury_debit_reversal` feature.
    #[cfg(feature = "treasury_debit_reversal")]
    TreasuryDebitReversalCreated(Box<stripe_treasury::TreasuryDebitReversal>),
    /// Occurs whenever an initial credit is granted on a DebitReversal.
    ///
    /// Requires the `treasury_debit_reversal` feature.
    #[cfg(feature = "treasury_debit_reversal")]
    TreasuryDebitReversalInitialCreditGranted(Box<stripe_treasury::TreasuryDebitReversal>),
    /// Occurs whenever the status of the FinancialAccount becomes closed.
    ///
    /// Requires the `treasury_financial_account` feature.
    #[cfg(feature = "treasury_financial_account")]
    TreasuryFinancialAccountClosed(Box<stripe_treasury::TreasuryFinancialAccount>),
    /// Occurs whenever a new FinancialAccount is created.
    ///
    /// Requires the `treasury_financial_account` feature.
    #[cfg(feature = "treasury_financial_account")]
    TreasuryFinancialAccountCreated(Box<stripe_treasury::TreasuryFinancialAccount>),
    /// Occurs whenever the statuses of any features within an existing FinancialAccount are updated.
    ///
    /// Requires the `treasury_financial_account` feature.
    #[cfg(feature = "treasury_financial_account")]
    TreasuryFinancialAccountFeaturesStatusUpdated(Box<stripe_treasury::TreasuryFinancialAccount>),
    /// Occurs whenever an InboundTransfer is canceled.
    ///
    /// Requires the `treasury_inbound_transfer` feature.
    #[cfg(feature = "treasury_inbound_transfer")]
    TreasuryInboundTransferCanceled(Box<stripe_treasury::TreasuryInboundTransfer>),
    /// Occurs whenever an InboundTransfer is created.
    ///
    /// Requires the `treasury_inbound_transfer` feature.
    #[cfg(feature = "treasury_inbound_transfer")]
    TreasuryInboundTransferCreated(Box<stripe_treasury::TreasuryInboundTransfer>),
    /// Occurs whenever an InboundTransfer has failed.
    ///
    /// Requires the `treasury_inbound_transfer` feature.
    #[cfg(feature = "treasury_inbound_transfer")]
    TreasuryInboundTransferFailed(Box<stripe_treasury::TreasuryInboundTransfer>),
    /// Occurs whenever an InboundTransfer has succeeded.
    ///
    /// Requires the `treasury_inbound_transfer` feature.
    #[cfg(feature = "treasury_inbound_transfer")]
    TreasuryInboundTransferSucceeded(Box<stripe_treasury::TreasuryInboundTransfer>),
    /// Occurs whenever an OutboundPayment is canceled.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentCanceled(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever a new OutboundPayment is successfully created.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentCreated(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever the arrival date on an OutboundPayment updates.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentExpectedArrivalDateUpdated(
        Box<stripe_treasury::TreasuryOutboundPayment>,
    ),
    /// Occurs whenever an OutboundPayment fails.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentFailed(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever an OutboundPayment posts.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentPosted(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever an OutboundPayment was returned.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentReturned(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever tracking_details on an OutboundPayment is updated.
    ///
    /// Requires the `treasury_outbound_payment` feature.
    #[cfg(feature = "treasury_outbound_payment")]
    TreasuryOutboundPaymentTrackingDetailsUpdated(Box<stripe_treasury::TreasuryOutboundPayment>),
    /// Occurs whenever an OutboundTransfer is canceled.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferCanceled(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever an OutboundTransfer is created.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferCreated(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever the arrival date on an OutboundTransfer updates.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferExpectedArrivalDateUpdated(
        Box<stripe_treasury::TreasuryOutboundTransfer>,
    ),
    /// Occurs whenever an OutboundTransfer has failed.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferFailed(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever an OutboundTransfer is posted.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferPosted(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever an OutboundTransfer is returned.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferReturned(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever tracking_details on an OutboundTransfer is updated.
    ///
    /// Requires the `treasury_outbound_transfer` feature.
    #[cfg(feature = "treasury_outbound_transfer")]
    TreasuryOutboundTransferTrackingDetailsUpdated(Box<stripe_treasury::TreasuryOutboundTransfer>),
    /// Occurs whenever a received_credit is created as a result of funds being pushed by another account.
    ///
    /// Requires the `treasury_received_credit` feature.
    #[cfg(feature = "treasury_received_credit")]
    TreasuryReceivedCreditCreated(Box<stripe_treasury::TreasuryReceivedCredit>),
    /// Occurs whenever a received_credit transitions to failed state. Only applicable for check deposits.
    ///
    /// Requires the `treasury_received_credit` feature.
    #[cfg(feature = "treasury_received_credit")]
    TreasuryReceivedCreditFailed(Box<stripe_treasury::TreasuryReceivedCredit>),
    /// Occurs whenever a received_credit transitions to succeeded state.
    /// Only applicable for check deposits.
    ///
    /// Requires the `treasury_received_credit` feature.
    #[cfg(feature = "treasury_received_credit")]
    TreasuryReceivedCreditSucceeded(Box<stripe_treasury::TreasuryReceivedCredit>),
    /// Occurs whenever a received_debit is created as a result of funds being pulled by another account.
    ///
    /// Requires the `treasury_received_debit` feature.
    #[cfg(feature = "treasury_received_debit")]
    TreasuryReceivedDebitCreated(Box<stripe_treasury::TreasuryReceivedDebit>),
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(with = "stripe_types::with_serde_json")
    )]
    /// The JSON of an event that this version does not know about, or that needs a feature
    /// which is not enabled. The docs of the other variants say which one they need.
    Unknown(miniserde::json::Value),
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for EventObject {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("EventObject").finish_non_exhaustive()
    }
}
// Without any resource enabled, every event is unknown
#[allow(dead_code, unused_variables)]
impl EventObject {
    #[inline(never)]
    pub(crate) fn from_raw_data(typ: &str, data: miniserde::json::Value) -> Option<Self> {
        use stripe_types::miniserde_helpers::FromValueOpt;

        // Keep parsing temporaries out of the dispatcher frame. Inlining this
        // helper accumulates large stack slots across branches in debug builds.
        #[inline(never)]
        fn parse_and_box<T: FromValueOpt>(data: miniserde::json::Value) -> Option<Box<T>> {
            FromValueOpt::from_value(data).map(Box::new)
        }

        #[cfg(feature = "application")]
        if typ == "account.application.authorized" {
            return parse_and_box(data).map(Self::AccountApplicationAuthorized);
        }
        #[cfg(feature = "application")]
        if typ == "account.application.deauthorized" {
            return parse_and_box(data).map(Self::AccountApplicationDeauthorized);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.created" {
            return parse_and_box(data).map(Self::AccountExternalAccountCreated);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.deleted" {
            return parse_and_box(data).map(Self::AccountExternalAccountDeleted);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.updated" {
            return parse_and_box(data).map(Self::AccountExternalAccountUpdated);
        }
        #[cfg(feature = "account")]
        if typ == "account.updated" {
            return parse_and_box(data).map(Self::AccountUpdated);
        }
        #[cfg(feature = "application_fee")]
        if typ == "application_fee.created" {
            return parse_and_box(data).map(Self::ApplicationFeeCreated);
        }
        #[cfg(feature = "application_fee_refund")]
        if typ == "application_fee.refund.updated" {
            return parse_and_box(data).map(Self::ApplicationFeeRefundUpdated);
        }
        #[cfg(feature = "application_fee")]
        if typ == "application_fee.refunded" {
            return parse_and_box(data).map(Self::ApplicationFeeRefunded);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.created" {
            return parse_and_box(data).map(Self::AppsInstallCreated);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.deleted" {
            return parse_and_box(data).map(Self::AppsInstallDeleted);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.updated" {
            return parse_and_box(data).map(Self::AppsInstallUpdated);
        }
        #[cfg(feature = "balance")]
        if typ == "balance.available" {
            return parse_and_box(data).map(Self::BalanceAvailable);
        }
        #[cfg(feature = "balance_settings")]
        if typ == "balance_settings.updated" {
            return parse_and_box(data).map(Self::BalanceSettingsUpdated);
        }
        #[cfg(feature = "billing_alert_triggered")]
        if typ == "billing.alert.triggered" {
            return parse_and_box(data).map(Self::BillingAlertTriggered);
        }
        #[cfg(feature = "billing_credit_balance_transaction")]
        if typ == "billing.credit_balance_transaction.created" {
            return parse_and_box(data).map(Self::BillingCreditBalanceTransactionCreated);
        }
        #[cfg(feature = "billing_credit_grant")]
        if typ == "billing.credit_grant.created" {
            return parse_and_box(data).map(Self::BillingCreditGrantCreated);
        }
        #[cfg(feature = "billing_credit_grant")]
        if typ == "billing.credit_grant.updated" {
            return parse_and_box(data).map(Self::BillingCreditGrantUpdated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.created" {
            return parse_and_box(data).map(Self::BillingMeterCreated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.deactivated" {
            return parse_and_box(data).map(Self::BillingMeterDeactivated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.reactivated" {
            return parse_and_box(data).map(Self::BillingMeterReactivated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.updated" {
            return parse_and_box(data).map(Self::BillingMeterUpdated);
        }
        #[cfg(feature = "billing_portal_configuration")]
        if typ == "billing_portal.configuration.created" {
            return parse_and_box(data).map(Self::BillingPortalConfigurationCreated);
        }
        #[cfg(feature = "billing_portal_configuration")]
        if typ == "billing_portal.configuration.updated" {
            return parse_and_box(data).map(Self::BillingPortalConfigurationUpdated);
        }
        #[cfg(feature = "billing_portal_session")]
        if typ == "billing_portal.session.created" {
            return parse_and_box(data).map(Self::BillingPortalSessionCreated);
        }
        #[cfg(feature = "capability")]
        if typ == "capability.updated" {
            return parse_and_box(data).map(Self::CapabilityUpdated);
        }
        #[cfg(feature = "cash_balance")]
        if typ == "cash_balance.funds_available" {
            return parse_and_box(data).map(Self::CashBalanceFundsAvailable);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.captured" {
            return parse_and_box(data).map(Self::ChargeCaptured);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.closed" {
            return parse_and_box(data).map(Self::ChargeDisputeClosed);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.created" {
            return parse_and_box(data).map(Self::ChargeDisputeCreated);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.funds_reinstated" {
            return parse_and_box(data).map(Self::ChargeDisputeFundsReinstated);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.funds_withdrawn" {
            return parse_and_box(data).map(Self::ChargeDisputeFundsWithdrawn);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.updated" {
            return parse_and_box(data).map(Self::ChargeDisputeUpdated);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.expired" {
            return parse_and_box(data).map(Self::ChargeExpired);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.failed" {
            return parse_and_box(data).map(Self::ChargeFailed);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.pending" {
            return parse_and_box(data).map(Self::ChargePending);
        }
        #[cfg(feature = "refund")]
        if typ == "charge.refund.updated" {
            return parse_and_box(data).map(Self::ChargeRefundUpdated);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.refunded" {
            return parse_and_box(data).map(Self::ChargeRefunded);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.succeeded" {
            return parse_and_box(data).map(Self::ChargeSucceeded);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.updated" {
            return parse_and_box(data).map(Self::ChargeUpdated);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.async_payment_failed" {
            return parse_and_box(data).map(Self::CheckoutSessionAsyncPaymentFailed);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.async_payment_succeeded" {
            return parse_and_box(data).map(Self::CheckoutSessionAsyncPaymentSucceeded);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.completed" {
            return parse_and_box(data).map(Self::CheckoutSessionCompleted);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.expired" {
            return parse_and_box(data).map(Self::CheckoutSessionExpired);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.canceled" {
            return parse_and_box(data).map(Self::ClimateOrderCanceled);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.created" {
            return parse_and_box(data).map(Self::ClimateOrderCreated);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.delayed" {
            return parse_and_box(data).map(Self::ClimateOrderDelayed);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.delivered" {
            return parse_and_box(data).map(Self::ClimateOrderDelivered);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.product_substituted" {
            return parse_and_box(data).map(Self::ClimateOrderProductSubstituted);
        }
        #[cfg(feature = "climate_product")]
        if typ == "climate.product.created" {
            return parse_and_box(data).map(Self::ClimateProductCreated);
        }
        #[cfg(feature = "climate_product")]
        if typ == "climate.product.pricing_updated" {
            return parse_and_box(data).map(Self::ClimateProductPricingUpdated);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.created" {
            return parse_and_box(data).map(Self::CouponCreated);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.deleted" {
            return parse_and_box(data).map(Self::CouponDeleted);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.updated" {
            return parse_and_box(data).map(Self::CouponUpdated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.created" {
            return parse_and_box(data).map(Self::CreditNoteCreated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.updated" {
            return parse_and_box(data).map(Self::CreditNoteUpdated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.voided" {
            return parse_and_box(data).map(Self::CreditNoteVoided);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.created" {
            return parse_and_box(data).map(Self::CustomerCreated);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.deleted" {
            return parse_and_box(data).map(Self::CustomerDeleted);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.created" {
            return parse_and_box(data).map(Self::CustomerDiscountCreated);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.deleted" {
            return parse_and_box(data).map(Self::CustomerDiscountDeleted);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.updated" {
            return parse_and_box(data).map(Self::CustomerDiscountUpdated);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.created" {
            return parse_and_box(data).map(Self::CustomerSourceCreated);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.deleted" {
            return parse_and_box(data).map(Self::CustomerSourceDeleted);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.expiring" {
            return parse_and_box(data).map(Self::CustomerSourceExpiring);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.updated" {
            return parse_and_box(data).map(Self::CustomerSourceUpdated);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.created" {
            return parse_and_box(data).map(Self::CustomerSubscriptionCreated);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.deleted" {
            return parse_and_box(data).map(Self::CustomerSubscriptionDeleted);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.paused" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPaused);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.pending_update_applied" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPendingUpdateApplied);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.pending_update_expired" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPendingUpdateExpired);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.resumed" {
            return parse_and_box(data).map(Self::CustomerSubscriptionResumed);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.trial_will_end" {
            return parse_and_box(data).map(Self::CustomerSubscriptionTrialWillEnd);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.updated" {
            return parse_and_box(data).map(Self::CustomerSubscriptionUpdated);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.created" {
            return parse_and_box(data).map(Self::CustomerTaxIdCreated);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.deleted" {
            return parse_and_box(data).map(Self::CustomerTaxIdDeleted);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.updated" {
            return parse_and_box(data).map(Self::CustomerTaxIdUpdated);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.updated" {
            return parse_and_box(data).map(Self::CustomerUpdated);
        }
        #[cfg(feature = "customer_cash_balance_transaction")]
        if typ == "customer_cash_balance_transaction.created" {
            return parse_and_box(data).map(Self::CustomerCashBalanceTransactionCreated);
        }
        #[cfg(feature = "entitlements_active_entitlement_summary")]
        if typ == "entitlements.active_entitlement_summary.updated" {
            return parse_and_box(data).map(Self::EntitlementsActiveEntitlementSummaryUpdated);
        }
        #[cfg(feature = "file")]
        if typ == "file.created" {
            return parse_and_box(data).map(Self::FileCreated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.account_numbers_updated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountAccountNumbersUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.created" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountCreated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.deactivated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountDeactivated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.disconnected" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountDisconnected);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.expected_deactivation_date_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountExpectedDeactivationDateUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.reactivated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountReactivated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_balance" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedBalance);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_ownership" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedOwnership);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_transactions" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedTransactions);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.supported_payment_method_types_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountSupportedPaymentMethodTypesUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.upcoming_account_number_expiry" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountUpcomingAccountNumberExpiry);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.upcoming_deactivation" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountUpcomingDeactivation);
        }
        #[cfg(feature = "financial_connections_authorization")]
        if typ == "financial_connections.authorization.expected_deactivation_date_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAuthorizationExpectedDeactivationDateUpdated);
        }
        #[cfg(feature = "financial_connections_authorization")]
        if typ == "financial_connections.authorization.upcoming_deactivation" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAuthorizationUpcomingDeactivation);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.canceled" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionCanceled);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.created" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionCreated);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.processing" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionProcessing);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.redacted" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionRedacted);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.requires_input" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionRequiresInput);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.verified" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionVerified);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.created" {
            return parse_and_box(data).map(Self::InvoiceCreated);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.deleted" {
            return parse_and_box(data).map(Self::InvoiceDeleted);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.finalization_failed" {
            return parse_and_box(data).map(Self::InvoiceFinalizationFailed);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.finalized" {
            return parse_and_box(data).map(Self::InvoiceFinalized);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.marked_uncollectible" {
            return parse_and_box(data).map(Self::InvoiceMarkedUncollectible);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.overdue" {
            return parse_and_box(data).map(Self::InvoiceOverdue);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.overpaid" {
            return parse_and_box(data).map(Self::InvoiceOverpaid);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.paid" {
            return parse_and_box(data).map(Self::InvoicePaid);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_action_required" {
            return parse_and_box(data).map(Self::InvoicePaymentActionRequired);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_attempt_required" {
            return parse_and_box(data).map(Self::InvoicePaymentAttemptRequired);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_failed" {
            return parse_and_box(data).map(Self::InvoicePaymentFailed);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_succeeded" {
            return parse_and_box(data).map(Self::InvoicePaymentSucceeded);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.sent" {
            return parse_and_box(data).map(Self::InvoiceSent);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.upcoming" {
            return parse_and_box(data).map(Self::InvoiceUpcoming);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.updated" {
            return parse_and_box(data).map(Self::InvoiceUpdated);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.voided" {
            return parse_and_box(data).map(Self::InvoiceVoided);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.will_be_due" {
            return parse_and_box(data).map(Self::InvoiceWillBeDue);
        }
        #[cfg(feature = "invoice_payment")]
        if typ == "invoice_payment.paid" {
            return parse_and_box(data).map(Self::InvoicePaymentPaid);
        }
        #[cfg(feature = "invoice_item")]
        if typ == "invoiceitem.created" {
            return parse_and_box(data).map(Self::InvoiceitemCreated);
        }
        #[cfg(feature = "invoice_item")]
        if typ == "invoiceitem.deleted" {
            return parse_and_box(data).map(Self::InvoiceitemDeleted);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.created" {
            return parse_and_box(data).map(Self::IssuingAuthorizationCreated);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.request" {
            return parse_and_box(data).map(Self::IssuingAuthorizationRequest);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.updated" {
            return parse_and_box(data).map(Self::IssuingAuthorizationUpdated);
        }
        #[cfg(feature = "issuing_card")]
        if typ == "issuing_card.created" {
            return parse_and_box(data).map(Self::IssuingCardCreated);
        }
        #[cfg(feature = "issuing_card")]
        if typ == "issuing_card.updated" {
            return parse_and_box(data).map(Self::IssuingCardUpdated);
        }
        #[cfg(feature = "issuing_cardholder")]
        if typ == "issuing_cardholder.created" {
            return parse_and_box(data).map(Self::IssuingCardholderCreated);
        }
        #[cfg(feature = "issuing_cardholder")]
        if typ == "issuing_cardholder.updated" {
            return parse_and_box(data).map(Self::IssuingCardholderUpdated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.closed" {
            return parse_and_box(data).map(Self::IssuingDisputeClosed);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.created" {
            return parse_and_box(data).map(Self::IssuingDisputeCreated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.funds_reinstated" {
            return parse_and_box(data).map(Self::IssuingDisputeFundsReinstated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.funds_rescinded" {
            return parse_and_box(data).map(Self::IssuingDisputeFundsRescinded);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.submitted" {
            return parse_and_box(data).map(Self::IssuingDisputeSubmitted);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.updated" {
            return parse_and_box(data).map(Self::IssuingDisputeUpdated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.activated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignActivated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.deactivated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignDeactivated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.rejected" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignRejected);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.updated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignUpdated);
        }
        #[cfg(feature = "issuing_token")]
        if typ == "issuing_token.created" {
            return parse_and_box(data).map(Self::IssuingTokenCreated);
        }
        #[cfg(feature = "issuing_token")]
        if typ == "issuing_token.updated" {
            return parse_and_box(data).map(Self::IssuingTokenUpdated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.created" {
            return parse_and_box(data).map(Self::IssuingTransactionCreated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.purchase_details_receipt_updated" {
            return parse_and_box(data).map(Self::IssuingTransactionPurchaseDetailsReceiptUpdated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.updated" {
            return parse_and_box(data).map(Self::IssuingTransactionUpdated);
        }
        #[cfg(feature = "mandate")]
        if typ == "mandate.updated" {
            return parse_and_box(data).map(Self::MandateUpdated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.amount_capturable_updated" {
            return parse_and_box(data).map(Self::PaymentIntentAmountCapturableUpdated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.canceled" {
            return parse_and_box(data).map(Self::PaymentIntentCanceled);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.created" {
            return parse_and_box(data).map(Self::PaymentIntentCreated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.partially_funded" {
            return parse_and_box(data).map(Self::PaymentIntentPartiallyFunded);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.payment_failed" {
            return parse_and_box(data).map(Self::PaymentIntentPaymentFailed);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.processing" {
            return parse_and_box(data).map(Self::PaymentIntentProcessing);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.requires_action" {
            return parse_and_box(data).map(Self::PaymentIntentRequiresAction);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.succeeded" {
            return parse_and_box(data).map(Self::PaymentIntentSucceeded);
        }
        #[cfg(feature = "payment_link")]
        if typ == "payment_link.created" {
            return parse_and_box(data).map(Self::PaymentLinkCreated);
        }
        #[cfg(feature = "payment_link")]
        if typ == "payment_link.updated" {
            return parse_and_box(data).map(Self::PaymentLinkUpdated);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.attached" {
            return parse_and_box(data).map(Self::PaymentMethodAttached);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.automatically_updated" {
            return parse_and_box(data).map(Self::PaymentMethodAutomaticallyUpdated);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.detached" {
            return parse_and_box(data).map(Self::PaymentMethodDetached);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.updated" {
            return parse_and_box(data).map(Self::PaymentMethodUpdated);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.canceled" {
            return parse_and_box(data).map(Self::PayoutCanceled);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.created" {
            return parse_and_box(data).map(Self::PayoutCreated);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.failed" {
            return parse_and_box(data).map(Self::PayoutFailed);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.paid" {
            return parse_and_box(data).map(Self::PayoutPaid);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.reconciliation_completed" {
            return parse_and_box(data).map(Self::PayoutReconciliationCompleted);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.updated" {
            return parse_and_box(data).map(Self::PayoutUpdated);
        }
        #[cfg(feature = "person")]
        if typ == "person.created" {
            return parse_and_box(data).map(Self::PersonCreated);
        }
        #[cfg(feature = "person")]
        if typ == "person.deleted" {
            return parse_and_box(data).map(Self::PersonDeleted);
        }
        #[cfg(feature = "person")]
        if typ == "person.updated" {
            return parse_and_box(data).map(Self::PersonUpdated);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.created" {
            return parse_and_box(data).map(Self::PlanCreated);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.deleted" {
            return parse_and_box(data).map(Self::PlanDeleted);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.updated" {
            return parse_and_box(data).map(Self::PlanUpdated);
        }
        #[cfg(feature = "price")]
        if typ == "price.created" {
            return parse_and_box(data).map(Self::PriceCreated);
        }
        #[cfg(feature = "price")]
        if typ == "price.deleted" {
            return parse_and_box(data).map(Self::PriceDeleted);
        }
        #[cfg(feature = "price")]
        if typ == "price.updated" {
            return parse_and_box(data).map(Self::PriceUpdated);
        }
        #[cfg(feature = "product")]
        if typ == "product.created" {
            return parse_and_box(data).map(Self::ProductCreated);
        }
        #[cfg(feature = "product")]
        if typ == "product.deleted" {
            return parse_and_box(data).map(Self::ProductDeleted);
        }
        #[cfg(feature = "product")]
        if typ == "product.updated" {
            return parse_and_box(data).map(Self::ProductUpdated);
        }
        #[cfg(feature = "promotion_code")]
        if typ == "promotion_code.created" {
            return parse_and_box(data).map(Self::PromotionCodeCreated);
        }
        #[cfg(feature = "promotion_code")]
        if typ == "promotion_code.updated" {
            return parse_and_box(data).map(Self::PromotionCodeUpdated);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.accepted" {
            return parse_and_box(data).map(Self::QuoteAccepted);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.canceled" {
            return parse_and_box(data).map(Self::QuoteCanceled);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.created" {
            return parse_and_box(data).map(Self::QuoteCreated);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.finalized" {
            return parse_and_box(data).map(Self::QuoteFinalized);
        }
        #[cfg(feature = "radar_early_fraud_warning")]
        if typ == "radar.early_fraud_warning.created" {
            return parse_and_box(data).map(Self::RadarEarlyFraudWarningCreated);
        }
        #[cfg(feature = "radar_early_fraud_warning")]
        if typ == "radar.early_fraud_warning.updated" {
            return parse_and_box(data).map(Self::RadarEarlyFraudWarningUpdated);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.created" {
            return parse_and_box(data).map(Self::RefundCreated);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.failed" {
            return parse_and_box(data).map(Self::RefundFailed);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.updated" {
            return parse_and_box(data).map(Self::RefundUpdated);
        }
        #[cfg(feature = "reporting_report_run")]
        if typ == "reporting.report_run.failed" {
            return parse_and_box(data).map(Self::ReportingReportRunFailed);
        }
        #[cfg(feature = "reporting_report_run")]
        if typ == "reporting.report_run.succeeded" {
            return parse_and_box(data).map(Self::ReportingReportRunSucceeded);
        }
        #[cfg(feature = "reporting_report_type")]
        if typ == "reporting.report_type.updated" {
            return parse_and_box(data).map(Self::ReportingReportTypeUpdated);
        }
        #[cfg(feature = "reserve_hold")]
        if typ == "reserve.hold.created" {
            return parse_and_box(data).map(Self::ReserveHoldCreated);
        }
        #[cfg(feature = "reserve_hold")]
        if typ == "reserve.hold.updated" {
            return parse_and_box(data).map(Self::ReserveHoldUpdated);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.created" {
            return parse_and_box(data).map(Self::ReservePlanCreated);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.disabled" {
            return parse_and_box(data).map(Self::ReservePlanDisabled);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.expired" {
            return parse_and_box(data).map(Self::ReservePlanExpired);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.updated" {
            return parse_and_box(data).map(Self::ReservePlanUpdated);
        }
        #[cfg(feature = "reserve_release")]
        if typ == "reserve.release.created" {
            return parse_and_box(data).map(Self::ReserveReleaseCreated);
        }
        #[cfg(feature = "review")]
        if typ == "review.closed" {
            return parse_and_box(data).map(Self::ReviewClosed);
        }
        #[cfg(feature = "review")]
        if typ == "review.opened" {
            return parse_and_box(data).map(Self::ReviewOpened);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.canceled" {
            return parse_and_box(data).map(Self::SetupIntentCanceled);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.created" {
            return parse_and_box(data).map(Self::SetupIntentCreated);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.requires_action" {
            return parse_and_box(data).map(Self::SetupIntentRequiresAction);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.setup_failed" {
            return parse_and_box(data).map(Self::SetupIntentSetupFailed);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.succeeded" {
            return parse_and_box(data).map(Self::SetupIntentSucceeded);
        }
        #[cfg(feature = "scheduled_query_run")]
        if typ == "sigma.scheduled_query_run.created" {
            return parse_and_box(data).map(Self::SigmaScheduledQueryRunCreated);
        }
        #[cfg(feature = "source")]
        if typ == "source.canceled" {
            return parse_and_box(data).map(Self::SourceCanceled);
        }
        #[cfg(feature = "source")]
        if typ == "source.chargeable" {
            return parse_and_box(data).map(Self::SourceChargeable);
        }
        #[cfg(feature = "source")]
        if typ == "source.failed" {
            return parse_and_box(data).map(Self::SourceFailed);
        }
        #[cfg(feature = "source_mandate_notification")]
        if typ == "source.mandate_notification" {
            return parse_and_box(data).map(Self::SourceMandateNotification);
        }
        #[cfg(feature = "source")]
        if typ == "source.refund_attributes_required" {
            return parse_and_box(data).map(Self::SourceRefundAttributesRequired);
        }
        #[cfg(feature = "source_transaction")]
        if typ == "source.transaction.created" {
            return parse_and_box(data).map(Self::SourceTransactionCreated);
        }
        #[cfg(feature = "source_transaction")]
        if typ == "source.transaction.updated" {
            return parse_and_box(data).map(Self::SourceTransactionUpdated);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.aborted" {
            return parse_and_box(data).map(Self::SubscriptionScheduleAborted);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.canceled" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCanceled);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.completed" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCompleted);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.created" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCreated);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.expiring" {
            return parse_and_box(data).map(Self::SubscriptionScheduleExpiring);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.released" {
            return parse_and_box(data).map(Self::SubscriptionScheduleReleased);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.updated" {
            return parse_and_box(data).map(Self::SubscriptionScheduleUpdated);
        }
        #[cfg(feature = "tax_settings")]
        if typ == "tax.settings.updated" {
            return parse_and_box(data).map(Self::TaxSettingsUpdated);
        }
        #[cfg(feature = "tax_rate")]
        if typ == "tax_rate.created" {
            return parse_and_box(data).map(Self::TaxRateCreated);
        }
        #[cfg(feature = "tax_rate")]
        if typ == "tax_rate.updated" {
            return parse_and_box(data).map(Self::TaxRateUpdated);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_failed" {
            return parse_and_box(data).map(Self::TerminalReaderActionFailed);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_succeeded" {
            return parse_and_box(data).map(Self::TerminalReaderActionSucceeded);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_updated" {
            return parse_and_box(data).map(Self::TerminalReaderActionUpdated);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.advancing" {
            return parse_and_box(data).map(Self::TestHelpersTestClockAdvancing);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.created" {
            return parse_and_box(data).map(Self::TestHelpersTestClockCreated);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.deleted" {
            return parse_and_box(data).map(Self::TestHelpersTestClockDeleted);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.internal_failure" {
            return parse_and_box(data).map(Self::TestHelpersTestClockInternalFailure);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.ready" {
            return parse_and_box(data).map(Self::TestHelpersTestClockReady);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.canceled" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationCanceled);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.challenge_started" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationChallengeStarted);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.errored" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationErrored);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.failed" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationFailed);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.requires_challenge" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationRequiresChallenge);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.requires_submission" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationRequiresSubmission);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.succeeded" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationSucceeded);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.canceled" {
            return parse_and_box(data).map(Self::TopupCanceled);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.created" {
            return parse_and_box(data).map(Self::TopupCreated);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.failed" {
            return parse_and_box(data).map(Self::TopupFailed);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.reversed" {
            return parse_and_box(data).map(Self::TopupReversed);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.succeeded" {
            return parse_and_box(data).map(Self::TopupSucceeded);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.created" {
            return parse_and_box(data).map(Self::TransferCreated);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.reversed" {
            return parse_and_box(data).map(Self::TransferReversed);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.updated" {
            return parse_and_box(data).map(Self::TransferUpdated);
        }
        #[cfg(feature = "treasury_credit_reversal")]
        if typ == "treasury.credit_reversal.created" {
            return parse_and_box(data).map(Self::TreasuryCreditReversalCreated);
        }
        #[cfg(feature = "treasury_credit_reversal")]
        if typ == "treasury.credit_reversal.posted" {
            return parse_and_box(data).map(Self::TreasuryCreditReversalPosted);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.completed" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalCompleted);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.created" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalCreated);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.initial_credit_granted" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalInitialCreditGranted);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.closed" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountClosed);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.created" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountCreated);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.features_status_updated" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountFeaturesStatusUpdated);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.canceled" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferCanceled);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.created" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferCreated);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.failed" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferFailed);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.succeeded" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferSucceeded);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.canceled" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentCanceled);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.created" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentCreated);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.expected_arrival_date_updated" {
            return parse_and_box(data)
                .map(Self::TreasuryOutboundPaymentExpectedArrivalDateUpdated);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.failed" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentFailed);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.posted" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentPosted);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.returned" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentReturned);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.tracking_details_updated" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentTrackingDetailsUpdated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.canceled" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferCanceled);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.created" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferCreated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.expected_arrival_date_updated" {
            return parse_and_box(data)
                .map(Self::TreasuryOutboundTransferExpectedArrivalDateUpdated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.failed" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferFailed);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.posted" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferPosted);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.returned" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferReturned);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.tracking_details_updated" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferTrackingDetailsUpdated);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.created" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditCreated);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.failed" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditFailed);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.succeeded" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditSucceeded);
        }
        #[cfg(feature = "treasury_received_debit")]
        if typ == "treasury.received_debit.created" {
            return parse_and_box(data).map(Self::TreasuryReceivedDebitCreated);
        }

        Some(Self::Unknown(data))
    }

    #[cfg(feature = "deserialize")]
    #[inline(never)]
    pub(crate) fn from_json_value(typ: &str, data: serde_json::Value) -> Result<Self, String> {
        // Keep parsing temporaries out of the dispatcher frame. Inlining this
        // helper accumulates large stack slots across branches in debug builds.
        #[inline(never)]
        fn parse_and_box<T: serde::de::DeserializeOwned>(
            data: serde_json::Value,
        ) -> Result<Box<T>, String> {
            use serde::de::IntoDeserializer;
            let deserializer = data.into_deserializer();
            #[cfg(feature = "detailed-errors")]
            {
                serde_path_to_error::deserialize(deserializer)
                    .map(Box::new)
                    .map_err(|e| e.to_string())
            }
            #[cfg(not(feature = "detailed-errors"))]
            {
                T::deserialize(deserializer).map(Box::new).map_err(|e| e.to_string())
            }
        }

        #[cfg(feature = "application")]
        if typ == "account.application.authorized" {
            return parse_and_box(data).map(Self::AccountApplicationAuthorized);
        }
        #[cfg(feature = "application")]
        if typ == "account.application.deauthorized" {
            return parse_and_box(data).map(Self::AccountApplicationDeauthorized);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.created" {
            return parse_and_box(data).map(Self::AccountExternalAccountCreated);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.deleted" {
            return parse_and_box(data).map(Self::AccountExternalAccountDeleted);
        }
        #[cfg(feature = "external_account")]
        if typ == "account.external_account.updated" {
            return parse_and_box(data).map(Self::AccountExternalAccountUpdated);
        }
        #[cfg(feature = "account")]
        if typ == "account.updated" {
            return parse_and_box(data).map(Self::AccountUpdated);
        }
        #[cfg(feature = "application_fee")]
        if typ == "application_fee.created" {
            return parse_and_box(data).map(Self::ApplicationFeeCreated);
        }
        #[cfg(feature = "application_fee_refund")]
        if typ == "application_fee.refund.updated" {
            return parse_and_box(data).map(Self::ApplicationFeeRefundUpdated);
        }
        #[cfg(feature = "application_fee")]
        if typ == "application_fee.refunded" {
            return parse_and_box(data).map(Self::ApplicationFeeRefunded);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.created" {
            return parse_and_box(data).map(Self::AppsInstallCreated);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.deleted" {
            return parse_and_box(data).map(Self::AppsInstallDeleted);
        }
        #[cfg(feature = "apps_install")]
        if typ == "apps.install.updated" {
            return parse_and_box(data).map(Self::AppsInstallUpdated);
        }
        #[cfg(feature = "balance")]
        if typ == "balance.available" {
            return parse_and_box(data).map(Self::BalanceAvailable);
        }
        #[cfg(feature = "balance_settings")]
        if typ == "balance_settings.updated" {
            return parse_and_box(data).map(Self::BalanceSettingsUpdated);
        }
        #[cfg(feature = "billing_alert_triggered")]
        if typ == "billing.alert.triggered" {
            return parse_and_box(data).map(Self::BillingAlertTriggered);
        }
        #[cfg(feature = "billing_credit_balance_transaction")]
        if typ == "billing.credit_balance_transaction.created" {
            return parse_and_box(data).map(Self::BillingCreditBalanceTransactionCreated);
        }
        #[cfg(feature = "billing_credit_grant")]
        if typ == "billing.credit_grant.created" {
            return parse_and_box(data).map(Self::BillingCreditGrantCreated);
        }
        #[cfg(feature = "billing_credit_grant")]
        if typ == "billing.credit_grant.updated" {
            return parse_and_box(data).map(Self::BillingCreditGrantUpdated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.created" {
            return parse_and_box(data).map(Self::BillingMeterCreated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.deactivated" {
            return parse_and_box(data).map(Self::BillingMeterDeactivated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.reactivated" {
            return parse_and_box(data).map(Self::BillingMeterReactivated);
        }
        #[cfg(feature = "billing_meter")]
        if typ == "billing.meter.updated" {
            return parse_and_box(data).map(Self::BillingMeterUpdated);
        }
        #[cfg(feature = "billing_portal_configuration")]
        if typ == "billing_portal.configuration.created" {
            return parse_and_box(data).map(Self::BillingPortalConfigurationCreated);
        }
        #[cfg(feature = "billing_portal_configuration")]
        if typ == "billing_portal.configuration.updated" {
            return parse_and_box(data).map(Self::BillingPortalConfigurationUpdated);
        }
        #[cfg(feature = "billing_portal_session")]
        if typ == "billing_portal.session.created" {
            return parse_and_box(data).map(Self::BillingPortalSessionCreated);
        }
        #[cfg(feature = "capability")]
        if typ == "capability.updated" {
            return parse_and_box(data).map(Self::CapabilityUpdated);
        }
        #[cfg(feature = "cash_balance")]
        if typ == "cash_balance.funds_available" {
            return parse_and_box(data).map(Self::CashBalanceFundsAvailable);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.captured" {
            return parse_and_box(data).map(Self::ChargeCaptured);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.closed" {
            return parse_and_box(data).map(Self::ChargeDisputeClosed);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.created" {
            return parse_and_box(data).map(Self::ChargeDisputeCreated);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.funds_reinstated" {
            return parse_and_box(data).map(Self::ChargeDisputeFundsReinstated);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.funds_withdrawn" {
            return parse_and_box(data).map(Self::ChargeDisputeFundsWithdrawn);
        }
        #[cfg(feature = "dispute")]
        if typ == "charge.dispute.updated" {
            return parse_and_box(data).map(Self::ChargeDisputeUpdated);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.expired" {
            return parse_and_box(data).map(Self::ChargeExpired);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.failed" {
            return parse_and_box(data).map(Self::ChargeFailed);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.pending" {
            return parse_and_box(data).map(Self::ChargePending);
        }
        #[cfg(feature = "refund")]
        if typ == "charge.refund.updated" {
            return parse_and_box(data).map(Self::ChargeRefundUpdated);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.refunded" {
            return parse_and_box(data).map(Self::ChargeRefunded);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.succeeded" {
            return parse_and_box(data).map(Self::ChargeSucceeded);
        }
        #[cfg(feature = "charge")]
        if typ == "charge.updated" {
            return parse_and_box(data).map(Self::ChargeUpdated);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.async_payment_failed" {
            return parse_and_box(data).map(Self::CheckoutSessionAsyncPaymentFailed);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.async_payment_succeeded" {
            return parse_and_box(data).map(Self::CheckoutSessionAsyncPaymentSucceeded);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.completed" {
            return parse_and_box(data).map(Self::CheckoutSessionCompleted);
        }
        #[cfg(feature = "checkout_session")]
        if typ == "checkout.session.expired" {
            return parse_and_box(data).map(Self::CheckoutSessionExpired);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.canceled" {
            return parse_and_box(data).map(Self::ClimateOrderCanceled);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.created" {
            return parse_and_box(data).map(Self::ClimateOrderCreated);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.delayed" {
            return parse_and_box(data).map(Self::ClimateOrderDelayed);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.delivered" {
            return parse_and_box(data).map(Self::ClimateOrderDelivered);
        }
        #[cfg(feature = "climate_order")]
        if typ == "climate.order.product_substituted" {
            return parse_and_box(data).map(Self::ClimateOrderProductSubstituted);
        }
        #[cfg(feature = "climate_product")]
        if typ == "climate.product.created" {
            return parse_and_box(data).map(Self::ClimateProductCreated);
        }
        #[cfg(feature = "climate_product")]
        if typ == "climate.product.pricing_updated" {
            return parse_and_box(data).map(Self::ClimateProductPricingUpdated);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.created" {
            return parse_and_box(data).map(Self::CouponCreated);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.deleted" {
            return parse_and_box(data).map(Self::CouponDeleted);
        }
        #[cfg(feature = "coupon")]
        if typ == "coupon.updated" {
            return parse_and_box(data).map(Self::CouponUpdated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.created" {
            return parse_and_box(data).map(Self::CreditNoteCreated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.updated" {
            return parse_and_box(data).map(Self::CreditNoteUpdated);
        }
        #[cfg(feature = "credit_note")]
        if typ == "credit_note.voided" {
            return parse_and_box(data).map(Self::CreditNoteVoided);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.created" {
            return parse_and_box(data).map(Self::CustomerCreated);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.deleted" {
            return parse_and_box(data).map(Self::CustomerDeleted);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.created" {
            return parse_and_box(data).map(Self::CustomerDiscountCreated);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.deleted" {
            return parse_and_box(data).map(Self::CustomerDiscountDeleted);
        }
        #[cfg(feature = "discount")]
        if typ == "customer.discount.updated" {
            return parse_and_box(data).map(Self::CustomerDiscountUpdated);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.created" {
            return parse_and_box(data).map(Self::CustomerSourceCreated);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.deleted" {
            return parse_and_box(data).map(Self::CustomerSourceDeleted);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.expiring" {
            return parse_and_box(data).map(Self::CustomerSourceExpiring);
        }
        #[cfg(feature = "payment_source")]
        if typ == "customer.source.updated" {
            return parse_and_box(data).map(Self::CustomerSourceUpdated);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.created" {
            return parse_and_box(data).map(Self::CustomerSubscriptionCreated);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.deleted" {
            return parse_and_box(data).map(Self::CustomerSubscriptionDeleted);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.paused" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPaused);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.pending_update_applied" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPendingUpdateApplied);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.pending_update_expired" {
            return parse_and_box(data).map(Self::CustomerSubscriptionPendingUpdateExpired);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.resumed" {
            return parse_and_box(data).map(Self::CustomerSubscriptionResumed);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.trial_will_end" {
            return parse_and_box(data).map(Self::CustomerSubscriptionTrialWillEnd);
        }
        #[cfg(feature = "subscription")]
        if typ == "customer.subscription.updated" {
            return parse_and_box(data).map(Self::CustomerSubscriptionUpdated);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.created" {
            return parse_and_box(data).map(Self::CustomerTaxIdCreated);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.deleted" {
            return parse_and_box(data).map(Self::CustomerTaxIdDeleted);
        }
        #[cfg(feature = "tax_id")]
        if typ == "customer.tax_id.updated" {
            return parse_and_box(data).map(Self::CustomerTaxIdUpdated);
        }
        #[cfg(feature = "customer")]
        if typ == "customer.updated" {
            return parse_and_box(data).map(Self::CustomerUpdated);
        }
        #[cfg(feature = "customer_cash_balance_transaction")]
        if typ == "customer_cash_balance_transaction.created" {
            return parse_and_box(data).map(Self::CustomerCashBalanceTransactionCreated);
        }
        #[cfg(feature = "entitlements_active_entitlement_summary")]
        if typ == "entitlements.active_entitlement_summary.updated" {
            return parse_and_box(data).map(Self::EntitlementsActiveEntitlementSummaryUpdated);
        }
        #[cfg(feature = "file")]
        if typ == "file.created" {
            return parse_and_box(data).map(Self::FileCreated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.account_numbers_updated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountAccountNumbersUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.created" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountCreated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.deactivated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountDeactivated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.disconnected" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountDisconnected);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.expected_deactivation_date_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountExpectedDeactivationDateUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.reactivated" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountReactivated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_balance" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedBalance);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_ownership" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedOwnership);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.refreshed_transactions" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountRefreshedTransactions);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.supported_payment_method_types_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountSupportedPaymentMethodTypesUpdated);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.upcoming_account_number_expiry" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAccountUpcomingAccountNumberExpiry);
        }
        #[cfg(feature = "financial_connections_account")]
        if typ == "financial_connections.account.upcoming_deactivation" {
            return parse_and_box(data).map(Self::FinancialConnectionsAccountUpcomingDeactivation);
        }
        #[cfg(feature = "financial_connections_authorization")]
        if typ == "financial_connections.authorization.expected_deactivation_date_updated" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAuthorizationExpectedDeactivationDateUpdated);
        }
        #[cfg(feature = "financial_connections_authorization")]
        if typ == "financial_connections.authorization.upcoming_deactivation" {
            return parse_and_box(data)
                .map(Self::FinancialConnectionsAuthorizationUpcomingDeactivation);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.canceled" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionCanceled);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.created" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionCreated);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.processing" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionProcessing);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.redacted" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionRedacted);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.requires_input" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionRequiresInput);
        }
        #[cfg(feature = "identity_verification_session")]
        if typ == "identity.verification_session.verified" {
            return parse_and_box(data).map(Self::IdentityVerificationSessionVerified);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.created" {
            return parse_and_box(data).map(Self::InvoiceCreated);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.deleted" {
            return parse_and_box(data).map(Self::InvoiceDeleted);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.finalization_failed" {
            return parse_and_box(data).map(Self::InvoiceFinalizationFailed);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.finalized" {
            return parse_and_box(data).map(Self::InvoiceFinalized);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.marked_uncollectible" {
            return parse_and_box(data).map(Self::InvoiceMarkedUncollectible);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.overdue" {
            return parse_and_box(data).map(Self::InvoiceOverdue);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.overpaid" {
            return parse_and_box(data).map(Self::InvoiceOverpaid);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.paid" {
            return parse_and_box(data).map(Self::InvoicePaid);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_action_required" {
            return parse_and_box(data).map(Self::InvoicePaymentActionRequired);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_attempt_required" {
            return parse_and_box(data).map(Self::InvoicePaymentAttemptRequired);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_failed" {
            return parse_and_box(data).map(Self::InvoicePaymentFailed);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.payment_succeeded" {
            return parse_and_box(data).map(Self::InvoicePaymentSucceeded);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.sent" {
            return parse_and_box(data).map(Self::InvoiceSent);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.upcoming" {
            return parse_and_box(data).map(Self::InvoiceUpcoming);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.updated" {
            return parse_and_box(data).map(Self::InvoiceUpdated);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.voided" {
            return parse_and_box(data).map(Self::InvoiceVoided);
        }
        #[cfg(feature = "invoice")]
        if typ == "invoice.will_be_due" {
            return parse_and_box(data).map(Self::InvoiceWillBeDue);
        }
        #[cfg(feature = "invoice_payment")]
        if typ == "invoice_payment.paid" {
            return parse_and_box(data).map(Self::InvoicePaymentPaid);
        }
        #[cfg(feature = "invoice_item")]
        if typ == "invoiceitem.created" {
            return parse_and_box(data).map(Self::InvoiceitemCreated);
        }
        #[cfg(feature = "invoice_item")]
        if typ == "invoiceitem.deleted" {
            return parse_and_box(data).map(Self::InvoiceitemDeleted);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.created" {
            return parse_and_box(data).map(Self::IssuingAuthorizationCreated);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.request" {
            return parse_and_box(data).map(Self::IssuingAuthorizationRequest);
        }
        #[cfg(feature = "issuing_authorization")]
        if typ == "issuing_authorization.updated" {
            return parse_and_box(data).map(Self::IssuingAuthorizationUpdated);
        }
        #[cfg(feature = "issuing_card")]
        if typ == "issuing_card.created" {
            return parse_and_box(data).map(Self::IssuingCardCreated);
        }
        #[cfg(feature = "issuing_card")]
        if typ == "issuing_card.updated" {
            return parse_and_box(data).map(Self::IssuingCardUpdated);
        }
        #[cfg(feature = "issuing_cardholder")]
        if typ == "issuing_cardholder.created" {
            return parse_and_box(data).map(Self::IssuingCardholderCreated);
        }
        #[cfg(feature = "issuing_cardholder")]
        if typ == "issuing_cardholder.updated" {
            return parse_and_box(data).map(Self::IssuingCardholderUpdated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.closed" {
            return parse_and_box(data).map(Self::IssuingDisputeClosed);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.created" {
            return parse_and_box(data).map(Self::IssuingDisputeCreated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.funds_reinstated" {
            return parse_and_box(data).map(Self::IssuingDisputeFundsReinstated);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.funds_rescinded" {
            return parse_and_box(data).map(Self::IssuingDisputeFundsRescinded);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.submitted" {
            return parse_and_box(data).map(Self::IssuingDisputeSubmitted);
        }
        #[cfg(feature = "issuing_dispute")]
        if typ == "issuing_dispute.updated" {
            return parse_and_box(data).map(Self::IssuingDisputeUpdated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.activated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignActivated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.deactivated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignDeactivated);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.rejected" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignRejected);
        }
        #[cfg(feature = "issuing_personalization_design")]
        if typ == "issuing_personalization_design.updated" {
            return parse_and_box(data).map(Self::IssuingPersonalizationDesignUpdated);
        }
        #[cfg(feature = "issuing_token")]
        if typ == "issuing_token.created" {
            return parse_and_box(data).map(Self::IssuingTokenCreated);
        }
        #[cfg(feature = "issuing_token")]
        if typ == "issuing_token.updated" {
            return parse_and_box(data).map(Self::IssuingTokenUpdated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.created" {
            return parse_and_box(data).map(Self::IssuingTransactionCreated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.purchase_details_receipt_updated" {
            return parse_and_box(data).map(Self::IssuingTransactionPurchaseDetailsReceiptUpdated);
        }
        #[cfg(feature = "issuing_transaction")]
        if typ == "issuing_transaction.updated" {
            return parse_and_box(data).map(Self::IssuingTransactionUpdated);
        }
        #[cfg(feature = "mandate")]
        if typ == "mandate.updated" {
            return parse_and_box(data).map(Self::MandateUpdated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.amount_capturable_updated" {
            return parse_and_box(data).map(Self::PaymentIntentAmountCapturableUpdated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.canceled" {
            return parse_and_box(data).map(Self::PaymentIntentCanceled);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.created" {
            return parse_and_box(data).map(Self::PaymentIntentCreated);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.partially_funded" {
            return parse_and_box(data).map(Self::PaymentIntentPartiallyFunded);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.payment_failed" {
            return parse_and_box(data).map(Self::PaymentIntentPaymentFailed);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.processing" {
            return parse_and_box(data).map(Self::PaymentIntentProcessing);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.requires_action" {
            return parse_and_box(data).map(Self::PaymentIntentRequiresAction);
        }
        #[cfg(feature = "payment_intent")]
        if typ == "payment_intent.succeeded" {
            return parse_and_box(data).map(Self::PaymentIntentSucceeded);
        }
        #[cfg(feature = "payment_link")]
        if typ == "payment_link.created" {
            return parse_and_box(data).map(Self::PaymentLinkCreated);
        }
        #[cfg(feature = "payment_link")]
        if typ == "payment_link.updated" {
            return parse_and_box(data).map(Self::PaymentLinkUpdated);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.attached" {
            return parse_and_box(data).map(Self::PaymentMethodAttached);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.automatically_updated" {
            return parse_and_box(data).map(Self::PaymentMethodAutomaticallyUpdated);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.detached" {
            return parse_and_box(data).map(Self::PaymentMethodDetached);
        }
        #[cfg(feature = "payment_method")]
        if typ == "payment_method.updated" {
            return parse_and_box(data).map(Self::PaymentMethodUpdated);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.canceled" {
            return parse_and_box(data).map(Self::PayoutCanceled);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.created" {
            return parse_and_box(data).map(Self::PayoutCreated);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.failed" {
            return parse_and_box(data).map(Self::PayoutFailed);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.paid" {
            return parse_and_box(data).map(Self::PayoutPaid);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.reconciliation_completed" {
            return parse_and_box(data).map(Self::PayoutReconciliationCompleted);
        }
        #[cfg(feature = "payout")]
        if typ == "payout.updated" {
            return parse_and_box(data).map(Self::PayoutUpdated);
        }
        #[cfg(feature = "person")]
        if typ == "person.created" {
            return parse_and_box(data).map(Self::PersonCreated);
        }
        #[cfg(feature = "person")]
        if typ == "person.deleted" {
            return parse_and_box(data).map(Self::PersonDeleted);
        }
        #[cfg(feature = "person")]
        if typ == "person.updated" {
            return parse_and_box(data).map(Self::PersonUpdated);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.created" {
            return parse_and_box(data).map(Self::PlanCreated);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.deleted" {
            return parse_and_box(data).map(Self::PlanDeleted);
        }
        #[cfg(feature = "plan")]
        if typ == "plan.updated" {
            return parse_and_box(data).map(Self::PlanUpdated);
        }
        #[cfg(feature = "price")]
        if typ == "price.created" {
            return parse_and_box(data).map(Self::PriceCreated);
        }
        #[cfg(feature = "price")]
        if typ == "price.deleted" {
            return parse_and_box(data).map(Self::PriceDeleted);
        }
        #[cfg(feature = "price")]
        if typ == "price.updated" {
            return parse_and_box(data).map(Self::PriceUpdated);
        }
        #[cfg(feature = "product")]
        if typ == "product.created" {
            return parse_and_box(data).map(Self::ProductCreated);
        }
        #[cfg(feature = "product")]
        if typ == "product.deleted" {
            return parse_and_box(data).map(Self::ProductDeleted);
        }
        #[cfg(feature = "product")]
        if typ == "product.updated" {
            return parse_and_box(data).map(Self::ProductUpdated);
        }
        #[cfg(feature = "promotion_code")]
        if typ == "promotion_code.created" {
            return parse_and_box(data).map(Self::PromotionCodeCreated);
        }
        #[cfg(feature = "promotion_code")]
        if typ == "promotion_code.updated" {
            return parse_and_box(data).map(Self::PromotionCodeUpdated);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.accepted" {
            return parse_and_box(data).map(Self::QuoteAccepted);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.canceled" {
            return parse_and_box(data).map(Self::QuoteCanceled);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.created" {
            return parse_and_box(data).map(Self::QuoteCreated);
        }
        #[cfg(feature = "quote")]
        if typ == "quote.finalized" {
            return parse_and_box(data).map(Self::QuoteFinalized);
        }
        #[cfg(feature = "radar_early_fraud_warning")]
        if typ == "radar.early_fraud_warning.created" {
            return parse_and_box(data).map(Self::RadarEarlyFraudWarningCreated);
        }
        #[cfg(feature = "radar_early_fraud_warning")]
        if typ == "radar.early_fraud_warning.updated" {
            return parse_and_box(data).map(Self::RadarEarlyFraudWarningUpdated);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.created" {
            return parse_and_box(data).map(Self::RefundCreated);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.failed" {
            return parse_and_box(data).map(Self::RefundFailed);
        }
        #[cfg(feature = "refund")]
        if typ == "refund.updated" {
            return parse_and_box(data).map(Self::RefundUpdated);
        }
        #[cfg(feature = "reporting_report_run")]
        if typ == "reporting.report_run.failed" {
            return parse_and_box(data).map(Self::ReportingReportRunFailed);
        }
        #[cfg(feature = "reporting_report_run")]
        if typ == "reporting.report_run.succeeded" {
            return parse_and_box(data).map(Self::ReportingReportRunSucceeded);
        }
        #[cfg(feature = "reporting_report_type")]
        if typ == "reporting.report_type.updated" {
            return parse_and_box(data).map(Self::ReportingReportTypeUpdated);
        }
        #[cfg(feature = "reserve_hold")]
        if typ == "reserve.hold.created" {
            return parse_and_box(data).map(Self::ReserveHoldCreated);
        }
        #[cfg(feature = "reserve_hold")]
        if typ == "reserve.hold.updated" {
            return parse_and_box(data).map(Self::ReserveHoldUpdated);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.created" {
            return parse_and_box(data).map(Self::ReservePlanCreated);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.disabled" {
            return parse_and_box(data).map(Self::ReservePlanDisabled);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.expired" {
            return parse_and_box(data).map(Self::ReservePlanExpired);
        }
        #[cfg(feature = "reserve_plan")]
        if typ == "reserve.plan.updated" {
            return parse_and_box(data).map(Self::ReservePlanUpdated);
        }
        #[cfg(feature = "reserve_release")]
        if typ == "reserve.release.created" {
            return parse_and_box(data).map(Self::ReserveReleaseCreated);
        }
        #[cfg(feature = "review")]
        if typ == "review.closed" {
            return parse_and_box(data).map(Self::ReviewClosed);
        }
        #[cfg(feature = "review")]
        if typ == "review.opened" {
            return parse_and_box(data).map(Self::ReviewOpened);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.canceled" {
            return parse_and_box(data).map(Self::SetupIntentCanceled);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.created" {
            return parse_and_box(data).map(Self::SetupIntentCreated);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.requires_action" {
            return parse_and_box(data).map(Self::SetupIntentRequiresAction);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.setup_failed" {
            return parse_and_box(data).map(Self::SetupIntentSetupFailed);
        }
        #[cfg(feature = "setup_intent")]
        if typ == "setup_intent.succeeded" {
            return parse_and_box(data).map(Self::SetupIntentSucceeded);
        }
        #[cfg(feature = "scheduled_query_run")]
        if typ == "sigma.scheduled_query_run.created" {
            return parse_and_box(data).map(Self::SigmaScheduledQueryRunCreated);
        }
        #[cfg(feature = "source")]
        if typ == "source.canceled" {
            return parse_and_box(data).map(Self::SourceCanceled);
        }
        #[cfg(feature = "source")]
        if typ == "source.chargeable" {
            return parse_and_box(data).map(Self::SourceChargeable);
        }
        #[cfg(feature = "source")]
        if typ == "source.failed" {
            return parse_and_box(data).map(Self::SourceFailed);
        }
        #[cfg(feature = "source_mandate_notification")]
        if typ == "source.mandate_notification" {
            return parse_and_box(data).map(Self::SourceMandateNotification);
        }
        #[cfg(feature = "source")]
        if typ == "source.refund_attributes_required" {
            return parse_and_box(data).map(Self::SourceRefundAttributesRequired);
        }
        #[cfg(feature = "source_transaction")]
        if typ == "source.transaction.created" {
            return parse_and_box(data).map(Self::SourceTransactionCreated);
        }
        #[cfg(feature = "source_transaction")]
        if typ == "source.transaction.updated" {
            return parse_and_box(data).map(Self::SourceTransactionUpdated);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.aborted" {
            return parse_and_box(data).map(Self::SubscriptionScheduleAborted);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.canceled" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCanceled);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.completed" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCompleted);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.created" {
            return parse_and_box(data).map(Self::SubscriptionScheduleCreated);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.expiring" {
            return parse_and_box(data).map(Self::SubscriptionScheduleExpiring);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.released" {
            return parse_and_box(data).map(Self::SubscriptionScheduleReleased);
        }
        #[cfg(feature = "subscription_schedule")]
        if typ == "subscription_schedule.updated" {
            return parse_and_box(data).map(Self::SubscriptionScheduleUpdated);
        }
        #[cfg(feature = "tax_settings")]
        if typ == "tax.settings.updated" {
            return parse_and_box(data).map(Self::TaxSettingsUpdated);
        }
        #[cfg(feature = "tax_rate")]
        if typ == "tax_rate.created" {
            return parse_and_box(data).map(Self::TaxRateCreated);
        }
        #[cfg(feature = "tax_rate")]
        if typ == "tax_rate.updated" {
            return parse_and_box(data).map(Self::TaxRateUpdated);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_failed" {
            return parse_and_box(data).map(Self::TerminalReaderActionFailed);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_succeeded" {
            return parse_and_box(data).map(Self::TerminalReaderActionSucceeded);
        }
        #[cfg(feature = "terminal_reader")]
        if typ == "terminal.reader.action_updated" {
            return parse_and_box(data).map(Self::TerminalReaderActionUpdated);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.advancing" {
            return parse_and_box(data).map(Self::TestHelpersTestClockAdvancing);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.created" {
            return parse_and_box(data).map(Self::TestHelpersTestClockCreated);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.deleted" {
            return parse_and_box(data).map(Self::TestHelpersTestClockDeleted);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.internal_failure" {
            return parse_and_box(data).map(Self::TestHelpersTestClockInternalFailure);
        }
        #[cfg(feature = "test_helpers_test_clock")]
        if typ == "test_helpers.test_clock.ready" {
            return parse_and_box(data).map(Self::TestHelpersTestClockReady);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.canceled" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationCanceled);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.challenge_started" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationChallengeStarted);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.errored" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationErrored);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.failed" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationFailed);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.requires_challenge" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationRequiresChallenge);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.requires_submission" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationRequiresSubmission);
        }
        #[cfg(feature = "three_d_secure_authentication")]
        if typ == "three_d_secure.authentication.succeeded" {
            return parse_and_box(data).map(Self::ThreeDSecureAuthenticationSucceeded);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.canceled" {
            return parse_and_box(data).map(Self::TopupCanceled);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.created" {
            return parse_and_box(data).map(Self::TopupCreated);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.failed" {
            return parse_and_box(data).map(Self::TopupFailed);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.reversed" {
            return parse_and_box(data).map(Self::TopupReversed);
        }
        #[cfg(feature = "topup")]
        if typ == "topup.succeeded" {
            return parse_and_box(data).map(Self::TopupSucceeded);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.created" {
            return parse_and_box(data).map(Self::TransferCreated);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.reversed" {
            return parse_and_box(data).map(Self::TransferReversed);
        }
        #[cfg(feature = "transfer")]
        if typ == "transfer.updated" {
            return parse_and_box(data).map(Self::TransferUpdated);
        }
        #[cfg(feature = "treasury_credit_reversal")]
        if typ == "treasury.credit_reversal.created" {
            return parse_and_box(data).map(Self::TreasuryCreditReversalCreated);
        }
        #[cfg(feature = "treasury_credit_reversal")]
        if typ == "treasury.credit_reversal.posted" {
            return parse_and_box(data).map(Self::TreasuryCreditReversalPosted);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.completed" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalCompleted);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.created" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalCreated);
        }
        #[cfg(feature = "treasury_debit_reversal")]
        if typ == "treasury.debit_reversal.initial_credit_granted" {
            return parse_and_box(data).map(Self::TreasuryDebitReversalInitialCreditGranted);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.closed" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountClosed);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.created" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountCreated);
        }
        #[cfg(feature = "treasury_financial_account")]
        if typ == "treasury.financial_account.features_status_updated" {
            return parse_and_box(data).map(Self::TreasuryFinancialAccountFeaturesStatusUpdated);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.canceled" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferCanceled);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.created" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferCreated);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.failed" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferFailed);
        }
        #[cfg(feature = "treasury_inbound_transfer")]
        if typ == "treasury.inbound_transfer.succeeded" {
            return parse_and_box(data).map(Self::TreasuryInboundTransferSucceeded);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.canceled" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentCanceled);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.created" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentCreated);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.expected_arrival_date_updated" {
            return parse_and_box(data)
                .map(Self::TreasuryOutboundPaymentExpectedArrivalDateUpdated);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.failed" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentFailed);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.posted" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentPosted);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.returned" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentReturned);
        }
        #[cfg(feature = "treasury_outbound_payment")]
        if typ == "treasury.outbound_payment.tracking_details_updated" {
            return parse_and_box(data).map(Self::TreasuryOutboundPaymentTrackingDetailsUpdated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.canceled" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferCanceled);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.created" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferCreated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.expected_arrival_date_updated" {
            return parse_and_box(data)
                .map(Self::TreasuryOutboundTransferExpectedArrivalDateUpdated);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.failed" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferFailed);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.posted" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferPosted);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.returned" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferReturned);
        }
        #[cfg(feature = "treasury_outbound_transfer")]
        if typ == "treasury.outbound_transfer.tracking_details_updated" {
            return parse_and_box(data).map(Self::TreasuryOutboundTransferTrackingDetailsUpdated);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.created" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditCreated);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.failed" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditFailed);
        }
        #[cfg(feature = "treasury_received_credit")]
        if typ == "treasury.received_credit.succeeded" {
            return parse_and_box(data).map(Self::TreasuryReceivedCreditSucceeded);
        }
        #[cfg(feature = "treasury_received_debit")]
        if typ == "treasury.received_debit.created" {
            return parse_and_box(data).map(Self::TreasuryReceivedDebitCreated);
        }

        miniserde::json::from_str(&data.to_string()).map(Self::Unknown).map_err(|e| e.to_string())
    }
}
