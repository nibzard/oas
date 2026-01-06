//! Proxy configuration file support
//!
//! Loads proxy configuration from YAML files with validation.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur when loading proxy configuration
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    ReadError(#[from] std::io::Error),

    #[error("Failed to parse config file: {0}")]
    ParseError(String),

    #[error("Invalid configuration: {0}")]
    ValidationError(String),
}

/// Proxy configuration file structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProxyFileConfig {
    /// OpenAPI specification path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<String>,

    /// Server configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<ServerConfig>,

    /// Upstream configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<UpstreamConfig>,

    /// TLS configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsConfig>,

    /// Logging configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logging: Option<LoggingConfig>,
}

impl Default for ProxyFileConfig {
    fn default() -> Self {
        Self {
            spec: None,
            server: None,
            upstream: None,
            tls: None,
            logging: None,
        }
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// Host to bind to (default: 127.0.0.1)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,

    /// Port to listen on (default: 8080)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,

    /// Maximum request/response body size to buffer in bytes (default: 10MB)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_body_size: Option<usize>,

    /// Enforce mode: block non-compliant requests with 503 (default: false)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce: Option<bool>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: Some("127.0.0.1".to_string()),
            port: Some(8080),
            max_body_size: Some(10 * 1024 * 1024),
            enforce: Some(false),
        }
    }
}

/// Upstream configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpstreamConfig {
    /// Upstream target host/port (e.g., "api.example.com:8080" or "http://localhost:3000")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,

    /// Request timeout in seconds (default: 30)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,

    /// Whether to keep connections alive (default: true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<bool>,
}

impl Default for UpstreamConfig {
    fn default() -> Self {
        Self {
            target: None,
            timeout_secs: Some(30),
            keep_alive: Some(true),
        }
    }
}

/// TLS configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TlsConfig {
    /// Path to TLS certificate file (PEM format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_path: Option<String>,

    /// Path to TLS private key file (PEM format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,

    /// Path to CA certificate for client verification
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ca_path: Option<String>,

    /// Whether to verify client certificates (default: false)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_client: Option<bool>,
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self {
            cert_path: None,
            key_path: None,
            ca_path: None,
            verify_client: Some(false),
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    /// Log level (error, warn, info, debug, trace)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,

    /// Log format (text, json)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,

    /// Path to log file (default: stdout)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: Some("info".to_string()),
            format: Some("text".to_string()),
            file: None,
        }
    }
}

impl ProxyFileConfig {
    /// Load configuration from a YAML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let content = fs::read_to_string(path)?;

        let config: Self = serde_yaml::from_str(&content)
            .map_err(|e| ConfigError::ParseError(format!("YAML parse error: {}", e)))?;

        // Validate configuration
        config.validate()?;

