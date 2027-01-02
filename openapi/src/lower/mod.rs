//! Decides how everything in the API is written in Rust.

mod overrides;

use std::collections::{BTreeMap, HashSet};

use anyhow::{bail, ensure};
use indexmap::IndexMap;

use crate::component_catalog::ComponentId;
use crate::names::{component_ident, field_ident, literal_ident, request_ident};
use crate::rust_api::{
    ComponentDeclarations, ComponentUnion, EventVariant, PayloadVariant, RustApi, RustField,
    RustItem, RustItemKind, RustItemRole, RustRequest, RustScalar, RustType, StringVariant,
};
use crate::stripe_api::{
    Component, Event, Field, HttpMethod, IntegerKind, ItemId, ItemKind, ItemRole, MapKey, PageKind,
    Request, Scalar, StripeApi, Type, Variant,
};
use crate::types::RustIdent;

/// Components that only refer to others, although the spec has them contain the
/// whole object. Every request can return `api_errors`, so without this every
/// crate would need all the objects that an error can be about. Some of those
/// contain their last error, so they would also contain themselves and have an
/// infinite size without a `Box`.
const REFERENCE_ONLY: &[&str] = &["api_errors"];

/// Components that others only refer to, although the spec has some contain the
/// whole object. Legacy fields like `charge.source` would otherwise make every
/// user of a charge or customer need all kinds of payment source, including
/// accounts. This also reads them the same way as `customer.default_source`.
const REFERRED_TO: &[&str] = &["payment_source"];

/// Added to fields that may refer to a deleted object, since their type does not
/// show it.
const DELETED_DOCS: &str = "The object may have been deleted since, and then cannot be read if expanded. See `ExpandError::Deleted`.";

/// Lower every component, request and event, along with all items they use.
pub fn lower(api: &StripeApi) -> anyhow::Result<RustApi> {
    let items = lower_used_items(api)?;
    let mut components = IndexMap::new();
    for (&id, component) in &api.components {
        let component_name = api.component_name(id);
        let name = component_ident(component_name);
        let requests = component
            .requests
            .iter()
            .map(|request| lower_request(request, request_ident(request, &name)));
        let lowered = ComponentDeclarations {
            name: component_name.clone(),
            doc_url: component.doc_url.clone(),
            model: Some(component.model),
            id_type: Some(component.id_type).filter(|item| items.contains_key(item)),
            expands_from: Vec::new(),
            merged: Vec::new(),
            requests: requests.collect(),
        };
        components.insert(id, lowered);
    }
    let events =
        api.events.iter().map(|event| lower_event(api, event)).collect::<Result<_, _>>()?;
    let mut rust = RustApi { items, components, events };
    find_expansions(api, &mut rust);
    remove_unused_unions(&mut rust);
    overrides::apply(api, &mut rust)?;
    Ok(rust)
}

/// Lower the items that components, requests and events lead to. The API can
/// have others, like the types of IDs that nothing uses.
fn lower_used_items(api: &StripeApi) -> anyhow::Result<BTreeMap<ItemId, RustItem>> {
    let mut items = BTreeMap::new();
    for component in api.components.values() {
        lower_item_recursively(api, &mut items, component.model, true)?;
        for request in &component.requests {
            if let Some(params) = request.params {
                lower_item_recursively(api, &mut items, params, false)?;
            }
            let path_params = request.path_params.iter().map(|param| &param.typ);
            for item in path_params.chain([&request.returned]).filter_map(Type::item) {
                lower_item_recursively(api, &mut items, item, true)?;
            }
        }
    }
    for item in api.events.iter().filter_map(|event| event.payload.item()) {
        lower_item_recursively(api, &mut items, item, true)?;
    }
    Ok(items)
}

/// Lower an item and everything it refers to, skipping what was already lowered.
fn lower_item_recursively(
    api: &StripeApi,
    items: &mut BTreeMap<ItemId, RustItem>,
    item: ItemId,
    public: bool,
) -> anyhow::Result<()> {
    // Each with the component whose model contains it, if any.
    let mut pending = vec![(item, public, None)];
    while let Some((id, public, holder)) = pending.pop() {
        if items.contains_key(&id) {
            continue;
        }
        let item = api.item(id);
        let mut kind = lower_item_kind(api, &item.kind, public);
        let (role, holder) = match item.role {
            ItemRole::Model(component) => (RustItemRole::Model(component), Some(component)),
            ItemRole::Id(component) => (RustItemRole::Id(component), None),
            ItemRole::Nested => (RustItemRole::Nested, holder),
        };
        if let Some(holder) = holder {
            refer_to_components(api, holder, &mut kind)?;
        }
        let used = kind.types().into_iter().filter_map(RustType::item);
        pending.extend(used.map(|item| (item, true, holder)));
        items.insert(id, RustItem { docs: item.docs.clone(), role, kind });
    }
    Ok(())
}

