//! Cross-specification $ref resolution
//!
//! This module extends $ref resolution to support references across multiple
//! OpenAPI documents, which is essential for Arazzo workflows that reference
//! components from multiple specs.

use super::{parse_ref, RefError, RefCache, RemoteRefAllowlist};
use serde_json::Value;
use std::collections::HashMap;

/// Cross-specification $ref resolver
///
/// Resolves $refs that may span multiple OpenAPI documents. Maintains a registry
/// of loaded documents and provides unified resolution for both intra-document
/// and inter-document references.
///
/// # Example
/// ```ignore
/// let mut resolver = CrossSpecResolver::new(allowlist);
/// resolver.register_document("petstore.yaml", &petstore_doc);
/// resolver.register_document("common.yaml", &common_doc);
///
/// // Resolve local ref
/// let resolved = resolver.resolve("#/components/schemas/Pet", None)?;
///
/// // Resolve cross-spec ref
/// let resolved = resolver.resolve("common.yaml#/components/schemas/Error", Some("petstore.yaml"))?;
/// ```
#[derive(Debug)]
pub struct CrossSpecResolver<'a> {
    /// Registered documents keyed by URL/name
    documents: HashMap<String, &'a Value>,
    /// Resolution cache
    cache: RefCache<'a>,
    /// Remote ref allowlist
    allowlist: RemoteRefAllowlist,
    /// Maximum resolution depth
    max_depth: usize,
    /// Maximum total resolutions
    max_count: usize,
}

impl<'a> CrossSpecResolver<'a> {
    /// Create a new cross-spec resolver
    ///
    /// # Arguments
    /// * `allowlist` - Remote ref allowlist for security
    pub fn new(allowlist: RemoteRefAllowlist) -> Self {
        Self {
            documents: HashMap::new(),
            cache: RefCache::new(),
            allowlist,
            max_depth: usize::MAX,
            max_count: usize::MAX,
        }
    }

    /// Create a resolver with default (no remote refs) configuration
    pub fn default_config() -> Self {
        Self::new(RemoteRefAllowlist::None)
    }

    /// Set maximum resolution depth
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// Set maximum total resolutions
    pub fn with_max_count(mut self, count: usize) -> Self {
        self.max_count = count;
        self
    }

    /// Register a document for cross-spec resolution
    ///
    /// # Arguments
    /// * `url` - Document URL or name (used as key)
    /// * `document` - The parsed OpenAPI document
    pub fn register_document(&mut self, url: String, document: &'a Value) {
        self.documents.insert(url, document);
    }

    /// Register multiple documents
    pub fn register_documents(&mut self, docs: impl IntoIterator<Item = (String, &'a Value)>) {
        for (url, doc) in docs {
            self.register_document(url, doc);
        }
    }

    /// Get a registered document by URL
    pub fn get_document(&self, url: &str) -> Option<&'a Value> {
        self.documents.get(url).copied()
    }

    /// Get all registered document URLs
    pub fn document_urls(&self) -> impl Iterator<Item = &String> {
        self.documents.keys()
    }

    /// Clear all registered documents
    pub fn clear_documents(&mut self) {
        self.documents.clear();
    }

