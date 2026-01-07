//! $ref resolution module - JSON Pointer fragment resolution

pub mod cross_spec;
pub mod dependency_graph;

use serde_json::Value;
use thiserror::Error;
use std::time::Duration;
use std::collections::HashMap;

/// Remote ref allowlist pattern
#[derive(Debug, Clone)]
pub enum RemoteRefAllowlist {
    /// No remote refs allowed
    None,
    /// Allow all remote refs
    All,
    /// Allow refs matching a glob pattern (e.g., "https://example.com/**")
    Pattern(String),
}

impl RemoteRefAllowlist {
    /// Check if a remote URI is allowed by this allowlist
    pub fn allows(&self, uri: &str) -> bool {
        match self {
            RemoteRefAllowlist::None => false,
            RemoteRefAllowlist::All => true,
            RemoteRefAllowlist::Pattern(pattern) => {
                // Simple glob matching: ** matches any sequence, * matches any segment
                // For now, implement basic prefix matching for common patterns
                if pattern.ends_with("/**") {
                    let prefix = &pattern[..pattern.len() - 3];
                    uri.starts_with(prefix)
                } else if pattern.contains('*') {
                    // For patterns with * in the middle, do basic matching
                    // Split by * and check parts
                    let parts: Vec<&str> = pattern.split('*').collect();
                    if parts.len() == 2 {
                        uri.starts_with(parts[0]) && uri.ends_with(parts[1])
                    } else {
                        // Fallback to exact match for complex patterns
                        uri == pattern
                    }
                } else {
                    // Exact match
                    uri == pattern
                }
            }
        }
    }
}

/// Configuration for network fetch operations
#[derive(Debug, Clone)]
pub struct FetchConfig {
    /// Maximum response size in bytes (default: 1MB)
    pub max_response_size: usize,
    /// Request timeout in seconds (default: 30s)
    pub timeout: Duration,
    /// Only allow HTTPS URLs (default: true for security)
    pub https_only: bool,
    /// Block private/internal network ranges (default: true for SSRF protection)
    pub block_private_networks: bool,
}

impl Default for FetchConfig {
    fn default() -> Self {
        Self {
            max_response_size: 1024 * 1024, // 1MB
            timeout: Duration::from_secs(30),
            https_only: true,
            block_private_networks: true,
        }
    }
}

impl FetchConfig {
    /// Create a new FetchConfig with custom settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Set maximum response size
    pub fn with_max_response_size(mut self, size: usize) -> Self {
        self.max_response_size = size;
        self
    }

    /// Set request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Enable or disable HTTPS-only mode
    pub fn with_https_only(mut self, https_only: bool) -> Self {
        self.https_only = https_only;
        self
    }

    /// Enable or disable private network blocking
    pub fn with_block_private_networks(mut self, block: bool) -> Self {
        self.block_private_networks = block;
        self
    }
}

/// Cache for $ref resolution results
///
/// This cache stores resolved references to avoid redundant resolution work.
/// It is keyed by the absolute reference string (document URI + fragment).
///
/// # Example
/// ```ignore
/// let mut cache = RefCache::new();
/// let resolved = cache.resolve("#/components/schemas/User", || {
///     // Expensive resolution logic
///     resolve_local_ref(&doc, "#/components/schemas/User")
/// });
/// ```
#[derive(Debug, Clone)]
pub struct RefCache<'a> {
    /// Cached resolved references, keyed by absolute ref string
    /// Stores references to the resolved values (borrowed from the document)
    cache: HashMap<String, &'a Value>,
}

impl<'a> RefCache<'a> {
    /// Create a new empty $ref resolution cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Resolve a $ref with caching
    ///
    /// If the ref has been resolved before, returns the cached result.
    /// Otherwise, calls the provided resolution function and caches the result.
    ///
    /// # Arguments
    /// * `ref_value` - The $ref string value (e.g., "#/components/schemas/User")
    /// * `resolver` - Function that resolves the ref if not in cache
    ///
    /// # Returns
    /// The resolved value, or an error if resolution fails
    pub fn resolve<F>(
        &mut self,
        ref_value: &str,
        resolver: F,
    ) -> Result<&'a Value, RefError>
    where
        F: FnOnce() -> Result<&'a Value, RefError>,
    {
        // Check cache first
        if let Some(cached) = self.cache.get(ref_value) {
            return Ok(cached);
        }

        // Resolve the ref
        let resolved = resolver()?;

        // Cache the result
        self.cache.insert(ref_value.to_string(), resolved);

        Ok(resolved)
    }

    /// Check if a ref is in the cache
    pub fn contains(&self, ref_value: &str) -> bool {
        self.cache.contains_key(ref_value)
    }

    /// Get the number of cached refs
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Check if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// Clear the cache
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Get an iterator over cached ref keys
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.cache.keys()
    }
}

impl<'a> Default for RefCache<'a> {
    fn default() -> Self {
        Self::new()
    }
}

