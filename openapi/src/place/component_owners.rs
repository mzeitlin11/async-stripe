use std::collections::{BTreeSet, HashMap};

use anyhow::ensure;
use petgraph::Direction;
use tracing::debug;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig, ResolvedCrateConfig};
use crate::definitions::Definitions;

/// The crates that each component belongs to. This is a single crate for
/// resources, and otherwise every crate that uses the component.
pub type Owners = HashMap<ComponentId, BTreeSet<Crate>>;

impl Definitions {
    /// Resources belong to the crate that the spec or `gen_crates.toml` says.
    /// Everything else belongs to each crate with something that holds it, or if
    /// nothing does, with something that refers to it by ID.
    pub fn component_owners(&self, config: &CrateConfig) -> anyhow::Result<Owners> {
        let mut owners = Owners::new();
        for (component, krate) in self.resource_crates(config)? {
            owners.insert(component, BTreeSet::from([krate]));
        }
        let others =
            self.rust.components.keys().filter(|component| !owners.contains_key(component));
        let users = others.map(|&other| (other, self.users_of(other))).collect::<Vec<_>>();
        owners.extend(users.iter().map(|&(component, _)| (component, BTreeSet::new())));
        let mut changed = true;
        while changed {
            changed = false;
            for (component, users) in &users {
                let found = users.iter().flat_map(|user| owners[user].iter().copied()).collect();
                if owners[component] != found {
                    owners.insert(*component, found);
                    changed = true;
                }
            }
        }
        Ok(owners)
    }

    /// The crate of every component that has requests or a package. Everything
    /// else is only part of these.
    fn resource_crates(&self, config: &CrateConfig) -> anyhow::Result<HashMap<ComponentId, Crate>> {
        let resolved = ResolvedCrateConfig::from_catalog(config, &self.api.catalog)?;
        let mut crates = HashMap::new();
        for (&id, component) in &self.api.components {
            let configured = match (resolved.crate_for_component(id), &component.package) {
                (None, Some(package)) => Some(resolved.crate_for_package(package)?),
                (configured, _) => configured,
            };
            crates.extend(configured.map(|krate| (id, krate)));
        }

        // If all of a component's requests have URLs under another one, they go
        // together. For example, those of `external_account` start with `/accounts`.
        let mut nested = Vec::new();
        let mut missing = Vec::new();
        for (&id, component) in &self.rust.components {
            if component.requests.is_empty() || crates.contains_key(&id) {
                continue;
            }
            let mut others = self.rust.components.iter().filter(|(id, _)| crates.contains_key(id));
            let parent = others.find(|(_, other)| {
                let prefix = format!("/{}", other.name);
                component.requests.iter().all(|request| request.path.starts_with(&prefix))
            });
            match parent {
                Some((parent, other)) => {
                    debug!("Placing {} with {}", component.name, other.name);
                    nested.push((id, crates[parent]));
                }
                None => missing.push(&component.name),
            }
        }
        crates.extend(nested);
        ensure!(missing.is_empty(), "add the crates of these to gen_crates.toml: {missing:?}");

        for (&id, &krate) in &crates {
            let component = self.rust.component(id);
            ensure!(
                krate != Crate::SHARED || component.requests.is_empty(),
                "the shared crate cannot have the requests of {}",
                component.name
            );
        }
        Ok(crates)
    }

    /// The components that hold `component`, or if there are none, those with a
    /// field that can expand to it.
    fn users_of(&self, component: ComponentId) -> Vec<ComponentId> {
        let holders = self
            .references
            .edges_directed(component, Direction::Incoming)
            .filter(|(_, _, reference)| reference.holds_model())
            .map(|(user, _, _)| user)
            .collect::<Vec<_>>();
        if !holders.is_empty() {
            return holders;
        }
        let expands_from = &self.rust.component(component).expands_from;
        expands_from
            .iter()
            .flat_map(|&from| self.references.neighbors_directed(from, Direction::Incoming))
            .collect()
    }
}
