//! Audit log query functionality
//!
//! Provides querying and filtering capabilities for audit logs.

use crate::audit::{AuditError, AuditEvent};
use serde::Serialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Query filter for audit logs
#[derive(Debug, Clone, Default)]
pub struct AuditQuery {
    /// Filter by event type
    pub event_type: Option<EventTypeFilter>,
    /// Filter by command
    pub command: Option<String>,
    /// Filter by spec path
    pub spec_path: Option<String>,
    /// Filter by spec hash (SHA-256)
    pub spec_hash: Option<String>,
    /// Filter by signer email
    pub signer: Option<String>,
    /// Filter by validation outcome
    pub outcome: Option<String>,
    /// Filter by timestamp range (start)
    pub after: Option<u64>,
    /// Filter by timestamp range (end)
    pub before: Option<u64>,
    /// Maximum number of results
    pub limit: Option<usize>,
    /// Reverse order (newest first)
    pub reverse: bool,
}

/// Event type filter
#[derive(Debug, Clone, PartialEq)]
pub enum EventTypeFilter {
    Validation,
    AttestationCreation,
    AttestationVerification,
    PolicyEvaluation,
}

/// Query result with metadata
#[derive(Debug, Serialize)]
pub struct QueryResult {
    /// Matching events
    pub events: Vec<AuditEvent>,
    /// Total events scanned
    pub total_scanned: usize,
    /// Log file path
    pub log_path: String,
}

impl AuditQuery {
    /// Create a new empty query
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by event type
    pub fn with_event_type(mut self, event_type: EventTypeFilter) -> Self {
        self.event_type = Some(event_type);
        self
    }

    /// Filter by command
    pub fn with_command(mut self, command: String) -> Self {
        self.command = Some(command);
        self
    }

    /// Filter by spec path
    pub fn with_spec_path(mut self, path: String) -> Self {
        self.spec_path = Some(path);
        self
    }

    /// Filter by spec hash
    pub fn with_spec_hash(mut self, hash: String) -> Self {
        self.spec_hash = Some(hash);
        self
    }

    /// Filter by signer email
    pub fn with_signer(mut self, signer: String) -> Self {
        self.signer = Some(signer);
        self
    }

    /// Filter by validation outcome
    pub fn with_outcome(mut self, outcome: String) -> Self {
        self.outcome = Some(outcome);
        self
    }

    /// Filter by timestamp (after)
    pub fn with_after(mut self, timestamp: u64) -> Self {
        self.after = Some(timestamp);
        self
    }

    /// Filter by timestamp (before)
    pub fn with_before(mut self, timestamp: u64) -> Self {
        self.before = Some(timestamp);
        self
    }

    /// Limit results
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Reverse order
    pub fn with_reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Execute the query against an audit log file
    pub fn execute(&self, log_path: &Path) -> Result<QueryResult, AuditError> {
        let file = File::open(log_path)?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();
        let mut total_scanned = 0;

        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            total_scanned += 1;

            // Parse the event
            let event: AuditEvent = serde_json::from_str(&line)
                .map_err(|e| AuditError::InvalidEntry(format!("Parse error: {}", e)))?;

            // Apply filters
            if self.matches(&event) {
                events.push(event);
            }

            // Check limit
            if let Some(limit) = self.limit {
                if events.len() >= limit {
                    break;
                }
            }
        }

        // Reverse if requested
        if self.reverse {
            events.reverse();
        }

