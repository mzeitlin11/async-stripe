#[cfg(feature = "invoice_rendering_template")]
mod requests;
#[cfg(feature = "__invoice_rendering_template_types")]
pub(crate) mod types;
#[cfg(feature = "invoice_rendering_template")]
pub use requests::*;
