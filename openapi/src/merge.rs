//! Replaces generated types that would be the same with one of them.

use std::collections::{BTreeMap, HashMap};

use indexmap::IndexMap;
use tracing::debug;

use crate::component_catalog::ComponentId;
use crate::names::{Origin, Origins};
use crate::rust_api::{ComponentDeclarations, RustApi, RustItemKind, RustItemRole, RustType};
use crate::stripe_api::ItemId;
use crate::types::RustIdent;

/// Merge duplicate items within each component. What the spec says about an
/// item, like its title, helps to decide whether duplicates mean the same thing.
pub fn merge(rust: &mut RustApi, origins: &Origins) {
    for component in rust.components.keys().copied().collect::<Vec<_>>() {
        let occurrences = Occurrences::new(rust, component);
        let merges = calculate_merges(rust, origins, &occurrences);
        if !merges.is_empty() {
            debug!("Merging {} types in {}", merges.len(), rust.component(component).name);
            apply_merges(rust, component, &occurrences, merges);
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum FoundIn {
    Model,
    Params,
    Returned,
}

#[derive(Debug, Copy, Clone)]
struct Occurrence {
    item: ItemId,
    found_in: FoundIn,
}

/// The nested items of one component. Its model and the parameters of its
/// requests are left out, since they have their own names and are never merged.
struct Occurrences {
    /// Grouped by how deeply other items are nested in them, so that an item
    /// comes after everything nested in it. Items that differ in depth cannot
    /// be the same.
    by_depth: BTreeMap<usize, Vec<Occurrence>>,
}

impl Occurrences {
    fn new(rust: &RustApi, id: ComponentId) -> Self {
        let component = rust.component(id);
        let mut found = Self { by_depth: BTreeMap::new() };
        for nested in component.model.into_iter().flat_map(|model| rust.nested_items(model)) {
            found.visit(rust, Occurrence { item: nested, found_in: FoundIn::Model });
        }
        for request in &component.requests {
            if let Some(item) = rust.as_nested_item(&request.returned) {
                found.visit(rust, Occurrence { item, found_in: FoundIn::Returned });
            }
            if let Some(params) = request.params {
                for item in rust.nested_items(params) {
                    found.visit(rust, Occurrence { item, found_in: FoundIn::Params });
                }
            }
        }
        found
    }

    fn visit(&mut self, rust: &RustApi, occurrence: Occurrence) -> usize {
        let depth = rust
            .nested_items(occurrence.item)
            .map(|item| self.visit(rust, Occurrence { item, ..occurrence }) + 1)
            .max()
            .unwrap_or(0);
        self.by_depth.entry(depth).or_default().push(occurrence);
        depth
    }
}

/// Identical items that will become one item with this name.
struct Merge {
    name: RustIdent,
    items: Vec<ItemId>,
}

/// Everything about an item that has to match for it to be the same as another.
#[derive(Debug, Eq, PartialEq, Hash)]
struct Shape<'a> {
    /// References to nested items use the first item with the same shape.
    kind: RustItemKind,
    legacy: LegacyLabels<'a>,
}

/// Kept only so that the output does not change: details of each nested item
/// that also had to match, unless that item was merged itself. Without this,
/// about 20% of all types are merged with another.
#[derive(Debug, Eq, PartialEq, Hash)]
struct LegacyLabels<'a>(Vec<Option<LegacyLabel<'a>>>);

#[derive(Debug, Eq, PartialEq, Hash)]
struct LegacyLabel<'a> {
    origin: &'a Origin,
    docs: Option<&'a str>,
}

impl<'a> LegacyLabels<'a> {
    fn new(rust: &'a RustApi, origins: &'a Origins, item: ItemId, merges: &[Merge]) -> Self {
        let label = |nested| {
            if merges.iter().any(|merge| merge.items.contains(&nested)) {
                return None;
            }
            let docs = rust.item(nested).docs.as_deref();
            Some(LegacyLabel { origin: origins.get(nested), docs })
        };
        Self(rust.nested_items(item).map(label).collect())
    }
}

