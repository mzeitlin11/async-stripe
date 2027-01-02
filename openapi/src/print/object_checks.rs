use std::fmt::Write;

use indoc::formatdoc;

use super::PrintContext;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;
use crate::rust_api::RustItemKind;

/// Write tests that every tagged component can be deserialized.
pub fn write_object_checks(
    PrintContext { definitions, layout, .. }: PrintContext<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let mut checks = String::new();
    for (&id, component) in &definitions.rust.components {
        let model = component.model.map(|model| &definitions.rust.item(model).kind);
        if !matches!(model, Some(RustItemKind::Struct { object_tag: Some(_), .. })) {
            continue;
        }
        let krate = layout.component(id).owners.first().copied().unwrap_or(Crate::SHARED);
        let ident = definitions.names.component(id);
        let import_path = format!("{}::{ident}", krate.lib_name());
        let _ =
            writeln!(checks, r#"check_object::<{import_path}>(resources, "{}");"#, component.name);
    }
    let content = formatdoc! {
        r#"
        use crate::deserialization_fixture::check_object;

        pub fn check_fixtures(resources: &serde_json::Value) {{
            {checks}
        }}
        "#
    };

    output.write("tests/mod.rs", content)
}