/// Fetch a remote $ref from a URL with SSRF protections
///
/// This function implements secure network fetching with:
/// - HTTPS-only enforcement (configurable)
/// - Private network blocking (SSRF protection)
/// - Response size limits
/// - Request timeouts
/// - Proper error handling
///
/// # Arguments
/// * `url` - The URL to fetch
/// * `config` - Fetch configuration
///
/// # Returns
/// The fetched JSON value or an error
pub fn fetch_remote_ref(url: &str, config: &FetchConfig) -> Result<Value, RefError> {
    // HTTPS-only check
    if config.https_only && !url.starts_with("https://") {
        return Err(RefError::NetworkFetchError(
            url.to_string(),
            "HTTP not allowed (HTTPS required)".to_string(),
        ));
    }

    // Block private/internal networks (SSRF protection)
    if config.block_private_networks {
        if let Err(e) = check_ssrf_protection(url) {
            return Err(RefError::NetworkFetchError(url.to_string(), e));
        }
    }

    // Parse URL to validate it
    let parsed_url = url::Url::parse(url).map_err(|e| {
        RefError::NetworkFetchError(url.to_string(), format!("Invalid URL: {}", e))
    })?;

    // Build HTTP client with timeout
    let agent = ureq::AgentBuilder::new()
        .timeout(config.timeout)
        .build();

    // Make the request
    let response = agent.get(parsed_url.as_str())
        .call()
        .map_err(|e| {
            RefError::NetworkFetchError(url.to_string(), format!("Request failed: {}", e))
        })?;

    // Get the response status - ureq returns error for non-2xx status
    let status = response.status();
    if status != 200 {
        return Err(RefError::NetworkFetchError(
            url.to_string(),
            format!("HTTP error: {}", status),
        ));
    }

    // Check content length header if available
    if let Some(len) = response.header("content-length") {
        if let Ok(size) = len.parse::<usize>() {
            if size > config.max_response_size {
                return Err(RefError::NetworkFetchError(
                    url.to_string(),
                    format!("Response too large: {} bytes (max: {})", size, config.max_response_size),
                ));
            }
        }
    }

    // Read response body as string
    let text = response.into_string()
        .map_err(|e| {
            RefError::NetworkFetchError(url.to_string(), format!("Failed to read response: {}", e))
        })?;

    // Check if we hit the size limit
    if text.len() >= config.max_response_size {
        return Err(RefError::NetworkFetchError(
            url.to_string(),
            format!("Response too large: exceeded {} bytes", config.max_response_size),
        ));
    }

    // Parse as JSON
    let value: Value = serde_json::from_str(&text).map_err(|e| {
        RefError::NetworkFetchError(url.to_string(), format!("Invalid JSON: {}", e))
    })?;

    Ok(value)
}

/// Check if a URL violates SSRF protection rules
///
/// Blocks access to:
/// - localhost (127.0.0.1, ::1)
/// - Private network ranges (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16)
/// - Link-local addresses (169.254.0.0/16)
/// - Internal/bogon routes
fn check_ssrf_protection(url: &str) -> Result<(), String> {
    let parsed = url::Url::parse(url).map_err(|e| format!("Invalid URL: {}", e))?;

    // Only allow http/https schemes
    match parsed.scheme() {
        "http" | "https" => {},
        _ => return Err(format!("Unsupported scheme: {}", parsed.scheme())),
    }

    // Get host
    let host = parsed.host_str().ok_or("Missing host")?;

    // Check for localhost variants
    if is_localhost(host) {
        return Err("Localhost access blocked".to_string());
    }

    // Try to resolve as IP address
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        if is_private_ip(ip) {
            return Err("Private network access blocked".to_string());
        }
    }

    Ok(())
}

/// Check if a hostname is a localhost variant
fn is_localhost(host: &str) -> bool {
    let host_lower = host.to_lowercase();
    host_lower == "localhost"
        || host_lower == "127.0.0.1"
        || host_lower == "::1"
        || host_lower.starts_with("127.")
        || host == "[::1]"
}

/// Check if an IP address is in a private range
fn is_private_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ipv4) => {
            let octets = ipv4.octets();
            // 10.0.0.0/8
            if octets[0] == 10 {
                return true;
            }
            // 172.16.0.0/12
            if octets[0] == 172 && octets[1] >= 16 && octets[1] <= 31 {
                return true;
            }
            // 192.168.0.0/16
            if octets[0] == 192 && octets[1] == 168 {
                return true;
            }
            // 127.0.0.0/8 (loopback)
            if octets[0] == 127 {
                return true;
            }
            // 169.254.0.0/16 (link-local)
            if octets[0] == 169 && octets[1] == 254 {
                return true;
            }
            false
        }
        std::net::IpAddr::V6(ipv6) => {
            let segments = ipv6.segments();
            // ::1 (loopback)
            if ipv6.is_loopback() {
                return true;
            }
            // fc00::/7 (unique local)
            if (segments[0] & 0xfe00) == 0xfc00 {
                return true;
            }
            // fe80::/10 (link-local)
            if (segments[0] & 0xffc0) == 0xfe80 {
                return true;
            }
            false
        }
    }
}

/// Parsed/normalized document node
pub type Node = serde_json::Value;

/// Error type for this module
pub type Error = Box<dyn std::error::Error>;

/// Errors that can occur during $ref resolution
#[derive(Debug, Error)]
pub enum RefError {
    #[error("Invalid $ref format: '{0}'")]
    InvalidRefFormat(String),

    #[error("Reference not found: '{0}'")]
    RefNotFound(String),

    #[error("Invalid JSON Pointer: '{0}'")]
    InvalidJsonPointer(String),

    #[error("Reference cycle detected: {0}")]
    CycleDetected(String),

    #[error("Remote references are not allowed: '{0}'")]
    RemoteRefNotAllowed(String),

    #[error("Remote reference not in allowlist: '{0}'")]
    RemoteRefNotInAllowlist(String),

    #[error("Network fetch failed for '{0}': {1}")]
    NetworkFetchError(String, String),

    #[error("Maximum reference depth exceeded: {0}")]
    MaxDepthExceeded(usize),

    #[error("Maximum reference count exceeded: {0}")]
    MaxCountExceeded(usize),
}

