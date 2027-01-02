use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail, ensure};
use serde::Deserialize;

use crate::component_catalog::{ComponentCatalog, ComponentId};

/// Crates are ordered like in `gen_crates.toml`, where each can only depend on
/// those before it.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Crate {
    /// The position in the configuration. This comes first, so that crates are
    /// compared by it.
    index: usize,
    base_name: &'static str,
}

impl Crate {
    pub const SHARED: Self = Self { index: 0, base_name: "shared" };

    pub fn base_name(self) -> &'static str {
        self.base_name
    }

    pub fn generated_out_path(self) -> String {
        format!("crates/{}", self.crate_name())
    }

    pub fn lib_name(self) -> String {
        format!("stripe_{}", self.base_name)
    }

    pub fn crate_name(self) -> String {
        format!("async-stripe-{}", self.base_name)
    }

    pub fn get_path(self) -> PathBuf {
        PathBuf::from(self.generated_out_path()).join("src")
    }

    pub fn get_path_to_mod(self) -> PathBuf {
        self.get_path().join("mod.rs")
    }
}

/// Information about an automatically generated crate.
#[derive(Deserialize)]
pub struct CrateGen {
    /// Name of the crate
    pub name: String,
    /// Component paths which should live in this crate
    #[serde(default)]
    pub paths: Vec<String>,
    /// Package names which should live in this crate
    #[serde(default)]
    pub packages: Vec<String>,
    /// Used to generate a top-level comment for the crate.
    pub description: String,
}

#[derive(Deserialize)]
pub struct CrateInfo {
    pub crates: Vec<CrateGen>,
}

/// Owned package configuration for one generation run. Crates are kept in the
/// order they are configured, and each can only depend on those before it.
pub struct CrateConfig {
    crates: Vec<(Crate, CrateGen)>,
}

impl CrateConfig {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let contents = read_to_string(path)
            .with_context(|| format!("could not read crate configuration {}", path.display()))?;
        let info = toml::from_str(&contents)
            .with_context(|| format!("could not parse crate configuration {}", path.display()))?;
        Self::new(info).with_context(|| format!("invalid crate configuration {}", path.display()))
    }

    pub fn new(info: CrateInfo) -> anyhow::Result<Self> {
        let mut names = HashSet::new();
        for configured in &info.crates {
            ensure!(!configured.name.is_empty(), "crate configuration contains an empty name");
            ensure!(
                names.insert(configured.name.as_str()),
                "crate `{}` is configured more than once",
                configured.name
            );
        }
        ensure!(
            names.contains("shared"),
            "crate configuration must contain exactly one `shared` crate"
        );
        // The configuration is loaded once, so its names can live as long as the process.
        let crates = info.crates.into_iter().enumerate().map(|(index, info)| {
            let krate = match info.name.as_str() {
                "shared" => Crate::SHARED,
                name => Crate { index: index + 1, base_name: name.to_owned().leak() },
            };
            (krate, info)
        });
        let crates = crates.collect();
        Ok(Self { crates })
    }

    pub fn all(&self) -> impl ExactSizeIterator<Item = Crate> + '_ {
        self.crates.iter().map(|(krate, _)| *krate)
    }

    fn get(&self, krate: Crate) -> &CrateGen {
        &self.crates.iter().find(|(id, _)| *id == krate).expect("crate is not configured").1
    }

    pub fn doc_comment(&self, krate: Crate) -> &str {
        &self.get(krate).description
    }
}

#[cfg(test)]
pub fn test_config() -> CrateConfig {
    CrateConfig::new(toml::from_str(include_str!("../gen_crates.toml")).unwrap()).unwrap()
}

#[cfg(test)]
pub fn test_crate(name: &str, paths: &[&str], packages: &[&str]) -> CrateGen {
    CrateGen {
        name: name.to_owned(),
        paths: paths.iter().map(|&path| path.to_owned()).collect(),
        packages: packages.iter().map(|&package| package.to_owned()).collect(),
        description: String::new(),
    }
}

/// The crates that `gen_crates.toml` chooses for components and packages.
pub struct ResolvedCrateConfig {
    by_component: HashMap<ComponentId, Crate>,
    by_package: HashMap<String, Crate>,
}

