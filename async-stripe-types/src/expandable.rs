use std::fmt::{self, Debug, Formatter};

use miniserde::json::Value;
use serde::{Serialize, Serializer};

use crate::{AsCursorOpt, FromCursor, Object};

/// A reference to another object, which includes the object itself if it was expanded.
///
/// By default Stripe only returns the ID for most references. If more detail is
/// necessary, the `expand` parameter can be provided to ask for the whole object.
///
/// This only names the type of the ID, so that using a type does not require
/// everything it could refer to. Read an expanded object with
/// [`Expandable::object`]:
///
/// ```ignore
/// if let Some(customer) = charge.customer.as_ref().and_then(|customer| customer.object()) {
///     println!("{:?}", customer?.email);
/// }
/// ```
///
/// For more details see <https://stripe.com/docs/api/expanding_objects>.
#[derive(Clone)]
pub struct Expandable<I>(Inner<I>);

/// Boxed with its ID, so that a reference is no larger than an ID when it is not
/// expanded, which is most of the time.
enum Inner<I> {
    Id(I),
    Object(Box<Expanded<I>>),
}

struct Expanded<I> {
    id: I,
    json: ExpandedJson,
}

/// Deriving this compiles several functions of `Box` again for every type of ID.
impl<I: Clone> Clone for Inner<I> {
    fn clone(&self) -> Self {
        match self {
            Self::Id(id) => Self::Id(id.clone()),
            Self::Object(expanded) => {
                let Expanded { id, json } = &**expanded;
                Self::Object(Box::new(Expanded { id: id.clone(), json: json.clone() }))
            }
        }
    }
}

impl<I: Debug> Debug for Expandable<I> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        debug(self.id(), self.expanded(), f)
    }
}

fn debug(id: &dyn Debug, expanded: Option<&ExpandedJson>, f: &mut Formatter<'_>) -> fmt::Result {
    f.debug_struct("Expandable").field("id", id).field("expanded", &expanded).finish()
}

/// An object as it was received, which is always a `Value::Object`. It is only
/// read as a type on request, since this does not know which.
///
/// This does not depend on the type of ID, so that its code is compiled once.
struct ExpandedJson(Value);

impl ExpandedJson {
    fn field(&self, key: &str) -> Option<&Value> {
        match &self.0 {
            Value::Object(object) => object.get(key),
            _ => None,
        }
    }

    fn object_type(&self) -> Option<&str> {
        match self.field("object") {
            Some(Value::String(object_type)) => Some(object_type),
            _ => None,
        }
    }

    /// Whether this is what is left of an object that was deleted.
    fn deleted(&self) -> bool {
        matches!(self.field("deleted"), Some(Value::Bool(true)))
    }

    fn to_json(&self) -> String {
        miniserde::json::to_string(&self.0)
    }
}

/// Not derived, since that would be compiled again in every crate that uses it.
impl Clone for ExpandedJson {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Debug for ExpandedJson {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        #[cfg(not(feature = "redact-generated-debug"))]
        return self.0.fmt(f);
        #[cfg(feature = "redact-generated-debug")]
        f.debug_struct("Expanded").field("object_type", &self.object_type()).finish_non_exhaustive()
    }
}

/// Failed to read an expanded object.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ExpandError {
    /// The object was deleted, so little more than its ID is left. This is in
    /// [`Expandable::to_json`].
    Deleted,
    /// The object is of another kind than requested, or not what was expected.
    Mismatch,
}

impl std::fmt::Display for ExpandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Deleted => "expanded object was deleted",
            Self::Mismatch => "expanded object does not match the requested type",
        })
    }
}

impl std::error::Error for ExpandError {}

/// Implemented by types of ID for each object that an [`Expandable`] field with
/// that ID can expand to. Most have only one, so the compiler can infer it.
///
/// This is not implemented by the object, since the compiler never infers which
/// type implements a trait, only the parameters of one.
#[diagnostic::on_unimplemented(
    message = "a field with a `{Self}` cannot be read as `{T}`",
    note = "reading an expanded object needs the feature of that object to be enabled"
)]
pub trait ExpandsTo<T> {}

/// Implemented as if it were another object by IDs that can refer to several
/// kinds. Without this, the compiler would infer the object if only one of their
/// features is enabled, and enabling another would then be a breaking change.
#[doc(hidden)]
#[derive(Debug)]
pub enum SeveralKinds {}

impl<I> Expandable<I> {
    /// A reference that has not been expanded.
    pub fn from_id(id: I) -> Self {
        Self(Inner::Id(id))
    }

