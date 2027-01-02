//! Writes every generated file. Only how things are written is decided here,
//! including how modules declare and export each other.

mod cargo_toml;
mod crate_table;
mod enums;
mod facade;
mod files;
mod graphs;
mod miniserde;
mod modules;
mod object_checks;
mod object_trait;
mod requests;
mod structs;
pub mod utils;
mod webhook;

use std::collections::BTreeSet;
use std::fmt::Write;

pub use cargo_toml::write_manifests;
pub use crate_table::write_crate_table;
pub use facade::write_facades;
pub use files::write_items;
pub use graphs::write_graphs;
pub use modules::write_modules;
pub use object_checks::write_object_checks;
pub use webhook::write_webhooks;

use crate::analyze::Traits;
use crate::component_catalog::ComponentId;
use crate::crates::CrateConfig;
use crate::definitions::Definitions;
use crate::place::features::{CrateFeature, Gate};
use crate::place::item_layout::{FileCrate, ItemLayout, SourceFile};
use crate::print::utils::write_doc_comment;
use crate::rust_api::{RustItemKind, RustItemRole, RustType};
use crate::stripe_api::ItemId;
use crate::types::RustIdent;

const STRIPE_TYPES: &str = "stripe_types";

/// What is being generated, regardless of the file it is written to.
#[derive(Copy, Clone)]
pub struct PrintContext<'a> {
    pub definitions: &'a Definitions,
    pub layout: &'a ItemLayout,
    pub config: &'a CrateConfig,
}

impl PrintContext<'_> {
    /// The attribute that compiles something only for these features.
    fn gate(&self, gate: &Gate) -> String {
        let names = gate.iter().map(|feature| feature.name(&self.definitions.names));
        // Sorted by name
        let features = names.collect::<BTreeSet<_>>().into_iter();
        let features = features.map(|name| format!("feature = {name:?}")).collect::<Vec<_>>();
        match features.as_slice() {
            [] => String::new(),
            [feature] => format!("#[cfg({feature})]\n"),
            features => format!("#[cfg(any({}))]\n", features.join(", ")),
        }
    }

    /// How a manifest enables a feature of another crate.
    fn feature_path(&self, CrateFeature { feature, krate }: CrateFeature) -> String {
        format!("{}/{}", krate.crate_name(), feature.name(&self.definitions.names))
    }
}

/// Writes code for one file. Types are named relative to it.
#[derive(Copy, Clone)]
struct FilePrinter<'a> {
    context: PrintContext<'a>,
    file: SourceFile,
}

impl<'a> std::ops::Deref for FilePrinter<'a> {
    type Target = PrintContext<'a>;

    fn deref(&self) -> &Self::Target {
        &self.context
    }
}

impl<'a> FilePrinter<'a> {
    fn item_name(&self, item: ItemId) -> &'a RustIdent {
        self.definitions.names.item(item)
    }

    fn component_name(&self, component: ComponentId) -> &'a RustIdent {
        self.definitions.names.component(component)
    }

    fn item_path(&self, item: ItemId) -> String {
        let name = self.item_name(item);
        let placement = self.layout.item(item);
        match self.layout.file(placement.file).krate {
            FileCrate::Generated(krate) if placement.exported => {
                format!("{}::{name}", krate.lib_name())
            }
            _ => {
                let in_webhooks = self.file == SourceFile::Webhooks && placement.exported;
                let visible = placement.file == self.file || in_webhooks;
                assert!(visible, "{name} is not visible from this file");
                name.to_string()
            }
        }
    }

    fn typ(&self, typ: &RustType) -> String {
        match typ {
            RustType::Scalar(scalar) => scalar.path().to_owned(),
            RustType::Item(item) => self.item_path(*item),
            RustType::Box(inner) => format!("Box<{}>", self.typ(inner)),
            RustType::Option(inner) => format!("Option<{}>", self.typ(inner)),
            RustType::Vec(inner) => format!("Vec<{}>", self.typ(inner)),
            RustType::HashMap(key, value) => {
                format!("std::collections::HashMap<{}, {}>", key.path(), self.typ(value))
            }
            RustType::Expandable(inner) => {
                format!("{STRIPE_TYPES}::Expandable<{}>", self.typ(inner))
            }
            RustType::List(inner) => format!("{STRIPE_TYPES}::List<{}>", self.typ(inner)),
            RustType::SearchList(inner) => {
                format!("{STRIPE_TYPES}::SearchList<{}>", self.typ(inner))
            }
        }
    }

    /// Write the definition of `item`, not including anything nested in it.
    fn write_item(&self, item: ItemId, out: &mut String) {
        assert_eq!(self.layout.item(item).file, self.file, "item written to the wrong file");
        let declaration = self.definitions.rust.item(item);
        if let Some(docs) = &declaration.docs {
            let _ = write!(out, "{}", write_doc_comment(docs, 0));
        }
        match &declaration.kind {
            RustItemKind::Struct { fields, object_tag, public } => {
                self.write_struct_item(item, fields, object_tag.as_deref(), *public, out)
            }
            RustItemKind::StringEnum { variants, unknown } => {
                self.write_string_enum(item, variants, unknown, out)
            }
            RustItemKind::ParamEnum { literals, payloads } => {
                self.write_param_enum(item, literals, payloads, out)
            }
            RustItemKind::ComponentUnion(options) => self.write_component_union(item, options, out),
            RustItemKind::Id => {
                let _ = writeln!(out, "{STRIPE_TYPES}::def_id!({});", self.item_name(item));
                if let RustItemRole::Id(component) = declaration.role
                    && self.definitions.rust.can_be_several_kinds(component)
                {
                    let _ = writeln!(
                        out,
                        "impl {STRIPE_TYPES}::ExpandsTo<{STRIPE_TYPES}::SeveralKinds> for {} {{}}",
                        self.item_name(item)
                    );
                }
            }
        }
    }
}

/// `debug` is false for types that implement `Debug` themselves.
fn write_derives(traits: Traits, debug: bool, out: &mut String) {
    let _ = out.write_str("#[derive(");
    if traits.copy {
        let _ = write!(out, "Copy,");
    }
    let _ = write!(out, "Clone,");
    if traits.eq {
        let _ = write!(out, "Eq, PartialEq,");
    }
    let _ = out.write_str(")]");
    if debug {
        let _ =
            out.write_str(r#"#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]"#);
    }
}

/// Write a redacted `Debug` impl that only shows the type name.
fn write_redacted_debug_impl(out: &mut String, name: &str) {
    let _ = writeln!(out, r#"#[cfg(feature = "redact-generated-debug")]"#);
    let _ = writeln!(
        out,
        r#"impl std::fmt::Debug for {name} {{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{
        f.debug_struct("{name}").finish_non_exhaustive()
    }}
}}"#
    );
}
