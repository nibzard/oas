//! SBOM (Software Bill of Materials) generation for OpenAPI specs
//!
//! This module provides SPDX and CycloneDX format generation for
//! tracking dependencies in OpenAPI specifications, including:
//! - $ref resolution chains
//! - Remote URL dependencies
//! - Component metadata
//! - Policy compliance data

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// SBOM format type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SbomFormat {
    /// SPDX format (JSON)
    Spdx,
    /// CycloneDX format (JSON)
    CycloneDX,
}

impl SbomFormat {
    /// Content-Type for the format
    pub fn content_type(&self) -> &'static str {
        match self {
            SbomFormat::Spdx => "application/spdx+json",
            SbomFormat::CycloneDX => "application/vnd.cyclonedx+json",
        }
    }

    /// File extension for the format
    pub fn extension(&self) -> &'static str {
        match self {
            SbomFormat::Spdx => "spdx.json",
            SbomFormat::CycloneDX => "cyclonedx.json",
        }
    }
}

/// Errors that can occur during SBOM generation
#[derive(Debug, Error)]
pub enum SbomError {
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid $ref: {0}")]
    InvalidRef(String),

    #[error("Cycle detected in $ref chain: {0}")]
    CycleDetected(String),
}

/// Dependency tracking for a single $ref
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefDependency {
    /// The $ref value (e.g., "#/components/schemas/User")
    pub ref_value: String,
    /// Type: local or remote
    pub ref_type: RefType,
    /// Resolution order (0 = first, 1 = second, etc.)
    pub order: usize,
    /// JSON Pointer location in document
    pub location: String,
    /// Source document (for remote refs)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_uri: Option<String>,
    /// Hash of the resolved content (if determinable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
}

/// Type of $ref reference
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RefType {
    /// Local reference (within same document)
    Local,
    /// Remote reference (URL or file path)
    Remote,
}

/// Complete SBOM for an OpenAPI document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sbom {
    /// SBOM format version
    pub sbom_version: String,
    /// oas-verify tool version
    pub tool_version: String,
    /// Document being analyzed
    pub document_uri: String,
    /// Document hash (SHA-256 of canonical form)
    pub document_hash: String,
    /// OAS version detected
    pub oas_version: String,
    /// All $ref dependencies found
    pub dependencies: Vec<RefDependency>,
    /// Remote URLs referenced
    pub remote_urls: BTreeSet<String>,
    /// Component metadata by path
    pub components: BTreeMap<String, ComponentMetadata>,
    /// Policy compliance (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyInfo>,
    /// Validation status
    pub validation_status: ValidationStatus,
}

/// Metadata for a component (schema, parameter, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetadata {
    /// Component type (schema, parameter, response, etc.)
    pub component_type: String,
    /// JSON Pointer path to component
    pub path: String,
    /// Number of times this component is referenced
    pub reference_count: usize,
    /// Direct refs to this component
    pub referenced_by: Vec<String>,
}

/// Policy evaluation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyInfo {
    /// Policy ID or name
    pub policy_id: String,
    /// Policy decision
    pub decision: String,
    /// Rules evaluated
    pub rules_evaluated: usize,
    /// Rules that passed
    pub rules_passed: usize,
    /// Rules that failed
    pub rules_failed: usize,
}

/// Validation status for the document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationStatus {
    /// Overall validation outcome
    pub outcome: String,
    /// Error count
    pub error_count: usize,
    /// Warning count
    pub warning_count: usize,
    /// Info count
    pub info_count: usize,
}

/// SPDX SBOM document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpdxDocument {
    /// SPDX version
    pub spdxVersion: String,
    /// SPDX data license
    pub dataLicense: String,
    /// SPDX ID
    pub spdxId: String,
    /// Document name
    pub name: String,
    /// Document namespace (URI)
    pub documentNamespace: String,
    /// List of creators
    pub creationInfo: SpdxCreationInfo,
    /// Package being described
    #[serde(rename = "packages")]
    pub packages: Vec<SpdxPackage>,
    /// Dependencies
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<SpdxRelationship>,
}

/// SPDX creation info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpdxCreationInfo {
    /// Creator tools
    pub creators: Vec<String>,
    /// Creation timestamp (ISO 8601)
    pub created: String,
}

