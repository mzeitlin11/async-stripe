use std::collections::{BTreeSet, HashMap};

use petgraph::Direction;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::definitions::Definitions;
use crate::place::component_owners::Owners;

pub struct ComponentPlacement {
    /// The crates that the component belongs to. Users can find its types in all
    /// of them, wherever they are written.
    pub owners: BTreeSet<Crate>,
    pub types_crate: Crate,
}

impl ComponentPlacement {
    /// The crate of the component's requests. Only components without any can
    /// belong to several crates, or none.
    pub fn request_crate(&self) -> Crate {
        assert_eq!(self.owners.len(), 1, "component does not have requests");
        *self.owners.first().unwrap()
    }

    /// The crates that make the component's types available from another one.
    pub fn reexported_from(&self) -> impl Iterator<Item = Crate> {
        self.owners.iter().copied().filter(|&krate| krate != self.types_crate)
    }
}

pub struct ComponentLayout {
    placements: HashMap<ComponentId, ComponentPlacement>,
}

impl ComponentLayout {
    /// Decide which crate holds each component's types. They stay in the crate
    /// they belong to if there is only one, but a crate can only use those before
    /// it in `gen_crates.toml`, so that crates never depend on each other in a
    /// cycle. Types that several crates or an earlier one need go to the shared
    /// crate, along with everything they contain.
    pub fn new(definitions: &Definitions, owners: Owners) -> Self {
        let Definitions { rust, references, .. } = definitions;
        let used_before = |component, krate| {
            references.edges_directed(component, Direction::Incoming).any(|(user, _, reference)| {
                reference.holds_model() && owners[&user].iter().any(|&user| user < krate)
            })
        };
        let needs_sharing = |component: ComponentId| {
            // The webhook crate always uses `event`, whichever features are enabled.
            rust.component(component).name.as_ref() == "event"
                || owners[&component].len() != 1
                || owners[&component].iter().any(|&krate| used_before(component, krate))
        };
        let shared = rust.components.keys().copied().filter(|&component| needs_sharing(component));
        let shared = definitions.with_contents(shared);

        let placements = owners.into_iter().map(|(component, owners)| {
            let types_crate = match owners.first() {
                Some(&krate) if !shared.contains(&component) => krate,
                _ => Crate::SHARED,
            };
            (component, ComponentPlacement { owners, types_crate })
        });
        Self { placements: placements.collect() }
    }

    #[track_caller]
    pub fn placement(&self, component: ComponentId) -> &ComponentPlacement {
        &self.placements[&component]
    }
}
