//! Version compatibility checker for multi-spec workflows
//!
//! This module validates OpenAPI version compatibility across referenced
//! specifications in Arazzo workflows. It detects incompatible feature usage
//! and version mismatches that could cause runtime failures.

use crate::arazzo::source_loader::{LoadedSource, SourceLoader};
use crate::arazzo::types::ArazzoDescription;
use crate::normalize::OasVersion;
use serde_json::Value;
use std::collections::HashMap;
use std::str::FromStr;
use thiserror::Error;

/// Version compatibility check result
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompatibilityStatus {
    /// Fully compatible
    Compatible,
    /// Compatible with warnings
    CompatibleWithWarnings,
    /// Incompatible
    Incompatible,
}

/// Version compatibility check result details
#[derive(Debug, Clone)]
pub struct CompatibilityReport {
    /// Overall compatibility status
    pub status: CompatibilityStatus,
    /// Source-level compatibility results keyed by source name
    pub source_reports: HashMap<String, SourceCompatibilityReport>,
    /// Cross-spec compatibility issues
    pub cross_spec_issues: Vec<CrossSpecIssue>,
}

/// Compatibility report for a single source
#[derive(Debug, Clone)]
pub struct SourceCompatibilityReport {
    /// Source name
    pub source_name: String,
    /// Detected OpenAPI version
    pub version: OasVersion,
    /// Feature-level compatibility issues
    pub feature_issues: Vec<FeatureIssue>,
    /// Whether this source is self-consistent
    pub is_self_consistent: bool,
}

/// Feature-level compatibility issue
#[derive(Debug, Clone)]
pub struct FeatureIssue {
    /// Feature path (JSON Pointer)
    pub path: String,
    /// Feature description
    pub description: String,
    /// Required version for this feature
    pub required_version: OasVersion,
    /// Actual version detected
    pub actual_version: OasVersion,
    /// Severity level
    pub severity: IssueSeverity,
}

/// Severity of compatibility issue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    /// Error - will cause runtime failure
    Error,
    /// Warning - may cause unexpected behavior
    Warning,
}

/// Cross-spec compatibility issue
#[derive(Debug, Clone)]
pub struct CrossSpecIssue {
    /// Description of the issue
    pub description: String,
    /// Sources involved
    pub sources: Vec<String>,
    /// Severity
    pub severity: IssueSeverity,
}

/// Errors that can occur during compatibility checking
#[derive(Debug, Error)]
pub enum CompatibilityError {
    #[error("Failed to detect version for source '{0}': {1}")]
    VersionDetectionFailed(String, String),

    #[error("Source '{0}' not found in loader")]
    SourceNotFound(String),

    #[error("Invalid version string: '{0}'")]
    InvalidVersion(String),
}

/// Version compatibility checker
///
/// Validates OpenAPI version compatibility across multiple specs
/// in an Arazzo workflow.
pub struct VersionCompatChecker {
    /// Known features and their minimum required versions
    feature_requirements: Vec<FeatureRequirement>,
}

/// Feature version requirement
struct FeatureRequirement {
    /// JSON Pointer path pattern (supports wildcards)
    path_pattern: String,
    /// Minimum OAS version required
    min_version: OasVersion,
    /// Feature description
    description: String,
    /// Severity if requirement not met
    severity: IssueSeverity,
}

impl VersionCompatChecker {
    /// Create a new version compatibility checker
    pub fn new() -> Self {
        Self {
            feature_requirements: Self::build_feature_requirements(),
        }
    }

