use stripe_connect::ExternalAccount;
use stripe_core::{Event, PaymentSource};
use stripe_payment::DeletedPaymentSource;

fn main() {
    let input = std::env::args().nth(1).unwrap_or_else(|| "{}".into());

    let payment_source: Option<PaymentSource> = miniserde::json::from_str(&input).ok();
    let deleted_source: Option<DeletedPaymentSource> = miniserde::json::from_str(&input).ok();
    let external_account: Option<ExternalAccount> = miniserde::json::from_str(&input).ok();
    let event: Option<Event> = miniserde::json::from_str(&input).ok();

    std::hint::black_box((payment_source, deleted_source, external_account, event));
}
