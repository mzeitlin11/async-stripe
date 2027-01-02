use std::collections::{BTreeSet, HashMap};

use crate::component_catalog::ComponentId;
use crate::definitions::Definitions;

/// For each component, the resources that need its types. Each of these is a
/// feature that users can enable.
pub type ResourceFeatures = HashMap<ComponentId, BTreeSet<ComponentId>>;

impl Definitions {
    /// Everything with requests, and the few objects that only events contain.
    pub fn resources(&self) -> BTreeSet<ComponentId> {
        let components = self.rust.components.iter();
        let with_requests = components.filter(|(_, component)| !component.requests.is_empty());
        with_requests.map(|(&id, _)| id).chain(self.event_resources().into_keys()).collect()
    }

    /// The components in the payloads of events, each with the resources that
    /// those events are about.
    pub fn event_resources(&self) -> ResourceFeatures {
        let mut resources = ResourceFeatures::new();
        for event in &self.rust.events {
            if let Some(resource) = event.resource {
                self.rust.visit_component_of(&event.payload, &mut |component, holds_model| {
                    if holds_model {
                        resources.entry(component).or_default().insert(resource);
                    }
                });
            }
        }
        resources
    }

    /// Enabling a resource makes its own type available, along with everything
    /// used by its requests and everything those types contain. The target of an
    /// expandable field is not included, since that would be most of the API.
    ///
    /// If that target is not a resource, no feature could enable it. It then
    /// comes with the resource that refers to it, but not with others that
    /// contain that resource.
    pub fn resource_features(&self) -> ResourceFeatures {
        let resources = self.resources();
        let mut expands_to = HashMap::<_, Vec<_>>::new();
        for (&component, declarations) in &self.rust.components {
            if !resources.contains(&component) {
                for &from in &declarations.expands_from {
                    expands_to.entry(from).or_default().push(component);
                }
            }
        }

        let mut features = ResourceFeatures::new();
        for &resource in &resources {
            let mut pending = vec![resource];
            while let Some(component) = pending.pop() {
                if !features.entry(component).or_default().insert(resource) {
                    continue;
                }
                let is_other_resource = component != resource && resources.contains(&component);
                for (_, used, reference) in self.references.edges(component) {
                    if reference.in_model || (reference.in_requests && component == resource) {
                        pending.push(used);
                    }
                    if !is_other_resource {
                        pending.extend(expands_to.get(&used).into_iter().flatten());
                    }
                }
            }
        }
        features
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn features_include_contents_but_not_what_fields_expand_to() {
        let part = || object(json!({ "a": string() }));
        let spec = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "outcome": reference("outcome"), "refund": expandable("refund") }),
            )
            .component("refund", "core", json!({ "id": id(), "rule": expandable("rule") }))
            .component("payout", "core", json!({ "id": id(), "refund": reference("refund") }))
            .component("rule", "billing", json!({ "id": id(), "part": reference("rule_part"), "next": expandable("next") }))
            .component("next", "billing", json!({ "id": id() }))
            .schema("outcome", part())
            .schema("rule_part", part());
        let codegen =
            ["charge", "refund", "payout"].into_iter().fold(spec, TestSpec::list).codegen();
        let features = codegen.definitions.resource_features();
        let features = |name| {
            let found = &features[&component(&codegen.definitions.api, name)];
            let mut names = found
                .iter()
                .map(|&resource| codegen.definitions.api.component_name(resource).as_ref())
                .collect::<Vec<_>>();
            names.sort_unstable();
            names
        };
        assert_eq!(features("outcome"), ["charge"]);
        // Not `charge`, which can only be expanded to it
        assert_eq!(features("refund"), ["payout", "refund"]);
        // Not `payout`, which only contains the refund that refers to it
        assert_eq!(features("rule"), ["refund"]);
        assert_eq!(features("rule_part"), ["refund"]);
        assert_eq!(features("next"), ["refund"]);
    }

    #[test]
    fn expansions_do_not_depend_on_what_else_needs_them() {
        let spec = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "last": reference("last") }))
            .component("refund", "core", json!({ "id": id(), "next": expandable("next") }))
            .component("next", "core", json!({ "id": id(), "last": expandable("last") }))
            // Only expandable, and in a cycle
            .component("last", "core", json!({ "id": id(), "next": reference("next") }));
        let codegen = ["charge", "refund"].into_iter().fold(spec, TestSpec::list).codegen();
        let features = codegen.definitions.resource_features();
        let of = |name| component(&codegen.definitions.api, name);
        let both = [of("charge"), of("refund")].into();
        assert_eq!(features[&of("next")], both);
        assert_eq!(features[&of("last")], both);
    }
}