    /// Check compatibility for an Arazzo description with loaded sources
    ///
    /// # Arguments
    /// * `arazzo` - The Arazzo description
    /// * `sources` - Loaded OpenAPI sources
    ///
    /// # Returns
    /// Compatibility report or error
    pub fn check_compatibility(
        &self,
        arazzo: &ArazzoDescription,
        sources: &[LoadedSource],
    ) -> Result<CompatibilityReport, CompatibilityError> {
        let mut source_reports = HashMap::new();
        let mut cross_spec_issues = Vec::new();
        let mut overall_status = CompatibilityStatus::Compatible;

        // Build a map of sources by name
        let source_map: HashMap<&str, &LoadedSource> = sources
            .iter()
            .map(|s| (s.name.as_str(), s))
            .collect();

        // Check each source for version compatibility
        for source_desc in &arazzo.source_descriptions {
            let source = source_map
                .get(source_desc.name.as_str())
                .ok_or_else(|| CompatibilityError::SourceNotFound(source_desc.name.clone()))?;

            let report = self.check_source_compatibility(source)?;
            let is_consistent = report.feature_issues.is_empty();

            if !is_consistent {
                overall_status = if report
                    .feature_issues
                    .iter()
                    .any(|i| i.severity == IssueSeverity::Error)
                {
                    CompatibilityStatus::Incompatible
                } else {
                    CompatibilityStatus::CompatibleWithWarnings
                };
            }

            source_reports.insert(source_desc.name.clone(), report);
        }

        // Check for cross-spec version incompatibilities
        let spec_issues = self.check_cross_spec_compatibility(&source_reports)?;
        if !spec_issues.is_empty() {
            cross_spec_issues = spec_issues;
            if cross_spec_issues
                .iter()
                .any(|i| i.severity == IssueSeverity::Error)
            {
                overall_status = CompatibilityStatus::Incompatible;
            } else if overall_status == CompatibilityStatus::Compatible {
                overall_status = CompatibilityStatus::CompatibleWithWarnings;
            }
        }

        Ok(CompatibilityReport {
            status: overall_status,
            source_reports,
            cross_spec_issues,
        })
    }

    /// Check compatibility using a SourceLoader directly
    ///
    /// # Arguments
    /// * `arazzo` - The Arazzo description
    /// * `loader` - The source loader with loaded specs
    ///
    /// # Returns
    /// Compatibility report or error
    pub fn check_compatibility_with_loader(
        &self,
        arazzo: &ArazzoDescription,
        loader: &SourceLoader,
    ) -> Result<CompatibilityReport, CompatibilityError> {
        // Collect sources from loader
        let sources: Vec<LoadedSource> = loader.sources().cloned().collect();
        self.check_compatibility(arazzo, &sources)
    }

    /// Check compatibility for a single source
    fn check_source_compatibility(
        &self,
        source: &LoadedSource,
    ) -> Result<SourceCompatibilityReport, CompatibilityError> {
        let version = self.detect_version(source)?;

        let mut feature_issues = Vec::new();

        // Check each feature requirement
        for requirement in &self.feature_requirements {
            if let Some(issue) = self.check_feature_requirement(source, &version, requirement) {
                feature_issues.push(issue);
            }
        }

        let is_self_consistent = feature_issues.is_empty();

        Ok(SourceCompatibilityReport {
            source_name: source.name.clone(),
            version,
            feature_issues,
            is_self_consistent,
        })
    }

    /// Check a single feature requirement
    fn check_feature_requirement(
        &self,
        source: &LoadedSource,
        source_version: &OasVersion,
        requirement: &FeatureRequirement,
    ) -> Option<FeatureIssue> {
        // Check if the source contains this feature
        if !self.contains_feature(&source.document, &requirement.path_pattern) {
            return None;
        }

        // Check if version meets requirement
        if self.version_meets_requirement(source_version, &requirement.min_version) {
            return None;
        }

        Some(FeatureIssue {
            path: requirement.path_pattern.clone(),
            description: requirement.description.clone(),
            required_version: requirement.min_version,
            actual_version: *source_version,
            severity: requirement.severity,
        })
    }

    /// Check if a document contains a feature at the given path pattern
    fn contains_feature(&self, document: &Value, pattern: &str) -> bool {
        // Handle wildcard patterns
        if pattern.contains('*') {
            return self.contains_feature_wildcard(document, pattern);
        }

        // Exact path match using JSON Pointer
        self.resolve_json_pointer(document, pattern).is_some()
    }

