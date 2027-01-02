use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use anyhow::{bail, ensure};
use heck::ToSnakeCase;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::definitions::Definitions;
use crate::place::component_layout::{ComponentLayout, ComponentPlacement};
use crate::place::features::{Feature, Gate, event_gate};
use crate::rust_api::{RustApi, RustItemRole, RustType};
use crate::stripe_api::ItemId;

/// A generated source file that contains items.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum SourceFile {
    ComponentTypes(ComponentId),
    ComponentRequests(ComponentId),
    /// The ID types of every component. These are in the shared crate, so that
    /// referring to a component does not need the crate with its model.
    Ids,
    /// The given override's own module in the shared crate.
    SharedOverride(ItemId),
    /// The payloads of the events about a resource, if they are not a component.
    EventPayloads(ComponentId),
    /// The enum of all events.
    Webhooks,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ItemPlacement {
    pub file: SourceFile,
    /// Whether other files refer to the item, through its crate root.
    pub exported: bool,
}

/// The crate that a source file is part of.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum FileCrate {
    Generated(Crate),
    /// Partially handwritten, apart from the file with webhook events.
    Webhook,
}

/// Where a source file goes.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FileLocation {
    pub krate: FileCrate,
    /// The path of its module in the crate, or nothing for the root.
    pub module: Vec<String>,
    pub gate: Gate,
}

impl FileLocation {
    fn generated(krate: Crate, module: &[&str], gate: Gate) -> Self {
        let module = module.iter().map(|&name| name.to_owned()).collect();
        Self { krate: FileCrate::Generated(krate), module, gate }
    }

    pub fn path(&self) -> PathBuf {
        let root = match self.krate {
            FileCrate::Generated(krate) => krate.get_path(),
            FileCrate::Webhook => PathBuf::from("async-stripe-webhook"),
        };
        match self.module.split_last() {
            Some((name, parents)) => {
                root.join(parents.iter().collect::<PathBuf>()).join(format!("{name}.rs"))
            }
            None => root.join("mod.rs"),
        }
    }
}

/// Where every item is written: the file of each item, and the location of each
/// file.
pub struct ItemLayout {
    components: ComponentLayout,
    files: HashMap<SourceFile, FileLocation>,
    items: BTreeMap<ItemId, ItemPlacement>,
}

