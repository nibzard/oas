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
    #[serde(default)]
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

/// Write expectation to expect.json in a test case directory
pub fn write_expectation(test_case: &TestCase, expectation: &Expectation) -> Result<(), WriteError> {
    let expect_path = test_case.path.join("expect.json");

    let content = serde_json::to_string_pretty(expectation)
        .map_err(|e| WriteError::SerializeError(expect_path.clone(), e))?;

    fs::write(&expect_path, content)
        .map_err(|e| WriteError::WriteError(expect_path, e))?;

    Ok(())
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

/// Write JUnit XML report for CI consumption
pub fn write_junit_report(
    output_path: &Path,
    report: &SummaryReport,
) -> Result<(), WriteError> {
    let mut xml = String::new();

    // XML declaration
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");

    // Calculate totals
    let total = report.summary.total + report.summary.skipped;
    let failures = report.summary.fail;
    let tests = total;
    let time = "0.0"; // We don't track timing yet

    // Escape suite name
    let suite_name_escaped = xml_escape(&report.summary.suite_name);

    // Testsuites element
    xml.push_str(&format!(
        "<testsuites name=\"{}\" tests=\"{}\" failures=\"{}\" time=\"{}\">\n",
        suite_name_escaped, tests, failures, time
    ));

    // Testsuite element
    xml.push_str(&format!(
        "  <testsuite name=\"{}\" tests=\"{}\" failures=\"{}\" skipped=\"{}\" time=\"{}\">\n",
        suite_name_escaped,
        tests,
        failures,
        report.summary.skipped,
        time
    ));

    // Properties (suite metadata)
    xml.push_str("    <properties>\n");
    xml.push_str(&format!("      <property name=\"suite.version\" value=\"{}\"/>\n",
        xml_escape(&report.summary.suite_version)));
    if let Some(ref oas) = report.summary.filter_oas {
        xml.push_str(&format!("      <property name=\"filter.oas\" value=\"{}\"/>\n",
            xml_escape(oas)));
    }
    if let Some(ref cat) = report.summary.filter_category {
        xml.push_str(&format!("      <property name=\"filter.category\" value=\"{}\"/>\n",
            xml_escape(cat)));
    }
    if let Some(ref rule) = report.summary.filter_rule {
        xml.push_str(&format!("      <property name=\"filter.rule\" value=\"{}\"/>\n",
            xml_escape(rule)));
    }
    xml.push_str("    </properties>\n");

    // Test cases
    for result in &report.results {
        let test_name = xml_escape(&result.case_id);
        let classname = xml_escape(&result.path.display().to_string());

        xml.push_str(&format!("    <testcase name=\"{}\" classname=\"{}\"", test_name, classname));

        if result.skipped {
            xml.push_str(">\n");
            xml.push_str(&format!("      <skipped message=\"Test case skipped\"/>\n"));
            xml.push_str("    </testcase>\n");
        } else if !result.passed {
            xml.push_str(">\n");
            xml.push_str(&format!("      <failure message=\"Test failed: expected {}, observed {}\"/>\n",
                xml_escape(&result.outcome), if result.passed { "PASS" } else { "FAIL" }));
            xml.push_str("    </testcase>\n");
        } else {
            xml.push_str("/>\n");
        }
    }

    // Close tags
    xml.push_str("  </testsuite>\n");
    xml.push_str("</testsuites>\n");

    fs::write(output_path, xml)
        .map_err(|e| WriteError::WriteError(output_path.to_path_buf(), e))?;

    Ok(())
}

/// Escape special XML characters
fn xml_escape(s: &str) -> String {
    s.chars().flat_map(|c| match c {
        '&' => "&amp;".chars().collect::<Vec<_>>(),
        '<' => "&lt;".chars().collect::<Vec<_>>(),
        '>' => "&gt;".chars().collect::<Vec<_>>(),
        '"' => "&quot;".chars().collect::<Vec<_>>(),
        '\'' => "&apos;".chars().collect::<Vec<_>>(),
        _ => vec![c],
    }).collect()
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
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_deterministic_discovery_order() {
        // Create temp directories with unsorted names
        let temp_dir = tempfile::tempdir().unwrap();
        let root = temp_dir.path();

        // Create test case dirs in non-alphabetical order
        let dirs = ["zzz", "aaa", "middle"];
        for dir_name in &dirs {
            let case_dir = root.join(dir_name);
            fs::create_dir_all(&case_dir).unwrap();

            // Create minimal required files
            File::create(case_dir.join("openapi.yaml")).unwrap().write_all(b"openapi: 3.1.0\ninfo:\n  title: Test\n  version: 1.0.0\npaths: {}").unwrap();
            File::create(case_dir.join("expect.json")).unwrap().write_all(b"{\"outcome\": \"PASS\", \"errors\": []}").unwrap();
            File::create(case_dir.join("rationale.md")).unwrap().write_all(b"# Test").unwrap();
            File::create(case_dir.join("tags.json")).unwrap().write_all(b"{\"rules\": [], \"oas_version\": \"3.1\"}").unwrap();
        }

        // Discover test cases
        let cases = discover_test_cases(root).unwrap();

        // Verify they are sorted alphabetically
        assert_eq!(cases.len(), 3);
        assert_eq!(cases[0].id, "aaa");
        assert_eq!(cases[1].id, "middle");
        assert_eq!(cases[2].id, "zzz");
    }

    #[test]
    fn test_deterministic_json_output() {
        // Verify that serializing the same data twice produces identical JSON
        let report = SummaryReport {
            summary: Summary {
                suite_version: "0.1.0".to_string(),
                suite_name: "test-suite".to_string(),
                total: 2,
                pass: 1,
                fail: 1,
                skipped: 0,
                filter_oas: Some("3.1".to_string()),
                filter_category: None,
                filter_rule: None,
            },
            results: vec![
                TestResult {
                    case_id: "case-1".to_string(),
                    path: PathBuf::from("/test/case-1"),
                    outcome: "PASS".to_string(),
                    passed: true,
                    skipped: false,
                },
                TestResult {
                    case_id: "case-2".to_string(),
                    path: PathBuf::from("/test/case-2"),
                    outcome: "FAIL".to_string(),
                    passed: false,
                    skipped: false,
                },
            ],
        };

        // Serialize twice and verify byte-for-byte identical
        let json1 = serde_json::to_string_pretty(&report).unwrap();
        let json2 = serde_json::to_string_pretty(&report).unwrap();

        assert_eq!(json1, json2, "JSON serialization should be deterministic");

        // Verify the output is valid JSON
        let _parsed: SummaryReport = serde_json::from_str(&json1).unwrap();
    }

    #[test]
    fn test_junit_xml_output() {
        let report = SummaryReport {
            summary: Summary {
                suite_version: "0.1.0".to_string(),
                suite_name: "test-suite".to_string(),
                total: 3,
                pass: 2,
                fail: 1,
                skipped: 0,
                filter_oas: Some("3.1".to_string()),
                filter_category: None,
                filter_rule: None,
            },
            results: vec![
                TestResult {
                    case_id: "test-001".to_string(),
                    path: PathBuf::from("/cases/test-001"),
                    outcome: "PASS".to_string(),
                    passed: true,
                    skipped: false,
                },
                TestResult {
                    case_id: "test-002".to_string(),
                    path: PathBuf::from("/cases/test-002"),
                    outcome: "FAIL".to_string(),
                    passed: false,
                    skipped: false,
                },
            ],
        };

        // Write to temp file
        let temp_dir = tempfile::tempdir().unwrap();
        let junit_path = temp_dir.path().join("junit.xml");
        write_junit_report(&junit_path, &report).unwrap();

        // Read and verify
        let content = fs::read_to_string(&junit_path).unwrap();

        // Verify XML structure
        assert!(content.contains("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(content.contains("<testsuites"));
        assert!(content.contains("<testsuite"));
        assert!(content.contains("tests=\"3\""));
        assert!(content.contains("failures=\"1\""));
        assert!(content.contains("<testcase name=\"test-001\""));
        assert!(content.contains("<testcase name=\"test-002\""));
        assert!(content.contains("<failure message=\""));

        // Verify escaping works
        let report_with_special_chars = SummaryReport {
            summary: Summary {
                suite_version: "0.1.0".to_string(),
                suite_name: "test<>\"&suite".to_string(),
                total: 1,
                pass: 1,
                fail: 0,
                skipped: 0,
                filter_oas: None,
                filter_category: None,
                filter_rule: None,
            },
            results: vec![],
        };
        let junit_path2 = temp_dir.path().join("junit2.xml");
        write_junit_report(&junit_path2, &report_with_special_chars).unwrap();
        let content2 = fs::read_to_string(&junit_path2).unwrap();
        // Verify XML escaping - the suite name appears in testsuites and testsuite elements
        // Check that the suite name is properly escaped in the XML
        assert!(content2.contains("test&lt;&gt;&quot;&amp;suite"),
            "Expected escaped special chars, got: {}", content2);
    }

    #[test]
    fn test_is_test_case_dir() {
        // This would require test fixtures
    }

    #[test]
    fn test_golden_output_stable_ordering() {
        // Golden output test: verify that the same input produces byte-identical JSON
        // across multiple serialization runs
        let report = SummaryReport {
            summary: Summary {
                suite_version: "0.1.0".to_string(),
                suite_name: "oas-torture-suite".to_string(),
                total: 3,
                pass: 2,
                fail: 1,
                skipped: 0,
                filter_oas: Some("3.1".to_string()),
                filter_category: Some("structure".to_string()),
                filter_rule: None,
            },
            results: vec![
                TestResult {
                    case_id: "test-alpha".to_string(),
                    path: PathBuf::from("/cases/structure/test-alpha"),
                    outcome: "PASS".to_string(),
                    passed: true,
                    skipped: false,
                },
                TestResult {
                    case_id: "test-bravo".to_string(),
                    path: PathBuf::from("/cases/structure/test-bravo"),
                    outcome: "FAIL".to_string(),
                    passed: false,
                    skipped: false,
                },
                TestResult {
                    case_id: "test-charlie".to_string(),
                    path: PathBuf::from("/cases/structure/test-charlie"),
                    outcome: "PASS".to_string(),
                    passed: true,
                    skipped: false,
                },
            ],
        };

        // Serialize multiple times and verify byte-for-byte identical
        let json1 = serde_json::to_string_pretty(&report).unwrap();
        let json2 = serde_json::to_string_pretty(&report).unwrap();
        let json3 = serde_json::to_string_pretty(&report).unwrap();

        assert_eq!(json1, json2, "First and second serialization must match");
        assert_eq!(json2, json3, "Second and third serialization must match");
        assert_eq!(json1, json3, "First and third serialization must match");

        // Verify it's valid JSON and round-trips correctly
        let parsed: SummaryReport = serde_json::from_str(&json1).unwrap();
        assert_eq!(parsed.summary.suite_name, report.summary.suite_name);
        assert_eq!(parsed.results.len(), report.results.len());
        assert_eq!(parsed.results[0].case_id, "test-alpha");
        assert_eq!(parsed.results[1].case_id, "test-bravo");
        assert_eq!(parsed.results[2].case_id, "test-charlie");

        // Write to temp file and verify file content is stable across writes
        let temp_dir = tempfile::tempdir().unwrap();
        let path1 = temp_dir.path().join("output1.json");
        let path2 = temp_dir.path().join("output2.json");

        write_summary_report(&path1, &report).unwrap();
        write_summary_report(&path2, &report).unwrap();

        let content1 = fs::read_to_string(&path1).unwrap();
        let content2 = fs::read_to_string(&path2).unwrap();

        assert_eq!(content1, content2, "File writes must be byte-identical");
    }

    #[test]
    fn test_write_expectation_uppercase_outcome() {
        // Test that write_expectation writes uppercase PASS/FAIL outcomes
        let temp_dir = tempfile::tempdir().unwrap();
        let case_dir = temp_dir.path().join("test-case");
        fs::create_dir_all(&case_dir).unwrap();

        let test_case = TestCase {
            path: case_dir.clone(),
            id: "test-case".to_string(),
        };

        // Test PASS outcome
        let pass_expectation = Expectation {
            outcome: "PASS".to_string(),
            errors: vec![],
        };
        write_expectation(&test_case, &pass_expectation).unwrap();

        let content = fs::read_to_string(case_dir.join("expect.json")).unwrap();
        assert!(content.contains("\"outcome\": \"PASS\""), "PASS outcome should be uppercase");
        assert!(content.contains("\"errors\": []"), "PASS should have empty errors array");

        // Test FAIL outcome with errors
        let fail_expectation = Expectation {
            outcome: "FAIL".to_string(),
            errors: vec![
                ExpectedError {
                    rule_id: "OAS31.STRUCT.MISSING_INFO".to_string(),
                    level: "ERROR".to_string(),
                    json_pointer: "#/info".to_string(),
                    message_contains: Some("required field missing".to_string()),
                }
            ],
        };
        write_expectation(&test_case, &fail_expectation).unwrap();

        let content = fs::read_to_string(case_dir.join("expect.json")).unwrap();
        assert!(content.contains("\"outcome\": \"FAIL\""), "FAIL outcome should be uppercase");

        // Verify round-trip: read back the expectation
        let read_expectation = load_expectation(&test_case).unwrap();
        assert_eq!(read_expectation.outcome, "FAIL");
        assert_eq!(read_expectation.errors.len(), 1);
        assert_eq!(read_expectation.errors[0].rule_id, "OAS31.STRUCT.MISSING_INFO");
    }

    #[test]
    fn test_expectation_serialization_matches_schema() {
        // Verify that Expectation serializes to valid JSON matching expect.schema.json
        let expectation = Expectation {
            outcome: "FAIL".to_string(),
            errors: vec![
                ExpectedError {
                    rule_id: "OAS31.STRUCT.MISSING_INFO".to_string(),
                    level: "ERROR".to_string(),
                    json_pointer: "#/info".to_string(),
                    message_contains: Some("missing".to_string()),
                }
            ],
        };

        // Serialize to JSON
        let json = serde_json::to_string_pretty(&expectation).unwrap();

        // Verify it's valid JSON and round-trips correctly
        let parsed: Expectation = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.outcome, "FAIL");
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0].rule_id, "OAS31.STRUCT.MISSING_INFO");
        assert_eq!(parsed.errors[0].level, "ERROR");

        // Verify uppercase values
        assert!(json.contains("\"outcome\": \"FAIL\""));
        assert!(json.contains("\"level\": \"ERROR\""));
    }
}
