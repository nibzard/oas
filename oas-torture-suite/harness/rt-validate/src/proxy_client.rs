//! Proxy client for traffic capture and validation
//!
//! Client for sending requests through a validation proxy and
//! capturing the results for analysis.

use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

use crate::{HarnessError, HarnessResult};

/// Proxy client for runtime validation
pub struct ProxyClient {
    client: Client,
    proxy_url: String,
    openapi_spec: Option<serde_json::Value>,
}

/// Request to send through the proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyRequest {
    #[serde(skip)]
    pub method: Method,
    pub path: String,
    pub query_params: Option<Vec<(String, String)>>,
    pub headers: Option<Vec<(String, String)>>,
    pub body: Option<serde_json::Value>,
}

/// Response received from the proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub validation_errors: Vec<String>,
    pub duration_ms: u64,
}

/// Validation report from the proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    pub total_requests: u64,
    pub valid_requests: u64,
    pub invalid_requests: u64,
    pub undefined_operations: Vec<UndefinedOperation>,
    pub schema_drift: Vec<SchemaDriftEntry>,
    pub deprecated_usage: Vec<DeprecatedUsageEntry>,
    pub status_code_mismatches: Vec<StatusCodeMismatch>,
}

/// Undefined operation detected by proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndefinedOperation {
    pub method: String,
    pub path: String,
    pub call_count: u64,
}

/// Schema drift detected by proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaDriftEntry {
    pub operation_id: String,
    pub field_path: String,
    pub expected_type: String,
    pub actual_type: String,
}

/// Deprecated field usage detected by proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeprecatedUsageEntry {
    pub field_path: String,
    pub operation_id: String,
    pub usage_count: u64,
}

/// Status code mismatch detected by proxy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusCodeMismatch {
    pub operation_id: String,
    pub status_code: u16,
    pub defined_in_spec: bool,
}

impl ProxyClient {
    /// Create a new proxy client
    pub fn new(proxy_url: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
            proxy_url,
            openapi_spec: None,
        }
    }

    /// Load OpenAPI spec for validation
    pub fn with_openapi_spec(mut self, spec_path: &Path) -> HarnessResult<Self> {
        let spec_content = std::fs::read_to_string(spec_path)?;
        self.openapi_spec = Some(serde_json::from_str(&spec_content)?);
        Ok(self)
    }

    /// Send a request through the proxy
    pub async fn send_request(&self, request: ProxyRequest) -> HarnessResult<ProxyResponse> {
        let start = std::time::Instant::now();

        let url = format!("{}{}", self.proxy_url, request.path);

        let mut req_builder = self.client.request(request.method.clone(), &url);

        if let Some(query) = request.query_params {
            req_builder = req_builder.query(&query);
        }

        if let Some(headers) = request.headers {
            for (key, value) in headers {
                req_builder = req_builder.header(&key, &value);
            }
        }

        if let Some(body) = request.body {
            req_builder = req_builder.json(&body);
        }

        let resp = req_builder
            .send()
            .await
            .map_err(|e| HarnessError::Client(format!("Request failed: {}", e)))?;

        let status = resp.status().as_u16();
        let headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .filter_map(|(k, v)| {
                v.to_str()
                    .ok()
                    .map(|v_str| (k.as_str().to_string(), v_str.to_string()))
            })
            .collect();

        let body = resp
            .text()
            .await
            .map_err(|e| HarnessError::Client(format!("Failed to read body: {}", e)))?;

        let duration = start.elapsed().as_millis() as u64;

        // Check for validation errors in response headers
        let validation_errors = headers
            .iter()
            .filter(|(k, _)| k.to_lowercase() == "x-validation-error")
            .map(|(_, v)| v.clone())
            .collect();

        Ok(ProxyResponse {
            status,
            headers,
            body,
            validation_errors,
            duration_ms: duration,
        })
    }

    /// Send multiple requests through the proxy
    pub async fn send_requests(
        &self,
        requests: Vec<ProxyRequest>,
    ) -> HarnessResult<Vec<ProxyResponse>> {
        let mut responses = Vec::new();

        for request in requests {
            let response = self.send_request(request).await?;
            responses.push(response);
        }

        Ok(responses)
    }

    /// Get validation report from proxy
    pub async fn get_validation_report(&self) -> HarnessResult<ValidationReport> {
        let report_url = format!("{}/__validation_report__", self.proxy_url);

        let resp = self
            .client
            .get(&report_url)
            .send()
            .await
            .map_err(|e| HarnessError::Client(format!("Failed to get report: {}", e)))?;

        let report: ValidationReport = resp
            .json()
            .await
            .map_err(|e| HarnessError::Client(format!("Failed to parse report: {}", e)))?;

        Ok(report)
    }

    /// Reset proxy state
    pub async fn reset(&self) -> HarnessResult<()> {
        let reset_url = format!("{}/__reset__", self.proxy_url);

        self.client
            .post(&reset_url)
            .send()
            .await
            .map_err(|e| HarnessError::Client(format!("Failed to reset: {}", e)))?;

        Ok(())
    }

    /// Get proxy health status
    pub async fn health_check(&self) -> HarnessResult<bool> {
        let health_url = format!("{}/__health__", self.proxy_url);

        let resp = self
            .client
            .get(&health_url)
            .send()
            .await
            .map_err(|e| HarnessError::Client(format!("Health check failed: {}", e)))?;

        Ok(resp.status().is_success())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = ProxyClient::new("http://localhost:8080".to_string());
        assert_eq!(client.proxy_url, "http://localhost:8080");
    }

    #[test]
    fn test_proxy_request_builder() {
        let request = ProxyRequest {
            method: Method::GET,
            path: "/users".to_string(),
            query_params: Some(vec![("limit".to_string(), "10".to_string())]),
            headers: Some(vec![("Authorization".to_string(), "Bearer token".to_string())]),
            body: None,
        };

        assert_eq!(request.method, Method::GET);
        assert_eq!(request.path, "/users");
        assert!(request.query_params.is_some());
        assert!(request.headers.is_some());
    }
}