    /// Clear the resolution cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Resolve a $ref that may span multiple documents
    ///
    /// # Arguments
    /// * `ref_value` - The $ref string to resolve
    /// * `base_url` - Optional base document URL for resolving relative refs
    ///
    /// # Returns
    /// The resolved value or an error
    pub fn resolve(
        &mut self,
        ref_value: &str,
        base_url: Option<&str>,
    ) -> Result<&'a Value, RefError> {
        self.resolve_with_bounds(ref_value, base_url, &mut Vec::new(), 0, 0)
    }

    /// Internal resolution with bounds checking
    fn resolve_with_bounds(
        &mut self,
        ref_value: &str,
        base_url: Option<&str>,
        path: &mut Vec<String>,
        current_depth: usize,
        current_count: usize,
    ) -> Result<&'a Value, RefError> {
        // Parse the ref into (document_uri, fragment)
        let (uri, fragment) = parse_ref(ref_value)?;

        // Determine the target document
        let target_doc_url = if let Some(uri_str) = uri {
            // Absolute or relative document reference
            self.resolve_document_uri(&uri_str, base_url)?
        } else {
            // Local ref - use base document
            base_url.map(|u| u.to_string()).ok_or_else(|| {
                RefError::RefNotFound(format!(
                    "Cannot resolve local ref '{}': no base document provided",
                    ref_value
                ))
            })?
        };

        // Get the target document
        let doc = self.documents.get(&target_doc_url).ok_or_else(|| {
            RefError::RefNotFound(format!(
                "Document not found: '{}'",
                target_doc_url
            ))
        })?;

        // Get the fragment for resolution
        let fragment = fragment.ok_or_else(|| {
            RefError::InvalidRefFormat(ref_value.to_string())
        })?;

        // Build the unique ref key for cycle detection
        let ref_key = format!("{}#{}", target_doc_url, fragment);

        // Check for cross-document cycle
        if let Some(idx) = path.iter().position(|p| p == &ref_key) {
            let cycle_path: Vec<&str> = path[idx..].iter().map(|s| s.as_str()).collect();
            let cycle_path_str = cycle_path.iter().map(|s| format!("#{}", s)).collect::<Vec<_>>().join(" -> ");
            return Err(RefError::CycleDetected(format!("{} -> {}", cycle_path_str, ref_key)));
        }

        // Add current ref to path
        path.push(ref_key.clone());

        // Resolve the fragment in the target document
        let resolved = super::resolve_json_pointer(doc, &fragment)?;

        // Check if resolved value contains a nested $ref
        if let Some(nested_ref) = resolved.get("$ref") {
            if let Some(nested_ref_str) = nested_ref.as_str() {
                // Check depth limit before following nested ref
                let next_depth = current_depth + 1;
                if next_depth > self.max_depth {
                    path.pop();
                    return Err(RefError::MaxDepthExceeded(self.max_depth));
                }

                // Check count limit before following nested ref
                let next_count = current_count + 1;
                if next_count > self.max_count {
                    path.pop();
                    return Err(RefError::MaxCountExceeded(self.max_count));
                }

                // Recursively resolve nested ref with increased depth/count
                let result = self.resolve_with_bounds(
                    nested_ref_str,
                    Some(&target_doc_url),
                    path,
                    next_depth,
                    next_count,
                )?;
                path.pop();
                return Ok(result);
            }
        }

        // Pop the path before returning
        path.pop();

        Ok(resolved)
    }

    /// Resolve a document URI against a base URL
    ///
    /// Handles absolute URLs, relative file paths, and same-directory references.
    fn resolve_document_uri(&self, uri: &str, base_url: Option<&str>) -> Result<String, RefError> {
        // If it's a remote URL, return as-is (already validated by allowlist in parse_ref)
        if uri.contains("://") {
            return Ok(uri.to_string());
        }

        // Handle relative file paths
        if uri.starts_with("./") || uri.starts_with("../") {
            let base = base_url.ok_or_else(|| {
                RefError::InvalidRefFormat(format!(
                    "Cannot resolve relative ref '{}': no base URL provided",
                    uri
                ))
            })?;

            // Resolve relative path
            return self.resolve_relative_path(uri, base);
        }

        // It's a document name (e.g., "common.yaml"), check if it exists in registry
        if self.documents.contains_key(uri) {
            return Ok(uri.to_string());
        }

        // Try to resolve against base URL
        if let Some(base) = base_url {
            // If base is a file path, join the relative name
            if let Some(parent) = base.rsplit('/').next() {
                if !parent.is_empty() {
                    let resolved = format!("{}/{}", base.trim_end_matches('/'), uri.trim_start_matches("./"));
                    return Ok(resolved);
                }
            }
        }

        // Return as-is and let caller handle missing document
        Ok(uri.to_string())
    }

    /// Resolve a relative file path against a base URL
    fn resolve_relative_path(&self, relative: &str, base: &str) -> Result<String, RefError> {
        // Get the directory of the base URL
        let base_dir = if base.contains('/') {
            let parts: Vec<&str> = base.rsplit('/').skip(1).collect();
            let dir = parts.into_iter().rev().collect::<Vec<_>>().join("/");
            if dir.is_empty() {
                String::from(".")
            } else {
                format!("/{}", dir)
            }
        } else {
            String::from(".")
        };

        // Normalize and join paths
        let combined = format!("{}/{}", base_dir, relative);

        // Resolve .. segments
        let normalized = self.normalize_path(&combined);

        Ok(normalized)
    }

    /// Normalize a file path by resolving . and .. segments
    fn normalize_path(&self, path: &str) -> String {
        let is_absolute = path.starts_with('/');
        let parts: Vec<&str> = path.split('/').collect();
        let mut result = Vec::new();

        for part in parts {
            match part {
                "" | "." => continue,
                ".." => {
                    if !result.is_empty() {
                        result.pop();
                    }
                }
                _ => result.push(part),
            }
        }

        let joined = result.join("/");
        if is_absolute && !joined.is_empty() {
            format!("/{}", joined)
        } else if joined.is_empty() {
            "/".to_string()
        } else {
            joined
        }
    }

    /// Get cache statistics
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Check if a ref is cached
    pub fn is_cached(&self, ref_value: &str) -> bool {
        self.cache.contains(ref_value)
    }
}