/// SPDX package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpdxPackage {
    /// SPDX ID
    pub spdxId: String,
    /// Package name
    pub name: String,
    /// Download location
    pub downloadLocation: String,
    /// Files analyzed (always false for metadata)
    pub filesAnalyzed: bool,
    /// Package version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub versionInfo: Option<String>,
    /// License concluded
    pub licenseConcluded: String,
    /// License declared
    pub licenseDeclared: String,
    /// External references
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub externalRefs: Vec<SpdxExternalRef>,
}

/// SPDX external reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpdxExternalRef {
    /// Reference category
    pub referenceCategory: String,
    /// Reference type
    pub referenceType: String,
    /// Reference locator
    pub referenceLocator: String,
}

/// SPDX relationship between packages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpdxRelationship {
    /// SPDX ID of source element
    pub spdxElementId: String,
    /// Relationship type
    pub relationshipType: String,
    /// SPDX ID of related element
    pub relatedSpdxElement: String,
}

impl Sbom {
    /// Create a new SBOM from an OpenAPI document
    pub fn from_document(
        doc: &Value,
        document_uri: String,
        oas_version: String,
        document_hash: String,
        tool_version: String,
    ) -> Result<Self, SbomError> {
        let mut dependencies = Vec::new();
        let mut remote_urls = BTreeSet::new();
        let mut components = BTreeMap::new();
        let mut ref_order = 0;

        // Extract all $ref dependencies
        extract_refs_from_value(
            doc,
            "/",
            &mut dependencies,
            &mut remote_urls,
            &mut ref_order,
            &mut Vec::new(),
        )?;

        // Extract component metadata
        if let Some(components_obj) = doc.get("components").and_then(|v| v.as_object()) {
            for (component_type, component_map) in components_obj {
                if let Some(component_map_obj) = component_map.as_object() {
                    for (component_name, _component_value) in component_map_obj {
                        let path = format!("/components/{}/{}", component_type, component_name);
                        let mut referenced_by = Vec::new();

                        // Find all refs to this component
                        for dep in &dependencies {
                            if dep.ref_value == format!("#/components/{}/{}", component_type, component_name) {
                                referenced_by.push(dep.location.clone());
                            }
                        }

                        let metadata = ComponentMetadata {
                            component_type: component_type.clone(),
                            path: path.clone(),
                            reference_count: referenced_by.len(),
                            referenced_by,
                        };

                        components.insert(path, metadata);
                    }
                }
            }
        }

        Ok(Self {
            sbom_version: "0.1.0".to_string(),
            tool_version,
            document_uri,
            document_hash,
            oas_version,
            dependencies,
            remote_urls,
            components,
            policy: None,
            validation_status: ValidationStatus {
                outcome: "UNKNOWN".to_string(),
                error_count: 0,
                warning_count: 0,
                info_count: 0,
            },
        })
    }

    /// Set validation status
    pub fn with_validation_status(
        mut self,
        outcome: String,
        error_count: usize,
        warning_count: usize,
        info_count: usize,
    ) -> Self {
        self.validation_status = ValidationStatus {
            outcome,
            error_count,
            warning_count,
            info_count,
        };
        self
    }

    /// Set policy information
    pub fn with_policy(
        mut self,
        policy_id: String,
        decision: String,
        rules_evaluated: usize,
        rules_passed: usize,
        rules_failed: usize,
    ) -> Self {
        self.policy = Some(PolicyInfo {
            policy_id,
            decision,
            rules_evaluated,
            rules_passed,
            rules_failed,
        });
        self
    }

    /// Check for circular dependencies
    pub fn check_circular_deps(&self) -> Vec<Vec<String>> {
        let mut cycles = Vec::new();
        let mut visited = std::collections::HashSet::new();

        for dep in &self.dependencies {
            if !visited.contains(&dep.ref_value) {
                if let Some(cycle) = self.find_cycle_from(&dep.ref_value, &mut visited, &mut Vec::new()) {
                    cycles.push(cycle);
                }
            }
        }

        cycles
    }

