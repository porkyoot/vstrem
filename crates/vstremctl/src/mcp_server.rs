//! `rmcp` Model Context Protocol (MCP) server over `stdio` exposing `vstrem://state` and tools.

use std::path::PathBuf;
use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
    ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ServerHandler, ServiceExt};
use serde_json::{Map, Value};
use vstrem_ipc::{
    IpcCommand, IpcRequest, IpcResponse, MCP_STATE_RESOURCE_URI, mcp_tool_catalog, mcp_tool_to_ipc,
    send_request,
};

/// MCP server forwarding `vstrem://state` reads and typed tool calls over Unix IPC.
#[derive(Debug, Clone)]
pub struct VstremMcpServer {
    socket_path: PathBuf,
}

impl VstremMcpServer {
    /// Creates a new MCP server bound to the given Unix IPC socket path.
    #[must_use]
    pub const fn new(socket_path: PathBuf) -> Self {
        Self { socket_path }
    }

    /// Builds the `rmcp` tool list from the canonical `vstrem-ipc` MCP catalog.
    #[must_use]
    pub fn build_tools() -> Vec<Tool> {
        mcp_tool_catalog()
            .into_iter()
            .map(|spec| {
                let schema_map = match spec.input_schema {
                    Value::Object(map) => map,
                    _ => Map::new(),
                };
                Tool::new(spec.name, spec.description, Arc::new(schema_map))
            })
            .collect()
    }

    /// Executes an MCP tool invocation against the Unix IPC daemon.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorData`] only on unknown tool routing; domain/IPC errors are returned
    /// inside [`CallToolResult::error`].
    pub async fn execute_tool(
        &self,
        name: &str,
        args: &Value,
    ) -> Result<CallToolResult, ErrorData> {
        let cmd = match mcp_tool_to_ipc(name, args) {
            Ok(cmd) => cmd,
            Err(err) => {
                return Ok(CallToolResult::error(vec![ContentBlock::text(
                    err.to_string(),
                )]));
            }
        };
        let req = IpcRequest::new(cmd);
        match send_request(&self.socket_path, &req).await {
            Ok(IpcResponse::Error { code, message }) => {
                Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                    "{code}: {message}"
                ))]))
            }
            Ok(resp) => match serde_json::to_string_pretty(&resp) {
                Ok(json) => Ok(CallToolResult::success(vec![ContentBlock::text(json)])),
                Err(err) => Ok(CallToolResult::error(vec![ContentBlock::text(
                    err.to_string(),
                )])),
            },
            Err(err) => Ok(CallToolResult::error(vec![ContentBlock::text(
                err.to_string(),
            )])),
        }
    }

    /// Reads the live `vstrem://state` JSON snapshot over Unix IPC.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorData`] if the URI is unknown or the daemon cannot be reached.
    pub async fn read_state_resource(&self, uri: &str) -> Result<ReadResourceResult, ErrorData> {
        if uri != MCP_STATE_RESOURCE_URI {
            return Err(ErrorData::resource_not_found(
                format!("unknown resource URI `{uri}`"),
                None,
            ));
        }
        let resp = send_request(&self.socket_path, &IpcRequest::new(IpcCommand::GetStatus))
            .await
            .map_err(|err| ErrorData::internal_error(err.to_string(), None))?;
        let text = serde_json::to_string_pretty(&resp)
            .map_err(|err| ErrorData::internal_error(err.to_string(), None))?;
        Ok(ReadResourceResult::new(vec![
            ResourceContents::text(text, MCP_STATE_RESOURCE_URI).with_mime_type("application/json"),
        ]))
    }
}

impl ServerHandler for VstremMcpServer {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .build();
        ServerConfig::new(capabilities)
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        let resource = Resource::new(MCP_STATE_RESOURCE_URI, "vstrem-state")
            .with_description("Live deterministic vstrem AppState and RuntimeMetrics JSON")
            .with_mime_type("application/json");
        std::future::ready(Ok(ListResourcesResult::with_all_items(vec![resource])))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        self.read_state_resource(&request.uri)
            .await
            .map(ReadResourceResponse::from)
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListToolsResult::with_all_items(Self::build_tools())))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let args = Value::Object(request.arguments.unwrap_or_default());
        self.execute_tool(request.name.as_ref(), &args)
            .await
            .map(CallToolResponse::from)
    }
}

/// Runs the `rmcp` MCP server over standard input/output until EOF or cancellation.
///
/// # Errors
///
/// Returns an error string if the stdio MCP transport fails to initialize or serve.
pub async fn run_mcp_stdio(socket_path: PathBuf) -> Result<(), String> {
    let server = VstremMcpServer::new(socket_path);
    let quit = server
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|err| err.to_string())?
        .waiting()
        .await
        .map_err(|err| err.to_string())?;
    tracing::debug!(reason = ?quit, "mcp_stdio_stopped");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rmcp::ServerHandler;

    use super::VstremMcpServer;

    #[test]
    fn advertises_tools_and_resources_capabilities() {
        let server = VstremMcpServer::new(PathBuf::from("/tmp/vstrem-test.sock"));
        let info = server.get_info();
        assert!(info.capabilities.tools.is_some());
        assert!(info.capabilities.resources.is_some());
        assert_eq!(VstremMcpServer::build_tools().len(), 23);
    }
}
