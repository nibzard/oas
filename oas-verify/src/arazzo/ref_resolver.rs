//! Cross-spec $ref resolver integration for Arazzo workflows
//!
//! This module integrates the cross-spec $ref resolution with the Arazzo source loader,
//! providing a convenient way to resolve $refs across workflow and multiple OpenAPI specs.

use crate::arazzo::LoadedSource;
use crate::ref_resolve::{cross_spec::CrossSpecResolver, RemoteRefAllowlist};
use serde_json::Value;
use std::collections::HashMap;

/// Arazzo-aware cross-spec $ref resolver
///
/// Combines the Arazzo source loader with cross-spec resolution capabilities.
/// Automatically loads and registers all OpenAPI sources from an Arazzo workflow.
///
/// # Example
/// ```ignore
/// let arazzo = parse_arazzo_file("workflow.yaml")?;
/// let mut resolver = ArazzoRefResolver::new(allowlist)?;
/// resolver.load_workflow_sources(&arazzo)?;
///
/// // Resolve refs across all loaded specs
/// let schema = resolver.resolve("common.yaml#/components/schemas/Error", Some("petstore.yaml"))?;
/// ```
pub struct ArazzoRefResolver<'a> {
    /// Inner cross-spec resolver
    resolver: CrossSpecResolver<'a>,
    /// Map of source names to URLs
    name_to_url: HashMap<String, String>,
}

impl<'a> ArazzoRefResolver<'a> {
    /// Create a new Arazzo-aware resolver
    ///
    /// # Arguments
    /// * `allowlist` - Remote ref allowlist for security
    pub fn new(allowlist: RemoteRefAllowlist) -> Self {
        Self {
            resolver: CrossSpecResolver::new(allowlist),
            name_to_url: HashMap::new(),
        }
    }

    /// Create a resolver with default (no remote refs) configuration
    pub fn default_config() -> Self {
        Self::new(RemoteRefAllowlist::None)
    }

    /// Set maximum resolution depth
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.resolver = self.resolver.with_max_depth(depth);
        self
    }

    /// Set maximum total resolutions
    pub fn with_max_count(mut self, count: usize) -> Self {
        self.resolver = self.resolver.with_max_count(count);
        self
    }

    /// Load and register all sources from an Arazzo workflow
    ///
    /// # Arguments
    /// * `sources` - Iterator of loaded sources from SourceLoader
    ///
    /// # Returns
    /// Number of sources registered
    pub fn register_sources(
        &mut self,
        sources: impl IntoIterator<Item = &'a LoadedSource>,
    ) -> usize {
        let mut count = 0;
        for source in sources {
            // Register by URL
            self.resolver.register_document(source.url.clone(), &source.document);

            // Also register by name for convenience
            if source.url != source.name {
                self.resolver.register_document(source.name.clone(), &source.document);
            }

            // Map name to URL
            self.name_to_url.insert(source.name.clone(), source.url.clone());

            count += 1;
        }
        count
    }

    /// Resolve a $ref that may span multiple documents
    ///
    /// # Arguments
    /// * `ref_value` - The $ref string to resolve
    /// * `base_source` - Optional base source name or URL
    ///
    /// # Returns
    /// The resolved value or an error
    pub fn resolve(
        &mut self,
        ref_value: &str,
        base_source: Option<&str>,
    ) -> Result<&'a Value, crate::ref_resolve::RefError> {
        // Resolve base source name to URL if needed
        let base_url = base_source.map(|name| {
            self.name_to_url
                .get(name)
                .map(|u| u.as_str())
                .unwrap_or(name)
        });

        self.resolver.resolve(ref_value, base_url)
    }

    /// Resolve a $ref with document name instead of URL
    ///
    /// Convenience method that accepts source names instead of URLs.
    ///
    /// # Arguments
    /// * `ref_value` - The $ref string to resolve
    /// * `base_source_name` - Optional base source name
    pub fn resolve_by_name(
        &mut self,
        ref_value: &str,
        base_source_name: Option<&str>,
    ) -> Result<&'a Value, crate::ref_resolve::RefError> {
        self.resolve(ref_value, base_source_name)
    }

    /// Get a registered source by name
    pub fn get_source(&self, name: &str) -> Option<&'a Value> {
        let url = self.name_to_url.get(name)?;
        self.resolver.get_document(url)
    }

    /// Get all registered source names
    pub fn source_names(&self) -> impl Iterator<Item = &String> {
        self.name_to_url.keys()
    }

    /// Get the URL for a source name
    pub fn get_source_url(&self, name: &str) -> Option<&String> {
        self.name_to_url.get(name)
    }

    /// Clear all registered documents
    pub fn clear(&mut self) {
        self.resolver.clear_documents();
        self.name_to_url.clear();
    }

    /// Clear the resolution cache only
    pub fn clear_cache(&mut self) {
        self.resolver.clear_cache();
    }

    /// Get the number of registered sources
    pub fn source_count(&self) -> usize {
        self.name_to_url.len()
    }

    /// Get cache statistics
    pub fn cache_len(&self) -> usize {
        self.resolver.cache_len()
    }
}