impl ItemLayout {
    pub fn new(definitions: &Definitions, components: ComponentLayout) -> anyhow::Result<Self> {
        let files = locate_files(definitions, &components);
        let layout = Self { components, files, items: place_items(&definitions.rust) };
        layout.check_names(definitions)?;
        layout.check_files()?;
        Ok(layout)
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> &ComponentPlacement {
        self.components.placement(component)
    }

    #[track_caller]
    pub fn item(&self, item: ItemId) -> ItemPlacement {
        self.items[&item]
    }

    /// Every item that is written somewhere.
    pub fn iter(&self) -> impl Iterator<Item = (ItemId, ItemPlacement)> {
        self.items.iter().map(|(&item, &placement)| (item, placement))
    }

    pub fn files(&self) -> impl Iterator<Item = &FileLocation> {
        self.files.values()
    }

    /// The resources with types that are only in the payloads of their events.
    pub fn event_payloads(&self) -> BTreeSet<ComponentId> {
        let files = self.files.keys();
        files
            .filter_map(|file| match file {
                SourceFile::EventPayloads(resource) => Some(*resource),
                _ => None,
            })
            .collect()
    }

    #[track_caller]
    pub fn file(&self, file: SourceFile) -> &FileLocation {
        &self.files[&file]
    }

    /// Modules are named after components, so a new spec can introduce clashes.
    fn check_files(&self) -> anyhow::Result<()> {
        let mut paths = HashMap::new();
        for (file, FileLocation { krate, module, .. }) in &self.files {
            if let Some(other) = paths.insert((krate, module.as_slice()), file) {
                let path = self.files[file].path();
                bail!("{other:?} and {file:?} both use {}", path.display());
            }
        }
        // A module is either a file or a folder.
        for (file, FileLocation { krate, module, .. }) in &self.files {
            for parents in 1..module.len() {
                if let Some(other) = paths.get(&(krate, &module[..parents])) {
                    let path = self.files[file].path();
                    bail!("{other:?} is also the parent module of {}", path.display());
                }
            }
        }
        Ok(())
    }

    /// Names come from the spec, so a new spec can introduce clashes. Types are
    /// exported from crate roots, and then together by the crates users depend on.
    /// Only those in files of requests are kept apart.
    fn check_names(&self, definitions: &Definitions) -> anyhow::Result<()> {
        let mut names = HashSet::new();
        for (item, ItemPlacement { file, .. }) in self.iter() {
            let name = definitions.names.item(item);
            let requests = matches!(file, SourceFile::ComponentRequests(_)).then_some(file);
            ensure!(names.insert((requests, name)), "several types are named {name}");
        }
        Ok(())
    }
}

fn locate_files(
    definitions: &Definitions,
    components: &ComponentLayout,
) -> HashMap<SourceFile, FileLocation> {
    let needed_by = definitions.resource_features();
    // No resource needs a few components, such as the error that any request can
    // return. These and everything they contain are always compiled.
    let others = definitions.rust.components.keys().filter(|id| !needed_by.contains_key(id));
    let always = definitions.with_contents(others.copied());

    let mut files = HashMap::new();
    for (&id, component) in &definitions.rust.components {
        let module = definitions.names.module(id);
        let placement = components.placement(id);
        let types_crate = placement.types_crate;
        let mut types_module = vec![module.as_str()];
        if !component.requests.is_empty() {
            let request_crate = placement.request_crate();
            let gate = Gate::from([Feature::Resource(id)]);
            let location = FileLocation::generated(request_crate, &[&module, "requests"], gate);
            files.insert(SourceFile::ComponentRequests(id), location);
            // The module is already a folder in this crate.
            if types_crate == request_crate {
                types_module.push("types");
            }
        }
        if component.model.is_some() {
            let gate = match needed_by.get(&id) {
                Some(resources) if !always.contains(&id) => {
                    resources.iter().map(|&resource| Feature::Types(resource)).collect()
                }
                _ => Gate::new(),
            };
            let location = FileLocation::generated(types_crate, &types_module, gate);
            files.insert(SourceFile::ComponentTypes(id), location);
        }
    }
    for overridden in definitions.rust.overrides() {
        let module = definitions.names.item(overridden).to_snake_case();
        let location = FileLocation::generated(Crate::SHARED, &[&module], Gate::new());
        files.insert(SourceFile::SharedOverride(overridden), location);
    }
    for event in &definitions.rust.events {
        if let Some(resource) = event.resource
            && definitions.rust.as_nested_item(&event.payload).is_some()
        {
            let location = FileLocation {
                krate: FileCrate::Webhook,
                module: vec![definitions.names.module(resource)],
                gate: event_gate(event),
            };
            files.insert(SourceFile::EventPayloads(resource), location);
        }
    }
    let ids = FileLocation::generated(Crate::SHARED, &["ids"], Gate::new());
    files.insert(SourceFile::Ids, ids);
    let webhooks =
        FileLocation { krate: FileCrate::Webhook, module: Vec::new(), gate: Gate::new() };
    files.insert(SourceFile::Webhooks, webhooks);
    files
}

/// Decide the file of every item. Nested items go with whatever uses them.
fn place_items(rust: &RustApi) -> BTreeMap<ItemId, ItemPlacement> {
    let mut placements = BTreeMap::new();
    let mut place = |item, file, exported| {
        place_with_nested(rust, &mut placements, item, ItemPlacement { file, exported });
    };

    for (&id, component) in &rust.components {
        let types = SourceFile::ComponentTypes(id);
        let requests = SourceFile::ComponentRequests(id);
        if let Some(model) = component.model {
            place(model, types, true);
        }
        if let Some(id_type) = component.id_type {
            place(id_type, SourceFile::Ids, true);
        }
        for request in &component.requests {
            // Returned items that are not nested, like component models, are placed separately.
            for item in request.params.into_iter().chain(rust.as_nested_item(&request.returned)) {
                place(item, requests, false);
            }
        }
        // Merged items used only by requests stay private to them.
        let mut used_by_model = HashSet::new();
        if let Some(model) = component.model {
            find_merged(rust, model, &mut used_by_model);
        }
        for &item in &component.merged {
            let in_types = used_by_model.contains(&item);
            place(item, if in_types { types } else { requests }, in_types);
        }
    }
    for overridden in rust.overrides() {
        place(overridden, SourceFile::SharedOverride(overridden), true);
    }
    // As with requests, most payloads are models, which have already been placed.
    for event in &rust.events {
        if let Some(item) = rust.as_nested_item(&event.payload) {
            match event.resource {
                Some(resource) => place(item, SourceFile::EventPayloads(resource), true),
                None => place(item, SourceFile::Webhooks, false),
            }
        }
    }
    placements
}

/// Place the item itself, along with any potential nested items, recursively.
fn place_with_nested(
    rust: &RustApi,
    placements: &mut BTreeMap<ItemId, ItemPlacement>,
    item: ItemId,
    placement: ItemPlacement,
) {
    placements.insert(item, placement);
    for nested in rust.nested_items(item) {
        let placement = ItemPlacement { exported: false, ..placement };
        place_with_nested(rust, placements, nested, placement);
    }
}

/// Collect the merged items used by `item`, including through other items of
/// the same component.
fn find_merged(rust: &RustApi, item: ItemId, found: &mut HashSet<ItemId>) {
    for used in rust.item(item).kind.types().into_iter().filter_map(RustType::item) {
        match &rust.item(used).role {
            RustItemRole::Merged { .. } if found.insert(used) => find_merged(rust, used, found),
            RustItemRole::Nested => find_merged(rust, used, found),
            RustItemRole::Merged { .. }
            | RustItemRole::Model(_)
            | RustItemRole::Id(_)
            | RustItemRole::Override { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ItemPlacement, SourceFile};
    use crate::crates::Crate;
    use crate::test_spec::*;

    #[test]
    fn items_are_written_beside_what_uses_them() {
        let status = || string_enum(&["open", "closed"]);
        let mode = || with(string_enum(&["a", "b"]), "title", json!("charge_mode"));
        let params = || json!({ "status": status(), "mode": mode(), "own": object(json!({ "a": string() })) });
        let codegen = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "status": status(), "outcome": object(json!({ "a": string() })) }),
            )
            .request("charge", "post", "create", "/v1/charges", params(), reference("charge"))
            .request("charge", "post", "capture", "/v1/charges/all", params(), reference("charge"))
            .event("charge.odd", object(json!({ "a": string() })))
            .codegen();
        let api = &codegen.definitions.api;
        let charge = component(api, "charge");
        let types = SourceFile::ComponentTypes(charge);
        let requests = SourceFile::ComponentRequests(charge);
        let placement = |item| {
            let ItemPlacement { file, exported } = codegen.layout.item(item);
            (file, exported)
        };

        let model = model_of(api, "charge");
        assert_eq!(placement(model), (types, true));
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["id"])),
            (SourceFile::Ids, true)
        );
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["outcome"])),
            (types, false)
        );
        // Shared with requests, which are in another file.
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["status"])),
            (types, true)
        );

        let create = params_of(api, "charge", "create");
        assert_eq!(placement(create), (requests, false));
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, create, &["own"])),
            (requests, false)
        );
        // Shared only between requests.
        let mode = rust_item_at(&codegen.definitions.rust, create, &["mode"]);
        assert_eq!(
            mode,
            rust_item_at(&codegen.definitions.rust, params_of(api, "charge", "capture"), &["mode"])
        );
        assert_eq!(placement(mode), (requests, false));

        let version = codegen.definitions.rust.overrides().next().unwrap();
        assert_eq!(placement(version), (SourceFile::SharedOverride(version), true));
        let payload = api.events[0].payload.item().unwrap();
        assert_eq!(placement(payload), (SourceFile::Webhooks, false));
    }

    #[test]
    fn types_needed_by_an_earlier_crate_are_shared() {
        // `core` comes before `billing`
        let spec = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "plan": reference("plan") }))
            .component("plan", "billing", json!({ "id": id(), "tier": reference("tier") }))
            .component("tier", "billing", json!({ "id": id() }))
            .component("invoice", "billing", json!({ "id": id(), "charge": reference("charge") }));
        let codegen =
            ["charge", "plan", "tier", "invoice"].into_iter().fold(spec, TestSpec::list).codegen();
        let crates = |name| {
            let placement = codegen.layout.component(component(&codegen.definitions.api, name));
            [placement.request_crate(), placement.types_crate]
                .map(|krate| krate.base_name().to_owned())
        };
        assert_eq!(crates("charge"), ["core", "core"]);
        assert_eq!(crates("invoice"), ["billing", "billing"]);
        assert_eq!(crates("plan"), ["billing", "shared"]);
        // Contained by a shared type
        assert_eq!(crates("tier"), ["billing", "shared"]);
    }

    #[test]
    fn other_types_go_with_what_uses_them() {
        let list = |spec: TestSpec, (name, package): (&str, &str)| {
            let fields = json!({
                "id": id(),
                "own": reference(&format!("{name}_part")),
                "both": reference("part"),
            });
            spec.component(name, package, fields)
                .component(
                    &format!("{name}_part"),
                    "",
                    json!({ "inner": reference(&format!("{name}_inner")) }),
                )
                .component(&format!("{name}_inner"), "", json!({ "a": string() }))
                .list(name)
        };
        let spec = TestSpec::new().component("part", "", json!({ "a": string() }));
        let codegen =
            [("charge", "core"), ("plan", "billing")].into_iter().fold(spec, list).codegen();
        let crates = |name| {
            let placement = codegen.layout.component(component(&codegen.definitions.api, name));
            let name = |krate: Crate| krate.base_name().to_owned();
            (name(placement.types_crate), placement.reexported_from().map(name).collect::<Vec<_>>())
        };
        assert_eq!(crates("charge_inner"), ("core".to_owned(), vec![]));
        assert_eq!(crates("plan_inner"), ("billing".to_owned(), vec![]));
        // Available from both, wherever it is written
        let (types_crate, mut reexported_from) = crates("part");
        reexported_from.sort();
        assert_eq!(types_crate, "shared");
        assert_eq!(reexported_from, ["billing", "core"]);
        assert!(codegen.unused_components().is_empty());
    }

    #[test]
    fn using_only_an_id_does_not_share_its_component() {
        let path = "/v1/charges/{charge}/invoices";
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("invoice", "billing", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .request("invoice", "get", "list", path, json!({}), reference("invoice"))
            .path_param(path, "get", "charge")
            .codegen();
        let layout = codegen.layout.component(component(&codegen.definitions.api, "charge"));
        assert_eq!(layout.types_crate, layout.request_crate());
    }

    #[test]
    fn a_nested_item_cannot_hide_a_public_one() {
        let fee = object(json!({ "a": string() }));
        let error = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "fee": fee }))
            .component("charge_fee", "core", json!({ "a": string() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .request("charge", "get", "fee", "/v1/charges/fee", json!({}), reference("charge_fee"))
            .try_codegen()
            .err()
            .unwrap();
        assert_eq!(error.to_string(), "several types are named ChargeFee");
    }

    #[test]
    fn payloads_do_not_need_shared_types() {
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("refund", "core", json!({ "id": id() }))
            .event("charge.odd", object(json!({ "charge": reference("charge") })))
            .event("refund.made", reference("refund"))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .codegen();
        let types_crate =
            |name| codegen.layout.component(component(&codegen.definitions.api, name)).types_crate;
        // The webhook crate has a feature for both instead
        assert_ne!(types_crate("charge"), Crate::SHARED);
        assert_ne!(types_crate("refund"), Crate::SHARED);
    }
}