    /// Find a cycle starting from a given ref
    fn find_cycle_from(
        &self,
        start_ref: &str,
        visited: &mut std::collections::HashSet<String>,
        path: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        visited.insert(start_ref.to_string());
        path.push(start_ref.to_string());

        // Find what this ref points to
        if let Some(target_dep) = self.dependencies.iter().find(|d| &d.ref_value == start_ref) {
            // Find any refs that reference this location
            for dep in &self.dependencies {
                if dep.ref_value.starts_with(&format!("#{}", target_dep.location)) {
                    if path.contains(&dep.ref_value) {
                        // Found a cycle
                        let cycle_start = path.iter().position(|p| p == &dep.ref_value).unwrap();
                        return Some(path[cycle_start..].to_vec());
                    }

                    if !visited.contains(&dep.ref_value) {
                        if let Some(cycle) = self.find_cycle_from(&dep.ref_value, visited, path) {
                            return Some(cycle);
                        }
                    }
                }
            }
        }

        path.pop();
        None
    }

    /// Convert to SPDX format
    pub fn to_spdx(&self) -> Result<SpdxDocument, SbomError> {
        let doc_id = "SPDXRef-DOCUMENT";
        let package_id = "SPDXRef-Package";

        let mut packages = Vec::new();
        let mut relationships = Vec::new();

        // Main package
        let main_package = SpdxPackage {
            spdxId: package_id.to_string(),
            name: self.document_uri.clone(),
            downloadLocation: if self.document_uri.starts_with("http") {
                self.document_uri.clone()
            } else {
                "NOASSERTION".to_string()
            },
            filesAnalyzed: false,
            versionInfo: Some(self.oas_version.clone()),
            licenseConcluded: "NOASSERTION".to_string(),
            licenseDeclared: "NOASSERTION".to_string(),
            externalRefs: vec![SpdxExternalRef {
                referenceCategory: "PERSISTENT_ID".to_string(),
                referenceType: "定性Hash".to_string(),
                referenceLocator: format!("sha256:{}", self.document_hash),
            }],
        };
        packages.push(main_package);

        // Add remote URL dependencies as packages
        for (idx, url) in self.remote_urls.iter().enumerate() {
            let dep_id = format!("SPDXRef-Dependency-{}", idx);
            relationships.push(SpdxRelationship {
                spdxElementId: package_id.to_string(),
                relationshipType: "DEPENDS_ON".to_string(),
                relatedSpdxElement: dep_id.clone(),
            });

            packages.push(SpdxPackage {
                spdxId: dep_id,
                name: url.clone(),
                downloadLocation: url.clone(),
                filesAnalyzed: false,
                versionInfo: None,
                licenseConcluded: "NOASSERTION".to_string(),
                licenseDeclared: "NOASSERTION".to_string(),
                externalRefs: Vec::new(),
            });
        }

        // Add local component dependencies
        for (idx, dep) in self.dependencies.iter().filter(|d| d.ref_type == RefType::Local).enumerate() {
            let comp_id = format!("SPDXRef-Component-{}", idx);
            relationships.push(SpdxRelationship {
                spdxElementId: package_id.to_string(),
                relationshipType: "DEPENDS_ON".to_string(),
                relatedSpdxElement: comp_id.clone(),
            });

            packages.push(SpdxPackage {
                spdxId: comp_id,
                name: dep.ref_value.clone(),
                downloadLocation: "NOASSERTION".to_string(),
                filesAnalyzed: false,
                versionInfo: None,
                licenseConcluded: "NOASSERTION".to_string(),
                licenseDeclared: "NOASSERTION".to_string(),
                externalRefs: Vec::new(),
            });
        }

        // Generate namespace URI
        let document_namespace = if self.document_uri.starts_with("http") {
            format!("{}#spdx", self.document_uri)
        } else {
            format!("https://example.com/{}#spdx",
                self.document_uri.replace('/', "-").replace(':', "-"))
        };

        // Get current timestamp in ISO 8601
        let now = chrono_timestamp();

        Ok(SpdxDocument {
            spdxVersion: "SPDX-2.3".to_string(),
            dataLicense: "CC0-1.0".to_string(),
            spdxId: doc_id.to_string(),
            name: format!("{} SBOM", self.document_uri),
            documentNamespace: document_namespace,
            creationInfo: SpdxCreationInfo {
                creators: vec![
                    format!("Tool: oas-verify {}", self.tool_version),
                ],
                created: now,
            },
            packages,
            relationships,
        })
    }