impl RefError {
    /// Returns a deterministic sort key for ordering errors consistently
    ///
    /// The ordering is:
    /// 1. Error type (by declaration order in enum)
    /// 2. For errors with string values: alphabetical by message
    /// 3. For errors with numeric values: ascending by value
    pub(crate) fn sort_key(&self) -> (usize, SortValue) {
        let type_id = match self {
            RefError::InvalidRefFormat(_) => 0,
            RefError::RefNotFound(_) => 1,
            RefError::InvalidJsonPointer(_) => 2,
            RefError::CycleDetected(_) => 3,
            RefError::RemoteRefNotAllowed(_) => 4,
            RefError::RemoteRefNotInAllowlist(_) => 5,
            RefError::NetworkFetchError(_, _) => 6,
            RefError::MaxDepthExceeded(_) => 7,
            RefError::MaxCountExceeded(_) => 8,
        };
        let value_key = match self {
            RefError::InvalidRefFormat(s) => SortValue::String(s.clone()),
            RefError::RefNotFound(s) => SortValue::String(s.clone()),
            RefError::InvalidJsonPointer(s) => SortValue::String(s.clone()),
            RefError::CycleDetected(s) => SortValue::String(s.clone()),
            RefError::RemoteRefNotAllowed(s) => SortValue::String(s.clone()),
            RefError::RemoteRefNotInAllowlist(s) => SortValue::String(s.clone()),
            RefError::NetworkFetchError(url, _) => SortValue::String(url.clone()),
            RefError::MaxDepthExceeded(n) => SortValue::Number(*n),
            RefError::MaxCountExceeded(n) => SortValue::Number(*n),
        };
        (type_id, value_key)
    }
}

/// Sort value for errors - either string or numeric
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SortValue {
    String(String),
    Number(usize),
}

// Implement PartialEq and Eq for deterministic ordering
impl PartialEq for RefError {
    fn eq(&self, other: &Self) -> bool {
        self.sort_key() == other.sort_key()
    }
}

impl Eq for RefError {}

// Implement Ord and PartialOrd for sorting
impl PartialOrd for RefError {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RefError {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

/// Parsed $ref components: (optional_document_uri, json_pointer_fragment)
pub type ParsedRef = (Option<String>, Option<String>);

/// Parse a $ref value into its components
///
/// $ref values can be:
/// - Local JSON Pointer: "#/components/schemas/User"
/// - Remote URL: "https://example.com/schema.yaml#/components/schemas/User"
/// - Remote file: "./common.yaml#/components/schemas/Error"
///
/// This function returns the optional document URI and the JSON Pointer fragment.
pub fn parse_ref(ref_value: &str) -> Result<ParsedRef, RefError> {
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
        return Err(RefError::InvalidRefFormat(ref_value.to_string()));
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
        Err(RefError::InvalidRefFormat(ref_value.to_string()))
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
    if trimmed.starts_with("./") || trimmed.starts_with("../") {
        return true;
    }

    // Check if it looks like a file reference (contains # but not at start)
    // This handles cases like "doc2.yaml#/components/schemas/Profile"
    if trimmed.contains('#') && !trimmed.starts_with('#') {
        return true;
    }

    false
}

/// Resolve a JSON Pointer against a document root
///
/// JSON Pointer is a string syntax for identifying a specific value within a JSON document.
/// See RFC 6901: https://datatracker.ietf.org/doc/html/rfc6901
///
/// Examples:
/// - ""           -> document root
/// - "/users"     -> key "users" at root
/// - "/users/0"   -> first element of "users" array
/// - "/components/schemas/User" -> nested path
pub fn resolve_json_pointer<'a>(doc: &'a Value, pointer: &str) -> Result<&'a Value, RefError> {
    if pointer == "/" || pointer == "" {
        return Ok(doc);
    }

    // Must start with /
    if !pointer.starts_with('/') {
        return Err(RefError::InvalidJsonPointer(pointer.to_string()));
    }

    // Split by / and traverse
    let tokens: Vec<&str> = pointer[1..].split('/').collect();
    let mut current = doc;

    for token in tokens {
        // Unescape JSON Pointer escapes (~1 for /, ~0 for ~)
        let unescaped = unescape_json_pointer(token);

        current = match current {
            Value::Object(map) => map.get(&unescaped)
                .ok_or_else(|| RefError::RefNotFound(format!("{}/{}", pointer, unescaped)))?,
            Value::Array(arr) => {
                // Array indices must be numeric
                let idx: usize = unescaped.parse()
                    .map_err(|_| RefError::InvalidJsonPointer(format!("{} - '{}' is not a valid array index", pointer, unescaped)))?;

                arr.get(idx)
                    .ok_or_else(|| RefError::RefNotFound(format!("{}[{}] - array index out of bounds", pointer, idx)))?
            }
            _ => return Err(RefError::RefNotFound(format!("{} - cannot index into primitive value", pointer))),
        };
    }

    Ok(current)
}

/// Unescape a JSON Pointer token
///
/// JSON Pointer uses ~1 for / and ~0 for ~
fn unescape_json_pointer(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

/// Escape a string for use in a JSON Pointer
pub fn escape_json_pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// Resolve a local $ref within a document
///
/// This function parses the $ref value and resolves it against the document root.
/// Only local references (starting with #) are supported by this function.
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value (e.g., "#/components/schemas/User")
///
/// # Returns
/// A reference to the resolved value, or an error if the reference is invalid
pub fn resolve_local_ref<'a>(doc: &'a Value, ref_value: &str) -> Result<&'a Value, RefError> {
    resolve_local_ref_with_bounds(doc, ref_value, &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None)
}

/// Resolve a local $ref with bounds checking
///
/// This function resolves a $ref with cycle detection, depth limits, count limits, and allowlist checking.
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value to resolve
/// * `path` - The current resolution path (for cycle detection)
/// * `max_depth` - Maximum resolution depth (to prevent deep chains)
/// * `max_count` - Maximum total number of $ref resolutions (to prevent excessive traversal)
/// * `allowlist` - Remote ref allowlist (for allowing specific remote refs)
pub fn resolve_local_ref_with_bounds<'a>(
    doc: &'a Value,
    ref_value: &str,
    path: &mut Vec<String>,
    max_depth: usize,
    max_count: usize,
    allowlist: &RemoteRefAllowlist,
) -> Result<&'a Value, RefError> {
    resolve_local_ref_with_depth_and_count(doc, ref_value, path, 0, max_depth, 0, max_count, allowlist)
}

