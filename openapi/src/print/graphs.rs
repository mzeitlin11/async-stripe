use petgraph::dot::{Config, Dot};
use petgraph::graphmap::{DiGraphMap, NodeTrait};

use super::PrintContext;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;

/// Write the component and crate graphs in DOT format.
pub fn write_graphs(
    PrintContext { definitions, .. }: PrintContext<'_>,
    crate_dependencies: &DiGraphMap<Crate, ()>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let components =
        with_labels(&definitions.references, |id| &definitions.rust.component(id).name);
    let dot = &[Config::EdgeNoLabel];
    output.write(
        "graphs/components_graph.txt",
        format!("{:?}", Dot::with_config(&components, dot)),
    )?;
    output
        .write("graphs/crate_graph.txt", format!("{:?}", Dot::with_config(crate_dependencies, dot)))
}

/// The same graph, with nodes that are printed as their names.
fn with_labels<N: NodeTrait, L: NodeTrait, E>(
    graph: &DiGraphMap<N, E>,
    label: impl Fn(N) -> L,
) -> DiGraphMap<L, ()> {
    let mut labeled = DiGraphMap::new();
    for node in graph.nodes() {
        labeled.add_node(label(node));
    }
    for (from, to, _) in graph.all_edges() {
        labeled.add_edge(label(from), label(to), ());
    }
    labeled
}
