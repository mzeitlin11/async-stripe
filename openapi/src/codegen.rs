use petgraph::prelude::DiGraphMap;
use tracing::info;

use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::output::GeneratedWorkspace;
use crate::place::component_layout::ComponentLayout;
use crate::place::crate_dependencies::crate_dependencies;
use crate::place::crate_inference::CrateInferenceWarning;
use crate::place::item_layout::ItemLayout;
use crate::print::{
    PrintContext, write_crate_table, write_graphs, write_items, write_manifests, write_modules,
    write_object_checks, write_webhooks,
};
use crate::spec::Spec;
use crate::url_finder::UrlFinder;

pub struct CodeGen {
    pub config: CrateConfig,
    pub definitions: Definitions,
    pub layout: ItemLayout,
    pub crate_dependencies: DiGraphMap<Crate, ()>,
    api_version: String,
    version: String,
    pub crate_inference_warnings: Vec<CrateInferenceWarning>,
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

        // A component with no inferable crate is auto-assigned with a warning
        // rather than an error, so the scheduled spec-update job still produces
        // a reviewable change; it reports these through `--emit-warnings`.
        let (request_crates, crate_inference_warnings) =
            definitions.infer_request_crates(&config)?;
        let component_layout = ComponentLayout::new(&definitions, request_crates)?;
        let layout = ItemLayout::new(&definitions, component_layout)?;

        let crate_dependencies = crate_dependencies(&definitions, &layout, &config)?;

        Ok(Self {
            config,
            definitions,
            layout,
            crate_dependencies,
            api_version: spec.version().to_owned(),
            version,
            crate_inference_warnings,
        })
    }

    pub fn print_workspace(&self) -> anyhow::Result<GeneratedWorkspace> {
        let context = self.print_context();
        let mut output = GeneratedWorkspace::default();
        write_manifests(context, &self.crate_dependencies, &self.version, &mut output)?;
        write_modules(context, &self.api_version, &mut output)?;
        write_items(context, &mut output)?;
        write_webhooks(context, &mut output);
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
