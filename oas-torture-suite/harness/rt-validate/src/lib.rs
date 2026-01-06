//! Runtime validation test harness
//!
//! Test infrastructure for runtime validation features including:
//! - Mock HTTP server for test scenarios
//! - Proxy client integration
//! - Traffic generator for load testing

pub mod mock_server;
pub mod proxy_client;
pub mod traffic_generator;
pub mod scenarios;

pub use mock_server::MockServer;
pub use proxy_client::ProxyClient;
pub use traffic_generator::TrafficGenerator;
pub use scenarios::{TestScenario, ScenarioOutcome};

use std::net::SocketAddr;
use thiserror::Error;

/// Errors that can occur in the runtime validation harness
#[derive(Debug, Error)]
pub enum HarnessError {
    #[error("server error: {0}")]
    Server(String),

    #[error("client error: {0}")]
    Client(String),

    #[error("generation error: {0}")]
    Generation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Result type for harness operations
pub type HarnessResult<T> = Result<T, HarnessError>;

/// Configuration for the runtime validation harness
#[derive(Debug, Clone)]
pub struct HarnessConfig {
    /// Address for the mock server
    pub server_addr: SocketAddr,
    /// Address for the proxy (if any)
    pub proxy_addr: Option<SocketAddr>,
    /// Number of concurrent traffic generators
    pub concurrent_generators: usize,
    /// Requests per second target
    pub target_rps: u64,
}

impl Default for HarnessConfig {
    fn default() -> Self {
        Self {
            server_addr: "127.0.0.1:0".parse().unwrap(),
            proxy_addr: None,
            concurrent_generators: 1,
            target_rps: 10,
        }
    }
}
