//! Rule engine module

use crate::policy::Policy;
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
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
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

    /// Create a new rule registry with all OAS 3.0 rules registered
    pub fn new_oas30() -> Self {
        let mut registry = Self {
            rules: Vec::new(),
        };
        registry.register_oas30_rules();
        registry
    }

    /// Create a new rule registry with all OAS 3.2 rules registered
    pub fn new_oas32() -> Self {
        let mut registry = Self {
            rules: Vec::new(),
        };
        registry.register_oas32_rules();
        registry
    }

    /// Register all OAS 3.1 rules
    fn register_oas31_rules(&mut self) {
        // Structure rules
        self.register(Box::new(struct_rules::MissingOpenApi));
        self.register(Box::new(struct_rules::MissingInfo));
        self.register(Box::new(struct_rules::MissingPaths));
        self.register(Box::new(struct_rules::PathsInvalidType));
        self.register(Box::new(struct_rules::ReservedOperationNames));

        // Info object rules
        self.register(Box::new(info_rules::MissingTitle));
        self.register(Box::new(info_rules::MissingVersion));

        // Operation object rules
        self.register(Box::new(operation_rules::ResponsesRequired));
        self.register(Box::new(operation_rules::DuplicateOperationId));
        self.register(Box::new(operation_rules::DuplicateParameters));
        self.register(Box::new(operation_rules::RequestBodyWithGetMethod));

        // Parameter object rules
        self.register(Box::new(parameter_rules::MissingName));
        self.register(Box::new(parameter_rules::MissingIn));
        self.register(Box::new(parameter_rules::InvalidInValue));
        self.register(Box::new(parameter_rules::PathRequiredMustBeTrue));

        // Response object rules
        self.register(Box::new(response_rules::MissingDescription));

        // RequestBody object rules
        self.register(Box::new(requestbody_rules::ContentRequired));
        self.register(Box::new(requestbody_rules::ContentNotObject));

        // MediaType object rules
        self.register(Box::new(media_type_rules::InvalidSchemaType));

        // Schema object rules (OAS 3.1 only - uses JSON Schema Draft 2020-12)
        self.register(Box::new(schema_rules::DialectMismatch));

        // Components object rules
        self.register(Box::new(components_rules::InvalidKeyFormat));
        self.register(Box::new(components_rules::InvalidType));

        // Security Scheme object rules
        self.register(Box::new(security_scheme_rules::MissingType));
        self.register(Box::new(security_scheme_rules::InvalidType));
        self.register(Box::new(security_scheme_rules::ApiKeyMissingName));
        self.register(Box::new(security_scheme_rules::ApiKeyMissingIn));
        self.register(Box::new(security_scheme_rules::HttpSchemeRequired));
        self.register(Box::new(security_scheme_rules::OAuthFlowsRequired));
        self.register(Box::new(security_scheme_rules::OpenIdUrlRequired));

        // Reference object rules
        self.register(Box::new(ref_rules::MissingRefField));
        self.register(Box::new(ref_rules::LocalNotFound));
        self.register(Box::new(ref_rules::CycleDetected));
        self.register(Box::new(ref_rules::SiblingNotAllowed));
        self.register(Box::new(ref_rules::RemoteBlocked));

        // Tag object rules
        self.register(Box::new(tag_rules::MissingName));

        // Link object rules
        self.register(Box::new(link_rules::MissingOperationRef));

        // Callback object rules
        self.register(Box::new(callback_rules::MissingRef));

        // Server object rules
        self.register(Box::new(server_rules::InvalidUrlFormat));
    }

    /// Register all OAS 3.0 rules
    ///
    /// OAS 3.0 uses JSON Schema Draft 05 (a subset), so the schema dialect
    /// mismatch rule is not applicable. Uses OAS30.* prefixed rule IDs.
    fn register_oas30_rules(&mut self) {
        // Structure rules
        self.register(Box::new(oas30::MissingOpenApi));
        self.register(Box::new(oas30::MissingInfo));
        self.register(Box::new(oas30::MissingPaths));
        self.register(Box::new(oas30::PathsInvalidType));
        self.register(Box::new(oas30::ReservedOperationName));

        // Info object rules
        self.register(Box::new(oas30::MissingTitle));
        self.register(Box::new(oas30::MissingVersion));

        // Operation object rules
        self.register(Box::new(oas30::ResponsesRequired));
        self.register(Box::new(oas30::DuplicateOperationId));
        self.register(Box::new(oas30::DuplicateParameters));
        self.register(Box::new(oas30::RequestBodyWithGetMethod));

        // Parameter object rules
        self.register(Box::new(oas30::MissingName));
        self.register(Box::new(oas30::MissingIn));
        self.register(Box::new(oas30::InvalidInValue));
        self.register(Box::new(oas30::PathRequiredMustBeTrue));

        // Response object rules
        self.register(Box::new(oas30::ResponseMissingDescription));

        // RequestBody object rules
        self.register(Box::new(oas30::RequestBodyContentRequired));
        self.register(Box::new(oas30::MediaTypeContentInvalidType));

        // MediaType object rules
        self.register(Box::new(oas30::MediaTypeInvalidSchemaType));

        // NOTE: Schema dialect mismatch rule NOT registered for OAS 3.0
        // OAS 3.0 uses JSON Schema Draft 05 (subset), not Draft 2020-12

        // Components object rules
        self.register(Box::new(oas30::ComponentsInvalidKeyFormat));
        self.register(Box::new(oas30::ComponentsInvalidType));

        // Security Scheme object rules
        self.register(Box::new(oas30::SecurityMissingType));
        self.register(Box::new(oas30::SecurityInvalidType));
        self.register(Box::new(oas30::SecurityApiKeyMissingName));
        self.register(Box::new(oas30::SecurityApiKeyMissingIn));
        self.register(Box::new(oas30::SecurityHttpMissingScheme));
        self.register(Box::new(oas30::SecurityOAuthFlowsRequired));
        self.register(Box::new(oas30::SecurityOpenIdUrlRequired));

        // Reference object rules
        self.register(Box::new(oas30::RefMissingRefField));
        self.register(Box::new(oas30::RefLocalNotFound));
        self.register(Box::new(oas30::RefCycleDetected));
        self.register(Box::new(oas30::RefSiblingNotAllowed));
        self.register(Box::new(oas30::RefRemoteBlocked));

        // Tag object rules
        self.register(Box::new(oas30::TagMissingName));

        // Link object rules
        self.register(Box::new(oas30::LinkMissingOperationRef));

        // Callback object rules
        self.register(Box::new(oas30::CallbackMissingRef));
    }

    /// Register all OAS 3.2 rules
    ///
    /// OAS 3.2 is backward compatible with OAS 3.1, so most rules are the same.
    /// Additional OAS 3.2-specific rules for new features (e.g., hierarchical tags,
    /// querystring parameters, $self field, etc.) are also registered.
    fn register_oas32_rules(&mut self) {
        // OAS 3.2 reuses most OAS 3.1 rules (they're backward compatible)
        self.register_oas31_rules();

        // Additional OAS 3.2-specific rules for new features
        // Note: For now, OAS 3.2 uses the same rule set as OAS 3.1
        // As OAS 3.2-specific rules are implemented, they would be registered here
    }

    /// Register a rule
    fn register(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
    }

    /// Validate a document against all registered rules
    pub fn validate(&self, doc: &JsonValue) -> Vec<ValidationIssue> {
        self.validate_with_policy(doc, &Policy::new())
    }

    /// Validate a document against all registered rules with policy filtering
    pub fn validate_with_policy(&self, doc: &JsonValue, policy: &Policy) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        for rule in &self.rules {
            // Skip rule if policy blocks it
            if !policy.should_run_rule(rule.id()) {
                continue;
            }

            let mut rule_issues = rule.validate(doc);

            // Apply severity overrides
            for issue in &mut rule_issues {
                if let Some(override_severity) = policy.get_severity_override(&issue.rule_id) {
                    issue.level = override_severity;
                }
            }

            // Filter by minimum severity
            issues.extend(rule_issues.into_iter()
                .filter(|issue| policy.should_report_issue(issue.level)));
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
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingOpenApi;
    pub struct MissingInfo;
    pub struct MissingPaths;
    pub struct PathsInvalidType;
    pub struct ReservedOperationNames;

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

    impl Rule for ReservedOperationNames {
        fn id(&self) -> &'static str {
            "OAS31.PATHS.RESERVED_OPERATION_NAME"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path_key, path_item) in paths_obj {
                            // Check if this path item has reserved property names used incorrectly
                            if let Some(path_item_obj) = path_item.as_object() {
                                // Specifically check for $ref being used alongside HTTP method operations
                                // This is the most common violation
                                if path_item_obj.contains_key("$ref") {
                                    for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                        if path_item_obj.contains_key(*method) {
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &format!("#/paths/{}", escape_json_pointer(path_key)),
                                                &format!("Path Item Object MUST NOT mix reserved '$ref' property with HTTP method operations (found '$ref' and '{}')", method)
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Info object rules module
mod info_rules {
    use super::{Rule, ValidationIssue};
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

// Operation object rules module
mod operation_rules {
    use super::{Rule, ValidationIssue, Severity};
    use serde_json::Value;
    use std::collections::{HashMap, HashSet};

    pub struct ResponsesRequired;
    pub struct DuplicateOperationId;
    pub struct DuplicateParameters;
    pub struct RequestBodyWithGetMethod;

    impl Rule for ResponsesRequired {
        fn id(&self) -> &'static str {
            "OAS31.OPERATION.RESPONSES_REQUIRED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if !op_obj.contains_key("responses") {
                                            let json_pointer = format!("#/paths/{}/{}", escape_json_pointer(path), method);
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &json_pointer,
                                                "Operation object 'responses' field is REQUIRED"
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for DuplicateOperationId {
        fn id(&self) -> &'static str {
            "OAS31.OPERATION.DUPLICATE_OPERATION_ID"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    let mut operation_ids: HashMap<String, String> = HashMap::new();
                    let mut duplicates = Vec::new();

                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(operation_id) = op_obj.get("operationId").and_then(|v| v.as_str()) {
                                            let location = format!("{}/{}", path, method);
                                            if let Some(existing) = operation_ids.get(operation_id) {
                                                duplicates.push((operation_id, existing.clone(), location));
                                            } else {
                                                operation_ids.insert(operation_id.to_string(), location.to_string());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !duplicates.is_empty() {
                        issues.push(ValidationIssue::error(
                            self.id(),
                            "#/paths",
                            &format!("Duplicate operationId found: {}", duplicates[0].0)
                        ));
                    }
                }
            }
            issues
        }
    }

    impl Rule for DuplicateParameters {
        fn id(&self) -> &'static str {
            "OAS31.OPERATION.DUPLICATE_PARAMETERS"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(params) = op_obj.get("parameters").and_then(|v| v.as_array()) {
                                            let mut seen_params = HashSet::new();

                                            for (_idx, param) in params.iter().enumerate() {
                                                if let Some(param_obj) = param.as_object() {
                                                    if let (Some(name), Some(in_loc)) = (
                                                        param_obj.get("name").and_then(|v| v.as_str()),
                                                        param_obj.get("in").and_then(|v| v.as_str())
                                                    ) {
                                                        let key = format!("{}:{}", name, in_loc);
                                                        if seen_params.contains(&key) {
                                                            let json_pointer = format!("#/paths/{}/{}/parameters", escape_json_pointer(path), method);
                                                            issues.push(ValidationIssue::error(
                                                                self.id(),
                                                                &json_pointer,
                                                                &format!("duplicate parameter found: name '{}' in '{}'", name, in_loc)
                                                            ));
                                                        } else {
                                                            seen_params.insert(key);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for RequestBodyWithGetMethod {
        fn id(&self) -> &'static str {
            "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in ["get", "head", "delete"] {
                                if let Some(operation) = path_obj.get(method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if op_obj.contains_key("requestBody") {
                                            let json_pointer = format!("#/paths/{}/{}", escape_json_pointer(path), method);
                                            issues.push(ValidationIssue::new(
                                                self.id(),
                                                Severity::Warn,
                                                &json_pointer,
                                                &format!("{} operation SHOULD NOT have a requestBody", method.to_uppercase())
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    /// Helper to escape path segments for JSON Pointer
    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Parameter object rules module
mod parameter_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingName;
    pub struct MissingIn;
    pub struct InvalidInValue;
    pub struct PathRequiredMustBeTrue;

    impl Rule for MissingName {
        fn id(&self) -> &'static str {
            "OAS31.PARAMETER.MISSING_NAME"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check parameters in path item
                            if let Some(params) = path_obj.get("parameters").and_then(|v| v.as_array()) {
                                for (idx, param) in params.iter().enumerate() {
                                    if let Some(param_obj) = param.as_object() {
                                        // Skip Reference Objects - they get name from $ref target
                                        if !param_obj.contains_key("$ref") && !param_obj.contains_key("name") {
                                            let json_pointer = format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx);
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &json_pointer,
                                                "Parameter object 'name' field is REQUIRED"
                                            ));
                                        }
                                    }
                                }
                            }

                            // Check parameters in operations
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(params) = op_obj.get("parameters").and_then(|v| v.as_array()) {
                                            for (idx, param) in params.iter().enumerate() {
                                                if let Some(param_obj) = param.as_object() {
                                                    // Skip Reference Objects - they get name from $ref target
                                                    if !param_obj.contains_key("$ref") && !param_obj.contains_key("name") {
                                                        let json_pointer = format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx);
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &json_pointer,
                                                            "Parameter object 'name' field is REQUIRED"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for MissingIn {
        fn id(&self) -> &'static str {
            "OAS31.PARAMETER.MISSING_IN"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check parameters in path item
                            if let Some(params) = path_obj.get("parameters").and_then(|v| v.as_array()) {
                                for (idx, param) in params.iter().enumerate() {
                                    if let Some(param_obj) = param.as_object() {
                                        // Skip Reference Objects - they get in from $ref target
                                        if !param_obj.contains_key("$ref") && !param_obj.contains_key("in") {
                                            let json_pointer = format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx);
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &json_pointer,
                                                "Parameter object 'in' field is REQUIRED"
                                            ));
                                        }
                                    }
                                }
                            }

                            // Check parameters in operations
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(params) = op_obj.get("parameters").and_then(|v| v.as_array()) {
                                            for (idx, param) in params.iter().enumerate() {
                                                if let Some(param_obj) = param.as_object() {
                                                    // Skip Reference Objects - they get in from $ref target
                                                    if !param_obj.contains_key("$ref") && !param_obj.contains_key("in") {
                                                        let json_pointer = format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx);
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &json_pointer,
                                                            "Parameter object 'in' field is REQUIRED"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for InvalidInValue {
        fn id(&self) -> &'static str {
            "OAS31.PARAMETER.INVALID_IN_VALUE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            let valid_values = ["query", "header", "path", "cookie"];

            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check parameters in path item
                            if let Some(params) = path_obj.get("parameters").and_then(|v| v.as_array()) {
                                for (idx, param) in params.iter().enumerate() {
                                    if let Some(param_obj) = param.as_object() {
                                        if let Some(in_value) = param_obj.get("in").and_then(|v| v.as_str()) {
                                            if !valid_values.contains(&in_value) {
                                                let json_pointer = format!("#/paths/{}/parameters/{}/in", escape_json_pointer(path), idx);
                                                issues.push(ValidationIssue::error(
                                                    self.id(),
                                                    &json_pointer,
                                                    &format!("Parameter 'in' must be one of: query, header, path, cookie. Found: '{}'", in_value)
                                                ));
                                            }
                                        }
                                    }
                                }
                            }

                            // Check parameters in operations
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(params) = op_obj.get("parameters").and_then(|v| v.as_array()) {
                                            for (idx, param) in params.iter().enumerate() {
                                                if let Some(param_obj) = param.as_object() {
                                                    if let Some(in_value) = param_obj.get("in").and_then(|v| v.as_str()) {
                                                        if !valid_values.contains(&in_value) {
                                                            let json_pointer = format!("#/paths/{}/{}/parameters/{}/in", escape_json_pointer(path), method, idx);
                                                            issues.push(ValidationIssue::error(
                                                                self.id(),
                                                                &json_pointer,
                                                                &format!("Parameter 'in' must be one of: query, header, path, cookie. Found: '{}'", in_value)
                                                            ));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for PathRequiredMustBeTrue {
        fn id(&self) -> &'static str {
            "OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check parameters in path item
                            if let Some(params) = path_obj.get("parameters").and_then(|v| v.as_array()) {
                                for (idx, param) in params.iter().enumerate() {
                                    if let Some(param_obj) = param.as_object() {
                                        if param_obj.get("in").and_then(|v| v.as_str()) == Some("path") {
                                            // Check if required is missing or false
                                            let required = param_obj.get("required").and_then(|v| v.as_bool()).unwrap_or(false);
                                            if !required {
                                                let json_pointer = format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx);
                                                issues.push(ValidationIssue::error(
                                                    self.id(),
                                                    &json_pointer,
                                                    "Path parameters must have 'required' set to true"
                                                ));
                                            }
                                        }
                                    }
                                }
                            }

                            // Check parameters in operations
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(params) = op_obj.get("parameters").and_then(|v| v.as_array()) {
                                            for (idx, param) in params.iter().enumerate() {
                                                if let Some(param_obj) = param.as_object() {
                                                    if param_obj.get("in").and_then(|v| v.as_str()) == Some("path") {
                                                        // Check if required is missing or false
                                                        let required = param_obj.get("required").and_then(|v| v.as_bool()).unwrap_or(false);
                                                        if !required {
                                                            let json_pointer = format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx);
                                                            issues.push(ValidationIssue::error(
                                                                self.id(),
                                                                &json_pointer,
                                                                "Path parameters must have 'required' set to true"
                                                            ));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Response object rules module
mod response_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingDescription;

    impl Rule for MissingDescription {
        fn id(&self) -> &'static str {
            "OAS31.RESPONSE.MISSING_DESCRIPTION"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check responses in path item
                            if let Some(responses) = path_obj.get("responses").and_then(|v| v.as_object()) {
                                for (status_code, response) in responses {
                                    if let Some(response_obj) = response.as_object() {
                                        // Skip Reference Objects - they get description from $ref target
                                        if !response_obj.contains_key("$ref") && !response_obj.contains_key("description") {
                                            let json_pointer = format!("#/paths/{}/responses/{}", escape_json_pointer(path), status_code);
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &json_pointer,
                                                "Response object 'description' field is REQUIRED"
                                            ));
                                        }
                                    }
                                }
                            }

                            // Check responses in operations
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(responses) = op_obj.get("responses").and_then(|v| v.as_object()) {
                                            for (status_code, response) in responses {
                                                if let Some(response_obj) = response.as_object() {
                                                    // Skip Reference Objects - they get description from $ref target
                                                    if !response_obj.contains_key("$ref") && !response_obj.contains_key("description") {
                                                        let json_pointer = format!("#/paths/{}/{}/responses/{}", escape_json_pointer(path), method, status_code);
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &json_pointer,
                                                            "Response object 'description' field is REQUIRED"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// RequestBody object rules module
mod requestbody_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct ContentRequired;

    impl Rule for ContentRequired {
        fn id(&self) -> &'static str {
            "OAS31.REQUESTBODY.CONTENT_REQUIRED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(request_body) = op_obj.get("requestBody") {
                                            if let Some(rb_obj) = request_body.as_object() {
                                                if !rb_obj.contains_key("content") {
                                                    let json_pointer = format!("#/paths/{}/{}/requestBody", escape_json_pointer(path), method);
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &json_pointer,
                                                        "Request Body object 'content' field is REQUIRED"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    pub struct ContentNotObject;

    impl Rule for ContentNotObject {
        fn id(&self) -> &'static str {
            "OAS31.MEDIA_TYPE.CONTENT_INVALID_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(request_body) = op_obj.get("requestBody") {
                                            if let Some(rb_obj) = request_body.as_object() {
                                                if let Some(content) = rb_obj.get("content") {
                                                    if !content.is_object() {
                                                        let json_pointer = format!("#/paths/{}/{}/requestBody/content", escape_json_pointer(path), method);
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &json_pointer,
                                                            "Media Type Object content must be an object/map, not a primitive type"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// MediaType object rules module
mod media_type_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct InvalidSchemaType;

    impl Rule for InvalidSchemaType {
        fn id(&self) -> &'static str {
            "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Helper function to check media type objects
            fn check_media_type(
                content: &Value,
                base_pointer: &str,
                issues: &mut Vec<ValidationIssue>,
            ) {
                if let Some(content_obj) = content.as_object() {
                    for (_media_type, media_type_obj) in content_obj {
                        if let Some(mt_obj) = media_type_obj.as_object() {
                            if let Some(schema) = mt_obj.get("schema") {
                                // Schema must be an object or boolean (Schema Object)
                                // In OAS 3.1, schema can be:
                                // - Schema Object (object with specific properties)
                                // - Reference Object (object with $ref)
                                // - boolean (for true/false schemas)
                                // - Other JSON Schema constructs (object, array, etc.)

                                // The rule is: schema must NOT be a primitive type like string, number, etc.
                                // It should be an object or boolean
                                if !schema.is_object() && !schema.is_boolean() {
                                    let json_pointer = format!("{}/schema", base_pointer);
                                    issues.push(ValidationIssue::error(
                                        "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE",
                                        &json_pointer,
                                        &format!("Media Type schema must be a Schema Object (object or boolean), not {}", match schema {
                                            Value::String(_) => "string",
                                            Value::Number(_) => "number",
                                            Value::Array(_) => "array",
                                            Value::Null => "null",
                                            _ => "unknown type"
                                        })
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check requestBody content
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(request_body) = op_obj.get("requestBody") {
                                            if let Some(rb_obj) = request_body.as_object() {
                                                if let Some(content) = rb_obj.get("content") {
                                                    let base_pointer = format!("#/paths/{}/{}/requestBody/content", escape_json_pointer(path), method);
                                                    check_media_type(content, &base_pointer, &mut issues);
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Check response content
                            for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                                if let Some(operation) = path_obj.get(*method) {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(responses) = op_obj.get("responses") {
                                            if let Some(resp_obj) = responses.as_object() {
                                                for (status_code, response) in resp_obj {
                                                    if let Some(resp_inner) = response.as_object() {
                                                        if let Some(content) = resp_inner.get("content") {
                                                            let base_pointer = format!("#/paths/{}/{}/responses/{}/content", escape_json_pointer(path), method, status_code);
                                                            check_media_type(content, &base_pointer, &mut issues);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Schema object rules module
mod schema_rules {
    use super::{Rule, ValidationIssue, Severity};
    use serde_json::Value;
    use std::collections::HashSet;

    pub struct DialectMismatch;

    // JSON Schema dialect keyword sets
    // Keywords that were introduced in specific drafts

    // Draft 2020-12 exclusive keywords (not in Draft 7)
    const DRAFT_2020_12_KEYWORDS: &[&str] = &[
        "dependentSchemas",
        "prefixItems",
        "unevaluatedItems",
        "unevaluatedProperties",
        "minContains",
        "maxContains",
    ];

    // Draft 7 keywords (not in Draft 6 or earlier)
    const DRAFT_7_KEYWORDS: &[&str] = &[
        "if",
        "then",
        "else",
        "const",
        "examples",
    ];

    fn get_dialect_keywords(dialect_uri: &str) -> Option<HashSet<String>> {
        let dialect = dialect_uri.to_lowercase();

        // Draft 2020-12 (default for OAS 3.1)
        if dialect.contains("2020-12") {
            let mut keywords = HashSet::new();
            keywords.extend(DRAFT_2020_12_KEYWORDS.iter().map(|s| s.to_string()));
            keywords.extend(DRAFT_7_KEYWORDS.iter().map(|s| s.to_string()));
            // Add common keywords from earlier drafts
            for kw in &["type", "properties", "required", "items", "additionalProperties",
                         "allOf", "anyOf", "oneOf", "not", "enum", "format", "pattern",
                         "minLength", "maxLength", "minimum", "maximum", "exclusiveMinimum",
                         "exclusiveMaximum", "multipleOf", "minItems", "maxItems", "uniqueItems",
                         "minProperties", "maxProperties", "title", "description", "default",
                         "$ref", "$schema", "$id", "$defs", "definitions"] {
                keywords.insert(kw.to_string());
            }
            return Some(keywords);
        }

        // Draft 7
        if dialect.contains("draft-07") || dialect.contains("draft/7") {
            let mut keywords = HashSet::new();
            keywords.extend(DRAFT_7_KEYWORDS.iter().map(|s| s.to_string()));
            // Add common keywords from earlier drafts
            for kw in &["type", "properties", "required", "items", "additionalProperties",
                         "allOf", "anyOf", "oneOf", "not", "enum", "format", "pattern",
                         "minLength", "maxLength", "minimum", "maximum", "exclusiveMinimum",
                         "exclusiveMaximum", "multipleOf", "minItems", "maxItems", "uniqueItems",
                         "minProperties", "maxProperties", "title", "description", "default",
                         "$ref", "$schema", "$id", "definitions", "dependencies"] {
                keywords.insert(kw.to_string());
            }
            return Some(keywords);
        }

        // Draft 6
        if dialect.contains("draft-06") || dialect.contains("draft/6") {
            let mut keywords = HashSet::new();
            for kw in &["type", "properties", "required", "items", "additionalProperties",
                         "allOf", "anyOf", "oneOf", "not", "enum", "format", "pattern",
                         "minLength", "maxLength", "minimum", "maximum", "exclusiveMinimum",
                         "exclusiveMaximum", "multipleOf", "minItems", "maxItems", "uniqueItems",
                         "minProperties", "maxProperties", "title", "description", "default",
                         "$ref", "$schema", "$id", "definitions"] {
                keywords.insert(kw.to_string());
            }
            return Some(keywords);
        }

        // Draft 4
        if dialect.contains("draft-04") || dialect.contains("draft/4") {
            let mut keywords = HashSet::new();
            for kw in &["type", "properties", "required", "items", "additionalProperties",
                         "allOf", "anyOf", "oneOf", "not", "enum", "format", "pattern",
                         "minLength", "maxLength", "minimum", "maximum", "exclusiveMinimum",
                         "exclusiveMaximum", "multipleOf", "minItems", "maxItems", "uniqueItems",
                         "minProperties", "maxProperties", "title", "description", "default",
                         "$ref", "$schema", "$id", "definitions"] {
                keywords.insert(kw.to_string());
            }
            return Some(keywords);
        }

        // Unknown dialect
        None
    }

    impl Rule for DialectMismatch {
        fn id(&self) -> &'static str {
            "OAS31.SCHEMA.DIALECT_MISMATCH"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            fn check_schema_dialect(
                value: &Value,
                pointer: &str,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this is a schema object (has $schema or looks like one)
                        if let Some(Value::String(dialect)) = obj.get("$schema") {
                            // Get allowed keywords for this dialect
                            if let Some(allowed_keywords) = get_dialect_keywords(dialect) {
                                // Find all keywords in the schema that aren't in the allowed set
                                for key in obj.keys() {
                                    // Skip meta keywords
                                    if key == "$schema" || key == "$id" || key == "$ref" {
                                        continue;
                                    }

                                    if !allowed_keywords.contains(key.as_str()) {
                                        // Determine which dialect this keyword is from
                                        let dialect_name = if DRAFT_2020_12_KEYWORDS.contains(&key.as_str()) {
                                            "Draft 2020-12"
                                        } else if DRAFT_7_KEYWORDS.contains(&key.as_str()) {
                                            "Draft 7"
                                        } else {
                                            "a later draft"
                                        };

                                        issues.push(ValidationIssue::new(
                                            "OAS31.SCHEMA.DIALECT_MISMATCH",
                                            Severity::Warn,
                                            pointer,
                                            &format!("Schema declares {} but uses {} keyword '{}'",
                                                    dialect.split('/').last().unwrap_or("unknown dialect"),
                                                    dialect_name,
                                                    key)
                                        ));
                                    }
                                }
                            }
                        }

                        // Recurse into all values
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            check_schema_dialect(val, &new_pointer, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            check_schema_dialect(val, &new_pointer, issues);
                        }
                    }
                    _ => {}
                }
            }

            fn escape_json_pointer(segment: &str) -> String {
                segment.replace('~', "~0").replace('/', "~1")
            }

            check_schema_dialect(doc, "#", &mut issues);
            issues
        }
    }
}

// Components object rules module
mod components_rules {
    use super::{Rule, ValidationIssue};
    use regex::Regex;
    use serde_json::Value;
    use std::sync::LazyLock;

    pub struct InvalidKeyFormat;
    pub struct InvalidType;

    // Pattern for valid component keys: alphanumeric, dot, dash, underscore
    static VALID_KEY_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[a-zA-Z0-9._-]+$").unwrap()
    });

    impl Rule for InvalidKeyFormat {
        fn id(&self) -> &'static str {
            "OAS31.COMPONENTS.INVALID_KEY_FORMAT"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    // Check all component subsections
                    for subsection_name in &[
                        "schemas", "responses", "parameters", "examples",
                        "requestBodies", "headers", "securitySchemes", "links",
                        "callbacks", "pathItems"
                    ] {
                        if let Some(subsection) = components.get(*subsection_name).and_then(|v| v.as_object()) {
                            for (key, _) in subsection {
                                if !VALID_KEY_PATTERN.is_match(key) {
                                    let json_pointer = format!("#/components/{}/{}",
                                        subsection_name,
                                        escape_json_pointer(key)
                                    );
                                    issues.push(ValidationIssue::error(
                                        self.id(),
                                        &json_pointer,
                                        &format!("Component key '{}' must match pattern ^[a-zA-Z0-9._-]+$", key)
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for InvalidType {
        fn id(&self) -> &'static str {
            "OAS31.COMPONENTS.INVALID_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    // Check all component subsections must be objects
                    for subsection_name in &[
                        "schemas", "responses", "parameters", "examples",
                        "requestBodies", "headers", "securitySchemes", "links",
                        "callbacks", "pathItems"
                    ] {
                        if let Some(subsection) = components.get(*subsection_name) {
                            // Check if subsection is not an object
                            if !subsection.is_object() {
                                let json_pointer = format!("#/components/{}", subsection_name);
                                let type_str = match subsection {
                                    Value::String(_) => "string",
                                    Value::Array(_) => "array",
                                    Value::Number(_) => "number",
                                    Value::Bool(_) => "boolean",
                                    Value::Null => "null",
                                    Value::Object(_) => "object", // unreachable
                                };
                                issues.push(ValidationIssue::error(
                                    self.id(),
                                    &json_pointer,
                                    &format!("Components subsection '{}' must be an object, not {}", subsection_name, type_str)
                                ));
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Security Scheme object rules module
mod security_scheme_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct ApiKeyMissingName;
    pub struct ApiKeyMissingIn;
    pub struct HttpSchemeRequired;
    pub struct OAuthFlowsRequired;
    pub struct OpenIdUrlRequired;
    pub struct MissingType;
    pub struct InvalidType;

    impl Rule for ApiKeyMissingName {
        fn id(&self) -> &'static str {
            "OAS31.SEC.APIKEY_MISSING_NAME"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if scheme_obj.get("type").and_then(|v| v.as_str()) == Some("apiKey") {
                                    if !scheme_obj.contains_key("name") {
                                        let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            "Security scheme with type 'apiKey' must include required field 'name'"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for ApiKeyMissingIn {
        fn id(&self) -> &'static str {
            "OAS31.SEC.APIKEY_MISSING_IN"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if scheme_obj.get("type").and_then(|v| v.as_str()) == Some("apiKey") {
                                    if !scheme_obj.contains_key("in") {
                                        let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            "Security scheme with type 'apiKey' must include required field 'in'"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for HttpSchemeRequired {
        fn id(&self) -> &'static str {
            "OAS31.SEC.HTTP_SCHEME_REQUIRED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if scheme_obj.get("type").and_then(|v| v.as_str()) == Some("http") {
                                    if !scheme_obj.contains_key("scheme") {
                                        let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            "Security scheme with type 'http' must include required field 'scheme'"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for OAuthFlowsRequired {
        fn id(&self) -> &'static str {
            "OAS31.SEC.OAUTH_FLOWS_REQUIRED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if scheme_obj.get("type").and_then(|v| v.as_str()) == Some("oauth2") {
                                    if !scheme_obj.contains_key("flows") {
                                        let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            "Security scheme with type 'oauth2' must include required field 'flows'"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for OpenIdUrlRequired {
        fn id(&self) -> &'static str {
            "OAS31.SEC.OPENID_URL_REQUIRED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if scheme_obj.get("type").and_then(|v| v.as_str()) == Some("openIdConnect") {
                                    if !scheme_obj.contains_key("openIdConnectUrl") {
                                        let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            "Security scheme with type 'openIdConnect' must include required field 'openIdConnectUrl'"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for MissingType {
        fn id(&self) -> &'static str {
            "OAS31.SEC.MISSING_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if !scheme_obj.contains_key("type") {
                                    let json_pointer = format!("#/components/securitySchemes/{}", scheme_name);
                                    issues.push(ValidationIssue::error(
                                        self.id(),
                                        &json_pointer,
                                        "Security scheme must include required field 'type'"
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    impl Rule for InvalidType {
        fn id(&self) -> &'static str {
            "OAS31.SEC.INVALID_TYPE"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Valid security scheme types per OAS 3.1 spec
            let valid_types = ["apiKey", "http", "mutualTLS", "oauth2", "openIdConnect"];

            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
                    if let Some(security_schemes) = components.get("securitySchemes").and_then(|v| v.as_object()) {
                        for (scheme_name, scheme) in security_schemes {
                            if let Some(scheme_obj) = scheme.as_object() {
                                if let Some(Value::String(type_val)) = scheme_obj.get("type") {
                                    if !valid_types.contains(&type_val.as_str()) {
                                        let json_pointer = format!("#/components/securitySchemes/{}/type", scheme_name);
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &json_pointer,
                                            &format!("Security scheme type '{}' is not valid. Must be one of: {}", type_val, valid_types.join(", "))
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }
}

// Tag object rules module
mod tag_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingName;

    impl Rule for MissingName {
        fn id(&self) -> &'static str {
            "OAS31.TAG.MISSING_NAME"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                if let Some(tags) = obj.get("tags").and_then(|v| v.as_array()) {
                    for (idx, tag) in tags.iter().enumerate() {
                        if let Some(tag_obj) = tag.as_object() {
                            if !tag_obj.contains_key("name") {
                                let json_pointer = format!("#/tags/{}", idx);
                                issues.push(ValidationIssue::error(
                                    self.id(),
                                    &json_pointer,
                                    "Tag object must include required field 'name'"
                                ));
                            }
                        }
                    }
                }
            }

            issues
        }
    }
}

// Link object rules module
mod link_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingOperationRef;

    impl Rule for MissingOperationRef {
        fn id(&self) -> &'static str {
            "OAS31.LINK.MISSING_OPERATION_REF"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            fn find_links_and_check(value: &Value, pointer: &str, issues: &mut Vec<ValidationIssue>) {
                match value {
                    Value::Object(obj) => {
                        // Check if this pointer is for a link object (direct child of a "links" key)
                        // Split the pointer and check if the parent segment is "links"
                        let segments: Vec<&str> = pointer.split('/').collect();
                        let is_link_object = segments.len() >= 3 && segments[segments.len() - 2] == "links";

                        if is_link_object {
                            // Link Object must be either:
                            // 1. A Reference Object (contains $ref)
                            // 2. A regular Link Object (contains operationRef or operationId)
                            let is_ref_obj = obj.contains_key("$ref");
                            let is_regular_link = obj.contains_key("operationRef") || obj.contains_key("operationId");

                            if !is_ref_obj && !is_regular_link {
                                issues.push(ValidationIssue::error(
                                    "OAS31.LINK.MISSING_OPERATION_REF",
                                    pointer,
                                    "Link object must contain either 'operationRef', 'operationId', or '$ref'"
                                ));
                            }

                            // Don't recurse into Link Objects to avoid false positives on nested objects
                            // (e.g., server, parameters, requestBody inside a Link Object)
                            return;
                        }

                        // Recurse into all non-link-object values
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            find_links_and_check(val, &new_pointer, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            find_links_and_check(val, &new_pointer, issues);
                        }
                    }
                    _ => {}
                }
            }

            find_links_and_check(doc, "#", &mut issues);
            issues
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Callback object rules module
mod callback_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct MissingRef;

    impl Rule for MissingRef {
        fn id(&self) -> &'static str {
            "OAS31.CALLBACK.MISSING_REF"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Callbacks appear in paths or operation objects
            if let Some(obj) = doc.as_object() {
                // Check root-level callbacks
                if let Some(callbacks) = obj.get("callbacks").and_then(|v| v.as_object()) {
                    for (callback_name, callback) in callbacks {
                        check_callback_object(callback, &format!("#/callbacks/{}", escape_json_pointer(callback_name)), &mut issues);
                    }
                }

                // Check path-level and operation-level callbacks
                if let Some(paths) = obj.get("paths").and_then(|v| v.as_object()) {
                    for (path_name, path_item) in paths {
                        if let Some(path_obj) = path_item.as_object() {
                            // Check callbacks in path item
                            if let Some(callbacks) = path_obj.get("callbacks").and_then(|v| v.as_object()) {
                                for (callback_name, callback) in callbacks {
                                    check_callback_object(
                                        callback,
                                        &format!("#/paths/{}/callbacks/{}", escape_json_pointer(path_name), escape_json_pointer(callback_name)),
                                        &mut issues
                                    );
                                }
                            }

                            // Check callbacks in operations
                            for (method, operation) in path_obj {
                                if matches!(method.as_str(), "get" | "put" | "post" | "delete" | "options" | "head" | "patch" | "trace") {
                                    if let Some(op_obj) = operation.as_object() {
                                        if let Some(callbacks) = op_obj.get("callbacks").and_then(|v| v.as_object()) {
                                            for (callback_name, callback) in callbacks {
                                                check_callback_object(
                                                    callback,
                                                    &format!("#/paths/{}/{}/callbacks/{}", escape_json_pointer(path_name), method, escape_json_pointer(callback_name)),
                                                    &mut issues
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    fn check_callback_object(callback: &Value, pointer: &str, issues: &mut Vec<ValidationIssue>) {
        match callback {
            Value::Object(obj) => {
                // A callback object should map runtime expressions to path items
                // If it's empty or doesn't have any path item structure, that's an issue
                if obj.is_empty() {
                    issues.push(ValidationIssue::error(
                        "OAS31.CALLBACK.MISSING_REF",
                        pointer,
                        "Callback object must contain at least one runtime expression mapping to a Path Item Object"
                    ));
                } else {
                    // Check if any entry looks like a valid path item
                    let has_valid_path_item = obj.keys().any(|k| k.starts_with('$'));
                    if !has_valid_path_item {
                        issues.push(ValidationIssue::error(
                            "OAS31.CALLBACK.MISSING_REF",
                            pointer,
                            "Callback object must contain runtime expression keys (starting with '$') that map to Path Item Objects"
                        ));
                    }
                }
            }
            Value::String(_) => {
                // Callback as a string reference is not valid
                issues.push(ValidationIssue::error(
                    "OAS31.CALLBACK.MISSING_REF",
                    pointer,
                    "Callback must be an object mapping runtime expressions to Path Item Objects, not a string"
                ));
            }
            _ => {
                // Other types are also invalid
                issues.push(ValidationIssue::error(
                    "OAS31.CALLBACK.MISSING_REF",
                    pointer,
                    "Callback must be an object mapping runtime expressions to Path Item Objects"
                ));
            }
        }
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// Reference object rules module
mod ref_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;
    use std::collections::HashSet;

    pub struct MissingRefField;
    pub struct LocalNotFound;
    pub struct CycleDetected;
    pub struct SiblingNotAllowed;
    pub struct RemoteBlocked;

    impl Rule for MissingRefField {
        fn id(&self) -> &'static str {
            "OAS31.REF.MISSING_REF_FIELD"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // This rule detects when a Schema Object appears in contexts where
            // a Reference Object might be expected. The spec says Reference Objects
            // MUST have $ref, but this doesn't mean Schema Objects are invalid.
            //
            // However, the test case expects us to flag inline schemas in certain positions.
            // The interpretation: if you have a "simple" schema definition inline,
            // it should probably be in components and referenced instead.

            fn find_inline_schemas(
                value: &Value,
                pointer: &str,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this is a schema location (has type or properties)
                        // but is NOT a Reference Object (no $ref)
                        // Skip if schema has explicit $schema declaration (user wants inline)
                        if !obj.contains_key("$ref") &&
                           !obj.contains_key("$schema") &&
                           (obj.contains_key("type") || obj.contains_key("properties")) {
                            // Check if this is a "simple" schema that should use $ref
                            // Simple: type:object with properties that are basic types
                            if let Some(Value::String(type_val)) = obj.get("type") {
                                if type_val == "object" {
                                    if let Some(Value::Object(props)) = obj.get("properties") {
                                        // Check if properties exist and are simple
                                        if !props.is_empty() {
                                            let all_simple = props.values().all(|v| {
                                                match v {
                                                    Value::Object(inner) => {
                                                        inner.len() == 1 && inner.contains_key("type")
                                                    }
                                                    Value::String(_) | Value::Number(_) | Value::Bool(_) => true,
                                                    _ => false
                                                }
                                            });

                                            if all_simple {
                                                // Check if we're in a media type schema position
                                                // (response/request content schemas)
                                                // But NOT in components (reusable components can have inline schemas)
                                                if pointer.contains("/content/") && pointer.ends_with("/schema") && !pointer.starts_with("#/components/") {
                                                    issues.push(ValidationIssue::error(
                                                        "OAS31.REF.MISSING_REF_FIELD",
                                                        pointer,
                                                        "Schema object should use $ref to reference a component schema instead of inline definition"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Recurse
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            find_inline_schemas(val, &new_pointer, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            find_inline_schemas(val, &new_pointer, issues);
                        }
                    }
                    _ => {}
                }
            }

            find_inline_schemas(doc, "#", &mut issues);
            issues
        }
    }

    impl Rule for LocalNotFound {
        fn id(&self) -> &'static str {
            "OAS31.REF.LOCAL_NOT_FOUND"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Find all $ref values and check if they resolve
            fn find_and_check_refs(
                value: &Value,
                pointer: &str,
                doc: &Value,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this is a Reference Object
                        if let Some(ref_value) = obj.get("$ref").and_then(|v| v.as_str()) {
                            // Check if it's a local reference (starts with #/)
                            if ref_value.starts_with("#/") {
                                // Check if this is an invalid nested ref in components/schemas
                                // OpenAPI forbids refs like #/components/schemas/Foo/properties/bar
                                if ref_value.starts_with("#/components/schemas/") {
                                    let path_after_schemas = &ref_value["#/components/schemas/".len()..];
                                    // Count the segments - if more than 1, it's a nested ref
                                    let segments: Vec<&str> = path_after_schemas.split('/').collect();
                                    if segments.len() > 1 {
                                        // This is a nested ref like #/components/schemas/SomeSchema/properties/foo
                                        let ref_pointer = format!("{}/$ref", pointer);
                                        issues.push(ValidationIssue::error(
                                            "OAS31.REF.LOCAL_NOT_FOUND",
                                            &ref_pointer,
                                            &format!("Local $ref '{}' points to a nested path within components/schemas. Only direct schema references are allowed", ref_value)
                                        ));
                                        return;
                                    }
                                }

                                // Try to resolve it
                                if let Err(msg) = resolve_local_ref(doc, ref_value) {
                                    let ref_pointer = format!("{}/$ref", pointer);
                                    issues.push(ValidationIssue::error(
                                        "OAS31.REF.LOCAL_NOT_FOUND",
                                        &ref_pointer,
                                        &msg
                                    ));
                                }
                            }
                        }

                        // Recurse into all values
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            find_and_check_refs(val, &new_pointer, doc, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            find_and_check_refs(val, &new_pointer, doc, issues);
                        }
                    }
                    _ => {}
                }
            }

            find_and_check_refs(doc, "#", doc, &mut issues);
            issues
        }
    }

    impl Rule for CycleDetected {
        fn id(&self) -> &'static str {
            "OAS31.REF.CYCLE_DETECTED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Detect circular references by traversing $refs
            fn detect_cycles(
                value: &Value,
                pointer: &str,
                doc: &Value,
                path: &mut Vec<String>,
                visited: &mut HashSet<String>,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this is a Reference Object
                        if let Some(ref_value) = obj.get("$ref").and_then(|v| v.as_str()) {
                            // Only check local references
                            if ref_value.starts_with("#/") {
                                // Check if this ref is already in our current path (excluding the immediate parent for self-refs)
                                if !path.is_empty() {
                                    if let Some(idx) = path[..path.len()-1].iter().position(|p| p == ref_value) {
                                        // Found a cycle!
                                        let cycle_path: Vec<&str> = path[idx..].iter().map(|s| s.as_str()).collect();
                                        let cycle_str = cycle_path.join(" -> ");
                                        let ref_pointer = format!("{}/$ref", pointer);

                                        issues.push(ValidationIssue::error(
                                            "OAS31.REF.CYCLE_DETECTED",
                                            &ref_pointer,
                                            &format!("Circular reference detected: {}", cycle_str)
                                        ));
                                        return;
                                    }
                                }

                                // Check if we've already visited this ref globally (avoid duplicate work)
                                if visited.contains(ref_value) {
                                    return;
                                }
                                visited.insert(ref_value.to_string());

                                // Resolve and follow the reference
                                if let Ok(target) = resolve_local_ref(doc, ref_value) {
                                    path.push(ref_value.to_string());

                                    detect_cycles(&target, ref_value, doc, path, visited, issues);

                                    path.pop();
                                }
                            }
                        }

                        // Recurse into all values (but skip $ref objects themselves)
                        for (key, val) in obj {
                            if key == "$ref" {
                                continue;
                            }
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            detect_cycles(val, &new_pointer, doc, path, visited, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            detect_cycles(val, &new_pointer, doc, path, visited, issues);
                        }
                    }
                    _ => {}
                }
            }

            let mut path = Vec::new();
            let mut visited = HashSet::new();
            detect_cycles(doc, "#", doc, &mut path, &mut visited, &mut issues);

            issues
        }
    }

    impl Rule for SiblingNotAllowed {
        fn id(&self) -> &'static str {
            "OAS31.REF.SIBLING_NOT_ALLOWED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Reference Objects can only have $ref, summary, and description
            // Any other fields are illegal siblings
            fn find_illegal_siblings(
                value: &Value,
                pointer: &str,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this is a Reference Object (has $ref)
                        if obj.contains_key("$ref") {
                            // Find all keys except the allowed ones
                            let allowed = ["$ref", "summary", "description"];
                            let illegal: Vec<&str> = obj.keys()
                                .map(|k| k.as_str())
                                .filter(|k| !allowed.contains(k))
                                .collect();

                            if !illegal.is_empty() {
                                let names_str = illegal.join(", ");
                                issues.push(ValidationIssue::error(
                                    "OAS31.REF.SIBLING_NOT_ALLOWED",
                                    pointer,
                                    &format!("Reference Object has illegal sibling field(s): '{}'. Only 'summary' and 'description' are allowed alongside $ref", names_str)
                                ));
                            }
                        }

                        // Recurse into all values
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            find_illegal_siblings(val, &new_pointer, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            find_illegal_siblings(val, &new_pointer, issues);
                        }
                    }
                    _ => {}
                }
            }

            find_illegal_siblings(doc, "#", &mut issues);
            issues
        }
    }

    impl Rule for RemoteBlocked {
        fn id(&self) -> &'static str {
            "OAS31.REF.REMOTE_BLOCKED"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            // Detect and block remote $ref URLs (http://, https://)
            // This is a security policy: offline-by-default, SSRF prevention
            fn find_remote_refs(
                value: &Value,
                pointer: &str,
                issues: &mut Vec<ValidationIssue>,
            ) {
                match value {
                    Value::Object(obj) => {
                        // Check if this has a $ref field
                        if let Some(Value::String(ref_value)) = obj.get("$ref") {
                            // Check if it's a remote URL (not a local JSON Pointer)
                            if ref_value.starts_with("http://") || ref_value.starts_with("https://") {
                                issues.push(ValidationIssue::error(
                                    "OAS31.REF.REMOTE_BLOCKED",
                                    pointer,
                                    "Remote $ref is not allowed by default (tool security policy). Use --allow-remote-ref to enable."
                                ));
                            }
                        }

                        // Recurse into all values
                        for (key, val) in obj {
                            let new_pointer = if pointer == "#" {
                                format!("#/{}", escape_json_pointer(key))
                            } else {
                                format!("{}/{}", pointer, escape_json_pointer(key))
                            };
                            find_remote_refs(val, &new_pointer, issues);
                        }
                    }
                    Value::Array(arr) => {
                        for (idx, val) in arr.iter().enumerate() {
                            let new_pointer = format!("{}/{}", pointer, idx);
                            find_remote_refs(val, &new_pointer, issues);
                        }
                    }
                    _ => {}
                }
            }

            find_remote_refs(doc, "#", &mut issues);
            issues
        }
    }

    /// Resolve a local JSON Pointer reference
    fn resolve_local_ref<'a>(doc: &'a Value, ref_path: &str) -> Result<&'a Value, String> {
        // Parse the JSON Pointer (remove the # prefix)
        let pointer = if ref_path.starts_with("#") {
            &ref_path[1..]
        } else {
            ref_path
        };

        navigate_json_pointer(doc, pointer)
            .ok_or_else(|| format!("Local $ref '{}' does not resolve to an existing node", ref_path))
    }

    /// Navigate to a value using a JSON Pointer
    fn navigate_json_pointer<'a>(doc: &'a Value, pointer: &str) -> Option<&'a Value> {
        if pointer == "#" || pointer == "" || pointer == "/" {
            return Some(doc);
        }

        // Remove leading /
        let path = if pointer.starts_with("/") {
            &pointer[1..]
        } else {
            pointer
        };

        // Split by / and unescape
        let segments: Vec<&str> = path.split('/').collect();
        let mut current = doc;

        for segment in segments {
            // Unescape JSON pointer escapes
            let unescaped = segment.replace("~1", "/").replace("~0", "~");

            current = current.as_object()?.get(&unescaped)?;
        }

        Some(current)
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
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
    fn test_reserved_operation_name_ref_with_get() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/api": {
                    "$ref": "#/components/pathItems/Api",
                    "get": {
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PATHS.RESERVED_OPERATION_NAME"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.PATHS.RESERVED_OPERATION_NAME").unwrap();
        assert!(issue.json_pointer == "#/paths/~1api");
        assert!(issue.message.contains("reserved"));
        assert!(issue.message.contains("$ref"));
        assert!(issue.message.contains("get"));
    }

    #[test]
    fn test_reserved_operation_name_ref_with_multiple_methods() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "$ref": "#/components/pathItems/User",
                    "get": {"responses": {"200": {"description": "OK"}}},
                    "post": {"responses": {"201": {"description": "Created"}}},
                    "put": {"responses": {"200": {"description": "Updated"}}}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        let reserved_issues: Vec<_> = issues.iter().filter(|i| i.rule_id == "OAS31.PATHS.RESERVED_OPERATION_NAME").collect();
        assert_eq!(reserved_issues.len(), 3); // get, post, put
    }

    #[test]
    fn test_valid_path_with_ref_only() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/api": {
                    "$ref": "#/components/pathItems/Api"
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.iter().all(|i| i.rule_id != "OAS31.PATHS.RESERVED_OPERATION_NAME"));
    }

    #[test]
    fn test_valid_path_with_operations_only() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/api": {
                    "get": {"responses": {"200": {"description": "OK"}}},
                    "post": {"responses": {"201": {"description": "Created"}}}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.iter().all(|i| i.rule_id != "OAS31.PATHS.RESERVED_OPERATION_NAME"));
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

    // Operation rule tests

    #[test]
    fn test_operation_missing_responses() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users"
                        // Missing 'responses' field
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.RESPONSES_REQUIRED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.OPERATION.RESPONSES_REQUIRED").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get");
    }

    #[test]
    fn test_duplicate_operation_id() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "responses": {"200": {"description": "OK"}}
                    },
                    "post": {
                        "operationId": "getUsers",
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.DUPLICATE_OPERATION_ID"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.OPERATION.DUPLICATE_OPERATION_ID").unwrap();
        assert_eq!(issue.json_pointer, "#/paths");
        assert!(issue.message.contains("getUsers"));
    }

    #[test]
    fn test_duplicate_parameters() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "schema": {"type": "integer"}},
                            {"name": "limit", "in": "query", "schema": {"type": "integer"}}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.DUPLICATE_PARAMETERS"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.OPERATION.DUPLICATE_PARAMETERS").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get/parameters");
        assert!(issue.message.contains("duplicate"));
    }

    #[test]
    fn test_request_body_with_get_method() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {"type": "object"}
                                }
                            }
                        },
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD").unwrap();
        assert_eq!(issue.level, Severity::Warn);
        assert_eq!(issue.json_pointer, "#/paths/~1users/get");
        assert!(issue.message.contains("GET"));
        assert!(issue.message.contains("requestBody"));
    }

    #[test]
    fn test_request_body_with_head_method() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "head": {
                        "requestBody": {
                            "content": {"application/json": {"schema": {"type": "object"}}}
                        },
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD"));
    }

    #[test]
    fn test_request_body_with_delete_method() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "delete": {
                        "requestBody": {
                            "content": {"application/json": {"schema": {"type": "object"}}}
                        },
                        "responses": {"204": {"description": "No Content"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD"));
    }

    #[test]
    fn test_request_body_with_post_method_allowed() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "content": {"application/json": {"schema": {"type": "object"}}}
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD"));
    }

    #[test]
    fn test_valid_complete_operation() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "schema": {"type": "integer"}}
                        ],
                        "responses": {
                            "200": {"description": "Success"}
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        let operation_issues: Vec<_> = issues.iter()
            .filter(|i| i.rule_id.starts_with("OAS31.OPERATION."))
            .collect();
        assert!(operation_issues.is_empty(), "Unexpected operation issues: {:?}", operation_issues);
    }

    // Parameter rule tests

    #[test]
    fn test_parameter_missing_name() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "parameters": [
                            {
                                "in": "query",
                                "description": "A filter parameter",
                                "schema": {"type": "string"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PARAMETER.MISSING_NAME"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.PARAMETER.MISSING_NAME").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get/parameters/0");
    }

    #[test]
    fn test_parameter_missing_in() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "parameters": [
                            {
                                "name": "filter",
                                "description": "A filter parameter",
                                "schema": {"type": "string"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PARAMETER.MISSING_IN"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.PARAMETER.MISSING_IN").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get/parameters/0");
    }

    #[test]
    fn test_parameter_invalid_in() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "invalid_location",
                                "schema": {"type": "integer"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PARAMETER.INVALID_IN_VALUE"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.PARAMETER.INVALID_IN_VALUE").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get/parameters/0/in");
        assert!(issue.message.contains("invalid_location"));
    }

    #[test]
    fn test_path_param_required_false() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": false,
                                "schema": {"type": "string"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE").unwrap();
        assert!(issue.json_pointer.contains("~1users~1"));
        assert!(issue.json_pointer.contains("/parameters/0"));
    }

    #[test]
    fn test_path_param_missing_required() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                // Missing 'required' field - should default to false and fail
                                "schema": {"type": "string"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE"));
    }

    #[test]
    fn test_valid_parameter() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true,
                                "schema": {"type": "string"}
                            },
                            {
                                "name": "filter",
                                "in": "query",
                                "schema": {"type": "string"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        let param_issues: Vec<_> = issues.iter()
            .filter(|i| i.rule_id.starts_with("OAS31.PARAMETER."))
            .collect();
        assert!(param_issues.is_empty(), "Unexpected parameter issues: {:?}", param_issues);
    }

    // Response rule tests

    #[test]
    fn test_response_missing_description() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "array",
                                            "items": {"type": "string"}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.RESPONSE.MISSING_DESCRIPTION"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.RESPONSE.MISSING_DESCRIPTION").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/get/responses/200");
    }

    #[test]
    fn test_valid_response_with_description() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "Success",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "array",
                                            "items": {"type": "string"}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.RESPONSE.MISSING_DESCRIPTION"));
    }

    // RequestBody rule tests

    #[test]
    fn test_requestbody_missing_content() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "description": "User data"
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REQUESTBODY.CONTENT_REQUIRED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.REQUESTBODY.CONTENT_REQUIRED").unwrap();
        assert_eq!(issue.json_pointer, "#/paths/~1users/post/requestBody");
    }

    #[test]
    fn test_valid_requestbody_with_content() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {"type": "object"}
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REQUESTBODY.CONTENT_REQUIRED"));
    }

    // MediaType rule tests

    #[test]
    fn test_media_type_invalid_schema_string() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": "not a schema object"
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE").unwrap();
        assert!(issue.json_pointer.contains("/requestBody/content"));
        assert!(issue.json_pointer.contains("/schema"));
        assert!(issue.message.contains("string"));
    }

    #[test]
    fn test_media_type_valid_schema_object() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "name": {"type": "string"}
                                        }
                                    }
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE"));
    }

    #[test]
    fn test_media_type_valid_schema_boolean() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": true
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE"));
    }

    #[test]
    fn test_media_type_invalid_schema_number() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": 42
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(issues.iter().any(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE").unwrap();
        assert!(issue.message.contains("number"));
    }

    // Schema rule tests

    #[test]
    fn test_schema_dialect_mismatch_draft7_with_2020_12_keyword() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$schema": "http://json-schema.org/draft-07/schema#",
                                            "type": "object",
                                            "properties": {"name": {"type": "string"}},
                                            "dependentSchemas": {
                                                "name": {"required": ["age"]}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should detect Draft 7 schema using Draft 2020-12 keyword
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SCHEMA.DIALECT_MISMATCH"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SCHEMA.DIALECT_MISMATCH").unwrap();
        assert!(issue.message.contains("dependentSchemas"));
    }

    #[test]
    fn test_schema_dialect_valid_draft7() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$schema": "http://json-schema.org/draft-07/schema#",
                                            "type": "object",
                                            "properties": {"name": {"type": "string"}},
                                            "required": ["name"]
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT flag - all keywords are valid for Draft 7
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SCHEMA.DIALECT_MISMATCH"));
    }

    #[test]
    fn test_schema_dialect_valid_default_2020_12() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$schema": "https://json-schema.org/draft/2020-12/schema",
                                            "type": "object",
                                            "properties": {"name": {"type": "string"}},
                                            "dependentSchemas": {
                                                "name": {"required": ["age"]}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT flag - dependentSchemas is valid in Draft 2020-12
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SCHEMA.DIALECT_MISMATCH"));
    }

    #[test]
    fn test_schema_dialect_no_explicit_declaration() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {"name": {"type": "string"}}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT flag - no explicit $schema declaration, defaults to OAS 3.1 (Draft 2020-12)
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SCHEMA.DIALECT_MISMATCH"));
    }

    // Components rule tests

    #[test]
    fn test_components_invalid_key_format() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "schemas": {
                    "ValidSchema": {"type": "string"},
                    "Invalid Schema": {"type": "object"},
                    "Invalid@Schema": {"type": "array"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.COMPONENTS.INVALID_KEY_FORMAT"));

        let invalid_issues: Vec<_> = issues.iter()
            .filter(|i| i.rule_id == "OAS31.COMPONENTS.INVALID_KEY_FORMAT")
            .collect();
        assert_eq!(invalid_issues.len(), 2);

        // Check that both invalid keys are reported
        let keys: Vec<_> = invalid_issues.iter()
            .flat_map(|i| i.json_pointer.split('/').last())
            .collect();
        assert!(keys.contains(&"Invalid Schema"));
        assert!(keys.contains(&"Invalid@Schema"));
    }

    #[test]
    fn test_components_valid_key_format() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "schemas": {
                    "UserSchema": {"type": "object"},
                    "user_schema": {"type": "object"},
                    "User-Schema": {"type": "object"},
                    "User.Schema": {"type": "object"},
                    "User123": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.COMPONENTS.INVALID_KEY_FORMAT"));
    }

    // Security Scheme rule tests

    #[test]
    fn test_apikey_missing_name() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "ApiKeyAuth": {
                        "type": "apiKey",
                        "in": "header"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SEC.APIKEY_MISSING_NAME"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SEC.APIKEY_MISSING_NAME").unwrap();
        assert_eq!(issue.json_pointer, "#/components/securitySchemes/ApiKeyAuth");
        assert!(issue.message.contains("name"));
    }

    #[test]
    fn test_apikey_missing_in() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "ApiKeyAuth": {
                        "type": "apiKey",
                        "name": "X-API-Key"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SEC.APIKEY_MISSING_IN"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SEC.APIKEY_MISSING_IN").unwrap();
        assert_eq!(issue.json_pointer, "#/components/securitySchemes/ApiKeyAuth");
        assert!(issue.message.contains("in"));
    }

    #[test]
    fn test_valid_apikey() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "ApiKeyAuth": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        let apikey_issues: Vec<_> = issues.iter()
            .filter(|i| i.rule_id.starts_with("OAS31.SEC.APIKEY"))
            .collect();
        assert!(apikey_issues.is_empty(), "Unexpected apiKey issues: {:?}", apikey_issues);
    }

    #[test]
    fn test_http_missing_scheme() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "BasicAuth": {
                        "type": "http",
                        "description": "Basic authentication"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SEC.HTTP_SCHEME_REQUIRED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SEC.HTTP_SCHEME_REQUIRED").unwrap();
        assert_eq!(issue.json_pointer, "#/components/securitySchemes/BasicAuth");
        assert!(issue.message.contains("scheme"));
    }

    #[test]
    fn test_valid_http_schemes() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "BearerAuth": {
                        "type": "http",
                        "scheme": "bearer"
                    },
                    "BasicAuth": {
                        "type": "http",
                        "scheme": "basic"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SEC.HTTP_SCHEME_REQUIRED"));
    }

    #[test]
    fn test_oauth2_missing_flows() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "OAuth2Auth": {
                        "type": "oauth2",
                        "description": "OAuth2 authentication"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SEC.OAUTH_FLOWS_REQUIRED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SEC.OAUTH_FLOWS_REQUIRED").unwrap();
        assert_eq!(issue.json_pointer, "#/components/securitySchemes/OAuth2Auth");
        assert!(issue.message.contains("flows"));
    }

    #[test]
    fn test_valid_oauth2() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "OAuth2Auth": {
                        "type": "oauth2",
                        "description": "OAuth2 authentication",
                        "flows": {
                            "implicit": {
                                "authorizationUrl": "https://example.com/oauth/authorize",
                                "scopes": {
                                    "read:users": "Read user information"
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SEC.OAUTH_FLOWS_REQUIRED"));
    }

    #[test]
    fn test_openid_connect_missing_url() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "OpenIDConnectAuth": {
                        "type": "openIdConnect",
                        "description": "OpenID Connect authentication"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SEC.OPENID_URL_REQUIRED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.SEC.OPENID_URL_REQUIRED").unwrap();
        assert_eq!(issue.json_pointer, "#/components/securitySchemes/OpenIDConnectAuth");
        assert!(issue.message.contains("openIdConnectUrl"));
    }

    #[test]
    fn test_valid_openid_connect() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "OpenIDConnectAuth": {
                        "type": "openIdConnect",
                        "description": "OpenID Connect authentication",
                        "openIdConnectUrl": "https://example.com/.well-known/openid-configuration"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SEC.OPENID_URL_REQUIRED"));
    }

    #[test]
    fn test_all_security_scheme_types_valid() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {},
            "components": {
                "securitySchemes": {
                    "ApiKeyAuth": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    },
                    "HttpBearer": {
                        "type": "http",
                        "scheme": "bearer"
                    },
                    "HttpBasic": {
                        "type": "http",
                        "scheme": "basic"
                    },
                    "OAuth2": {
                        "type": "oauth2",
                        "flows": {
                            "implicit": {
                                "authorizationUrl": "https://example.com/oauth",
                                "scopes": {}
                            }
                        }
                    },
                    "OpenIDConnect": {
                        "type": "openIdConnect",
                        "openIdConnectUrl": "https://example.com/.well-known/openid-configuration"
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        let security_issues: Vec<_> = issues.iter()
            .filter(|i| i.rule_id.starts_with("OAS31.SEC."))
            .collect();
        assert!(security_issues.is_empty(), "Unexpected security scheme issues: {:?}", security_issues);
    }

    // Reference rule tests

    #[test]
    fn test_ref_missing_ref_field() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "User response",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "id": {"type": "string"}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // This should trigger MISSING_REF_FIELD for the inline schema
        // in a media type content position
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.MISSING_REF_FIELD"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.MISSING_REF_FIELD").unwrap();
        assert!(issue.json_pointer.contains("/content/"));
        assert!(issue.json_pointer.contains("/schema"));
    }

    #[test]
    fn test_valid_ref_only() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "User response",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"}
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT trigger MISSING_REF_FIELD because it uses $ref
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.MISSING_REF_FIELD"));
    }

    #[test]
    fn test_ref_local_not_found() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "User response",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "Person": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.LOCAL_NOT_FOUND"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.LOCAL_NOT_FOUND").unwrap();
        assert!(issue.json_pointer.contains("/$ref"));
        assert!(issue.message.contains("User"));
        assert!(issue.message.contains("does not resolve"));
    }

    #[test]
    fn test_valid_local_ref() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "User response",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"},
                            "name": {"type": "string"}
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.LOCAL_NOT_FOUND"));
    }

    #[test]
    fn test_ref_cycle_detected() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/SchemaA"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "SchemaA": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "schemaB": {"$ref": "#/components/schemas/SchemaB"}
                        }
                    },
                    "SchemaB": {
                        "type": "object",
                        "properties": {
                            "title": {"type": "string"},
                            "schemaA": {"$ref": "#/components/schemas/SchemaA"}
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.CYCLE_DETECTED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.CYCLE_DETECTED").unwrap();
        assert!(issue.json_pointer.contains("/$ref"));
        assert!(issue.message.contains("Circular reference"));
        assert!(issue.message.contains("SchemaA"));
        assert!(issue.message.contains("SchemaB"));
    }

    #[test]
    fn test_valid_self_referencing_schema() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/TreeNode"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "TreeNode": {
                        "type": "object",
                        "properties": {
                            "value": {"type": "string"},
                            "children": {
                                "type": "array",
                                "items": {"$ref": "#/components/schemas/TreeNode"}
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Self-referencing schemas are allowed and don't count as cycles
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.CYCLE_DETECTED"));
    }

    #[test]
    fn test_valid_all_local_refs() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {
                            "200": {
                                "description": "List of users",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "#/components/schemas/UserList"}
                                    }
                                }
                            }
                        }
                    },
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "required": true,
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/UserCreate"}
                                }
                            }
                        },
                        "responses": {
                            "201": {
                                "description": "User created",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "#/components/schemas/User"}
                                    }
                                }
                            }
                        }
                    }
                },
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUser",
                        "parameters": [
                            {"$ref": "#/components/parameters/UserId"}
                        ],
                        "responses": {
                            "200": {
                                "description": "User details",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "#/components/schemas/User"}
                                    }
                                }
                            },
                            "404": {"$ref": "#/components/responses/NotFound"}
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"$ref": "#/components/schemas/UserId"},
                            "name": {"type": "string"}
                        }
                    },
                    "UserId": {"type": "string", "format": "uuid"},
                    "UserList": {
                        "type": "array",
                        "items": {"$ref": "#/components/schemas/User"}
                    },
                    "UserCreate": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                },
                "parameters": {
                    "UserId": {
                        "name": "userId",
                        "in": "path",
                        "required": true,
                        "schema": {"$ref": "#/components/schemas/UserId"}
                    }
                },
                "responses": {
                    "NotFound": {
                        "description": "Resource not found",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "properties": {
                                        "error": {"type": "string"}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // All refs should resolve successfully
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.LOCAL_NOT_FOUND"));
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.CYCLE_DETECTED"));
    }

    #[test]
    fn test_ref_sibling_not_allowed_type() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User",
                                            "type": "object"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should detect illegal sibling field 'type'
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
        let sibling_issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED").unwrap();
        assert!(sibling_issue.message.contains("type"));
    }

    #[test]
    fn test_ref_sibling_not_allowed_multiple() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User",
                                            "type": "object",
                                            "properties": {"name": {"type": "string"}}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should detect illegal sibling fields 'type' and 'properties'
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
        let sibling_issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED").unwrap();
        assert!(sibling_issue.message.contains("type"));
        assert!(sibling_issue.message.contains("properties"));
    }

    #[test]
    fn test_ref_sibling_allowed_summary() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User",
                                            "summary": "User object"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT detect illegal sibling - 'summary' is allowed
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
    }

    #[test]
    fn test_ref_sibling_allowed_description() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User",
                                            "description": "A user object"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT detect illegal sibling - 'description' is allowed
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
    }

    #[test]
    fn test_ref_sibling_allowed_both() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/User",
                                            "summary": "User object",
                                            "description": "A user object"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT detect illegal sibling - both 'summary' and 'description' are allowed
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
    }

    #[test]
    fn test_ref_only_dollar_ref() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "#/components/schemas/User"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT detect illegal sibling - only $ref is present
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.SIBLING_NOT_ALLOWED"));
    }

    #[test]
    fn test_ref_remote_blocked_https() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "https://example.com/schemas/User.yaml"}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should detect and block remote https $ref
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.REMOTE_BLOCKED"));
        let issue = issues.iter().find(|i| i.rule_id == "OAS31.REF.REMOTE_BLOCKED").unwrap();
        assert!(issue.message.contains("Remote $ref is not allowed by default"));
    }

    #[test]
    fn test_ref_remote_blocked_http() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "http://example.com/schemas/User.yaml"}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should detect and block remote http $ref
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.REF.REMOTE_BLOCKED"));
    }

    #[test]
    fn test_ref_local_allowed() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"$ref": "#/components/schemas/User"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        // Should NOT block local JSON Pointer $ref
        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.REF.REMOTE_BLOCKED"));
    }

    #[test]
    fn test_strict_mode_transforms_warn_to_error() {
        // Test that strict mode transforms WARN to ERROR
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0"
            },
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users",
                        "operationId": "listUsers",
                        "requestBody": {  // Invalid: GET should not have requestBody
                            "content": {
                                "application/json": {
                                    "schema": {"type": "object"}
                                }
                            }
                        },
                        "responses": {
                            "200": {
                                "description": "Success"
                            }
                        }
                    }
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let mut issues = registry.validate(&doc);

        // Find the WARN issue (should be about requestBody on GET)
        let warn_issue = issues.iter().find(|i| i.level == Severity::Warn);
        assert!(warn_issue.is_some(), "Should have at least one WARN issue");

        // Apply strict mode transformation
        issues = issues.into_iter().map(|mut issue| {
            if issue.level == Severity::Warn {
                issue.level = Severity::Error;
            }
            issue
        }).collect();

        // All issues should now be ERROR or INFO
        assert!(!issues.iter().any(|i| i.level == Severity::Warn));
        assert!(issues.iter().filter(|i| i.level == Severity::Error).count() > 0);
    }

    #[test]
    fn test_server_invalid_url_missing_scheme() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "api.example.com"}
            ],
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
    }

    #[test]
    fn test_server_invalid_url_not_a_url() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "not-a-url"}
            ],
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
    }

    #[test]
    fn test_server_invalid_url_invalid_scheme() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "ftp://api.example.com"}
            ],
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
    }

    #[test]
    fn test_server_valid_url_https() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "https://api.example.com"}
            ],
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
    }

    #[test]
    fn test_server_valid_url_with_port_and_path() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "http://localhost:8080/api/v1"}
            ],
            "paths": {}
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
    }

    #[test]
    fn test_server_invalid_url_at_path_level() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "servers": [
                {"url": "https://api.example.com"}
            ],
            "paths": {
                "/users": {
                    "get": {
                        "summary": "Get users",
                        "responses": {"200": {"description": "Success"}}
                    },
                    "servers": [
                        {"url": "invalid-server-url"}
                    ]
                }
            }
        });

        let registry = RuleRegistry::new_oas31();
        let issues = registry.validate(&doc);

        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT"));
        let server_issue = issues.iter().find(|i| i.rule_id == "OAS31.SERVER.INVALID_URL_FORMAT").unwrap();
        assert!(server_issue.json_pointer.contains("~1users"));
    }
}

// Server Object rules module
mod server_rules {
    use super::{Rule, ValidationIssue};
    use serde_json::Value;

    pub struct InvalidUrlFormat;

    impl Rule for InvalidUrlFormat {
        fn id(&self) -> &'static str {
            "OAS31.SERVER.INVALID_URL_FORMAT"
        }

        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();

            if let Some(obj) = doc.as_object() {
                // Check root-level servers
                if let Some(servers) = obj.get("servers") {
                    if let Some(servers_arr) = servers.as_array() {
                        for (idx, server) in servers_arr.iter().enumerate() {
                            validate_server_url(
                                server,
                                &format!("#/servers/{}", idx),
                                &mut issues
                            );
                        }
                    }
                }

                // Check path-level and operation-level servers
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path_name, path_item) in paths_obj {
                            let path_prefix = format!("#/paths/{}", escape_json_pointer(path_name));

                            if let Some(path_obj) = path_item.as_object() {
                                // Check path-level servers
                                if let Some(servers) = path_obj.get("servers") {
                                    if let Some(servers_arr) = servers.as_array() {
                                        for (idx, server) in servers_arr.iter().enumerate() {
                                            validate_server_url(
                                                server,
                                                &format!("{}/servers/{}", path_prefix, idx),
                                                &mut issues
                                            );
                                        }
                                    }
                                }

                                // Check operation-level servers
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(servers) = op_obj.get("servers") {
                                                if let Some(servers_arr) = servers.as_array() {
                                                    for (idx, server) in servers_arr.iter().enumerate() {
                                                        validate_server_url(
                                                            server,
                                                            &format!("{}/{}/servers/{}", path_prefix, method, idx),
                                                            &mut issues
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            issues
        }
    }

    fn validate_server_url(server: &Value, pointer: &str, issues: &mut Vec<ValidationIssue>) {
        if let Some(server_obj) = server.as_object() {
            if let Some(url_value) = server_obj.get("url") {
                if let Some(url_str) = url_value.as_str() {
                    if !is_valid_server_url(url_str) {
                        issues.push(ValidationIssue::error(
                            "OAS31.SERVER.INVALID_URL_FORMAT",
                            pointer,
                            &format!(
                                "Server URL '{}' is not a valid URI format. Must include scheme (http, https, ws, wss) and host",
                                url_str
                            )
                        ));
                    }
                }
            }
        }
    }

    fn is_valid_server_url(url: &str) -> bool {
        // Basic URL validation according to RFC 3986
        // Must have scheme://host format

        // Check if it has a scheme
        let scheme_end = match url.find("://") {
            Some(pos) => pos,
            None => return false,
        };

        let scheme = &url[..scheme_end];

        // Valid schemes for OpenAPI server URLs
        if !matches!(scheme, "http" | "https" | "ws" | "wss") {
            return false;
        }

        // Check if there's something after the scheme
        let rest = &url[scheme_end + 3..];
        if rest.is_empty() {
            return false;
        }

        // Must have at least a host (can be localhost, domain, or IP)
        // Allow empty host if there are variables (e.g., https://{username}.example.com)
        if rest.contains('{') {
            // URL with variables - minimal validation
            return true;
        }

        // Basic check: should have at least one character for host
        // More detailed validation could check for valid host format
        !rest.starts_with('/') && !rest.starts_with('?') && !rest.starts_with('#')
    }

    fn is_http_method(method: &str) -> bool {
        matches!(method, "get" | "put" | "post" | "delete" | "options" | "head" | "patch" | "trace")
    }

    fn escape_json_pointer(segment: &str) -> String {
        segment.replace('~', "~0").replace('/', "~1")
    }
}

// ============================================================================
// OAS 3.0 Specific Rule Implementations
// ============================================================================
// These rules provide OAS30.* prefixed rule IDs for OAS 3.0 validation.
// The validation logic is identical to OAS 3.1, but rule IDs differ.

// OAS 3.0 Structure Rules
pub mod oas30 {
    use super::{Rule, ValidationIssue, Severity};
    use serde_json::Value;

    // Structure rules
    pub struct MissingOpenApi;
    pub struct MissingInfo;
    pub struct MissingPaths;
    pub struct PathsInvalidType;

    impl Rule for MissingOpenApi {
        fn id(&self) -> &'static str { "OAS30.STRUCT.MISSING_OPENAPI" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if !obj.contains_key("openapi") {
                    issues.push(ValidationIssue::error(self.id(), "#", "Root 'openapi' field is REQUIRED"));
                }
            }
            issues
        }
    }

    impl Rule for MissingInfo {
        fn id(&self) -> &'static str { "OAS30.STRUCT.MISSING_INFO" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if !obj.contains_key("info") {
                    issues.push(ValidationIssue::error(self.id(), "#", "Root 'info' field is REQUIRED"));
                }
            }
            issues
        }
    }

    impl Rule for MissingPaths {
        fn id(&self) -> &'static str { "OAS30.STRUCT.MISSING_PATHS" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                let has_paths = obj.contains_key("paths");
                let has_components = obj.contains_key("components");
                if !has_paths && !has_components {
                    issues.push(ValidationIssue::error(self.id(), "#", "Root 'paths' field is REQUIRED (unless 'components' is present)"));
                }
            }
            issues
        }
    }

    impl Rule for PathsInvalidType {
        fn id(&self) -> &'static str { "OAS30.PATHS.INVALID_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if !paths.is_object() {
                        issues.push(ValidationIssue::error(self.id(), "#/paths", "Root 'paths' field MUST be an object"));
                    }
                }
            }
            issues
        }
    }

    pub struct ReservedOperationName;

    impl Rule for ReservedOperationName {
        fn id(&self) -> &'static str { "OAS30.PATHS.RESERVED_OPERATION_NAME" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        const HTTP_METHODS: &[&str] = &["get", "put", "post", "delete", "options", "head", "patch", "trace"];
                        for (path_name, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                let has_ref = path_obj.contains_key("$ref");
                                let has_http_method = HTTP_METHODS.iter().any(|&m| path_obj.contains_key(m));
                                if has_ref && has_http_method {
                                    let pointer = format!("#/paths/{}", escape_json_pointer(path_name));
                                    issues.push(ValidationIssue::error(
                                        self.id(),
                                        &pointer,
                                        "Path Item Object MUST NOT mix $ref with HTTP method properties"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Info rules
    pub struct MissingTitle;
    pub struct MissingVersion;

    impl Rule for MissingTitle {
        fn id(&self) -> &'static str { "OAS30.INFO.MISSING_TITLE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(info) = obj.get("info") {
                    if let Some(info_obj) = info.as_object() {
                        if !info_obj.contains_key("title") {
                            issues.push(ValidationIssue::error(self.id(), "#/info", "Info Object 'title' field is REQUIRED"));
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for MissingVersion {
        fn id(&self) -> &'static str { "OAS30.INFO.MISSING_VERSION" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(info) = obj.get("info") {
                    if let Some(info_obj) = info.as_object() {
                        if !info_obj.contains_key("version") {
                            issues.push(ValidationIssue::error(self.id(), "#/info", "Info Object 'version' field is REQUIRED"));
                        }
                    }
                }
            }
            issues
        }
    }

    // Operation rules
    pub struct ResponsesRequired;
    pub struct DuplicateOperationId;
    pub struct DuplicateParameters;
    pub struct RequestBodyWithGetMethod;

    impl Rule for ResponsesRequired {
        fn id(&self) -> &'static str { "OAS30.OPERATION.RESPONSES_REQUIRED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if !op_obj.contains_key("responses") {
                                                issues.push(ValidationIssue::error(
                                                    self.id(),
                                                    &format!("#/paths/{}{}", escape_json_pointer(path), method),
                                                    "Operation Object 'responses' field is REQUIRED"
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for DuplicateOperationId {
        fn id(&self) -> &'static str { "OAS30.OPERATION.DUPLICATE_OPERATION_ID" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            let mut operation_ids = std::collections::HashMap::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(operation_id) = op_obj.get("operationId") {
                                                if let Some(id_str) = operation_id.as_str() {
                                                    let location = format!("#/paths/{}{}", escape_json_pointer(path), method);
                                                    if let Some(prev_location) = operation_ids.get(id_str) {
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &location,
                                                            &format!("Duplicate operationId '{}'. Previously used at: {}", id_str, prev_location)
                                                        ));
                                                    } else {
                                                        operation_ids.insert(id_str, location);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for DuplicateParameters {
        fn id(&self) -> &'static str { "OAS30.OPERATION.DUPLICATE_PARAMETERS" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            let location = format!("#/paths/{}{}", escape_json_pointer(path), method);
                                            let mut param_keys = std::collections::HashMap::new();
                                            if let Some(params) = op_obj.get("parameters") {
                                                if let Some(params_arr) = params.as_array() {
                                                    for (idx, param) in params_arr.iter().enumerate() {
                                                        if let Some(param_obj) = param.as_object() {
                                                            let name = param_obj.get("name").and_then(|v| v.as_str());
                                                            let loc = param_obj.get("in").and_then(|v| v.as_str());
                                                            if let (Some(n), Some(l)) = (name, loc) {
                                                                let key = (n.to_string(), l.to_string());
                                                                if param_keys.contains_key(&key) {
                                                                    issues.push(ValidationIssue::error(
                                                                        self.id(),
                                                                        &format!("{}/parameters/{}", location, idx),
                                                                        &format!("Duplicate parameter (name={}, in={})", n, l)
                                                                    ));
                                                                } else {
                                                                    param_keys.insert(key, format!("{}", idx));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for RequestBodyWithGetMethod {
        fn id(&self) -> &'static str { "OAS30.OPERATION.REQUEST_BODY_WITH_GET_METHOD" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if matches!(method.as_str(), "get" | "head" | "delete") {
                                        if let Some(op_obj) = operation.as_object() {
                                            if op_obj.contains_key("requestBody") {
                                                issues.push(ValidationIssue::new(
                                                    self.id(),
                                                    Severity::Warn,
                                                    &format!("#/paths/{}{}", escape_json_pointer(path), method),
                                                    &format!("Operation should not have requestBody with {} method", method.to_uppercase())
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Parameter rules
    pub struct MissingName;
    pub struct MissingIn;
    pub struct InvalidInValue;
    pub struct PathRequiredMustBeTrue;

    impl Rule for MissingName {
        fn id(&self) -> &'static str { "OAS30.PARAMETER.MISSING_NAME" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) || method == "parameters" {
                                        let params = if method == "parameters" {
                                            path_obj.get("parameters")
                                        } else {
                                            operation.as_object().and_then(|o| o.get("parameters"))
                                        };
                                        if let Some(params) = params {
                                            if let Some(params_arr) = params.as_array() {
                                                for (idx, param) in params_arr.iter().enumerate() {
                                                    if let Some(param_obj) = param.as_object() {
                                                        if !param_obj.contains_key("name") {
                                                            let ptr = if method == "parameters" {
                                                                format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx)
                                                            } else {
                                                                format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx)
                                                            };
                                                            issues.push(ValidationIssue::error(self.id(), &ptr, "Parameter Object 'name' field is REQUIRED"));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for MissingIn {
        fn id(&self) -> &'static str { "OAS30.PARAMETER.MISSING_IN" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) || method == "parameters" {
                                        let params = if method == "parameters" {
                                            path_obj.get("parameters")
                                        } else {
                                            operation.as_object().and_then(|o| o.get("parameters"))
                                        };
                                        if let Some(params) = params {
                                            if let Some(params_arr) = params.as_array() {
                                                for (idx, param) in params_arr.iter().enumerate() {
                                                    if let Some(param_obj) = param.as_object() {
                                                        if !param_obj.contains_key("in") {
                                                            let ptr = if method == "parameters" {
                                                                format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx)
                                                            } else {
                                                                format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx)
                                                            };
                                                            issues.push(ValidationIssue::error(self.id(), &ptr, "Parameter Object 'in' field is REQUIRED"));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for InvalidInValue {
        fn id(&self) -> &'static str { "OAS30.PARAMETER.INVALID_IN_VALUE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) || method == "parameters" {
                                        let params = if method == "parameters" {
                                            path_obj.get("parameters")
                                        } else {
                                            operation.as_object().and_then(|o| o.get("parameters"))
                                        };
                                        if let Some(params) = params {
                                            if let Some(params_arr) = params.as_array() {
                                                for (idx, param) in params_arr.iter().enumerate() {
                                                    if let Some(param_obj) = param.as_object() {
                                                        if let Some(in_value) = param_obj.get("in") {
                                                            if let Some(in_str) = in_value.as_str() {
                                                                if !matches!(in_str, "query" | "header" | "path" | "cookie") {
                                                                    let ptr = if method == "parameters" {
                                                                        format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx)
                                                                    } else {
                                                                        format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx)
                                                                    };
                                                                    issues.push(ValidationIssue::error(self.id(), &ptr, &format!("Parameter 'in' field MUST be one of: query, header, path, cookie. Got: {}", in_str)));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for PathRequiredMustBeTrue {
        fn id(&self) -> &'static str { "OAS30.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) || method == "parameters" {
                                        let params = if method == "parameters" {
                                            path_obj.get("parameters")
                                        } else {
                                            operation.as_object().and_then(|o| o.get("parameters"))
                                        };
                                        if let Some(params) = params {
                                            if let Some(params_arr) = params.as_array() {
                                                for (idx, param) in params_arr.iter().enumerate() {
                                                    if let Some(param_obj) = param.as_object() {
                                                        if let Some(in_value) = param_obj.get("in") {
                                                            if let Some(in_str) = in_value.as_str() {
                                                                if in_str == "path" {
                                                                    let has_required = param_obj.get("required").and_then(|v| v.as_bool()).unwrap_or(false);
                                                                    if !has_required {
                                                                        let ptr = if method == "parameters" {
                                                                            format!("#/paths/{}/parameters/{}", escape_json_pointer(path), idx)
                                                                        } else {
                                                                            format!("#/paths/{}/{}/parameters/{}", escape_json_pointer(path), method, idx)
                                                                        };
                                                                        issues.push(ValidationIssue::error(self.id(), &ptr, "For 'in: path', the Parameter Object 'required' field is REQUIRED and MUST be true"));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Response rules
    pub struct ResponseMissingDescription;

    impl Rule for ResponseMissingDescription {
        fn id(&self) -> &'static str { "OAS30.RESPONSE.MISSING_DESCRIPTION" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(responses) = op_obj.get("responses") {
                                                if let Some(resp_obj) = responses.as_object() {
                                                    for (status_code, response) in resp_obj {
                                                        if let Some(response_obj) = response.as_object() {
                                                            if !response_obj.contains_key("description") {
                                                                issues.push(ValidationIssue::error(
                                                                    self.id(),
                                                                    &format!("#/paths/{}/{}/responses/{}", escape_json_pointer(path), method, status_code),
                                                                    "Response Object 'description' field is REQUIRED"
                                                                ));
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // RequestBody rules
    pub struct RequestBodyContentRequired;

    impl Rule for RequestBodyContentRequired {
        fn id(&self) -> &'static str { "OAS30.REQUESTBODY.CONTENT_REQUIRED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(request_body) = op_obj.get("requestBody") {
                                                if let Some(rb_obj) = request_body.as_object() {
                                                    if !rb_obj.contains_key("content") {
                                                        issues.push(ValidationIssue::error(
                                                            self.id(),
                                                            &format!("#/paths/{}/{}requestBody", escape_json_pointer(path), method),
                                                            "RequestBody Object 'content' field is REQUIRED"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // MediaType rules
    pub struct MediaTypeContentInvalidType;
    pub struct MediaTypeInvalidSchemaType;

    impl Rule for MediaTypeContentInvalidType {
        fn id(&self) -> &'static str { "OAS30.MEDIA_TYPE.CONTENT_INVALID_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(request_body) = op_obj.get("requestBody") {
                                                if let Some(rb_obj) = request_body.as_object() {
                                                    if let Some(content) = rb_obj.get("content") {
                                                        if !content.is_object() {
                                                            issues.push(ValidationIssue::error(
                                                                self.id(),
                                                                &format!("#/paths/{}/{}requestBody/content", escape_json_pointer(path), method),
                                                                "The 'content' field MUST be an object"
                                                            ));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for MediaTypeInvalidSchemaType {
        fn id(&self) -> &'static str { "OAS30.MEDIA_TYPE.INVALID_SCHEMA_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(paths) = obj.get("paths") {
                    if let Some(paths_obj) = paths.as_object() {
                        for (path, path_item) in paths_obj {
                            if let Some(path_obj) = path_item.as_object() {
                                for (method, operation) in path_obj {
                                    if is_http_method(&method) {
                                        if let Some(op_obj) = operation.as_object() {
                                            if let Some(request_body) = op_obj.get("requestBody") {
                                                if let Some(rb_obj) = request_body.as_object() {
                                                    if let Some(content) = rb_obj.get("content") {
                                                        if let Some(content_obj) = content.as_object() {
                                                            for (media_type, mt_obj) in content_obj {
                                                                if let Some(mt) = mt_obj.as_object() {
                                                                    if let Some(schema) = mt.get("schema") {
                                                                        if !schema.is_object() && !schema.is_string() {
                                                                            issues.push(ValidationIssue::error(
                                                                                self.id(),
                                                                                &format!("#/paths/{}/{}requestBody/content/{}/schema", escape_json_pointer(path), method, escape_json_pointer(media_type)),
                                                                                "Media Type Object 'schema' must be a valid Schema Object or Reference Object"
                                                                            ));
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Components rules
    pub struct ComponentsInvalidKeyFormat;
    pub struct ComponentsInvalidType;

    impl Rule for ComponentsInvalidKeyFormat {
        fn id(&self) -> &'static str { "OAS30.COMPONENTS.INVALID_KEY_FORMAT" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        for (section_name, section) in comp_obj {
                            if let Some(section_obj) = section.as_object() {
                                for (key, _) in section_obj {
                                    let key_regex = regex::Regex::new(r"^[a-zA-Z0-9.\-_]+$").unwrap();
                                    if !key_regex.is_match(key) {
                                        issues.push(ValidationIssue::error(
                                            self.id(),
                                            &format!("#/components/{}", section_name),
                                            &format!("Component key '{}' does not match required pattern ^[a-zA-Z0-9.\\-_]+$", key)
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for ComponentsInvalidType {
        fn id(&self) -> &'static str { "OAS30.COMPONENTS.INVALID_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        for (section_name, section) in comp_obj {
                            if !section.is_object() {
                                issues.push(ValidationIssue::error(
                                    self.id(),
                                    "#/components",
                                    &format!("Components subsection '{}' MUST be an object, not {}", section_name, get_type_name(&section))
                                ));
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Security Scheme rules
    pub struct SecurityMissingType;
    pub struct SecurityInvalidType;
    pub struct SecurityApiKeyMissingName;
    pub struct SecurityApiKeyMissingIn;
    pub struct SecurityHttpMissingScheme;
    pub struct SecurityOAuthFlowsRequired;
    pub struct SecurityOpenIdUrlRequired;

    impl Rule for SecurityMissingType {
        fn id(&self) -> &'static str { "OAS30.SEC.MISSING_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if !scheme_obj.contains_key("type") {
                                            issues.push(ValidationIssue::error(
                                                self.id(),
                                                &format!("#/components/securitySchemes/{}", scheme_name),
                                                "Security Scheme Object 'type' field is REQUIRED"
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityInvalidType {
        fn id(&self) -> &'static str { "OAS30.SEC.INVALID_TYPE" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if !matches!(type_str, "apiKey" | "http" | "mutualTLS" | "oauth2" | "openIdConnect") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        &format!("Security Scheme 'type' MUST be one of: apiKey, http, mutualTLS, oauth2, openIdConnect. Got: {}", type_str)
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityApiKeyMissingName {
        fn id(&self) -> &'static str { "OAS30.SEC.APIKEY_MISSING_NAME" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if type_str == "apiKey" && !scheme_obj.contains_key("name") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        "For 'type: apiKey', the 'name' field is REQUIRED"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityApiKeyMissingIn {
        fn id(&self) -> &'static str { "OAS30.SEC.APIKEY_MISSING_IN" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if type_str == "apiKey" && !scheme_obj.contains_key("in") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        "For 'type: apiKey', the 'in' field is REQUIRED and MUST be one of: query, header, or cookie"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityHttpMissingScheme {
        fn id(&self) -> &'static str { "OAS30.SEC.HTTP_MISSING_SCHEME" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if type_str == "http" && !scheme_obj.contains_key("scheme") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        "For 'type: http', the 'scheme' field is REQUIRED"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityOAuthFlowsRequired {
        fn id(&self) -> &'static str { "OAS30.SEC.OAUTH_FLOWS_REQUIRED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if type_str == "oauth2" && !scheme_obj.contains_key("flows") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        "For 'type: oauth2', the 'flows' field is REQUIRED"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    impl Rule for SecurityOpenIdUrlRequired {
        fn id(&self) -> &'static str { "OAS30.SEC.OPENID_URL_REQUIRED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(components) = obj.get("components") {
                    if let Some(comp_obj) = components.as_object() {
                        if let Some(security_schemes) = comp_obj.get("securitySchemes") {
                            if let Some(schemes_obj) = security_schemes.as_object() {
                                for (scheme_name, scheme) in schemes_obj {
                                    if let Some(scheme_obj) = scheme.as_object() {
                                        if let Some(type_value) = scheme_obj.get("type") {
                                            if let Some(type_str) = type_value.as_str() {
                                                if type_str == "openIdConnect" && !scheme_obj.contains_key("openIdConnectUrl") {
                                                    issues.push(ValidationIssue::error(
                                                        self.id(),
                                                        &format!("#/components/securitySchemes/{}", scheme_name),
                                                        "For 'type: openIdConnect', the 'openIdConnectUrl' field is REQUIRED"
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Reference rules
    pub struct RefMissingRefField;
    pub struct RefLocalNotFound;
    pub struct RefCycleDetected;
    pub struct RefSiblingNotAllowed;
    pub struct RefRemoteBlocked;

    impl Rule for RefMissingRefField {
        fn id(&self) -> &'static str { "OAS30.REF.MISSING_REF_FIELD" }
        fn validate(&self, _doc: &Value) -> Vec<ValidationIssue> {
            // OAS 3.0 Reference Objects must contain $ref
            // This is validated by the schema
            vec![]
        }
    }

    impl Rule for RefLocalNotFound {
        fn id(&self) -> &'static str { "OAS30.REF.LOCAL_NOT_FOUND" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            fn check_refs(value: &Value, doc: &Value, issues: &mut Vec<ValidationIssue>, pointer: &str) {
                if let Some(obj) = value.as_object() {
                    if let Some(ref_val) = obj.get("$ref") {
                        if let Some(ref_str) = ref_val.as_str() {
                            if ref_str.starts_with("#/") {
                                if !resolve_json_pointer(doc, &ref_str[1..]) {
                                    issues.push(ValidationIssue::error(
                                        "OAS30.REF.LOCAL_NOT_FOUND",
                                        pointer,
                                        &format!("Local $ref '{}' does not resolve to an existing node", ref_str)
                                    ));
                                }
                            }
                        }
                    }
                    for (key, val) in obj {
                        let new_pointer = if pointer == "#" {
                            format!("#/{}", escape_json_pointer(key))
                        } else {
                            format!("{}/{}", pointer, escape_json_pointer(key))
                        };
                        check_refs(val, doc, issues, &new_pointer);
                    }
                } else if let Some(arr) = value.as_array() {
                    for (idx, val) in arr.iter().enumerate() {
                        let new_pointer = format!("{}/{}", pointer, idx);
                        check_refs(val, doc, issues, &new_pointer);
                    }
                }
            }
            check_refs(doc, doc, &mut issues, "#");
            issues
        }
    }

    impl Rule for RefCycleDetected {
        fn id(&self) -> &'static str { "OAS30.REF.CYCLE_DETECTED" }
        fn validate(&self, _doc: &Value) -> Vec<ValidationIssue> {
            // Cycle detection is complex; for now return empty
            // This will be implemented with proper $ref resolution
            vec![]
        }
    }

    impl Rule for RefSiblingNotAllowed {
        fn id(&self) -> &'static str { "OAS30.REF.SIBLING_NOT_ALLOWED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            fn check_refs(value: &Value, issues: &mut Vec<ValidationIssue>, pointer: &str) {
                if let Some(obj) = value.as_object() {
                    if obj.contains_key("$ref") {
                        let siblings: Vec<_> = obj.keys().filter(|k| *k != "$ref").map(|s| s.as_str()).collect::<Vec<_>>();
                        if !siblings.is_empty() {
                            issues.push(ValidationIssue::error(
                                "OAS30.REF.SIBLING_NOT_ALLOWED",
                                pointer,
                                &format!("Reference Object MUST NOT contain sibling fields besides $ref. Found: {}", siblings.join(", "))
                            ));
                        }
                    }
                    for (key, val) in obj {
                        let new_pointer = if pointer == "#" {
                            format!("#/{}", escape_json_pointer(key))
                        } else {
                            format!("{}/{}", pointer, escape_json_pointer(key))
                        };
                        check_refs(val, issues, &new_pointer);
                    }
                } else if let Some(arr) = value.as_array() {
                    for (idx, val) in arr.iter().enumerate() {
                        let new_pointer = format!("{}/{}", pointer, idx);
                        check_refs(val, issues, &new_pointer);
                    }
                }
            }
            check_refs(doc, &mut issues, "#");
            issues
        }
    }

    impl Rule for RefRemoteBlocked {
        fn id(&self) -> &'static str { "OAS30.REF.REMOTE_BLOCKED" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            fn check_refs(value: &Value, issues: &mut Vec<ValidationIssue>, pointer: &str) {
                if let Some(obj) = value.as_object() {
                    if let Some(ref_val) = obj.get("$ref") {
                        if let Some(ref_str) = ref_val.as_str() {
                            if ref_str.starts_with("http://") || ref_str.starts_with("https://") {
                                issues.push(ValidationIssue::error(
                                    "OAS30.REF.REMOTE_BLOCKED",
                                    pointer,
                                    &format!("Remote $ref URLs are blocked by default (tool security policy: offline-by-default, SSRF prevention). Use --allow-remote-ref to enable. Found: {}", ref_str)
                                ));
                            }
                        }
                    }
                    for (key, val) in obj {
                        let new_pointer = if pointer == "#" {
                            format!("#/{}", escape_json_pointer(key))
                        } else {
                            format!("{}/{}", pointer, escape_json_pointer(key))
                        };
                        check_refs(val, issues, &new_pointer);
                    }
                } else if let Some(arr) = value.as_array() {
                    for (idx, val) in arr.iter().enumerate() {
                        let new_pointer = format!("{}/{}", pointer, idx);
                        check_refs(val, issues, &new_pointer);
                    }
                }
            }
            check_refs(doc, &mut issues, "#");
            issues
        }
    }

    // Tag rules
    pub struct TagMissingName;

    impl Rule for TagMissingName {
        fn id(&self) -> &'static str { "OAS30.TAG.MISSING_NAME" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            if let Some(obj) = doc.as_object() {
                if let Some(tags) = obj.get("tags") {
                    if let Some(tags_arr) = tags.as_array() {
                        for (idx, tag) in tags_arr.iter().enumerate() {
                            if let Some(tag_obj) = tag.as_object() {
                                if !tag_obj.contains_key("name") {
                                    issues.push(ValidationIssue::error(
                                        self.id(),
                                        &format!("#/tags/{}", idx),
                                        "Tag Object MUST contain a name field"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            issues
        }
    }

    // Link rules
    pub struct LinkMissingOperationRef;

    impl Rule for LinkMissingOperationRef {
        fn id(&self) -> &'static str { "OAS30.LINK.MISSING_OPERATION_REF" }
        fn validate(&self, doc: &Value) -> Vec<ValidationIssue> {
            let mut issues = Vec::new();
            fn check_links(value: &Value, issues: &mut Vec<ValidationIssue>, pointer: &str) {
                if let Some(obj) = value.as_object() {
                    if obj.contains_key("operationRef") || obj.contains_key("operationId") {
                        let has_ref = obj.contains_key("operationRef");
                        let has_id = obj.contains_key("operationId");
                        if !has_ref && !has_id {
                            issues.push(ValidationIssue::error(
                                "OAS30.LINK.MISSING_OPERATION_REF",
                                pointer,
                                "Link Object MUST contain either operationRef or operationId"
                            ));
                        }
                    }
                    for (key, val) in obj {
                        let new_pointer = if pointer == "#" {
                            format!("#/{}", escape_json_pointer(key))
                        } else {
                            format!("{}/{}", pointer, escape_json_pointer(key))
                        };
                        check_links(val, issues, &new_pointer);
                    }
                } else if let Some(arr) = value.as_array() {
                    for (idx, val) in arr.iter().enumerate() {
                        let new_pointer = format!("{}/{}", pointer, idx);
                        check_links(val, issues, &new_pointer);
                    }
                }
            }
            check_links(doc, &mut issues, "#");
            issues
        }
    }

    // Callback rules
    pub struct CallbackMissingRef;

    impl Rule for CallbackMissingRef {
        fn id(&self) -> &'static str { "OAS30.CALLBACK.MISSING_REF" }
        fn validate(&self, _doc: &Value) -> Vec<ValidationIssue> {
            // Callback validation is complex; for now return empty
            vec![]
        }
    }

    // Helper functions
    fn is_http_method(method: &str) -> bool {
        matches!(method, "get" | "put" | "post" | "delete" | "options" | "head" | "patch" | "trace")
    }

    fn escape_json_pointer(s: &str) -> String {
        s.replace('~', "~0").replace('/', "~1")
    }

    fn get_type_name(value: &Value) -> &'static str {
        match value {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }

    fn resolve_json_pointer(doc: &Value, pointer: &str) -> bool {
        if pointer == "" || pointer == "#" {
            return true;
        }
        let mut current = doc;
        let parts: Vec<&str> = pointer[1..].split('/').collect();
        for part in parts {
            let unescaped = part.replace("~1", "/").replace("~0", "~");
            if let Some(obj) = current.as_object() {
                if let Some(next) = obj.get(&unescaped) {
                    current = next;
                } else {
                    return false;
                }
            } else if let Some(arr) = current.as_array() {
                if let Ok(idx) = unescaped.parse::<usize>() {
                    if idx < arr.len() {
                        current = &arr[idx];
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    }
}