    fn expanded(&self) -> Option<&ExpandedJson> {
        match &self.0 {
            Inner::Id(_) => None,
            Inner::Object(expanded) => Some(&expanded.json),
        }
    }

    /// Whether the object was expanded.
    pub fn is_object(&self) -> bool {
        self.expanded().is_some()
    }

    /// Read the object, or `None` if it was not expanded. This builds a new
    /// `T` every time it is called.
    ///
    /// The type only needs to be given for fields that can be several kinds of
    /// object. Use [`Expandable::object_type`] to tell which it is.
    ///
    /// # Errors
    /// If the object was deleted, or cannot be read as a `T`.
    #[doc(alias = "as_object")]
    #[doc(alias = "into_object")]
    pub fn object<T>(&self) -> Option<Result<T, ExpandError>>
    where
        I: ExpandsTo<T>,
        T: Object + miniserde::Deserialize,
    {
        let expanded = self.expanded()?;
        // Similar objects could otherwise be mistaken for each other.
        if T::OBJECT_TYPE.is_some() && T::OBJECT_TYPE != expanded.object_type() {
            return Some(Err(ExpandError::Mismatch));
        }
        if expanded.deleted() {
            return Some(Err(ExpandError::Deleted));
        }
        Some(crate::miniserde_helpers::read_value(&expanded.0).ok_or(ExpandError::Mismatch))
    }

    /// The kind of object, like `charge`, or `None` if it was not expanded.
    pub fn object_type(&self) -> Option<&str> {
        self.expanded()?.object_type()
    }

    /// The JSON of the object, or `None` if it was not expanded. The formatting
    /// and the order of keys can differ from what Stripe sent.
    pub fn to_json(&self) -> Option<String> {
        self.expanded().map(ExpandedJson::to_json)
    }

    /// Take ownership of the object's id.
    pub fn into_id(self) -> I {
        match self.0 {
            Inner::Id(id) => id,
            Inner::Object(expanded) => expanded.id,
        }
    }

    /// Extract the object's id.
    pub fn id(&self) -> &I {
        match &self.0 {
            Inner::Id(id) => id,
            Inner::Object(expanded) => &expanded.id,
        }
    }
}

/// So that a list of these can be paginated, such as `customer.sources`.
impl<I: AsCursorOpt + FromCursor> Object for Expandable<I> {
    type Id = I;
    const OBJECT_TYPE: Option<&'static str> = None;

    fn id(&self) -> &I {
        self.id()
    }

    fn into_id(self) -> I {
        self.into_id()
    }
}

impl<I: Serialize> Serialize for Expandable<I> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.expanded() {
            Some(expanded) => crate::with_serde_json::serialize(&expanded.0, serializer),
            None => self.id().serialize(serializer),
        }
    }
}

#[cfg(feature = "deserialize")]
impl<'de, I: FromCursor> serde::Deserialize<'de> for Expandable<I> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use crate::miniserde_helpers::FromValueOpt;

        let value = crate::with_serde_json::deserialize(deserializer)?;
        Self::from_value(value)
            .ok_or_else(|| serde::de::Error::custom("expected an ID or an object with an ID"))
    }
}

#[doc(hidden)]
mod deser {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::{Object, Value};
    use miniserde::{Deserialize, make_place};

    use super::{Expanded, ExpandedJson, Inner};
    use crate::miniserde_helpers::FromValueOpt;
    use crate::{Expandable, FromCursor};
    make_place!(Place);

    /// Internal implementation details
    pub trait MapBuilder {
        type Out;

        /// Initial state for the builder. Note that this does _not_ match the `Default` trait, it
        /// matches `miniserde::Deserialize::default` -> specifically we need `Option<Option<>>` to
        /// default to `Some(None)`
        fn deser_default() -> Self;

        fn key(&mut self, k: &str) -> miniserde::Result<&mut dyn Visitor>;

        fn take_out(&mut self) -> Option<Self::Out>
        where
            Self::Out: Sized;
    }

    impl<I: FromCursor> Expandable<I> {
        fn from_object(object: Object) -> Option<Self> {
            let Some(Value::String(id)) = object.get("id") else { return None };
            let id = I::from_cursor(id)?;
            Some(Self(Inner::Object(Box::new(Expanded {
                id,
                json: ExpandedJson(Value::Object(object)),
            }))))
        }
    }

    impl<I: FromCursor> Deserialize for Expandable<I> {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct ObjectBuilder<'a, I> {
        out: &'a mut Option<Expandable<I>>,
        object: Object,
        key: Option<String>,
        value: Option<Value>,
    }