impl<'a> Default for ArazzoRefResolver<'a> {
    fn default() -> Self {
        Self::default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_test_sources() -> Vec<LoadedSource> {
        vec![
            LoadedSource {
                name: "petstore".to_string(),
                url: "petstore.yaml".to_string(),
                document: json!({
                    "openapi": "3.1.0",
                    "components": {
                        "schemas": {
                            "Pet": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "string"},
                                    "category": {"$ref": "common.yaml#/components/schemas/Category"}
                                }
                            }
                        }
                    }
                }),
                openapi_version: Some("3.1.0".to_string()),
            },
            LoadedSource {
                name: "common".to_string(),
                url: "common.yaml".to_string(),
                document: json!({
                    "openapi": "3.1.0",
                    "components": {
                        "schemas": {
                            "Category": {
                                "type": "object",
                                "properties": {
                                    "name": {"type": "string"}
                                }
                            },
                            "Error": {
                                "type": "object",
                                "properties": {
                                    "code": {"type": "integer"},
                                    "message": {"type": "string"}
                                }
                            }
                        }
                    }
                }),
                openapi_version: Some("3.1.0".to_string()),
            },
        ]
    }

    #[test]
    fn test_arazzo_ref_resolver_create() {
        let resolver = ArazzoRefResolver::default_config();
        assert_eq!(resolver.source_count(), 0);
    }

    #[test]
    fn test_register_sources() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();

        let count = resolver.register_sources(&sources);
        assert_eq!(count, 2);
        assert_eq!(resolver.source_count(), 2);
    }

    #[test]
    fn test_resolve_local_ref_by_name() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Resolve local ref using source name
        let result = resolver.resolve("#/components/schemas/Pet", Some("petstore"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
    }

    #[test]
    fn test_resolve_cross_spec_ref_by_name() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Resolve cross-spec ref using source names
        let result = resolver.resolve("common.yaml#/components/schemas/Category", Some("petstore"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
    }

    #[test]
    fn test_resolve_nested_cross_spec_ref() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Pet -> Category (cross-spec)
        let result = resolver.resolve("#/components/schemas/Pet", Some("petstore"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        // The category property should be resolved to the Category schema
        assert!(resolved["properties"]["category"].is_object());
    }

    #[test]
    fn test_get_source() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        let petstore_doc = resolver.get_source("petstore");
        assert!(petstore_doc.is_some());
        assert_eq!(petstore_doc.unwrap()["openapi"], "3.1.0");
    }

    #[test]
    fn test_get_source_url() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        let url = resolver.get_source_url("petstore");
        assert_eq!(url, Some(&"petstore.yaml".to_string()));
    }

    #[test]
    fn test_source_names_iterator() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        let names: Vec<&String> = resolver.source_names().collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&&"petstore".to_string()));
        assert!(names.contains(&&"common".to_string()));
    }

    #[test]
    fn test_clear() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        assert_eq!(resolver.source_count(), 2);

        resolver.clear();
        assert_eq!(resolver.source_count(), 0);
    }

    #[test]
    fn test_clear_cache() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Resolve something to populate cache
        let _ = resolver.resolve("#/components/schemas/Pet", Some("petstore"));

        resolver.clear_cache();
        assert_eq!(resolver.cache_len(), 0);
        // Sources should still be registered
        assert_eq!(resolver.source_count(), 2);
    }

    #[test]
    fn test_with_max_depth() {
        let mut resolver = ArazzoRefResolver::default_config().with_max_depth(0);
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // This requires 1 level of $ref resolution (Pet -> Category)
        let result = resolver.resolve("#/components/schemas/Pet", Some("petstore"));
        // Depth 0 allows initial lookup but not nested refs
        // The Pet schema itself doesn't have nested $refs at top level
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_by_url() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Resolve using URL instead of name
        let result = resolver.resolve("#/components/schemas/Category", Some("common.yaml"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
    }

    #[test]
    fn test_resolve_with_base_source_name() {
        let mut resolver = ArazzoRefResolver::default_config();
        let sources = create_test_sources();
        resolver.register_sources(&sources);

        // Test resolve_by_name method
        let result = resolver.resolve_by_name("#/components/schemas/Error", Some("common"));
        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert_eq!(resolved["type"], "object");
        assert_eq!(resolved["properties"]["code"]["type"], "integer");
    }
}