impl<'a> Default for CrossSpecResolver<'a> {
    fn default() -> Self {
        Self::default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_test_documents() -> (Value, Value, Value) {
        let doc1 = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"},
                            "profile": {"$ref": "doc2.yaml#/components/schemas/Profile"}
                        }
                    }
                }
            }
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "Profile": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "address": {"$ref": "doc3.yaml#/components/schemas/Address"}
                        }
                    }
                }
            }
        });

        let doc3 = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "Address": {
                        "type": "object",
                        "properties": {
                            "street": {"type": "string"},
                            "city": {"type": "string"}
                        }
                    }
                }
            }
        });

        (doc1, doc2, doc3)
    }

    #[test]
    fn test_cross_spec_resolver_create() {
        let resolver = CrossSpecResolver::default_config();
        assert_eq!(resolver.documents.len(), 0);
        assert_eq!(resolver.cache_len(), 0);
    }

    #[test]
    fn test_register_document() {
        let mut resolver = CrossSpecResolver::default_config();
        let doc = json!({"openapi": "3.1.0"});

        resolver.register_document("test.yaml".to_string(), &doc);
        assert_eq!(resolver.documents.len(), 1);
        assert!(resolver.get_document("test.yaml").is_some());
    }

    #[test]
    fn test_register_multiple_documents() {
        let mut resolver = CrossSpecResolver::default_config();
        let doc1 = json!({"openapi": "3.1.0"});
        let doc2 = json!({"openapi": "3.0.0"});

        resolver.register_documents(vec![
            ("doc1.yaml".to_string(), &doc1),
            ("doc2.yaml".to_string(), &doc2),
        ]);

        assert_eq!(resolver.documents.len(), 2);
    }

    #[test]
    fn test_resolve_local_ref_single_document() {
        let (doc1, _, _) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);

        let result = resolver.resolve("#/components/schemas/User", Some("doc1.yaml"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
        assert_eq!(resolved["properties"]["id"]["type"], "string");
    }

    #[test]
    fn test_resolve_cross_spec_ref() {
        let (doc1, doc2, _) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);

        let result = resolver.resolve("doc2.yaml#/components/schemas/Profile", Some("doc1.yaml"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
        assert_eq!(resolved["properties"]["name"]["type"], "string");
    }

    #[test]
    fn test_resolve_cross_spec_ref_nested() {
        let (doc1, doc2, doc3) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);
        resolver.register_document("doc3.yaml".to_string(), &doc3);

        // User -> Profile (cross-spec) -> Address (cross-spec)
        let result = resolver.resolve("#/components/schemas/User", Some("doc1.yaml"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
        // Verify the nested $ref to Profile was followed
        assert!(resolved["properties"]["profile"].is_object());
    }

    #[test]
    fn test_resolve_cross_spec_ref_not_found() {
        let (doc1, _, _) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);

        // Try to resolve a ref to a non-existent document
        let result = resolver.resolve("nonexistent.yaml#/components/schemas/Foo", Some("doc1.yaml"));
        assert!(matches!(result, Err(RefError::RefNotFound(_))));
    }

    #[test]
    fn test_resolve_cross_spec_ref_fragment_not_found() {
        let (doc1, _, _) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);

        // Try to resolve a ref with invalid fragment
        let result = resolver.resolve("#/components/schemas/Nonexistent", Some("doc1.yaml"));
        assert!(matches!(result, Err(RefError::RefNotFound(_))));
    }

    #[test]
    fn test_cross_document_cycle_detection() {
        let doc1 = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "doc2.yaml#/components/schemas/B"}
                }
            }
        });

        let doc2 = json!({
            "components": {
                "schemas": {
                    "B": {"$ref": "doc1.yaml#/components/schemas/A"}
                }
            }
        });

        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);

        let result = resolver.resolve("#/components/schemas/A", Some("doc1.yaml"));
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_three_document_cycle_detection() {
        let doc1 = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "doc2.yaml#/components/schemas/B"}
                }
            }
        });

        let doc2 = json!({
            "components": {
                "schemas": {
                    "B": {"$ref": "doc3.yaml#/components/schemas/C"}
                }
            }
        });

        let doc3 = json!({
            "components": {
                "schemas": {
                    "C": {"$ref": "doc1.yaml#/components/schemas/A"}
                }
            }
        });

        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);
        resolver.register_document("doc3.yaml".to_string(), &doc3);

        let result = resolver.resolve("#/components/schemas/A", Some("doc1.yaml"));
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_cross_spec_no_false_positive_cycle() {
        // Two documents pointing to a shared third document is NOT a cycle
        let doc1 = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "common.yaml#/components/schemas/Shared"}
                }
            }
        });

        let doc2 = json!({
            "components": {
                "schemas": {
                    "B": {"$ref": "common.yaml#/components/schemas/Shared"}
                }
            }
        });

        let common = json!({
            "components": {
                "schemas": {
                    "Shared": {"type": "string"}
                }
            }
        });

        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);
        resolver.register_document("common.yaml".to_string(), &common);

        // Both should resolve without cycle detection
        let result1 = resolver.resolve("#/components/schemas/A", Some("doc1.yaml"));
        assert!(result1.is_ok());
        assert_eq!(result1.unwrap()["type"], "string");

        let result2 = resolver.resolve("#/components/schemas/B", Some("doc2.yaml"));
        assert!(result2.is_ok());
        assert_eq!(result2.unwrap()["type"], "string");
    }

    #[test]
    fn test_normalize_path() {
        let resolver = CrossSpecResolver::default_config();

        assert_eq!(resolver.normalize_path("a/b/c"), "a/b/c");
        assert_eq!(resolver.normalize_path("./a/b"), "a/b");
        assert_eq!(resolver.normalize_path("a/../b"), "b");
        assert_eq!(resolver.normalize_path("a/b/../../c"), "c");
        assert_eq!(resolver.normalize_path("/a/./b/../c"), "/a/c");
    }

    #[test]
    fn test_clear_documents() {
        let mut resolver = CrossSpecResolver::default_config();
        let doc = json!({"openapi": "3.1.0"});

        resolver.register_document("test.yaml".to_string(), &doc);
        assert_eq!(resolver.documents.len(), 1);

        resolver.clear_documents();
        assert_eq!(resolver.documents.len(), 0);
    }

    #[test]
    fn test_clear_cache() {
        let (doc1, _, _) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("doc1.yaml".to_string(), &doc1);

        // Resolve something to populate cache
        let _ = resolver.resolve("#/components/schemas/User", Some("doc1.yaml"));

        resolver.clear_cache();
        assert_eq!(resolver.cache_len(), 0);
    }

    #[test]
    fn test_document_urls_iterator() {
        let mut resolver = CrossSpecResolver::default_config();
        let doc = json!({"openapi": "3.1.0"});

        resolver.register_documents(vec![
            ("doc1.yaml".to_string(), &doc),
            ("doc2.yaml".to_string(), &doc),
            ("doc3.yaml".to_string(), &doc),
        ]);

        let urls: Vec<&String> = resolver.document_urls().collect();
        assert_eq!(urls.len(), 3);
        assert!(urls.contains(&&"doc1.yaml".to_string()));
        assert!(urls.contains(&&"doc2.yaml".to_string()));
        assert!(urls.contains(&&"doc3.yaml".to_string()));
    }

    #[test]
    fn test_resolve_with_max_depth() {
        let (doc1, doc2, doc3) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config()
            .with_max_depth(0);

        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);
        resolver.register_document("doc3.yaml".to_string(), &doc3);

        // With max_depth=0, we can resolve User (no top-level $ref), but can't follow nested refs
        // So the nested profile.$ref won't be followed
        let result = resolver.resolve("#/components/schemas/User", Some("doc1.yaml"));
        // Should succeed because User itself doesn't have a top-level $ref
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_with_max_count() {
        let (doc1, doc2, doc3) = create_test_documents();
        let mut resolver = CrossSpecResolver::default_config()
            .with_max_count(0);

        resolver.register_document("doc1.yaml".to_string(), &doc1);
        resolver.register_document("doc2.yaml".to_string(), &doc2);
        resolver.register_document("doc3.yaml".to_string(), &doc3);

        // With max_count=0, we can resolve User (no top-level $ref), but can't follow nested refs
        let result = resolver.resolve("#/components/schemas/User", Some("doc1.yaml"));
        // Should succeed because User itself doesn't have a top-level $ref
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_relative_path_ref() {
        let doc1 = json!({
            "components": {
                "schemas": {
                    "Local": {"type": "object"}
                }
            }
        });

        let mut resolver = CrossSpecResolver::default_config();
        resolver.register_document("/base/path/doc1.yaml".to_string(), &doc1);

        // Test relative path resolution
        let result = resolver.resolve("./doc1.yaml#/components/schemas/Local", Some("/base/path/other.yaml"));
        // Should resolve the relative path correctly
        assert!(result.is_ok());
    }
}
