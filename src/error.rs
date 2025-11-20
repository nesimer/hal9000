use thiserror::Error;
use tracing::{error};

/// Server-specific errors
#[derive(Error, Debug)]
pub enum ServerError {
    /// Failed to initialize server
    #[error("Failed to initialize server: {reason}")]
    Initialization { reason: String },

    /// Failed to start server
    #[error("Failed to start server on transport: {reason}")]
    Startup { reason: String },

    /// Server runtime error
    #[error("Server runtime error: {reason}")]
    Runtime { reason: String },
}

impl ServerError {
    /// Create an initialization error with tracing
    pub fn initialization<T: Into<String>>(reason: T) -> Self {
        let reason = reason.into();
        ServerError::Initialization { reason }
    }

    /// Create a startup error with tracing
    pub fn startup<T: Into<String>>(reason: T) -> Self {
        let reason = reason.into();
        ServerError::Startup { reason }
    }

    /// Create a runtime error
    pub fn runtime<T: Into<String>>(reason: T) -> Self {
        let reason = reason.into();
        ServerError::Runtime { reason }
    }

    /// Log the error and return it (for error propagation)
    pub fn traced(self) -> () {
        match &self {
            ServerError::Initialization { reason } => {
                error!("Server initialization failed: {}", reason);
            }
            ServerError::Startup { reason } => {
                error!("Server startup failed: {}", reason);
            }
            ServerError::Runtime { reason } => {
                error!("Server runtime error: {}", reason);
            }
        }
    }
}
