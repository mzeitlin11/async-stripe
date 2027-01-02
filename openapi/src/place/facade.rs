use std::collections::{BTreeMap, BTreeSet, HashMap};

use petgraph::Direction::Incoming;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::definitions::Definitions;
use crate::place::features::{CrateFeature, Feature, FeatureDeclarations, Gate};
use crate::place::item_layout::{ItemLayout, SourceFile};
use crate::stripe_api::ItemId;

/// A crate that users depend on. It has a feature for each resource, so users
/// do not need to know which generated crate anything is in.
pub struct Facade {
    /// The types it exports, by when they are available and where they are from.
    pub exports: BTreeMap<(Gate, Crate), BTreeSet<ItemId>>,
    /// If one of these enables the requests of a resource, those are exported too.
    pub features: FeatureDeclarations,
}

/// For each component, the resources whose features export it, each with the one
/// whose types include it.
type NeededBy = HashMap<ComponentId, BTreeSet<(ComponentId, ComponentId)>>;

impl Facade {
    /// `async-stripe`, which has everything.
    pub fn main(definitions: &Definitions, layout: &ItemLayout) -> Self {
        let needed_by =
            definitions.resource_features().into_iter().map(|(component, resources)| {
                (component, resources.into_iter().map(|resource| (resource, resource)).collect())
            });
        let mut facade = Self::new(definitions, layout, &needed_by.collect());
        for resource in definitions.resources() {
            if !definitions.rust.component(resource).requests.is_empty() {
                let krate = layout.component(resource).request_crate();
                let feature = Feature::Resource(resource);
                let enabled = facade.features.entry(feature).or_default();
                enabled.insert(CrateFeature { feature, krate });
                // Its requests already enable its types in the same crate.
                enabled.remove(&CrateFeature { feature: Feature::Types(resource), krate });
            }
        }
        facade
    }

    /// `async-stripe-webhook`, which only has what events contain.
    pub fn webhook(definitions: &Definitions, layout: &ItemLayout) -> Self {
        // An event enables the types in its payload, which are not always those of
        // the resource it is about.
        let mut needed_by = NeededBy::new();
        for (payload, about) in definitions.event_resources() {
            for component in definitions.with_contents([payload]) {
                let about = about.iter().map(|&resource| (resource, payload));
                needed_by.entry(component).or_default().extend(about);
            }
        }
        Self::new(definitions, layout, &needed_by)
    }

    /// Export types for the features that need them.
    fn new(definitions: &Definitions, layout: &ItemLayout, needed_by: &NeededBy) -> Self {
        let mut facade = Self { exports: BTreeMap::new(), features: BTreeMap::new() };
        for (item, placement) in layout.iter() {
            let (gate, krate) = match placement.file {
                SourceFile::Ids | SourceFile::SharedOverride(_) => (Gate::new(), Crate::SHARED),
                SourceFile::ComponentTypes(component) => {
                    let krate = layout.component(component).types_crate;
                    let mut gate = Gate::new();
                    if layout.file(placement.file).gate.is_empty() {
                        // Always compiled. Nothing contains the whole response of a
                        // failed request, which only the client reads.
                        let mut users = definitions.references.edges_directed(component, Incoming);
                        if !users.any(|(_, _, reference)| reference.holds_model()) {
                            continue;
                        }
                    } else {
                        for &(feature, resource) in needed_by.get(&component).into_iter().flatten()
                        {
                            let feature = Feature::Resource(feature);
                            let types = Feature::Types(resource);
                            let enabled = facade.features.entry(feature).or_default();
                            enabled.insert(CrateFeature { feature: types, krate });
                            gate.insert(feature);
                        }
                        if gate.is_empty() {
                            continue;
                        }
                    }
                    (gate, krate)
                }
                _ => continue,
            };
            facade.exports.entry((gate, krate)).or_default().insert(item);
        }
        facade
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::place::features::{Feature, Gate};
    use crate::test_spec::*;

    #[test]
    fn types_are_exported_for_the_features_that_need_them() {
        let codegen = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "own": reference("own"), "both": reference("both") }),
            )
            .schema("own", object(json!({ "a": string() })))
            .schema("both", object(json!({ "a": string() })))
            .schema("error", object(json!({ "both": reference("both") })))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .event("charge.made", reference("charge"))
            .codegen();
        let api = &codegen.definitions.api;
        for facade in [&codegen.facade, &codegen.webhook_facade] {
            let gate = |name| {
                let model = model_of(api, name);
                let mut exports = facade.exports.iter();
                exports.find(|(_, items)| items.contains(&model)).map(|((gate, _), _)| gate.clone())
            };
            let charge = Gate::from([Feature::Resource(component(api, "charge"))]);
            assert_eq!(gate("charge"), Some(charge.clone()));
            assert_eq!(gate("own"), Some(charge));
            // Always compiled, since any request can fail
            assert_eq!(gate("both"), Some(Gate::new()));
            assert_eq!(gate("error"), None);
        }
    }
}
