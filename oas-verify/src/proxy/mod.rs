//! OpenAPI validation proxy
//!
//! This module provides runtime validation capabilities for HTTP traffic.
//! It acts as a forward/reverse proxy that validates requests and responses
//! against OpenAPI specifications in real-time.

mod body;
mod config;
mod coverage;
mod deprecated_tracker;
mod drift_detector;
mod matcher;
mod profiler;
mod reporter;
mod server;
mod validator;

pub use body::BufferedBody;
pub use config::{ProxyFileConfig, ServerConfig, UpstreamConfig, TlsConfig, LoggingConfig, ConfigError};
pub use coverage::{CoverageAnalyzer, CoverageReport, DefinedOperation, OperationCoverage, UndefinedOperationCoverage};
pub use deprecated_tracker::{DeprecatedTracker, DeprecatedUsageReport, DeprecatedFieldStats, OperationDeprecatedUsage, TimelineEntry};
pub use drift_detector::{DriftDetector, DriftReport, OperationDrift, TypeMismatch, MissingField, ExtraField};
pub use matcher::{MatchError, MatchResult, OperationMatcher, PathTemplate, PathSegment};
pub use profiler::{TrafficProfiler, TrafficProfile, OperationStats, ParameterStats, ParamUsage, UndefinedOperation};
pub use reporter::{ViolationsReporter, ViolationRecord, ReporterError};
pub use server::ProxyServer;
pub use validator::{RequestValidator, ResponseValidator, ValidationResult, Violation, ViolationType};

/// Configuration for the validation proxy
#[derive(Debug, Clone)]
pub struct ProxyConfig {
    /// Local address to bind to (e.g., "127.0.0.1:8080")
    pub bind_addr: String,
    /// Maximum request body size to buffer (default: 10MB)
    pub max_buffer_size: usize,
    /// Enforce mode: block non-compliant requests with 503 (default: false)
    pub enforce_mode: bool,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:8080".to_string(),
            max_buffer_size: 10 * 1024 * 1024, // 10MB
            enforce_mode: false,
        }
    }
}