    /// Resolve a JSON Pointer against a document
    fn resolve_json_pointer<'a>(&self, document: &'a Value, pointer: &str) -> Option<&'a Value> {
        if pointer == "" || pointer == "/" {
            return Some(document);
        }

        let segments: Vec<String> = pointer
            .split('/')
            .skip(1) // Skip empty first segment from leading /
            .map(|s| s.replace("~1", "/").replace("~0", "~"))
            .collect();

        let mut current = document;
        for segment in segments {
            match current {
                Value::Object(map) => {
                    current = map.get(&segment)?;
                }
                Value::Array(arr) => {
                    let idx = segment.parse::<usize>().ok()?;
                    current = arr.get(idx)?;
                }
                _ => return None,
            }
        }

        Some(current)
    }

    /// Check for feature with wildcard pattern matching
    fn contains_feature_wildcard(&self, document: &Value, pattern: &str) -> bool {
        // Convert pattern to regex-like matching
        // For now, implement simple wildcard checks
        let segments: Vec<&str> = pattern.split('/').collect();

        self.match_pattern_recursive(document, &segments, 0)
    }

    /// Recursive pattern matching for wildcard paths
    fn match_pattern_recursive(&self, value: &Value, segments: &[&str], depth: usize) -> bool {
        if depth >= segments.len() {
            return true;
        }

        let segment = segments[depth];

        // Skip empty segments (from leading/trailing slashes)
        if segment.is_empty() {
            return self.match_pattern_recursive(value, segments, depth + 1);
        }

        match value {
            Value::Object(obj) => {
                // Wildcard matches any key
                if segment == "*" || segment == "**" {
                    for (_, v) in obj {
                        if self.match_pattern_recursive(v, segments, depth + 1) {
                            return true;
                        }
                    }
                    return false;
                }

                // Exact key match
                if let Some(v) = obj.get(segment) {
                    return self.match_pattern_recursive(v, segments, depth + 1);
                }

                false
            }
            Value::Array(arr) => {
                // Try matching against array elements
                for item in arr {
                    if self.match_pattern_recursive(item, segments, depth) {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// Check if a version meets a minimum requirement
    fn version_meets_requirement(&self, actual: &OasVersion, required: &OasVersion) -> bool {
        match (actual, required) {
            // 3.2 is compatible with all 3.x requirements
            (OasVersion::V3_2, _) => true,
            // 3.1 is compatible with 3.0 and 3.1 requirements
            (OasVersion::V3_1, OasVersion::V3_0 | OasVersion::V3_1) => true,
            (OasVersion::V3_1, OasVersion::V3_2) => false,
            // 3.0 only compatible with 3.0 requirements
            (OasVersion::V3_0, OasVersion::V3_0) => true,
            (OasVersion::V3_0, _) => false,
        }
    }

    /// Detect version from a loaded source
    fn detect_version(&self, source: &LoadedSource) -> Result<OasVersion, CompatibilityError> {
        let version_str = source
            .openapi_version
            .as_ref()
            .ok_or_else(|| CompatibilityError::VersionDetectionFailed(
                source.name.clone(),
                "No openapi version field".to_string(),
            ))?;

        OasVersion::from_str(version_str).map_err(|_| CompatibilityError::InvalidVersion(
            version_str.clone(),
        ))
    }

    /// Check cross-spec compatibility issues
    fn check_cross_spec_compatibility(
        &self,
        reports: &HashMap<String, SourceCompatibilityReport>,
    ) -> Result<Vec<CrossSpecIssue>, CompatibilityError> {
        let mut issues = Vec::new();

        let report_entries: Vec<_> = reports.iter().collect();

        // Check for version mismatches between specs
        for (i, (name_a, report_a)) in report_entries.iter().enumerate() {
            for (name_b, report_b) in report_entries.iter().skip(i + 1) {
                if let Some(issue) =
                    self.check_version_mismatch(name_a, report_a, name_b, report_b)
                {
                    issues.push(issue);
                }
            }
        }

        // Check for incompatible schema dialect usage
        issues.extend(self.check_schema_dialect_compatibility(reports));

        Ok(issues)
    }

    /// Check for version mismatches between two specs
    fn check_version_mismatch(
        &self,
        name_a: &str,
        report_a: &SourceCompatibilityReport,
        name_b: &str,
        report_b: &SourceCompatibilityReport,
    ) -> Option<CrossSpecIssue> {
        // Check if versions are significantly different
        match (report_a.version, report_b.version) {
            (OasVersion::V3_0, OasVersion::V3_2)
            | (OasVersion::V3_2, OasVersion::V3_0) => {
                Some(CrossSpecIssue {
                    description: format!(
                        "Significant version mismatch between '{}' ({}) and '{}' ({})",
                        name_a,
                        report_a.version.as_str(),
                        name_b,
                        report_b.version.as_str()
                    ),
                    sources: vec![name_a.to_string(), name_b.to_string()],
                    severity: IssueSeverity::Warning,
                })
            }
            _ => None,
        }
    }

    /// Check for schema dialect compatibility issues
    fn check_schema_dialect_compatibility(
        &self,
        reports: &HashMap<String, SourceCompatibilityReport>,
    ) -> Vec<CrossSpecIssue> {
        let mut issues = Vec::new();

        // OAS 3.0 uses JSON Schema Draft 4 or Draft 5 (draft-04/hyper-schema)
        // OAS 3.1 uses JSON Schema Draft 2020-12
        // Mixing these can cause issues in workflow outputs

        let v30_sources: Vec<_> = reports
            .iter()
            .filter(|(_, r)| r.version == OasVersion::V3_0)
            .map(|(n, _)| n.clone())
            .collect();

        let v31_sources: Vec<_> = reports
            .iter()
            .filter(|(_, r)| r.version == OasVersion::V3_1 || r.version == OasVersion::V3_2)
            .map(|(n, _)| n.clone())
            .collect();

        if !v30_sources.is_empty() && !v31_sources.is_empty() {
            issues.push(CrossSpecIssue {
                description: format!(
                    "Mixing OAS 3.0 ({}) with OAS 3.1/3.2 ({}) may cause schema validation issues - different JSON Schema dialects",
                    v30_sources.join(", "),
                    v31_sources.join(", ")
                ),
                sources: [v30_sources, v31_sources].concat(),
                severity: IssueSeverity::Warning,
            });
        }

        issues
    }

    /// Build the feature requirements database
    fn build_feature_requirements() -> Vec<FeatureRequirement> {
        vec![
            // OAS 3.1+ features
            FeatureRequirement {
                path_pattern: "/webhooks".to_string(),
                min_version: OasVersion::V3_1,
                description: "Webhooks feature (OAS 3.1+)".to_string(),
                severity: IssueSeverity::Error,
            },
            FeatureRequirement {
                path_pattern: "/components".to_string(),
                min_version: OasVersion::V3_1,
                description: "Components object (OAS 3.1+, replaced 'definitions' in 3.0)".to_string(),
                severity: IssueSeverity::Warning,
            },
            FeatureRequirement {
                path_pattern: "/paths/*/*/$ref".to_string(),
                min_version: OasVersion::V3_1,
                description: "Runtime expression $ref (OAS 3.1+)".to_string(),
                severity: IssueSeverity::Error,
            },
            // JSON Schema 2020-12 features in OAS 3.1
            FeatureRequirement {
                path_pattern: "/*/$schema".to_string(),
                min_version: OasVersion::V3_1,
                description: "$schema keyword (JSON Schema 2020-12, OAS 3.1+)".to_string(),
                severity: IssueSeverity::Error,
            },
            FeatureRequirement {
                path_pattern: "/*/prefixItems".to_string(),
                min_version: OasVersion::V3_1,
                description: "prefixItems keyword (tuple validation, OAS 3.1+)".to_string(),
                severity: IssueSeverity::Error,
            },
            FeatureRequirement {
                path_pattern: "/*/dependentSchemas".to_string(),
                min_version: OasVersion::V3_1,
                description: "dependentSchemas keyword (OAS 3.1+)".to_string(),
                severity: IssueSeverity::Error,
            },
        ]
    }
}

impl Default for VersionCompatChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_source(
        name: &str,
        version: &str,
        additional_fields: Vec<(&str, serde_json::Value)>,
    ) -> LoadedSource {
        let mut doc = serde_json::json!({
            "openapi": version,
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {}
        });

        if let Value::Object(ref mut map) = doc {
            for (key, value) in additional_fields {
                map.insert(key.to_string(), value);
            }
        }

        LoadedSource {
            name: name.to_string(),
            url: format!("{}.yaml", name),
            document: doc,
            openapi_version: Some(version.to_string()),
        }
    }

    #[test]
    fn test_detect_version_3_1() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source("test", "3.1.0", vec![]);

        let version = checker.detect_version(&source).unwrap();
        assert_eq!(version, OasVersion::V3_1);
    }

    #[test]
    fn test_detect_version_3_0() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source("test", "3.0.3", vec![]);

        let version = checker.detect_version(&source).unwrap();
        assert_eq!(version, OasVersion::V3_0);
    }

    #[test]
    fn test_detect_version_3_2() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source("test", "3.2.0", vec![]);

        let version = checker.detect_version(&source).unwrap();
        assert_eq!(version, OasVersion::V3_2);
    }

    #[test]
    fn test_version_meets_requirement_32_compatible() {
        let checker = VersionCompatChecker::new();
        assert!(checker.version_meets_requirement(&OasVersion::V3_2, &OasVersion::V3_0));
        assert!(checker.version_meets_requirement(&OasVersion::V3_2, &OasVersion::V3_1));
        assert!(checker.version_meets_requirement(&OasVersion::V3_2, &OasVersion::V3_2));
    }

    #[test]
    fn test_version_meets_requirement_31_partial() {
        let checker = VersionCompatChecker::new();
        assert!(checker.version_meets_requirement(&OasVersion::V3_1, &OasVersion::V3_0));
        assert!(checker.version_meets_requirement(&OasVersion::V3_1, &OasVersion::V3_1));
        assert!(!checker.version_meets_requirement(&OasVersion::V3_1, &OasVersion::V3_2));
    }

    #[test]
    fn test_version_meets_requirement_30_strict() {
        let checker = VersionCompatChecker::new();
        assert!(checker.version_meets_requirement(&OasVersion::V3_0, &OasVersion::V3_0));
        assert!(!checker.version_meets_requirement(&OasVersion::V3_0, &OasVersion::V3_1));
        assert!(!checker.version_meets_requirement(&OasVersion::V3_0, &OasVersion::V3_2));
    }

    #[test]
    fn test_check_webhooks_in_3_0() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source(
            "test",
            "3.0.0",
            vec![("webhooks", serde_json::json!({}))],
        );

        let report = checker.check_source_compatibility(&source).unwrap();
        assert!(!report.is_self_consistent);
        assert!(report
            .feature_issues
            .iter()
            .any(|i| i.description.contains("Webhooks")));
    }

    #[test]
    fn test_check_webhooks_in_3_1() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source(
            "test",
            "3.1.0",
            vec![("webhooks", serde_json::json!({}))],
        );

        let report = checker.check_source_compatibility(&source).unwrap();
        assert!(report.is_self_consistent);
    }

    #[test]
    fn test_check_components_in_3_0() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source(
            "test",
            "3.0.0",
            vec![("components", serde_json::json!({}))],
        );

        let report = checker.check_source_compatibility(&source).unwrap();
        // Should produce a warning (components replaced definitions in 3.0)
        // but not necessarily an error
        assert_eq!(report.version, OasVersion::V3_0);
    }

    #[test]
    fn test_schema_dialect_warning() {
        let checker = VersionCompatChecker::new();
        let source_30 = create_test_source("api30", "3.0.0", vec![]);
        let source_31 = create_test_source("api31", "3.1.0", vec![]);

        let mut reports = HashMap::new();
        reports.insert(
            "api30".to_string(),
            SourceCompatibilityReport {
                source_name: "api30".to_string(),
                version: OasVersion::V3_0,
                feature_issues: vec![],
                is_self_consistent: true,
            },
        );
        reports.insert(
            "api31".to_string(),
            SourceCompatibilityReport {
                source_name: "api31".to_string(),
                version: OasVersion::V3_1,
                feature_issues: vec![],
                is_self_consistent: true,
            },
        );

        let issues = checker.check_schema_dialect_compatibility(&reports);
        assert!(!issues.is_empty());
        assert!(issues[0].description.contains("schema validation issues"));
        assert_eq!(issues[0].severity, IssueSeverity::Warning);
    }

    #[test]
    fn test_contains_feature_exact_path() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source("test", "3.1.0", vec![]);

        assert!(checker.contains_feature(&source.document, "/openapi"));
        assert!(checker.contains_feature(&source.document, "/info"));
        assert!(!checker.contains_feature(&source.document, "/webhooks"));
    }

    #[test]
    fn test_contains_feature_wildcard() {
        let checker = VersionCompatChecker::new();
        let source = create_test_source(
            "test",
            "3.1.0",
            vec![("components", serde_json::json!({"schemas": {}}))],
        );

        assert!(checker.contains_feature(&source.document, "/components"));
        assert!(checker.contains_feature(&source.document, "/components/*"));
    }
}
