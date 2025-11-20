use rmcp::{Json, ServerHandler, handler::server::{tool::ToolRouter, wrapper::Parameters}, model::{ServerCapabilities, ServerInfo}, tool, tool_handler, tool_router};

use crate::types::{SayHelloRequest, SayHelloResponse};

#[derive(Debug, Clone)]
pub struct HAL9000 {
    /// Server configuration
    _cfg: crate::config::Config,
    /// Router for handling tool requests
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl HAL9000 {
    /// Create a new HAL9000 MCP server instance with the given configuration
    pub fn new(cfg: crate::config::Config) -> Self {
        Self { _cfg: cfg, tool_router: Self::tool_router() }
    }

    // Here you would define the MCP tool handlers

    #[tool(
        name = "say_hello",
        description = "Tool that responds with a greeting message."
    )]
    async fn say_hello(&self, Parameters(request): Parameters<SayHelloRequest>) -> Result<Json<SayHelloResponse>, String> {
        tracing::info!("say_hello tool invoked for name: {}", request.name);
        Ok(Json(SayHelloResponse {
            message: format!("Hello, {}!", request.name),
        }))
    }
}

#[tool_handler]
impl ServerHandler for HAL9000 {
    /// Get server information and capabilities
    ///
    /// Returns metadata about the HAL 9000 server including its capabilities
    /// and usage instructions.
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            instructions: Some(
                "HAL 9000 - An intelligent security analysis tool for multi-tenant log analysis.\n\
                 Available tools:\n\
                 "
                .to_string(),
            ),
            ..Default::default()
        }
    }
}