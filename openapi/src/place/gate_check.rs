use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, ensure};

use crate::crates::Crate;
use crate::definitions::Definitions;
use crate::place::facade::Facade;
use crate::place::features::{CrateFeature, Feature, FeatureDeclarations, Gate, event_gate};
use crate::place::item_layout::{FileCrate, ItemLayout, SourceFile};

/// Checks that everything is compiled whenever something that uses it is.
/// Otherwise, only users who enable certain features would find out. Features
/// are followed from crate to crate like Cargo does, so this covers the manifests
/// too.
pub struct GateChecker<'a> {
    pub definitions: &'a Definitions,
    pub layout: &'a ItemLayout,
    pub crate_features: &'a BTreeMap<Crate, FeatureDeclarations>,
}

/// The crate that something is used in.
#[derive(Copy, Clone)]
enum User<'a> {
    Generated(Crate),
    Facade(&'a Facade),
}

impl GateChecker<'_> {
    pub fn check_references(
        &self,
        references: &BTreeSet<(SourceFile, SourceFile)>,
        webhook: &Facade,
    ) -> anyhow::Result<()> {
        for &(source, target) in references {
            let source = self.layout.file(source);
            let user = match source.krate {
                FileCrate::Generated(krate) => User::Generated(krate),
                FileCrate::Webhook => User::Facade(webhook),
            };
            self.check(user, &source.gate, target)
                .with_context(|| format!("invalid use in {}", source.path().display()))?;
        }
        for (&component, declarations) in &self.definitions.rust.components {
            if declarations.model.is_some() {
                let types = SourceFile::ComponentTypes(component);
                for krate in self.layout.component(component).reexported_from() {
                    self.check(User::Generated(krate), &self.layout.file(types).gate, types)
                        .with_context(|| format!("invalid export of {}", krate.crate_name()))?;
                }
            }
        }
        for event in &self.definitions.rust.events {
            if let Some(payload) = event.payload.item() {
                let payload = self.layout.item(payload).file;
                self.check(User::Facade(webhook), &event_gate(event), payload)
                    .with_context(|| format!("invalid payload of {}", event.event_type))?;
            }
        }
        Ok(())
    }

    pub fn check_facade(&self, facade: &Facade) -> anyhow::Result<()> {
        for ((gate, _), items) in &facade.exports {
            for &item in items {
                self.check(User::Facade(facade), gate, self.layout.item(item).file)?;
            }
        }
        Ok(())
    }

    /// Check that `target` is available to code in `user` with this gate.
    fn check(&self, user: User<'_>, gate: &Gate, target: SourceFile) -> anyhow::Result<()> {
        let target = self.layout.file(target);
        let cases = match gate.is_empty() {
            true => vec![None],
            false => gate.iter().copied().map(Some).collect(),
        };
        for feature in cases {
            let enabled = match feature {
                Some(feature) => self.enabled_by(user, feature)?,
                None => BTreeSet::new(),
            };
            let is_enabled = |gate: &Feature| match target.krate {
                FileCrate::Generated(krate) => {
                    enabled.contains(&CrateFeature { feature: *gate, krate })
                }
                FileCrate::Webhook => feature == Some(*gate),
            };
            // Facades only depend on most crates if the feature says so itself
            let is_dependency = match (user, target.krate) {
                (User::Facade(facade), FileCrate::Generated(krate)) if krate != Crate::SHARED => {
                    let enables = feature.and_then(|feature| facade.features.get(&feature));
                    enables.into_iter().flatten().any(|enabled| enabled.krate == krate)
                }
                _ => true,
            };
            ensure!(
                is_dependency && (target.gate.is_empty() || target.gate.iter().any(is_enabled)),
                "{} is not compiled {}",
                target.path().display(),
                match feature {
                    Some(feature) => {
                        format!("with only `{}`", feature.name(&self.definitions.names))
                    }
                    None => "without any feature".to_owned(),
                }
            );
        }
        Ok(())
    }

    /// Every feature of generated crates that is enabled along with `feature`.
    fn enabled_by(
        &self,
        user: User<'_>,
        feature: Feature,
    ) -> anyhow::Result<BTreeSet<CrateFeature>> {
        let undeclared = || format!("`{}` is not declared", feature.name(&self.definitions.names));
        let mut pending = match user {
            User::Generated(krate) => vec![CrateFeature { feature, krate }],
            User::Facade(facade) => {
                facade.features.get(&feature).with_context(undeclared)?.iter().copied().collect()
            }
        };
        let mut enabled = BTreeSet::new();
        while let Some(next) = pending.pop() {
            if enabled.insert(next) {
                let enables = self.crate_features[&next.krate].get(&next.feature);
                pending.extend(enables.with_context(|| {
                    let krate = next.krate.crate_name();
                    format!(
                        "{krate} does not have `{}`",
                        next.feature.name(&self.definitions.names)
                    )
                })?);
            }
        }
        Ok(enabled)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::GateChecker;
    use crate::codegen::CodeGen;
    use crate::place::crate_dependencies::file_references;
    use crate::test_spec::*;

    #[test]
    fn missing_features_are_found() {
        let spec = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "part": reference("part") }))
            .component("invoice", "billing", json!({ "id": id(), "part": reference("part") }))
            .schema("part", object(json!({ "a": string() })))
            .event("charge.made", reference("charge"));
        let mut codegen = ["charge", "invoice"].into_iter().fold(spec, TestSpec::list).codegen();
        let check = |codegen: &CodeGen| {
            let CodeGen { definitions, layout, crate_features, webhook_facade, .. } = codegen;
            let references = file_references(definitions, layout).unwrap();
            let checker = GateChecker { definitions, layout, crate_features };
            checker.check_references(&references, webhook_facade)
        };
        check(&codegen).unwrap();

        // Without what the types of a charge enable in the crate with `part`
        for features in codegen.crate_features.values_mut() {
            features.values_mut().for_each(|enables| enables.clear());
        }
        let error = check(&codegen).unwrap_err().root_cause().to_string();
        assert!(error.contains("part.rs is not compiled with only `"), "{error}");
    }

    #[test]
    fn facades_have_to_enable_the_crates_they_export_from() {
        let mut codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("invoice", "billing", json!({ "id": id(), "charge": reference("charge") }))
            .event("invoice.made", reference("invoice"))
            .codegen();
        let check = |codegen: &CodeGen| {
            let CodeGen { definitions, layout, crate_features, webhook_facade, .. } = codegen;
            GateChecker { definitions, layout, crate_features }.check_facade(webhook_facade)
        };
        check(&codegen).unwrap();

        // `billing` still enables `core`, but that does not let others use it
        let charge = component(&codegen.definitions.api, "charge");
        let core = codegen.layout.component(charge).types_crate;
        for enables in codegen.webhook_facade.features.values_mut() {
            enables.retain(|enabled| enabled.krate != core);
        }
        assert!(check(&codegen).is_err());
    }
}
