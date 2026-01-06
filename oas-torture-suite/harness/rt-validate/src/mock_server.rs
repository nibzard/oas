//! Mock HTTP server for runtime validation testing
//!
//! Provides a configurable HTTP server that can simulate various
//! API behaviors for testing runtime validation features.

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::Response,
    routing::{delete, get, post, put},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;

use crate::{HarnessError, HarnessResult};

/// Mock HTTP server for testing
pub struct MockServer {
    addr: SocketAddr,
    config: ServerConfig,
}

/// Configuration for the mock server
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Response status code
    pub status_code: StatusCode,
    /// Response headers
    pub headers: HashMap<String, String>,
    /// Response body template
    pub body_template: Option<serde_json::Value>,
    /// Simulate delay (ms)
    pub delay_ms: u64,
    /// Add random jitter to delay (ms)
    pub jitter_ms: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            status_code: StatusCode::OK,
            headers: HashMap::new(),
            body_template: None,
            delay_ms: 0,
            jitter_ms: 0,
        }
    }
}

/// Request received by the mock server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceivedRequest {
    pub method: String,
    pub path: String,
    pub query_params: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: Option<serde_json::Value>,
    pub timestamp: u64,
}

/// Server state for tracking requests
#[derive(Debug, Clone)]
struct ServerState {
    config: ServerConfig,
    received_requests: Arc<tokio::sync::Mutex<Vec<ReceivedRequest>>>,
}

impl MockServer {
    /// Create a new mock server with default config
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            addr,
            config: ServerConfig::default(),
        }
    }

    /// Create a new mock server with custom config
    pub fn with_config(addr: SocketAddr, config: ServerConfig) -> Self {
        Self { addr, config }
    }

    /// Start the mock server
    pub async fn start(self) -> HarnessResult<RunningServer> {
        let state = ServerState {
            config: self.config.clone(),
            received_requests: Arc::new(tokio::sync::Mutex::new(Vec::new())),
        };

        let app = Router::new()
            .route("/", get(handle_request))
            .route("/*path", get(handle_request))
            .route("/*path", post(handle_request))
            .route("/*path", put(handle_request))
            .route("/*path", delete(handle_request))
            .layer(TraceLayer::new_for_http())
            .with_state(state.clone());

        let listener = TcpListener::bind(self.addr).await.map_err(|e| {
            HarnessError::Server(format!("Failed to bind to {}: {}", self.addr, e))
        })?;

        let actual_addr = listener.local_addr().map_err(|e| {
            HarnessError::Server(format!("Failed to get local addr: {}", e))
        })?;

        info!("Mock server listening on {}", actual_addr);

        let server = axum::serve(listener, app);
        let handle = tokio::spawn(async move {
            server.await.map_err(|e| HarnessError::Server(format!("Server error: {}", e)))
        });

        Ok(RunningServer {
            addr: actual_addr,
            _handle: handle,
            received_requests: state.received_requests,
        })
    }
}

/// A running mock server
pub struct RunningServer {
    addr: SocketAddr,
    _handle: tokio::task::JoinHandle<Result<(), HarnessError>>,
    received_requests: Arc<tokio::sync::Mutex<Vec<ReceivedRequest>>>,
}

impl RunningServer {
    /// Get the address the server is listening on
    pub fn addr(&self) -> &SocketAddr {
        &self.addr
    }

    /// Get all received requests
    pub async fn get_requests(&self) -> Vec<ReceivedRequest> {
        self.received_requests.lock().await.clone()
    }

    /// Clear received requests
    pub async fn clear_requests(&self) {
        self.received_requests.lock().await.clear();
    }

    /// Get request count
    pub async fn request_count(&self) -> usize {
        self.received_requests.lock().await.len()
    }
}

/// Handle incoming requests
async fn handle_request(
    State(state): State<ServerState>,
    method: axum::http::Method,
    path: Path<String>,
    query: Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: Option<String>,
) -> Response {
    let path = path.clone();
    let config = state.config.clone();

    // Record the request
    let received = ReceivedRequest {
        method: method.to_string(),
        path: path.clone(),
        query_params: query.0.clone(),
        headers: headers_to_map(&headers),
        body: body.and_then(|b| serde_json::from_str(&b).ok()),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    };

    state.received_requests.lock().await.push(received);

    // Apply delay if configured
    if config.delay_ms > 0 {
        let delay = config.delay_ms
            + if config.jitter_ms > 0 {
                rand::random::<u64>() % config.jitter_ms
            } else {
                0
            };
        tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
    }

    // Build response
    let mut response = Response::new(axum::body::Body::empty());

    *response.status_mut() = config.status_code;

    // Add headers
    for (key, value) in config.headers {
        if let Ok(val) = HeaderValue::from_str(&value) {
            let header_name = key.parse::<axum::http::HeaderName>().unwrap();
            response.headers_mut().insert(header_name, val);
        }
    }

    // Add body if configured
    if let Some(body_template) = config.body_template {
        *response.body_mut() = Body::from(serde_json::to_string(&body_template).unwrap_or_default());
    }

    response
}

/// Convert HeaderMap to HashMap
fn headers_to_map(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(k, v)| {
            v.to_str().ok().map(|v_str| (k.as_str().to_string(), v_str.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_start() {
        let server = MockServer::new("127.0.0.1:0".parse().unwrap());
        let running = server.start().await.unwrap();
        assert!(running.addr().port() > 0);
    }

    #[tokio::test]
    async fn test_server_receive_request() {
        let server = MockServer::new("127.0.0.1:0".parse().unwrap());
        let running = server.start().await.unwrap();

        let client = reqwest::Client::new();
        let url = format!("http://{}/test", running.addr());
        client.get(&url).send().await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        assert_eq!(running.request_count().await, 1);
        let requests = running.get_requests().await;
        assert_eq!(requests[0].method, "GET");
        assert_eq!(requests[0].path, "test");
    }
}
