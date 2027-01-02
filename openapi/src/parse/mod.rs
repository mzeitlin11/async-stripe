//! Parses the spec into a [`StripeApi`].

mod requests;
mod schema;

use std::collections::{BTreeSet, HashMap, HashSet};

use anyhow::{Context, bail, ensure};
use heck::ToSnakeCase;
use indexmap::IndexMap;
use schema::{ParsedSchema, SchemaContext};

use crate::component_catalog::{ComponentCatalog, ComponentId};
use crate::spec::{Schema, SchemaKind, Spec};
use crate::stripe_api::{Component, Event, Item, ItemId, ItemKind, ItemRole, StripeApi, Type};
use crate::types::ComponentName;
use crate::url_finder::UrlFinder;

/// The items belonging to a component.
#[derive(Copy, Clone)]
struct ComponentItems {
    model: ItemId,
    id_type: ItemId,
}

struct Parser<'a> {
    spec: &'a Spec,
    catalog: &'a ComponentCatalog,
    /// Indexed by `ComponentId`.
    component_items: Vec<ComponentItems>,
    /// `None` only for models that have not been parsed yet.
    items: Vec<Option<Item>>,
}

pub fn parse_api(spec: &Spec, url_finder: &UrlFinder) -> anyhow::Result<StripeApi> {
    let (events, components): (BTreeSet<_>, BTreeSet<_>) = spec
        .component_schemas()
        .keys()
        .map(|name| ComponentName::new(name.clone()))
        .partition(|name| spec.get_component_schema(name).event.is_some());
    let catalog = ComponentCatalog::from_names(components);
    let mut parser = Parser::new(spec, &catalog);

    // Path parameters are typed using the ID types found in the models, so
    // models have to be parsed before requests.
    let mut id_types = HashMap::new();
    for (component, name) in catalog.iter() {
        let docs = component_docs(spec.get_component_schema(name), url_finder, name);
        // The ID of a deleted object is the ID it had before.
        let id_component = catalog.base_of_deleted(component).unwrap_or(component);
        let kind =
            parser.parse_model(name, id_component).with_context(|| format!("invalid {name}"))?;
        let id_type = parser.id_type(id_component).item();
        if let ItemKind::Struct { fields, object_tag: Some(tag) } = &kind
            && fields.iter().any(|field| field.wire_name == "id" && field.typ.item() == id_type)
            && let Some(previous) = id_types.insert(tag.clone(), id_component)
        {
            // Expected for e.g. `account` and `deleted_account`.
            ensure!(previous == id_component, "`{tag}` objects have different ID types");
        }
        let model = parser.component_items[component.index()].model;
        parser.items[model.index()] =
            Some(Item { kind, role: ItemRole::Model(component), title: None, docs: Some(docs) });
    }

    let mut components = IndexMap::new();
    for (component, name) in catalog.iter() {
        let schema = spec.get_component_schema(name);
        let ComponentItems { model, id_type } = parser.component_items[component.index()];
        components.insert(
            component,
            Component {
                model,
                id_type,
                requests: parser.parse_requests(schema, &id_types)?,
                package: parse_package(schema),
                doc_url: url_finder.url_for_object(name),
            },
        );
    }
    let events = events
        .iter()
        .map(|name| {
            parser
                .parse_event(spec.get_component_schema(name))
                .with_context(|| format!("invalid event {name}"))
        })
        .collect::<anyhow::Result<_>>()?;

    let items = parser.items.into_iter().collect::<Option<_>>().context("model was not parsed")?;
    let mut api = StripeApi { catalog, items, components, events };
    remove_unused_components(&mut api);
    Ok(api)
}

impl<'a> Parser<'a> {
    fn new(spec: &'a Spec, catalog: &'a ComponentCatalog) -> Self {
        let mut parser = Self { spec, catalog, component_items: Vec::new(), items: Vec::new() };

        // Reserve slots ahead of time, since components can refer to each other
        // arbitrarily, including in cycles.
        for (component, _) in catalog.iter() {
            let model = ItemId::from_index(parser.items.len());
            parser.items.push(None);
            let id_type = parser.push(Item {
                kind: ItemKind::Id,
                role: ItemRole::Id(component),
                title: None,
                docs: None,
            });
            parser.component_items.push(ComponentItems { model, id_type });
        }
        parser
    }

    fn push(&mut self, item: Item) -> ItemId {
        let id = ItemId::from_index(self.items.len());
        self.items.push(Some(item));
        id
    }

    fn model_type(&self, component: ComponentId) -> Type {
        Type::Item(self.component_items[component.index()].model)
    }