    /// Convert to JSON in the specified format
    pub fn to_json(&self, format: SbomFormat) -> Result<String, SbomError> {
        match format {
            SbomFormat::Spdx => {
                let spdx = self.to_spdx()?;
                Ok(serde_json::to_string_pretty(&spdx)?)
            }
            SbomFormat::CycloneDX => {
                // For now, serialize as our native format
                // Full CycloneDX support can be added later
                Ok(serde_json::to_string_pretty(&self)?)
            }
        }
    }
}

/// Extract all $ref dependencies from a JSON value recursively
fn extract_refs_from_value(
    value: &Value,
    location: &str,
    dependencies: &mut Vec<RefDependency>,
    remote_urls: &mut BTreeSet<String>,
    ref_order: &mut usize,
    path: &mut Vec<String>,
) -> Result<(), SbomError> {
    match value {
        Value::Object(map) => {
            // Check for $ref
            if let Some(ref_value) = map.get("$ref").and_then(|v| v.as_str()) {
                // Check for cycles
                if path.contains(&ref_value.to_string()) {
                    return Err(SbomError::CycleDetected(format!(
                        "{} -> {}",
                        path.join(" -> "),
                        ref_value
                    )));
                }

                let (uri, _fragment) = parse_ref(ref_value)?;

                let ref_type = if uri.is_some() {
                    if let Some(uri_str) = &uri {
                        remote_urls.insert(uri_str.clone());
                    }
                    RefType::Remote
                } else {
                    RefType::Local
                };

                dependencies.push(RefDependency {
                    ref_value: ref_value.to_string(),
                    ref_type,
                    order: *ref_order,
                    location: location.to_string(),
                    source_uri: uri,
                    content_hash: None,
                });

                *ref_order += 1;

                // Continue traversal but don't follow the $ref
                path.push(ref_value.to_string());
            }

            // Recurse into object values
            for (key, val) in map {
                if key != "$ref" {
                    let new_location = format!("{}/{}", escape_json_pointer(location), key);
                    extract_refs_from_value(val, &new_location, dependencies, remote_urls, ref_order, path)?;
                }
            }

            if let Some(_ref_value) = value.get("$ref").and_then(|v| v.as_str()) {
                path.pop();
            }
        }
        Value::Array(arr) => {
            // Recurse into array elements
            for (idx, val) in arr.iter().enumerate() {
                let new_location = format!("{}/{}", location, idx);
                extract_refs_from_value(val, &new_location, dependencies, remote_urls, ref_order, path)?;
            }
        }
        _ => {
            // Primitive values - no refs to extract
        }
    }

    Ok(())
}

/// Parse a $ref value into (optional URI, optional fragment)
fn parse_ref(ref_value: &str) -> Result<(Option<String>, Option<String>), SbomError> {
    let ref_value = ref_value.trim();

    // Check for remote reference (contains :// or starts with ./ or ../)
    if is_remote_ref(ref_value) {
        // Split on # to separate document URI from fragment
        let parts: Vec<&str> = ref_value.splitn(2, '#').collect();

        let uri = parts.first().filter(|s| !s.is_empty()).map(|s| s.to_string());
        let fragment = parts.get(1).copied().unwrap_or("");
        let fragment_str = if fragment.is_empty() { None } else { Some(fragment.to_string()) };

        return Ok((uri, fragment_str));
    }

    // Local reference - must start with #
    if !ref_value.starts_with('#') {
        return Err(SbomError::InvalidRef(ref_value.to_string()));
    }

    // Extract the JSON Pointer fragment (everything after #)
    let fragment = &ref_value[1..]; // Skip the '#'

    if fragment.is_empty() {
        // Ref to root document
        Ok((None, Some("/".to_string())))
    } else if fragment.starts_with('/') {
        // Proper JSON Pointer
        Ok((None, Some(fragment.to_string())))
    } else {
        // Invalid - must start with / after #
        Err(SbomError::InvalidRef(ref_value.to_string()))
    }
}

