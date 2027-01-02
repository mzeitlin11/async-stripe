# async-stripe

![CI](https://github.com/arlyon/async-stripe/workflows/CI/badge.svg)
[![async-stripe on crates.io](https://img.shields.io/crates/v/async-stripe.svg)](https://crates.io/crates/async-stripe)
[![async-stripe  on docs.rs](https://docs.rs/async-stripe/badge.svg)](https://docs.rs/async-stripe)

A convenient, performant, and strongly-typed Rust library for the Stripe
HTTP API.

This library provides asynchronous bindings for the entire Stripe API
surface. It's generated directly from Stripe's official OpenAPI
specification and is **updated weekly via CI** to ensure it's always
up-to-date with the latest API changes.

## 📚 Documentation

For comprehensive guides, tutorials, and API documentation, visit:

- **[async-stripe Documentation Site](https://payments.arlyon.dev/docs)** - Complete guides on working with expandable fields, error handling, webhooks, testing, and more
- **[API Reference on docs.rs](https://docs.rs/async-stripe)** - Full API documentation for all types and methods
- **[Examples](https://github.com/arlyon/async-stripe/tree/master/examples)** - Real-world examples for common Stripe operations

## ✨ Key Features

- **Complete & Current API Coverage**: Generated from the official
  Stripe OpenAPI spec for maximum coverage and correctness. Our CI runs
  weekly to pull in the latest API definitions.

- **Asynchronous & Performant**: Built with async Rust for high
  performance. Uses `miniserde` for blazing-fast deserialization,
  keeping your binary sizes small and compile times fast.

- **Modular by Design**: Each resource in the API has its own feature, so
  you only compile what you need, further reducing bloat.

- **Ergonomic API**: A fluent, builder-style API for constructing
  requests that is easy to use and discover.

- **Flexible HTTP Clients**: Supports `tokio` and `async-std` runtimes
  with `native-tls` and `rustls` backends.

## 🚀 Quick Start

Here's a quick example of how to create a new Stripe Customer.

**1. Add dependencies to your `Cargo.toml`:**

Enable a feature for each resource you want to use (e.g., `customer`
for customers).

```toml
[dependencies]
async-stripe = { version = "=1.0.0-rc.5", features = ["customer"] }
tokio = { version = "1", features = ["full"] }
```

**2. Create a Customer:**

The new API uses a builder pattern that flows naturally from request
creation to sending.

```rust
use stripe::Client;
use stripe::customer::CreateCustomer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize the client
    let secret_key = std::env::var("STRIPE_SECRET_KEY").expect("Missing STRIPE_SECRET_KEY in env");
    let client = Client::new(secret_key);

    // 2. Create a customer using the builder pattern
    let customer = CreateCustomer::new()
        .name("Alexander Lyon")
        .email("test@async-stripe.com")
        .description("A fake customer that is used to illustrate the examples in async-stripe.")
        .metadata([(String::from("async-stripe"), String::from("true"))])
        .send(&client)
        .await?;

    println!("Successfully created customer: {} ({})", customer.name.unwrap_or_default(), customer.id);

    Ok(())
}
```

## How It Works

### Code Generation

`async-stripe` achieves its vast API coverage and stays current by
generating Rust code directly from the [official Stripe OpenAPI
specification](https://github.com/stripe/openapi "null"). A CI job runs
weekly to fetch the latest spec, regenerate the code, and open a pull
request. This ensures that new Stripe features and updates are available
in the library almost immediately.

### Performance: `serde` and `miniserde`

The Stripe API has a massive surface area, and the code generation
process creates a very large number of types. Using `serde` for both
serialization and deserialization in previous versions resulted in
excessive codegen size and long compile times. To solve this,
`async-stripe` now uses a hybrid approach:

- **`serde`** is used for **serializing** request parameters you send to
  Stripe. Its flexibility and rich feature set make it ideal for
  building complex requests.

- **`miniserde`** is used for **deserializing** API responses from
  Stripe. It's a minimal, high-performance JSON library that
  significantly reduces compile times and final binary size compared to
  a full `serde` dependency.

If you need to use `serde::Deserialize` on the Stripe response types
within your own application, you can enable the `deserialize` feature.

### Features Instead of Everything

The Stripe API is extensive. To avoid long compile times, `async-stripe`
has a feature for each resource, such as `customer` or `payment_intent`,
and `full` enables all of them. The code for each area of the API is in
its own crate, like `async-stripe-core`, but `async-stripe` exports
everything, so you do not need to depend on those directly. They may
change in any release.

For every resource and its feature, see
[`crate_info.md`](crate_info.md) in the repository.

## Usage Guide

### 1. Choose Your HTTP Client

The core `async-stripe` crate provides the client. You must enable a
feature flag to select your desired async runtime and TLS backend.

| Feature Flag | Async Runtime | HTTP Client | TLS Backend |
|----|----|----|----|
| `default-tls` (Default) | `tokio` | `hyper` | `native-tls` |
| `rustls-tls-webpki-roots` | `tokio` | `hyper` | `rustls` (from `webpki-roots`) |
| `rustls-tls-native` | `tokio` | `hyper` | `rustls` (from native cert store) |
| `async-std-surf` | `async-std` | `surf` | `native-tls` |
| `blocking` | Sync (uses `tokio` internally) | `hyper` | Depends on active TLS feature |

### 2. Enable Resources

Enable the feature for each Stripe resource you want to interact with.
For example, to use `Customer` and `Charge` objects:

```toml
[dependencies]
async-stripe = { version = "...", features = ["customer", "charge"] }
```

### 3. Pagination

Listing resources is now more ergonomic. You can call `.paginate()`
directly on a `List*` request struct to get a stream of results.

```rust
use stripe::customer::ListCustomer;
use futures_util::TryStreamExt;

async fn run(client: &stripe::Client) -> Result<(), stripe::StripeError> {
    let mut stream = ListCustomer::new().paginate().stream(client);
    while let Some(customer) = stream.try_next().await? {
        println!("Got customer: {}", customer.id);
    }
    Ok(())
}
```

### 4. Handling Webhooks

Enable the `webhook` feature, along with those of the resources whose
events you handle. You can then match directly on the event object type.
See [`webhook_events.md`](webhook_events.md) for the feature that each
event needs. If the compiler cannot find a variant of `EventObject`, that
feature is missing. If you only handle webhooks, depend on
`async-stripe-webhook` instead, which has no HTTP client or requests. Its
features have the same names, but only resources with events have one.

If you make requests but only receive events for some resources, you can
depend on both crates to avoid compiling requests that you do not use. Leave
out the `webhook` feature, and enable every resource whose events you handle
on `async-stripe-webhook`:

```toml
async-stripe = { version = "...", features = ["checkout_session"] }
async-stripe-webhook = { version = "...", features = ["checkout_session", "invoice"] }
```

Import from `stripe_webhook` instead of `stripe::webhook` in that case. The
types are the same in both crates.

```rust
use stripe::webhook::{Event, EventObject, Webhook};

fn handle_webhook(payload: &str, sig: &str, secret: &str) {
    let event = Webhook::construct_event(payload, sig, secret).unwrap();
    match event.data.object {
        EventObject::CheckoutSessionCompleted(session) => {
            println!("Received checkout session completed webhook with id: {:?}", session.id);
        }
        _ => println!("Unknown event encountered in webhook: {:?}", event.type_),
    }
}
```

## Project Status

This library is actively maintained. The code is regenerated weekly to
ensure it never falls behind the official Stripe API.

We are working on setting up fully automated releases to `crates.io` to
coincide with the weekly updates. This will ensure you can depend on the
latest Stripe features as soon as they are available.

## Contributing

Contributions are welcome! Please see
[CONTRIBUTING.md](CONTRIBUTING.md)
for details on how to get started, run tests, and contribute to the code
generation process.

## License

This project is licensed under either of:

- Apache License, Version 2.0
  ([LICENSE-APACHE](LICENSE-APACHE)
  or http://www.apache.org/licenses/LICENSE-2.0)

- MIT license
  ([LICENSE-MIT](LICENSE-MIT) or
  http://opensource.org/licenses/MIT)

This project began as a fork of
[stripe-rs](https://github.com/wyyerd/stripe-rs), and we are
incredibly grateful for their foundational work.
