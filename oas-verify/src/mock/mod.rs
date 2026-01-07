//! Mock HTTP server from OpenAPI specifications
//!
//! This module provides an in-process HTTP mock server that serves
//! responses based on OpenAPI specifications. Supports static examples,
//! example objects, and schema-based response generation.

mod config;
mod response;
mod server;

pub use config::{MockServerConfig, ResponseStrategy};
pub use response::{ResponseGenerator, generate_example_from_schema};
pub use server::{MockServer, MockEndpoint};

/// Error type for mock server operations
#[derive(Debug, thiserror::Error)]
pub enum MockError {
    #[error("Failed to load OpenAPI spec: {0}")]
    SpecLoadError(String),

    #[error("Invalid OpenAPI spec: {0}")]
    InvalidSpec(String),

    #[error("No response defined for operation")]
    NoResponseDefined,

    #[error("Server error: {0}")]
    ServerError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
