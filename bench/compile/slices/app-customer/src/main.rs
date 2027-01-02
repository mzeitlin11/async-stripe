use stripe::{Client, customer};

#[tokio::main]
async fn main() -> Result<(), stripe::StripeError> {
    let Ok(key) = std::env::var("STRIPE_SECRET_KEY") else { return Ok(()) };
    let client = Client::new(key);
    let made = customer::CreateCustomer::new().email("a@b.c").send(&client).await?;
    let found = customer::RetrieveCustomer::new(made.id.as_str()).send(&client).await?;
    println!("{}", matches!(found, customer::RetrieveCustomerReturned::Customer(_)));
    Ok(())
}
