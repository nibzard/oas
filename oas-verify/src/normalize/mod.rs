//! Normalization module - version detection and document normalization

use serde_json::Value;
use thiserror::Error;

/// Detected OAS version
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OasVersion {
    V3_0,
    V3_1,
    V3_2,
}

impl OasVersion {
    /// Parse version string from the `openapi` field
    pub fn from_str(s: &str) -> Result<Self, ParseVersionError> {
        let s = s.trim();

        // Handle "3.1.0", "3.1", "3.1.1", etc.
        if s.starts_with("3.2") {
            return Ok(OasVersion::V3_2);
        }
        if s.starts_with("3.1") {
            return Ok(OasVersion::V3_1);
        }
        if s.starts_with("3.0") {
            return Ok(OasVersion::V3_0);
        }

        Err(ParseVersionError::UnknownVersion(s.to_string()))
    }

    /// Get version as string
    pub fn as_str(&self) -> &'static str {
        match self {
            OasVersion::V3_0 => "3.0",
            OasVersion::V3_1 => "3.1",
            OasVersion::V3_2 => "3.2",
        }
    }
}

/// Error parsing version
#[derive(Debug, Error)]
pub enum ParseVersionError {
    #[error("Missing 'openapi' field in document root")]
    MissingOpenApiField,

    #[error("'openapi' field is not a string")]
    InvalidFieldType,

    #[error("Unknown OAS version: {0}")]
    UnknownVersion(String),
}

/// Detect OAS version from the parsed document
pub fn detect_version(doc: &Value) -> Result<OasVersion, ParseVersionError> {
    let root = doc.as_object()
        .ok_or(ParseVersionError::MissingOpenApiField)?;

    let openapi_value = root.get("openapi")
        .ok_or(ParseVersionError::MissingOpenApiField)?;

    let version_str = openapi_value.as_str()
        .ok_or(ParseVersionError::InvalidFieldType)?;

    OasVersion::from_str(version_str)
}

/// Detect OAS version from a file path (loads and parses the file)
pub fn detect_version_from_path(path: &std::path::Path) -> Result<OasVersion, ParseVersionError> {
    let doc = crate::parse::load_file(path)
        .map_err(|e| ParseVersionError::InvalidFieldType)?;
    detect_version(&doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_detect_version_3_1() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_1);
    }

    #[test]
    fn test_detect_version_3_0() {
        let doc = json!({
            "openapi": "3.0.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_0);
    }

    #[test]
    fn test_detect_version_3_2() {
        let doc = json!({
            "openapi": "3.2.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_2);
    }

    #[test]
    fn test_detect_version_missing_field() {
        let doc = json!({
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::MissingOpenApiField)));
    }

    #[test]
    fn test_detect_version_invalid_type() {
        let doc = json!({
            "openapi": 123,
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::InvalidFieldType)));
    }

    #[test]
    fn test_detect_version_unknown() {
        let doc = json!({
            "openapi": "2.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::UnknownVersion(_))));
    }

    #[test]
    fn test_oas_version_from_str() {
        assert_eq!(OasVersion::from_str("3.0.0").unwrap(), OasVersion::V3_0);
        assert_eq!(OasVersion::from_str("3.0.1").unwrap(), OasVersion::V3_0);
        assert_eq!(OasVersion::from_str("3.1.0").unwrap(), OasVersion::V3_1);
        assert_eq!(OasVersion::from_str("3.1.1").unwrap(), OasVersion::V3_1);
        assert_eq!(OasVersion::from_str("3.2.0").unwrap(), OasVersion::V3_2);
        assert!(OasVersion::from_str("2.0").is_err());
    }

    #[test]
    fn test_oas_version_as_str() {
        assert_eq!(OasVersion::V3_0.as_str(), "3.0");
        assert_eq!(OasVersion::V3_1.as_str(), "3.1");
        assert_eq!(OasVersion::V3_2.as_str(), "3.2");
    }
}
