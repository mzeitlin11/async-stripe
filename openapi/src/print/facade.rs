use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::PrintContext;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;
use crate::place::facade::Facade;
use crate::place::features::{CrateFeature, Feature};

/// Write the exports and features of the crates that users depend on.
pub fn write_facades(
    context: PrintContext<'_>,
    main: &Facade,
    webhook: &Facade,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    output.write("async-stripe/generated/mod.rs", exports(context, main))?;
    output.write("manifests/async-stripe.toml", features(context, main, Some(webhook)))?;
    output.write("async-stripe-webhook/exports.rs", exports(context, webhook))?;
    output.write("manifests/async-stripe-webhook.toml", features(context, webhook, None))
}

/// Types are exported by name, since the compiler can then say which features
/// are missing. It cannot see through a `*`.
fn exports(context: PrintContext<'_>, facade: &Facade) -> String {
    let definitions = context.definitions;
    let mut out = String::from(
        "// The crate root includes this file, so that errors about missing features refer to it.\n\n",
    );
    for ((gate, krate), items) in &facade.exports {
        let gate = context.gate(gate);
        let names = items.iter().map(|&item| format!("{},", definitions.names.item(item)));
        let _ =
            writeln!(out, "{gate}pub use {}::{{{}}};", krate.lib_name(), names.collect::<String>());
    }
    for (&feature, enabled) in &facade.features {
        for CrateFeature { feature: enabled, krate } in enabled {
            if let Feature::Resource(resource) = *enabled {
                let gate = context.gate(&[feature].into());
                let module = definitions.names.module(resource);
                let _ = writeln!(out, "{gate}pub use {}::{module};", krate.lib_name());
            }
        }
    }
    out
}

/// Declare the features of a facade, which also enable those of `webhook`.
fn features(context: PrintContext<'_>, facade: &Facade, webhook: Option<&Facade>) -> String {
    let definitions = context.definitions;
    let mut features = BTreeMap::new();
    for (feature, enabled) in &facade.features {
        let name = feature.name(&definitions.names);
        let crates = enabled.iter().map(|enabled| enabled.krate).collect::<BTreeSet<_>>();
        let optional = crates.into_iter().filter(|&krate| krate != Crate::SHARED);
        let mut enables =
            optional.map(|krate| format!("dep:{}", krate.crate_name())).collect::<Vec<_>>();
        enables.extend(enabled.iter().map(|&enabled| context.feature_path(enabled)));
        if webhook.is_some_and(|webhook| webhook.features.contains_key(feature)) {
            enables.push(format!("async-stripe-webhook?/{name}"));
        }
        features.insert(name, enables);
    }

    // The docs site describes features with the comments right above them
    let mut manifest = "\n".to_owned();
    for (feature, enables) in &features {
        let _ = writeln!(manifest, "{feature} = {enables:?}");
    }
    let _ = writeln!(manifest, "\n# Every resource\nfull = [");
    for feature in features.keys() {
        let _ = writeln!(manifest, "    \"{feature}\",");
    }
    manifest.push_str("]\n");
    manifest
}