/// Find the components whose IDs each one can be expanded from: itself, and any
/// unions it belongs to. Deleted objects are left out, so that an ID
/// of one kind of object always has a single type.
fn find_expansions(api: &StripeApi, rust: &mut RustApi) {
    let mut expansions = Vec::new();
    for (&id, component) in &rust.components {
        let Some(model) = component.model else { continue };
        if api.catalog.is_deleted(id) {
            continue;
        }
        match &rust.item(model).kind {
            RustItemKind::ComponentUnion(options) => {
                if component.id_type.is_none() {
                    continue;
                }
                expansions.push((id, id));
                let members = options.variants().into_iter().filter_map(|v| v.typ.item());
                let members = members.filter_map(|member| api.modeled_component(member));
                expansions.extend(members.map(|member| (member, id)));
            }
            _ if rust.id_field(model).is_some() => expansions.push((id, id)),
            _ => {}
        }
    }
    for (component, from) in expansions {
        rust.components[&component].expands_from.push(from);
    }
}

/// Leave out unions that no type or request holds. Fields that expand to one can
/// expand to its members instead, and since a union needs the types of all of
/// them, its crate would depend on all of theirs.
fn remove_unused_unions(rust: &mut RustApi) {
    let returned = rust.components.values().flat_map(|component| &component.requests);
    let used = (rust.items.values().flat_map(|item| item.kind.types()))
        .chain(returned.map(|request| &request.returned))
        .chain(rust.events.iter().map(|event| &event.payload))
        .filter_map(RustType::item)
        .collect::<HashSet<_>>();
    for component in rust.components.values_mut() {
        if let Some(model) = component.model
            && matches!(rust.items[&model].kind, RustItemKind::ComponentUnion(_))
            && !used.contains(&model)
        {
            rust.items.remove(&model);
            component.model = None;
        }
    }
}

fn lower_type(typ: &Type) -> RustType {
    let inner = |typ: &Type| Box::new(lower_type(typ));
    match typ {
        Type::Scalar(scalar) => RustType::Scalar(lower_scalar(*scalar)),
        Type::Item(item) => RustType::Item(*item),
        // Naming only the ID means that types do not need everything they can
        // refer to.
        Type::Expandable { id_type, .. } => {
            RustType::Expandable(Box::new(RustType::Item(*id_type)))
        }
        Type::List(element) => RustType::Vec(inner(element)),
        Type::Page(PageKind::List, element) => RustType::List(inner(element)),
        Type::Page(PageKind::Search, element) => RustType::SearchList(inner(element)),
        Type::Map(MapKey::String, value) => RustType::HashMap(RustScalar::String, inner(value)),
        Type::Map(MapKey::Currency, value) => RustType::HashMap(RustScalar::Currency, inner(value)),
        Type::Nullable(value) => RustType::Option(inner(value)),
    }
}

/// Treat components held by another as if they were expanded, where one of them
/// is an exception listed above.
fn refer_to_components(
    api: &StripeApi,
    holder: ComponentId,
    kind: &mut RustItemKind,
) -> anyhow::Result<()> {
    let refers_to_all = REFERENCE_ONLY.contains(&api.component_name(holder).as_ref());
    for mut typ in kind.types_mut() {
        while let RustType::Option(inner)
        | RustType::Vec(inner)
        | RustType::HashMap(_, inner)
        | RustType::List(inner)
        | RustType::SearchList(inner) = typ
        {
            typ = inner;
        }
        let RustType::Item(item) = *typ else { continue };
        let Some(component) = api.modeled_component(item) else { continue };
        let name = api.component_name(component);
        if refers_to_all || REFERRED_TO.contains(&name.as_ref()) {
            let id_type = api.component(component).id_type;
            if let ItemKind::Struct { fields, .. } = &api.item(item).kind {
                let has_id = fields.iter().any(|field| field.typ.item() == Some(id_type));
                ensure!(has_id, "cannot refer to `{name}`, which has no ID");
            }
            *typ = RustType::Expandable(Box::new(RustType::Item(id_type)));
        }
    }
    Ok(())
}

fn lower_scalar(scalar: Scalar) -> RustScalar {
    match scalar {
        Scalar::Bool => RustScalar::Bool,
        Scalar::AlwaysTrue => RustScalar::AlwaysTrue,
        Scalar::Float => RustScalar::F64,
        Scalar::Integer(IntegerKind::Any) => RustScalar::I64,
        Scalar::Integer(IntegerKind::Count) => RustScalar::U64,
        Scalar::Integer(IntegerKind::Days) => RustScalar::U32,
        Scalar::Integer(IntegerKind::DayOfMonth) => RustScalar::U8,
        Scalar::String => RustScalar::String,
        Scalar::Timestamp => RustScalar::Timestamp,
        Scalar::Currency => RustScalar::Currency,
        Scalar::TimestampRange => RustScalar::RangeQueryTs,
        Scalar::Json => RustScalar::JsonValue,
    }
}

