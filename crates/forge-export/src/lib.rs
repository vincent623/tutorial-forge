//! Export tutorials to various formats

mod markdown;
mod html;

pub use markdown::MarkdownExporter;
pub use html::HtmlExporter;

use anyhow::Result;
use forge_core::Tutorial;
use std::path::Path;

/// Export format options
#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    Markdown,
    Html,
    HtmlSelfContained,
}

/// Export a tutorial to a file
pub fn export_tutorial(tutorial: &Tutorial, path: &Path, format: ExportFormat) -> Result<()> {
    match format {
        ExportFormat::Markdown => {
            let exporter = MarkdownExporter::new();
            let content = exporter.export(tutorial)?;
            std::fs::write(path, content)?;
        }
        ExportFormat::Html => {
            let exporter = HtmlExporter::new(false);
            let content = exporter.export(tutorial)?;
            std::fs::write(path, content)?;
        }
        ExportFormat::HtmlSelfContained => {
            let exporter = HtmlExporter::new(true);
            let content = exporter.export(tutorial)?;
            std::fs::write(path, content)?;
        }
    }
    Ok(())
}

/// Export a tutorial and return the content as string
pub fn export_tutorial_to_string(tutorial: &Tutorial, format: ExportFormat) -> Result<String> {
    match format {
        ExportFormat::Markdown => {
            let exporter = MarkdownExporter::new();
            exporter.export(tutorial)
        }
        ExportFormat::Html | ExportFormat::HtmlSelfContained => {
            let self_contained = matches!(format, ExportFormat::HtmlSelfContained);
            let exporter = HtmlExporter::new(self_contained);
            exporter.export(tutorial)
        }
    }
}
