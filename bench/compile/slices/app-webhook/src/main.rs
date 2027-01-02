use stripe_webhook::{EventObject, Webhook};

fn main() {
    let payload = std::env::args().nth(1).unwrap_or_default();
    let signature = std::env::args().nth(2).unwrap_or_default();
    let Ok(event) = Webhook::construct_event(&payload, &signature, "whsec") else { return };
    if let EventObject::CheckoutSessionCompleted(session) = event.data.object {
        println!("{}", session.id);
    }
}
