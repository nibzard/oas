//! Source loader for Arazzo workflows
//!
//! This module handles loading and caching OpenAPI specifications referenced
//! by Arazzo workflow source descriptions. It supports both local file paths
//! and remote URLs with proper security controls.

use crate::ref_resolve::{self, FetchConfig, RemoteRefAllowlist};
use serde_json::json;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Configuration for source loading operations
#[derive(Debug, Clone)]
pub struct SourceLoaderConfig {
    /// Base path for resolving relative file references
    pub base_path: Option<PathBuf>,
    /// Remote ref allowlist
    pub allowlist: RemoteRefAllowlist,
    /// Fetch configuration for remote sources
    pub fetch_config: FetchConfig,
}

impl Default for SourceLoaderConfig {
    fn default() -> Self {
        Self {
            base_path: None,
            allowlist: RemoteRefAllowlist::None,
            fetch_config: FetchConfig::default(),
        }
    }
}

impl SourceLoaderConfig {
    /// Create a new source loader configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the base path for resolving relative references
    pub fn with_base_path(mut self, path: PathBuf) -> Self {
        self.base_path = Some(path);
        self
    }

    /// Set the remote ref allowlist
    pub fn with_allowlist(mut self, allowlist: RemoteRefAllowlist) -> Self {
        self.allowlist = allowlist;
        self
    }

    /// Set the fetch configuration
    pub fn with_fetch_config(mut self, config: FetchConfig) -> Self {
        self.fetch_config = config;
        self
    }
}

/// Errors that can occur during source loading
#[derive(Debug, Error)]
pub enum SourceLoaderError {
    #[error("Source not found: '{0}'")]
    SourceNotFound(String),

    #[error("Invalid source URL: '{0}'")]
    InvalidUrl(String),

    #[error("Failed to read source file: '{0}'")]
    FileReadError(String),

    #[error("Failed to parse source (expected valid YAML/JSON): '{0}'")]
    ParseError(String),

    #[error("Remote source not allowed: '{0}'")]
    RemoteNotAllowed(String),

    #[error("Network error fetching source: '{0}'")]
    NetworkError(String),