/// Internal resolution function with depth and count tracking
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value to resolve
/// * `path` - The current resolution path (for cycle detection)
/// * `current_depth` - Current depth in the resolution chain
/// * `max_depth` - Maximum allowed depth (0 means no nested refs allowed)
/// * `current_count` - Current number of $ref resolutions performed
/// * `max_count` - Maximum total number of $ref resolutions allowed
/// * `allowlist` - Remote ref allowlist
fn resolve_local_ref_with_depth_and_count<'a>(
    doc: &'a Value,
    ref_value: &str,
    path: &mut Vec<String>,
    current_depth: usize,
    max_depth: usize,
    current_count: usize,
    max_count: usize,
    allowlist: &RemoteRefAllowlist,
) -> Result<&'a Value, RefError> {
    // Parse the $ref value
    let (uri, fragment) = parse_ref(ref_value)?;

    // Check for remote reference against allowlist
    if let Some(uri_str) = uri {
        if allowlist.allows(&uri_str) {
            // Remote ref is allowed but full integration requires document caching
            // TODO: Integrate fetch_remote_ref() with document cache
            return Err(RefError::RemoteRefNotAllowed(format!("Remote ref fetch requires document cache: {}", uri_str)));
        } else {
            return Err(RefError::RemoteRefNotInAllowlist(ref_value.to_string()));
        }
    }

    // Get the JSON Pointer fragment
    let fragment = fragment.ok_or_else(|| {
        RefError::InvalidRefFormat(ref_value.to_string())
    })?;

    // Check for cycle: if this fragment is already in our path, we have a cycle
    if let Some(idx) = path.iter().position(|p| p == &fragment) {
        // Build a readable cycle path
        let cycle_path: Vec<&str> = path[idx..].iter().map(|s| s.as_str()).collect();
        let cycle_path_str = cycle_path.iter().map(|s| format!("#{}", s)).collect::<Vec<_>>().join(" -> ");
        return Err(RefError::CycleDetected(format!("{} -> {}", cycle_path_str, ref_value)));
    }

    // Add current fragment to path
    path.push(fragment.clone());

    // Resolve the JSON Pointer
    let resolved = resolve_json_pointer(doc, &fragment)?;

    // Check if the resolved value itself contains a $ref
    if let Some(nested_ref) = resolved.get("$ref") {
        if let Some(nested_ref_str) = nested_ref.as_str() {
            // Increment count for the next resolution (only when following nested refs)
            let next_count = current_count + 1;

            // Check count limit before following nested ref
            if next_count > max_count {
                path.pop();
                return Err(RefError::MaxCountExceeded(max_count));
            }

            // Check depth limit before following nested ref
            let next_depth = current_depth + 1;
            if next_depth > max_depth {
                path.pop();
                return Err(RefError::MaxDepthExceeded(max_depth));
            }

            // Recursively resolve the nested $ref with increased depth and count
            // Note: this uses the same doc (local refs only)
            let result = resolve_local_ref_with_depth_and_count(
                doc,
                nested_ref_str,
                path,
                next_depth,
                max_depth,
                next_count,
                max_count,
                allowlist,
            )?;
            // Pop the current path after successful nested resolution
            path.pop();
            return Ok(result);
        }
    }

    // Pop the current path before returning
    path.pop();

    Ok(resolved)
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
    fn test_parse_ref_root() {
        let (uri, fragment) = parse_ref("#").unwrap();
        assert!(uri.is_none());
        assert_eq!(fragment, Some("/".to_string()));
    }

    #[test]
    fn test_parse_ref_no_hash() {
        let result = parse_ref("/components/schemas/User");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_ref_invalid_no_slash() {
        let result = parse_ref("#components/schemas/User");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_ref_remote() {
        let (uri, fragment) = parse_ref("https://example.com/schema.yaml#/components/schemas/User").unwrap();
        assert_eq!(uri, Some("https://example.com/schema.yaml".to_string()));
        assert_eq!(fragment, Some("/components/schemas/User".to_string()));
    }

    #[test]
    fn test_parse_ref_relative_file() {
        let (uri, fragment) = parse_ref("./common.yaml#/definitions/Error").unwrap();
        assert_eq!(uri, Some("./common.yaml".to_string()));
        assert_eq!(fragment, Some("/definitions/Error".to_string()));
    }

    #[test]
    fn test_is_remote_ref() {
        assert!(is_remote_ref("https://example.com/schema.yaml"));
        assert!(is_remote_ref("http://localhost:8080/api.json#/defs"));
        assert!(is_remote_ref("./common.yaml"));
        assert!(is_remote_ref("../shared/types.json"));
        assert!(is_remote_ref("doc2.yaml#/components/schemas/Profile"));
        assert!(!is_remote_ref("#/components/schemas/User"));
        assert!(!is_remote_ref("#"));
    }

    #[test]
    fn test_resolve_json_pointer_root() {
        let doc = json!({"key": "value"});
        let result = resolve_json_pointer(&doc, "/").unwrap();
        assert_eq!(result, &doc);
    }

    #[test]
    fn test_resolve_json_pointer_nested() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                }
            }
        });

        let result = resolve_json_pointer(&doc, "/components/schemas/User").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"].is_object());
    }

    #[test]
    fn test_resolve_json_pointer_array() {
        let doc = json!({
            "items": [
                {"name": "first"},
                {"name": "second"}
            ]
        });

        let result = resolve_json_pointer(&doc, "/items/0").unwrap();
        assert_eq!(result["name"], "first");

        let result = resolve_json_pointer(&doc, "/items/1").unwrap();
        assert_eq!(result["name"], "second");
    }

    #[test]
    fn test_resolve_json_pointer_not_found() {
        let doc = json!({"key": "value"});
        let result = resolve_json_pointer(&doc, "/nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_json_pointer_invalid_index() {
        let doc = json!({"items": []});
        let result = resolve_json_pointer(&doc, "/items/0");
        assert!(result.is_err());

        let result = resolve_json_pointer(&doc, "/items/abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_json_pointer_with_tilde_escape() {
        let doc = json!({
            "a~b": "value1",
            "a/b": "value2"
        });

        // ~0 encodes to ~, ~1 encodes to /
        let result = resolve_json_pointer(&doc, "/a~0b").unwrap();
        assert_eq!(result, "value1");

        let result = resolve_json_pointer(&doc, "/a~1b").unwrap();
        assert_eq!(result, "value2");
    }

    #[test]
    fn test_unescape_json_pointer() {
        assert_eq!(unescape_json_pointer("a~0b"), "a~b");
        assert_eq!(unescape_json_pointer("a~1b"), "a/b");
        assert_eq!(unescape_json_pointer("a~1~0b"), "a/~b");
        assert_eq!(unescape_json_pointer("normal"), "normal");
    }

    #[test]
    fn test_escape_json_pointer() {
        assert_eq!(escape_json_pointer("a~b"), "a~0b");
        assert_eq!(escape_json_pointer("a/b"), "a~1b");
        assert_eq!(escape_json_pointer("a/~b"), "a~1~0b");
        assert_eq!(escape_json_pointer("normal"), "normal");
    }

    #[test]
    fn test_resolve_local_ref_simple() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/User").unwrap();
        assert_eq!(result["type"], "object");
    }

    #[test]
    fn test_resolve_local_ref_root() {
        let doc = json!({"openapi": "3.1.0"});
        let result = resolve_local_ref(&doc, "#").unwrap();
        assert_eq!(result["openapi"], "3.1.0");
    }

    #[test]
    fn test_resolve_local_ref_remote_rejected() {
        let doc = json!({});
        let result = resolve_local_ref(&doc, "https://example.com/schema.yaml");
        // Remote refs are not in allowlist by default
        assert!(matches!(result, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_resolve_local_ref_nested() {
        let doc = json!({
            "$defs": {
                "base": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"}
                    }
                },
                "extended": {
                    "allOf": [{"$ref": "#/$defs/base"}],
                    "properties": {
                        "name": {"type": "string"}
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/base").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"]["id"].is_object());
    }

    // Tests for cycle detection

    #[test]
    fn test_resolve_local_ref_direct_cycle() {
        // A -> A (direct self-reference)
        let doc = json!({
            "components": {
                "schemas": {
                    "Circular": {
                        "$ref": "#/components/schemas/Circular"
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/Circular");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_resolve_local_ref_two_node_cycle() {
        // A -> B -> A
        let doc = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "#/components/schemas/B"},
                    "B": {"$ref": "#/components/schemas/A"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/A");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));

        // Check the error message contains the cycle path
        if let Err(RefError::CycleDetected(msg)) = result {
            assert!(msg.contains("A"));
            assert!(msg.contains("B"));
        }
    }

    #[test]
    fn test_resolve_local_ref_three_node_cycle() {
        // A -> B -> C -> B
        let doc = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "#/components/schemas/B"},
                    "B": {"$ref": "#/components/schemas/C"},
                    "C": {"$ref": "#/components/schemas/B"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/A");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_resolve_local_ref_chain_no_cycle() {
        // A -> B -> C -> D (linear chain, no cycle)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/A").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_chain_with_final_value() {
        // A -> B -> C -> (actual schema)
        let doc = json!({
            "components": {
                "schemas": {
                    "UserRef": {"$ref": "#/components/schemas/UserBase"},
                    "UserBase": {"$ref": "#/components/schemas/User"},
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"}
                        }
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/UserRef").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"]["id"].is_object());
    }

    #[test]
    fn test_resolve_local_ref_self_referencing_cycle() {
        // Self-referencing schemas through $ref create cycles
        let doc = json!({
            "components": {
                "schemas": {
                    "Node": {
                        "type": "object",
                        "properties": {
                            "value": {"type": "string"},
                            "next": {"$ref": "#/components/schemas/Node"}
                        }
                    }
                }
            }
        });

        // This creates a cycle when resolving: Node -> Node (through properties.next)
        // Note: Our current implementation only detects $ref cycles at the top level,
        // not nested within properties. This test documents current behavior.
        let result = resolve_local_ref(&doc, "#/components/schemas/Node");
        // Currently returns the schema object (doesn't traverse into properties)
        assert!(result.is_ok());
        assert_eq!(result.unwrap()["type"], "object");
    }

    #[test]
    fn test_resolve_local_ref_no_false_positive() {
        // Ensure we don't detect cycles when there are none
        let doc = json!({
            "components": {
                "schemas": {
                    "Common": {"type": "string"},
                    "User": {"$ref": "#/components/schemas/Common"},
                    "Post": {"$ref": "#/components/schemas/Common"}
                }
            }
        });

        // Both User and Post should resolve to Common without cycles
        let result1 = resolve_local_ref(&doc, "#/components/schemas/User").unwrap();
        assert_eq!(result1["type"], "string");

        let result2 = resolve_local_ref(&doc, "#/components/schemas/Post").unwrap();
        assert_eq!(result2["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_multiple_chains_no_cycle() {
        // Multiple schemas pointing to the same base
        let doc = json!({
            "$defs": {
                "Base": {
                    "type": "object",
                    "properties": {"id": {"type": "string"}}
                },
                "A": {"$ref": "#/$defs/Base"},
                "B": {"$ref": "#/$defs/Base"},
                "C": {"$ref": "#/$defs/Base"}
            }
        });

        // All should resolve successfully
        let result_a = resolve_local_ref(&doc, "#/$defs/A").unwrap();
        assert_eq!(result_a["type"], "object");

        let result_b = resolve_local_ref(&doc, "#/$defs/B").unwrap();
        assert_eq!(result_b["type"], "object");

        let result_c = resolve_local_ref(&doc, "#/$defs/C").unwrap();
        assert_eq!(result_c["type"], "object");
    }

    // Tests for depth bounds

    #[test]
    fn test_resolve_local_ref_depth_limit_zero() {
        // max_depth=0 allows initial lookup but no nested $refs
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None);
        // Depth 0 means we can lookup A, but can't follow nested $ref to B
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(0))));
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_one() {
        // max_depth=1 should allow one level of $ref resolution
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 1, usize::MAX, &RemoteRefAllowlist::None);
        // Depth 1 allows A -> B (depth 1), but not B -> C (would be depth 2)
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(1))));
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_sufficient() {
        // max_depth=3 should allow A -> B -> C -> D (3 nested refs)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 3, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_depth_default_unlimited() {
        // Default resolve_local_ref should have effectively unlimited depth
        let doc = json!({
            "$defs": {
                "L1": {"$ref": "#/$defs/L2"},
                "L2": {"$ref": "#/$defs/L3"},
                "L3": {"$ref": "#/$defs/L4"},
                "L4": {"$ref": "#/$defs/L5"},
                "L5": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/L1").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_with_cycle() {
        // Depth limit should take precedence over cycle detection
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/A"}
            }
        });

        // With depth limit 2, we should hit depth limit before cycle
        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 2, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(2))));
    }

    #[test]
    fn test_resolve_local_ref_no_ref_no_depth_cost() {
        // Resolving a value without $ref should not count against depth
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_max_depth_exceeded_error_message() {
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None);
        if let Err(RefError::MaxDepthExceeded(depth)) = result {
            assert_eq!(depth, 0);
        } else {
            panic!("Expected MaxDepthExceeded error");
        }
    }

    // Tests for count bounds

    #[test]
    fn test_resolve_local_ref_count_limit_zero() {
        // max_count=0 means no $ref resolutions allowed
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None);
        // Count 0 means we can't resolve any $refs at all
        assert!(matches!(result, Err(RefError::MaxCountExceeded(0))));
    }

    #[test]
    fn test_resolve_local_ref_count_limit_one() {
        // max_count=1 should allow one $ref resolution
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 1, &RemoteRefAllowlist::None);
        // Count 1 allows A -> B (1 resolution), but not B -> C (would be 2)
        assert!(matches!(result, Err(RefError::MaxCountExceeded(1))));
    }

    #[test]
    fn test_resolve_local_ref_count_limit_sufficient() {
        // max_count=3 should allow A -> B -> C -> D (3 resolutions)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 3, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_count_default_unlimited() {
        // Default resolve_local_ref should have effectively unlimited count
        let doc = json!({
            "$defs": {
                "L1": {"$ref": "#/$defs/L2"},
                "L2": {"$ref": "#/$defs/L3"},
                "L3": {"$ref": "#/$defs/L4"},
                "L4": {"$ref": "#/$defs/L5"},
                "L5": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/L1").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_count_limit_with_cycle() {
        // Count limit should trigger before cycle detection
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/A"}
            }
        });

        // With count limit 2, we should hit count limit before cycle
        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 2, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::MaxCountExceeded(2))));
    }

    #[test]
    fn test_resolve_local_ref_no_ref_no_count_cost() {
        // Resolving a value without $ref should not count against count
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_max_count_exceeded_error_message() {
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None);
        if let Err(RefError::MaxCountExceeded(count)) = result {
            assert_eq!(count, 0);
        } else {
            panic!("Expected MaxCountExceeded error");
        }
    }

    #[test]
    fn test_resolve_local_ref_depth_and_count_limits_together() {
        // Test that both limits work together
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        // Depth limit should trigger first
        let result1 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 1, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result1, Err(RefError::MaxDepthExceeded(1))));

        // Count limit should trigger first
        let result2 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 1, &RemoteRefAllowlist::None);
        assert!(matches!(result2, Err(RefError::MaxCountExceeded(1))));

        // Both limits should be sufficient
        let result3 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 5, 5, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result3["type"], "string");
    }

    // Tests for remote ref allowlist

    #[test]
    fn test_allowlist_none_blocks_all_remotes() {
        // Default allowlist (None) should block all remote refs
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_all_allows_any_remote() {
        // All allowlist should allow any remote ref (but return not implemented error)
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::All);
        assert!(matches!(result, Err(RefError::RemoteRefNotAllowed(_))));
    }

    #[test]
    fn test_allowlist_pattern_prefix_match() {
        // Pattern allowlist with ** should match prefix
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Should allow
        let result1 = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string()));
        assert!(matches!(result1, Err(RefError::RemoteRefNotAllowed(_))));

        // Should not allow different domain
        let result2 = resolve_local_ref_with_bounds(&doc, "https://other.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string()));
        assert!(matches!(result2, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_pattern_exact_match() {
        // Pattern allowlist without wildcards should require exact match
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Exact match should be allowed
        let result1 = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/schema.json".to_string()));
        assert!(matches!(result1, Err(RefError::RemoteRefNotAllowed(_))));

        // Different path should not be allowed
        let result2 = resolve_local_ref_with_bounds(&doc, "https://example.com/other.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/schema.json".to_string()));
        assert!(matches!(result2, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_pattern_wildcard_middle() {
        // Pattern with * in the middle should match prefix and suffix
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/v1/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/*.json".to_string()));
        assert!(matches!(result, Err(RefError::RemoteRefNotAllowed(_))));
    }

    #[test]
    fn test_local_refs_work_with_any_allowlist() {
        // Local refs should work regardless of allowlist setting
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Local refs should work with None allowlist
        let result1 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result1["type"], "string");

        // Local refs should work with All allowlist
        let result2 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::All).unwrap();
        assert_eq!(result2["type"], "string");

        // Local refs should work with Pattern allowlist
        let result3 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string())).unwrap();
        assert_eq!(result3["type"], "string");
    }

    // Tests for deterministic error ordering

    #[test]
    fn test_ref_error_ordering_by_type() {
        // Errors should be ordered by type first
        let err1 = RefError::InvalidRefFormat("test".to_string());
        let err2 = RefError::RefNotFound("test".to_string());
        let err3 = RefError::MaxDepthExceeded(5);

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0].sort_key().0, err1.sort_key().0);
        assert_eq!(errors[1].sort_key().0, err2.sort_key().0);
        assert_eq!(errors[2].sort_key().0, err3.sort_key().0);
    }

    #[test]
    fn test_ref_error_ordering_by_value_string() {
        // String errors of same type should be ordered alphabetically
        let err1 = RefError::RemoteRefNotAllowed("https://a.com".to_string());
        let err2 = RefError::RemoteRefNotAllowed("https://b.com".to_string());
        let err3 = RefError::RemoteRefNotAllowed("https://c.com".to_string());

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0], &err1);
        assert_eq!(errors[1], &err2);
        assert_eq!(errors[2], &err3);
    }

    #[test]
    fn test_ref_error_ordering_by_value_numeric() {
        // Numeric errors should be ordered ascending
        let err1 = RefError::MaxDepthExceeded(1);
        let err2 = RefError::MaxDepthExceeded(5);
        let err3 = RefError::MaxDepthExceeded(10);

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0], &err1);
        assert_eq!(errors[1], &err2);
        assert_eq!(errors[2], &err3);
    }

    #[test]
    fn test_ref_error_equality() {
        // Errors with same type and value should be equal
        let err1 = RefError::MaxDepthExceeded(5);
        let err2 = RefError::MaxDepthExceeded(5);
        assert_eq!(err1, err2);

        let err3 = RefError::RemoteRefNotAllowed("https://example.com".to_string());
        let err4 = RefError::RemoteRefNotAllowed("https://example.com".to_string());
        assert_eq!(err3, err4);
    }

    #[test]
    fn test_ref_error_partial_ord() {
        // PartialOrd should behave consistently with Ord
        let err1 = RefError::InvalidRefFormat("a".to_string());
        let err2 = RefError::InvalidRefFormat("b".to_string());

        assert_eq!(err1.partial_cmp(&err2), Some(std::cmp::Ordering::Less));
        assert_eq!(err2.partial_cmp(&err1), Some(std::cmp::Ordering::Greater));
        assert_eq!(err1.partial_cmp(&err1), Some(std::cmp::Ordering::Equal));
    }

    // Tests for network fetch functionality

    #[test]
    fn test_fetch_config_default() {
        let config = FetchConfig::default();
        assert_eq!(config.max_response_size, 1024 * 1024); // 1MB
        assert_eq!(config.timeout, Duration::from_secs(30));
        assert!(config.https_only);
        assert!(config.block_private_networks);
    }

    #[test]
    fn test_fetch_config_builders() {
        let config = FetchConfig::new()
            .with_max_response_size(2048)
            .with_timeout(Duration::from_secs(60))
            .with_https_only(false)
            .with_block_private_networks(false);

        assert_eq!(config.max_response_size, 2048);
        assert_eq!(config.timeout, Duration::from_secs(60));
        assert!(!config.https_only);
        assert!(!config.block_private_networks);
    }

    #[test]
    fn test_fetch_blocks_http_by_default() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("http://example.com/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(msg.contains("HTTPS required"));
        }
    }

    #[test]
    fn test_fetch_allows_http_when_configured() {
        let config = FetchConfig::new().with_https_only(false);
        // Note: This will still fail with network error since we're not making real requests
        // But it should not fail with "HTTPS required" error
        let result = fetch_remote_ref("http://example.com/schema.json", &config);
        // The error should NOT be "HTTPS required"
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(!msg.contains("HTTPS required"));
        }
    }

    #[test]
    fn test_fetch_blocks_localhost() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("https://localhost/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(msg.contains("Localhost access blocked"));
        }
    }

    #[test]
    fn test_fetch_blocks_127_0_0_1() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("https://127.0.0.1/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
    }

    #[test]
    fn test_fetch_blocks_private_ip_10_0_0_1() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("https://10.0.0.1/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(msg.contains("Private network access blocked"));
        }
    }

    #[test]
    fn test_fetch_blocks_private_ip_192_168() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("https://192.168.1.1/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(msg.contains("Private network access blocked"));
        }
    }

    #[test]
    fn test_fetch_blocks_private_ip_172_16() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("https://172.16.0.1/schema.json", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
    }

    #[test]
    fn test_fetch_allows_public_ip_when_disabled() {
        let config = FetchConfig::new().with_block_private_networks(false);
        // This should not be blocked by SSRF protection
        // (Will still fail with network error, but different error)
        let result = fetch_remote_ref("https://192.168.1.1/schema.json", &config);
        if let Err(RefError::NetworkFetchError(_, msg)) = result {
            assert!(!msg.contains("Private network access blocked"));
        }
    }

    #[test]
    fn test_is_localhost_variants() {
        assert!(is_localhost("localhost"));
        assert!(is_localhost("127.0.0.1"));
        assert!(is_localhost("127.0.0.2"));
        assert!(is_localhost("[::1]"));
        assert!(!is_localhost("example.com"));
        assert!(!is_localhost("192.168.1.1"));
    }

    #[test]
    fn test_is_private_ip_ipv4() {
        use std::net::IpAddr;

        // Private ranges
        assert!(is_private_ip(IpAddr::V4("10.0.0.1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V4("172.16.0.1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V4("192.168.1.1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V4("127.0.0.1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V4("169.254.1.1".parse().unwrap())));

        // Public IPs
        assert!(!is_private_ip(IpAddr::V4("8.8.8.8".parse().unwrap())));
        assert!(!is_private_ip(IpAddr::V4("1.1.1.1".parse().unwrap())));
    }

    #[test]
    fn test_is_private_ip_ipv6() {
        use std::net::IpAddr;

        // Private ranges
        assert!(is_private_ip(IpAddr::V6("::1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V6("fc00::1".parse().unwrap())));
        assert!(is_private_ip(IpAddr::V6("fe80::1".parse().unwrap())));

        // Public IPs (approximate)
        assert!(!is_private_ip(IpAddr::V6("2001:4860:4860::8888".parse().unwrap())));
    }

    #[test]
    fn test_fetch_invalid_url() {
        let config = FetchConfig::default();
        let result = fetch_remote_ref("not-a-valid-url", &config);
        assert!(matches!(result, Err(RefError::NetworkFetchError(_, _))));
        // The error should mention something about URL being invalid
        // (Exact message depends on url crate version)
    }

    // Tests for RefCache

    #[test]
    fn test_ref_cache_new() {
        let cache = RefCache::new();
        assert_eq!(cache.len(), 0);
        assert!(!cache.contains("#/components/schemas/User"));
    }

    #[test]
    fn test_ref_cache_resolve_and_cache() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let mut cache = RefCache::new();
        let ref_value = "#/components/schemas/User";

        // First call should resolve and cache
        let result1 = cache.resolve(ref_value, || {
            resolve_local_ref(&doc, ref_value)
        });
        assert!(result1.is_ok());
        assert_eq!(cache.len(), 1);
        assert!(cache.contains(ref_value));

        // Second call should return cached result
        let result2 = cache.resolve(ref_value, || {
            // This should not be called
            resolve_local_ref(&doc, "#/nonexistent")
        });
        assert!(result2.is_ok());
        assert_eq!(result1.unwrap(), result2.unwrap());
        assert_eq!(cache.len(), 1); // Still 1 (no duplicate entry)
    }

    #[test]
    fn test_ref_cache_multiple_refs() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"},
                    "Post": {"type": "object"}
                }
            }
        });

        let mut cache = RefCache::new();

        // Cache multiple refs
        let result1 = cache.resolve("#/components/schemas/User", || {
            resolve_local_ref(&doc, "#/components/schemas/User")
        });
        let result2 = cache.resolve("#/components/schemas/Post", || {
            resolve_local_ref(&doc, "#/components/schemas/Post")
        });

        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert_eq!(cache.len(), 2);
        assert!(cache.contains("#/components/schemas/User"));
        assert!(cache.contains("#/components/schemas/Post"));
    }

    #[test]
    fn test_ref_cache_error_not_cached() {
        let doc = json!({});

        let mut cache = RefCache::new();
        let ref_value = "#/nonexistent";

        // Failed resolution should not be cached
        let result = cache.resolve(ref_value, || {
            resolve_local_ref(&doc, ref_value)
        });
        assert!(result.is_err());
        assert_eq!(cache.len(), 0);
        assert!(!cache.contains(ref_value));
    }

    #[test]
    fn test_ref_cache_clear() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let mut cache = RefCache::new();

        // Add to cache
        cache.resolve("#/components/schemas/User", || {
            resolve_local_ref(&doc, "#/components/schemas/User")
        }).unwrap();
        assert_eq!(cache.len(), 1);

        // Clear cache
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert!(!cache.contains("#/components/schemas/User"));
    }

    #[test]
    fn test_ref_cache_keys_iterator() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"},
                    "Post": {"type": "object"}
                }
            }
        });

        let mut cache = RefCache::new();

        cache.resolve("#/components/schemas/User", || {
            resolve_local_ref(&doc, "#/components/schemas/User")
        }).unwrap();

        cache.resolve("#/components/schemas/Post", || {
            resolve_local_ref(&doc, "#/components/schemas/Post")
        }).unwrap();

        let keys: Vec<&String> = cache.keys().collect();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&&"#/components/schemas/User".to_string()));
        assert!(keys.contains(&&"#/components/schemas/Post".to_string()));
    }

    #[test]
    fn test_ref_cache_default() {
        let cache: RefCache = RefCache::default();
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_ref_cache_shared_schema() {
        // Test the performance benefit: multiple refs to same schema
        let doc = json!({
            "components": {
                "schemas": {
                    "Common": {"type": "string"},
                    "User": {"$ref": "#/components/schemas/Common"},
                    "Post": {"$ref": "#/components/schemas/Common"}
                }
            }
        });

        let mut cache = RefCache::new();

        // Resolve Common once
        let common = cache.resolve("#/components/schemas/Common", || {
            resolve_local_ref(&doc, "#/components/schemas/Common")
        }).unwrap();

        // Resolve User and Post (both point to Common)
        let user = cache.resolve("#/components/schemas/User", || {
            resolve_local_ref(&doc, "#/components/schemas/User")
        }).unwrap();

        let post = cache.resolve("#/components/schemas/Post", || {
            resolve_local_ref(&doc, "#/components/schemas/Post")
        }).unwrap();

        // All should resolve to the same underlying schema
        assert_eq!(common["type"], "string");
        assert_eq!(user["type"], "string");
        assert_eq!(post["type"], "string");

        // Cache should have 3 entries
        assert_eq!(cache.len(), 3);
    }
}

