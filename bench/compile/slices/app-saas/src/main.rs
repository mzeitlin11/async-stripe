use stripe::webhook::{EventObject, Webhook};
use stripe::{CheckoutSessionMode, Client, billing_portal_session, checkout_session, customer};

fn webhook(payload: &str, signature: &str) {
    let Ok(event) = Webhook::construct_event(payload, signature, "whsec") else { return };
    match event.data.object {
        EventObject::CheckoutSessionCompleted(session) => println!("{}", session.id),
        EventObject::InvoicePaid(invoice) => println!("{:?} {}", invoice.id, invoice.amount_paid),
        EventObject::CustomerSubscriptionUpdated(subscription) => {
            println!("{} {}", subscription.id, subscription.status)
        }
        EventObject::CustomerSubscriptionDeleted(subscription) => println!("{}", subscription.id),
        _ => {}
    }
}

#[tokio::main]
async fn main() -> Result<(), stripe::StripeError> {
    let Ok(key) = std::env::var("STRIPE_SECRET_KEY") else { return Ok(()) };
    let client = Client::new(key);
    let made = customer::CreateCustomer::new().email("a@b.c").send(&client).await?;
    let found = customer::RetrieveCustomer::new(made.id.as_str()).send(&client).await?;
    println!("{}", matches!(found, customer::RetrieveCustomerReturned::Customer(_)));
    let session = checkout_session::CreateCheckoutSession::new()
        .customer(made.id.as_str())
        .success_url("https://a.b")
        .mode(CheckoutSessionMode::Subscription)
        .send(&client)
        .await?;
    println!("{:?}", session.url);
    let session = checkout_session::RetrieveCheckoutSession::new(session.id.as_str())
        .expand(["subscription".into()])
        .send(&client)
        .await?;
    if let Some(subscription) = session.subscription.as_ref().and_then(|s| s.object()) {
        println!("{}", subscription?.status);
    }
    let portal = billing_portal_session::CreateBillingPortalSession::new()
        .customer(made.id.as_str())
        .send(&client)
        .await?;
    println!("{}", portal.url);
    if let Some(body) = std::env::args().nth(1) {
        webhook(&body, "")
    }
    Ok(())
}
