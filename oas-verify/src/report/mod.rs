//! Report generation module

use crate::rules::ValidationIssue;

/// Validation report
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValidationReport {
    pub version: String,
    pub oas_version: String,
    pub issues: Vec<ValidationIssue>,
    pub summary: Summary,
}

/// Summary statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct Summary {
    pub total: usize,
    pub by_level: LevelCounts,
}

/// Counts by severity level
#[derive(Debug, Clone, serde::Serialize)]
pub struct LevelCounts {
    #[serde(rename = "ERROR")]
    pub error: usize,
    #[serde(rename = "WARN")]
    pub warn: usize,
    #[serde(rename = "INFO")]
    pub info: usize,
}

impl ValidationReport {
    pub fn new(oas_version: String) -> Self {
        Self {
            version: "1.0.0".to_string(),
            oas_version,
            issues: Vec::new(),
            summary: Summary {
                total: 0,
                by_level: LevelCounts {
                    error: 0,
                    warn: 0,
                    info: 0,
                },
            },
        }
    }
}
