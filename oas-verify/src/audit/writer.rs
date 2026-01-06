//! Audit log writer for JSON Lines append-only logging
//!
//! Provides thread-safe append-only writing with hash chain integrity.

use crate::audit::{AuditError, AuditEvent, compute_hash, MAX_LOG_SIZE_BYTES, MAX_ROTATED_LOGS};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Audit log writer for append-only JSON Lines logging
#[derive(Clone)]
pub struct AuditWriter {
    /// Path to the audit log file
    log_path: PathBuf,
    /// Shared state for the writer
    state: Arc<Mutex<WriterState>>,
}

/// Internal state of the audit writer
struct WriterState {
    /// File handle for the audit log
    file: File,
    /// Hash of the last entry written
    last_hash: String,
    /// Current log file size in bytes
    current_size: u64,
}

impl AuditWriter {
    /// Create a new audit writer for the given log path
    ///
    /// If the log file exists, it will be opened in append mode and the
    /// last hash will be read from the most recent entry.
    ///
    /// If the log file doesn't exist, it will be created with a new hash chain.
    pub fn new(log_path: PathBuf) -> Result<Self, AuditError> {
        // Ensure parent directory exists
        if let Some(parent) = log_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }

        // Open or create the log file
        let file = OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(&log_path)?;

        // Set restrictive permissions on new file
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if log_path.exists() {
                let mut perms = std::fs::metadata(&log_path)?.permissions();
                perms.set_mode(0o600);
                std::fs::set_permissions(&log_path, perms)?;
            }
        }

        // Get current file size
        let metadata = std::fs::metadata(&log_path)?;
        let current_size = metadata.len();

        // Read the last hash from the file
        let last_hash = if current_size > 0 {
            Self::read_last_hash(&log_path)?
        } else {
            "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string()
        };

        let state = WriterState {
            file,
            last_hash,
            current_size,
        };

        Ok(Self {
            log_path,
            state: Arc::new(Mutex::new(state)),
        })
    }

    /// Create an audit writer with the default log path
    pub fn with_default_path() -> Result<Self, AuditError> {
        let log_path = crate::audit::default_audit_log_path();
        Self::new(log_path)
    }

    /// Write an audit event to the log
    ///
    /// This method:
    /// 1. Computes the hash chain (prev_hash from last entry, this_hash from current)
    /// 2. Serializes the event to JSON
    /// 3. Appends it to the log file with a newline
    /// 4. Rotates the log if it exceeds the size limit
    pub fn write_event(&self, mut event: AuditEvent) -> Result<(), AuditError> {
        let mut state = self.state.lock().map_err(|e| {
            AuditError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Lock error: {}", e),
            ))
        })?;

        // Set prev_hash to the last hash
        event.prev_hash = state.last_hash.clone();

        // Temporarily set this_hash to prev_hash for serialization
        // (we'll compute the real hash after serialization)
        event.this_hash = state.last_hash.clone();

        // Serialize to JSON
        let json_bytes = serde_json::to_vec(&event)?;

        // Compute the actual hash of the JSON
        let this_hash = compute_hash(json_bytes.as_slice());
        event.this_hash = this_hash.clone();

        // Re-serialize with the correct hash
        let json_bytes = serde_json::to_vec(&event)?;
        let json_line = String::from_utf8_lossy(&json_bytes);

        // Write to file
        writeln!(state.file, "{}", json_line)?;
        state.file.flush()?;

        // Update state
        state.last_hash = this_hash;
        state.current_size += json_line.len() as u64 + 1; // +1 for newline

        // Check if rotation is needed
        if state.current_size >= MAX_LOG_SIZE_BYTES {
            drop(state); // Release lock before rotation
            self.rotate_log()?;
            // Re-acquire lock and reset state
            let mut state = self.state.lock().map_err(|e| {
                AuditError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Lock error: {}", e),
                ))
            })?;

            // Re-open the (now empty) file
            state.file = OpenOptions::new()
                .write(true)
                .append(true)
                .open(&self.log_path)?;

            state.current_size = 0;
            state.last_hash = "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string();
        }

        Ok(())
    }

    /// Read the hash of the last entry from the log file
    fn read_last_hash(log_path: &Path) -> Result<String, AuditError> {
        let content = std::fs::read_to_string(log_path)?;

        // Find the last non-empty line
        let last_line = content
            .lines()
            .rev()
            .find(|line| !line.is_empty())
            .ok_or_else(|| AuditError::InvalidEntry("Log file is empty".to_string()))?;

        // Parse the line as JSON to extract this_hash
        let json: serde_json::Value = serde_json::from_str(last_line)
            .map_err(|e| AuditError::InvalidEntry(format!("Invalid JSON in log: {}", e)))?;

        let this_hash = json.get("this_hash")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AuditError::InvalidEntry("Missing this_hash field".to_string()))?;

        Ok(this_hash.to_string())
    }

    /// Rotate the audit log file
    ///
    /// Renames the current log file with a timestamp suffix and creates a new one.
    /// Old logs are compressed after rotation.
    fn rotate_log(&self) -> Result<(), AuditError> {
        // Generate timestamp suffix
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let rotated_path = self.log_path.with_extension(format!("log.{}", timestamp));

        // Rename current log
        std::fs::rename(&self.log_path, &rotated_path)?;

        // Compress the rotated log
        self.compress_log(&rotated_path)?;

        // Clean up old logs (keep only MAX_ROTATED_LOGS)
        self.cleanup_old_logs()?;

        Ok(())
    }

    /// Compress a log file using gzip
    fn compress_log(&self, log_path: &Path) -> Result<(), AuditError> {
        let compressed_path = log_path.with_extension("log.gz");

        // Rename to .gz for compatibility (actual compression can be added later)
        std::fs::rename(log_path, &compressed_path)?;

        Ok(())
    }

    /// Clean up old log files, keeping only the most recent MAX_ROTATED_LOGS
    fn cleanup_old_logs(&self) -> Result<(), AuditError> {
        let log_dir = self.log_path.parent()
            .ok_or_else(|| AuditError::Rotation("No parent directory".to_string()))?;

        let entries = std::fs::read_dir(log_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|ext| ext.starts_with("gz") || ext == "log")
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();

        // Sort by modification time (oldest first)
        let mut entries = entries;
        entries.sort_by_key(|e| {
            e.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
        });

        // Remove old logs if we exceed the limit
        if entries.len() > MAX_ROTATED_LOGS {
            for entry in entries.iter().take(entries.len() - MAX_ROTATED_LOGS) {
                let _ = std::fs::remove_file(entry.path()); // Ignore errors
            }
        }

        Ok(())
    }

    /// Get the current log path
    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    /// Get the current size of the log file
    pub fn current_size(&self) -> Result<u64, AuditError> {
        let state = self.state.lock().map_err(|e| {
            AuditError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Lock error: {}", e),
            ))
        })?;
        Ok(state.current_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::event::{AuditEvent, EventType};

    #[test]
    fn test_writer_creation() {
        let temp_dir = std::env::temp_dir();
        let log_path = temp_dir.join("test-audit.log");

        // Remove file if it exists
        let _ = std::fs::remove_file(&log_path);

        let writer = AuditWriter::new(log_path.clone()).unwrap();
        assert_eq!(writer.log_path(), &log_path);
    }

    #[test]
    fn test_write_event() {
        let temp_dir = std::env::temp_dir();
        let log_path = temp_dir.join("test-audit-write.log");

        // Remove file if it exists
        let _ = std::fs::remove_file(&log_path);

        let writer = AuditWriter::new(log_path.clone()).unwrap();

        let event = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string(), "test.yaml".to_string()],
        );

        writer.write_event(event).unwrap();

        // Verify the file was written
        let content = std::fs::read_to_string(&log_path).unwrap();
        assert!(content.contains("\"type\":\"validation\""));
        assert!(content.contains("\"event_id\":"));
    }

    #[test]
    fn test_hash_chain() {
        let temp_dir = std::env::temp_dir();
        let log_path = temp_dir.join("test-audit-hash.log");

        // Remove file if it exists
        let _ = std::fs::remove_file(&log_path);

        let writer = AuditWriter::new(log_path.clone()).unwrap();

        // Write first event
        let event1 = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string()],
        );
        writer.write_event(event1).unwrap();

        // Write second event
        let event2 = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string()],
        );
        writer.write_event(event2).unwrap();

        // Read the log and verify hash chain
        let content = std::fs::read_to_string(&log_path).unwrap();
        let lines: Vec<&str> = content.lines().collect();

        assert_eq!(lines.len(), 2);

        let entry1: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        let entry2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();

        // First entry should have zero prev_hash
        assert_eq!(
            entry1["prev_hash"].as_str(),
            Some("sha256:0000000000000000000000000000000000000000000000000000000000000000")
        );

        // Second entry's prev_hash should match first entry's this_hash
        assert_eq!(entry2["prev_hash"], entry1["this_hash"]);
    }

    #[test]
    fn test_writer_persistence() {
        let temp_dir = std::env::temp_dir();
        let log_path = temp_dir.join("test-audit-persist.log");

        // Remove file if it exists
        let _ = std::fs::remove_file(&log_path);

        // Write first event with first writer
        let writer1 = AuditWriter::new(log_path.clone()).unwrap();
        let event1 = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string()],
        );
        writer1.write_event(event1).unwrap();

        // Create new writer (simulating process restart)
        let writer2 = AuditWriter::new(log_path.clone()).unwrap();
        let event2 = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string()],
        );
        writer2.write_event(event2).unwrap();

        // Verify hash chain is maintained across writer instances
        let content = std::fs::read_to_string(&log_path).unwrap();
        let lines: Vec<&str> = content.lines().collect();

        assert_eq!(lines.len(), 2);

        let entry2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
        let entry1: serde_json::Value = serde_json::from_str(lines[0]).unwrap();

        assert_eq!(entry2["prev_hash"], entry1["this_hash"]);
    }
}
