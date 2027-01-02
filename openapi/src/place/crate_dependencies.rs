use std::collections::BTreeSet;

use anyhow::ensure;
use petgraph::prelude::DiGraphMap;

use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::place::item_layout::{FileCrate, ItemLayout, ItemPlacement, SourceFile};
use crate::rust_api::RustType;
use crate::types::RustIdent;

/// Every pair of files where the first uses an item in the second. Fails if that
/// item is only visible in its own file.
pub fn file_references(
    definitions: &Definitions,
    layout: &ItemLayout,
) -> anyhow::Result<BTreeSet<(SourceFile, SourceFile)>> {
    let mut references = BTreeSet::new();
    let mut add = |source, typ: &RustType, user: &RustIdent| {
        let Some(item) = typ.item() else { return Ok(()) };
        let ItemPlacement { file, exported } = layout.item(item);
        let name = definitions.names.item(item);
        ensure!(
            file == source || exported,
            "{user} in {source:?} uses {name}, which is private to {file:?}"
        );
        if file != source {
            references.insert((source, file));
        }
        Ok(())
    };
    for (item, placement) in layout.iter() {
        for typ in definitions.rust.item(item).kind.types() {
            add(placement.file, typ, definitions.names.item(item))?;
        }
    }
    for (&id, component) in &definitions.rust.components {
        for request in &component.requests {
            // Setters name the type of each parameter.
            let params = request.params.iter().flat_map(|&item| definitions.rust.fields(item));
            let fields = request.path_params.iter().chain(params);
            for typ in fields.map(|field| &field.typ).chain([&request.returned]) {
                add(SourceFile::ComponentRequests(id), typ, &request.name)?;
            }
        }
    }
    Ok(references)
}

/// Dependencies needed by the references between files. Crates only reexport
/// from the shared one, which they always depend on. Fails if a crate uses one
/// after it, since Cargo does not allow cycles.
pub fn crate_dependencies(
    layout: &ItemLayout,
    references: &BTreeSet<(SourceFile, SourceFile)>,
    config: &CrateConfig,
) -> anyhow::Result<DiGraphMap<Crate, ()>> {
    let mut graph = DiGraphMap::new();
    for krate in config.all() {
        graph.add_node(krate);
        // Users can expect every crate to depend on the shared one, whether or
        // not it needs to yet. This includes crates that only reexport its types.
        if krate != Crate::SHARED {
            graph.add_edge(krate, Crate::SHARED, ());
        }
    }
    for &(source, target) in references {
        // The webhook crate is not generated, so its dependencies are not either.
        if let (FileCrate::Generated(source), FileCrate::Generated(target)) =
            (layout.file(source).krate, layout.file(target).krate)
            && source != target
        {
            ensure!(
                target < source,
                "{} uses {}, which comes after it",
                source.crate_name(),
                target.crate_name()
            );
            graph.add_edge(source, target, ());
        }
    }
    Ok(graph)
}
