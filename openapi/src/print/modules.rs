use std::fmt::Write;

use indexmap::IndexMap;
use indoc::formatdoc;

use super::PrintContext;
use super::utils::write_top_level_doc_comment;
use crate::crates::{Crate, CrateConfig};
use crate::output::GeneratedWorkspace;
use crate::place::item_layout::SourceFile;

/// Write the root of every crate and the `mod.rs` of every folder, which declare
/// the files that items are written to and export what is in them.
pub fn write_modules(
    context: PrintContext<'_>,
    api_version: &str,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let PrintContext { definitions, layout, config } = context;
    let mut roots =
        config.all().map(|krate| (krate, crate_header(krate, config))).collect::<IndexMap<_, _>>();

    for (&id, component) in &definitions.rust.components {
        let module = definitions.names.module(id);
        let placement = layout.component(id);
        let mut folder = String::new();
        if component.model.is_some() {
            let location = layout.file(SourceFile::ComponentTypes(id));
            let gate = context.gate(&location.gate);
            let exports = if location.module.len() > 1 {
                let _ = write!(folder, "{gate}pub(crate) mod types;");
                format!("{gate}pub use {module}::types::*;")
            } else {
                format!(
                    "{gate}#[doc(hidden)]\npub mod {module};\n{gate}#[doc(inline)]\npub use {module}::*;"
                )
            };
            roots[&placement.types_crate].push_str(&exports);
            // Keep the types available from the crates that the component belongs to.
            let types_crate = placement.types_crate.lib_name();
            for krate in placement.reexported_from() {
                roots[&krate].push_str(&format!("{gate}pub use {types_crate}::{module}::*;"));
            }
        }
        if !component.requests.is_empty() {
            let request_crate = placement.request_crate();
            roots[&request_crate].push_str(&format!("pub mod {module};"));
            let gate = context.gate(&layout.file(SourceFile::ComponentRequests(id)).gate);
            let _ = write!(folder, "{gate}mod requests;\n{gate}pub use requests::*;\n");
            output.write(request_crate.get_path().join(&module).join("mod.rs"), folder)?;
        }
        if let Some(id_type) = component.id_type {
            let shared = Crate::SHARED.lib_name();
            let ident = definitions.names.item(id_type);
            for krate in placement.owners.iter().filter(|&&krate| krate != Crate::SHARED) {
                roots[krate].push_str(&format!("pub use {shared}::{ident};"));
            }
        }
    }
    roots[&Crate::SHARED].push_str("mod ids; pub use ids::*;");
    for item in definitions.rust.overrides() {
        let module = &layout.file(SourceFile::SharedOverride(item)).module[0];
        let ident = definitions.names.item(item);
        roots[&Crate::SHARED].push_str(&format!("pub mod {module}; pub use {module}::{ident};"));
    }

    roots[&Crate::SHARED].push_str("pub mod version;");
    let version = api_version.replace(['-', '.'], "_");
    output.write(
        Crate::SHARED.get_path().join("version.rs"),
        format!("pub const VERSION: crate::ApiVersion = crate::ApiVersion::V{version};"),
    )?;

    let webhooks = layout.file(SourceFile::Webhooks).path();
    for resource in layout.event_payloads() {
        let module = definitions.names.module(resource);
        let gate = context.gate(&layout.file(SourceFile::EventPayloads(resource)).gate);
        output.append(&webhooks, format!("{gate}mod {module};\n{gate}pub use {module}::*;"));
    }

    for (krate, root) in roots {
        output.write(krate.get_path_to_mod(), root)?;
    }
    Ok(())
}

fn crate_header(krate: Crate, config: &CrateConfig) -> String {
    let lib_name = krate.lib_name();
    let doc_comment = write_top_level_doc_comment(config.doc_comment(krate));
    // 1. Without this recursion limit increase, `cargo doc` fails
    // 2. The `extern` allows generated code to use absolute paths starting with the crate name instead of `crate`
    // 3. Allow some warnings that are not currently fixed, but could be.
    formatdoc! {
        r#"
        #![recursion_limit = "256"]
        #![deny(clippy::large_stack_frames)]
        #![allow(clippy::large_enum_variant)]
        #![allow(rustdoc::broken_intra_doc_links)]
        #![allow(rustdoc::invalid_html_tags)]
        #![allow(non_camel_case_types)]

        {doc_comment}
        extern crate self as {lib_name};

        miniserde::make_place!(Place);
        "#
    }
}