        Ok(config)
    }

    /// Validate the configuration
    fn validate(&self) -> Result<(), ConfigError> {
        // Validate TLS configuration: if cert is provided, key must be provided
        if let Some(tls) = &self.tls {
            if tls.cert_path.is_some() && tls.key_path.is_none() {
                return Err(ConfigError::ValidationError(
                    "TLS cert_path requires key_path".to_string(),
                ));
            }
            if tls.key_path.is_some() && tls.cert_path.is_none() {
                return Err(ConfigError::ValidationError(
                    "TLS key_path requires cert_path".to_string(),
                ));
            }
        }

        // Validate logging level
        if let Some(logging) = &self.logging {
            if let Some(level) = &logging.level {
                let valid_levels = ["error", "warn", "info", "debug", "trace"];
                if !valid_levels.contains(&level.as_str()) {
                    return Err(ConfigError::ValidationError(format!(
                        "Invalid log level '{}'. Must be one of: {}",
                        level,
                        valid_levels.join(", ")
                    )));
                }
            }

            // Validate logging format
            if let Some(format) = &logging.format {
                let valid_formats = ["text", "json"];
                if !valid_formats.contains(&format.as_str()) {
                    return Err(ConfigError::ValidationError(format!(
                        "Invalid log format '{}'. Must be one of: {}",
                        format,
                        valid_formats.join(", ")
                    )));
                }
            }
        }

        Ok(())
    }

    /// Get spec path, returning error if not set
    pub fn get_spec(&self) -> Result<&String, ConfigError> {
        self.spec.as_ref().ok_or_else(|| {
            ConfigError::ValidationError("spec field is required in config file".to_string())
        })
    }

    /// Get host with default
    pub fn get_host(&self) -> String {
        self.server
            .as_ref()
            .and_then(|s| s.host.clone())
            .unwrap_or_else(|| "127.0.0.1".to_string())
    }

    /// Get port with default
    pub fn get_port(&self) -> u16 {
        self.server
            .as_ref()
            .and_then(|s| s.port)
            .unwrap_or(8080)
    }

    /// Get max body size with default
    pub fn get_max_body_size(&self) -> usize {
        self.server
            .as_ref()
            .and_then(|s| s.max_body_size)
            .unwrap_or(10 * 1024 * 1024)
    }

    /// Get upstream target
    pub fn get_upstream_target(&self) -> Option<&String> {
        self.upstream.as_ref().and_then(|u| u.target.as_ref())
    }

    /// Get upstream timeout
    pub fn get_upstream_timeout(&self) -> u64 {
        self.upstream
            .as_ref()
            .and_then(|u| u.timeout_secs)
            .unwrap_or(30)
    }

    /// Get keep-alive setting
    pub fn get_keep_alive(&self) -> bool {
        self.upstream
            .as_ref()
            .and_then(|u| u.keep_alive)
            .unwrap_or(true)
    }

    /// Get enforce mode setting
    pub fn get_enforce(&self) -> bool {
        self.server
            .as_ref()
            .and_then(|s| s.enforce)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_config_default_has_enforce_disabled() {
        let config = ServerConfig::default();
        assert_eq!(config.enforce, Some(false), "Default enforce should be Some(false)");
    }

    #[test]
    fn test_server_config_with_enforce_enabled() {
        let config = ServerConfig {
            host: Some("127.0.0.1".to_string()),
            port: Some(8080),
            max_body_size: Some(10 * 1024 * 1024),
            enforce: Some(true),
        };
        assert_eq!(config.enforce, Some(true), "enforce should be Some(true)");
    }

    #[test]
    fn test_proxy_file_config_get_enforce_when_set() {
        let config = ProxyFileConfig {
            spec: Some("spec.yaml".to_string()),
            server: Some(ServerConfig {
                host: None,
                port: None,
                max_body_size: None,
                enforce: Some(true),
            }),
            ..Default::default()
        };
        assert!(config.get_enforce(), "get_enforce should return true when enforce is Some(true)");
    }

    #[test]
    fn test_proxy_file_config_get_enforce_when_not_set() {
        let config = ProxyFileConfig {
            spec: Some("spec.yaml".to_string()),
            server: Some(ServerConfig {
                host: None,
                port: None,
                max_body_size: None,
                enforce: None,
            }),
            ..Default::default()
        };
        assert!(!config.get_enforce(), "get_enforce should return false when enforce is None");
    }

    #[test]
    fn test_proxy_file_config_get_enforce_when_no_server_config() {
        let config = ProxyFileConfig {
            spec: Some("spec.yaml".to_string()),
            server: None,
            ..Default::default()
        };
        assert!(!config.get_enforce(), "get_enforce should return false when no server config");
    }

    #[test]
    fn test_proxy_file_config_get_enforce_when_explicitly_disabled() {
        let config = ProxyFileConfig {
            spec: Some("spec.yaml".to_string()),
            server: Some(ServerConfig {
                host: None,
                port: None,
                max_body_size: None,
                enforce: Some(false),
            }),
            ..Default::default()
        };
        assert!(!config.get_enforce(), "get_enforce should return false when enforce is Some(false)");
    }
}
