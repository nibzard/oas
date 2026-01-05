//! Determinism integration tests
//!
//! These tests verify that running the suite multiple times produces
//! byte-identical output files (summary.json and failures.json).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::env;

fn get_harness_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn harness_binary() -> PathBuf {
    let harness_dir = get_harness_dir();
    let debug_path = harness_dir.join("target/debug/harness");
    let release_path = harness_dir.join("target/release/harness");

    if debug_path.exists() {
        debug_path
    } else {
        release_path
    }
}

fn oas_verify_binary() -> PathBuf {
    let harness_dir = get_harness_dir();
    // harness is at /home/niko/oas/oas-torture-suite/harness
    // oas-verify is at /home/niko/oas/oas-verify
    // So we need parent twice to get to /home/niko/oas/
    let oas_root = harness_dir.parent().unwrap().parent().unwrap();
    let oas_verify_dir = oas_root.join("oas-verify");
    let debug_path = oas_verify_dir.join("target/debug/oas-verify");
    let release_path = oas_verify_dir.join("target/release/oas-verify");

    if debug_path.exists() {
        debug_path
    } else {
        release_path
    }
}

#[test]
fn test_suite_run_determinism_summary_json() {
    let harness = harness_binary();
    let oas_verify = oas_verify_binary();

    if !harness.exists() {
        eprintln!("Skipping test: harness binary not found at {:?}", harness);
        return;
    }

    if !oas_verify.exists() {
        eprintln!("Skipping test: oas-verify binary not found at {:?}", oas_verify);
        return;
    }

    let temp_dir = tempfile::tempdir().unwrap();
    let report_dir1 = temp_dir.path().join("run1");
    let report_dir2 = temp_dir.path().join("run2");

    // cases is at /home/niko/oas/oas-torture-suite/cases
    // harness_dir is /home/niko/oas/oas-torture-suite/harness
    let cases_dir = get_harness_dir().parent().unwrap().join("cases");

    // Run 1
    let status1 = Command::new(&harness)
        .arg("run")
        .arg("--root")
        .arg(&cases_dir)
        .arg("--output")
        .arg(report_dir1.join("summary.json"))
        .arg("--failures")
        .arg(report_dir1.join("failures.json"))
        .arg("--junit")
        .arg(report_dir1.join("junit.xml"))
        .arg("--validator")
        .arg(&oas_verify)
        .output()
        .unwrap();

    // Run 2
    let status2 = Command::new(&harness)
        .arg("run")
        .arg("--root")
        .arg(&cases_dir)
        .arg("--output")
        .arg(report_dir2.join("summary.json"))
        .arg("--failures")
        .arg(report_dir2.join("failures.json"))
        .arg("--junit")
        .arg(report_dir2.join("junit.xml"))
        .arg("--validator")
        .arg(&oas_verify)
        .output()
        .unwrap();

    // Debug: print output if run failed
    if !status1.status.success() {
        eprintln!("Run 1 stdout: {}", String::from_utf8_lossy(&status1.stdout));
        eprintln!("Run 1 stderr: {}", String::from_utf8_lossy(&status1.stderr));
    }
    if !status2.status.success() {
        eprintln!("Run 2 stdout: {}", String::from_utf8_lossy(&status2.stdout));
        eprintln!("Run 2 stderr: {}", String::from_utf8_lossy(&status2.stderr));
    }

    // Both runs should have same exit status
    assert_eq!(status1.status.code(), status2.status.code(),
        "Exit codes should match: run1={:?}, run2={:?}",
        status1.status, status2.status);

    // Compare summary.json byte-for-byte
    let summary1 = std::fs::read_to_string(report_dir1.join("summary.json")).unwrap();
    let summary2 = std::fs::read_to_string(report_dir2.join("summary.json")).unwrap();

    assert_eq!(summary1, summary2,
        "summary.json should be byte-identical across runs\n\nRun 1:\n{}\n\nRun 2:\n{}",
        summary1, summary2);

    // Compare failures.json byte-for-byte (if they exist)
    let failures1_path = report_dir1.join("failures.json");
    let failures2_path = report_dir2.join("failures.json");

    let failures1_exists = failures1_path.exists();
    let failures2_exists = failures2_path.exists();

    assert_eq!(failures1_exists, failures2_exists,
        "failures.json existence should match: run1={}, run2={}",
        failures1_exists, failures2_exists);

    if failures1_exists && failures2_exists {
        let failures1 = std::fs::read_to_string(&failures1_path).unwrap();
        let failures2 = std::fs::read_to_string(&failures2_path).unwrap();

        assert_eq!(failures1, failures2,
            "failures.json should be byte-identical across runs\n\nRun 1:\n{}\n\nRun 2:\n{}",
            failures1, failures2);
    }

    // Verify summary.json is valid and parseable
    let _: serde_json::Value = serde_json::from_str(&summary1)
        .expect("summary.json should be valid JSON");

    if failures1_exists {
        let failures1 = std::fs::read_to_string(&failures1_path).unwrap();
        let _: serde_json::Value = serde_json::from_str(&failures1)
            .expect("failures.json should be valid JSON");
    }
}