        Ok(QueryResult {
            events,
            total_scanned,
            log_path: log_path.display().to_string(),
        })
    }

    /// Check if an event matches the query filters
    fn matches(&self, event: &AuditEvent) -> bool {
        // Filter by event type
        if let Some(ref filter) = self.event_type {
            match filter {
                EventTypeFilter::Validation => {
                    if event.event_type != crate::audit::event::EventType::Validation {
                        return false;
                    }
                }
                EventTypeFilter::AttestationCreation => {
                    if event.event_type != crate::audit::event::EventType::AttestationCreation {
                        return false;
                    }
                }
                EventTypeFilter::AttestationVerification => {
                    if event.event_type != crate::audit::event::EventType::AttestationVerification {
                        return false;
                    }
                }
                EventTypeFilter::PolicyEvaluation => {
                    if event.event_type != crate::audit::event::EventType::PolicyEvaluation {
                        return false;
                    }
                }
            }
        }

        // Filter by command
        if let Some(ref cmd) = self.command {
            if event.command != *cmd {
                return false;
            }
        }

        // Filter by spec path
        if let Some(ref path) = self.spec_path {
            if let Some(ref spec) = event.spec {
                if !spec.path.contains(path) && spec.path != *path {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Filter by spec hash
        if let Some(ref hash) = self.spec_hash {
            if let Some(ref spec) = event.spec {
                if !spec.fingerprint.sha256.contains(hash) && spec.fingerprint.sha256 != *hash {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Filter by signer
        if let Some(ref signer) = self.signer {
            if let Some(ref attestation) = event.attestation {
                if let Some(ref email) = attestation.signer_email {
                    if email != signer {
                        return false;
                    }
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Filter by outcome
        if let Some(ref outcome) = self.outcome {
            if let Some(ref validation) = event.validation {
                if validation.outcome != *outcome {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Filter by timestamp (after)
        if let Some(after) = self.after {
            if event.timestamp < after {
                return false;
            }
        }

        // Filter by timestamp (before)
        if let Some(before) = self.before {
            if event.timestamp > before {
                return false;
            }
        }

        true
    }

    /// Parse query string (e.g., "spec-hash:<hash>" or "signer:<email>")
    pub fn parse_from_string(query_str: &str) -> Result<Self, AuditError> {
        let mut query = Self::new();

        for part in query_str.split_whitespace() {
            if let Some((key, value)) = part.split_once(':') {
                match key {
                    "type" | "event-type" => {
                        let filter = match value.to_lowercase().as_str() {
                            "validation" => EventTypeFilter::Validation,
                            "attestation-creation" | "attestation_creation" => EventTypeFilter::AttestationCreation,
                            "attestation-verification" | "attestation_verification" => EventTypeFilter::AttestationVerification,
                            "policy-evaluation" | "policy_evaluation" => EventTypeFilter::PolicyEvaluation,
                            _ => return Err(AuditError::InvalidEntry(format!("Invalid event type: {}", value))),
                        };
                        query.event_type = Some(filter);
                    }
                    "cmd" | "command" => {
                        query.command = Some(value.to_string());
                    }
                    "spec" | "spec-path" | "path" => {
                        query.spec_path = Some(value.to_string());
                    }
                    "spec-hash" | "hash" => {
                        query.spec_hash = Some(value.to_string());
                    }
                    "signer" => {
                        query.signer = Some(value.to_string());
                    }
                    "outcome" => {
                        query.outcome = Some(value.to_string());
                    }
                    "after" => {
                        let ts = value.parse::<u64>()
                            .map_err(|_| AuditError::InvalidEntry(format!("Invalid timestamp: {}", value)))?;
                        query.after = Some(ts);
                    }
                    "before" => {
                        let ts = value.parse::<u64>()
                            .map_err(|_| AuditError::InvalidEntry(format!("Invalid timestamp: {}", value)))?;
                        query.before = Some(ts);
                    }
                    "limit" => {
                        let limit = value.parse::<usize>()
                            .map_err(|_| AuditError::InvalidEntry(format!("Invalid limit: {}", value)))?;
                        query.limit = Some(limit);
                    }
                    _ => {
                        return Err(AuditError::InvalidEntry(format!("Unknown query key: {}", key)));
                    }
                }
            }
        }

        Ok(query)
    }
}

/// Query output format
#[derive(Debug, Clone, PartialEq)]
pub enum OutputFormat {
    Text,
    Json,
    JsonLines,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Result<Self, AuditError> {
        match s.to_lowercase().as_str() {
            "text" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            "jsonl" | "jsonlines" => Ok(OutputFormat::JsonLines),
            _ => Err(AuditError::InvalidEntry(format!("Invalid output format: {}", s))),
        }
    }
}

/// Format query result for output
pub fn format_result(result: &QueryResult, format: &OutputFormat) -> String {
    match format {
        OutputFormat::Json => {
            serde_json::to_string_pretty(result).unwrap_or_else(|_| "Error formatting result".to_string())
        }
        OutputFormat::JsonLines => {
            result.events.iter()
                .map(|e| serde_json::to_string(e).unwrap_or_else(|_| "Error formatting event".to_string()))
                .collect::<Vec<_>>()
                .join("\n")
        }
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str(&format!("Audit Log Query Results\n"));
            output.push_str(&format!("Log: {}\n", result.log_path));
            output.push_str(&format!("Events found: {} (scanned: {})\n\n", result.events.len(), result.total_scanned));

            if result.events.is_empty() {
                output.push_str("No matching events found.\n");
            } else {
                for (i, event) in result.events.iter().enumerate() {
                    output.push_str(&format!("[{}]\n", i + 1));
                    output.push_str(&format_event(event));
                    output.push_str("\n");
                }
            }

            output
        }
    }
}

/// Format a single event as text
fn format_event(event: &AuditEvent) -> String {
    let mut output = String::new();

    // Basic info
    output.push_str(&format!("  ID: {}\n", event.event_id));
    output.push_str(&format!("  Timestamp: {} ({})\n",
        event.timestamp,
        format_timestamp(event.timestamp)
    ));
    output.push_str(&format!("  Type: {:?}\n", event.event_type));
    output.push_str(&format!("  Command: {}\n", event.command));

    // Spec info
    if let Some(ref spec) = event.spec {
        output.push_str("  Spec:\n");
        output.push_str(&format!("    Path: {}\n", spec.path));
        let hash_preview = if spec.fingerprint.sha256.len() > 16 {
            format!("{}...", &spec.fingerprint.sha256[..16])
        } else {
            spec.fingerprint.sha256.clone()
        };
        output.push_str(&format!("    Hash: {}\n", hash_preview));
        if let Some(ref version) = spec.oas_version {
            output.push_str(&format!("    OAS Version: {}\n", version));
        }
    }

    // Validation info
    if let Some(ref validation) = event.validation {
        output.push_str("  Validation:\n");
        output.push_str(&format!("    Outcome: {}\n", validation.outcome));
        if let Some(ref summary) = validation.summary {
            output.push_str(&format!("    Issues: {} total, {} error, {} warn, {} info\n",
                summary.total, summary.error, summary.warn, summary.info));
        }
        if let Some(ref duration) = validation.duration_ms {
            output.push_str(&format!("    Duration: {}ms\n", duration));
        }
    }

    // Attestation info
    if let Some(ref attestation) = event.attestation {
        output.push_str("  Attestation:\n");
        if let Some(ref verified) = attestation.verified {
            output.push_str(&format!("    Verified: {}\n", verified));
        }
        if let Some(ref email) = attestation.signer_email {
            output.push_str(&format!("    Signer: {}\n", email));
        }
    }

    output
}

/// Format Unix timestamp as human-readable
fn format_timestamp(ts: u64) -> String {
    use std::time::{UNIX_EPOCH, Duration};

    let datetime = UNIX_EPOCH + Duration::from_secs(ts);
    if let Ok(elapsed) = datetime.elapsed() {
        let secs = elapsed.as_secs();
        if secs < 60 {
            format!("{} seconds ago", secs)
        } else if secs < 3600 {
            format!("{} minutes ago", secs / 60)
        } else if secs < 86400 {
            format!("{} hours ago", secs / 3600)
        } else {
            format!("{} days ago", secs / 86400)
        }
    } else {
        format!("{:?}", datetime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::event::EventType;

    #[test]
    fn test_query_parse() {
        let query = AuditQuery::parse_from_string("type:validation cmd:verify limit:10")
            .unwrap();

        assert_eq!(query.event_type, Some(EventTypeFilter::Validation));
        assert_eq!(query.command, Some("verify".to_string()));
        assert_eq!(query.limit, Some(10));
    }

    #[test]
    fn test_query_parse_hash() {
        let query = AuditQuery::parse_from_string("spec-hash:abc123")
            .unwrap();

        assert_eq!(query.spec_hash, Some("abc123".to_string()));
    }

    #[test]
    fn test_query_builder() {
        let query = AuditQuery::new()
            .with_event_type(EventTypeFilter::Validation)
            .with_command("verify".to_string())
            .with_limit(5);

        assert_eq!(query.event_type, Some(EventTypeFilter::Validation));
        assert_eq!(query.command, Some("verify".to_string()));
        assert_eq!(query.limit, Some(5));
    }

    #[test]
    fn test_output_format_parse() {
        assert_eq!(OutputFormat::from_str("text").unwrap(), OutputFormat::Text);
        assert_eq!(OutputFormat::from_str("json").unwrap(), OutputFormat::Json);
        assert_eq!(OutputFormat::from_str("jsonl").unwrap(), OutputFormat::JsonLines);
        assert!(OutputFormat::from_str("invalid").is_err());
    }
}
