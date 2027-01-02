/// The resource representing a Stripe Polymorphic
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(feature = "deserialize", serde(tag = "object"))]
pub enum PaymentSource {
    #[cfg_attr(feature = "deserialize", serde(rename = "account"))]
    Account(stripe_shared::Account),
    #[cfg_attr(feature = "deserialize", serde(rename = "bank_account"))]
    BankAccount(stripe_shared::BankAccount),
    #[cfg_attr(feature = "deserialize", serde(rename = "card"))]
    Card(stripe_shared::Card),
    #[cfg_attr(feature = "deserialize", serde(rename = "source"))]
    Source(stripe_shared::Source),
}

#[derive(Default)]
pub struct PaymentSourceBuilder {
    inner: stripe_types::miniserde_helpers::ObjectBuilderInner,
}

const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::MapBuilder;
    use stripe_types::miniserde_helpers::FromValueOpt;

    use super::*;

    make_place!(Place);

    struct Builder<'a> {
        out: &'a mut Option<PaymentSource>,
        builder: PaymentSourceBuilder,
    }

    impl Deserialize for PaymentSource {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    impl Visitor for Place<PaymentSource> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder { out: &mut self.out, builder: Default::default() }))
        }
    }

    impl Map for Builder<'_> {
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.builder.key(k)
        }

        fn finish(&mut self) -> Result<()> {
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }
    }

    impl MapBuilder for PaymentSourceBuilder {
        type Out = PaymentSource;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.inner.key_inner(k)
        }

        fn deser_default() -> Self {
            Self::default()
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            let (k, o) = self.inner.finish_inner()?;
            PaymentSource::construct(&k, o)
        }
    }

    impl PaymentSource {
        fn construct(key: &str, o: miniserde::json::Object) -> Option<Self> {
            Some(match key {
                "account" => Self::Account(FromValueOpt::from_value(Value::Object(o))?),
                "bank_account" => Self::BankAccount(FromValueOpt::from_value(Value::Object(o))?),
                "card" => Self::Card(FromValueOpt::from_value(Value::Object(o))?),
                "source" => Self::Source(FromValueOpt::from_value(Value::Object(o))?),

                _ => {
                    tracing::warn!("Unknown object type '{}' for enum '{}'", key, "PaymentSource");
                    return None;
                }
            })
        }
    }

    impl FromValueOpt for PaymentSource {
        fn from_value(v: Value) -> Option<Self> {
            let (typ, obj) = stripe_types::miniserde_helpers::extract_object_discr(v)?;
            Self::construct(&typ, obj)
        }
    }
};

#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentSource {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentSource").finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for PaymentSource {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Account(object) => object.serialize(s),
            Self::BankAccount(object) => object.serialize(s),
            Self::Card(object) => object.serialize(s),
            Self::Source(object) => object.serialize(s),
        }
    }
}
impl stripe_types::Object for PaymentSource {
    type Id = smol_str::SmolStr;
    const OBJECT_TYPE: Option<&'static str> = None;
    fn id(&self) -> &Self::Id {
        match self {
            Self::Account(v) => v.id.inner(),
            Self::BankAccount(v) => v.id.inner(),
            Self::Card(v) => v.id.inner(),
            Self::Source(v) => v.id.inner(),
        }
    }

    fn into_id(self) -> Self::Id {
        match self {
            Self::Account(v) => v.id.into_inner(),
            Self::BankAccount(v) => v.id.into_inner(),
            Self::Card(v) => v.id.into_inner(),
            Self::Source(v) => v.id.into_inner(),
        }
    }
}
impl stripe_types::ExpandsTo<PaymentSource> for stripe_shared::PaymentSourceId {}
