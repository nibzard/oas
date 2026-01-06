//! Report generation module

use crate::rules::{ValidationIssue, Severity};

#[cfg(test)]
use serde_json::Value as JsonValue;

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

/// Report format
#[derive(Debug, Clone, Copy)]
pub enum ReportFormat {
    Json,
    Text,
    Sarif,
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

    /// Add issues to the report and update summary
    pub fn add_issues(&mut self, mut issues: Vec<ValidationIssue>) {
        for issue in &issues {
            match issue.level {
                Severity::Error => self.summary.by_level.error += 1,
                Severity::Warn => self.summary.by_level.warn += 1,
                Severity::Info => self.summary.by_level.info += 1,
            }
        }
        self.summary.total += issues.len();
        self.issues.append(&mut issues);
    }

    /// Emit report as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Emit report as text
    pub fn to_text(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!("OpenAPI v{} Validation Report\n", self.oas_version));
        output.push_str(&format!("Version: {}\n\n", self.version));

        if self.issues.is_empty() {
            output.push_str("✓ No issues found\n");
        } else {
            output.push_str(&format!("Summary: {} issues\n", self.summary.total));
            output.push_str(&format!("  ERROR: {}\n", self.summary.by_level.error));
            output.push_str(&format!("  WARN:  {}\n", self.summary.by_level.warn));
            output.push_str(&format!("  INFO:  {}\n\n", self.summary.by_level.info));

            // Sort issues by level and rule ID
            let mut sorted_issues = self.issues.clone();
            sorted_issues.sort_by(|a, b| {
                match (&a.level, &b.level) {
                    (Severity::Error, Severity::Warn) | (Severity::Error, Severity::Info) => std::cmp::Ordering::Less,
                    (Severity::Warn, Severity::Info) => std::cmp::Ordering::Less,
                    (Severity::Warn, Severity::Error) | (Severity::Info, Severity::Error) | (Severity::Info, Severity::Warn) => std::cmp::Ordering::Greater,
                    _ => a.rule_id.cmp(&b.rule_id),
                }
            });

            for issue in &sorted_issues {
                output.push_str(&format!("{} [{}] {}\n", issue.level, issue.rule_id, issue.message));
                output.push_str(&format!("  → {}\n\n", issue.json_pointer));
            }
        }

        output
    }

    /// Emit report as SARIF
    pub fn to_sarif(&self) -> Result<String, serde_json::Error> {
        let sarif_report = serde_json::json!({
            "version": "2.1.0",
            "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
            "runs": [{
                "tool": {
                    "driver": {
                        "name": "oas-verify",
                        "version": self.version,
                        "informationUri": "https://github.com/oas-torture-suite/oas-verify"
                    }
                },
                "results": self.issues.iter().map(|issue| {
                    serde_json::json!({
                        "ruleId": issue.rule_id,
                        "level": match issue.level {
                            Severity::Error => "error",
                            Severity::Warn => "warning",
                            Severity::Info => "note",
                        },
                        "message": {
                            "text": issue.message
                        },
                        "locations": [{
                            "physicalLocation": {
                                "artifactLocation": {
                                    "uri": "openapi.yaml"
                                },
                                "region": {
                                    "snippet": {
                                        "text": format!("JSON Pointer: {}", issue.json_pointer)
                                    }
                                }
                            }
                        }]
                    })
                }).collect::<Vec<_>>()
            }]
        });

        serde_json::to_string_pretty(&sarif_report)
    }

    /// Emit report in the specified format
    pub fn emit(&self, format: ReportFormat) -> Result<String, Box<dyn std::error::Error>> {
        match format {
            ReportFormat::Json => Ok(self.to_json()?),
            ReportFormat::Text => Ok(self.to_text()),
            ReportFormat::Sarif => Ok(self.to_sarif()?),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_report_json_serialization() {
        let report = ValidationReport::new("3.1.0".to_string());
        let json = report.to_json().unwrap();

        // Verify it's valid JSON
        let parsed: JsonValue = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["version"], "1.0.0");
        assert_eq!(parsed["oas_version"], "3.1.0");
        assert_eq!(parsed["issues"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn test_report_with_issues() {
        let mut report = ValidationReport::new("3.1.0".to_string());

        let issues = vec![
            ValidationIssue::error("OAS31.STRUCT.MISSING_OPENAPI", "#/", "Missing openapi field"),
            ValidationIssue::new("OAS31.REF.INVALID_REF", Severity::Warn, "#/paths", "Invalid $ref"),
        ];

        report.add_issues(issues);

        assert_eq!(report.summary.total, 2);
        assert_eq!(report.summary.by_level.error, 1);
        assert_eq!(report.summary.by_level.warn, 1);
    }

    #[test]
    fn test_sarif_output() {
        let report = ValidationReport::new("3.1.0".to_string());
        let sarif = report.to_sarif().unwrap();

        let parsed: JsonValue = serde_json::from_str(&sarif).unwrap();
        assert_eq!(parsed["version"], "2.1.0");
        assert_eq!(parsed["runs"][0]["tool"]["driver"]["name"], "oas-verify");
    }
}