    #[error("Source is not a valid OpenAPI document: '{0}'")]
    InvalidOpenApi(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Loaded and parsed OpenAPI source document
#[derive(Debug, Clone)]
pub struct LoadedSource {
    /// Source name from the source description
    pub name: String,
    /// Original URL/path
    pub url: String,
    /// Parsed OpenAPI document
    pub document: Value,
    /// Detected OpenAPI version (e.g., "3.1.0", "3.0.0")
    pub openapi_version: Option<String>,
}

/// Source loader with caching
///
/// Loads and caches OpenAPI specifications referenced by Arazzo workflows.
/// Supports local files and remote URLs with security controls.
#[derive(Debug)]
pub struct SourceLoader {
    config: SourceLoaderConfig,
    cache: HashMap<String, LoadedSource>,
}

impl SourceLoader {
    /// Create a new source loader
    pub fn new(config: SourceLoaderConfig) -> Self {
        Self {
            config,
            cache: HashMap::new(),
        }
    }

    /// Create a source loader with default configuration
    pub fn default_config() -> Self {
        Self::new(SourceLoaderConfig::default())
    }

    /// Load a source from a URL or file path
    ///
    /// # Arguments
    /// * `name` - Source identifier
    /// * `url` - URL or file path to the source
    ///
    /// # Returns
    /// The loaded source or an error
    pub fn load_source(&mut self, name: &str, url: &str) -> Result<LoadedSource, SourceLoaderError> {
        // Check cache first - return owned clone
        if let Some(cached) = self.cache.get(url) {
            return Ok(cached.clone());
        }

        // Determine if this is a remote URL or local file
        let source = if self.is_remote_url(url) {
            self.load_remote_source(name, url)?
        } else {
            self.load_local_source(name, url)?
        };

        // Validate that it's an OpenAPI document
        self.validate_openapi(&source)?;

        // Cache the result
        self.cache.insert(url.to_string(), source.clone());

        Ok(source)
    }

    /// Load all sources from Arazzo source descriptions
    ///
    /// # Arguments
    /// * `sources` - Iterator of (name, url) pairs from source descriptions
    ///
    /// # Returns
    /// Vector of loaded sources or an error
    pub fn load_sources<'a>(
        &mut self,
        sources: impl Iterator<Item = (&'a str, &'a str)>,
    ) -> Result<Vec<LoadedSource>, SourceLoaderError> {
        let mut loaded = Vec::new();

        for (name, url) in sources {
            let source = self.load_source(name, url)?;
            loaded.push(source);
        }

        Ok(loaded)
    }

    /// Get a loaded source by URL
    pub fn get_source(&self, url: &str) -> Option<&LoadedSource> {
        self.cache.get(url)
    }

    /// Get a loaded source by name
    pub fn get_source_by_name(&self, name: &str) -> Option<&LoadedSource> {
        self.cache.values().find(|s| s.name == name)
    }

    /// Get all loaded sources
    pub fn sources(&self) -> impl Iterator<Item = &LoadedSource> {
        self.cache.values()
    }

    /// Load all sources from an Arazzo description
    ///
    /// # Arguments
    /// * `arazzo` - The Arazzo description containing sourceDescriptions
    ///
    /// # Returns
    /// Vector of loaded sources or an error
    ///
    /// # Example
    /// ```ignore
    /// let arazzo: ArazzoDescription = parse_arazzo_file("workflow.yaml")?;
    /// let mut loader = SourceLoader::default_config();
    /// let sources = loader.load_from_arazzo(&arazzo)?;
    /// ```
    pub fn load_from_arazzo(&mut self, arazzo: &crate::arazzo::ArazzoDescription) -> Result<Vec<LoadedSource>, SourceLoaderError> {
        let sources: Vec<(&str, &str)> = arazzo.source_descriptions
            .iter()
            .map(|sd| (sd.name.as_str(), sd.url.as_str()))
            .collect();

        self.load_sources(sources.into_iter())
    }

    /// Clear the source cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Check if a URL is remote (http/https)
    fn is_remote_url(&self, url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }

    /// Load a source from a remote URL
    fn load_remote_source(&mut self, name: &str, url: &str) -> Result<LoadedSource, SourceLoaderError> {
        // Check allowlist
        if !self.config.allowlist.allows(url) {
            return Err(SourceLoaderError::RemoteNotAllowed(url.to_string()));
        }

        // Fetch the remote document
        let document = ref_resolve::fetch_remote_ref(url, &self.config.fetch_config)
            .map_err(|e| SourceLoaderError::NetworkError(format!("{}: {}", url, e)))?;

        // Extract OpenAPI version
        let openapi_version = self.extract_openapi_version(&document);

        Ok(LoadedSource {
            name: name.to_string(),
            url: url.to_string(),
            document,
            openapi_version,
        })
    }

    /// Load a source from a local file
    fn load_local_source(&mut self, name: &str, url: &str) -> Result<LoadedSource, SourceLoaderError> {
        // Resolve the file path
        let path = self.resolve_path(url)?;

        // Check if file exists
        if !path.exists() {
            return Err(SourceLoaderError::SourceNotFound(url.to_string()));
        }

        // Read the file
        let content = std::fs::read_to_string(&path)
            .map_err(|e| SourceLoaderError::FileReadError(format!("{}: {}", url, e)))?;

        // Parse as YAML or JSON
        let document = if url.ends_with(".json") {
            serde_json::from_str(&content)
                .map_err(|e| SourceLoaderError::ParseError(format!("JSON parse error: {}", e)))?
        } else {
            serde_yaml::from_str(&content)
                .map_err(|e| SourceLoaderError::ParseError(format!("YAML/JSON parse error: {}", e)))?
        };

        // Extract OpenAPI version
        let openapi_version = self.extract_openapi_version(&document);

        Ok(LoadedSource {
            name: name.to_string(),
            url: url.to_string(),
            document,
            openapi_version,
        })
    }

    /// Resolve a potentially relative file path against the base path
    fn resolve_path(&self, url: &str) -> Result<PathBuf, SourceLoaderError> {
        let path = Path::new(url);

        // If it's absolute, return as-is
        if path.is_absolute() {
            return Ok(path.to_path_buf());
        }

        // Resolve against base path
        let base = self.config.base_path
            .as_ref()
            .ok_or_else(|| SourceLoaderError::FileReadError(
                "Cannot resolve relative path: no base path configured".to_string()
            ))?;

        Ok(base.join(path))
    }

    /// Extract the OpenAPI version from a document
    fn extract_openapi_version(&self, document: &Value) -> Option<String> {
        // Try openapi field (OAS 3.x)
        if let Some(version) = document.get("openapi").and_then(|v| v.as_str()) {
            return Some(version.to_string());
        }

        // Try swagger field (OAS 2.0)
        if let Some(version) = document.get("swagger").and_then(|v| v.as_str()) {
            return Some(format!("swagger-{}", version));
        }

        None
    }

    /// Validate that a document is a valid OpenAPI spec
    fn validate_openapi(&self, source: &LoadedSource) -> Result<(), SourceLoaderError> {
        let has_openapi = source.document.get("openapi").is_some();
        let has_swagger = source.document.get("swagger").is_some();

        if !has_openapi && !has_swagger {
            return Err(SourceLoaderError::InvalidOpenApi(format!(
                "Missing 'openapi' or 'swagger' field in source: {}",
                source.url
            )));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_config_default() {
        let config = SourceLoaderConfig::default();
        assert!(config.base_path.is_none());
        assert!(matches!(config.allowlist, RemoteRefAllowlist::None));
    }

    #[test]
    fn test_config_builder() {
        let config = SourceLoaderConfig::new()
            .with_base_path(PathBuf::from("/tmp"))
            .with_allowlist(RemoteRefAllowlist::All);

        assert_eq!(config.base_path, Some(PathBuf::from("/tmp")));
        assert!(matches!(config.allowlist, RemoteRefAllowlist::All));
    }

    #[test]
    fn test_loader_create() {
        let loader = SourceLoader::default_config();
        assert_eq!(loader.cache.len(), 0);
    }

    #[test]
    fn test_is_remote_url() {
        let loader = SourceLoader::default_config();

        assert!(loader.is_remote_url("https://example.com/openapi.json"));
        assert!(loader.is_remote_url("http://localhost:8080/api.yaml"));
        assert!(!loader.is_remote_url("./local/openapi.yaml"));
        assert!(!loader.is_remote_url("/absolute/path/openapi.json"));
    }

    #[test]
    fn test_resolve_path_absolute() {
        let config = SourceLoaderConfig::new()
            .with_base_path(PathBuf::from("/base"));
        let loader = SourceLoader::new(config);

        let path = loader.resolve_path("/absolute/path.yaml").unwrap();
        assert_eq!(path, PathBuf::from("/absolute/path.yaml"));
    }

    #[test]
    fn test_resolve_path_relative() {
        let config = SourceLoaderConfig::new()
            .with_base_path(PathBuf::from("/base"));
        let loader = SourceLoader::new(config);

        let path = loader.resolve_path("relative/openapi.yaml").unwrap();
        assert_eq!(path, PathBuf::from("/base/relative/openapi.yaml"));
    }

    #[test]
    fn test_resolve_path_no_base() {
        let loader = SourceLoader::default_config();
        let result = loader.resolve_path("relative.yaml");

        assert!(matches!(
            result,
            Err(SourceLoaderError::FileReadError(_))
        ));
    }

    #[test]
    fn test_extract_openapi_version_31() {
        let loader = SourceLoader::default_config();
        let doc = json!({"openapi": "3.1.0", "info": {"title": "Test"}});

        let version = loader.extract_openapi_version(&doc);
        assert_eq!(version, Some("3.1.0".to_string()));
    }

    #[test]
    fn test_extract_openapi_version_30() {
        let loader = SourceLoader::default_config();
        let doc = json!({"openapi": "3.0.3", "info": {"title": "Test"}});

        let version = loader.extract_openapi_version(&doc);
        assert_eq!(version, Some("3.0.3".to_string()));
    }

    #[test]
    fn test_extract_openapi_version_swagger() {
        let loader = SourceLoader::default_config();
        let doc = json!({"swagger": "2.0", "info": {"title": "Test"}});

        let version = loader.extract_openapi_version(&doc);
        assert_eq!(version, Some("swagger-2.0".to_string()));
    }

    #[test]
    fn test_extract_openapi_version_none() {
        let loader = SourceLoader::default_config();
        let doc = json!({"info": {"title": "Test"}});

        let version = loader.extract_openapi_version(&doc);
        assert!(version.is_none());
    }

    #[test]
    fn test_validate_openapi_valid() {
        let loader = SourceLoader::default_config();
        let source = LoadedSource {
            name: "test".to_string(),
            url: "test.yaml".to_string(),
            document: json!({"openapi": "3.1.0", "info": {"title": "Test"}}),
            openapi_version: Some("3.1.0".to_string()),
        };

        assert!(loader.validate_openapi(&source).is_ok());
    }

    #[test]
    fn test_validate_openapi_invalid() {
        let loader = SourceLoader::default_config();
        let source = LoadedSource {
            name: "test".to_string(),
            url: "test.yaml".to_string(),
            document: json!({"info": {"title": "Test"}}),
            openapi_version: None,
        };

        assert!(loader.validate_openapi(&source).is_err());
    }

    #[test]
    fn test_load_local_file_valid() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.json");

        let content = r#"{"openapi": "3.1.0", "info": {"title": "Test API"}, "paths": {}}"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        let result = loader.load_source("test-api", "openapi.json");
        assert!(result.is_ok());

        let source = result.unwrap();
        assert_eq!(source.name, "test-api");
        assert_eq!(source.openapi_version, Some("3.1.0".to_string()));
    }

    #[test]
    fn test_load_local_file_not_found() {
        let temp_dir = TempDir::new().unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        let result = loader.load_source("test-api", "nonexistent.json");
        assert!(matches!(
            result,
            Err(SourceLoaderError::SourceNotFound(_))
        ));
    }

    #[test]
    fn test_load_local_file_invalid_json() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("invalid.json");

        fs::write(&file_path, "not valid json {{{").unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        let result = loader.load_source("test-api", "invalid.json");
        assert!(matches!(
            result,
            Err(SourceLoaderError::ParseError(_))
        ));
    }

    #[test]
    fn test_load_local_file_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.yaml");

        let content = r#"
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths: {}
"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        let result = loader.load_source("test-api", "openapi.yaml");
        assert!(result.is_ok());

        let source = result.unwrap();
        assert_eq!(source.openapi_version, Some("3.1.0".to_string()));
    }