    impl<I> ObjectBuilder<'_, I> {
        fn shift(&mut self) {
            if let (Some(key), Some(value)) = (self.key.take(), self.value.take()) {
                self.object.insert(key, value);
            }
        }
    }

    impl<I: FromCursor> Map for ObjectBuilder<'_, I> {
        fn key(&mut self, k: &str) -> miniserde::Result<&mut dyn Visitor> {
            self.shift();
            self.key = Some(k.to_owned());
            Ok(Deserialize::begin(&mut self.value))
        }

        fn finish(&mut self) -> miniserde::Result<()> {
            self.shift();
            let object = std::mem::take(&mut self.object);
            *self.out = Some(Expandable::from_object(object).ok_or(miniserde::Error)?);
            Ok(())
        }
    }

    impl<I: FromCursor> Visitor for Place<Expandable<I>> {
        fn string(&mut self, s: &str) -> miniserde::Result<()> {
            let id = I::from_cursor(s).ok_or(miniserde::Error)?;
            self.out = Some(Expandable::from_id(id));
            Ok(())
        }

        fn map(&mut self) -> miniserde::Result<Box<dyn Map + '_>> {
            Ok(Box::new(ObjectBuilder {
                out: &mut self.out,
                object: Object::new(),
                key: None,
                value: None,
            }))
        }
    }

    impl<I: FromCursor> FromValueOpt for Expandable<I> {
        fn from_value(v: Value) -> Option<Self> {
            match v {
                Value::String(id) => Some(Self::from_id(I::from_cursor(&id)?)),
                Value::Object(object) => Self::from_object(object),
                _ => None,
            }
        }
    }
}

pub use deser::MapBuilder;

#[cfg(test)]
mod tests {
    use smol_str::SmolStr;

    use super::*;

    #[derive(Debug, PartialEq, miniserde::Deserialize)]
    struct Thing {
        id: String,
        name: String,
        parts: Vec<u32>,
    }

    impl Object for Thing {
        type Id = SmolStr;
        const OBJECT_TYPE: Option<&'static str> = Some("thing");

        // Reading an expanded object never asks the object for its ID.
        fn id(&self) -> &SmolStr {
            unreachable!()
        }

        fn into_id(self) -> SmolStr {
            unreachable!()
        }
    }

    impl ExpandsTo<Thing> for SmolStr {}

    const THING: &str = r#"{"id": "th_1", "object": "thing", "name": "first", "parts": [1, 2], "extra": {"a": null, "b": -1.5}}"#;

    fn read(text: &str) -> Expandable<SmolStr> {
        miniserde::json::from_str(text).unwrap()
    }

    #[test]
    fn a_reference_is_no_larger_than_an_id() {
        assert_eq!(size_of::<Option<Expandable<SmolStr>>>(), size_of::<SmolStr>());
    }

    #[test]
    fn an_id_is_not_an_object() {
        let field = read(r#""th_1""#);
        assert_eq!(field.id(), "th_1");
        assert!(!field.is_object());
        assert_eq!(field.object_type(), None);
        assert_eq!(field.to_json(), None);
        assert_eq!(field.object::<Thing>(), None);
        assert_eq!(field.into_id(), "th_1");
    }

    #[test]
    fn an_expanded_object_can_be_read_repeatedly() {
        let field = read(THING);
        assert_eq!(field.id(), "th_1");
        assert_eq!(field.object_type(), Some("thing"));
        for _ in 0..2 {
            let thing = field.object::<Thing>().unwrap().unwrap();
            assert_eq!(thing, Thing { id: "th_1".into(), name: "first".into(), parts: vec![1, 2] });
        }
        assert_eq!(field.into_id(), "th_1");
    }

    #[test]
    fn deleted_and_mismatched_objects_are_told_apart() {
        let deleted = read(r#"{"id": "th_1", "object": "thing", "deleted": true}"#);
        assert_eq!(deleted.object::<Thing>(), Some(Err(ExpandError::Deleted)));
        let other_kind = read(&THING.replace("thing", "widget"));
        assert_eq!(other_kind.object::<Thing>(), Some(Err(ExpandError::Mismatch)));
        let wrong_shape = read(&THING.replace("\"first\"", "3"));
        assert_eq!(wrong_shape.object::<Thing>(), Some(Err(ExpandError::Mismatch)));
    }

    #[test]
    fn serializing_writes_back_what_was_received() {
        let expected: serde_json::Value = serde_json::from_str(THING).unwrap();
        assert_eq!(serde_json::to_value(read(THING)).unwrap(), expected);
        let json = read(THING).to_json().unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&json).unwrap(), expected);
        assert_eq!(serde_json::to_value(read(r#""th_1""#)).unwrap(), "th_1");
    }
}
