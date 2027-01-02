//! What Stripe's API contains, independent of how it will look in Rust.
//!
//! Every declaration is an [`Item`] with an [`ItemId`], and types refer to each
//! other only by ID. Nothing changes this after it is parsed: `lower` builds the
//! Rust declarations in `rust_api` from it, using the same IDs.

use indexmap::IndexMap;

use crate::component_catalog::{ComponentCatalog, ComponentId};
use crate::types::{ComponentName, index_id};

index_id! {
    /// Identity of one declaration, allocated when its schema is parsed.
    ItemId
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Type {
    Scalar(Scalar),
    Item(ItemId),
    /// Either an ID or the component it belongs to. Refers to the type of the ID.
    Expandable {
        id_type: ItemId,
        /// Whether the object can be one that was deleted.
        maybe_deleted: bool,
    },
    List(Box<Type>),
    /// Stripe's own list objects, which carry pagination details.
    Page(PageKind, Box<Type>),
    Map(MapKey, Box<Type>),
    Nullable(Box<Type>),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Scalar {
    Bool,
    /// A marker that is always `true` when present, like `deleted`.
    AlwaysTrue,
    Float,
    Integer(IntegerKind),
    String,
    Timestamp,
    Currency,
    /// A timestamp, or bounds for one.
    TimestampRange,
    /// Any JSON value.
    Json,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum IntegerKind {
    Any,
    Count,
    Days,
    DayOfMonth,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum PageKind {
    List,
    Search,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum MapKey {
    String,
    Currency,
}

impl Type {
    pub fn nullable(self) -> Self {
        match self {
            Self::Nullable(_) => self,
            _ => Self::Nullable(Box::new(self)),
        }
    }

    /// Whether this contains objects that may have been deleted.
    pub fn maybe_deleted(&self) -> bool {
        match self {
            Self::Expandable { maybe_deleted, .. } => *maybe_deleted,
            Self::Scalar(_) | Self::Item(_) => false,
            Self::List(inner)
            | Self::Page(_, inner)
            | Self::Map(_, inner)
            | Self::Nullable(inner) => inner.maybe_deleted(),
        }
    }

    /// The item this type refers to. A type never refers to more than one.
    pub fn item(&self) -> Option<ItemId> {
        match self {
            Self::Scalar(_) => None,
            Self::Item(item) | Self::Expandable { id_type: item, .. } => Some(*item),
            Self::List(inner)
            | Self::Page(_, inner)
            | Self::Map(_, inner)
            | Self::Nullable(inner) => inner.item(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub role: ItemRole,
    /// The schema's title, a hint for naming.
    pub title: Option<String>,
    pub docs: Option<String>,
}

/// What an item is to the API.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ItemRole {
    /// A component itself, like `charge`.
    Model(ComponentId),
    /// The type of a component's ID.
    Id(ComponentId),
    /// Anything declared inline. It belongs to the only item, request or event
    /// that uses it.
    Nested,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ItemKind {
    Struct {
        fields: Vec<Field>,
        /// The constant value of a component's `object` field, which is left
        /// out of `fields`.
        object_tag: Option<String>,
    },
    Union(Vec<Variant>),
    /// A set of known strings.
    StringEnum(Vec<String>),
    /// The ID type of a component.
    Id,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Field {
    pub wire_name: String,
    pub docs: Option<String>,
    pub typ: Type,
    pub required: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Variant {
    /// A constant string.
    Literal(String),
    /// A scalar that the spec does not name.
    Scalar(Scalar),
    Payload {
        /// What the spec calls this option.
        label: String,
        typ: Type,
    },
}

impl ItemKind {
    /// The types of all fields and variants, apart from unnamed scalars.
    pub fn types(&self) -> Vec<&Type> {
        match self {
            Self::Struct { fields, .. } => fields.iter().map(|field| &field.typ).collect(),
            Self::Union(variants) => variants
                .iter()
                .filter_map(|variant| match variant {
                    Variant::Literal(_) | Variant::Scalar(_) => None,
                    Variant::Payload { typ, .. } => Some(typ),
                })
                .collect(),
            Self::StringEnum(_) | Self::Id => Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Component {
    pub model: ItemId,
    /// The type of the component's ID, even if nothing uses it.
    pub id_type: ItemId,
    pub requests: Vec<Request>,
    /// The spec's `in_package` label.
    pub package: Option<String>,
    pub doc_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: HttpMethod,
    /// The path without its `/v1` prefix.
    pub path: String,
    /// The snake case name of the operation, like `retrieve`.
    pub name: String,
    pub docs: Option<String>,
    pub path_params: Vec<PathParam>,
    /// A struct of the query or body parameters.
    pub params: Option<ItemId>,
    pub returned: Type,
    /// What is returned if the request fails.
    /// Only the handwritten clients use this, so it is not part of what is generated for
    /// a request.
    pub error: Option<Type>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, serde::Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum HttpMethod {
    Get,
    Post,
    Delete,
}

#[derive(Debug, Clone)]
pub struct PathParam {
    pub name: String,
    pub typ: Type,
}

/// A webhook event.
#[derive(Debug, Clone)]
pub struct Event {
    pub event_type: String,
    pub docs: String,
    pub payload: Type,
}

pub struct StripeApi {
    pub catalog: ComponentCatalog,
    pub items: Vec<Item>,
    pub components: IndexMap<ComponentId, Component>,
    pub events: Vec<Event>,
}

impl StripeApi {
    #[track_caller]
    pub fn item(&self, item: ItemId) -> &Item {
        &self.items[item.index()]
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> &Component {
        &self.components[&component]
    }

    #[track_caller]
    pub fn component_name(&self, component: ComponentId) -> &ComponentName {
        self.catalog.name(component)
    }

    /// The component that `item` is the model of, if it is one.
    pub fn modeled_component(&self, item: ItemId) -> Option<ComponentId> {
        match self.item(item).role {
            ItemRole::Model(component) => Some(component),
            ItemRole::Id(_) | ItemRole::Nested => None,
        }
    }

    /// The nested item that `typ` refers to, if it is one.
    pub fn as_nested_item(&self, typ: &Type) -> Option<ItemId> {
        typ.item().filter(|&item| self.item(item).role == ItemRole::Nested)
    }

    /// The constant `object` value of a component's model.
    pub fn object_tag(&self, component: ComponentId) -> Option<&str> {
        match &self.item(self.component(component).model).kind {
            ItemKind::Struct { object_tag, .. } => object_tag.as_deref(),
            _ => None,
        }
    }
}
