use futures_util::TryStreamExt;
use stripe::{
    Client, charge, customer, invoice, payment_intent, payment_method, price, product, refund,
    setup_intent, subscription,
};

#[allow(clippy::large_stack_frames, reason = "Compile-only workload")]
#[tokio::main]
async fn main() -> Result<(), stripe::StripeError> {
    let Ok(key) = std::env::var("STRIPE_SECRET_KEY") else { return Ok(()) };
    let client = Client::new(key);

    let made = customer::CreateCustomer::new().email("a@b.c").send(&client).await?;
    let found = customer::RetrieveCustomer::new(made.id.as_str()).send(&client).await?;
    println!("{}", matches!(found, customer::RetrieveCustomerReturned::Customer(_)));

    let charge = charge::RetrieveCharge::new("ch_1")
        .expand(["customer".into(), "payment_intent".into()])
        .send(&client)
        .await?;
    if let Some(customer) = charge.customer.as_ref().and_then(|c| c.object()) {
        println!("{:?}", customer?.email);
    }
    if let Some(intent) = charge.payment_intent.as_ref().and_then(|p| p.object()) {
        println!("{}", intent?.amount);
    }
    let intent = payment_intent::RetrievePaymentIntent::new("pi_1")
        .expand(["payment_method".into()])
        .send(&client)
        .await?;
    if let Some(method) = intent.payment_method.as_ref().and_then(|m| m.object()) {
        println!("{}", method?.id);
    }
    let invoice =
        invoice::RetrieveInvoice::new("in_1").expand(["customer".into()]).send(&client).await?;
    if let Some(customer) = invoice.customer.as_ref().and_then(|c| c.object()) {
        println!("{:?}", customer?.name);
    }

    println!("{}", setup_intent::RetrieveSetupIntent::new("seti_1").send(&client).await?.id);
    println!("{}", refund::RetrieveRefund::new("re_1").send(&client).await?.id);
    println!("{}", price::RetrievePrice::new("price_1").send(&client).await?.id);
    println!("{}", product::RetrieveProduct::new("prod_1").send(&client).await?.id);
    println!("{}", payment_method::RetrievePaymentMethod::new("pm_1").send(&client).await?.id);

    let mut subscriptions = subscription::ListSubscription::new().paginate().stream(&client);
    while let Some(subscription) = subscriptions.try_next().await? {
        println!("{}", subscription.id);
    }
    Ok(())
}