fn lower_field(field: &Field) -> RustField {
    let (value, nullable) = match &field.typ {
        Type::Nullable(value) => (&**value, true),
        value => (value, false),
    };
    let mut typ = lower_type(value);
    // Leaving a value out and sending null are both `None`.
    if nullable || !field.required {
        typ = RustType::Option(typ.into());
    }
    let mut docs = field.docs.clone();
    if value.maybe_deleted() {
        let docs = docs.get_or_insert_default();
        if !docs.is_empty() {
            docs.push_str("\n\n");
        }
        docs.push_str(DELETED_DOCS);
    }
    RustField {
        ident: field_ident(&field.wire_name),
        wire_name: field.wire_name.clone(),
        docs,
        typ,
        required: field.required,
    }
}

fn lower_item_kind(api: &StripeApi, kind: &ItemKind, public: bool) -> RustItemKind {
    match kind {
        ItemKind::Struct { fields, object_tag } => RustItemKind::Struct {
            fields: fields.iter().map(lower_field).collect(),
            object_tag: object_tag.clone(),
            public,
        },
        ItemKind::StringEnum(values) => {
            let variants = values.iter().map(|value| string_variant(value)).collect::<Vec<_>>();
            // Stripe has its own `unknown` value in some enums
            let taken = variants.iter().any(|variant| &*variant.ident == "Unknown");
            let unknown = if taken { "_Unknown" } else { "Unknown" };
            RustItemKind::StringEnum { variants, unknown }
        }
        ItemKind::Union(variants) => match component_union(api, variants) {
            Some(options) => RustItemKind::ComponentUnion(options),
            None => param_enum(variants),
        },
        ItemKind::Id => RustItemKind::Id,
    }
}

fn string_variant(value: &str) -> StringVariant {
    StringVariant { ident: literal_ident(value), value: value.to_owned() }
}

fn param_enum(variants: &[Variant]) -> RustItemKind {
    let mut literals = Vec::new();
    let mut payloads = Vec::new();
    for variant in variants {
        match variant {
            Variant::Literal(value) => literals.push(string_variant(value)),
            Variant::Scalar(scalar) => {
                let scalar = lower_scalar(*scalar);
                let ident = RustIdent::create(scalar.name());
                payloads.push(PayloadVariant { ident, typ: RustType::Scalar(scalar) });
            }
            Variant::Payload { label, typ } => {
                let ident = RustIdent::create(label);
                payloads.push(PayloadVariant { ident, typ: lower_type(typ) });
            }
        }
    }
    RustItemKind::ParamEnum { literals, payloads }
}

