use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

use indoc::formatdoc;
use petgraph::prelude::DiGraphMap;

use super::PrintContext;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;
use crate::place::features::{CrateFeature, FeatureDeclarations};

pub fn write_manifests(
    context: PrintContext<'_>,
    crate_dependencies: &DiGraphMap<Crate, ()>,
    features: &BTreeMap<Crate, FeatureDeclarations>,
    version: &str,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    for krate in context.config.all() {
        let mut dependencies = crate_dependencies.neighbors(krate).collect::<Vec<_>>();
        dependencies.sort_by_key(|c| c.base_name());
        let names = &context.definitions.names;
        let enable = |enabled: &CrateFeature| match enabled.krate == krate {
            true => enabled.feature.name(names),
            false => context.feature_path(*enabled),
        };
        let features = features[&krate].iter().map(|(feature, enables)| {
            (feature.name(names), enables.iter().map(enable).collect::<Vec<_>>())
        });
        let features = features.collect::<BTreeMap<_, _>>();
        let toml = gen_crate_toml(krate, dependencies, &features, version);
        output.write(PathBuf::from(krate.generated_out_path()).join("Cargo.toml"), toml)?;
    }
    Ok(())
}

fn get_serialization_feature(deps: &[Crate], kind: &str) -> String {
    let mut features = vec![format!("async-stripe-types/{kind}")];
    for dep in deps {
        features.push(format!("{}/{kind}", dep.crate_name()));
    }
    features.into_iter().map(|f| format!(r#""{f}""#)).collect::<Vec<_>>().join(",")
}

fn gen_crate_toml(
    krate: Crate,
    crate_deps: Vec<Crate>,
    crate_features: &BTreeMap<String, Vec<String>>,
    version: &str,
) -> String {
    let mut crate_dep_section = String::new();

    for dep in &crate_deps {
        let dep_name = dep.crate_name();
        let dep_path = format!("../../generated/{dep_name}");
        let _ = writeln!(
            crate_dep_section,
            // release-plz adds an extra space. let's add it here also to prevent churn
            r#"{dep_name} = {{path = "{dep_path}", version = "{version}" }}"#
        );
    }

    // Dependencies only needed for libraries which implement Stripe requests
    let request_deps = if krate == Crate::SHARED {
        None
    } else {
        Some(format!(
            // release-plz adds an extra space. let's add it here also to prevent churn
            r#"async-stripe-client-core = {{path = "../../async-stripe-client-core", version = "{version}" }}"#,
        ))
    };
    let request_deps = request_deps.as_deref().unwrap_or_default();

    let ser_features = get_serialization_feature(&crate_deps, "serialize");
    let deser_features = get_serialization_feature(&crate_deps, "deserialize");
    let redact_debug_features = get_serialization_feature(&crate_deps, "redact-generated-debug");

    let features = gen_feature_section(crate_features);

    let crate_name = krate.crate_name();
    let lib_name = krate.lib_name();
    formatdoc! {
        r#"
        [package]
        name = "{crate_name}"
        version.workspace = true
        description.workspace = true
        edition.workspace = true
        rust-version.workspace = true
        authors.workspace = true
        license.workspace = true
        homepage.workspace = true
        repository.workspace = true
        keywords.workspace = true
        categories.workspace = true

        [lib]
        path = "src/mod.rs"
        name = "{lib_name}"

        [dependencies]
        serde.workspace = true
        serde_json = {{ workspace = true, optional = true }}
        smol_str.workspace = true
        miniserde.workspace = true
        tracing = {{ version = "0.1", default-features = false }}
        async-stripe-types = {{path = "../../async-stripe-types", version = "{version}" }}
        {request_deps}

        {crate_dep_section}

        [features]
        serialize = [{ser_features}]
        deserialize = [{deser_features}, "dep:serde_json"]
        redact-generated-debug = [{redact_debug_features}]
        {features}
        "#
    }
}

fn gen_feature_section(features: &BTreeMap<String, Vec<String>>) -> String {
    let mut section = String::new();
    for (feature, enables) in features {
        let _ = writeln!(section, "{feature} = {enables:?}");
    }
    let all = features.keys().map(|feature| format!("{feature:?}")).collect::<Vec<_>>();
    formatdoc! {
        r#"
        {section}
        full = [{}]

        [package.metadata.docs.rs]
        features = ["full"]
        "#,
        all.join(",\n")
    }
}