#[test]
fn test_suite_run_determinism_with_filter() {
    let harness = harness_binary();
    let oas_verify = oas_verify_binary();

    if !harness.exists() {
        eprintln!("Skipping test: harness binary not found at {:?}", harness);
        return;
    }

    if !oas_verify.exists() {
        eprintln!("Skipping test: oas-verify binary not found at {:?}", oas_verify);
        return;
    }

    let temp_dir = tempfile::tempdir().unwrap();
    let report_dir1 = temp_dir.path().join("run1");
    let report_dir2 = temp_dir.path().join("run2");

    // cases is at /home/niko/oas/oas-torture-suite/cases
    // harness_dir is /home/niko/oas/oas-torture-suite/harness
    let cases_dir = get_harness_dir().parent().unwrap().join("cases");

    // Run 1 with filter
    let status1 = Command::new(&harness)
        .arg("run")
        .arg("--root")
        .arg(&cases_dir)
        .arg("--oas")
        .arg("3.1")
        .arg("--output")
        .arg(report_dir1.join("summary.json"))
        .arg("--failures")
        .arg(report_dir1.join("failures.json"))
        .arg("--junit")
        .arg(report_dir1.join("junit.xml"))
        .arg("--validator")
        .arg(&oas_verify)
        .output()
        .unwrap();

    // Run 2 with same filter
    let status2 = Command::new(&harness)
        .arg("run")
        .arg("--root")
        .arg(&cases_dir)
        .arg("--oas")
        .arg("3.1")
        .arg("--output")
        .arg(report_dir2.join("summary.json"))
        .arg("--failures")
        .arg(report_dir2.join("failures.json"))
        .arg("--junit")
        .arg(report_dir2.join("junit.xml"))
        .arg("--validator")
        .arg(&oas_verify)
        .output()
        .unwrap();

    // Both runs should have same exit status
    assert_eq!(status1.status.code(), status2.status.code(),
        "Exit codes should match with filter: run1={:?}, run2={:?}",
        status1.status, status2.status);

    // Compare summary.json byte-for-byte
    let summary1 = std::fs::read_to_string(report_dir1.join("summary.json")).unwrap();
    let summary2 = std::fs::read_to_string(report_dir2.join("summary.json")).unwrap();

    assert_eq!(summary1, summary2,
        "summary.json with filter should be byte-identical across runs\n\nRun 1:\n{}\n\nRun 2:\n{}",
        summary1, summary2);

    // Verify filter metadata is present
    let summary: serde_json::Value = serde_json::from_str(&summary1).unwrap();
    let filter_oas = summary["summary"]["filter_oas"].as_str();
    assert_eq!(filter_oas, Some("3.1"), "filter_oas should be present in summary");
}

#[test]
fn test_json_serialization_stability() {
    // Test that the same data serializes to the same JSON multiple times
    use oas_torture_harness::{Summary, SummaryReport, TestResult};
    use std::path::PathBuf;

    let report = SummaryReport {
        summary: Summary {
            suite_version: "0.1.0".to_string(),
            suite_name: "oas-torture-suite".to_string(),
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
                case_id: "test-case-1".to_string(),
                path: PathBuf::from("/cases/test-case-1"),
                outcome: "PASS".to_string(),
                passed: true,
                skipped: false,
            },
            TestResult {
                case_id: "test-case-2".to_string(),
                path: PathBuf::from("/cases/test-case-2"),
                outcome: "FAIL".to_string(),
                passed: false,
                skipped: false,
            },
        ],
    };

    // Serialize 5 times and verify all are byte-identical
    let json1 = serde_json::to_string_pretty(&report).unwrap();
    let json2 = serde_json::to_string_pretty(&report).unwrap();
    let json3 = serde_json::to_string_pretty(&report).unwrap();
    let json4 = serde_json::to_string_pretty(&report).unwrap();
    let json5 = serde_json::to_string_pretty(&report).unwrap();

    assert_eq!(json1, json2, "Serialization 1 and 2 must match");
    assert_eq!(json2, json3, "Serialization 2 and 3 must match");
    assert_eq!(json3, json4, "Serialization 3 and 4 must match");
    assert_eq!(json4, json5, "Serialization 4 and 5 must match");

    // Verify it's valid JSON
    let _: serde_json::Value = serde_json::from_str(&json1)
        .expect("Serialized JSON should be valid");
}