/// Check if a $ref value is a remote reference
fn is_remote_ref(ref_value: &str) -> bool {
    // Check for URL with protocol (http://, https://)
    if ref_value.contains("://") {
        return true;
    }

    // Check for relative file reference (./ or ../)
    let trimmed = ref_value.trim();
    trimmed.starts_with("./") || trimmed.starts_with("../")
}

/// Escape a string for use in a JSON Pointer
fn escape_json_pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// Get current timestamp in ISO 8601 format
fn chrono_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    let secs = duration.as_secs();

    // Simple ISO 8601 format without timezone
    // In production, would use the chrono crate
    format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        1970 + secs / 31536000,
        (secs % 31536000) / 2592000 + 1,
        (secs % 2592000) / 86400 + 1,
        (secs % 86400) / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_ref_local() {
        let (uri, fragment) = parse_ref("#/components/schemas/User").unwrap();
        assert!(uri.is_none());
        assert_eq!(fragment, Some("/components/schemas/User".to_string()));
    }

    #[test]
    fn test_parse_ref_remote() {
        let (uri, fragment) = parse_ref("https://example.com/schema.yaml#/components/schemas/User").unwrap();
        assert_eq!(uri, Some("https://example.com/schema.yaml".to_string()));
        assert_eq!(fragment, Some("/components/schemas/User".to_string()));
    }

    #[test]
    fn test_parse_ref_invalid() {
        let result = parse_ref("not-a-ref");
        assert!(result.is_err());
    }

    #[test]
    fn test_is_remote_ref() {
        assert!(is_remote_ref("https://example.com/schema.yaml"));
        assert!(is_remote_ref("./common.yaml"));
        assert!(!is_remote_ref("#/components/schemas/User"));
    }

    #[test]
    fn test_sbom_from_simple_document() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {}
        });

        let sbom = Sbom::from_document(
            &doc,
            "test.yaml".to_string(),
            "3.1.0".to_string(),
            "abc123".to_string(),
            "0.1.0".to_string(),
        ).unwrap();

        assert_eq!(sbom.oas_version, "3.1.0");
        assert!(sbom.dependencies.is_empty());
        assert!(sbom.remote_urls.is_empty());
    }

    #[test]
    fn test_sbom_with_local_refs() {
        let doc = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "User": {"type": "object"},
                    "ExtendedUser": {
                        "allOf": [{"$ref": "#/components/schemas/User"}]
                    }
                }
            }
        });

        let sbom = Sbom::from_document(
            &doc,
            "test.yaml".to_string(),
            "3.1.0".to_string(),
            "abc123".to_string(),
            "0.1.0".to_string(),
        ).unwrap();

        assert_eq!(sbom.dependencies.len(), 1);
        assert_eq!(sbom.dependencies[0].ref_value, "#/components/schemas/User");
        assert_eq!(sbom.dependencies[0].ref_type, RefType::Local);
    }

    #[test]
    fn test_sbom_with_remote_refs() {
        let doc = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "External": {
                        "$ref": "https://example.com/schema.yaml#/components/schemas/Common"
                    }
                }
            }
        });

        let sbom = Sbom::from_document(
            &doc,
            "test.yaml".to_string(),
            "3.1.0".to_string(),
            "abc123".to_string(),
            "0.1.0".to_string(),
        ).unwrap();

        assert_eq!(sbom.dependencies.len(), 1);
        assert_eq!(sbom.remote_urls.len(), 1);
        assert!(sbom.remote_urls.contains("https://example.com/schema.yaml"));
    }

    #[test]
    fn test_sbom_serialization() {
        let sbom = Sbom {
            sbom_version: "0.1.0".to_string(),
            tool_version: "0.1.0".to_string(),
            document_uri: "test.yaml".to_string(),
            document_hash: "abc123".to_string(),
            oas_version: "3.1.0".to_string(),
            dependencies: vec![],
            remote_urls: BTreeSet::new(),
            components: BTreeMap::new(),
            policy: None,
            validation_status: ValidationStatus {
                outcome: "PASS".to_string(),
                error_count: 0,
                warning_count: 0,
                info_count: 0,
            },
        };

        let json = serde_json::to_string(&sbom);
        assert!(json.is_ok());
    }
}
