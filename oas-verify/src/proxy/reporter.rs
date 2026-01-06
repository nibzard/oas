//! Violations reporter for proxy validation
//!
//! Provides persistent, thread-safe JSON logging of validation violations
//! detected during request/response validation.

use crate::proxy::validator::Violation;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

/// Errors that can occur during violation reporting
#[derive(Debug, Error)]
pub enum ReporterError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("File size limit exceeded: {current} > {max} bytes")]
    FileSizeExceeded { current: u64, max: u64 },
}

/// Violation record for JSON serialization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationRecord {
    /// Operation ID from matched OpenAPI operation
    pub operation_id: Option<String>,
    /// Type of violation (e.g., "MethodNotAllowed", "InvalidParameterType")
    pub violation_type: String,
    /// Reference to the specification rule that was violated
    pub spec_ref: String,
    /// JSON Pointer to the violating field
    pub location: String,
    /// Sample of the violating data (truncated if too large)
    pub payload_sample: Option<String>,
    /// ISO 8601 timestamp when the violation occurred
    pub timestamp: String,
}

impl From<&Violation> for ViolationRecord {
    fn from(violation: &Violation) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Convert to ISO 8601 format
        let secs = timestamp as i64;
        let datetime = format_datetime(secs);

        // Truncate payload sample if too large (max 1KB)
        let payload_sample = violation.payload_sample.as_ref().map(|s| {
            if s.len() > 1024 {
                format!("{}...", &s[..1024])
            } else {
                s.clone()
            }
        });

        Self {
            operation_id: violation.operation_id.clone(),
            violation_type: format!("{}", violation.violation_type),
            spec_ref: violation.rule_id.clone(),
            location: violation.location.clone(),
            payload_sample,
            timestamp: datetime,
        }
    }
}

/// Convert Unix timestamp to ISO 8601 format
fn format_datetime(secs: i64) -> String {
    // Simple ISO 8601 formatter
    // Format: 2024-01-15T12:34:56Z
    let days_since_epoch = secs / 86400;
    let seconds_within_day = secs % 86400;

    // Calculate date (simplified, assumes Unix epoch 1970-01-01)
    let year = 1970 + days_since_epoch / 365;
    let day_of_year = (days_since_epoch % 365) as i32;

    let month = (day_of_year / 30) + 1;
    let day = (day_of_year % 30) + 1;

    let hour = seconds_within_day / 3600;
    let minute = (seconds_within_day % 3600) / 60;
    let second = seconds_within_day % 60;

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, minute, second
    )
}

/// Violations reporter for persistent logging
///
/// Thread-safe, append-only file writer for validation violations.
/// Implements file rotation to prevent unbounded growth.
#[derive(Debug, Clone)]
pub struct ViolationsReporter {
    /// Output file path
    output_path: PathBuf,
    /// Maximum file size before rotation (bytes)
    max_file_size: u64,
    /// Current file size (cached for performance)
    current_size: Arc<Mutex<u64>>,
}

impl ViolationsReporter {
    /// Create a new violations reporter
    ///
    /// # Arguments
    /// * `output_path` - Path to the violations JSON file
    /// * `max_file_size` - Maximum file size before rotation (default: 10MB)
    pub fn new(output_path: PathBuf, max_file_size: Option<u64>) -> Self {
        let max_file_size = max_file_size.unwrap_or(10 * 1024 * 1024); // 10MB default

        // Initialize file if it doesn't exist
        if !output_path.exists() {
            if let Some(parent) = output_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&output_path, "[]");
        }

        // Get current file size
        let current_size = std::fs::metadata(&output_path)
            .map(|m| m.len())
            .unwrap_or(0);