    fn id_type(&self, component: ComponentId) -> Type {
        Type::Item(self.component_items[component.index()].id_type)
    }

    fn parse_model(
        &mut self,
        name: &ComponentName,
        id_component: ComponentId,
    ) -> anyhow::Result<ItemKind> {
        let schema = self.spec.get_component_schema(name);
        match &schema.kind {
            SchemaKind::Object(object) => {
                let mut fields = self.parse_fields(Some(id_component), object)?;
                let object_tag = object.object_tag().map(str::to_owned);
                // Only needed when serializing, so users should not see it.
                if object_tag.is_some() {
                    fields.retain(|field| field.wire_name != "object");
                }
                Ok(ItemKind::Struct { fields, object_tag })
            }
            SchemaKind::Union(options) => {
                let context =
                    SchemaContext { id_component: Some(id_component), ..Default::default() };
                match self.parse_options(context, options, schema)? {
                    ParsedSchema::NewItem(kind) => Ok(kind),
                    ParsedSchema::Type(_) => bail!("expected a union with several options"),
                }
            }
            _ => bail!("expected a struct or union"),
        }
    }

    fn parse_event(&mut self, schema: &Schema) -> anyhow::Result<Event> {
        let event_type = &schema.event.as_ref().context("not an event")?.event_type;
        let docs = schema.description.clone().context("event has no description")?;
        let properties = &schema.as_object().context("expected an object")?.properties;
        ensure!(properties.len() == 1, "expected only an `object` property");
        let payload = properties.get("object").context("expected an `object` property")?;
        let context = SchemaContext::field("object", payload);
        let payload = self.parse_type(context, payload)?;
        Ok(Event { event_type: event_type.clone(), docs, payload })
    }
}

/// Keep only components that requests or events can lead to.
fn remove_unused_components(api: &mut StripeApi) {
    let mut pending =
        api.events.iter().filter_map(|event| event.payload.item()).collect::<Vec<_>>();
    for component in api.components.values() {
        if !component.requests.is_empty() {
            pending.push(component.model);
        }
    }
    let mut visited = HashSet::new();
    let mut used = HashSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let item = api.item(id);
        pending.extend(item.kind.types().into_iter().filter_map(Type::item));
        // Using only the ID of a component still needs the rest of it.
        if let ItemRole::Model(id) | ItemRole::Id(id) = item.role
            && used.insert(id)
        {
            let component = api.component(id);
            pending.push(component.model);
            for request in &component.requests {
                pending.extend(request.params);
                pending.extend(request.returned.item());
                pending.extend(request.error.as_ref().and_then(Type::item));
                pending.extend(request.path_params.iter().filter_map(|param| param.typ.item()));
            }
        }
    }
    api.components.retain(|component, _| used.contains(component));
}

fn parse_package(schema: &Schema) -> Option<String> {
    let package = schema.resource.as_ref()?.in_package.as_ref()?;
    (!package.is_empty()).then(|| package.to_snake_case())
}

