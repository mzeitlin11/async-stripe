use std::collections::{HashMap, HashSet};

use anyhow::ensure;
use petgraph::Direction;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::definitions::Definitions;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ComponentPlacement {
    pub request_crate: Crate,
    pub types_crate: Crate,
}

impl ComponentPlacement {
    pub fn types_split_from_requests(self) -> bool {
        self.request_crate != self.types_crate
    }
}

#[derive(Debug, Clone)]
pub struct ComponentLayout {
    placements: HashMap<ComponentId, ComponentPlacement>,
}

/// The crate of each component's requests, decided before any policy
/// chooses whether the component's types live somewhere else.
pub type RequestCrates = HashMap<ComponentId, Crate>;

impl ComponentLayout {
    /// Decide which crate holds each component's types: the crate with its
    /// requests, unless another crate needs them too.
    pub fn new(definitions: &Definitions, request_crates: RequestCrates) -> anyhow::Result<Self> {
        let Definitions { rust, references, .. } = definitions;
        for (&component, &krate) in &request_crates {
            let component = rust.component(component);
            ensure!(
                krate != Crate::SHARED || component.requests.is_empty(),
                "the shared crate cannot have the requests of {}",
                component.name
            );
        }

        let used_by_another_crate = |component| {
            references
                .neighbors_directed(component, Direction::Incoming)
                .any(|user| request_crates[&user] != request_crates[&component])
        };
        let mut pending = rust
            .components
            .iter()
            // The webhook crate uses `event`, and only the shared crate is not optional there.
            .filter(|(id, component)| {
                component.name.as_ref() == "event" || used_by_another_crate(**id)
            })
            .map(|(&id, _)| id)
            .collect::<Vec<_>>();
        // The shared crate cannot depend on others, so whatever a shared type
        // uses has to be shared too.
        let mut shared = HashSet::new();
        while let Some(component) = pending.pop() {
            if shared.insert(component) {
                pending.extend(references.neighbors(component));
            }
        }

        let placements = request_crates
            .into_iter()
            .map(|(component, request_crate)| {
                let types_crate =
                    if shared.contains(&component) { Crate::SHARED } else { request_crate };
                (component, ComponentPlacement { request_crate, types_crate })
            })
            .collect();
        Ok(Self { placements })
    }

    #[track_caller]
    pub fn placement(&self, component: ComponentId) -> ComponentPlacement {
        self.placements[&component]
    }
}
