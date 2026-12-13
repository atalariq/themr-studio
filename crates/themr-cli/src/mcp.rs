//! The MCP server: seven tools over the pure functions in [`crate::tools`].
//!
//! stdout belongs to the protocol, so the only output on it is JSON-RPC. All
//! diagnostics go to stderr (help, parse failures) and the tools never panic:
//! a bad palette reference comes back as a tool error.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::transport::stdio;
use rmcp::{ErrorData, ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::tools::{
    self, AuditReport, CompareReport, ExportReport, FixOutcome, ImportFormat, PresetList,
};

#[derive(Debug, Clone)]
pub struct ThemrServer {
    tool_router: ToolRouter<Self>,
}

impl ThemrServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

impl Default for ThemrServer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PaletteRequest {
    /// A preset name, or an inline native themr JSON document.
    pub palette: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FixRequest {
    /// A preset name, or an inline native themr JSON document.
    pub palette: String,
    /// A failing check row (`text/bg`, `syntax-keyword`) or primitive (`red`).
    pub check: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExportRequest {
    /// A preset name, or an inline native themr JSON document.
    pub palette: String,
    /// A render target id, e.g. `base16`, `base24`, `css`, `kitty`, `native`.
    pub target: String,
    /// Notes for the `design` and `prompt` targets.
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ImportRequest {
    /// `base16`, `base24` or `native`.
    pub format: ImportFormat,
    /// The file contents to import.
    pub content: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CompareRequest {
    /// Left palette: a preset name or an inline native themr JSON document.
    pub left: String,
    /// Right palette: a preset name or an inline native themr JSON document.
    pub right: String,
}

fn invalid(error: tools::ToolError) -> ErrorData {
    ErrorData::invalid_params(error.message().to_string(), None)
}

#[tool_router]
impl ThemrServer {
    #[tool(
        name = "list_presets",
        description = "List the curated presets and whether each one is dark or light."
    )]
    fn list_presets(&self) -> Json<PresetList> {
        Json(tools::list_presets())
    }

    #[tool(
        name = "get_palette",
        description = "Return a palette as a themr native JSON v1 document (OKLCH plus the semantic and syntax mappings)."
    )]
    fn get_palette(
        &self,
        Parameters(request): Parameters<PaletteRequest>,
    ) -> Result<Json<Value>, ErrorData> {
        tools::get_palette(&request.palette)
            .map(Json)
            .map_err(invalid)
    }

    #[tool(
        name = "audit_palette",
        description = "Check a palette: every contrast row with its ratio, floor and grade, the neutral ladder, and any out-of-gamut primitive, each with the fix that would clear it."
    )]
    fn audit_palette(
        &self,
        Parameters(request): Parameters<PaletteRequest>,
    ) -> Result<Json<AuditReport>, ErrorData> {
        tools::audit_palette(&request.palette)
            .map(Json)
            .map_err(invalid)
    }

    #[tool(
        name = "fix_palette",
        description = "Apply the fix attached to one failing check and return the corrected native palette plus what changed. No files are written."
    )]
    fn fix_palette(
        &self,
        Parameters(request): Parameters<FixRequest>,
    ) -> Result<Json<FixOutcome>, ErrorData> {
        tools::fix_palette(&request.palette, &request.check)
            .map(Json)
            .map_err(invalid)
    }

    #[tool(
        name = "export_palette",
        description = "Render a palette for one export target and return the filename and file content. No files are written."
    )]
    fn export_palette(
        &self,
        Parameters(request): Parameters<ExportRequest>,
    ) -> Result<Json<ExportReport>, ErrorData> {
        let notes = request.notes.unwrap_or_default();
        tools::export_palette(&request.palette, &request.target, &notes)
            .map(Json)
            .map_err(invalid)
    }

    #[tool(
        name = "import_palette",
        description = "Read base16, base24 or native palette text into a themr native JSON v1 document."
    )]
    fn import_palette(
        &self,
        Parameters(request): Parameters<ImportRequest>,
    ) -> Result<Json<Value>, ErrorData> {
        tools::import_palette(request.format, &request.content)
            .map(Json)
            .map_err(invalid)
    }

    #[tool(
        name = "compare_palette",
        description = "Diff two palettes over their 24 base24 slots and return only the slots that differ."
    )]
    fn compare_palette(
        &self,
        Parameters(request): Parameters<CompareRequest>,
    ) -> Result<Json<CompareReport>, ErrorData> {
        tools::compare_palette(&request.left, &request.right)
            .map(Json)
            .map_err(invalid)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ThemrServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("themr", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Colour workbench tools. Pass a preset name or an inline native palette; \
                 nothing is written to disk.",
            )
    }
}

/// Run the MCP server on stdio until the client closes the connection.
pub async fn serve_stdio() -> Result<(), String> {
    let service = ThemrServer::new()
        .serve(stdio())
        .await
        .map_err(|error| format!("could not start the MCP server: {error}"))?;
    service
        .waiting()
        .await
        .map_err(|error| format!("MCP server stopped: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tool names are the contract with the client; nothing else pins them.
    #[test]
    fn the_router_exposes_exactly_the_seven_tool_names() {
        let mut names: Vec<String> = ThemrServer::tool_router()
            .list_all()
            .iter()
            .map(|tool| tool.name.to_string())
            .collect();
        names.sort();
        assert_eq!(
            names,
            vec![
                "audit_palette",
                "compare_palette",
                "export_palette",
                "fix_palette",
                "get_palette",
                "import_palette",
                "list_presets",
            ]
        );
    }

    #[test]
    fn every_tool_documents_itself_for_the_client() {
        for tool in ThemrServer::tool_router().list_all() {
            let description = tool.description.clone().unwrap_or_default();
            assert!(!description.is_empty(), "{} has no description", tool.name);
            assert!(
                !tool.input_schema.is_empty(),
                "{} has no input schema",
                tool.name
            );
        }
    }
}
