use std::collections::BTreeSet;

use indexmap::IndexMap;
use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::definitions::Definitions;
use crate::rust_api::{RustApi, RustItemRole, RustType};
use crate::stripe_api::ItemId;

/// Which parts of a component hold the model of another. If neither does, only
/// its ID is used, which is always available from the shared crate.
#[derive(Copy, Clone, Default)]
pub struct Reference {
    pub in_model: bool,
    pub in_requests: bool,
}

impl Reference {
    pub fn holds_model(self) -> bool {
        self.in_model || self.in_requests
    }
}

pub type ComponentReferenceGraph = DiGraphMap<ComponentId, Reference>;

impl RustApi {
    /// Build the reference graph: an edge from A to B means A refers to B's model
    /// or ID.
    pub fn component_references(&self) -> ComponentReferenceGraph {
        let mut graph = DiGraphMap::new();
        for &component in self.components.keys() {
            graph.add_node(component);
        }

        for &component_id in self.components.keys() {
            for (target_id, reference) in self.referenced_components(component_id) {
                // Don't clutter with self edges since they aren't particularly meaningful
                // in this context
                if target_id != component_id {
                    graph.add_edge(component_id, target_id, reference);
                }
            }
        }
        graph
    }

    /// The components whose models or IDs are used by this component's model and
    /// requests, in the order they are first used.
    fn referenced_components(&self, id: ComponentId) -> IndexMap<ComponentId, Reference> {
        let mut found = IndexMap::<_, Reference>::new();
        let component = self.component(id);
        if let Some(model) = component.model {
            self.visit_components_in(model, &mut |target, holds_model| {
                found.entry(target).or_default().in_model |= holds_model;
            });
        }
        let mut visit = |target, holds_model| {
            found.entry(target).or_default().in_requests |= holds_model;
        };
        for request in &component.requests {
            let path_params = request.path_params.iter().map(|param| &param.typ);
            for typ in path_params.chain([&request.returned]) {
                self.visit_component_of(typ, &mut visit);
            }
            if let Some(params) = request.params {
                self.visit_components_in(params, &mut visit);
            }
        }
        found
    }

    /// Visit the components used by the contents of `item`, and whether each use
    /// is of its model rather than its ID.
    fn visit_components_in(&self, item: ItemId, visit: &mut dyn FnMut(ComponentId, bool)) {
        for typ in self.item(item).kind.types() {
            self.visit_component_of(typ, visit);
        }
    }

    /// Visit the component that `typ` belongs to, or those used by its contents.
    pub fn visit_component_of(&self, typ: &RustType, visit: &mut dyn FnMut(ComponentId, bool)) {
        let Some(item) = typ.item() else { return };
        match &self.item(item).role {
            RustItemRole::Model(component) => visit(*component, true),
            RustItemRole::Id(component) => visit(*component, false),
            RustItemRole::Merged { .. } | RustItemRole::Override { .. } | RustItemRole::Nested => {
                self.visit_components_in(item, visit)
            }
        }
    }
}

impl Definitions {
    /// These components and everything their models contain.
    pub fn with_contents(
        &self,
        components: impl IntoIterator<Item = ComponentId>,
    ) -> BTreeSet<ComponentId> {
        let mut found = BTreeSet::new();
        let mut pending = components.into_iter().collect::<Vec<_>>();
        while let Some(component) = pending.pop() {
            if found.insert(component) {
                let used = self.references.edges(component);
                let contents = used.filter(|(_, _, reference)| reference.in_model);
                pending.extend(contents.map(|(_, contained, _)| contained));
            }
        }
        found
    }
}
