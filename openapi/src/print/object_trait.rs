use std::fmt::Write;

use indoc::writedoc;

use super::{FilePrinter, STRIPE_TYPES};
use crate::component_catalog::ComponentId;
use crate::rust_api::{ComponentUnion, RustItemKind};

impl FilePrinter<'_> {
    /// Implement `Object` for a component's model, if it has an ID.
    pub(super) fn write_object_impl(&self, component: ComponentId, out: &mut String) {
        let model = self.definitions.rust.component(component).model;
        let ident = self.component_name(component);
        let (id_type, id, into_id) = match &self.definitions.rust.item(model).kind {
            RustItemKind::ComponentUnion(options) => {
                let ComponentUnion::Tagged(variants) = options else {
                    unreachable!("`check_object_impls` requires models to be tagged");
                };
                let arms = |method: &str| {
                    variants.iter().fold(String::new(), |mut arms, (_, variant)| {
                        let _ = writeln!(arms, "Self::{}(v) => v.id.{method}(),", variant.ident);
                        arms
                    })
                };
                (
                    "smol_str::SmolStr".to_owned(),
                    format!("match self {{\n{}\n}}", arms("inner")),
                    format!("match self {{\n{}\n}}", arms("into_inner")),
                )
            }
            _ => match self.definitions.rust.id_field(model) {
                Some(field) => {
                    let value = format!("self.{}", field.ident);
                    (self.typ(&field.typ), format!("&{value}"), value)
                }
                None => return,
            },
        };
        let _ = writedoc!(
            out,
            r#"
            impl {STRIPE_TYPES}::Object for {ident} {{
                type Id = {id_type};
                fn id(&self) -> &Self::Id {{
                    {id}
                }}

                fn into_id(self) -> Self::Id {{
                    {into_id}
                }}
            }}
            "#
        );
    }
}
