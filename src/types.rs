use rmcp::schemars;
use serde::{Serialize, Deserialize};

/// SayHelloRequest represents the input parameters for the say_hello tool.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SayHelloRequest {
    #[schemars(description = "Name of the person to greet")]
    pub name: String,
}

/// SayHelloResponse represents the output of the say_hello tool.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SayHelloResponse {
    #[schemars(description = "Greeting message")]
    pub message: String,
}