//! Parsing module - YAML/JSON to internal model

use serde_json::Value;

/// Parsed document node
pub type Node = Value;

/// Error type for this module
pub type Error = Box<dyn std::error::Error>;