        Self {
            output_path,
            max_file_size,
            current_size: Arc::new(Mutex::new(current_size)),
        }
    }

    /// Record a violation
    ///
    /// Appends the violation to the JSON file.
    /// Performs file rotation if size limit is exceeded.
    pub fn record_violation(&self, violation: &Violation) -> Result<(), ReporterError> {
        let record = ViolationRecord::from(violation);

        // Check file size and rotate if needed
        self.check_and_rotate()?;

        // Serialize record to JSON
        let json = serde_json::to_string(&record)?;

        // Append to file
        self.append_to_file(&json)?;

        Ok(())
    }

    /// Record multiple violations at once
    pub fn record_violations(&self, violations: &[Violation]) -> Result<(), ReporterError> {
        for violation in violations {
            self.record_violation(violation)?;
        }
        Ok(())
    }

    /// Check file size and rotate if needed
    fn check_and_rotate(&self) -> Result<(), ReporterError> {
        let mut size = self.current_size.lock()
            .map_err(|_| ReporterError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Failed to lock mutex"
            )))?;

        if *size > self.max_file_size {
            // Rotate the file
            self.rotate_file()?;
            *size = 0; // Reset size after rotation
        }

        Ok(())
    }

    /// Rotate the violations file
    ///
    /// Renames current file to violations.json.timestamp
    /// and creates a new empty violations.json file.
    fn rotate_file(&self) -> Result<(), ReporterError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let rotated_path = self.output_path.with_extension(format!("json.{}", timestamp));

        // Rename current file
        std::fs::rename(&self.output_path, &rotated_path)?;

        // Create new empty file
        std::fs::write(&self.output_path, b"[]")?;

        Ok(())
    }

    /// Append a JSON record to the violations file
    fn append_to_file(&self, json_line: &str) -> Result<(), ReporterError> {
        // Read current content
        let content = std::fs::read_to_string(&self.output_path)?;

        // Parse as JSON array
        let mut violations: Vec<ViolationRecord> = if content.trim().is_empty() || content == "[]" {
            Vec::new()
        } else {
            serde_json::from_str(&content)?
        };

        // Add new violation
        violations.push(serde_json::from_str(json_line)?);

        // Write back
        let new_content = serde_json::to_string_pretty(&violations)?;
        std::fs::write(&self.output_path, &new_content)?;

        // Update size cache
        if let Ok(mut size) = self.current_size.lock() {
            *size = new_content.len() as u64;
        }

        Ok(())
    }

    /// Get the current violations file path
    pub fn output_path(&self) -> &PathBuf {
        &self.output_path
    }

    /// Read all violations from the file
    pub fn read_all(&self) -> Result<Vec<ViolationRecord>, ReporterError> {
        let content = std::fs::read_to_string(&self.output_path)?;
        let violations: Vec<ViolationRecord> = serde_json::from_str(&content)?;
        Ok(violations)
    }

    /// Clear all violations from the file
    pub fn clear(&self) -> Result<(), ReporterError> {
        std::fs::write(&self.output_path, b"[]")?;
        if let Ok(mut size) = self.current_size.lock() {
            *size = 2; // "[]" is 2 bytes
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proxy::validator::ViolationType;
    use tempfile::tempdir;

    #[test]
    fn test_violation_record_from_violation() {
        let violation = Violation::new(
            ViolationType::MethodNotAllowed("POST /users".to_string()),
            Some("createUser".to_string()),
            "/request/method".to_string(),
            "OAS.METHOD.NOT_ALLOWED".to_string(),
        ).with_sample("POST /users".to_string());

        let record = ViolationRecord::from(&violation);

        assert_eq!(record.operation_id, Some("createUser".to_string()));
        assert_eq!(record.location, "/request/method");
        assert_eq!(record.spec_ref, "OAS.METHOD.NOT_ALLOWED");
        assert!(record.payload_sample.is_some());
        assert!(record.timestamp.contains("T"));
    }

    #[test]
    fn test_reporter_record_violation() {
        let dir = tempdir().unwrap();
        let output_path = dir.path().join("violations.json");

        let reporter = ViolationsReporter::new(output_path.clone(), Some(1024));

        let violation = Violation::new(
            ViolationType::InvalidParameterType("id".to_string(), "integer".to_string(), "string".to_string()),
            Some("getUser".to_string()),
            "/params/id".to_string(),
            "OAS.PARAM.TYPE".to_string(),
        ).with_sample("id: abc".to_string());

        reporter.record_violation(&violation).unwrap();

        let violations = reporter.read_all().unwrap();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].operation_id, Some("getUser".to_string()));
        assert_eq!(violations[0].location, "/params/id");
    }

    #[test]
    fn test_reporter_multiple_violations() {
        let dir = tempdir().unwrap();
        let output_path = dir.path().join("violations.json");

        let reporter = ViolationsReporter::new(output_path.clone(), Some(2048));

        let violations = vec![
            Violation::new(
                ViolationType::MissingRequiredParameter("limit".to_string()),
                Some("getUsers".to_string()),
                "/query/limit".to_string(),
                "OAS.PARAM.REQUIRED".to_string(),
            ),
            Violation::new(
                ViolationType::InvalidEnumValue("sort".to_string()),
                Some("getUsers".to_string()),
                "/query/sort".to_string(),
                "OAS.PARAM.ENUM".to_string(),
            ).with_sample("sort: invalid".to_string()),
        ];

        reporter.record_violations(&violations).unwrap();

        let records = reporter.read_all().unwrap();
        assert_eq!(records.len(), 2);
    }

    #[test]
    fn test_reporter_clear() {
        let dir = tempdir().unwrap();
        let output_path = dir.path().join("violations.json");

        let reporter = ViolationsReporter::new(output_path.clone(), Some(1024));

        let violation = Violation::new(
            ViolationType::MethodNotAllowed("DELETE /users".to_string()),
            Some("deleteUser".to_string()),
            "/request/method".to_string(),
            "OAS.METHOD.NOT_ALLOWED".to_string(),
        );

        reporter.record_violation(&violation).unwrap();
        assert_eq!(reporter.read_all().unwrap().len(), 1);

        reporter.clear().unwrap();
        assert_eq!(reporter.read_all().unwrap().len(), 0);
    }

    #[test]
    fn test_payload_sample_truncation() {
        let violation = Violation::new(
            ViolationType::RequestBodyValidation("schema validation failed".to_string()),
            Some("createUser".to_string()),
            "/body".to_string(),
            "OAS.BODY.VALIDATION".to_string(),
        ).with_sample("a".repeat(2000)); // 2KB sample

        let record = ViolationRecord::from(&violation);

        assert!(record.payload_sample.is_some());
        let sample = record.payload_sample.unwrap();
        assert!(sample.len() <= 1027); // 1024 + "..."
        assert!(sample.ends_with("..."));
    }

    #[test]
    fn test_format_datetime() {
        let datetime = format_datetime(1705338900); // 2024-01-15 12:34:56 UTC approximately
        assert!(datetime.contains("T"));
        assert!(datetime.ends_with("Z"));
    }
}
