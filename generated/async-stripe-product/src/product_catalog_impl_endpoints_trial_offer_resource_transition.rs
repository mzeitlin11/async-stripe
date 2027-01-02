#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ProductCatalogImplEndpointsTrialOfferResourceTransition {
    /// The new price to use at the end of the trial offer period.
    ///
    /// The object may have been deleted since, and then cannot be read if expanded.
    /// See `ExpandError::Deleted`.
    pub price: stripe_types::Expandable<stripe_shared::PriceId>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ProductCatalogImplEndpointsTrialOfferResourceTransition {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ProductCatalogImplEndpointsTrialOfferResourceTransition")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ProductCatalogImplEndpointsTrialOfferResourceTransitionBuilder {
    price: Option<stripe_types::Expandable<stripe_shared::PriceId>>,
}

#[allow(
    unused_variables,
    irrefutable_let_patterns,
    clippy::let_unit_value,
    clippy::match_single_binding,
    clippy::single_match
)]
const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::MapBuilder;
    use stripe_types::miniserde_helpers::FromValueOpt;

    make_place!(Place);

    impl Deserialize for ProductCatalogImplEndpointsTrialOfferResourceTransition {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ProductCatalogImplEndpointsTrialOfferResourceTransition>,
        builder: ProductCatalogImplEndpointsTrialOfferResourceTransitionBuilder,
    }

    impl Visitor for Place<ProductCatalogImplEndpointsTrialOfferResourceTransition> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    ProductCatalogImplEndpointsTrialOfferResourceTransitionBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ProductCatalogImplEndpointsTrialOfferResourceTransitionBuilder {
        type Out = ProductCatalogImplEndpointsTrialOfferResourceTransition;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "price" => Deserialize::begin(&mut self.price),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { price: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { price: Some(price) } => Some(Self::Out { price }),
                builder => {
                    *self = builder;
                    None
                }
            }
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

    impl FromValueOpt for ProductCatalogImplEndpointsTrialOfferResourceTransition {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
