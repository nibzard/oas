//! Torture Suite Harness Library
//!
//! Discovers test cases and runs validators against them.

use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};

pub mod adapters;

/// A test case directory containing openapi.yaml, expect.json, rationale.md, tags.json
#[derive(Debug, Clone)]
pub struct TestCase {
    pub path: PathBuf,
    pub id: String,
}

/// Test case expectation from expect.json
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Expectation {
    pub outcome: String,
    pub errors: Vec<ExpectedError>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExpectedError {
    pub rule_id: String,
    pub level: String,
    pub json_pointer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_contains: Option<String>,
}

/// Discover all test cases under a directory
pub fn discover_test_cases(root: &Path) -> Result<Vec<TestCase>, DiscoveryError> {
    let mut cases = Vec::new();

    fn visit_dir(dir: &Path, cases: &mut Vec<TestCase>) -> Result<(), DiscoveryError> {
        let entries = fs::read_dir(dir)
            .map_err(|e| DiscoveryError::IoError(dir.to_path_buf(), e))?;

        for entry in entries {
            let entry = entry.map_err(|e| DiscoveryError::IoError(dir.to_path_buf(), e))?;
            let path = entry.path();

            if path.is_dir() {
                // Check if this is a test case directory
                if is_test_case_dir(&path) {
                    let id = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                        .to_string();

                    cases.push(TestCase {
                        path: path.clone(),
                        id,
                    });
                } else {
                    // Recurse into subdirectories
                    visit_dir(&path, cases)?;
                }
            }
        }

        Ok(())
    }

    visit_dir(root, &mut cases)?;

    // Sort for determinism
    cases.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(cases)
}

/// Check if a directory contains all required test case files
fn is_test_case_dir(path: &Path) -> bool {
    let required = ["openapi.yaml", "openapi.json", "expect.json", "rationale.md", "tags.json"];

    // Must have at least one of openapi.yaml or openapi.json
    let has_openapi = path.join("openapi.yaml").exists()
        || path.join("openapi.json").exists();

    if !has_openapi {
        return false;
    }

    // Must have all other required files
    for file in &required[2..] {
        if !path.join(file).exists() {
            return false;
        }
    }

    true
}

/// Load expect.json from a test case directory
pub fn load_expectation(test_case: &TestCase) -> Result<Expectation, LoadError> {
    let expect_path = test_case.path.join("expect.json");

    let content = fs::read_to_string(&expect_path)
        .map_err(|e| LoadError::ReadError(expect_path.clone(), e))?;

    let expect: Expectation = serde_json::from_str(&content)
        .map_err(|e| LoadError::ParseError(expect_path.clone(), e))?;

    Ok(expect)
}

/// Load tags.json from a test case directory
pub fn load_tags(test_case: &TestCase) -> Result<Tags, LoadError> {
    let tags_path = test_case.path.join("tags.json");

    let content = fs::read_to_string(&tags_path)
        .map_err(|e| LoadError::ReadError(tags_path.clone(), e))?;

    let tags: Tags = serde_json::from_str(&content)
        .map_err(|e| LoadError::ParseError(tags_path.clone(), e))?;

    Ok(tags)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tags {
    pub rules: Vec<String>,
    pub oas_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Errors during test case discovery
#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    #[error("IO error accessing {0:?}: {1}")]
    IoError(PathBuf, #[source] std::io::Error),
}

/// Errors during file loading
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("Read error from {0:?}: {1}")]
    ReadError(PathBuf, #[source] std::io::Error),

    #[error("Parse error in {0:?}: {1}")]
    ParseError(PathBuf, #[source] serde_json::Error),
}

/// Test result for a single test case
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub case_id: String,
    pub path: PathBuf,
    pub outcome: String,
    pub passed: bool,
    pub skipped: bool,
}

/// Summary statistics for a test run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub suite_version: String,
    pub suite_name: String,
    pub total: usize,
    pub pass: usize,
    pub fail: usize,
    pub skipped: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_oas: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_rule: Option<String>,
}

/// Full summary report for a test run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryReport {
    pub summary: Summary,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<TestResult>,
}

/// Failure details for a single test case
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestFailure {
    pub case_id: String,
    pub path: PathBuf,
    pub expected_outcome: String,
    pub observed_outcome: String,
    pub mismatch_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_errors: Option<Vec<ExpectedError>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_errors: Option<Vec<ObservedError>>,
}

/// Observed error from validator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservedError {
    pub rule_id: String,
    pub level: String,
    pub json_pointer: String,
    pub message: String,
}

/// Failures report for all failing test cases
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailuresReport {
    pub suite_version: String,
    pub suite_name: String,
    pub validator_name: String,
    pub total_failures: usize,
    pub failures: Vec<TestFailure>,
}

/// Write failures.json report
pub fn write_failures_report(
    output_path: &Path,
    report: &FailuresReport,
) -> Result<(), WriteError> {
    let content = serde_json::to_string_pretty(report)
        .map_err(|e| WriteError::SerializeError(output_path.to_path_buf(), e))?;

    fs::write(output_path, content)
        .map_err(|e| WriteError::WriteError(output_path.to_path_buf(), e))?;

    Ok(())
}

/// Write summary.json report
pub fn write_summary_report(
    output_path: &Path,
    report: &SummaryReport,
) -> Result<(), WriteError> {
    let content = serde_json::to_string_pretty(report)
        .map_err(|e| WriteError::SerializeError(output_path.to_path_buf(), e))?;

    fs::write(output_path, content)
        .map_err(|e| WriteError::WriteError(output_path.to_path_buf(), e))?;

    Ok(())
}

/// Errors during report writing
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("Serialize error for {0:?}: {1}")]
    SerializeError(PathBuf, #[source] serde_json::Error),

    #[error("Write error to {0:?}: {1}")]
    WriteError(PathBuf, #[source] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_test_case_dir() {
        // This would require test fixtures
    }
}