impl ResolvedCrateConfig {
    pub fn from_catalog(config: &CrateConfig, catalog: &ComponentCatalog) -> anyhow::Result<Self> {
        let mut by_component = HashMap::new();
        let mut by_package = HashMap::new();

        for krate in config.all() {
            let configured = config.get(krate);

            for path in &configured.paths {
                let component =
                    catalog.id(path).with_context(|| format!("unknown component `{path}`"))?;
                if let Some(previous) = by_component.insert(component, krate) {
                    bail!(
                        "component `{path}` is assigned to both crate `{}` and crate `{}`",
                        previous.base_name(),
                        krate.base_name()
                    );
                }
            }

            for package in &configured.packages {
                if let Some(previous) = by_package.insert(package.clone(), krate) {
                    bail!(
                        "package `{package}` is assigned to both crate `{}` and crate `{}`",
                        previous.base_name(),
                        krate.base_name()
                    );
                }
            }
        }

        Ok(Self { by_component, by_package })
    }

    /// Assign the crate a package should live in. Every package is expected to
    /// be specified in `gen_crates.toml`.
    pub fn crate_for_package(&self, package: &str) -> anyhow::Result<Crate> {
        self.by_package.get(package).copied().ok_or_else(|| {
            let mut configured = self.by_package.keys().map(String::as_str).collect::<Vec<_>>();
            configured.sort_unstable();
            anyhow!(
                "no crate mapping found for package `{package}`; add it to gen_crates.toml (configured packages: {})",
                configured.join(", ")
            )
        })
    }

    pub fn crate_for_component(&self, component: ComponentId) -> Option<Crate> {
        self.by_component.get(&component).copied()
    }
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use super::{
        Crate, CrateConfig, CrateGen, CrateInfo, ResolvedCrateConfig, test_config, test_crate,
    };
    use crate::component_catalog::ComponentCatalog;
    use crate::types::ComponentName;

    fn catalog() -> ComponentCatalog {
        ComponentCatalog::from_names(
            [ComponentName::new("charge".into()), ComponentName::new("invoice".into())].into(),
        )
    }

    fn config(crates: Vec<CrateGen>) -> CrateConfig {
        CrateConfig::new(CrateInfo { crates }).unwrap()
    }

    #[test]
    fn resolves_paths_to_component_ids() {
        let catalog = catalog();
        let info = config(vec![
            test_crate("core", &["charge"], &["core"]),
            test_crate("shared", &[], &[]),
        ]);
        let resolved = ResolvedCrateConfig::from_catalog(&info, &catalog).unwrap();

        let charge = catalog.id("charge").unwrap();
        assert_eq!(resolved.crate_for_component(charge).unwrap().base_name(), "core");
        assert_eq!(resolved.crate_for_package("core").unwrap().base_name(), "core");
    }

    #[test]
    fn rejects_duplicate_component_owners() {
        let info = config(vec![
            test_crate("core", &["charge"], &[]),
            test_crate("payment", &["charge"], &[]),
            test_crate("shared", &[], &[]),
        ]);
        let error = ResolvedCrateConfig::from_catalog(&info, &catalog()).err().unwrap().to_string();

        assert!(error.contains("assigned to both crate `core` and crate `payment`"));
    }

    #[test]
    fn unknown_components_are_rejected() {
        let info = config(vec![test_crate("shared", &["charg"], &[])]);
        let error = ResolvedCrateConfig::from_catalog(&info, &catalog()).err().unwrap().to_string();

        assert!(error.contains("unknown component `charg`"));
    }

    /// These lists are handwritten. Without this, users would only notice a missing
    /// crate by its types, such as from sensitive fields in debug output.
    #[test]
    fn handwritten_features_include_every_crate() {
        let config = test_config();
        for package in ["async-stripe", "async-stripe-webhook"] {
            let manifest = read_to_string(format!("../{package}/Cargo.toml")).unwrap();
            let manifest: toml::Value = toml::from_str(&manifest).unwrap();
            for feature in ["serialize", "deserialize", "redact-generated-debug"] {
                let enabled = manifest["features"][feature].as_array().unwrap();
                for krate in config.all() {
                    let name = krate.crate_name();
                    // Only the shared crate is not optional
                    let optional = if krate == Crate::SHARED { "" } else { "?" };
                    let expected = format!("{name}{optional}/{feature}");
                    assert!(
                        enabled.iter().any(|enabled| enabled.as_str() == Some(&expected)),
                        "`{feature}` of {package} does not enable `{expected}`"
                    );
                }
            }
        }
    }
}
