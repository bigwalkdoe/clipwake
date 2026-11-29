use anyhow::Result;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router, ErrorData, ServerHandler, ServiceExt,
};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ClipwakeMcp {
    socket: PathBuf,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchContextArgs {
    /// Full-text query to search for.
    pub query: String,
    /// Source type: all, clipboard, window, or scratchpad.
    pub source_type: Option<String>,
    /// Only include items from the last N minutes.
    pub since_minutes: Option<u64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetClipboardItemArgs {
    /// Clipboard item ID.
    pub id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WriteScratchpadArgs {
    /// Scratchpad name (alphanumeric and hyphens).
    pub name: String,
    /// Scratchpad content.
    pub content: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ClearContextArgs {
    /// Scope: all, clipboard, windows, or scratchpads.
    pub scope: Option<String>,
}

impl ClipwakeMcp {
    pub fn new(socket: PathBuf) -> Self {
        Self {
            socket,
            tool_router: Self::tool_router(),
        }
    }

    fn socket(&self) -> &std::path::Path {
        &self.socket
    }
}

fn parse_source_type(s: Option<&str>) -> crate::model::SourceType {
    match s.unwrap_or("all").to_lowercase().as_str() {
        "clipboard" => crate::model::SourceType::Clipboard,
        "window" | "windows" => crate::model::SourceType::Window,
        "scratchpad" | "scratchpads" => crate::model::SourceType::Scratchpad,
        _ => crate::model::SourceType::All,
    }
}

fn parse_clear_scope(s: Option<&str>) -> std::result::Result<crate::model::ClearScope, String> {
    match s.unwrap_or("all").to_lowercase().as_str() {
        "all" => Ok(crate::model::ClearScope::All),
        "clipboard" => Ok(crate::model::ClearScope::Clipboard),
        "windows" | "window" => Ok(crate::model::ClearScope::Windows),
        "scratchpads" | "scratchpad" => Ok(crate::model::ClearScope::Scratchpads),
        other => Err(format!("unknown clear scope: {other}")),
    }
}

#[tool_router]
impl ClipwakeMcp {
    #[tool(description = "Search recent ClipWake context across clipboard, windows, and scratchpads.")]
    async fn search_context(
        &self,
        Parameters(args): Parameters<SearchContextArgs>,
    ) -> std::result::Result<CallToolResult, ErrorData> {
        let source_type = parse_source_type(args.source_type.as_deref());
        let since_minutes = args.since_minutes.unwrap_or(24 * 60);
        let hits = crate::ipc::client::search_context(self.socket(), &args.query, source_type, since_minutes)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        let text = serde_json::to_string_pretty(&hits)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(description = "Get a clipboard item by ID, including full content when available.")]
    async fn get_clipboard_item(
        &self,
        Parameters(args): Parameters<GetClipboardItemArgs>,
    ) -> std::result::Result<CallToolResult, ErrorData> {
        let item = crate::ipc::client::get_clipboard_item(self.socket(), &args.id)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        let value = match item {
            Some(mut item) => {
                // Option A: metadata always; bytes_available/image_base64 only when in-memory cache has bytes.
                // M1/M2 currently have no image byte cache, so report bytes_available=false for images.
                let mut obj = serde_json::to_value(&item)
                    .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
                if item.mime_type.starts_with("image/") {
                    if let serde_json::Value::Object(ref mut m) = obj {
                        m.insert("bytes_available".to_string(), serde_json::Value::Bool(false));
                        m.insert("image_base64".to_string(), serde_json::Value::Null);
                    }
                }
                obj
            }
            None => serde_json::Value::Null,
        };
        let text = serde_json::to_string_pretty(&value)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(description = "Create or replace a named scratchpad.")]
    async fn write_scratchpad(
        &self,
        Parameters(args): Parameters<WriteScratchpadArgs>,
    ) -> std::result::Result<CallToolResult, ErrorData> {
        let res = crate::ipc::client::write_scratchpad(self.socket(), &args.name, &args.content)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        let text = serde_json::to_string_pretty(&res)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(description = "Clear ClipWake context. scope: all, clipboard, windows, or scratchpads.")]
    async fn clear_context(
        &self,
        Parameters(args): Parameters<ClearContextArgs>,
    ) -> std::result::Result<CallToolResult, ErrorData> {
        let scope = parse_clear_scope(args.scope.as_deref())
            .map_err(|e| ErrorData::invalid_params(e, None))?;
        let res = crate::ipc::client::clear(self.socket(), scope)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        let text = serde_json::to_string_pretty(&res)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }
}

#[tool_handler]
impl ServerHandler for ClipwakeMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_instructions("ClipWake MCP bridge - search and manage recent local clipboard, window, and scratchpad context.")
    }
}

pub async fn run_stdio(socket: PathBuf) -> Result<()> {
    // Verify daemon is reachable before starting MCP stdio transport.
    crate::ipc::client::status(&socket).await?;
    let service = ClipwakeMcp::new(socket)
        .serve(rmcp::transport::stdio())
        .await?;
    service.waiting().await?;
    Ok(())
}

// Test helpers
pub async fn call_search_context(
    socket: &std::path::Path,
    query: &str,
    source_type: &str,
    since_minutes: u64,
) -> Result<serde_json::Value> {
    let hits = crate::ipc::client::search_context(
        socket,
        query,
        parse_source_type(Some(source_type)),
        since_minutes,
    )
    .await?;
    Ok(serde_json::to_value(hits)?)
}
