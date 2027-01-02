#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![recursion_limit = "256"]
//! This crate provides Rust bindings for handling [Stripe webhook events](https://stripe.com/docs/webhooks).
//!
//! Each resource with events has a feature, such as `charge`, which provides the events that
//! contain it. The docs of each [`EventObject`] say which one it needs, and any other event is
//! [`EventObject::Unknown`]. The features have the same names as in `async-stripe`, which exports
//! this crate as `stripe::webhook` if its `webhook` feature is enabled. Depend on this crate
//! instead if you only receive events, to avoid compiling requests and an HTTP client. You can
//! also depend on both, and enable resources only on this crate if you only receive their events.
//! The types are the same in both.
//!
//! Please see the associated examples for basic usage with
//! [axum](https://github.com/tokio-rs/axum), [actix-web](https://github.com/actix/actix-web),
//! and [rocket](https://rocket.rs/)
mod error;
mod generated;
mod webhook;

pub use error::WebhookError;
pub use generated::*;
pub use miniserde::json::Value as JsonValue;
pub use stripe_shared::NotificationEventRequest;
pub use stripe_shared::event::EventType;
pub use stripe_types::{Currency, ExpandError, Expandable, ExpandsTo, List, Object, Timestamp};
pub use webhook::{Event, EventData, EventObjectType, Webhook};

include!("generated/exports.rs");
