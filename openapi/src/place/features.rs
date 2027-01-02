use std::collections::{BTreeMap, BTreeSet};

use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::names::Names;
use crate::place::item_layout::{FileCrate, ItemLayout, SourceFile};
use crate::rust_api::EventVariant;

/// A feature that a crate has for a resource.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum Feature {
    /// Only the types that the resource needs. Users never enable these, so
    /// their names start with underscores like others that are not public.
    Types(ComponentId),
    /// Everything about the resource, including its requests.
    Resource(ComponentId),
}

impl Feature {
    pub fn resource(self) -> ComponentId {
        match self {
            Self::Types(resource) | Self::Resource(resource) => resource,
        }
    }

    pub fn name(self, names: &Names) -> String {
        match self {
            Self::Types(resource) => format!("__{}_types", names.module(resource)),
            Self::Resource(resource) => names.module(resource),
        }
    }
}

/// The features that something is compiled for: if any of them is enabled, or
/// always if there are none.
pub type Gate = BTreeSet<Feature>;

pub fn event_gate(event: &EventVariant) -> Gate {
    event.resource.map(Feature::Resource).into_iter().collect()
}

/// A feature of a generated crate.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct CrateFeature {
    pub feature: Feature,
    pub krate: Crate,
}

/// The features of a crate, and what each of them enables.
pub type FeatureDeclarations = BTreeMap<Feature, BTreeSet<CrateFeature>>;

/// The features of each generated crate.
///
/// A crate has a feature for each resource with requests in it. These also need
/// types from other crates, whose requests should not be compiled, so every crate
/// has hidden features for only the types that a resource needs. Each enables the
/// same one in the crates it depends on.
pub fn crate_features(
    definitions: &Definitions,
    layout: &ItemLayout,
    dependencies: &DiGraphMap<Crate, ()>,
    config: &CrateConfig,
) -> BTreeMap<Crate, FeatureDeclarations> {
    let mut gates = config.all().map(|krate| (krate, Gate::new())).collect::<BTreeMap<_, _>>();
    for file in layout.files() {
        if let FileCrate::Generated(krate) = file.krate {
            gates.get_mut(&krate).unwrap().extend(&file.gate);
        }
    }
    for (&component, declarations) in &definitions.rust.components {
        if declarations.model.is_some() {
            let types = layout.file(SourceFile::ComponentTypes(component));
            for krate in layout.component(component).reexported_from() {
                gates.get_mut(&krate).unwrap().extend(&types.gate);
            }
        }
    }
    // Requests use the types of their resource, even if all are in other crates
    for gate in gates.values_mut() {
        let types = gate.iter().map(|feature| Feature::Types(feature.resource()));
        let types = types.collect::<Vec<_>>();
        gate.extend(types);
    }

    let declarations = |krate| {
        let enabled_by = |feature| match feature {
            Feature::Resource(resource) => {
                BTreeSet::from([CrateFeature { feature: Feature::Types(resource), krate }])
            }
            Feature::Types(_) => dependencies
                .neighbors(krate)
                .filter(|used| gates[used].contains(&feature))
                .map(|krate| CrateFeature { feature, krate })
                .collect(),
        };
        gates[&krate].iter().map(|&feature| (feature, enabled_by(feature))).collect()
    };
    config.all().map(|krate| (krate, declarations(krate))).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::Feature;
    use crate::crates::Crate;
    use crate::place::item_layout::SourceFile;
    use crate::test_spec::*;

    #[test]
    fn types_are_gated_on_the_resources_that_need_them() {
        let holder = |part: &str| -> Value { json!({ "id": id(), "part": reference(part) }) };
        let part = || object(json!({ "a": string() }));
        let spec = TestSpec::new()
            .component("charge", "core", holder("both"))
            .component("refund", "core", holder("own"))
            .component("invoice", "billing", holder("both"))
            .schema("both", part())
            .schema("own", part())
            // Any request can return this, so its contents need no feature.
            .schema("error", object(json!({ "part": reference("always") })))
            .schema("always", part());
        let codegen =
            ["charge", "refund", "invoice"].into_iter().fold(spec, TestSpec::list).codegen();
        let krate =
            |name| codegen.layout.component(component(&codegen.definitions.api, name)).types_crate;
        let names = &codegen.definitions.names;
        let gate = |name| {
            let file = SourceFile::ComponentTypes(component(&codegen.definitions.api, name));
            let gate = &codegen.layout.file(file).gate;
            gate.iter().map(|feature| feature.name(names)).collect::<Vec<_>>()
        };

        assert_eq!(krate("both"), Crate::SHARED);
        assert_eq!(gate("both"), ["__charge_types", "__invoice_types"]);
        assert_eq!(gate("own"), ["__refund_types"]);
        assert!(gate("always").is_empty());

        let enabled_by = |name, feature: fn(_) -> Feature| {
            let feature = feature(component(&codegen.definitions.api, "charge"));
            let enabled = codegen.crate_features[&krate(name)][&feature].iter();
            enabled.map(|enabled| (enabled.krate, enabled.feature.name(names))).collect::<Vec<_>>()
        };
        let types = |name| [(krate(name), "__charge_types".to_owned())];
        assert_eq!(enabled_by("both", Feature::Types), []);
        assert_eq!(enabled_by("own", Feature::Resource), types("own"));
        assert_eq!(enabled_by("own", Feature::Types), types("both"));
    }
}