fn calculate_merges(rust: &RustApi, origins: &Origins, occurrences: &Occurrences) -> Vec<Merge> {
    let mut merges: Vec<Merge> = Vec::new();
    let mut first_with_shape: HashMap<ItemId, ItemId> = HashMap::new();
    for same_depth in occurrences.by_depth.values() {
        let mut groups: IndexMap<Shape<'_>, Vec<Occurrence>> = IndexMap::new();
        for &occurrence in same_depth {
            let mut kind = rust.item(occurrence.item).kind.clone();
            for item in kind.types_mut().into_iter().filter_map(RustType::item_mut) {
                if let Some(first) = first_with_shape.get(item) {
                    *item = *first;
                }
            }
            let legacy = LegacyLabels::new(rust, origins, occurrence.item, &merges);
            groups.entry(Shape { kind, legacy }).or_default().push(occurrence);
        }
        for group in groups.into_values() {
            let items = group.iter().map(|occurrence| occurrence.item).collect::<Vec<_>>();
            first_with_shape.extend(items.iter().map(|&item| (item, items[0])));
            // Different items can suggest the same name, which only the first can have.
            if let Some(name) = merged_name(rust, origins, &group)
                && merges.iter().all(|other| other.name != name)
            {
                merges.push(Merge { name, items });
            }
        }
    }
    merges
}

/// Decide whether identical items mean the same thing, and what to call them.
/// Items can look the same by coincidence, so something in the spec has to
/// suggest the same name for all of them.
fn merged_name(rust: &RustApi, origins: &Origins, group: &[Occurrence]) -> Option<RustIdent> {
    let [first, _, ..] = group else { return None };
    // Values of the same field on a model and in its requests. These can be
    // shared between requests and responses, since enums do not depend on use.
    if matches!(rust.item(first.item).kind, RustItemKind::StringEnum { .. })
        && let Some(model) = group.iter().find(|occurrence| occurrence.found_in == FoundIn::Model)
    {
        let origin = origins.get(model.item);
        if let Some(field) = &origin.field
            && group
                .iter()
                .all(|occurrence| origins.get(occurrence.item).field.as_ref() == Some(field))
        {
            return Some(RustIdent::joined(&origin.parent, field));
        }
    }
    if group.iter().any(|occurrence| occurrence.found_in != first.found_in) {
        return None;
    }

    let title = |item: ItemId| origins.get(item).title.as_deref();
    // `param` is used very generally and will not be a helpful name to infer
    if let Some(name) = title(first.item).filter(|name| *name != "param")
        && group.iter().all(|occurrence| title(occurrence.item) == Some(name))
    {
        return Some(RustIdent::create(name));
    }

    let described = |item: ItemId| {
        let name = name_in_docs(rust.item(item).docs.as_deref()?)?;
        Some((&origins.get(item).parent, name))
    };
    let (parent, name) = described(first.item)?;
    group
        .iter()
        .all(|occurrence| described(occurrence.item) == Some((parent, name)))
        .then(|| RustIdent::joined(parent, name))
}

/// `status` for "The status of the subscription".
fn name_in_docs(docs: &str) -> Option<&str> {
    let mut words = docs.split_ascii_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some("The"), Some(name), Some("of")) => Some(name),
        _ => None,
    }
}

/// Keep the first item of each merge, make everything refer to that one, and
/// remove the others.
fn apply_merges(
    rust: &mut RustApi,
    component: ComponentId,
    occurrences: &Occurrences,
    merges: Vec<Merge>,
) {
    // The item that each merged item is replaced with.
    let mut replacements = HashMap::new();
    for Merge { name, items } in merges {
        let first = items[0];
        replacements.extend(items.into_iter().map(|item| (item, first)));
        let item = rust.item_mut(first);
        item.role = RustItemRole::Merged { name };
        // The docs describe only one of the places it is used.
        item.docs = None;
        rust.components[&component].merged.push(first);
    }
    let replace_merged_item = |typ: &mut RustType| {
        if let Some(item) = typ.item_mut()
            && let Some(replacement) = replacements.get(item)
        {
            *item = *replacement;
        }
    };
    let nested = occurrences.by_depth.values().flatten().map(|occurrence| occurrence.item);
    let ComponentDeclarations { model, requests, .. } = rust.component(component);
    let params = requests.iter().filter_map(|request| request.params);
    for item in model.iter().copied().chain(params).chain(nested).collect::<Vec<_>>() {
        rust.item_mut(item).kind.types_mut().into_iter().for_each(replace_merged_item);
    }
    for request in &mut rust.components[&component].requests {
        replace_merged_item(&mut request.returned);
    }
    for (&item, replacement) in &replacements {
        if item != *replacement {
            remove_with_nested(rust, item);
        }
    }
}

