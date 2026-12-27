//! The MCP server: 8 offline tools over the pure functions in [`crate::tools`],
//! plus 4 optional live-multiplayer tools backed by [`crate::bridge::BridgeClient`].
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
use themr_engine::live::{Proposal, RoomState, TokenNote};

use crate::bridge::BridgeClient;
use crate::tools::{
    self, AuditReport, CompareReport, ExportReport, FixOutcome, FuseOptions, FuseReport,
    ImportFormat, PresetList, ToolErrorKind,
};

#[derive(Debug, Clone)]
pub struct ThemrServer {
    tool_router: ToolRouter<Self>,
    bridge: Option<BridgeClient>,
}

impl ThemrServer {
    pub fn new(bridge: Option<BridgeClient>) -> Self {
        Self {
            tool_router: Self::tool_router(),
            bridge,
        }
    }

    fn require_bridge(&self) -> Result<&BridgeClient, ErrorData> {
        self.bridge.as_ref().ok_or_else(|| {
            ErrorData::internal_error(
                "live bridge is not configured; start `themr bridge` and pass --bridge <url> --token <agent_token> (or set THEMR_BRIDGE_URL and THEMR_BRIDGE_TOKEN)",
                None,
            )
        })
    }
}

impl Default for ThemrServer {
    fn default() -> Self {
        Self::new(None)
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
    /// `base16`, `base24`, `base24-json`, `design`, `prompt` or `native`.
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

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProposePaletteRequest {
    /// Short title describing the proposed palette change.
    pub title: String,
    /// Why this change improves the palette.
    #[serde(default)]
    pub rationale: Option<String>,
    /// Preset name or inline native themr JSON v1 document.
    pub palette: String,
    /// Request immediate co-edit when the user enabled Allow Direct Co-Edit.
    #[serde(default)]
    pub direct: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddLiveNoteRequest {
    /// Primitive name (`bg`, `text`, `green`, ...) or `general`.
    pub primitive: String,
    /// Short review note attached to that primitive.
    pub note: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetLiveCompareRequest {
    /// Between 1 and 6 preset, WIP draft or saved palette names for the Studio Compare view.
    pub compare_list: Vec<String>,
}

fn map_tool_error(error: tools::ToolError) -> ErrorData {
    match error.kind() {
        ToolErrorKind::InvalidParams => {
            ErrorData::invalid_params(error.message().to_string(), None)
        }
        ToolErrorKind::Internal => ErrorData::internal_error(error.message().to_string(), None),
    }
}

#[tool_router]
impl ThemrServer {
    #[tool(
        name = "list_presets",
        description = "List the curated presets and whether each one is dark or light.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_presets(&self) -> Json<PresetList> {
        Json(tools::list_presets())
    }

    #[tool(
        name = "get_palette",
        description = "Return a palette as a themr native JSON v1 document (OKLCH plus the semantic and syntax mappings).",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn get_palette(
        &self,
        Parameters(request): Parameters<PaletteRequest>,
    ) -> Result<Json<Value>, ErrorData> {
        tools::get_palette(&request.palette)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "audit_palette",
        description = "Check a palette: every contrast row with its ratio, floor and grade, the neutral ladder, and any out-of-gamut primitive, each with the fix that would clear it.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn audit_palette(
        &self,
        Parameters(request): Parameters<PaletteRequest>,
    ) -> Result<Json<AuditReport>, ErrorData> {
        tools::audit_palette(&request.palette)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "fix_palette",
        description = "Apply the fix attached to one failing check and return the corrected native palette plus what changed. No files are written.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn fix_palette(
        &self,
        Parameters(request): Parameters<FixRequest>,
    ) -> Result<Json<FixOutcome>, ErrorData> {
        tools::fix_palette(&request.palette, &request.check)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "export_palette",
        description = "Render a palette for one export target and return the filename and file content. No files are written.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn export_palette(
        &self,
        Parameters(request): Parameters<ExportRequest>,
    ) -> Result<Json<ExportReport>, ErrorData> {
        let notes = request.notes.unwrap_or_default();
        tools::export_palette(&request.palette, &request.target, &notes)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "import_palette",
        description = "Read base16, base24 or native palette text into a themr native JSON v1 document.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn import_palette(
        &self,
        Parameters(request): Parameters<ImportRequest>,
    ) -> Result<Json<Value>, ErrorData> {
        tools::import_palette(request.format, &request.content)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "compare_palette",
        description = "Diff two palettes over their 24 base24 slots and return only the slots that differ.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn compare_palette(
        &self,
        Parameters(request): Parameters<CompareRequest>,
    ) -> Result<Json<CompareReport>, ErrorData> {
        tools::compare_palette(&request.left, &request.right)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "fuse_palettes",
        description = "Deterministically blend 2..=6 palettes in OKLCH space with optional per-layer weights, primitive locks, gamut clamping, and contrast auto-fit.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn fuse_palettes(
        &self,
        Parameters(request): Parameters<FuseOptions>,
    ) -> Result<Json<FuseReport>, ErrorData> {
        tools::fuse_palettes(&request)
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "get_live_state",
        description = "Read the active palette, the owner's draft and saved palette names (names only), the compare list, connected agents, proposals, and notes from a running local `themr bridge`. Call it before propose_palette, so a proposal is a change to what the owner sees now.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_live_state(&self) -> Result<Json<RoomState>, ErrorData> {
        let bridge = self.require_bridge()?;
        bridge.get_state().await.map(Json).map_err(map_tool_error)
    }

    #[tool(
        name = "propose_palette",
        description = "Submit a palette proposal (with automatic contrast audit diff) to the running `themr bridge` for review in the Studio Live panel. Only the tokens that differ from the palette you last read with get_live_state are applied; the owner's other edits and the palette name stay.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn propose_palette(
        &self,
        Parameters(request): Parameters<ProposePaletteRequest>,
    ) -> Result<Json<Proposal>, ErrorData> {
        let bridge = self.require_bridge()?;
        let palette = tools::get_palette(&request.palette).map_err(map_tool_error)?;
        bridge
            .propose_palette(
                request.title,
                request.rationale.unwrap_or_default(),
                palette,
                request.direct,
            )
            .await
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "add_live_note",
        description = "Attach a short primitive-scoped (or `general`) review note to the running `themr bridge` session.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn add_live_note(
        &self,
        Parameters(request): Parameters<AddLiveNoteRequest>,
    ) -> Result<Json<TokenNote>, ErrorData> {
        let bridge = self.require_bridge()?;
        bridge
            .add_note(request.primitive, request.note)
            .await
            .map(Json)
            .map_err(map_tool_error)
    }

    #[tool(
        name = "set_live_compare",
        description = "Update the Studio Compare palette list (1..=6 names of presets, drafts or saved palettes) on the running `themr bridge`.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn set_live_compare(
        &self,
        Parameters(request): Parameters<SetLiveCompareRequest>,
    ) -> Result<Json<Value>, ErrorData> {
        let bridge = self.require_bridge()?;
        bridge
            .set_compare(request.compare_list)
            .await
            .map(Json)
            .map_err(map_tool_error)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ThemrServer {
    fn get_info(&self) -> ServerConfig {
        let live_hint = match &self.bridge {
            Some(client) => format!(
                " Live bridge connected as agent '{}'; use get_live_state, propose_palette, add_live_note, and set_live_compare.",
                client.agent_name()
            ),
            None => " Live bridge tools require --bridge and --token.".to_string(),
        };
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("themr", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!(
                "Colour workbench tools. Pass a preset name or an inline native palette; \
                 offline tools never write to disk.{live_hint}"
            ))
    }
}

/// Run the MCP server on stdio until the client closes the connection.
pub async fn serve_stdio(bridge: Option<BridgeClient>) -> Result<(), String> {
    let service = ThemrServer::new(bridge)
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

    /// The contract with the client, promised in `docs/STABILITY.md`: every tool
    /// with its parameters, the required ones first. An optional parameter may
    /// be added; anything else here needs a new major version.
    #[test]
    fn the_router_exposes_exactly_the_promised_tools() {
        let mut tools: Vec<String> = ThemrServer::tool_router()
            .list_all()
            .iter()
            .map(|tool| {
                let required: Vec<&str> = tool
                    .input_schema
                    .get("required")
                    .and_then(|r| r.as_array())
                    .map(|r| r.iter().filter_map(|v| v.as_str()).collect())
                    .unwrap_or_default();
                let mut optional: Vec<&str> = tool
                    .input_schema
                    .get("properties")
                    .and_then(|p| p.as_object())
                    .map(|p| p.keys().map(String::as_str).collect())
                    .unwrap_or_default();
                optional.retain(|name| !required.contains(name));
                optional.sort_unstable();
                format!(
                    "{}({}) [{}]",
                    tool.name,
                    required.join(", "),
                    optional.join(", ")
                )
            })
            .collect();
        tools.sort();
        assert_eq!(
            tools,
            [
                "add_live_note(primitive, note) []",
                "audit_palette(palette) []",
                "compare_palette(left, right) []",
                "export_palette(palette, target) [notes]",
                "fix_palette(palette, check) []",
                "fuse_palettes(sources) [autoFitContrast, foundationsFrom, locks, mappingsFrom, name]",
                "get_live_state() []",
                "get_palette(palette) []",
                "import_palette(format, content) []",
                "list_presets() []",
                "propose_palette(title, palette) [direct, rationale]",
                "set_live_compare(compareList) []",
            ]
        );
    }

    #[test]
    fn every_tool_documents_itself_for_the_client() {
        for tool in ThemrServer::tool_router().list_all() {
            let description = tool.description.clone().unwrap_or_default();
            assert!(!description.is_empty(), "{} has no description", tool.name);
            assert!(tool.annotations.is_some(), "{} has no hints", tool.name);
            assert!(
                !tool.input_schema.is_empty(),
                "{} has no input schema",
                tool.name
            );
        }
    }

    #[tokio::test]
    async fn live_tools_report_an_internal_error_when_bridge_is_unconfigured() {
        let server = ThemrServer::new(None);
        match server.get_live_state().await {
            Err(err) => {
                assert_eq!(err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
                assert!(err.message.contains("themr bridge"), "{err:?}");
            }
            Ok(_) => panic!("expected an error when bridge is unconfigured"),
        }
    }

    #[tokio::test]
    async fn unreachable_bridge_maps_to_internal_error_not_invalid_params() {
        let client =
            BridgeClient::new("http://127.0.0.1:1", "tok".into(), "claude".into()).unwrap();
        let server = ThemrServer::new(Some(client));
        match server.get_live_state().await {
            Err(err) => assert_eq!(err.code, rmcp::model::ErrorCode::INTERNAL_ERROR),
            Ok(_) => panic!("expected connection error"),
        }
    }
}