fn component_docs(schema: &Schema, url_finder: &UrlFinder, name: &str) -> String {
    let mut docs = match (&schema.description, &schema.title) {
        (Some(description), _) => description.clone(),
        (None, Some(title)) => format!("The resource representing a Stripe {title}"),
        // This case is rare, but possible
        (None, None) => String::new(),
    };
    if let Some(url) = url_finder.url_for_object(name) {
        docs.push_str(&format!("\n\nFor more details see <{url}>.\n"));
    }
    docs
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::stripe_api::{IntegerKind, MapKey, Scalar, Type};
    use crate::test_spec::*;

    #[test]
    fn details_the_spec_leaves_out_are_inferred() {
        let api = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({
                    "id": id(),
                    "default_currency": string(),
                    "trial_days": { "type": "integer" },
                    "created": { "type": "integer", "format": "unix-time" },
                    "deleted": { "type": "boolean", "enum": [true] },
                    "accepted": { "type": "boolean", "enum": [true] },
                    "metadata": { "type": "object", "additionalProperties": string() },
                    "anything": { "type": "object" },
                    "customer": {
                        "anyOf": [string(), reference("customer")],
                        "x-expansionResources": { "oneOf": [reference("customer")] },
                        "nullable": true,
                    },
                }),
            )
            .component("customer", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .definitions()
            .api;
        let charge = model_of(&api, "charge");
        let typ = |field| field_type(&api, charge, field).clone();

        assert_eq!(api.component(component(&api, "charge")).id_type, typ("id").item().unwrap());
        assert_eq!(typ("default_currency"), Type::Scalar(Scalar::Currency));
        assert_eq!(typ("trial_days"), Type::Scalar(Scalar::Integer(IntegerKind::Days)));
        assert_eq!(typ("created"), Type::Scalar(Scalar::Timestamp));
        assert_eq!(typ("deleted"), Type::Scalar(Scalar::AlwaysTrue));
        assert_eq!(typ("accepted"), Type::Scalar(Scalar::Bool));
        assert_eq!(
            typ("metadata"),
            Type::Map(MapKey::String, Box::new(Type::Scalar(Scalar::String)))
        );
        assert_eq!(typ("anything"), Type::Scalar(Scalar::Json));
        assert_eq!(
            typ("customer"),
            Type::Expandable { id_type: id_of(&api, "customer"), maybe_deleted: false }.nullable()
        );
    }

    #[test]
    fn a_deleted_object_uses_the_id_of_its_base() {
        let definitions = TestSpec::new()
            .component("customer", "core", json!({ "id": id() }))
            .component("deleted_customer", "core", json!({ "id": id() }))
            .request(
                "customer",
                "delete",
                "delete",
                "/v1/customers/all",
                json!({}),
                reference("deleted_customer"),
            )
            .request("customer", "get", "list", "/v1/customers", json!({}), reference("customer"))
            .definitions();
        let api = &definitions.api;
        let id_of = |name| item_at(api, model_of(api, name), &["id"]);
        assert_eq!(id_of("deleted_customer"), id_of("customer"));
        let deleted = component(api, "deleted_customer");
        assert_eq!(definitions.rust.components[&deleted].id_type, None);
    }

    #[test]
    fn errors_say_where_the_problem_is() {
        let error = TestSpec::new()
            .component("charge", "core", json!({ "source": { "anyOf": [] } }))
            .try_definitions()
            .err()
            .unwrap();
        assert_eq!(format!("{error:#}"), "invalid charge: in field `source`: union has no options");
    }

    #[test]
    fn components_cannot_be_lists() {
        let list = object(json!({
            "object": string_enum(&["list"]),
            "data": { "type": "array", "items": string() },
        }));
        let error = TestSpec::new().schema("names", list).try_definitions().err().unwrap();
        assert_eq!(format!("{error:#}"), "invalid names: expected a struct, not a list");
    }

    #[test]
    fn an_id_is_kept_even_if_its_component_does_not_use_it() {
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("coupon", "core", json!({ "code": string() }))
            .component("deleted_coupon", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("deleted_coupon"))
            .codegen();
        let api = &codegen.definitions.api;
        let id = item_at(api, model_of(api, "deleted_coupon"), &["id"]);
        assert_eq!(api.component(component(api, "coupon")).id_type, id);
        codegen.print_workspace().unwrap();
    }

    /// `tax.calculation` is an example of a component with a nullable ID.
    #[test]
    fn path_parameters_use_the_id_of_the_object_in_the_path() {
        let path = "/v1/charges/{charge}";
        let api = TestSpec::new()
            .component("charge", "core", json!({ "id": with(id(), "nullable", json!(true)) }))
            .request("charge", "get", "retrieve", path, json!({}), reference("charge"))
            .path_param(path, "get", "charge")
            .definitions()
            .api;
        let charge = api.component(component(&api, "charge"));
        assert_eq!(charge.requests[0].path_params[0].typ, Type::Item(charge.id_type));
    }

    #[test]
    fn path_parameters_have_to_be_usable_as_arguments() {
        let path = "/v1/charges/{type}";
        let error = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .request("charge", "get", "retrieve", path, json!({}), reference("charge"))
            .path_param(path, "get", "type")
            .try_definitions()
            .err()
            .unwrap();
        assert!(format!("{error:#}").contains("unsupported name for path parameter `type`"));
    }

    #[test]
    fn components_are_kept_if_requests_or_events_lead_to_them() {
        let names = ["used", "nested", "in_event", "error", "unused"];
        let spec = TestSpec::new()
            .component("used", "core", json!({ "nested": reference("nested") }))
            .component("nested", "core", json!({ "a": string() }))
            .component("in_event", "core", json!({ "a": string() }))
            .component("unused", "core", json!({ "used": reference("used") }))
            .event("thing.happened", reference("in_event"));
        let api = spec
            .component("charge", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("used"))
            .definitions()
            .api;
        let kept = names.map(|name| api.components.contains_key(&component(&api, name)));
        assert_eq!(kept, [true, true, true, true, false]);
    }
}
