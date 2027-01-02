use std::collections::BTreeMap;

use anyhow::Context;
use petgraph::prelude::DiGraphMap;
use tracing::info;

use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::output::GeneratedWorkspace;
use crate::place::component_layout::ComponentLayout;
use crate::place::crate_dependencies::{crate_dependencies, file_references};
use crate::place::facade::Facade;
use crate::place::features::{FeatureDeclarations, crate_features};
use crate::place::gate_check::GateChecker;
use crate::place::item_layout::ItemLayout;
use crate::print::{
    PrintContext, write_crate_table, write_facades, write_graphs, write_items, write_manifests,
    write_modules, write_object_checks, write_webhooks,
};
use crate::spec::Spec;
use crate::url_finder::UrlFinder;

pub struct CodeGen {
    pub config: CrateConfig,
    pub definitions: Definitions,
    pub layout: ItemLayout,
    pub crate_dependencies: DiGraphMap<Crate, ()>,
    pub crate_features: BTreeMap<Crate, FeatureDeclarations>,
    pub facade: Facade,
    pub webhook_facade: Facade,
    api_version: String,
    version: String,
}

impl CodeGen {
    pub fn new(
        spec: Spec,
        url_finder: UrlFinder,
        version: String,
        config: CrateConfig,
    ) -> anyhow::Result<Self> {
        let definitions = Definitions::new(&spec, &url_finder)?;
        info!("Finished deciding on types");

        let owners = definitions.component_owners(&config)?;
        let component_layout = ComponentLayout::new(&definitions, owners);
        let layout = ItemLayout::new(&definitions, component_layout)?;

        let references = file_references(&definitions, &layout)?;
        let crate_dependencies = crate_dependencies(&layout, &references, &config)?;
        let crate_features = crate_features(&definitions, &layout, &crate_dependencies, &config);
        let facade = Facade::main(&definitions, &layout);
        let webhook_facade = Facade::webhook(&definitions, &layout);
        let checker = GateChecker {
            definitions: &definitions,
            layout: &layout,
            crate_features: &crate_features,
        };
        checker.check_references(&references, &webhook_facade)?;
        checker.check_facade(&facade).context("invalid export of async-stripe")?;
        checker.check_facade(&webhook_facade).context("invalid export of async-stripe-webhook")?;

        Ok(Self {
            config,
            definitions,
            layout,
            crate_dependencies,
            crate_features,
            facade,
            webhook_facade,
            api_version: spec.version().to_owned(),
            version,
        })
    }

    /// Components in the shared crate only because nothing uses them. The
    /// scheduled spec-update job reports these through `--emit-warnings`.
    pub fn unused_components(&self) -> Vec<&str> {
        let components = self.definitions.rust.components.iter();
        let unused = components.filter(|&(&id, _)| self.layout.component(id).owners.is_empty());
        let mut names = unused.map(|(_, component)| component.name.as_ref()).collect::<Vec<&str>>();
        names.sort_unstable();
        names
    }

    pub fn print_workspace(&self) -> anyhow::Result<GeneratedWorkspace> {
        let context = self.print_context();
        let mut output = GeneratedWorkspace::default();
        write_manifests(
            context,
            &self.crate_dependencies,
            &self.crate_features,
            &self.version,
            &mut output,
        )?;
        write_modules(context, &self.api_version, &mut output)?;
        write_items(context, &mut output)?;
        write_webhooks(context, &mut output)?;
        write_facades(context, &self.facade, &self.webhook_facade, &mut output)?;
        write_crate_table(context, &mut output)?;
        write_object_checks(context, &mut output)?;
        Ok(output)
    }

    pub fn print_graphs(&self) -> anyhow::Result<GeneratedWorkspace> {
        let mut output = GeneratedWorkspace::default();
        write_graphs(self.print_context(), &self.crate_dependencies, &mut output)?;
        Ok(output)
    }

    fn print_context(&self) -> PrintContext<'_> {
        PrintContext { definitions: &self.definitions, layout: &self.layout, config: &self.config }
    }
}
