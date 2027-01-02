use tabled::settings::Style;
use tabled::{Table, Tabled};

use super::PrintContext;
use crate::output::GeneratedWorkspace;

/// Write a table of the feature of every resource, and where its code is.
pub fn write_crate_table(
    PrintContext { definitions, layout, .. }: PrintContext<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    #[derive(Tabled)]
    struct Row {
        #[tabled(rename = "Feature")]
        feature: String,
        #[tabled(rename = "Resource")]
        resource: String,
        #[tabled(rename = "Crate")]
        krate: String,
    }

    let mut resources = definitions.resources().into_iter().collect::<Vec<_>>();
    resources.sort_unstable_by_key(|&id| definitions.names.module(id));
    let rows = resources.into_iter().map(|id| {
        let component = definitions.rust.component(id);
        let feature = definitions.names.module(id);
        let ident = definitions.names.component(id);
        let placement = layout.component(id);
        let (feature, krate) = if component.requests.is_empty() {
            (format!("`{feature}` (events only)"), placement.types_crate)
        } else {
            (format!("`{feature}`"), placement.request_crate())
        };
        Row {
            feature,
            resource: match &component.doc_url {
                Some(url) => format!("[{ident}]({url})"),
                None => ident.to_string(),
            },
            krate: krate.crate_name(),
        }
    });
    let mut table = Table::new(rows);
    table.with(Style::markdown());
    let intro =
        "Each resource has a feature in `async-stripe`, which exports it from the crate it is in.";
    output.write("crate_info.md", format!("{intro}\n\n{table}"))
}
