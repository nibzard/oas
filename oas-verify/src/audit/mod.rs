//! Audit log module for tamper-evident event tracking
//!
//! Provides JSON Lines-based append-only audit logging with hash chain
//! integrity verification for enterprise compliance and forensics.

mod event;
mod writer;
mod query;

pub use event::*;
pub use writer::*;
pub use query::*;

use sha2::{Digest, Sha256};
use std::path::PathBuf;
use thiserror::Error;

/// Audit log schema version
pub const AUDIT_LOG_VERSION: &str = "0.1.0";

/// Default audit log path
pub const DEFAULT_AUDIT_LOG_PATH: &str = "~/.oas-verify/audit.log";

/// Maximum log file size before rotation (100MB)
pub const MAX_LOG_SIZE_BYTES: u64 = 100 * 1024 * 1024;

/// Number of rotated logs to retain
pub const MAX_ROTATED_LOGS: usize = 10;

/// Errors that can occur during audit logging
#[derive(Debug, Error)]
pub enum AuditError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Hash computation error: {0}")]
    Hash(String),

    #[error("Log rotation error: {0}")]
    Rotation(String),

    #[error("Invalid log entry: {0}")]
    InvalidEntry(String),
}

/// Compute SHA-256 hash of JSON bytes (for hash chain)
pub fn compute_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    format!("sha256:{}", hex::encode(result))
}

/// Expand tilde in path
pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var("HOME").ok() {
            return path.replacen("~", &home, 1);
        }
    }
    path.to_string()
}

/// Get default audit log path expanded
pub fn default_audit_log_path() -> PathBuf {
    PathBuf::from(expand_tilde(DEFAULT_AUDIT_LOG_PATH))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_hash() {
        let data = b"test data";
        let hash = compute_hash(data);
        assert!(hash.starts_with("sha256:"));
        assert_eq!(hash.len(), 7 + 64); // "sha256:" + 64 hex chars
    }

    #[test]
    fn test_compute_hash_deterministic() {
        let data = b"deterministic data";
        let hash1 = compute_hash(data);
        let hash2 = compute_hash(data);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_expand_tilde() {
        let home = std::env::var("HOME").unwrap();
        let expanded = expand_tilde("~/audit.log");
        assert!(expanded.starts_with(&home));
        assert!(expanded.ends_with("/audit.log"));
    }

    #[test]
    fn test_expand_tilde_no_tilde() {
        let path = "/var/log/oas-verify/audit.log";
        let expanded = expand_tilde(path);
        assert_eq!(expanded, path);
    }

    #[test]
    fn test_default_audit_log_path() {
        let path = default_audit_log_path();
        // Should be expanded path
        let path_str = path.to_string_lossy();
        assert!(!path_str.starts_with("~"));
    }
}
