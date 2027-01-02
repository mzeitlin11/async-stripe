use std::path::PathBuf;

use anyhow::ensure;

use super::{FilePrinter, PrintContext};
use crate::component_catalog::ComponentId;
use crate::output::GeneratedWorkspace;
use crate::place::item_layout::SourceFile;
use crate::stripe_api::ItemId;

/// Write every item and request. The order here is the order of declarations
/// within each file.
pub fn write_items(
    context: PrintContext<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let rust = &context.definitions.rust;
    let mut writer = ItemWriter::new(context, output);
    for (&id, component) in &rust.components {
        if let Some(model) = component.model {
            writer.write_model(id, model);
        }
        if let Some(id_type) = component.id_type {
            writer.write_item(id_type);
        }
        writer.write_requests(id);
        for &merged in &component.merged {
            writer.write_item(merged);
        }
    }
    for overridden in rust.overrides() {
        writer.write_item(overridden);
    }
    for item in rust.events.iter().filter_map(|event| rust.as_nested_item(&event.payload)) {
        writer.write_item(item);
    }
    let placed = context.layout.iter().count();
    ensure!(writer.items_written == placed, "wrote {} of {placed} items", writer.items_written);
    Ok(())
}

struct ItemWriter<'a> {
    context: PrintContext<'a>,
    output: &'a mut GeneratedWorkspace,
    items_written: usize,
}

impl<'a> ItemWriter<'a> {
    fn new(context: PrintContext<'a>, output: &'a mut GeneratedWorkspace) -> Self {
        Self { context, output, items_written: 0 }
    }

    fn write_item(&mut self, item: ItemId) {
        self.items_written += 1;
        let file = self.context.layout.item(item).file;
        let path = self.path(file);
        let printer = FilePrinter { context: self.context, file };
        let mut text = String::new();
        printer.write_item(item, &mut text);
        self.output.append(&path, text);
        for nested in self.context.definitions.rust.nested_items(item) {
            self.write_item(nested);
        }
    }

    fn write_model(&mut self, component: ComponentId, model: ItemId) {
        self.write_item(model);
        let file = self.context.layout.item(model).file;
        let path = self.path(file);
        let mut text = String::new();
        FilePrinter { context: self.context, file }.write_object_impl(component, model, &mut text);
        self.output.append(path, text);
    }

    fn write_requests(&mut self, component: ComponentId) {
        let rust = &self.context.definitions.rust;
        let requests = &rust.component(component).requests;
        if requests.is_empty() {
            return;
        }
        let file = SourceFile::ComponentRequests(component);
        let path = self.path(file);
        self.output.append(&path, "use stripe_client_core::{StripeClient, StripeBlockingClient, StripeRequest, RequestBuilder, StripeMethod};\n\n");
        for request in requests {
            if let Some(params) = request.params {
                self.write_item(params);
            }
            let mut text = String::new();
            FilePrinter { context: self.context, file }.write_request(request, &mut text);
            self.output.append(&path, text);
            if let Some(item) = rust.as_nested_item(&request.returned) {
                self.write_item(item);
            }
        }
        self.output.append(path, "\n");
    }

    fn path(&self, file: SourceFile) -> PathBuf {
        self.context.layout.file(file).path()
    }
}
