//! Rule engine module

use serde_json::Value as JsonValue;
use std::fmt;

/// Validation issue (error, warning, or info)
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValidationIssue {
    pub rule_id: String,
    pub level: Severity,
    pub json_pointer: String,
    pub message: String,
}

impl ValidationIssue {
    /// Create a new validation issue
    pub fn new(rule_id: &str, level: Severity, json_pointer: &str, message: &str) -> Self {
        Self {
            rule_id: rule_id.to_string(),
            level,
            json_pointer: json_pointer.to_string(),
            message: message.to_string(),
        }
    }

    /// Create a new error issue
    pub fn error(rule_id: &str, json_pointer: &str, message: &str) -> Self {
        Self::new(rule_id, Severity::Error, json_pointer, message)
    }
}

/// Severity level
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Error,
    Warn,
    Info,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "ERROR"),
            Severity::Warn => write!(f, "WARN"),
            Severity::Info => write!(f, "INFO"),
        }
    }
}

/// Rule trait - all validation rules must implement this
pub trait Rule: Send + Sync {
    /// Get the rule ID (e.g., "OAS31.STRUCT.MISSING_OPENAPI")
    fn id(&self) -> &'static str;

    /// Validate the document and return any issues found
    fn validate(&self, doc: &JsonValue) -> Vec<ValidationIssue>;
}

/// Rule registry containing all active rules
pub struct RuleRegistry {
    rules: Vec<Box<dyn Rule>>,
}

impl RuleRegistry {
    /// Create a new rule registry with all OAS 3.1 rules registered
    pub fn new_oas31() -> Self {
        let mut registry = Self {
            rules: Vec::new(),
        };
        registry.register_oas31_rules();
        registry
    }

    /// Register all OAS 3.1 rules
    fn register_oas31_rules(&mut self) {
        // Structure rules
        self.register(Box::new(struct_rules::MissingOpenApi));
        self.register(Box::new(struct_rules::MissingInfo));
        self.register(Box::new(struct_rules::MissingPaths));
        self.register(Box::new(struct_rules::PathsInvalidType));

        // Info object rules
        self.register(Box::new(info_rules::MissingTitle));
        self.register(Box::new(info_rules::MissingVersion));
    }

    /// Register a rule
    fn register(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
    }

    /// Validate a document against all registered rules
    pub fn validate(&self, doc: &JsonValue) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        for rule in &self.rules {
            issues.extend(rule.validate(doc));
        }
        issues
    }

    /// Get all registered rule IDs
    pub fn rule_ids(&self) -> Vec<&'static str> {
        self.rules.iter().map(|r| r.id()).collect()
    }
}

impl Default for RuleRegistry {
    fn default() -> Self {
        Self::new_oas31()
    }
}

// Structure rules module
mod struct_rules {
    use super::{Rule, ValidationIssue, Severity};
    use serde_json::Value;

    pub struct MissingOpenApi;
    pub struct MissingInfo;
    pub struct MissingPaths;
    pub struct PathsInvalidType;

    impl Rule for MissingOpenApi {
        fn id(&self) -> &'static str {
            "OAS31.STRUCT.MISSING_OPENAPI"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if !obj.contains_key("openapi") {
                    issues.push(ValidationIssue::error(
                        self.id(),
                        "#",
                        "Root 'openapi' field is REQUIRED"
                    ));
                }
            }
            issues
        }
    }

    impl Rule for MissingInfo {
        fn id(&self) -> &'static str {
            "OAS31.STRUCT.MISSING_INFO"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if !obj.contains_key("info") {
                    issues.push(ValidationIssue::error(
                        self.id(),
                        "#",
                        "Root 'info' field is REQUIRED"
                    ));
                }
            }
            issues
        }
    }

    impl Rule for MissingPaths {
        fn id(&self) -> &'static str {
            "OAS31.STRUCT.MISSING_PATHS"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                // paths is required unless components or webhooks is present
                let has_paths = obj.contains_key("paths");
                let has_components = obj.contains_key("components");
                let has_webhooks = obj.contains_key("webhooks");

                if !has_paths && !has_components && !has_webhooks {
                    issues.push(ValidationIssue::error(
                        self.id(),
                        "#",
                        "Root 'paths' field is REQUIRED (unless 'components' or 'webhooks' is present)"
                    ));
                }
            }
            issues
        }
    }

    impl Rule for PathsInvalidType {
        fn id(&self) -> &'static str {
            "OAS31.PATHS.INVALID_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths_value) = obj.get("paths") {
                    if !paths_value.is_object() {
                        issues.push(ValidationIssue::error(
                            self.id(),
                            "#/paths",
                            "The 'paths' field MUST be an object"
                        ));
                    }
                }
            }
            issues
        }
    }
}

// Info object rules module
mod info_rules {
    use super::{Rule, ValidationIssue, Severity};
    use serde_json::Value;

    pub struct MissingTitle;
    pub struct MissingVersion;

    impl Rule for MissingTitle {
        fn id(&self) -> &'static str {
            "OAS31.INFO.MISSING_TITLE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(info_value) = obj.get("info") {
                    if let Some(info_obj) = info_value.as_object() {
                        if !info_obj.contains_key("title") {
                            issues.push(ValidationIssue::error(
                                self.id(),
                                "#/info",
                                "Info object 'title' field is REQUIRED"
                            ));
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for MissingVersion {
        fn id(&self) -> &'static str {
            "OAS31.INFO.MISSING_VERSION"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(info_value) = obj.get("info") {
                    if let Some(info_obj) = info_value.as_object() {
                        if !info_obj.contains_key("version") {
                            issues.push(ValidationIssue::error(
                                self.id(),
                                "#/info",
                                "Info object 'version' field is REQUIRED"
                            ));
                        }
                    }
                }
            }
            issues
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_missing_openapi() {
        let doc = json!({
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.STRUCT.MISSING_OPENAPI"));
    }

    #[test]
    fn test_missing_info() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.STRUCT.MISSING_INFO"));
    }

    #[test]
    fn test_missing_paths() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.STRUCT.MISSING_PATHS"));
    }

    #[test]
    fn test_paths_with_components_allowed() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "components": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.STRUCT.MISSING_PATHS"));
    }

    #[test]
    fn test_paths_invalid_type() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": "not-an-object"
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PATHS.INVALID_TYPE"));
    }

    #[test]
    fn test_missing_title() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"version": "1.0.0"},
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.INFO.MISSING_TITLE"));
    }

    #[test]
    fn test_missing_version() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test"},
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.INFO.MISSING_VERSION"));
    }

    #[test]
    fn test_valid_minimal_document() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.is_empty(), "Expected no issues but got: {:?}", issues);
    }
}