/// Remove an item that was replaced, along with everything nested in it.
fn remove_with_nested(rust: &mut RustApi, item: ItemId) {
    for nested in rust.nested_items(item).collect::<Vec<_>>() {
        remove_with_nested(rust, nested);
    }
    rust.items.remove(&item);
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::analyze::Usage;
    use crate::definitions::Definitions;
    use crate::stripe_api::ItemId;
    use crate::test_spec::*;

    /// A charge with one property and one request with one parameter.
    fn charge(property: (&str, Value), param: (&str, Value)) -> Definitions {
        let mut properties = json!({ "id": id() });
        properties[property.0] = property.1;
        TestSpec::new()
            .component("charge", "core", properties)
            .request(
                "charge",
                "post",
                "create",
                "/v1/charges",
                json!({ param.0: param.1 }),
                reference("charge"),
            )
            .definitions()
    }

    /// The items that a charge's requests called `list` and `search` use for
    /// their `filter` parameter.
    fn filters(list: Value, search: Value) -> (Definitions, ItemId, ItemId) {
        let definitions = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .request(
                "charge",
                "get",
                "list",
                "/v1/charges",
                json!({ "filter": list }),
                reference("charge"),
            )
            .request(
                "charge",
                "get",
                "search",
                "/v1/charges/search",
                json!({ "filter": search }),
                reference("charge"),
            )
            .definitions();
        let filter = |request| {
            rust_item_at(
                &definitions.rust,
                params_of(&definitions.api, "charge", request),
                &["filter"],
            )
        };
        let (list, search) = (filter("list"), filter("search"));
        (definitions, list, search)
    }

    fn titled(schema: Value, title: &str) -> Value {
        with(schema, "title", json!(title))
    }

    #[test]
    fn a_model_and_its_requests_share_the_enum_of_a_field() {
        let status = || string_enum(&["open", "closed"]);
        let definitions = charge(("status", status()), ("status", status()));
        let api = &definitions.api;
        let merged = rust_item_at(&definitions.rust, model_of(api, "charge"), &["status"]);
        assert_eq!(
            rust_item_at(&definitions.rust, params_of(api, "charge", "create"), &["status"]),
            merged
        );
        assert_eq!(definitions.names.item(merged).as_ref(), "ChargeStatus");
        assert_eq!(definitions.rust.component(component(api, "charge")).merged[0], merged);
        assert_eq!(definitions.analysis.usage(merged), Usage::SENT.or(Usage::RECEIVED));
    }

    #[test]
    fn equal_items_stay_separate_without_an_agreed_name() {
        let status = || string_enum(&["open", "closed"]);
        let definitions = charge(("status", status()), ("state", status()));
        let api = &definitions.api;
        assert_ne!(
            rust_item_at(&definitions.rust, model_of(api, "charge"), &["status"]),
            rust_item_at(&definitions.rust, params_of(api, "charge", "create"), &["state"])
        );

        let (_, list, search) = filters(status(), status());
        assert_ne!(list, search);
    }

    #[test]
    fn structs_are_not_shared_between_models_and_requests() {
        let address = || titled(object(json!({ "city": string() })), "address");
        let definitions = charge(("address", address()), ("address", address()));
        let api = &definitions.api;
        assert_ne!(
            rust_item_at(&definitions.rust, model_of(api, "charge"), &["address"]),
            rust_item_at(&definitions.rust, params_of(api, "charge", "create"), &["address"])
        );
    }

    #[test]
    fn a_common_title_names_shared_items() {
        let filter = || titled(object(json!({ "city": string() })), "city_filter");
        let (definitions, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        assert_eq!(definitions.names.item(list).as_ref(), "CityFilter");

        let (_, list, search) =
            filters(filter(), titled(object(json!({ "town": string() })), "city_filter"));
        assert_ne!(list, search);
    }

    #[test]
    fn items_containing_merged_items_can_be_merged() {
        let filter = || {
            let mode = titled(string_enum(&["a", "b"]), "filter_mode");
            titled(object(json!({ "mode": mode })), "charge_filter")
        };
        let (definitions, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        let mode = rust_item_at(&definitions.rust, list, &["mode"]);
        assert_eq!(definitions.names.item(mode).as_ref(), "FilterMode");
    }

    /// Delete this along with `LegacyLabels`.
    #[test]
    fn legacy_names_of_nested_items_have_to_match() {
        let filter = || {
            let mode = string_enum(&["a", "b"]);
            titled(object(json!({ "mode": mode })), "charge_filter")
        };
        let (_, list, search) = filters(filter(), filter());
        assert_ne!(list, search);
    }
}
