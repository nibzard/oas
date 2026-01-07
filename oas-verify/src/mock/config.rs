//! Mock server configuration

use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

/// Configuration for the mock server
#[derive(Debug, Clone)]
pub struct MockServerConfig {
    /// Path to OpenAPI specification file
    pub spec_path: String,
    /// Host to bind to (default: 127.0.0.1)
    pub host: String,
    /// Port to listen on (default: 8080)
    pub port: u16,
    /// Response generation strategy
    pub response_strategy: ResponseStrategy,
    /// Enable CORS headers
    pub cors: bool,
}

impl Default for MockServerConfig {
    fn default() -> Self {
        Self {
            spec_path: String::new(),
            host: "127.0.0.1".to_string(),
            port: 8080,
            response_strategy: ResponseStrategy::ExampleFirst,
            cors: false,
        }
    }
}

impl MockServerConfig {
    /// Create a new mock server configuration
    pub fn new(spec_path: String) -> Self {
        Self {
            spec_path,
            ..Default::default()
        }
    }

    /// Get the bind address for the server
    pub fn bind_addr(&self) -> Result<SocketAddr, Box<dyn std::error::Error>> {
        format!("{}:{}", self.host, self.port).parse()
            .map_err(|e| format!("Invalid bind address: {}", e).into())
    }

    /// Set the host
    pub fn with_host(mut self, host: String) -> Self {
        self.host = host;
        self
    }

    /// Set the port
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// Set the response strategy
    pub fn with_strategy(mut self, strategy: ResponseStrategy) -> Self {
        self.response_strategy = strategy;
        self
    }

    /// Enable CORS
    pub fn with_cors(mut self, cors: bool) -> Self {
        self.cors = cors;
        self
    }
}

/// Strategy for generating mock responses
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResponseStrategy {
    /// Use static examples from the spec first, fall back to schema-based generation
    ExampleFirst,
    /// Always generate responses from JSON Schema
    SchemaOnly,
    /// Use static examples only, return error if no example is defined
    ExampleOnly,
}

impl std::str::FromStr for ResponseStrategy {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "example-first" => Ok(Self::ExampleFirst),
            "schema-only" => Ok(Self::SchemaOnly),
            "example-only" => Ok(Self::ExampleOnly),
            _ => Err(format!("Invalid response strategy: {}. Must be one of: example-first, schema-only, example-only", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_server_config_default() {
        let config = MockServerConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 8080);
        assert_eq!(config.response_strategy, ResponseStrategy::ExampleFirst);
        assert!(!config.cors);
    }

    #[test]
    fn test_response_strategy_from_str() {
        assert_eq!(ResponseStrategy::from_str("example-first").unwrap(), ResponseStrategy::ExampleFirst);
        assert_eq!(ResponseStrategy::from_str("schema-only").unwrap(), ResponseStrategy::SchemaOnly);
        assert_eq!(ResponseStrategy::from_str("example-only").unwrap(), ResponseStrategy::ExampleOnly);
        assert!(ResponseStrategy::from_str("invalid").is_err());
    }

    #[test]
    fn test_bind_addr() {
        let config = MockServerConfig {
            spec_path: "spec.yaml".to_string(),
            host: "0.0.0.0".to_string(),
            port: 9000,
            response_strategy: ResponseStrategy::ExampleFirst,
            cors: false,
        };
        let addr = config.bind_addr().unwrap();
        assert_eq!(addr.to_string(), "0.0.0.0:9000");
    }
}