/// The union of several components, if there is a way to tell them apart.
fn component_union(api: &StripeApi, variants: &[Variant]) -> Option<ComponentUnion> {
    let members = variants
        .iter()
        .map(|variant| match variant {
            Variant::Payload { typ: Type::Item(item), .. } => api.modeled_component(*item),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let payload = |component| PayloadVariant {
        ident: component_ident(api.component_name(component)),
        typ: RustType::Item(api.component(component).model),
    };
    let tags = members.iter().map(|&member| api.object_tag(member)).collect::<Option<Vec<_>>>();
    // Two members with one tag could not be told apart.
    if let Some(tags) = tags
        && tags.iter().collect::<HashSet<_>>().len() == tags.len()
    {
        let variants = tags.into_iter().zip(&members);
        let variants = variants.map(|(tag, &member)| (tag.to_owned(), payload(member)));
        return Some(ComponentUnion::Tagged(variants.collect()));
    }
    let is_deleted = |deleted, base| api.catalog.base_of_deleted(deleted) == Some(base);
    let (base, deleted) = match *members.as_slice() {
        [base, deleted] if is_deleted(deleted, base) => (base, deleted),
        [deleted, base] if is_deleted(deleted, base) => (base, deleted),
        _ => return None,
    };
    Some(ComponentUnion::MaybeDeleted { base: payload(base), deleted: payload(deleted) })
}

fn lower_request(request: &Request, name: RustIdent) -> RustRequest {
    let path_params = request.path_params.iter().map(|param| RustField {
        ident: param.name.clone(),
        wire_name: param.name.clone(),
        docs: None,
        typ: lower_type(&param.typ),
        required: true,
    });
    RustRequest {
        name,
        docs: request.docs.clone(),
        method: request.method,
        path: request.path.clone(),
        path_params: path_params.collect(),
        params: request.params,
        returned: lower_type(&request.returned),
    }
}

fn lower_event(api: &StripeApi, event: &Event) -> anyhow::Result<EventVariant> {
    Ok(EventVariant {
        ident: RustIdent::create(&event.event_type),
        event_type: event.event_type.clone(),
        docs: event.docs.clone(),
        payload: RustType::Box(Box::new(lower_type(&event.payload))),
        resource: event_resource(api, event)?,
    })
}

/// The resource that an event is about. This is usually its payload, but the
/// payloads of a few events are one of several components. Those are named after
/// a URL: `customer.source.created` is about the resource that is listed at
/// `/customers/{customer}/sources`.
fn event_resource(api: &StripeApi, event: &Event) -> anyhow::Result<Option<ComponentId>> {
    let Some(payload) = event.payload.item() else { return Ok(None) };
    if let Some(component) = api.modeled_component(payload) {
        return Ok(Some(component));
    }
    if !holds_component(api, payload) {
        return Ok(None);
    }
    let mut names = event.event_type.split('.').collect::<Vec<_>>();
    names.pop();
    let name = names.pop().unwrap_or_default();
    let parents = names.iter().map(|parent| format!("/{parent}s/{{{parent}}}"));
    let url = format!("{}/{name}s", parents.collect::<String>());
    let is_listed_at_url = |component: &Component| {
        let mut requests = component.requests.iter();
        requests.any(|request| request.method == HttpMethod::Get && request.path == url)
    };
    let listed = api.components.iter().filter(|(_, component)| is_listed_at_url(component));
    match listed.collect::<Vec<_>>().as_slice() {
        [(component, _)] => Ok(Some(**component)),
        found => bail!(
            "cannot tell which resource `{}` events are about: {} are listed at {url}",
            event.event_type,
            found.len(),
        ),
    }
}

fn holds_component(api: &StripeApi, item: ItemId) -> bool {
    let mut used = api.item(item).kind.types().into_iter().filter_map(Type::item);
    used.any(|used| match api.item(used).kind {
        ItemKind::Id => false,
        _ => api.modeled_component(used).is_some() || holds_component(api, used),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::rust_api::RustType;
    use crate::test_spec::*;

    #[test]
    fn exceptions_only_refer_to_objects() {
        let held = || {
            json!({
                "one": reference("charge"),
                "several": { "type": "array", "items": reference("charge") },
                "by_name": { "type": "object", "additionalProperties": reference("charge") },
            })
        };
        let mut fields = held();
        fields["nested"] = object(held());
        let definitions = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .schema("api_errors", object(fields))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("api_errors"))
            .definitions();
        let model = model_of(&definitions.api, "api_errors");
        let nested = rust_item_at(&definitions.rust, model, &["nested"]);
        let id = || {
            let id_type = id_of(&definitions.api, "charge");
            RustType::Expandable(Box::new(RustType::Item(id_type)))
        };
        for item in [model, nested] {
            let typ = |name: &str| {
                let fields = definitions.rust.fields(item).iter();
                let mut found = fields.filter(|field| field.wire_name == name);
                found.next().unwrap().typ.strip_option().clone()
            };
            assert_eq!(typ("one"), id());
            assert_eq!(typ("several"), RustType::Vec(Box::new(id())));
            let RustType::HashMap(_, value) = typ("by_name") else { panic!("not a map") };
            assert_eq!(*value, id());
        }
    }

    #[test]
    fn events_have_to_be_about_one_resource() {
        let list = |spec: TestSpec, name: &str, url: &str| {
            spec.request(name, "get", "list", url, json!({}), reference(name))
        };
        let either = json!({ "anyOf": [reference("charge"), reference("refund")] });
        let spec = || {
            TestSpec::new()
                .component("charge", "core", json!({ "id": id() }))
                .component("refund", "core", json!({ "id": id() }))
                .event("part.made", either.clone())
                .event("part.odd", object(json!({ "a": string() })))
        };
        let error = |spec: TestSpec| spec.try_definitions().err().unwrap().to_string();
        assert!(error(spec()).contains("`part.made` events are about: 0 are listed at /parts"));

        let charges = list(spec(), "charge", "/v1/parts");
        let definitions = charges.definitions();
        let resources = definitions.rust.events.iter().map(|event| event.resource);
        assert_eq!(
            resources.collect::<Vec<_>>(),
            [Some(component(&definitions.api, "charge")), None]
        );

        let refunds =
            spec().request("refund", "post", "create", "/v1/parts", json!({}), reference("refund"));
        assert!(error(refunds).contains("0 are listed at /parts"));
    }
}
