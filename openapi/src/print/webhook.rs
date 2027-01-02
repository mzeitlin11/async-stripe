use std::fmt::Write;

use indoc::writedoc;

use super::{FilePrinter, PrintContext, write_derives, write_redacted_debug_impl};
use crate::analyze::Traits;
use crate::output::GeneratedWorkspace;
use crate::place::features::event_gate;
use crate::place::item_layout::SourceFile;
use crate::print::utils::write_doc_comment;
use crate::rust_api::EventVariant;

pub fn write_webhooks(
    context: PrintContext<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let printer = FilePrinter { context, file: SourceFile::Webhooks };
    let mut out = String::new();
    let mut enum_body = String::new();
    let mut match_inner = String::new();
    let mut match_inner_serde = String::new();
    let definitions = context.definitions;
    let mut table = String::from(
        "Each webhook event needs the feature of the resource it contains.\n\n| Event | Variant of `EventObject` | Feature |\n|---|---|---|\n",
    );
    for event in &definitions.rust.events {
        let EventVariant { ident, event_type, docs, payload, resource } = event;
        let gate = context.gate(&event_gate(event));
        // The compiler does not say which feature a missing variant needs
        let (feature, needs) = match resource.map(|id| definitions.names.module(id)) {
            Some(name) => (format!("`{name}`"), format!("Requires the `{name}` feature.")),
            None => ("always available".to_owned(), "Always available.".to_owned()),
        };
        let _ = writeln!(table, "| `{event_type}` | `{ident}` | {feature} |");

        let docs = write_doc_comment(&format!("{docs}\n\n{needs}"), 1);
        let payload = printer.typ(payload);
        let _ = writeln!(enum_body, "{docs}{gate}{ident}({payload}),");
        for out in [&mut match_inner, &mut match_inner_serde] {
            let _ = writeln!(
                out,
                r#"{gate}if typ == "{event_type}" {{ return parse_and_box(data).map(Self::{ident}); }}"#
            );
        }
    }
    let _ = writedoc! {enum_body, r#"
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(with = "stripe_types::with_serde_json")
    )]
    /// The JSON of an event that this version does not know about, or that needs a feature
    /// which is not enabled. The docs of the other variants say which one they need.
    Unknown(miniserde::json::Value),
    "#};

    write_derives(Traits { copy: false, eq: false }, true, &mut out);
    let _ = writedoc! {out, r#"
    #[cfg_attr(feature = "serialize", derive(serde::Serialize))]
    #[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
    #[cfg_attr(any(feature = "serialize", feature = "deserialize"), serde(untagged))]
    #[non_exhaustive]
    /// The event data for a webhook event. If a variant is missing, enable the feature of the
    /// resource it contains.
    pub enum EventObject {{
        {enum_body}
    }}
    "#};
    write_redacted_debug_impl(&mut out, "EventObject");

    let _ = writedoc! {out, r#"
    // Without any resource enabled, every event is unknown
    #[allow(dead_code, unused_variables)]
    impl EventObject {{
        #[inline(never)]
        pub(crate) fn from_raw_data(typ: &str, data: miniserde::json::Value) -> Option<Self> {{
            use stripe_types::miniserde_helpers::FromValueOpt;

            // Keep parsing temporaries out of the dispatcher frame. Inlining this
            // helper accumulates large stack slots across branches in debug builds.
            #[inline(never)]
            fn parse_and_box<T: FromValueOpt>(data: miniserde::json::Value) -> Option<Box<T>> {{
                FromValueOpt::from_value(data).map(Box::new)
            }}

            {match_inner}

            Some(Self::Unknown(data))
        }}

        #[cfg(feature = "deserialize")]
        #[inline(never)]
        pub(crate) fn from_json_value(typ: &str, data: serde_json::Value) -> Result<Self, String> {{
            // Keep parsing temporaries out of the dispatcher frame. Inlining this
            // helper accumulates large stack slots across branches in debug builds.
            #[inline(never)]
            fn parse_and_box<T: serde::de::DeserializeOwned>(data: serde_json::Value) -> Result<Box<T>, String> {{
                use serde::de::IntoDeserializer;
                let deserializer = data.into_deserializer();
                #[cfg(feature = "detailed-errors")]
                {{
                serde_path_to_error::deserialize(deserializer).map(Box::new).map_err(|e| e.to_string())
                }}
                #[cfg(not(feature = "detailed-errors"))]
                {{
                T::deserialize(deserializer).map(Box::new).map_err(|e| e.to_string())
                }}
            }}

            {match_inner_serde}

            miniserde::json::from_str(&data.to_string()).map(Self::Unknown).map_err(|e| e.to_string())
        }}
    }}
    "#};

    output.append(context.layout.file(printer.file).path(), out);
    output.write("webhook_events.md", table)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn events_need_the_feature_of_their_payload() {
        let either = || json!({ "anyOf": [reference("charge"), reference("event")] });
        let output = TestSpec::new()
            .component("part", "core", json!({ "id": id() }))
            .component("charge", "core", json!({ "id": id() }))
            .component("event", "core", json!({ "id": id() }))
            .event("charge.made", reference("charge"))
            .event("event.made", reference("event"))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .event("charge.part.made", either())
            .request(
                "part",
                "get",
                "list",
                "/v1/charges/{charge}/parts",
                json!({}),
                reference("part"),
            )
            .codegen()
            .print_workspace()
            .unwrap();
        let file = output.contents("async-stripe-webhook/mod.rs").unwrap();
        let file = std::str::from_utf8(file).unwrap();
        let gate = "#[cfg(feature = \"charge\")]\n";
        assert!(file.contains(&format!("{gate}ChargeMade(Box<stripe_core::Charge>)")));
        assert!(file.contains(&format!("{gate}if typ == \"charge.made\"")));
        // One of several components, so this is from the URL that the event is named after
        assert!(file.contains("#[cfg(feature = \"part\")]\nChargePartMade(Box<ChargePartMade>)"));
        assert!(output.contents("async-stripe-webhook/part.rs").is_some());
        // Even if the type is always available
        assert!(file.contains("#[cfg(feature = \"event\")]\nEventMade(Box<stripe_shared::Event>)"));
    }
}