    #[test]
    fn test_source_caching() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.json");

        let content = r#"{"openapi": "3.1.0", "info": {"title": "Test"}, "paths": {}}"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        // First load
        let result1 = loader.load_source("test", "openapi.json");
        assert!(result1.is_ok());

        // Second load should hit cache
        let result2 = loader.load_source("test", "openapi.json");
        assert!(result2.is_ok());

        // Should be the same cached instance
        assert_eq!(loader.cache.len(), 1);
    }

    #[test]
    fn test_get_source_by_url() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.json");

        let content = r#"{"openapi": "3.1.0", "info": {"title": "Test"}, "paths": {}}"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        loader.load_source("my-api", "openapi.json").unwrap();

        let source = loader.get_source("openapi.json");
        assert!(source.is_some());
        assert_eq!(source.unwrap().name, "my-api");
    }

    #[test]
    fn test_get_source_by_name() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.json");

        let content = r#"{"openapi": "3.1.0", "info": {"title": "Test"}, "paths": {}}"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        loader.load_source("my-api", "openapi.json").unwrap();

        let source = loader.get_source_by_name("my-api");
        assert!(source.is_some());
        assert_eq!(source.unwrap().url, "openapi.json");
    }

    #[test]
    fn test_clear_cache() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("openapi.json");

        let content = r#"{"openapi": "3.1.0", "info": {"title": "Test"}, "paths": {}}"#;
        fs::write(&file_path, content).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        loader.load_source("test", "openapi.json").unwrap();
        assert_eq!(loader.cache.len(), 1);

        loader.clear_cache();
        assert_eq!(loader.cache.len(), 0);
    }

    #[test]
    fn test_load_multiple_sources() {
        let temp_dir = TempDir::new().unwrap();

        // Create multiple OpenAPI files
        for i in 1..=3 {
            let file_path = temp_dir.path().join(format!("api{}.json", i));
            let content = json!({
                "openapi": "3.1.0",
                "info": {"title": format!("API {}", i)},
                "paths": {}
            });
            fs::write(&file_path, content.to_string()).unwrap();
        }

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);

        let sources = vec![
            ("api1", "api1.json"),
            ("api2", "api2.json"),
            ("api3", "api3.json"),
        ];

        let results = loader.load_sources(sources.iter().map(|(n, u)| (*n, *u)));
        assert!(results.is_ok());
        assert_eq!(results.unwrap().len(), 3);
        assert_eq!(loader.cache.len(), 3);
    }

    #[test]
    fn test_remote_url_blocked_by_default() {
        let mut loader = SourceLoader::default_config();

        let result = loader.load_source("remote", "https://example.com/openapi.json");
        assert!(matches!(
            result,
            Err(SourceLoaderError::RemoteNotAllowed(_))
        ));
    }

    #[test]
    fn test_remote_url_with_allowlist() {
        let config = SourceLoaderConfig::new()
            .with_allowlist(RemoteRefAllowlist::Pattern("https://example.com/**".to_string()));
        let mut loader = SourceLoader::new(config);

        // This will fail with network error (no actual fetch), but not with RemoteNotAllowed
        let result = loader.load_source("remote", "https://example.com/openapi.json");
        // Should NOT be RemoteNotAllowed error
        if let Err(SourceLoaderError::RemoteNotAllowed(_)) = result {
            panic!("Should not be blocked by allowlist");
        }
        // Will be NetworkError instead
        assert!(matches!(result, Err(SourceLoaderError::NetworkError(_))));
    }
}
